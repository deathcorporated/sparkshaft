// SPDX-License-Identifier: GPL-3.0-only
//! Pair console. Presentation only: all traits, recipes, validation and running
//! windows are read from the live arena API. Caller supplies input in a safe menu.
use super::{Canvas, DARK, GOLD, ICE, INK, MUTE, PAPER, RED, VIOLET};
use sparkshaft::{
    delve::{
        Run,
        weapon_profiles::{self, PairDirection, PairError, WeaponUnit},
    },
    synergy::{Effect, EventKind, FollowTarget, Role, Verb},
};

pub const LIST_X: i32 = 26;
pub const LIST_Y: i32 = 52;
pub const LIST_W: i32 = 116;
pub const ROW_H: i32 = 20;
const FRAME: u32 = 0xa77757;
const PANEL: u32 = 0x202b38;
const FOCUS: u32 = 0x3c4c55;
const DARK_RULE: u32 = 0x202331;
const HUD_Y: i32 = 45;
const HUD_H: i32 = 9;

#[derive(Clone, Copy, Debug, Default)]
pub struct PanelKeys {
    pub row_step: i8,
    pub confirm: bool,
    pub close: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PanelAction {
    None,
    Leave,
    Applied([WeaponUnit; 2]),
    Rejected(PairError),
}
#[derive(Default, Debug)]
pub struct PanelState {
    focus: Option<[WeaponUnit; 2]>,
    notice: Option<Result<(), PairError>>,
}

fn same_pair(a: [WeaponUnit; 2], b: [WeaponUnit; 2]) -> bool {
    a == b || [a[1], a[0]] == b
}

fn combinations(items: &[WeaponUnit]) -> Vec<[WeaponUnit; 2]> {
    let mut result = Vec::with_capacity(6);
    for (n, &a) in items.iter().enumerate() {
        if items[..n].contains(&a) {
            continue;
        }
        for &b in &items[n + 1..] {
            if a != b && !result.iter().any(|&pair| same_pair(pair, [a, b])) {
                result.push([a, b]);
            }
        }
    }
    result
}

pub fn installed_pairs(r: &Run) -> Vec<[WeaponUnit; 2]> {
    combinations(&r.equipped_pair_units())
}

impl PanelState {
    pub fn open(r: &Run) -> Self {
        Self {
            focus: r.selected_weapon_pair(),
            notice: None,
        }
    }

    fn row(&self, choices: &[[WeaponUnit; 2]]) -> Option<usize> {
        (!choices.is_empty()).then(|| {
            self.focus
                .and_then(|pair| choices.iter().position(|&x| same_pair(pair, x)))
                .unwrap_or(0)
        })
    }
    pub fn focus(&self, r: &Run) -> Option<[WeaponUnit; 2]> {
        let choices = installed_pairs(r);
        self.row(&choices).map(|i| choices[i])
    }

    /// Hover/pointer selection never equips a pair by itself.
    pub fn select_at(&mut self, r: &Run, x: i32, y: i32) -> bool {
        if !(LIST_X..LIST_X + LIST_W).contains(&x) || y < LIST_Y {
            return false;
        }
        let choices = installed_pairs(r);
        let n = ((y - LIST_Y) / ROW_H) as usize;
        if let Some(&pair) = choices.get(n) {
            self.focus = Some(pair);
            self.notice = None;
            true
        } else {
            false
        }
    }

    /// Call only while the rack is open. No game tick, weapon selection or
    /// input consumption takes place when the caller chooses not to call it.
    pub fn input(&mut self, r: &mut Run, keys: PanelKeys) -> PanelAction {
        self.input_with(r, keys, Run::select_weapon_pair)
    }

    pub fn input_with(
        &mut self,
        r: &mut Run,
        keys: PanelKeys,
        commit: impl FnOnce(&mut Run, [WeaponUnit; 2]) -> Result<(), PairError>,
    ) -> PanelAction {
        if keys.close {
            return PanelAction::Leave;
        }
        let choices = installed_pairs(r);
        let Some(old) = self.row(&choices) else {
            return PanelAction::None;
        };
        let next = (old as i16 + i16::from(keys.row_step.signum()))
            .clamp(0, choices.len() as i16 - 1) as usize;
        if keys.row_step != 0 {
            self.focus = Some(choices[next]);
            self.notice = None;
        }
        if !keys.confirm {
            return PanelAction::None;
        }
        let choose = choices[next];
        match commit(r, choose) {
            Ok(()) => {
                self.notice = Some(Ok(()));
                PanelAction::Applied(choose)
            }
            Err(e) => {
                self.notice = Some(Err(e));
                PanelAction::Rejected(e)
            }
        }
    }
}

fn setup(kind: EventKind) -> &'static str {
    match kind {
        EventKind::Parried => "ПАРИРУЙ СНАРЯД",
        EventKind::MarkApplied => "ПОСТАВЬ МЕТКУ ПОПАДАНИЕМ",
        EventKind::VolleyHit => "ПОПАДИ ПЕРВЫМ ЗАЛПОМ",
        EventKind::Pushed => "ДЕЙСТВИТЕЛЬНО ТОЛКНИ ВРАГА",
        EventKind::TempoHit => "ПОПАДИ ТЕМПОВЫМ УДАРОМ",
        EventKind::LinkHit => "ПОПАДИ СЦЕПЛЯЮЩИМ УДАРОМ",
        EventKind::Hit => "ПОПАДИ ОРУЖИЕМ",
    }
}
fn verb(v: Verb) -> &'static str {
    match v {
        Verb::Mark => "МЕТКА",
        Verb::Volley => "ЗАЛП",
        Verb::Parry => "ПАРИРОВАНИЕ",
        Verb::Push => "ТОЛЧОК",
        Verb::Tempo => "ТЕМП",
        Verb::Link => "СЦЕПЛЕНИЕ",
        Verb::Contact => "ПОПАДАНИЕ",
    }
}
fn effect(e: Effect) -> String {
    match e {
        Effect::Stagger { ticks } => format!("СБИВАЕТ ЗАМАХ · {}", seconds(u64::from(ticks))),
        Effect::Echo { damage } => format!("ОДНО ЭХО · +{damage} УРОНА"),
        Effect::Repulse { .. } => "ДОПОЛНИТЕЛЬНЫЙ ТОЛЧОК".into(),
        Effect::Cut { bonus } => format!("ОДИН НАДРЕЗ · +{bonus} УРОНА"),
        Effect::Brace { ticks } => format!("КОРОТКАЯ ЗАЩИТА · {}", seconds(u64::from(ticks))),
        Effect::Recharge { amount } => format!("ВЕРНЁТ {amount} ВЫНОСЛИВОСТИ"),
    }
}
fn seconds(t: u64) -> String {
    let dec = t.saturating_mul(10).div_ceil(60);
    format!("{},{} С", dec / 10, dec % 10)
}
fn title(u: WeaponUnit) -> &'static str {
    weapon_profiles::profile(u).map_or("НЕИЗВЕСТНО", |p| p.name)
}
fn type_tag(u: WeaponUnit) -> (&'static str, u32) {
    match u {
        WeaponUnit::Ranged(_) => ("Д", ICE),
        WeaponUnit::Melee(_) => ("Б", VIOLET),
    }
}
fn ready(d: PairDirection) -> bool {
    !d.rule.missing_opener && !d.rule.missing_partner
}
fn direction_model(rows: &[PairDirection], role: Role) -> Option<PairDirection> {
    rows.iter()
        .copied()
        .find(|&d| d.role == role && ready(d) && !d.missing_mark_module)
        .or_else(|| {
            rows.iter()
                .copied()
                .filter(|d| d.role == role)
                .min_by_key(|d| u8::from(d.rule.missing_opener) + u8::from(d.rule.missing_partner))
        })
}

fn dir_card(c: &mut Canvas<'_>, y: i32, role: Role, line: Option<PairDirection>) {
    let x = 152;
    if let Some(d) = line {
        let rule = d.rule.rule;
        let valid = ready(d);
        let ink = if !valid {
            MUTE
        } else if d.missing_mark_module {
            GOLD
        } else {
            ICE
        };
        let dir = if role == Role::Lead {
            "А > Б"
        } else {
            "Б > А"
        };
        c.r(x, y, 201, 57, DARK_RULE);
        c.r(x, y, 2, 57, ink);
        c.fit(dir, x + 7, y + 5, 6, ink);
        c.fit(rule.title, x + 48, y + 5, 25, ink);
        c.r(x + 7, y + 15, 186, 1, 0x5b555b);
        if !valid {
            let first = if d.rule.missing_opener {
                "1. НЕТ ПРИЗНАКА"
            } else {
                "1. ЕСТЬ ПРИЗНАК"
            };
            let second = if d.rule.missing_partner {
                "2. НЕТ ПРИЗНАКА"
            } else {
                "2. ЕСТЬ ПРИЗНАК"
            };
            c.fit(
                &format!("{first}: {}", verb(rule.opener)),
                x + 7,
                y + 19,
                31,
                if d.rule.missing_opener { RED } else { MUTE },
            );
            c.fit(
                &format!("{second}: {}", verb(rule.partner)),
                x + 7,
                y + 29,
                31,
                if d.rule.missing_partner { RED } else { MUTE },
            );
            c.fit("ЭТО НАПРАВЛЕНИЕ НЕ СРАБОТАЕТ", x + 7, y + 43, 31, MUTE);
            return;
        }
        c.fit(
            &format!("1. {}", setup(rule.trigger)),
            x + 7,
            y + 18,
            31,
            PAPER,
        );
        c.fit(
            match rule.target {
                FollowTarget::Any => "2. БЕЙ ЖИВУЮ ЦЕЛЬ ВТОРЫМ",
                FollowTarget::Same => "2. БЕЙ ТУ ЖЕ ЖИВУЮ ЦЕЛЬ",
            },
            x + 7,
            y + 27,
            31,
            PAPER,
        );
        c.fit(&effect(rule.effect), x + 7, y + 36, 31, ink);
        if d.missing_mark_module {
            c.fit("НУЖЕН МОДУЛЬ МЕТКА", x + 7, y + 46, 31, GOLD);
        } else {
            c.fit(
                &format!(
                    "ОКНО {}  /  ПАУЗА {}",
                    seconds(u64::from(rule.window_ticks)),
                    seconds(u64::from(rule.cooldown_ticks))
                ),
                x + 7,
                y + 46,
                31,
                MUTE,
            );
        }
    }
}

/// Paint over an existing frame only while the preparation console is open.
pub fn paint(out: &mut [u8], r: &Run, state: &PanelState) {
    if out.len() < (384 * 216 * 4) {
        return;
    }
    let mut c = Canvas(out);
    c.plate(17, 17, 350, 181, FRAME);
    c.t("ДВА МЕХАНИЗМА", 29, 26, 2, GOLD);
    c.fit(
        if r.weapon_pair_unlocked() {
            "МЕХАНИЧЕСКИЙ СТЕНД"
        } else {
            "СТЕНД ЗАПЕРТ"
        },
        237,
        32,
        19,
        if r.weapon_pair_unlocked() { ICE } else { MUTE },
    );
    c.r(26, 43, 326, 1, FRAME);
    c.r(146, 48, 1, 123, FRAME);
    let pairs = installed_pairs(r);
    let row = state.row(&pairs);
    let active = r.selected_weapon_pair();
    for (n, pair) in pairs.iter().copied().enumerate() {
        let y = LIST_Y + n as i32 * ROW_H;
        c.r(
            LIST_X,
            y,
            LIST_W,
            18,
            if row == Some(n) { FOCUS } else { PANEL },
        );
        if row == Some(n) {
            c.r(LIST_X, y, 1, 18, ICE);
        }
        if active.is_some_and(|a| same_pair(a, pair)) {
            c.r(LIST_X + 112, y + 2, 2, 14, GOLD);
        }
        for (i, u) in pair.into_iter().enumerate() {
            let (tag, col) = type_tag(u);
            let y = y + 1 + i as i32 * 8;
            c.t(
                if i == 0 { "А" } else { "Б" },
                LIST_X + 3,
                y,
                1,
                if row == Some(n) { PAPER } else { MUTE },
            );
            c.t(tag, LIST_X + 13, y, 1, col);
            c.fit(
                title(u),
                LIST_X + 23,
                y,
                14,
                if row == Some(n) { PAPER } else { MUTE },
            );
        }
    }
    if let Some(row) = row
        && let Some(preview) = r.preview_weapon_pair(pairs[row])
    {
        dir_card(
            &mut c,
            52,
            Role::Lead,
            direction_model(&preview, Role::Lead),
        );
        dir_card(
            &mut c,
            113,
            Role::Partner,
            direction_model(&preview, Role::Partner),
        );
    } else {
        c.fit("УСТАНОВИ ДВА РАЗНЫХ ОРУЖИЯ", 155, 65, 32, GOLD);
        c.wrap(
            "УЧИТЫВАЮТСЯ ТОЛЬКО СНАРЯЖЁННЫЕ СТВОЛЫ И БЛИЖНИЕ МЕХАНИЗМЫ.",
            155,
            80,
            31,
            3,
            PAPER,
        );
    }
    c.r(26, 175, 326, 1, FRAME);
    let help = match state.notice {
        Some(Ok(())) => "ПАРА ВЫБРАНА",
        Some(Err(PairError::Locked)) => "СНАЧАЛА ЗАЧИСТИ КОМНАТУ КАМПАНИИ",
        Some(Err(PairError::MissingUnit)) => "ОРУЖИЕ БОЛЬШЕ НЕ СНАРЯЖЕНО",
        Some(Err(PairError::DuplicateUnit)) => "НУЖНЫ ДВА РАЗНЫХ МЕХАНИЗМА",
        Some(Err(PairError::Incompatible)) => "НИ ОДНО НАПРАВЛЕНИЕ НЕ СОВМЕСТИМО",
        Some(Err(PairError::Storage)) => "НЕ СОХРАНЕНО. ПРЕЖНЯЯ ПАРА ОСТАЛАСЬ",
        None => "Б: БЛИЖНЕЕ  Д: ДАЛЬНЕЕ  ЗОЛОТО: ВЫБРАННАЯ ПАРА",
    };
    c.fit(
        help,
        29,
        179,
        53,
        if state.notice.is_some() { GOLD } else { MUTE },
    );
    c.fit(
        "СТРЕЛКИ: ВЫБОР   ENTER: УСТАНОВИТЬ   ESC: НАЗАД",
        29,
        189,
        53,
        PAPER,
    );
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CurrentTarget {
    Free,
    Alive(usize),
    Lost,
}

fn current_target(r: &Run, target: Option<u64>) -> CurrentTarget {
    match target {
        None => CurrentTarget::Free,
        Some(id) => usize::try_from(id)
            .ok()
            .filter(|&i| r.enemies.get(i).is_some_and(|e| e.hp > 0))
            .map_or(CurrentTarget::Lost, CurrentTarget::Alive),
    }
}
fn target_name(r: &Run, n: usize) -> &'static str {
    let e = &r.enemies[n];
    sparkshaft::bestiary_boss::boss(e.kind)
        .map(|b| b.name)
        .or_else(|| sparkshaft::bestiary::mob(e.kind).map(|m| m.name))
        .unwrap_or(match e.kind {
            0 => "НАЛЁТЧИК",
            1 => "СТРЕЛОК",
            2 => "ПРЫГУН",
            3 => "СТРАЖ",
            4 => "СМОТРИТЕЛЬ",
            _ => "ЦЕЛЬ",
        })
}

/// Read-only top strip plus a steady gold notch that is distinct from the
/// turquoise auto-aim brackets. No open panel, blink, or game input required.
pub(super) fn combat_hud(c: &mut Canvas<'_>, r: &Run) {
    let Some(pair) = r.selected_weapon_pair() else {
        return;
    };
    c.r(2, HUD_Y, 380, HUD_H, INK);
    c.r(3, HUD_Y + 1, 378, 7, 0x282532);
    if let Some((role, rule, target, remaining)) = r.weapon_pair_pending() {
        let color = GOLD;
        let text = format!(
            "{} {}  {}",
            if role == Role::Lead { "А>Б" } else { "Б>А" },
            rule.title,
            seconds(remaining)
        );
        c.fit(&text, 6, 46, 34, color);
        let target = current_target(r, target);
        let name = match target {
            CurrentTarget::Free => "ЛЮБАЯ ЦЕЛЬ".into(),
            CurrentTarget::Alive(n) => format!("{:02} {}", n + 1, target_name(r, n)),
            CurrentTarget::Lost => "ЦЕЛЬ ПОТЕРЯНА".into(),
        };
        c.fit(&name, 220, 46, 19, PAPER);
        let w = (32_u64 * remaining / u64::from(rule.window_ticks).max(1)).min(32) as i32;
        c.r(341, 48, 34, 3, 0x5c504c);
        c.r(342, 49, w, 1, color);
        if let CurrentTarget::Alive(n) = target {
            let e = &r.enemies[n];
            let (x, y) = (e.x.round() as i32, e.y.round() as i32);
            if (16..=368).contains(&x) && (60..=195).contains(&y) {
                c.line((x - 4, y - 9), (x, y - 6), color, false);
                c.line((x, y - 6), (x + 4, y - 9), color, false);
            }
        }
    } else if let Some(recent) = r
        .weapon_pair_receipt()
        .filter(|_| r.weapon_pair_cooldown() > 0)
    {
        c.fit(
            &format!(
                "СРАБОТАЛО: {}  ПАУЗА {}",
                recent.proc.title,
                seconds(r.weapon_pair_cooldown())
            ),
            6,
            46,
            61,
            ICE,
        );
    } else {
        c.fit(
            &format!("ОКНО ЗАКРЫТО  {} + {}", title(pair[0]), title(pair[1])),
            6,
            46,
            61,
            MUTE,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sparkshaft::{
        delve::{Input, melee::MeleeId},
        delve_build::{Effect as Mod, RANKS},
    };

    fn equipped() -> Run {
        let mut r = Run::new();
        r.melee_loadout = Some(MeleeId::Damper);
        r.melee_secondary = Some(MeleeId::RushDrill);
        r
    }

    #[test]
    fn lists_all_six_carried_pairs_without_narrowing_wide_model_ids() {
        let r = equipped();
        let pairs = installed_pairs(&r);
        assert_eq!(pairs.len(), 6);
        assert_eq!(pairs[0], [WeaponUnit::Ranged(0), WeaponUnit::Ranged(1)]);
        assert_eq!(
            pairs[5],
            [
                WeaponUnit::Melee(MeleeId::Damper),
                WeaponUnit::Melee(MeleeId::RushDrill)
            ]
        );
        let a = WeaponUnit::Ranged(255);
        let b = WeaponUnit::Ranged(279);
        let c = WeaponUnit::Ranged(65535);
        assert_eq!(combinations(&[a, b, a, c]), vec![[a, b], [a, c], [b, c]]);
    }

    #[test]
    fn lock_and_actual_selection_are_reported_without_advancing_combat() {
        let mut r = equipped();
        let mut menu = PanelState::open(&r);
        assert!(menu.select_at(&r, LIST_X + 4, LIST_Y + 5 * ROW_H + 1));
        let option = menu.focus(&r).unwrap();
        assert_eq!(
            menu.input(
                &mut r,
                PanelKeys {
                    confirm: true,
                    ..Default::default()
                }
            ),
            PanelAction::Rejected(PairError::Locked)
        );
        assert_eq!(r.selected_weapon_pair(), None);
        assert!(menu.select_at(&r, LIST_X + 4, LIST_Y + 5 * ROW_H + 1));
        r.set_pair_unlocked(true);
        let tick = r.tick;
        assert_eq!(
            menu.input(
                &mut r,
                PanelKeys {
                    confirm: true,
                    ..Default::default()
                }
            ),
            PanelAction::Applied(option)
        );
        assert_eq!(r.selected_weapon_pair(), Some(option));
        assert!(!r.melee_active && r.weapon == 0 && r.tick == tick);
        assert_eq!(
            menu.input(
                &mut r,
                PanelKeys {
                    close: true,
                    confirm: true,
                    ..Default::default()
                }
            ),
            PanelAction::Leave
        );
        assert_eq!(r.selected_weapon_pair(), Some(option));
        let rows = r.preview_weapon_pair(option).unwrap();
        let lead = direction_model(&rows, Role::Lead).unwrap();
        let partner = direction_model(&rows, Role::Partner).unwrap();
        assert!(ready(lead) && ready(partner));
        assert_eq!(lead.rule.rule.trigger, EventKind::Parried);
        assert_eq!(partner.rule.rule.trigger, EventKind::Hit);
        assert_eq!(partner.rule.rule.effect, Effect::Brace { ticks: 10 });
    }

    #[test]
    fn a_live_mark_sets_target_tells_and_no_tick_parity_blink() {
        let mut r = Run::new();
        r.step(Input {
            confirm: true,
            ..Default::default()
        });
        r.layout.cover.clear();
        r.props.clear();
        r.px = 145.;
        r.py = 111.;
        for (i, e) in r.enemies.iter_mut().enumerate() {
            e.x = 181. + i as f32 * 50.;
            e.y = 111. + i as f32 * 20.;
            e.hp = 30;
        }
        r.melee_loadout = Some(MeleeId::RushDrill);
        r.build.owned[Mod::Mark as usize * RANKS] = true;
        r.set_pair_unlocked(true);
        r.select_weapon_pair([WeaponUnit::Ranged(0), WeaponUnit::Melee(MeleeId::RushDrill)])
            .unwrap();
        r.step(Input {
            fire: true,
            ax: 1,
            ..Default::default()
        });
        for _ in 0..8 {
            r.step(Input::default());
        }
        let (_, _, target, time) = r.weapon_pair_pending().expect("real marked hit");
        assert_eq!(current_target(&r, target), CurrentTarget::Alive(0));
        assert!((1..=43).contains(&time));
        let mut a = vec![0; 1536 * 864 * 4];
        let mut b = a.clone();
        combat_hud(&mut Canvas(&mut a), &r);
        r.tick = r.tick.wrapping_add(1);
        combat_hud(&mut Canvas(&mut b), &r);
        assert_eq!(a, b);
        assert!(
            a[HUD_Y as usize * 4 * 1536 * 4..(HUD_Y + HUD_H) as usize * 4 * 1536 * 4]
                .iter()
                .any(|&x| x != 0)
        );
        r.enemies[0].hp = 0;
        assert_eq!(current_target(&r, target), CurrentTarget::Lost);
    }
}
