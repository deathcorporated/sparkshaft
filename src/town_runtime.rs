// SPDX-License-Identifier: GPL-3.0-only
use crate::slot_grid::{Direction, Grid};
use sparkshaft::{
    town::{NPCS, Profile},
    town_contracts::CONTRACTS,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    None,
    Title,
    Resume,
    New,
    Contract(usize),
    Trial(usize),
    Lesson(usize),
    Endless,
}

#[derive(Default, Debug, Clone, Copy)]
pub struct Keys {
    pub grid_dir: Option<Direction>,
    pub dx: i8,
    pub dy: i8,
    pub talk: bool,
    pub enter: bool,
    pub back: bool,
    pub select: Option<usize>,
    pub nav: i8,
    pub blueprints: bool,
    pub inventory: bool,
    pub artifact_tab: bool,
    pub artifact_remove: bool,
    pub artifact_upgrade: bool,
    pub magic: bool,
    pub magic_page: i8,
    pub magic_clear: bool,
    pub magic_scrap: bool,
}

pub struct Town {
    pub x: f32,
    pub y: f32,
    pub tick: u32,
    pub near: Option<usize>,
    pub dialog: Option<usize>,
    pub line: usize,
    pub contract_menu: bool,
    pub selected: usize,
    pub arsenal_menu: bool,
    pub arsenal_selected: usize,
    pub profile: Profile,
    pub master: sparkshaft::supercraft::MasterStock,
    pub master_built: u8,
    pub artifacts: sparkshaft::artifacts::Inventory,
    pub artifact_menu: bool,
    pub artifact_selected: usize,
    pub artifact_slot: usize,
    pub artifact_hot: bool,
    pub descent: sparkshaft::endless::EndlessProfile,
    pub trial_menu: bool,
    pub trial_selected: usize,
    pub master_shop: bool,
    pub master_selected: usize,
    pub hero: sparkshaft::hero_progress::Progress,
    pub magic_menu: bool,
    pub magic_selected: usize,
    pub magic_slot: usize,
    pub magic_focus: Option<usize>,
    pub magic_pending: Option<u16>,
    pub school_pending: Option<usize>,
    pub academy: sparkshaft::academy::MageProgress,
    pub academy_menu: bool,
    pub academy_selected: usize,
    pub message: Option<&'static str>,
    pub resumable: bool,
    confirm_new: bool,
    pub whistle_page: bool,
    pub whistle_started: bool,
    pub whistle_clues: u8,
    pub whistle_solved: bool,
}
impl Default for Town {
    fn default() -> Self {
        Self {
            x: 192.,
            y: 180.,
            tick: 0,
            near: None,
            dialog: None,
            line: 0,
            contract_menu: false,
            selected: 0,
            arsenal_menu: false,
            arsenal_selected: 0,
            profile: Profile::default(),
            master: sparkshaft::supercraft::MasterStock::default(),
            master_built: 0,
            artifacts: Default::default(),
            artifact_menu: false,
            artifact_selected: 0,
            artifact_slot: 0,
            artifact_hot: false,
            descent: Default::default(),
            trial_menu: false,
            trial_selected: 0,
            master_shop: false,
            master_selected: 0,
            hero: Default::default(),
            academy: Default::default(),
            magic_menu: false,
            magic_selected: 0,
            magic_slot: 0,
            magic_focus: None,
            magic_pending: None,
            school_pending: None,
            academy_menu: false,
            academy_selected: 0,
            message: None,
            resumable: false,
            confirm_new: false,
            whistle_page: false,
            whistle_started: false,
            whistle_clues: 0,
            whistle_solved: false,
        }
    }
}
pub const ARTIFACT_STORE: Grid = Grid::new(28, 64, 6, 1, 28, 9);
pub const ARTIFACT_WORN: Grid = Grid::new(28, 106, 2, 1, 28, 9);
pub const SPELL_STORE: Grid = Grid::new(220, 75, 5, 2, 13, 11);
pub const SPELL_HOTBAR: Grid = Grid::new(25, 178, 5, 1, 12, 55);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TownSlot {
    Artifact(usize),
    Worn(usize),
    Spell(usize),
    Hotbar(usize),
}

impl Town {
    /// Only bindings owned by the current pane can become edit actions.
    /// The return value suppresses the old digit shortcut when this key was
    /// explicitly rebound to an active editing or navigation action.
    #[cfg(feature = "game")]
    pub(super) fn modal_keys(&self, pulse: &mut Keys, pressed: &crate::controls::Actions) -> bool {
        use crate::controls::Action as Bind;
        let hit = |action| pressed.hit(action);
        let menu_nav = [Bind::MenuLeft, Bind::MenuRight, Bind::MenuUp, Bind::MenuDown]
            .into_iter().any(hit);
        let open = hit(Bind::TownMagic);
        if self.magic_menu {
            // Closing the book owns this tick, even when a different action is
            // also pressed. The pane clears a pending destructive confirm.
            if open {
                pulse.magic = true;
                pulse.magic_clear = false;
                pulse.magic_scrap = false;
                pulse.artifact_tab = false;
                return true;
            }
            // These editing actions are not active until a school is picked.
            // Leave the picker's fixed 1–5 shortcuts usable.
            if self.hero.school.is_none() {
                return menu_nav;
            }
            let tab = hit(Bind::TownMagicTab);
            let clear = hit(Bind::TownMagicClear);
            let scrap = hit(Bind::TownMagicScrap);
            pulse.artifact_tab |= tab;
            pulse.magic_clear |= clear;
            pulse.magic_scrap |= scrap;
            menu_nav || tab || clear || scrap
        } else if self.artifact_menu {
            let tab = hit(Bind::ArtifactTab);
            let remove = hit(Bind::ArtifactRemove);
            let upgrade = hit(Bind::ArtifactUpgrade);
            pulse.artifact_tab |= tab;
            pulse.artifact_remove |= remove;
            pulse.artifact_upgrade |= upgrade;
            let edit = menu_nav || tab || remove || upgrade;
            // A shared legacy key belongs to the visible artifact editor.
            // Otherwise the normal shortcut may open the grimoire from here.
            pulse.magic |= open && !edit;
            edit || open
        } else {
            pulse.magic |= open;
            open
        }
    }

    pub fn grid_hit(&self, x: i32, y: i32) -> Option<TownSlot> {
        if self.magic_menu && self.hero.school.is_some() {
            SPELL_STORE
                .hit(x, y)
                .map(TownSlot::Spell)
                .or_else(|| SPELL_HOTBAR.hit(x, y).map(TownSlot::Hotbar))
        } else if self.artifact_menu {
            ARTIFACT_STORE
                .hit(x, y)
                .map(TownSlot::Artifact)
                .or_else(|| ARTIFACT_WORN.hit(x, y).map(TownSlot::Worn))
        } else {
            None
        }
    }
    pub fn grid_drag(&mut self, from: TownSlot, to: TownSlot) -> bool {
        use TownSlot::*;
        let changed = match (from, to) {
            (Spell(src), Hotbar(dst))
                if self.magic_menu && self.hero.slots.get(dst) == Some(&None) =>
            {
                self.hero.bag.get(src).copied().flatten().is_some_and(|id| {
                    !self.hero.slots.contains(&Some(id)) && self.hero.equip(id, dst)
                })
            }
            (Hotbar(src), Spell(dst)) if self.magic_menu => self
                .hero
                .slots
                .get(src)
                .copied()
                .flatten()
                .is_some_and(|id| {
                    self.hero.bag.get(dst) == Some(&Some(id)) && self.hero.clear_slot(src)
                }),
            (Artifact(src), Worn(dst))
                if self.artifact_menu && self.artifacts.worn.get(dst) == Some(&None) =>
            {
                self.artifacts.equip(src, dst)
            }
            (Worn(src), Artifact(dst)) if self.artifact_menu => {
                self.artifacts.worn.get(src) == Some(&Some(dst)) && self.artifacts.unequip(src)
            }
            _ => false,
        };
        self.message = Some(if changed {
            "ПЕРЕНЕСЕНО"
        } else {
            "СЮДА НЕЛЬЗЯ ПЕРЕНЕСТИ"
        });
        changed
    }
    pub fn select_slot_at(&mut self, x: i32, y: i32) -> bool {
        match self.grid_hit(x, y) {
            Some(TownSlot::Spell(i)) => {
                self.magic_focus = Some(i);
                self.magic_pending = None;
            }
            Some(TownSlot::Hotbar(i)) => {
                self.magic_focus = Some(i + 10);
                self.magic_pending = None;
            }
            Some(TownSlot::Artifact(i)) => {
                self.artifact_hot = false;
                self.artifact_selected = i;
            }
            Some(TownSlot::Worn(i)) => {
                self.artifact_hot = true;
                self.artifact_slot = i;
            }
            None => return false,
        }
        true
    }

    pub fn slot_click(&mut self, x: i32, y: i32) -> bool {
        if !self.select_slot_at(x, y) {
            return false;
        }
        self.activate_slot();
        true
    }

    pub fn activate_slot(&mut self) {
        if self.magic_menu {
            let Some(i) = self.magic_focus else {
                return;
            };
            self.magic_pending = None;
            self.message = Some(if i >= 10 {
                if self.hero.clear_slot(i - 10) {
                    "СНЯТО. ЧАРЫ ОСТАЛИСЬ В ГРИМУАРЕ"
                } else {
                    "СЛОТ ПУСТ"
                }
            } else if let Some(id) = self.hero.bag.get(i).copied().flatten() {
                if self.hero.slots.contains(&Some(id)) {
                    "ЧАРЫ УЖЕ ПОДГОТОВЛЕНЫ"
                } else if self
                    .hero
                    .slots
                    .iter()
                    .position(Option::is_none)
                    .is_some_and(|slot| self.hero.equip(id, slot))
                {
                    "ЧАРЫ В БОЕВОМ СЛОТЕ"
                } else {
                    "НЕТ СВОБОДНОГО БОЕВОГО СЛОТА"
                }
            } else {
                "СЛОТ ПУСТ"
            });
        } else if self.artifact_menu {
            self.message = Some(if self.artifact_hot {
                if self.artifacts.unequip(self.artifact_slot) {
                    "СНЯТО. АРТЕФАКТ ОСТАЛСЯ В ХРАНИЛИЩЕ"
                } else {
                    "СЛОТ ПУСТ"
                }
            } else if !self.artifacts.owns(self.artifact_selected) {
                "АРТЕФАКТ НЕ НАЙДЕН"
            } else if self.artifacts.active(self.artifact_selected) {
                "АРТЕФАКТ УЖЕ НАДЕТ"
            } else if self
                .artifacts
                .worn
                .iter()
                .position(Option::is_none)
                .is_some_and(|slot| self.artifacts.equip(self.artifact_selected, slot))
            {
                "АРТЕФАКТ НАДЕТ"
            } else {
                "НЕТ СВОБОДНОГО СЛОТА"
            });
        }
    }

    pub fn reset_ui(&mut self, message: Option<&'static str>) {
        self.dialog = None;
        self.contract_menu = false;
        self.arsenal_menu = false;
        self.master_shop = false;
        self.trial_menu = false;
        self.artifact_menu = false;
        self.magic_menu = false;
        self.magic_pending = None;
        self.school_pending = None;
        self.academy_menu = false;
        self.message = message;
        self.confirm_new = false;
        self.whistle_page = false;
        self.magic_focus = None;
        self.artifact_hot = false;
    }

    fn magic_keys(&mut self, k: Keys) {
        if k.back || k.magic {
            self.magic_menu = false;
            self.magic_pending = None;
            self.school_pending = None;
            self.message = None;
            return;
        }
        if self.hero.level() < 5 {
            return;
        }
        if self.hero.school.is_none() {
            if let Some(i) = k.select.filter(|i| *i < 5) {
                self.magic_selected = i;
                self.school_pending = None;
            } else if k.nav != 0 || k.magic_page != 0 {
                let add = k.nav + k.magic_page;
                self.magic_selected =
                    (self.magic_selected as i32 + add.signum() as i32).rem_euclid(5) as usize;
                self.school_pending = None;
                self.message = None;
            }
            if k.enter {
                if self.school_pending == Some(self.magic_selected) {
                    self.hero.choose_school(self.magic_selected as u8);
                    self.magic_selected = 0;
                    self.school_pending = None;
                    self.message = Some("ШКОЛА ВЫБРАНА. ENTER УЧИТ ЗАКЛИНАНИЕ.");
                } else {
                    self.school_pending = Some(self.magic_selected);
                    self.message = Some("ШКОЛА НА ПОСТОЯННОЙ ОСНОВЕ. ПОДТВЕРДИ ENTER.");
                }
            }
            return;
        }
        if k.artifact_tab {
            self.magic_focus = if self.magic_focus.is_some() {
                None
            } else {
                Some(0)
            };
            self.magic_pending = None;
            return;
        }
        if let Some(mut i) = self.magic_focus {
            if let Some(d) = k.grid_dir {
                i = if i < 10 {
                    if matches!(d, Direction::Down) && i >= 5 {
                        i + 5
                    } else {
                        SPELL_STORE.step(i, d).unwrap_or(i)
                    }
                } else if matches!(d, Direction::Up) {
                    i - 5
                } else {
                    SPELL_HOTBAR.step(i - 10, d).map_or(i, |slot| slot + 10)
                };
                self.magic_focus = Some(i);
                self.magic_pending = None;
                self.message = None;
            }
            if let Some(id) = if i < 10 {
                self.hero.bag[i]
            } else {
                self.hero.slots[i - 10]
            } {
                self.magic_selected = usize::from(id % 30);
            }
            if k.enter {
                self.activate_slot();
                return;
            }
            if k.magic_clear {
                self.magic_pending = None;
                self.message = None;
                if i >= 10 {
                    self.hero.clear_slot(i - 10);
                }
                return;
            }
            if !k.magic_scrap {
                return;
            }
            if (if i < 10 {
                self.hero.bag[i]
            } else {
                self.hero.slots[i - 10]
            })
            .is_none()
            {
                return;
            }
        }
        let delta = if self.magic_focus.is_some() {
            0
        } else if k.magic_page != 0 {
            5 * k.magic_page.signum()
        } else {
            k.nav.signum()
        };
        if delta != 0 {
            self.magic_selected =
                (self.magic_selected as i32 + delta as i32).rem_euclid(30) as usize;
            self.message = None;
            self.magic_pending = None;
        }
        if let Some(slot) = k.select.filter(|i| *i < 5) {
            self.magic_slot = slot;
            self.magic_pending = None;
        }
        let id = self.hero.school.unwrap() as u16 * 30 + self.magic_selected as u16;
        if k.magic_clear {
            self.hero.clear_slot(self.magic_slot);
            self.magic_pending = None;
            self.message = Some("БОЕВОЙ СЛОТ СВОБОДЕН");
            return;
        }
        if k.magic_scrap && !k.enter {
            if self.magic_pending == Some(id) {
                let scrapped = self.hero.scrap(id);
                self.message = Some(if scrapped {
                    "РАЗОБРАНО ЗА XP"
                } else {
                    "НЕЧЕГО РАЗОБРАТЬ"
                });
                self.magic_pending = None;
            } else {
                self.magic_pending = Some(id);
                self.message = Some("РАЗБОР НЕОБРАТИМ. НАЖМИ ЕЩЁ РАЗ.");
            }
        }
        if k.enter {
            self.magic_pending = None;
            self.message = Some(if self.hero.bag.contains(&Some(id)) {
                if self.hero.equip(id, self.magic_slot) {
                    "ЗАКЛИНАНИЕ В БОЕВОМ СЛОТЕ"
                } else {
                    "НЕЛЬЗЯ НАЗНАЧИТЬ"
                }
            } else if self.hero.learn(id) {
                if self.hero.slots[self.magic_slot].is_none() {
                    self.hero.equip(id, self.magic_slot);
                }
                "ЗАКЛИНАНИЕ В ГРИМУАРЕ"
            } else if self.hero.bag.iter().all(Option::is_some)
                && !self.hero.is_scrapped(id)
                && sparkshaft::magic_catalog::spell(id).is_some_and(|s| s.tier <= self.hero.tier())
            {
                "ГРИМУАР ПОЛОН. МОЖНО РАЗОБРАТЬ ЗА XP."
            } else {
                "УРОВЕНЬ ЗАКРЫТ ИЛИ ЗАКЛИНАНИЕ РАЗОБРАНО"
            });
        }
    }

    pub fn step(&mut self, k: Keys) -> Action {
        self.tick = self.tick.wrapping_add(1);
        if self.whistle_page {
            if k.back {
                self.whistle_page = false;
                self.message = None;
            } else if self.dialog == Some(0)
                && !self.whistle_solved
                && self.whistle_clues == 3
                && let Some(answer) = k.select.filter(|i| *i < 3)
            {
                if answer == 1 {
                    self.whistle_solved = true;
                    self.message = None;
                } else {
                    self.message = Some("НЕТ: СВЕРЬ НАСЕЧКУ И ЗАПИСЬ В ЖУРНАЛЕ.");
                }
            }
            return Action::None;
        }
        if self.magic_menu {
            self.magic_keys(k);
            return Action::None;
        }
        if k.magic {
            self.magic_menu = true;
            self.magic_selected = 0;
            self.message = None;
            return Action::None;
        }
        if self.academy_menu {
            if k.back {
                self.academy_menu = false;
                self.message = None;
                return Action::None;
            }
            if let Some(i) = k.select.filter(|i| *i < 3) {
                self.academy_selected = i;
            } else if k.nav != 0 {
                self.academy_selected =
                    (self.academy_selected as i32 + k.nav.signum() as i32).rem_euclid(3) as usize;
            }
            if k.enter {
                if self.hero.school.is_some()
                    && self.hero.slots.iter().any(Option::is_some)
                    && self
                        .academy
                        .can_start(self.academy_selected, self.hero.level())
                {
                    return Action::Lesson(self.academy_selected);
                }
                self.message = Some("НУЖНЫ УРОВЕНЬ, ПРЕДЫДУЩИЙ УРОК И ЗАКЛИНАНИЕ В СЛОТЕ.");
            }
            return Action::None;
        }
        if k.inventory {
            self.artifact_menu = !self.artifact_menu;
            self.message = None;
            return Action::None;
        }
        if self.artifact_menu {
            if k.back {
                self.artifact_menu = false;
                self.message = None;
                return Action::None;
            }
            if k.artifact_tab {
                self.artifact_hot = !self.artifact_hot;
            }
            if let Some(i) = k.select.filter(|i| *i < 6) {
                self.artifact_selected = i;
                self.artifact_hot = false;
            } else if let Some(d) = k.grid_dir {
                if self.artifact_hot {
                    if matches!(d, Direction::Up) {
                        self.artifact_hot = false;
                        self.artifact_selected = self.artifact_slot;
                    } else if let Some(next) = ARTIFACT_WORN.step(self.artifact_slot, d) {
                        self.artifact_slot = next;
                    }
                } else if matches!(d, Direction::Down) {
                    self.artifact_hot = true;
                    self.artifact_slot = self.artifact_selected.min(1);
                } else if let Some(next) = ARTIFACT_STORE.step(self.artifact_selected, d) {
                    self.artifact_selected = next;
                }
                self.message = None;
            }
            if self.artifact_hot
                && let Some(i) = self.artifacts.worn[self.artifact_slot]
            {
                self.artifact_selected = i;
            }
            if k.artifact_remove {
                self.artifacts.unequip(self.artifact_slot);
            }
            if k.artifact_upgrade {
                let depth = self.profile.plot_depth();
                let quests = self.profile.completed.count_ones();
                self.message = Some(
                    if self.artifacts.upgrade(
                        self.artifact_selected,
                        &mut self.profile.tokens,
                        depth,
                        quests,
                    ) {
                        "РАНГ ПОВЫШЕН"
                    } else {
                        "НЕ ХВАТАЕТ ЖЕТОНОВ ИЛИ ПРОГРЕССА"
                    },
                );
            }
            if k.enter {
                self.activate_slot();
            }
            return Action::None;
        }
        if self.trial_menu {
            if k.back {
                self.trial_menu = false;
                self.message = None;
                return Action::None;
            }
            if let Some(i) = k.select.filter(|i| *i < 7) {
                self.trial_selected = i;
            } else if k.nav != 0 {
                self.trial_selected =
                    (self.trial_selected as i32 + k.nav.signum() as i32).rem_euclid(7) as usize;
            }
            if k.enter {
                return Action::Trial(self.trial_selected);
            }
            return Action::None;
        }
        if self.master_shop {
            if k.back {
                self.master_shop = false;
                self.message = None;
                return Action::None;
            }
            if let Some(i) = k.select.filter(|i| *i < 3) {
                self.master_selected = i;
                self.message = None;
            } else if k.nav != 0 {
                self.master_selected =
                    (self.master_selected as i32 + k.nav.signum() as i32).rem_euclid(3) as usize;
                self.message = None;
            }
            if k.enter {
                self.message = Some(
                    if self
                        .master
                        .buy(self.master_selected, &mut self.profile.tokens)
                    {
                        "ЧЕРТЁЖ КУПЛЕН"
                    } else {
                        "НЕ ХВАТАЕТ ЖЕТОНОВ ИЛИ ЧЕРТЁЖ УЖЕ ЕСТЬ"
                    },
                );
            }
            return Action::None;
        }
        if self.arsenal_menu {
            if k.back {
                self.arsenal_menu = false;
                return Action::None;
            }
            let delta = if k.nav != 0 {
                k.nav.signum() as i32
            } else if k.enter || k.talk {
                1
            } else {
                0
            };
            self.arsenal_selected = (self.arsenal_selected as i32 + delta)
                .rem_euclid(sparkshaft::gun_catalog::GUNS.len() as i32)
                as usize;
            return Action::None;
        }
        if self.contract_menu {
            if k.back {
                self.contract_menu = false;
                self.message = None;
                return Action::None;
            }
            if let Some(i) = k.select.filter(|i| *i < CONTRACTS.len()) {
                self.selected = i;
                self.message = None;
            } else if k.nav != 0 {
                self.selected = (self.selected as i32 + k.nav.signum() as i32)
                    .rem_euclid(CONTRACTS.len() as i32) as usize;
                self.message = None;
            }
            if k.enter {
                let c = &CONTRACTS[self.selected];
                if (self.profile.completed.count_ones() as usize) >= c.unlock {
                    return Action::Contract(self.selected);
                }
                self.message = Some("СНАЧАЛА ЗАКРОЙ РАННИЙ КОНТРАКТ");
            }
            return Action::None;
        }
        if let Some(n) = self.dialog {
            if k.select == Some(3) && (n == 0 || self.whistle_started && matches!(n, 2 | 4)) {
                self.whistle_started = true;
                self.whistle_page = true;
                self.message = None;
                self.whistle_clues |= match n {
                    2 => 1,
                    4 => 2,
                    _ => 0,
                };
                return Action::None;
            }
            if n == 8 && k.blueprints {
                self.academy_menu = true;
                self.academy_selected = 0;
                self.message = None;
                return Action::None;
            }
            if n == 5 && k.blueprints {
                if self.descent.unlocked {
                    self.trial_menu = true;
                    self.trial_selected = 0;
                } else {
                    self.message = Some("ЗАЛ СТРАЖЕЙ ОТКРОЕТСЯ ПОСЛЕ ФИНАЛА");
                }
                return Action::None;
            }
            if n == 2 && k.blueprints {
                self.master_shop = true;
                self.master_selected = 0;
                self.message = None;
                return Action::None;
            }
            if k.back {
                self.reset_ui(None);
                return Action::None;
            }
            if k.talk {
                self.line = (self.line + 1) % NPCS[n].lines.len().max(1);
                self.message = None;
            }
            if n == 0 {
                match (k.select, k.enter, self.resumable) {
                    (Some(2), _, _) if self.descent.unlocked => return Action::Endless,
                    (Some(2), _, _) => self.message = Some("СНАЧАЛА ВЕРНИ СВЕТ ПОСЁЛКУ"),
                    (Some(0), _, true) | (None, true, true) => return Action::Resume,
                    (Some(1), _, false) | (None, true, false) => return Action::New,
                    (Some(1), _, true) if self.confirm_new => return Action::New,
                    (Some(1), _, true) => {
                        self.confirm_new = true;
                        self.message = Some("ЕЩЁ РАЗ 2: ЗАМЕНИТЬ ТЕКУЩУЮ ВЫЛАЗКУ");
                    }
                    _ => {}
                }
            } else if k.enter {
                match n {
                    1..=3 => {
                        let bought = self.profile.buy(n - 1);
                        self.message = Some(if bought {
                            "КУПЛЕНО"
                        } else {
                            "НЕ ХВАТАЕТ ЖЕТОНОВ ИЛИ ДОСТИГНУТ ЛИМИТ"
                        });
                    }
                    4 | 5 => {
                        self.contract_menu = true;
                        self.selected = 0;
                        self.message = None;
                    }
                    7 => {
                        self.arsenal_menu = true;
                        self.message = None;
                    }
                    8 => {
                        self.magic_menu = true;
                        self.magic_selected = 0;
                        self.message = None;
                    }
                    _ => self.line = (self.line + 1) % NPCS[n].lines.len().max(1),
                }
            }
            return Action::None;
        }
        if k.back {
            return Action::Title;
        }
        let (dx, dy) = (k.dx.signum() as f32, k.dy.signum() as f32);
        let speed = 2.15 / f32::hypot(dx, dy).max(1.);
        self.x = (self.x + dx * speed).clamp(23., 361.);
        self.y = (self.y + dy * speed).clamp(69., 188.);
        self.near = NPCS
            .iter()
            .enumerate()
            .map(|(i, n)| (i, (self.x - n.x as f32).hypot(self.y - n.y as f32)))
            .filter(|&(_, d)| d <= 23.)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i);
        if (k.enter || k.talk)
            && let Some(n) = self.near
        {
            self.dialog = Some(n);
            self.line = 0;
            self.message = None;
        }
        Action::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn talk_to_every_npc_and_buy_opening_medkit() {
        let mut h = Town::default();
        for (i, n) in NPCS.iter().enumerate() {
            h.reset_ui(None);
            h.x = n.x as f32;
            h.y = n.y as f32;
            h.step(Keys {
                talk: true,
                ..Default::default()
            });
            assert_eq!(h.dialog, Some(i));
            h.step(Keys {
                talk: true,
                ..Default::default()
            });
            assert_eq!(h.line, 1 % NPCS[i].lines.len());
        }
        h.dialog = Some(1);
        let before = h.profile.tokens;
        h.step(Keys {
            enter: true,
            ..Default::default()
        });
        assert!(h.profile.tokens < before);
        assert!(h.profile.medkits > 0);
    }
    #[test]
    fn gate_requires_explicit_second_new_press_and_board_gates_progress() {
        let mut h = Town {
            dialog: Some(0),
            resumable: true,
            ..Default::default()
        };
        let two = Keys {
            select: Some(1),
            ..Default::default()
        };
        assert_eq!(h.step(two), Action::None);
        assert_eq!(h.step(two), Action::New);
        h.dialog = Some(4);
        h.step(Keys {
            enter: true,
            ..Default::default()
        });
        assert!(h.contract_menu);
        assert_eq!(
            h.step(Keys {
                select: Some(5),
                enter: true,
                ..Default::default()
            }),
            Action::None
        );
        assert_eq!(
            h.step(Keys {
                select: Some(0),
                enter: true,
                ..Default::default()
            }),
            Action::Contract(0)
        );
    }
    #[test]
    fn upgrade_from_hero_inventory_spends_wallet_once() {
        let mut h = Town::default();
        h.step(Keys {
            inventory: true,
            ..Default::default()
        });
        let before = h.profile.tokens;
        assert!(h.artifact_menu);
        h.step(Keys {
            artifact_upgrade: true,
            ..Default::default()
        });
        assert_eq!(h.artifacts.rank(0), 2);
        assert!(h.profile.tokens < before);
        assert!(!h.artifacts.signature(0));
    }
}

#[cfg(test)]
#[test]
fn whistle_requires_both_clues_and_does_not_reward_cash() {
    let mut town = Town::default();
    let wallet = town.profile.clone();
    let visit = |t: &mut Town, who: usize| {
        t.reset_ui(None);
        t.x = NPCS[who].x as f32;
        t.y = NPCS[who].y as f32;
        t.step(Keys {
            talk: true,
            ..Default::default()
        });
        t.step(Keys {
            select: Some(3),
            ..Default::default()
        })
    };
    let answer = |t: &mut Town, i| {
        t.step(Keys {
            select: Some(i),
            ..Default::default()
        })
    };
    assert_eq!(visit(&mut town, 0), Action::None);
    answer(&mut town, 1);
    assert!(!town.whistle_solved);
    visit(&mut town, 4);
    visit(&mut town, 2);
    visit(&mut town, 0);
    answer(&mut town, 0);
    assert!(!town.whistle_solved);
    assert!(town.message.is_some());
    answer(&mut town, 1);
    assert!(town.whistle_solved);
    assert!(town.profile == wallet);
}

#[cfg(test)]
#[test]
fn inventory_grid_round_trips_without_changing_owned_items() {
    let mut t = Town::default();
    t.step(Keys {
        inventory: true,
        ..Default::default()
    });
    let origin = ARTIFACT_WORN.rect(0).unwrap().center();
    assert_eq!(t.grid_hit(origin.0, origin.1), Some(TownSlot::Worn(0)));
    assert!(t.slot_click(origin.0, origin.1));
    assert_eq!(t.artifacts.worn, [None, None]);
    assert!(t.artifacts.owns(0));
    assert!(t.grid_drag(TownSlot::Artifact(0), TownSlot::Worn(1)));
    assert_eq!(t.artifacts.worn, [None, Some(0)]);
    assert!(!t.grid_drag(TownSlot::Artifact(0), TownSlot::Worn(0)));
    t.artifact_menu = false;
    t.magic_menu = true;
    t.hero.xp = sparkshaft::hero_progress::Progress::threshold(5);
    t.hero.tasks = 1;
    assert!(t.hero.choose_school(0));
    assert!(t.hero.learn(0));
    t.step(Keys {
        artifact_tab: true,
        ..Default::default()
    });
    let enter = Keys {
        enter: true,
        ..Default::default()
    };
    t.step(enter);
    assert_eq!(t.hero.slots[0], Some(0));
    for _ in 0..2 {
        t.step(Keys {
            grid_dir: Some(Direction::Down),
            ..Default::default()
        });
    }
    t.step(enter);
    assert!(t.hero.knows(0));
    assert_eq!(t.hero.slots, [None; 5]);
    assert!(t.grid_drag(TownSlot::Spell(0), TownSlot::Hotbar(4)));
    assert_eq!(t.hero.slots[4], Some(0));
    assert!(!t.grid_drag(TownSlot::Hotbar(4), TownSlot::Spell(1)));
    assert!(t.grid_drag(TownSlot::Hotbar(4), TownSlot::Spell(0)));
}

#[cfg(all(test, feature = "game"))]
mod item_toggle_tests {
    use super::*;
    use crate::controls::{Action as Bind, Controls};
    use bevy::prelude::{ButtonInput, KeyCode};

    fn press(town: &mut Town, controls: &Controls, which: &[KeyCode]) {
        let mut keyboard = ButtonInput::default();
        for &key in which {
            keyboard.press(key);
        }
        let mut keys = Keys::default();
        if !town.modal_keys(&mut keys, &controls.snapshot(&keyboard)) {
            use KeyCode::*;
            keys.select = [Digit1, Digit2, Digit3, Digit4, Digit5]
                .into_iter().position(|key| keyboard.just_pressed(key));
        }
        keys.enter = Controls::confirm(&keyboard);
        town.step(keys);
    }

    #[test]
    fn book_toggle_closes_without_confirming_destruction_or_clearing_a_slot() {
        use KeyCode::*;
        use sparkshaft::hero_progress::Progress;
        let mut controls = Controls::default();
        controls.set(Bind::TownMagic, Some(F6), None).unwrap();
        let mut town = Town::default();
        town.hero.xp = Progress::threshold(15);
        town.hero.tasks = 0b111;
        assert!(town.hero.choose_school(0));
        assert!(town.hero.learn(0) && town.hero.equip(0, 0));
        let before = town.hero.clone();
        press(&mut town, &controls, &[F6]);
        assert!(town.magic_menu);
        press(&mut town, &controls, &[KeyX]);
        assert_eq!(town.magic_pending, Some(0));
        press(&mut town, &controls, &[F6, KeyX, KeyC]);
        assert!(!town.magic_menu);
        assert_eq!(town.magic_pending, None);
        assert_eq!(town.hero, before);
        press(&mut town, &controls, &[F6]);
        press(&mut town, &controls, &[KeyX]);
        assert_eq!(town.magic_pending, Some(0)); // It takes two new presses.
        assert_eq!(town.hero, before);
    }

    #[test]
    fn school_picker_keeps_digits_even_when_learned_book_edits_use_them() {
        use KeyCode::*;
        use sparkshaft::hero_progress::Progress;
        let mut controls = Controls::default();
        controls.set(Bind::TownMagicScrap, Some(Digit5), None).unwrap();
        controls.set(Bind::TownMagicClear, Some(Digit4), None).unwrap();
        controls.set(Bind::TownMagicTab, Some(Digit3), None).unwrap();
        let mut town = Town::default();
        town.hero.xp = Progress::threshold(15);
        town.hero.tasks = 0b111;
        press(&mut town, &controls, &[KeyB]);
        press(&mut town, &controls, &[Digit3]);
        assert_eq!(town.magic_selected, 2);
        press(&mut town, &controls, &[Digit4]);
        assert_eq!(town.magic_selected, 3);
        press(&mut town, &controls, &[Digit5]);
        assert_eq!(town.magic_selected, 4);
        press(&mut town, &controls, &[Enter]);
        assert_eq!(town.hero.school, None);
        assert_eq!(town.school_pending, Some(4));
        press(&mut town, &controls, &[NumpadEnter]);
        assert_eq!(town.hero.school, Some(4));
    }

    #[test]
    fn artifact_edit_keeps_alias_but_distinct_toggle_opens_the_book() {
        use KeyCode::*;
        let mut controls = Controls::default();
        controls.set(Bind::ArtifactRemove, Some(KeyB), None).unwrap();
        let mut town = Town { artifact_menu: true, ..Town::default() };
        assert_eq!(town.artifacts.worn[0], Some(0));
        press(&mut town, &controls, &[KeyB]);
        assert!(!town.magic_menu);
        assert_eq!(town.artifacts.worn[0], None);
        assert!(town.artifact_menu);
        controls.set(Bind::TownMagic, Some(F6), None).unwrap();
        press(&mut town, &controls, &[F6]);
        assert!(town.magic_menu);
    }
}
