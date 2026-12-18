// SPDX-License-Identifier: GPL-3.0-only
//! Dispatcher UI uses its own arena Run, never swaps or saves the expedition.
use super::{ArenaPlay, Bind, Controls, Input, Mode, Run, TownKeys, delve_paint};
use bevy::prelude::{ButtonInput, KeyCode};
use sparkshaft::delve::{
    guardian_programs::{Desk as ProgramDesk, DeskAction as ProgramAction},
    guardian_trials::{DispatcherMenu, Finish, GuardianDesk, Status, TrialId},
    guardian_wave_b::{DeskB, GuardianB},
    guardian_wave_c::{DeskC, GuardianC},
};
use std::{
    io,
    path::{Path, PathBuf},
};

const FILE: &str = "guardian-dispatch-v1.txt";

#[derive(Clone, Copy, Default, Eq, PartialEq)]
struct Ledger {
    a: GuardianDesk,
    b: DeskB,
    c: DeskC,
    program: ProgramDesk,
}
impl Ledger {
    fn legacy(self) -> String {
        format!(
            "dispatcher-v1\n{}\n{}\n{}\n",
            self.a.encode(),
            self.b.encode(),
            self.c.encode()
        )
    }
    fn encode(self) -> String {
        format!(
            "dispatcher-v2\n{}\n{}\n{}\n{}\n",
            self.a.encode(),
            self.b.encode(),
            self.c.encode(),
            self.program.encode()
        )
    }
    fn decode(raw: &str) -> Option<Self> {
        let mut lines = raw.lines();
        let version = lines.next()?;
        if !matches!(version, "dispatcher-v1" | "dispatcher-v2") {
            return None;
        }
        let next = Self {
            a: GuardianDesk::decode(lines.next()?)?,
            b: DeskB::decode(lines.next()?)?,
            c: DeskC::decode(lines.next()?)?,
            program: if version == "dispatcher-v1" {
                ProgramDesk::default()
            } else {
                ProgramDesk::decode(lines.next()?)?
            },
        };
        (lines.next().is_none()
            && (if version == "dispatcher-v1" {
                next.legacy()
            } else {
                next.encode()
            }) == raw)
            .then_some(next)
    }
    fn claimed(self, id: u8) -> bool {
        TrialId::ALL
            .get(id as usize)
            .is_some_and(|&t| self.a.claimed(t))
            || GuardianB::from_index(id).is_some_and(|t| self.b.claimed(t))
            || GuardianC::from_index(id).is_some_and(|t| self.c.earned(t))
            || self.program.has(u16::from(id))
    }
    fn claim(&mut self, r: &Run) -> bool {
        if r.guardian_program.is_some() {
            self.program.claim(r).is_some()
        } else if r.guardian_trial.is_some() {
            self.a.claim(r).is_some()
        } else if r.guardian_wave_b_trial.is_some() {
            self.b.claim(r).is_some()
        } else {
            self.c.claim(r).is_some()
        }
    }
}
pub(super) struct Session {
    file: Option<PathBuf>,
    durable: Ledger,
    pending: Option<Ledger>,
    warning: Option<&'static str>,
    read_blocked: bool,
    pub(super) open: bool,
    page: usize,
    a_menu: DispatcherMenu,
    b_menu: DeskB,
    c_menu: DeskC,
    program_menu: ProgramDesk,
    arena: Option<Box<Run>>,
    lag: f64,
    pulses: Input,
}

impl Session {
    pub(super) fn load(active: Option<&Path>, old_clear: bool) -> Self {
        let file = active.map(|path| path.with_file_name(FILE));
        let raw = file.as_ref().map(std::fs::read_to_string).transpose();
        let (durable, blocked) = match raw {
            Ok(Some(s)) => Ledger::decode(&s).map_or((Ledger::default(), true), |v| (v, false)),
            Err(e) if e.kind() != io::ErrorKind::NotFound => (Ledger::default(), true),
            _ => (Ledger::default(), false),
        };
        let mut d = Self {
            file,
            durable,
            pending: None,
            warning: blocked.then_some("НЕ ЧИТАЕТСЯ ФАЙЛ ИСПЫТАНИЙ"),
            read_blocked: blocked,
            open: false,
            page: 0,
            a_menu: DispatcherMenu::default(),
            b_menu: DeskB::default(),
            c_menu: DeskC::default(),
            program_menu: ProgramDesk::default(),
            arena: None,
            lag: 0.,
            pulses: Input::default(),
        };
        let mut upgraded = d.durable;
        if !blocked && upgraded.a.recognize_prior_clear(old_clear) {
            d.pending = Some(upgraded);
            let _ = d.flush();
        }
        d
    }
    fn flush(&mut self) -> bool {
        if self.read_blocked {
            return false;
        }
        let Some(next) = self.pending else {
            return true;
        };
        if let Some(file) = &self.file
            && let Err(e) = crate::save_to(file, &next.encode())
        {
            bevy::log::warn!("Dispatcher receipt remains pending: {e}");
            self.warning = Some("НЕ СОХРАНЕНО: ENTER ПОВТОРИТЬ");
            return false;
        }
        self.durable = next;
        self.pending = None;
        self.warning = None;
        true
    }
    #[allow(dead_code)] // Integration reads committed proofs here; alternate marks stay informational.
    pub(super) fn proof(&self, id: u8) -> bool {
        self.durable.claimed(id)
    }
    #[cfg(test)]
    pub(super) fn fixture_arena_mut(&mut self) -> &mut Run {
        self.arena.as_deref_mut().unwrap()
    }
    pub(super) fn arena(&self) -> Option<&Run> {
        self.arena.as_deref()
    }
    pub(super) fn observe_clear(&mut self, r: &Run, before: Mode) {
        if self.read_blocked || before != Mode::Fight || self.durable.a.unlocked() {
            return;
        }
        let mut next = self.pending.unwrap_or(self.durable);
        if next.a.recognize_ordinary_clear(r) {
            self.pending = Some(next);
            let _ = self.flush();
        }
    }
    fn settle(&mut self) -> bool {
        let Some(r) = &self.arena else {
            return true;
        };
        let mut next = self.pending.unwrap_or(self.durable);
        if next.claim(r) {
            self.pending = Some(next);
        }
        self.flush()
    }
    fn ui(&mut self, toggle: bool, page: i8, nav: i8, enter: bool, escape: bool) -> bool {
        if !self.open {
            if !toggle {
                return false;
            }
            self.open = true;
            let _ = self.flush();
            return true;
        }
        if escape || toggle {
            self.open = false;
            return true;
        }
        if !self.read_blocked && page != 0 {
            self.page = (self.page as i8 + page.signum()).rem_euclid(4) as usize;
            return true;
        }
        if self.read_blocked {
            return true;
        }
        if enter && self.pending.is_some() {
            let _ = self.flush();
            return true;
        }
        let a = self.durable.a;
        let start = match self.page {
            0 => match self.a_menu.input(a, nav, enter, false) {
                sparkshaft::delve::guardian_trials::MenuAction::Start(id) => a.launch(id),
                _ => None,
            },
            1 => match self.b_menu.input(a, nav, enter, false) {
                sparkshaft::delve::guardian_wave_b::MenuAction::Start(id) => {
                    self.durable.b.launch(a, id)
                }
                _ => None,
            },
            2 => match self.c_menu.menu(a, nav, enter, false) {
                sparkshaft::delve::guardian_wave_c::MenuAction::Start(id) => {
                    self.durable.c.launch(a, id)
                }
                _ => None,
            },
            _ => match self.program_menu.menu(a, nav, 0, enter, false) {
                ProgramAction::Start(id) => self.durable.program.launch(a, id),
                _ => None,
            },
        };
        if let Some(run) = start {
            self.arena = Some(Box::new(run));
            self.open = false;
            self.lag = 0.;
            self.pulses = Input::default();
        }
        true
    }
    fn status(r: &Run) -> Option<Status> {
        r.guardian_trial_status()
            .or_else(|| r.guardian_wave_b_status())
            .or_else(|| r.guardian_wave_c_status())
            .or_else(|| r.guardian_program_status())
    }
    fn finish(&mut self) -> Option<&'static str> {
        let Status::ExitTown(out) = Self::status(self.arena.as_deref()?)? else {
            return None;
        };
        self.arena = None;
        self.lag = 0.;
        self.pulses = Input::default();
        Some(match out {
            Finish::DefeatedHero => "ИСПЫТАНИЕ НЕ ПРОЙДЕНО",
            Finish::Withdrawn => "ВОЗВРАТ ИЗ ИСПЫТАНИЯ",
            _ if self.pending.is_some() => "ОТМЕТКА НЕ ЗАПИСАНА: ОТКРОЙ ДИСПЕТЧЕРСКУЮ",
            _ => "ИСПЫТАНИЕ ЗАЧТЕНО",
        })
    }
    fn battle(&mut self, continuous: Input, pulse: Input, dt: f64) -> Option<&'static str> {
        let status = Self::status(self.arena.as_deref()?)?;
        if let Status::Result(_) = status {
            if pulse.escape || pulse.confirm {
                if !self.settle() && !pulse.escape {
                    return None;
                }
                self.arena.as_deref_mut()?.step(pulse);
                return self.finish();
            }
            return None;
        }
        self.pulses.confirm |= pulse.confirm;
        self.pulses.escape |= pulse.escape;
        self.pulses.dodge |= pulse.dodge;
        self.pulses.forge |= pulse.forge;
        if pulse.spell.is_some() {
            self.pulses.spell = pulse.spell;
        }
        if pulse.weapon_shift != 0 {
            self.pulses.weapon_shift = pulse.weapon_shift;
        }
        self.pulses.melee_toggle |= pulse.melee_toggle;
        self.lag += (dt).clamp(0., 0.10);
        while self.lag >= 1. / 60. {
            self.lag -= 1. / 60.;
            let pending = std::mem::take(&mut self.pulses);
            let r = self.arena.as_deref_mut()?;
            r.step(Input {
                confirm: pending.confirm,
                escape: pending.escape,
                forge: pending.forge,
                dodge: pending.dodge,
                weapon_shift: pending.weapon_shift,
                melee_toggle: pending.melee_toggle,
                spell: pending.spell,
                ..continuous
            });
            match Self::status(r) {
                Some(Status::Result(_)) => {
                    let _ = self.settle();
                    return None;
                }
                Some(Status::ExitTown(_)) => return self.finish(),
                _ => (),
            }
        }
        None
    }
}

pub(super) fn town_toggle(controls: &Controls) -> KeyCode {
    use crate::controls::Context;
    use KeyCode::*;
    for possible in [KeyN, F8, F9, F7, F6, F5, F4, F3, F2, F1, KeyP, KeyT] {
        let busy = Bind::ALL.iter().any(|&a| {
            let b = controls.binding(a);
            matches!(
                a.context(),
                Context::Global | Context::Town | Context::TownWalk | Context::Menu
            ) && (b.primary == possible || b.secondary == Some(possible))
        });
        if !busy {
            return possible;
        }
    }
    // Very heavily customized maps retain their bindings; Pause is reserved
    // out of the application's allowed mapper key vocabulary.
    Pause
}
pub(super) fn free_town(p: &ArenaPlay) -> bool {
    p.home
        && p.town.dialog.is_none()
        && !p.town.contract_menu
        && !p.town.arsenal_menu
        && !p.town.artifact_menu
        && !p.town.trial_menu
        && !p.town.master_shop
        && !p.town.magic_menu
        && !p.town.academy_menu
        && !p.town.whistle_page
        && p.story_page.is_none()
        && p.story_battle.is_none()
        && p.pair_menu.is_none()
        && p.loadout_menu.is_none()
        && p.melee_depot.focus.is_none()
}
fn archive_jump(
    controls: &Controls,
    keys: &ButtonInput<KeyCode>,
) -> Option<sparkshaft::delve::guardian_programs::Jump> {
    use sparkshaft::delve::guardian_programs::Jump;
    [
        (KeyCode::Home, Jump::First),
        (KeyCode::End, Jump::Last),
        (KeyCode::PageUp, Jump::PreviousPage),
        (KeyCode::PageDown, Jump::NextPage),
    ]
    .into_iter()
    .find_map(|(key, jump)| {
        (keys.just_pressed(key)
            && !Bind::ALL.iter().any(|&a| {
                let b = controls.binding(a);
                b.primary == key || b.secondary == Some(key)
            }))
        .then_some(jump)
    })
}
pub(super) fn route(p: &mut ArenaPlay, keys: &ButtonInput<KeyCode>, dt: f64, enter: bool) -> bool {
    let actions = p.controls.snapshot(keys);
    let hit = |a| actions.hit(a);
    let axis = |a, b| actions.axis(a, b);
    let escape = keys.just_pressed(KeyCode::Escape);
    if let Some(arena) = &mut p.guardian_desk.arena {
        arena.auto_aim = p.options.auto_aim;
        arena.show_target = p.options.target_marker;
        arena.ui_hints = p.options.hints;
        let strafe = Input {
            dx: axis(Bind::MoveRight, Bind::MoveLeft),
            dy: axis(Bind::MoveDown, Bind::MoveUp),
            ax: axis(Bind::AimRight, Bind::AimLeft),
            ay: axis(Bind::AimDown, Bind::AimUp),
            fire: p.controls.held(keys, Bind::Fire),
            ..Input::default()
        };
        let spells = [
            Bind::Spell1,
            Bind::Spell2,
            Bind::Spell3,
            Bind::Spell4,
            Bind::Spell5,
        ];
        let pulse = Input {
            confirm: enter,
            escape,
            forge: hit(Bind::Interact),
            dodge: hit(Bind::Dodge),
            spell: spells.into_iter().position(hit),
            weapon_shift: i8::from(hit(Bind::SwitchWeapon)),
            melee_toggle: hit(Bind::SwitchMelee),
            ..Input::default()
        };
        let before = (arena.hp, arena.kills, arena.attack_count, arena.dodge);
        if let Some(message) = p.guardian_desk.battle(strafe, pulse, dt) {
            p.town.message = Some(message);
        }
        if let Some(arena) = p.guardian_desk.arena() {
            if arena.hp < before.0 {
                p.cues.push("forge-hit");
            }
            if arena.kills > before.1 {
                p.cues.push("pop");
            }
            if arena.attack_count > before.2 {
                p.cues.push("forge-impulse");
            }
            if arena.dodge > 0 && before.3 == 0 {
                p.cues.push("forge-dash");
            }
        }
        return true;
    }
    let toggle = free_town(p) && keys.just_pressed(town_toggle(&p.controls));
    if p.guardian_desk.open
        && p.guardian_desk.page == 3
        && !p.guardian_desk.read_blocked
        && !escape
        && !toggle
        && let Some(jump) = archive_jump(&p.controls, keys)
    {
        p.guardian_desk.program_menu.jump(jump);
        p.home_pulse = TownKeys::default();
        p.lag = 0.;
        return true;
    }
    if p.guardian_desk.ui(
        toggle,
        axis(Bind::MenuRight, Bind::MenuLeft),
        axis(Bind::MenuDown, Bind::MenuUp),
        enter,
        escape,
    ) {
        p.home_pulse = TownKeys::default();
        p.lag = 0.;
        return true;
    }
    false
}

fn trial_interact_label(controls: &Controls) -> &'static str {
    crate::controls::key_label(controls.binding(Bind::Interact).primary)
}

pub(super) fn paint(out: &mut [u8], p: &ArenaPlay) -> bool {
    use crate::{
        font, guardian_trials_paint as a, guardian_wave_b_paint as b, guardian_wave_c_paint as c,
    };
    if let Some(run) = p.guardian_desk.arena() {
        delve_paint::paint_adjusted_bound(out, run, p.options.reduced, Some(&p.controls));
        let interact = trial_interact_label(&p.controls);
        if run.guardian_trial.is_some() {
            a::objective(out, run, interact);
        }
        if run.guardian_wave_b_trial.is_some() {
            b::collector_hint(out, run, interact);
        }
        if run.guardian_wave_c_trial.is_some() {
            c::objective(out, run, interact);
        }
        if let Some(Status::Result(_)) = Session::status(run) {
            crate::hi_canvas::Canvas::new(out).rect(62 * 4, 132 * 4, 260 * 4, 18 * 4, 0x1e1927);
            font::label(
                out,
                p.guardian_desk
                    .warning
                    .unwrap_or("ENTER: В ПОСЁЛОК / ESC НАЗАД"),
                68,
                138,
                1,
                0xffdfaa,
            );
        }
        return true;
    }
    if !p.guardian_desk.open {
        return false;
    }
    let d = &p.guardian_desk;
    let ledger = d.durable;
    match d.page {
        0 => a::desk_menu(out, ledger.a, d.a_menu),
        1 => b::desk_page(out, ledger.a, ledger.b.visual_cursor(d.b_menu)),
        2 => c::desk(out, ledger.a, ledger.c.visual_cursor(d.c_menu)),
        _ => crate::guardian_programs_paint::page(
            out,
            ledger.a,
            ledger.program.visual_cursor(d.program_menu),
        ),
    }
    crate::hi_canvas::Canvas::new(out).rect(38 * 4, 185 * 4, 308 * 4, 17 * 4, 0x1e1927);
    let navigation = format!(
        "{} / {}: РАЗДЕЛ   {} / {}: ВЫБОР",
        crate::controls::key_label(p.controls.binding(Bind::MenuLeft).primary),
        crate::controls::key_label(p.controls.binding(Bind::MenuRight).primary),
        crate::controls::key_label(p.controls.binding(Bind::MenuUp).primary),
        crate::controls::key_label(p.controls.binding(Bind::MenuDown).primary),
    );
    font::label(
        out,
        d.warning.unwrap_or(if d.page == 3 {
            "PGUP/DN: ЛИСТ  HOME/END: КРАЙ  ENTER: БОЙ"
        } else {
            &navigation
        }),
        44,
        190,
        1,
        0xffdfaa,
    );
    true
}
pub(super) fn sign(out: &mut [u8], p: &ArenaPlay) {
    if free_town(p) {
        let key = match town_toggle(&p.controls) {
            KeyCode::Pause => "Pause",
            alt => crate::controls::key_label(alt),
        };
        crate::font::label(out, &format!("{key}: ДИСПЕТЧЕРСКАЯ"), 9, 27, 1, 0xffd69e);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::*;
    use std::{
        sync::atomic::{AtomicU64, Ordering},
        time::Duration,
    };
    static NEXT: AtomicU64 = AtomicU64::new(0);
    fn temp() -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "spark-desk-{}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&path).unwrap();
        path
    }
    fn inputs(p: ArenaPlay) -> App {
        let mut a = App::new();
        a.add_plugins(bevy::time::TimePlugin);
        a.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::from_nanos(16_666_667),
        ));
        a.insert_resource(ButtonInput::<KeyCode>::default());
        a.insert_resource(p);
        a.add_message::<AppExit>();
        a.add_systems(Update, super::super::update);
        a
    }
    fn press(app: &mut App, keys: &[KeyCode]) {
        let mut b = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        b.reset_all();
        for &key in keys {
            b.press(key);
        }
        app.update();
    }
    fn tap(app: &mut App, key: KeyCode) {
        press(app, &[key]);
        press(app, &[]);
    }
    fn walk(app: &mut App, x: f32, y: f32) {
        use KeyCode::*;
        let mut keys = Vec::with_capacity(2);
        for _ in 0..200 {
            keys.clear();
            let r = app
                .world()
                .resource::<ArenaPlay>()
                .guardian_desk
                .arena()
                .unwrap();
            if (r.px - x).hypot(r.py - y) < 8. {
                return;
            }
            if (r.px - x).abs() > 3. {
                keys.push(if r.px < x { KeyD } else { KeyA });
            }
            if (r.py - y).abs() > 3. {
                keys.push(if r.py < y { KeyS } else { KeyW });
            }
            press(app, &keys);
        }
        panic!("keyboard path to console did not arrive");
    }
    fn migrated(root: PathBuf) -> ArenaPlay {
        let mut p = super::super::load_play(&[], Some(root.clone())).unwrap();
        p.town.hero.award_campaign(1, false, false);
        super::super::save_town(&mut p);
        let mut p = super::super::load_play(&[], Some(root)).unwrap();
        p.home = true;
        assert!(p.guardian_desk.durable.a.unlocked());
        p
    }

    #[test]
    fn bevy_town_entry_all_three_pages_real_gun_and_keypad_alternate_reload() {
        use KeyCode::*;
        let root = temp();
        let mut p = migrated(root.clone());
        p.run.resume_seeded(10, 0, 1, 43);
        let original = super::super::checkpoint(&p.run);
        let checkpoint = p.file.clone().unwrap();
        crate::save_to(&checkpoint, &original).unwrap();
        let town_disk = p.profile_file.clone().unwrap();
        let town_bytes = std::fs::read(&town_disk).unwrap();
        let mut app = inputs(p);
        tap(&mut app, KeyN);
        assert!(app.world().resource::<ArenaPlay>().guardian_desk.open);
        tap(&mut app, ArrowRight);
        assert_eq!(app.world().resource::<ArenaPlay>().guardian_desk.page, 1);
        tap(&mut app, NumpadEnter);
        assert!(
            app.world()
                .resource::<ArenaPlay>()
                .guardian_desk
                .arena()
                .unwrap()
                .guardian_wave_b_trial
                .is_some()
        );
        tap(&mut app, Escape);
        assert!(
            app.world()
                .resource::<ArenaPlay>()
                .guardian_desk
                .arena()
                .is_none()
        );
        tap(&mut app, KeyN);
        tap(&mut app, ArrowRight);
        tap(&mut app, ArrowUp);
        tap(&mut app, NumpadEnter);
        assert_eq!(
            app.world()
                .resource::<ArenaPlay>()
                .guardian_desk
                .arena()
                .unwrap()
                .guardian_wave_c_trial
                .unwrap()
                .id,
            GuardianC::Clock
        );
        for _ in 0..840 {
            press(&mut app, &[KeyJ, ArrowUp]);
            let r = app
                .world()
                .resource::<ArenaPlay>()
                .guardian_desk
                .arena()
                .unwrap();
            if Session::status(r) == Some(Status::Result(Finish::DefeatedGuardian)) {
                break;
            }
        }
        let s = &app.world().resource::<ArenaPlay>().guardian_desk;
        assert_eq!(
            Session::status(s.arena().unwrap()),
            Some(Status::Result(Finish::DefeatedGuardian))
        );
        assert!(s.proof(13));
        tap(&mut app, NumpadEnter);
        tap(&mut app, KeyN);
        tap(&mut app, ArrowRight);
        tap(&mut app, ArrowRight);
        tap(&mut app, ArrowUp);
        tap(&mut app, NumpadEnter);
        assert_eq!(
            app.world()
                .resource::<ArenaPlay>()
                .guardian_desk
                .arena()
                .unwrap()
                .guardian_trial
                .unwrap()
                .id,
            TrialId::Echo
        );
        for (x, y) in [(192., 150.), (136., 158.), (248., 158.)] {
            walk(&mut app, x, y);
            tap(&mut app, KeyF);
        }
        let s = &app.world().resource::<ArenaPlay>().guardian_desk;
        assert_eq!(
            Session::status(s.arena().unwrap()),
            Some(Status::Result(Finish::Restored))
        );
        assert!(s.proof(3));
        assert!(s.durable.a.alternate(TrialId::Echo));
        tap(&mut app, NumpadEnter);
        let p = app.world().resource::<ArenaPlay>();
        assert!(p.home && p.guardian_desk.arena().is_none());
        assert_eq!(super::super::checkpoint(&p.run), original);
        assert_eq!(std::fs::read_to_string(&checkpoint).unwrap(), original);
        assert_eq!(std::fs::read(&town_disk).unwrap(), town_bytes);
        let fresh = super::super::load_play(&[], Some(root.clone())).unwrap();
        assert!(fresh.guardian_desk.proof(3) && fresh.guardian_desk.proof(13));
        assert!(fresh.guardian_desk.durable.a.alternate(TrialId::Echo));
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn legacy_desk_upgrades_only_after_real_archive_victory_and_second_sheet_is_playable() {
        use KeyCode::*;
        use sparkshaft::delve::guardian_programs::FIRST;
        let root = temp();
        let p = migrated(root.clone());
        let path = p.guardian_desk.file.clone().unwrap();
        let legacy = p.guardian_desk.durable.legacy();
        std::fs::write(&path, &legacy).unwrap();
        let mut p = super::super::load_play(&[], Some(root.clone())).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), legacy);
        p.home = true;
        let mut app = inputs(p);
        tap(&mut app, KeyN);
        tap(&mut app, ArrowLeft);
        for _ in 0..6 {
            tap(&mut app, ArrowDown);
        }
        assert_eq!(
            app.world()
                .resource::<ArenaPlay>()
                .guardian_desk
                .program_menu
                .page(),
            1
        );
        tap(&mut app, NumpadEnter);
        let id = FIRST + 6;
        assert_eq!(
            app.world()
                .resource::<ArenaPlay>()
                .guardian_desk
                .arena()
                .unwrap()
                .guardian_program
                .unwrap()
                .key,
            id
        );
        app.world_mut()
            .resource_mut::<ArenaPlay>()
            .guardian_desk
            .fixture_arena_mut()
            .enemies[0]
            .hp = 1;
        for _ in 0..100 {
            press(&mut app, &[KeyJ, ArrowUp]);
            if app
                .world()
                .resource::<ArenaPlay>()
                .guardian_desk
                .proof(id as u8)
            {
                break;
            }
        }
        let p = app.world().resource::<ArenaPlay>();
        assert!(p.guardian_desk.proof(id as u8));
        assert!(
            std::fs::read_to_string(&path)
                .unwrap()
                .starts_with("dispatcher-v2\n")
        );
        assert!(
            super::super::load_play(&[], Some(root.clone()))
                .unwrap()
                .guardian_desk
                .proof(id as u8)
        );
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn archive_page_keys_activate_middle_and_end_without_writing_proof() {
        use KeyCode::*;
        let root = temp();
        let p = migrated(root.clone());
        let save = p.guardian_desk.file.clone().unwrap();
        let before = std::fs::read(&save).ok();
        let mut app = inputs(p);
        for key in [KeyN, ArrowLeft, End, Home] {
            tap(&mut app, key);
        }
        for _ in 0..15 {
            tap(&mut app, PageDown);
        }
        tap(&mut app, NumpadEnter);
        let key = |app: &App| {
            app.world()
                .resource::<ArenaPlay>()
                .guardian_desk
                .arena()
                .unwrap()
                .guardian_program
                .unwrap()
                .key
        };
        assert_eq!(key(&app), 104);
        tap(&mut app, Escape);
        for key in [KeyN, End, PageUp, PageDown, NumpadEnter] {
            tap(&mut app, key);
        }
        assert_eq!(key(&app), 199);
        tap(&mut app, Escape);
        assert_eq!(std::fs::read(&save).ok(), before);
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn archive_final_sheet_wraps_to_real_last_boss() {
        use KeyCode::*;
        let root = temp();
        let p = migrated(root.clone());
        let mut app = inputs(p);
        tap(&mut app, KeyN);
        tap(&mut app, ArrowLeft);
        tap(&mut app, ArrowUp);
        for _ in 0..6 {
            tap(&mut app, ArrowUp);
        }
        assert_eq!(
            app.world()
                .resource::<ArenaPlay>()
                .guardian_desk
                .program_menu
                .page(),
            29
        );
        for _ in 0..6 {
            tap(&mut app, ArrowDown);
        }
        let file = app
            .world()
            .resource::<ArenaPlay>()
            .guardian_desk
            .file
            .clone()
            .unwrap();
        let before = std::fs::read(&file).ok();
        assert_eq!(
            app.world()
                .resource::<ArenaPlay>()
                .guardian_desk
                .program_menu
                .page(),
            (sparkshaft::delve::guardian_programs::COUNT - 1) / 6
        );
        tap(&mut app, NumpadEnter);
        let r = app
            .world()
            .resource::<ArenaPlay>()
            .guardian_desk
            .arena()
            .unwrap();
        assert_eq!(r.guardian_program.unwrap().key, 199);
        tap(&mut app, Escape);
        let p = app.world().resource::<ArenaPlay>();
        assert!(p.guardian_desk.arena().is_none());
        assert!(!p.guardian_desk.proof(199));
        assert_eq!(std::fs::read(&file).ok(), before);
        assert!(
            !super::super::load_play(&[], Some(root.clone()))
                .unwrap()
                .guardian_desk
                .proof(199)
        );
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn first_real_campaign_clear_opens_desk_and_can_paint_a_native_page_and_arena() {
        use KeyCode::*;
        let root = temp();
        let mut p = super::super::load_play(&[], Some(root.clone())).unwrap();
        assert!(!p.guardian_desk.durable.a.unlocked());
        p.run.resume_seeded(0, 0, 1, 43);
        let mut app = inputs(p);
        // This completes a real eligible ordinary clearing transition; the
        // specific legacy foe roster is an explicit fixture, not a forced Mode.
        {
            let mut p = app.world_mut().resource_mut::<ArenaPlay>();
            assert!(p.run.is_campaign() && !p.run.enemies.is_empty());
            for e in &mut p.run.enemies {
                e.hp = 0;
            }
        }
        for _ in 0..4 {
            press(&mut app, &[]);
        }
        assert!(
            app.world()
                .resource::<ArenaPlay>()
                .guardian_desk
                .durable
                .a
                .unlocked()
        );
        app.world_mut().resource_mut::<ArenaPlay>().home = true;
        tap(&mut app, KeyN);
        tap(&mut app, ArrowRight);
        tap(&mut app, ArrowRight);
        let mut page = vec![0; crate::hi_canvas::WIDTH * crate::hi_canvas::HEIGHT * 4];
        crate::town_paint::paint(&mut page, &app.world().resource::<ArenaPlay>().town);
        assert!(paint(&mut page, app.world().resource()));
        tap(&mut app, NumpadEnter);
        let mut arena = vec![0; page.len()];
        assert!(paint(&mut arena, app.world().resource()));
        assert!(paint_contains_native_alpha(&page) && paint_contains_native_alpha(&arena));
        assert_ne!(page, arena);
        if let Some(dir) = std::env::var_os("SPARK_DESK_FRAME_DIR") {
            let dir = PathBuf::from(dir);
            std::fs::write(dir.join("guardian-desk-iii.rgba"), page).unwrap();
            std::fs::write(dir.join("guardian-trial-tug.rgba"), arena).unwrap();
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    fn paint_contains_native_alpha(raw: &[u8]) -> bool {
        raw.chunks_exact(4).filter(|p| p[3] != 0).take(4001).count() > 4000
    }
    #[test]
    fn failed_atomic_retry_never_exposes_uncommitted_proof_and_no_duplicate_payout() {
        let root = temp();
        let p = migrated(root.clone());
        let path = p.guardian_desk.file.clone().unwrap();
        let old = std::fs::read_to_string(&path).unwrap();
        let mut d = p.guardian_desk;
        let valid_path = path.clone();
        d.file = Some(root.join("not-dir").join(FILE));
        std::fs::write(root.join("not-dir"), "guard").unwrap();
        let mut trial = d.durable.a.launch(TrialId::Echo).unwrap();
        trial.enemies[0].hp = 0;
        trial.step(Input::default());
        d.arena = Some(Box::new(trial));
        assert!(!d.settle());
        assert!(!d.proof(3));
        assert!(d.pending.is_some());
        assert_eq!(std::fs::read_to_string(&valid_path).unwrap(), old);
        d.file = Some(valid_path.clone());
        assert!(d.settle());
        assert!(d.proof(3));
        let once = std::fs::read_to_string(&valid_path).unwrap();
        assert!(d.settle());
        assert_eq!(std::fs::read_to_string(&valid_path).unwrap(), once);
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn remapped_n_is_not_stolen_and_gate_is_modal() {
        use KeyCode::*;
        let mut p = super::super::load_play(&[], None).unwrap();
        p.home = true;
        p.controls.set(Bind::TownTalk, Some(KeyN), None).unwrap();
        assert_ne!(town_toggle(&p.controls), KeyN);
        p.town.dialog = Some(0);
        let toggle = town_toggle(&p.controls);
        let mut app = inputs(p);
        tap(&mut app, toggle);
        assert!(!app.world().resource::<ArenaPlay>().guardian_desk.open);
        app.world_mut().resource_mut::<ArenaPlay>().town.dialog = None;
        tap(&mut app, toggle);
        assert!(app.world().resource::<ArenaPlay>().guardian_desk.open);
        tap(&mut app, NumpadEnter);
        assert!(
            app.world()
                .resource::<ArenaPlay>()
                .guardian_desk
                .arena()
                .is_none()
        );
    }
    #[test]
    fn dispatcher_console_cue_and_live_action_share_the_remapped_key() {
        use KeyCode::*;
        let root = temp();
        let mut p = migrated(root.clone());
        let mut run = Run::from_guardian_trial(TrialId::Echo);
        let pos = run.guardian_consoles().into_iter().find(|c| c.order == 1).unwrap().at;
        (run.px, run.py) = pos;
        p.guardian_desk.arena = Some(Box::new(run));
        let mut a = vec![0; crate::hi_canvas::WIDTH * crate::hi_canvas::HEIGHT * 4];
        assert!(paint(&mut a, &p));
        p.controls.set(Bind::Interact, Some(F6), None).unwrap();
        assert_eq!(trial_interact_label(&p.controls), "F6");
        let mut b = vec![0; a.len()];
        assert!(paint(&mut b, &p));
        assert_ne!(a, b, "visible cue must change to the bound key");
        let mut app = inputs(p);
        let progress = |app: &App| app.world().resource::<ArenaPlay>()
            .guardian_desk.arena().unwrap().guardian_trial.unwrap().progress();
        tap(&mut app, KeyF);
        assert_eq!(progress(&app), 0);
        tap(&mut app, F6);
        assert_eq!(progress(&app), 1);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn malformed_sidecar_is_preserved_and_full_reset_picks_empty_generation() {
        let root = temp();
        let mut p = migrated(root.clone());
        let before = p.guardian_desk.file.clone().unwrap();
        std::fs::write(&before, "broken receipt line").unwrap();
        let bad = super::super::load_play(&[], Some(root.clone())).unwrap();
        assert!(bad.guardian_desk.read_blocked);
        assert_eq!(
            std::fs::read_to_string(&before).unwrap(),
            "broken receipt line"
        );
        super::super::start_full_game(&mut p).unwrap();
        assert_ne!(p.guardian_desk.file.as_ref(), Some(&before));
        assert!(!p.guardian_desk.durable.a.unlocked());
        assert_eq!(
            std::fs::read_to_string(&before).unwrap(),
            "broken receipt line"
        );
        std::fs::remove_dir_all(root).unwrap();
    }
}
