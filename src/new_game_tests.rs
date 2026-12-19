// SPDX-License-Identifier: GPL-3.0-only
//! Drive the real title input system without accessing the player's own HOME or display.
use super::*;
use KeyCode::*;
use std::{
    fs,
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};
struct Sandbox(PathBuf);
impl Sandbox {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let path = std::env::temp_dir().join(format!(
                "sparkshaft-reset-test-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                other => other.unwrap(),
            }
        }
    }
}
impl Drop for Sandbox {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
fn existing(base: &Path) {
    let mut p = load_play(&[], Some(base.into())).unwrap();
    p.town.profile.tokens = 150;
    p.town.profile.ranks = [3, 2];
    for id in 0..6 {
        p.town.profile.claim_contract(id, 1);
        p.town.hero.award_contract(id);
    }
    p.town.profile.claim_depth(48);
    p.town.descent.unlock();
    p.town.descent.record(26);
    p.town.hero.recognize_completion(true, 6, true);
    assert!(p.town.hero.choose_school(1));
    assert!(p.town.hero.learn(30));
    assert!(p.town.hero.equip(30, 0));
    p.town.artifacts.grant_contract(0);
    p.town.master.buy(0, &mut p.town.profile.tokens);
    p.town.master_built = 1;
    p.town.academy.claim(0);
    save_town(&mut p);
    let profile = p.profile_file.as_ref().unwrap();
    let data = fs::read_to_string(profile).unwrap();
    let old_body = data
        .lines()
        .take_while(|ln| !ln.starts_with("dp1 ") && !ln.starts_with("dp2 "))
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(profile, format!("{old_body}\n")).unwrap();
    p.options.adjust(0, 1);
    p.options.adjust(3, 1);
    p.options.adjust(4, 1);
    fs::write(base.join("options-v1.txt"), p.options.encode()).unwrap();
    let mut incumbent = Run::new();
    incumbent.resume_seeded(9, 0, 7, 192);
    incumbent.upgrade_kits = 3;
    incumbent.spare_guns[0] = Some(8);
    let arena = checkpoint(&incumbent);
    fs::write(base.join(crate::save_slots::ARENA), &arena).unwrap();
    let mut w: Vec<_> = arena.split_whitespace().collect();
    for slot in &mut w[19..23] {
        if *slot == "-" {
            *slot = "255";
        }
    }
    for (v, end) in [(1, 7), (2, 9), (3, 15), (4, 23), (5, 24), (6, 28), (7, 32)] {
        let data = format!("sparkshaft-arena-{v} {}\n", w[1..end].join(" "));
        assert!(decode_checkpoint(&data).is_some());
        fs::write(base.join(format!("arena-checkpoint-v{v}.txt")), data).unwrap();
    }
    let old = sparkshaft::game::Save {
        next: 12,
        ..default()
    }
    .encode();
    fs::write(base.join(crate::save_slots::CLASSIC), &old).unwrap();
    fs::write(
        base.join("checkpoint-v1.txt"),
        format!("sparkshaft-v1 6 0 0 {}\n", ["-1"; 16].join(" ")),
    )
    .unwrap();
    fs::write(
        base.join("profile-v1.txt"),
        "sparkshaft-profile-v1 34 3 1 11\n",
    )
    .unwrap();
    fs::write(base.join("other-game-note.txt"), "do not touch").unwrap();
}
fn app_for(base: &Path) -> App {
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(load_play(&[], Some(base.into())).unwrap())
        .add_systems(Update, update);
    app
}
fn tap(app: &mut App, key: KeyCode) {
    let mut keys = ButtonInput::default();
    keys.press(key);
    app.world_mut().insert_resource(keys);
    app.update();
}
fn fresh(t: &Town) {
    let initial = Town::default();
    assert_eq!(t.profile, initial.profile);
    assert_eq!(t.master, initial.master);
    assert_eq!(t.master_built, 0);
    assert_eq!(t.descent, initial.descent);
    assert_eq!(t.artifacts, initial.artifacts);
    assert_eq!(t.hero, initial.hero);
    assert_eq!(t.hero.level(), 1);
    assert_eq!(t.academy, initial.academy);
}
#[test]
fn title_new_game_cancel_confirm_relaunch_and_classic_start_clean() {
    let dir = Sandbox::new();
    let root = &dir.0;
    existing(root);
    let original_town = fs::read(root.join(crate::save_slots::TOWN)).unwrap();
    let original_options = fs::read(root.join("options-v1.txt")).unwrap();
    let (_, old_run, old_profile) = crate::load_classic(Some(root)).unwrap();
    assert_eq!(old_run.unwrap().next, 12);
    assert_eq!(old_profile.bank, 34);
    fs::remove_file(root.join(crate::save_slots::CLASSIC)).unwrap();
    assert_eq!(crate::load_classic(Some(root)).unwrap().1.unwrap().next, 12);
    let mut app = app_for(root);
    let before = app.world().resource::<ArenaPlay>();
    assert_eq!(before.town.hero.school, Some(1));
    let options = before.options;

    for k in [KeyN, Digit7, Enter, Escape] {
        tap(&mut app, k);
    }
    assert_eq!(crate::save_slots::active(root).unwrap(), *root);
    assert_eq!(
        fs::read(root.join(crate::save_slots::TOWN)).unwrap(),
        original_town
    );
    assert_eq!(
        app.world().resource::<ArenaPlay>().town.hero.school,
        Some(1)
    );
    assert_eq!(
        resume_checkpoint(&root.join(crate::save_slots::ARENA))
            .unwrap()
            .room,
        9
    );
    for k in [ArrowDown, Enter, Digit3, Enter] {
        tap(&mut app, k);
    }
    assert!(app.world().resource::<ArenaPlay>().difficulty_confirm);
    assert_eq!(crate::save_slots::active(root).unwrap(), *root);
    tap(&mut app, Enter);
    let p = app.world().resource::<ArenaPlay>();
    fresh(&p.town);
    assert!(!p.home);
    assert!(p.difficulty_open.is_none());
    assert_eq!(p.options, options);
    assert_eq!(
        (p.run.room, p.run.difficulty, p.run.upgrade_kits),
        (0, 1, 0)
    );
    assert_eq!(p.run.spare_guns, [None; 4]);
    let slot = crate::save_slots::active(root).unwrap();
    assert_ne!(slot, *root);
    assert_eq!(
        fs::read(root.join("options-v1.txt")).unwrap(),
        original_options
    );
    assert_eq!(
        fs::read(root.join(crate::save_slots::TOWN)).unwrap(),
        original_town
    );
    assert_eq!(
        fs::read_to_string(root.join("other-game-note.txt")).unwrap(),
        "do not touch"
    );
    let mut reloaded = app_for(root);
    tap(&mut reloaded, Enter);
    let p = reloaded.world().resource::<ArenaPlay>();
    fresh(&p.town);
    assert_eq!(p.options, options);
    assert_eq!((p.run.room, p.run.difficulty), (0, 1));
    let (_, cl_run, cl_profile) = crate::load_classic(Some(root)).unwrap();
    assert!(cl_run.is_none());
    assert_eq!(
        cl_profile.encode(),
        sparkshaft::campaign::Profile::default().encode()
    );
    fs::remove_file(slot.join(crate::save_slots::ARENA)).unwrap();
    assert!(
        !load_play(&[], Some(root.to_owned()))
            .unwrap()
            .title_resumable
    );
    let mut again = app_for(root);
    for k in [KeyN, Enter, Enter] {
        tap(&mut again, k);
    }
    assert_ne!(slot, crate::save_slots::active(root).unwrap());
}
#[test]
fn town_only_progress_still_requires_confirmation_and_failed_publish_keeps_it() {
    let dir = Sandbox::new();
    let root = &dir.0;
    existing(root);
    for version in 1..=7 {
        fs::remove_file(root.join(format!("arena-checkpoint-v{version}.txt"))).unwrap();
    }
    // The fixture's current checkpoint follows the production file constant.
    fs::remove_file(root.join(crate::save_slots::ARENA)).unwrap();
    let mut app = app_for(root);
    assert!(!app.world().resource::<ArenaPlay>().title_resumable);
    for k in [KeyN, Enter] {
        tap(&mut app, k);
    }
    assert!(app.world().resource::<ArenaPlay>().difficulty_confirm);
    // Simulate a commit-time write error, AFTER preparing an unpublished checkpoint.
    let tmp = root
        .join("active-game-v1.txt")
        .with_extension(format!("tmp-{}", std::process::id()));
    fs::write(&tmp, "occupied").unwrap();
    tap(&mut app, Enter);
    let p = app.world().resource::<ArenaPlay>();
    assert!(p.difficulty_error && p.difficulty_open.is_some());
    assert_eq!(p.town.hero.school, Some(1));
    assert_eq!(p.run.mode, Mode::Title);
    assert_eq!(crate::save_slots::active(root).unwrap(), *root);
    assert_eq!(fs::read_dir(root.join("profiles-v1")).unwrap().count(), 0);
    assert_eq!(fs::read_to_string(&tmp).unwrap(), "occupied");
    tap(&mut app, Escape);
    assert_eq!(
        load_play(&[], Some(root.clone())).unwrap().town.hero.school,
        Some(1)
    );
}
#[test]
fn normal_expedition_from_the_town_gate_preserves_metaprogression() {
    let dir = Sandbox::new();
    let root = &dir.0;
    existing(root);
    let mut app = app_for(root);
    {
        let mut p = app.world_mut().resource_mut::<ArenaPlay>();
        home(&mut p, None);
        p.town.x = NPCS[0].x as f32;
        p.town.y = NPCS[0].y as f32;
    }
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_secs_f32(1.0 / 60.));
    for k in [KeyF, Digit2, Digit2] {
        tap(&mut app, k);
    }
    assert!(matches!(
        app.world().resource::<ArenaPlay>().difficulty_open,
        Some(StartScope::Expedition)
    ));
    for k in [Digit2, Digit8, Enter, Enter] {
        tap(&mut app, k);
    }
    let p = app.world().resource::<ArenaPlay>();
    assert_eq!((p.run.room, p.run.difficulty), (0, 2));
    assert_eq!(p.town.hero.school, Some(1));
    assert!(p.town.descent.unlocked);
    assert_eq!(crate::save_slots::active(root).unwrap(), *root);
    let reloaded = load_play(&[], Some(root.clone())).unwrap();
    assert_eq!(reloaded.town.hero, p.town.hero);
    assert_eq!(reloaded.town.profile, p.town.profile);
}
#[test]
fn malformed_or_dangling_selector_never_falls_back_to_an_old_game() {
    let dir = Sandbox::new();
    let root = &dir.0;
    existing(root);
    let ptr = root.join("active-game-v1.txt");
    for invalid in ["../../elsewhere", &"f".repeat(56)] {
        fs::write(&ptr, invalid).unwrap();
        assert!(load_play(&[], Some(root.clone())).is_err());
        assert!(crate::load_classic(Some(root)).is_err());
    }
    fs::remove_file(&ptr).unwrap();
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(root.join("missing"), &ptr).unwrap();
        assert!(crate::save_slots::active(root).is_err());
    }
}
