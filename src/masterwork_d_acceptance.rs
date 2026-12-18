// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use bevy::prelude::{App, AppExit, Update};
use sparkshaft::delve::guardian_programs::{Mechanic::*, Phase, Seal, protocol};
use std::time::Duration;

pub(super) fn p(a: &App) -> &ArenaPlay {
    a.world().resource::<ArenaPlay>()
}
pub(super) fn press(a: &mut App, keys: &[KeyCode]) {
    let mut b = a.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    b.reset_all();
    for &k in keys {
        b.press(k);
    }
    a.update();
}
pub(super) fn tap(a: &mut App, key: KeyCode) {
    press(a, &[key]);
    press(a, &[]);
}
pub(super) fn select_sheet(a: &mut App, sheet: Sheet) {
    for _ in Sheet::ALL {
        if p(a).master_c.sheet == sheet {
            return;
        }
        tap(a, KeyCode::ArrowRight);
    }
    assert!(p(a).master_c.sheet == sheet);
}
pub(super) fn towards(a: (f32, f32), b: (f32, f32), tol: f32) -> (i8, i8) {
    let (x, y) = (b.0 - a.0, b.1 - a.1);
    if x.hypot(y) <= tol {
        return (0, 0);
    }
    let oct = std::f32::consts::FRAC_PI_4;
    let a = (y.atan2(x) / oct).round() * oct;
    (a.cos().round() as i8, a.sin().round() as i8)
}
pub(super) fn keys(m: (i8, i8), aim: (i8, i8)) -> Vec<KeyCode> {
    use KeyCode::*;
    let mut s = Vec::new();
    for (n, a, b) in [
        (m.0, KeyA, KeyD),
        (m.1, KeyW, KeyS),
        (aim.0, ArrowLeft, ArrowRight),
        (aim.1, ArrowUp, ArrowDown),
    ] {
        if n < 0 {
            s.push(a)
        } else if n > 0 {
            s.push(b)
        }
    }
    s
}
pub(super) fn solve(a: &mut App, id: u8) {
    use KeyCode::*;
    let spec = protocol(u16::from(id)).unwrap();
    for _ in 0..1600 {
        let r = p(a).guardian_desk.arena().unwrap();
        let e = r.guardian_program.unwrap();
        if !e.sealed {
            return;
        }
        let here = (r.px, r.py);
        let mut mv = (0, 0);
        let mut aim = (0, 0);
        let mut special = None;
        if let Some(c) = e.cue {
            match c.phase {
                Phase::Tell | Phase::Live => match c.kind {
                    Noise | Brake | Counterflow => {}
                    WeaponScan if r.active_gun_id() == c.item => special = Some(Tab),
                    WeaponScan => {}
                    Orientation => aim = towards(here, c.pin, 0.5),
                    Airlock | Dwell => mv = towards(here, c.pin, 8.),
                    Sump => {
                        let dst = (if c.point.0 >= 192. { 166. } else { 222. }, here.1);
                        mv = towards(here, dst, 9.);
                    }

                    Memory if c.phase == Phase::Tell && c.tick >= 44 => {
                        let goal = (
                            if c.history[2].0 >= 192. { 147. } else { 235. },
                            c.history[2].1,
                        );
                        mv = towards(here, goal, 8.);
                    }
                    Memory => {}
                    Baffle => {
                        let bore = (c.pin.0, c.pin.1 + 48.);
                        mv = towards(here, bore, 5.);
                        if (here.0 - bore.0).hypot(here.1 - bore.1) < 6. && !c.marked {
                            aim = (0, -1);
                            special = Some(KeyJ);
                        }
                    }
                    HaulTether => {
                        let side = if c.pin.0 > c.point.0 { -1. } else { 1. };
                        let x = (c.point.0 + side * 62.).clamp(25., 356.);
                        mv = towards(here, (x, 179.), 7.);
                    }
                    SteppingStones => {
                        let goal = if c.phase == Phase::Live && c.tick >= 8 {
                            (224., 136.)
                        } else {
                            c.pin
                        };
                        mv = towards(here, goal, 6.);
                    }
                    n => panic!("unexpected archive mechanic {n:?}"),
                },
                Phase::Rest if e.lock_ready() => match spec.seal {
                    Seal::Sequence => {}
                    Seal::Brace | Seal::Bond => {
                        mv = towards(here, spec.lock, 9.);
                        if spec.seal == Seal::Bond
                            && (here.0 - spec.lock.0).hypot(here.1 - spec.lock.1) < 13.
                        {
                            special = Some(KeyF);
                        }
                    }
                    Seal::Swap => special = Some(Tab),
                    Seal::Withdraw => {
                        let dst = (
                            if spec.lock.0 >= 192. {
                                spec.lock.0 - 60.
                            } else {
                                spec.lock.0 + 60.
                            },
                            here.1,
                        );
                        mv = towards(here, dst, 3.);
                    }
                    Seal::Aim => {
                        if (here.0 - spec.lock.0).hypot(here.1 - spec.lock.1) > 57. {
                            mv = towards(here, spec.lock, 50.);
                        }
                        aim = towards(here, spec.lock, 0.5);
                    }
                },
                _ => {}
            }
        }
        let mut k = keys(mv, aim);
        k.extend(special);
        press(a, &k);
    }
    panic!(
        "shield stayed closed for {id} at {:?}",
        p(a).guardian_desk.arena().unwrap().guardian_program
    );
}

#[test]
fn four_actual_shield_routes_to_once_only_d_workshop_crafts() {
    use KeyCode::*;
    let root = std::env::temp_dir().join(format!(
        "spark-workshop-d-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&root).unwrap();
    let mut state = super::super::load_play(&[], Some(root.clone())).unwrap();
    state.town.hero.award_campaign(1, false, false);
    super::super::save_town(&mut state);
    state = super::super::load_play(&[], Some(root.clone())).unwrap();
    state.home = true;
    let town_balance = state.town.profile.clone();
    let desk = super::super::guardian_desk_runtime::town_toggle(&state.controls);
    let bench_key = key(&state.controls);
    let mut a = App::new();
    a.add_plugins(bevy::time::TimePlugin)
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::from_nanos(16_666_667),
        ))
        .insert_resource(ButtonInput::<KeyCode>::default())
        .insert_resource(state)
        .add_message::<AppExit>()
        .add_systems(Update, super::super::update);
    for (index, id) in IdD::ALL.into_iter().enumerate() {
        tap(&mut a, desk);
        for _ in 0..if index == 0 { 3 } else { 0 } {
            tap(&mut a, ArrowRight);
        }
        for _ in 0..if index == 0 { 20 } else { 1 } {
            tap(&mut a, ArrowDown);
        }
        tap(&mut a, NumpadEnter);
        {
            let mut state = a.world_mut().resource_mut::<ArenaPlay>();
            let r = state.guardian_desk.fixture_arena_mut();
            assert_eq!(r.guardian_program.unwrap().key, u16::from(id.spec().proof));
            // Only shortening the health tail. Never edit lock state, phase, positions or receipts.
            r.enemies[0].hp = 1;
        }
        solve(&mut a, id.spec().proof);
        for _ in 0..140 {
            if p(&a).guardian_desk.proof(id.spec().proof) {
                break;
            }
            let r = p(&a).guardian_desk.arena().unwrap();
            let here = (r.px, r.py);
            let foe = (r.enemies[0].x, r.enemies[0].y);
            let mut k = keys(towards(here, (foe.0, 145.), 4.), towards(here, foe, 0.5));
            k.push(KeyJ);
            press(&mut a, &k);
        }
        assert!(p(&a).guardian_desk.proof(id.spec().proof));
        tap(&mut a, NumpadEnter);
    }
    {
        let mut state = a.world_mut().resource_mut::<ArenaPlay>();
        (state.town.x, state.town.y) = (233., 85.);
    }
    tap(&mut a, bench_key);
    tap(&mut a, ArrowRight);
    tap(&mut a, ArrowRight);
    assert!(p(&a).master_c.sheet == Sheet::D);
    assert_eq!(p(&a).master_c.sheet_d.purse(), 120);
    tap(&mut a, NumpadEnter);
    tap(&mut a, Escape);
    assert_eq!(p(&a).master_c.sheet_d.purse(), 120);
    tap(&mut a, bench_key);
    for (n, id) in IdD::ALL.into_iter().enumerate() {
        if n > 0 {
            tap(&mut a, ArrowDown);
        }
        tap(&mut a, NumpadEnter);
        tap(&mut a, NumpadEnter);
        assert_eq!(p(&a).master_c.sheet_d.status(id), "ЧЕРТЁЖ");
    }
    assert_eq!(p(&a).master_c.sheet_d.purse(), 34);
    assert_eq!(p(&a).town.profile, town_balance);
    let mut frame = vec![0; crate::hi_canvas::WIDTH * crate::hi_canvas::HEIGHT * 4];
    paint(&mut frame, p(&a));
    assert!(
        frame
            .chunks_exact(4)
            .any(|px| px == [0xf5, 0xdd, 0xb7, 255])
    );
    if let Some(dir) = std::env::var_os("SPARK_WORKSHOP_D_FRAME_DIR") {
        std::fs::write(PathBuf::from(dir).join("masterwork-d-market.rgba"), frame).unwrap();
    }
    tap(&mut a, Escape);
    let denied = root.join("forbidden-write-directory");
    std::fs::create_dir(&denied).unwrap();
    for (n, id) in IdD::ALL.into_iter().enumerate() {
        let depth = if n < 2 { 18 } else { 30 };
        {
            let mut state = a.world_mut().resource_mut::<ArenaPlay>();
            state.home = false;
            state.run.resume_seeded(depth - 1, 0, 1, 327);
            state.run.mode = Mode::Fork;
            state.run.bench_ui = true;
            assert!(state.run.fusion.open(depth, false, false));
            let state = &mut *state;
            state.master_c.apply(&mut state.run);
            if n == 0 {
                state.master_c.sheet_d.path = Some(denied.clone());
            }
        }
        let old = p(&a).run.fusion.remaining();
        tap(&mut a, bench_key);
        for _ in 0..4 {
            if p(&a).master_c.cursor == n {
                break;
            }
            tap(&mut a, ArrowDown);
        }
        if n == 0 {
            tap(&mut a, NumpadEnter);
            tap(&mut a, NumpadEnter);
            assert_eq!(p(&a).run.fusion.remaining(), old);
            assert_eq!(p(&a).master_c.sheet_d.status(id), "ЧЕРТЁЖ");
            a.world_mut()
                .resource_mut::<ArenaPlay>()
                .master_c
                .sheet_d
                .path = Some(root.join(sheet_d::FILE));
        }
        tap(&mut a, NumpadEnter);
        tap(&mut a, NumpadEnter);
        assert_eq!(p(&a).run.fusion.remaining(), old - 1);
        assert_eq!(p(&a).run.workshop_d.selected(), Some(id));
        tap(&mut a, Escape);
    }
    let resumed = Session::load(Some(&root.join(crate::save_slots::ARENA)));
    assert_eq!(resumed.sheet_d.purse(), 34);
    let mut r = Run::new();
    r.resume_seeded(29, 0, 1, 327);
    assert!(r.fusion.open(30, false, false));
    resumed.apply(&mut r);
    assert_eq!(r.fusion.remaining(), 1);
    assert_eq!(r.workshop_d.selected(), Some(IdD::Delay));
    {
        let mut state = a.world_mut().resource_mut::<ArenaPlay>();
        super::super::start_full_game(&mut state).unwrap();
        assert_eq!(state.master_c.sheet_d.purse(), 0);
        assert!(!state.master_c.sheet_d.equipped());
    }
    assert!(root.join(sheet_d::FILE).is_file());
    std::fs::remove_dir_all(root).unwrap();
}
