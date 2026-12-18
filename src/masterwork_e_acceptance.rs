// SPDX-License-Identifier: GPL-3.0-only
use super::acceptance_d::{keys, p, press, solve, tap, towards};
use super::*;
use bevy::prelude::{App, AppExit, Update};
use std::time::Duration;

#[test]
fn four_archive_elites_lead_to_real_e_fabrication_with_once_only_payout() {
    use KeyCode::*;
    let root = std::env::temp_dir().join(format!(
        "spark-workshop-e-{}-{}",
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
    for (index, id) in IdE::ALL.into_iter().enumerate() {
        tap(&mut a, desk);
        for _ in 0..if index == 0 { 3 } else { 0 } {
            tap(&mut a, ArrowRight);
        }
        for _ in 0..if index == 0 { 24 } else { 1 } {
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
    tap(&mut a, ArrowLeft);
    tap(&mut a, ArrowLeft);
    assert!(p(&a).master_c.sheet == Sheet::E);
    assert_eq!(p(&a).master_c.sheet_e.purse(), 124);
    tap(&mut a, NumpadEnter);
    tap(&mut a, Escape);
    assert_eq!(p(&a).master_c.sheet_e.purse(), 124);
    tap(&mut a, bench_key);
    for (n, id) in IdE::ALL.into_iter().enumerate() {
        if n > 0 {
            tap(&mut a, ArrowDown);
        }
        tap(&mut a, NumpadEnter);
        tap(&mut a, NumpadEnter);
        assert_eq!(p(&a).master_c.sheet_e.status(id), "ЧЕРТЁЖ");
    }
    assert_eq!(p(&a).master_c.sheet_e.purse(), 29);
    assert_eq!(p(&a).town.profile, town_balance);
    let mut frame = vec![0; crate::hi_canvas::WIDTH * crate::hi_canvas::HEIGHT * 4];
    paint(&mut frame, p(&a));
    assert!(
        frame
            .chunks_exact(4)
            .any(|px| px == [0xf5, 0xdd, 0xb7, 255])
    );
    if let Some(dir) = std::env::var_os("SPARK_WORKSHOP_E_FRAME_DIR") {
        std::fs::write(PathBuf::from(dir).join("masterwork-e-market.rgba"), frame).unwrap();
    }
    tap(&mut a, Escape);
    let denied = root.join("forbidden-write-directory");
    std::fs::create_dir(&denied).unwrap();
    for (n, id) in IdE::ALL.into_iter().enumerate() {
        let depth = [18, 30, 30, 42][n];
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
                state.master_c.sheet_e.path = Some(denied.clone());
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
            assert_eq!(p(&a).master_c.sheet_e.status(id), "ЧЕРТЁЖ");
            a.world_mut()
                .resource_mut::<ArenaPlay>()
                .master_c
                .sheet_e
                .path = Some(root.join(sheet_e::FILE));
        }
        tap(&mut a, NumpadEnter);
        tap(&mut a, NumpadEnter);
        assert_eq!(p(&a).run.fusion.remaining(), old - 1);
        assert_eq!(p(&a).run.workshop_e.selected(), Some(id));
        tap(&mut a, Escape);
    }
    let resumed = Session::load(Some(&root.join(crate::save_slots::ARENA)));
    assert_eq!(resumed.sheet_e.purse(), 29);
    let mut r = Run::new();
    r.resume_seeded(29, 0, 1, 327);
    assert!(r.fusion.open(30, false, false));
    resumed.apply(&mut r);
    assert_eq!(r.fusion.remaining(), 1);
    assert_eq!(r.workshop_e.selected(), Some(IdE::Arc));
    {
        let mut state = a.world_mut().resource_mut::<ArenaPlay>();
        super::super::start_full_game(&mut state).unwrap();
        assert_eq!(state.master_c.sheet_e.purse(), 0);
        assert!(!state.master_c.sheet_e.equipped());
    }
    assert!(root.join(sheet_e::FILE).is_file());
    std::fs::remove_dir_all(root).unwrap();
}
