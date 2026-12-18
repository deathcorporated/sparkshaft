// SPDX-License-Identifier: GPL-3.0-only
use super::acceptance_d::{keys, p, press, solve, tap, towards};
use super::*;
use bevy::prelude::{App, AppExit, Update};
use std::time::Duration;

#[test]
fn four_archive_victories_open_f_real_fixtures_with_rollback() {
    use KeyCode::*;
    let root = std::env::temp_dir().join(format!(
        "spark-workshop-f-{}-{}",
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
    for (index, id) in IdF::ALL.into_iter().enumerate() {
        tap(&mut a, desk);
        for _ in 0..if index == 0 { 3 } else { 0 } {
            tap(&mut a, ArrowRight);
        }
        for _ in 0..if index == 0 { 28 } else { 1 } {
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
    assert!(p(&a).master_c.sheet == Sheet::F);
    assert_eq!(p(&a).master_c.sheet_f.purse(), 124);
    tap(&mut a, NumpadEnter);
    tap(&mut a, Escape);
    assert_eq!(p(&a).master_c.sheet_f.purse(), 124);
    tap(&mut a, bench_key);
    for (n, id) in IdF::ALL.into_iter().enumerate() {
        if n > 0 {
            tap(&mut a, ArrowDown);
        }
        tap(&mut a, NumpadEnter);
        tap(&mut a, NumpadEnter);
        assert_eq!(p(&a).master_c.sheet_f.status(id), "ЧЕРТЁЖ");
    }
    assert_eq!(p(&a).master_c.sheet_f.purse(), 32);
    assert_eq!(p(&a).town.profile, town_balance);
    let mut frame = vec![0; crate::hi_canvas::WIDTH * crate::hi_canvas::HEIGHT * 4];
    paint(&mut frame, p(&a));
    assert!(
        frame
            .chunks_exact(4)
            .any(|px| px == [0xf5, 0xdd, 0xb7, 255])
    );
    if let Some(dir) = std::env::var_os("SPARK_WORKSHOP_F_FRAME_DIR") {
        std::fs::write(PathBuf::from(dir).join("masterwork-f-market.rgba"), frame).unwrap();
    }
    tap(&mut a, Escape);
    let denied = root.join("forbidden-write-directory");
    std::fs::create_dir(&denied).unwrap();
    for (n, id) in IdF::ALL.into_iter().enumerate() {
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
                state.master_c.sheet_f.path = Some(denied.clone());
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
            assert_eq!(p(&a).master_c.sheet_f.status(id), "ЧЕРТЁЖ");
            a.world_mut()
                .resource_mut::<ArenaPlay>()
                .master_c
                .sheet_f
                .path = Some(root.join(sheet_f::FILE));
        }
        tap(&mut a, NumpadEnter);
        tap(&mut a, NumpadEnter);
        assert_eq!(p(&a).run.fusion.remaining(), old - 1);
        assert_eq!(p(&a).run.workshop_f.selected(), Some(id));
        tap(&mut a, Escape);
    }
    // Production Update with a disposable cleared fixture map: real F opens
    // steam, waiting lets the warning pass, then F + Up rotates the same strip.
    {
        let mut state = a.world_mut().resource_mut::<ArenaPlay>();
        state.run.resume_seeded(1, 0, 1, 327);
        state.run.layout.cover.clear();
        state.run.props = vec![sparkshaft::delve::Prop {
            x: 198.,
            y: 125.,
            kind: sparkshaft::delve::VENT,
            spent: false,
            fuse: 0,
        }];
        (state.run.px, state.run.py) = (180., 125.);
        let state = &mut *state;
        state.master_c.apply(&mut state.run);
    }
    tap(&mut a, KeyF);
    for _ in 0..36 {
        press(&mut a, &[]);
    }
    let n = p(&a).run.props[0].fuse;
    assert!((1..=sparkshaft::delve::VENT_ACTIVE).contains(&n));
    press(&mut a, &[KeyF, ArrowUp]);
    assert_eq!(p(&a).run.workshop_f_vent_normal(0), (0., -1.));
    assert!(p(&a).run.props[0].fuse < n);
    let mut floor = vec![0; crate::hi_canvas::WIDTH * crate::hi_canvas::HEIGHT * 4];
    super::super::delve_paint::paint_adjusted(&mut floor, &p(&a).run, false);
    combat(&mut floor, p(&a));
    if let Some(dir) = std::env::var_os("SPARK_WORKSHOP_F_FRAME_DIR") {
        std::fs::write(PathBuf::from(dir).join("masterwork-f-vent.rgba"), floor).unwrap();
    }
    let resumed = Session::load(Some(&root.join(crate::save_slots::ARENA)));
    assert_eq!(resumed.sheet_f.purse(), 32);
    let mut r = Run::new();
    r.resume_seeded(29, 0, 1, 327);
    assert!(r.fusion.open(30, false, false));
    resumed.apply(&mut r);
    assert_eq!(r.fusion.remaining(), 1);
    assert_eq!(r.workshop_f.selected(), Some(IdF::Vent));
    {
        let mut state = a.world_mut().resource_mut::<ArenaPlay>();
        super::super::start_full_game(&mut state).unwrap();
        assert_eq!(state.master_c.sheet_f.purse(), 0);
        assert!(!state.master_c.sheet_f.equipped());
    }
    assert!(root.join(sheet_f::FILE).is_file());
    std::fs::remove_dir_all(root).unwrap();
}
