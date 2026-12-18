// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use crate::delve_runtime::{home, load_play, save_town, set_relay, set_roster, update};
use KeyCode::*;
use bevy::prelude::*;
use sparkshaft::{
    delve::Mode,
    story_act::{Relay, Witness},
    story_expeditions::{Episode, Phase},
};
use std::{fs, path::PathBuf, time::Duration};
fn game(p: ArenaPlay) -> App {
    let mut a = App::new();
    a.init_resource::<Time>()
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(p)
        .add_systems(Update, update);
    a
}
fn key(a: &mut App, k: Option<KeyCode>) {
    let mut keys = ButtonInput::default();
    if let Some(k) = k {
        keys.press(k);
    }
    a.insert_resource(keys);
    a.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_micros(16667));
    a.update();
}
fn p(a: &App) -> &ArenaPlay {
    a.world().resource::<ArenaPlay>()
}
fn move_town(a: &mut App) {
    for _ in 0..100 {
        if close(p(a)) {
            return;
        }
        let here = (p(a).town.x, p(a).town.y);
        key(
            a,
            Some(if (here.0 - SPOT.0).abs() > 3. {
                if here.0 < SPOT.0 {
                    ArrowRight
                } else {
                    ArrowLeft
                }
            } else if here.1 < SPOT.1 {
                ArrowDown
            } else {
                ArrowUp
            }),
        );
    }
    panic!(
        "cannot walk to real town lamp from {:?}",
        (p(a).town.x, p(a).town.y)
    );
}
fn frame(a: &App, name: &str) {
    if let Some(dir) = std::env::var_os("SPARK_INDEP_EPI_FRAME_DIR") {
        let mut out = vec![0; 1536 * 864 * 4];
        crate::town_paint::paint(&mut out, &p(a).town);
        paint(&mut out, p(a));
        fs::write(PathBuf::from(dir).join(format!("{name}.rgba")), out).unwrap();
    }
}
#[test]
fn remapped_outpost_lamp_after_real_v_victory_reload_and_full_reset_keeps_previous_profile() {
    let root = std::env::temp_dir().join(format!("spark-epilogue-indep-{}", std::process::id()));
    struct Clean(PathBuf);
    impl Drop for Clean {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fs::create_dir(&root).unwrap();
    let _cleanup = Clean(root.clone());
    let old_id = format!("{:056x}", 1);
    let profile = root.join("profiles-v1").join(old_id);
    fs::create_dir_all(&profile).unwrap();
    macro_rules! fixture {
        ($name:literal) => {
            include_bytes!(concat!("../../tests/fixtures/public-0.14-v8/", $name))
        };
    }
    let src = std::env::var_os("SPARK_OLD_EPI_PROFILE").map(PathBuf::from);
    let load = |name: &str, seeded: &[u8], per_profile: bool| -> Vec<u8> {
        if let Some(src) = &src {
            let path = if per_profile {
                src.join("profiles-v1").join(format!("{:056x}", 1)).join(name)
            } else {
                src.join(name)
            };
            fs::read(path).expect("provided legacy sample exists")
        } else {
            seeded.to_vec()
        }
    };
    for (n, bytes) in [
        ("active-game-v1.txt", fixture!("active-game-v1.txt").as_slice()),
        ("options-v1.txt", fixture!("options-v1.txt").as_slice()),
    ] {
        fs::write(root.join(n), load(n, bytes, false)).unwrap();
    }
    for (n, bytes) in [
        ("arena-checkpoint-v8.txt", fixture!("arena-checkpoint-v8.txt").as_slice()),
        ("town-profile-v1.txt", fixture!("town-profile-v1.txt").as_slice()),
        ("checkpoint-v2.txt", fixture!("checkpoint-v2.txt").as_slice()),
        ("story-act-v1.txt", fixture!("story-act-v1.txt").as_slice()),
    ] {
        fs::write(profile.join(n), load(n, bytes, true)).unwrap();
    }
    let mapped = String::from_utf8(load("controls-v1.txt", fixture!("controls-v1.txt"), false))
        .unwrap()
        .replace("town-talk:F", "town-talk:N")
        .replace("fork-interact:F", "fork-interact:U");
    fs::write(root.join("controls-v1.txt"), &mapped).unwrap();
    let arena = profile.join("arena-checkpoint-v8.txt");
    let baseline = fs::read(&arena).unwrap();
    let mut state = load_play(&[], Some(root.clone())).unwrap();
    assert!(state.title_resumable);
    assert!(set_relay(&mut state, Relay::Reported));
    assert!(set_roster(
        &mut state,
        Roster::Warned(Witness::Lamp, Recipient::Sonya)
    ));
    fs::write(profile.join(Episode::Echo.file()), Episode::Echo.encode()).unwrap();
    // Existing account progress is a fixture; never claim this test earned endless.
    state.town.descent.unlock();
    assert!(state.town.descent.record(11));
    save_town(&mut state);
    let mut a = game(load_play(&[], Some(root.clone())).unwrap());
    key(&mut a, Some(Enter));
    assert_eq!((p(&a).run.room, p(&a).run.run_seed), (9, 14));
    assert_eq!(
        p(&a).run.pending_case,
        Some(sparkshaft::delve::CaseReward::Spell(12))
    );
    {
        let mut p = a.world_mut().resource_mut::<ArenaPlay>();
        // Short alternate branch fixture: old real disk V8 stays in depth 9.
        p.run.resume_seeded(0, 0, 1, 817);
        p.run.mode = Mode::Fork;
        (p.run.px, p.run.py) = (192., 180.);
    }
    assert!(visible(p(&a)).is_none());
    key(&mut a, Some(KeyF));
    assert!(p(&a).story_page.is_none());
    key(&mut a, Some(KeyU));
    assert!(p(&a).story_page.is_some());
    key(&mut a, Some(Enter));
    assert_eq!(
        p(&a).story_battle.as_ref().unwrap().case.episode,
        Episode::Outpost
    );
    {
        let mut p = a.world_mut().resource_mut::<ArenaPlay>();
        // Accelerate the leg by removing two escorts, not the shielded target.
        p.run.enemies.truncate(1);
        (p.run.px, p.run.py) = (192., 174.);
    }
    for _ in 0..130 {
        let (x, y) = (p(&a).run.px, p(&a).run.py);
        if p(&a).story_battle.as_ref().unwrap().phase == Phase::Grounded {
            break;
        }
        key(
            &mut a,
            Some(if (267. - x).abs() > 4. {
                if x < 267. { KeyD } else { KeyA }
            } else {
                assert!(y > 82.);
                KeyW
            }),
        );
    }
    assert_eq!(p(&a).story_battle.as_ref().unwrap().phase, Phase::Grounded);
    {
        let mut p = a.world_mut().resource_mut::<ArenaPlay>();
        // Preserve a real final projectile, skip a human aim time sink.
        let e = &mut p.run.enemies[0];
        e.hp = 1;
        (p.run.px, p.run.py) = (192., 107.);
    }
    for _ in 0..75 {
        key(&mut a, Some(KeyJ));
        if p(&a).story_battle.as_ref().unwrap().phase == Phase::Won {
            break;
        }
    }
    assert_eq!(p(&a).story_battle.as_ref().unwrap().phase, Phase::Won);
    assert_eq!(
        fs::read_to_string(profile.join(Episode::Outpost.file())).unwrap(),
        Episode::Outpost.encode()
    );
    key(&mut a, Some(Enter));
    assert!(p(&a).story_exp.outpost_done);
    assert_eq!(fs::read(&arena).unwrap(), baseline);
    {
        let mut p = a.world_mut().resource_mut::<ArenaPlay>();
        home(&mut p, None);
    }
    move_town(&mut a);
    assert!(visible(p(&a)).is_some());
    frame(&a, "board-initial");
    key(&mut a, Some(KeyF));
    assert!(!profile.join(FILE).exists());
    key(&mut a, Some(KeyN));
    assert_eq!(p(&a).outpost_epilogue, Circuit::Bench);
    assert!(p(&a).town.message.unwrap().starts_with("СОНЯ:"));
    frame(&a, "bench-remap");

    let mut a = game(load_play(&[], Some(root.clone())).unwrap());
    assert_eq!(p(&a).outpost_epilogue, Circuit::Bench);
    assert_eq!(p(&a).town.descent.best, 11);
    key(&mut a, Some(Enter));
    assert_eq!((p(&a).run.room, p(&a).run.run_seed), (9, 14));
    key(&mut a, Some(Escape));
    assert_eq!(p(&a).run.mode, Mode::Pause);
    key(&mut a, Some(KeyH));
    assert!(p(&a).home);
    move_town(&mut a);
    key(&mut a, Some(KeyN));
    assert_eq!(p(&a).outpost_epilogue, Circuit::Board);
    assert_eq!(fs::read_to_string(profile.join(FILE)).unwrap(), BOARD);
    assert_eq!(fs::read(&arena).unwrap(), baseline);
    assert_eq!(p(&a).town.descent.best, 11);
    {
        let mut p = a.world_mut().resource_mut::<ArenaPlay>();
        let (x, y) = (
            sparkshaft::town::NPCS[0].x as f32,
            sparkshaft::town::NPCS[0].y as f32,
        );
        (p.town.x, p.town.y) = (x, y);
        p.town.near = Some(0);
    }
    key(&mut a, Some(KeyN));
    assert_eq!(p(&a).town.dialog, Some(0));
    key(&mut a, Some(Digit3));
    assert_eq!(p(&a).run.endless_floor, 1);
    assert_eq!(fs::read(&arena).unwrap(), baseline);
    assert_eq!(p(&a).town.descent.best, 11);

    let mut a = game(load_play(&[], Some(root.clone())).unwrap());
    key(&mut a, Some(KeyN));
    key(&mut a, Some(Enter));
    key(&mut a, Some(Escape));
    assert_eq!(crate::save_slots::active(&root).unwrap(), profile);
    key(&mut a, Some(KeyN));
    key(&mut a, Some(Enter));
    key(&mut a, Some(Enter));
    let current = crate::save_slots::active(&root).unwrap();
    assert_ne!(current, profile);
    assert_eq!(fs::read_to_string(profile.join(FILE)).unwrap(), BOARD);
    assert_eq!(fs::read(&arena).unwrap(), baseline);
    assert!(!current.join(FILE).exists());
    assert!(!current.join(Episode::Outpost.file()).exists());
    let mut fresh = load_play(&[], Some(root.clone())).unwrap();
    fresh.home = true;
    assert!(visible(&fresh).is_none() && !fresh.town.descent.unlocked);
    assert_eq!(
        fs::read_to_string(root.join("controls-v1.txt")).unwrap(),
        mapped
    );
}
