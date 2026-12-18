// SPDX-License-Identifier: GPL-3.0-only
//! Synthetic V9 fixture and real title/Fork/keyboard entrypoints, no actual player data.
use super::*;
use KeyCode::*;
use sparkshaft::delve_forge::{FusedGun, Weapon};
use std::{fs, path::Path};
fn tap(app: &mut App, k: KeyCode) {
    let mut keys = ButtonInput::default();
    keys.press(k);
    app.world_mut().insert_resource(keys);
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_micros(16667));
    app.update();
}
fn p(app: &App) -> &ArenaPlay {
    app.world().resource::<ArenaPlay>()
}
fn app(root: &Path) -> App {
    let mut a = App::new();
    a.init_resource::<Time>()
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(load_play(&[], Some(root.into())).unwrap())
        .add_systems(Update, update);
    a
}
fn near(a: &mut App) {
    let mut p = a.world_mut().resource_mut::<ArenaPlay>();
    (p.run.px, p.run.py) = p.run.case_spot();
}
#[test]
fn id_280_cache_with_remapped_controls_and_relic_keeps_pending_on_write_failure() {
    let root = std::env::temp_dir().join(format!("spark-cache-retry-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    struct Cleanup(PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let _cleanup = Cleanup(root.clone());
    let old_id = "00000000000000000000000000000000000000000000000000000001";
    let old = root.join("profiles-v1").join(old_id);
    fs::create_dir_all(&old).unwrap();
    fs::write(root.join("active-game-v1.txt"), format!("{old_id}\n")).unwrap();
    let mut controls = Controls::default();
    controls
        .set(crate::controls::Action::ArtifactRemove, Some(KeyC), None)
        .unwrap();
    controls
        .set(crate::controls::Action::ForkInteract, Some(KeyU), None)
        .unwrap();
    controls
        .set(crate::controls::Action::SwitchWeapon, Some(F9), None)
        .unwrap();
    let controls = controls.encode();
    fs::write(root.join("controls-v1.txt"), &controls).unwrap();
    let options = sparkshaft::options::Options {
        reduced: true,
        music: 17,
        ..Default::default()
    }
    .encode();
    fs::write(root.join("options-v1.txt"), &options).unwrap();
    let classic = sparkshaft::game::Save {
        next: 12,
        ..Default::default()
    }
    .encode();
    fs::write(old.join(crate::save_slots::CLASSIC), &classic).unwrap();
    let mut r = Run::new();
    r.resume_seeded(7, 0, 1, 11);
    assert_eq!(r.mode, Mode::Fork);
    assert!(r.has_case());
    r.fusion.slots = [
        Some(FusedGun {
            weapon: Weapon::Fan,
            patterns: 3,
            relics: 0,
        }),
        None,
    ];
    assert!(r.fusion.open(2, true, false));
    let relic = sparkshaft::delve_forge::Item::RingEtching;
    assert!(r.fusion.award_relic(relic));
    r.fusion.fuse_relic(0, relic).unwrap();
    r.fusion.leave();
    let twin = (3..18)
        .find(|&i| {
            sparkshaft::gun_catalog::GUNS[i].chassis == sparkshaft::gun_catalog::GUNS[18].chassis
        })
        .unwrap() as u16;
    r.gun_ids = [0, 18, 2];
    r.equipped_gun_models = [Some([0, 18, 2]), None];
    assert!(r.place_found_gun(twin));
    let model_arrays = [r.equipped_models(0), r.equipped_models(1)];
    assert_eq!(r.fusion.slots[0].unwrap().weapon, Weapon::Fan);
    assert_ne!(
        r.fusion.slots[0].unwrap().weapon,
        r.fusion.slots[1].unwrap().weapon
    );
    assert_eq!(
        sparkshaft::gun_catalog::GUNS[usize::from(twin)].chassis,
        sparkshaft::gun_catalog::GUNS[18].chassis
    );
    r.pending_case = Some(CaseReward::Gun(280));
    r.spare_guns = [Some(3), Some(4), Some(5), Some(7)];
    let v9 = old.join(crate::save_slots::ARENA);
    let full = checkpoint(&r);
    assert_eq!(checkpoint(&decode_checkpoint(&full).unwrap()), full);
    fs::write(&v9, &full).unwrap();
    let mut first = app(&root);
    tap(&mut first, Enter);
    near(&mut first);
    tap(&mut first, KeyF);
    assert!(
        p(&first).loot_toast.is_none(),
        "old F no longer owns opening"
    );
    tap(&mut first, KeyU);
    assert!(p(&first).run.pending_case == Some(CaseReward::Gun(280)) && !p(&first).run.case_taken);
    assert_eq!(
        p(&first).loot_toast.unwrap().outcome,
        crate::case_toast::Outcome::Full
    );
    assert_eq!(fs::read_to_string(&v9).unwrap(), full);
    // Create second precondition as a separate valid disk snapshot: one bag cell is free.
    // The actions following this controlled setup use actual App::update inputs.
    r.spare_guns[0] = None;
    let ready = checkpoint(&r);
    fs::write(&v9, &ready).unwrap();
    let mut player = app(&root);
    tap(&mut player, Enter);
    near(&mut player);
    let before = p(&player).run.active_gun_id();
    tap(&mut player, F9);
    assert_ne!(p(&player).run.active_gun_id(), before);
    tap(&mut player, KeyU);
    assert!(p(&player).run.case_taken && p(&player).run.pending_case.is_none());
    assert_eq!(
        p(&player)
            .run
            .spare_guns
            .iter()
            .filter(|n| **n == Some(280))
            .count(),
        1
    );
    let assigned = fs::read_to_string(&v9).unwrap();
    let mut second = app(&root);
    tap(&mut second, Enter);
    assert_eq!(
        p(&second)
            .run
            .spare_guns
            .iter()
            .filter(|n| **n == Some(280))
            .count(),
        1
    );
    assert_eq!(p(&second).run.fusion.slots[0].unwrap().relics, 1);
    assert_eq!(p(&second).run.fusion.slots[1].unwrap().relics, 0);
    assert_eq!(p(&second).run.equipped_models(0), model_arrays[0]);
    assert_eq!(p(&second).run.equipped_models(1), model_arrays[1]);
    near(&mut second);
    tap(&mut second, KeyU);
    assert_eq!(
        p(&second)
            .run
            .spare_guns
            .iter()
            .filter(|n| **n == Some(280))
            .count(),
        1
    );
    let mut fresh = app(&root);
    for k in [KeyN, Enter, Enter] {
        tap(&mut fresh, k);
    }
    let active = crate::save_slots::active(&root).unwrap();
    assert_ne!(active, old);
    assert_eq!(p(&fresh).run.room, 0);
    assert_eq!(p(&fresh).run.spare_guns, [None; 4]);
    assert!(p(&fresh).run.pending_case.is_none());
    assert_eq!(fs::read_to_string(&v9).unwrap(), assigned);
    assert_eq!(
        fs::read_to_string(old.join(crate::save_slots::CLASSIC)).unwrap(),
        classic
    );
    assert_eq!(
        fs::read_to_string(root.join("controls-v1.txt")).unwrap(),
        controls
    );
    assert_eq!(
        fs::read_to_string(root.join("options-v1.txt")).unwrap(),
        options
    );
    println!(
        "PASS normal V9: repeated title Continue, remapped U/F9, full→open fixed 280, no duplicate, both same-chassis hands and local relic survive, fresh profile retires old V9 and Classic without changing controls/options"
    );
    let fail = root.join("intentional-write-failure");
    fs::create_dir_all(&fail).unwrap();
    let path = fail.join(crate::save_slots::ARENA);
    fs::write(&path, &ready).unwrap();
    fs::write(fail.join("controls-v1.txt"), controls).unwrap();
    fs::write(fail.join("options-v1.txt"), options).unwrap();
    let mut failed = app(&fail);
    tap(&mut failed, Enter);
    near(&mut failed);
    let backup = path.with_extension("qa-original");
    fs::rename(&path, &backup).unwrap();
    fs::create_dir(&path).unwrap(); // force atomic rename failure; do not alter saved bytes
    tap(&mut failed, KeyU);
    assert_eq!(
        p(&failed).loot_toast.unwrap().outcome,
        crate::case_toast::Outcome::WriteFailed
    );
    assert!(!p(&failed).run.case_taken && !p(&failed).run.spare_guns.contains(&Some(280)));
    assert_eq!(p(&failed).run.pending_case, Some(CaseReward::Gun(280)));
    assert!(!p(&failed).cues.contains(&"upgrade"));
    fs::remove_dir(&path).unwrap();
    fs::rename(&backup, &path).unwrap();
    let mut again = app(&fail);
    tap(&mut again, Enter);
    assert!(!p(&again).run.case_taken && !p(&again).run.spare_guns.contains(&Some(280)));
    assert_eq!(p(&again).run.pending_case, Some(CaseReward::Gun(280)));
    tap(&mut failed, KeyU);
    assert_eq!(
        p(&failed).loot_toast.unwrap().outcome,
        crate::case_toast::Outcome::Received
    );
    assert!(p(&failed).run.case_taken && p(&failed).run.spare_guns.contains(&Some(280)));
    let mut retried = app(&fail);
    tap(&mut retried, Enter);
    assert!(p(&retried).run.case_taken && p(&retried).run.spare_guns.contains(&Some(280)));
    println!(
        "PASS V9 blocked rename: no false Received, no cue/item/closed case, same pending 280; immediate retry through remapped U commits exactly once and Continue restores"
    );
}

#[test]
fn coupler_write_failure_keeps_kits_gear_and_fixed_item_then_remapped_retry_commits_once() {
    let root = std::env::temp_dir().join(format!("spark-coupler-retry-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    struct Cleanup(PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let _cleanup = Cleanup(root.clone());
    let mut controls = Controls::default();
    controls
        .set(crate::controls::Action::ForkInteract, Some(KeyU), None)
        .unwrap();
    fs::write(root.join("controls-v1.txt"), controls.encode()).unwrap();
    let options = sparkshaft::options::Options {
        reduced: true,
        ..Default::default()
    };
    fs::write(root.join("options-v1.txt"), options.encode()).unwrap();

    let mut r = Run::new();
    r.resume_seeded(7, 0, 1, 11);
    assert_eq!(r.mode, Mode::Fork);
    assert!(r.has_case());
    r.field_crate_taken = true;
    r.spare_guns[1] = Some(280);
    r.upgrade_kits = 2;
    r.pending_case = Some(CaseReward::Coupler);
    let original = checkpoint(&r);
    assert!(original.starts_with("sparkshaft-arena-9 "));
    let case_file = root.join(crate::save_slots::ARENA);
    fs::write(&case_file, &original).unwrap();

    let mut a = app(&root);
    tap(&mut a, Enter);
    near(&mut a);
    let gear = |run: &Run| (run.fusion.slots, run.spare_guns, run.spare_gun_meta);
    let before = gear(&p(&a).run);
    assert_eq!(before.1[1], Some(280));
    assert_eq!(p(&a).run.upgrade_kits, 2);
    let occupied_temp = case_file.with_extension(format!("tmp-{}", std::process::id()));
    fs::write(&occupied_temp, "simulate create_new failure").unwrap();

    tap(&mut a, KeyU);
    let failed = p(&a);
    let toast = failed.loot_toast.unwrap();
    assert_eq!(toast.item, crate::case_toast::Item::Coupler);
    assert_eq!(toast.outcome, crate::case_toast::Outcome::WriteFailed);
    assert_eq!(failed.run.upgrade_kits, 2);
    assert_eq!(gear(&failed.run), before);
    assert_eq!(failed.run.pending_case, Some(CaseReward::Coupler));
    assert!(!failed.run.case_taken && !failed.cues.contains(&"upgrade"));
    assert_eq!(fs::read_to_string(&case_file).unwrap(), original);
    assert_eq!(
        fs::read_to_string(&occupied_temp).unwrap(),
        "simulate create_new failure"
    );

    fs::remove_file(&occupied_temp).unwrap();
    tap(&mut a, KeyU);
    assert_eq!(
        p(&a).loot_toast.unwrap().outcome,
        crate::case_toast::Outcome::Received
    );
    assert!(p(&a).run.case_taken && p(&a).run.pending_case.is_none());
    assert_eq!(p(&a).run.upgrade_kits, 3);
    assert_eq!(gear(&p(&a).run), before);
    let committed = fs::read(&case_file).unwrap();
    tap(&mut a, KeyU);
    tap(&mut a, KeyU);
    assert_eq!(p(&a).run.upgrade_kits, 3);
    assert_eq!(fs::read(&case_file).unwrap(), committed);

    let mut reloaded = app(&root);
    tap(&mut reloaded, Enter);
    near(&mut reloaded);
    tap(&mut reloaded, KeyU);
    assert_eq!(p(&reloaded).run.upgrade_kits, 3);
    assert!(p(&reloaded).run.case_taken && p(&reloaded).run.pending_case.is_none());
    assert_eq!(gear(&p(&reloaded).run), before);
    assert_eq!(fs::read(&case_file).unwrap(), committed);
}
