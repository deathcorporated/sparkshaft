// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use crate::controls::{Action, Controls};
use KeyCode::*;
use sparkshaft::delve::melee::MeleeId;

fn frame(a: &mut App, k: Option<KeyCode>) {
    let mut b = ButtonInput::default();
    if let Some(k) = k {
        b.press(k);
    }
    a.insert_resource(b);
    a.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_micros(16667));
    a.update();
}
fn key(a: &mut App, k: KeyCode) {
    frame(a, Some(k));
}
fn p(a: &App) -> &ArenaPlay {
    a.world().resource::<ArenaPlay>()
}
fn app(controls: Controls, field: bool, second: bool) -> App {
    let mut p = load_play(&[], None).unwrap();
    p.controls = controls;
    p.run.resume_seeded(if field { 5 } else { 0 }, 0, 1, 13);
    p.run.melee_loadout = Some(MeleeId::Damper);
    p.run.melee_secondary = second.then_some(MeleeId::RushDrill);
    assert_eq!(p.run.mode, if field { Mode::Fork } else { Mode::Fight });
    assert_eq!(p.run.fusion.slots.iter().flatten().count(), 2);
    let mut a = App::new();
    a.init_resource::<Time>()
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(p)
        .add_systems(Update, update);
    a
}
#[test]
fn fight_switches_public_tab_and_r_in_all_supported_control_formats_and_respects_melee_and_ui() {
    let canonical = Controls::default().encode();
    let old = |version, remove: &[&str]| {
        let mut out = format!("controls-v{version}\n");
        for row in canonical
            .lines()
            .skip(1)
            .filter(|row| !remove.iter().any(|p| row.starts_with(p)))
        {
            out.push_str(row);
            out.push('\n');
        }
        out
    };
    let v1 = old(
        1,
        &["pair-console:", "rack-slot:", "town-training:", "town-magic-scrap:"],
    );
    let v2 = old(2, &["town-training:", "town-magic-scrap:"]);
    let v3 = old(3, &["town-magic-scrap:"]);
    for text in [&canonical, &v1, &v2, &v3] {
        let config = Controls::decode(text).unwrap();
        let mut a = app(config.clone(), false, true);
        let a0 = p(&a).run.active_gun_id();
        key(&mut a, Tab);
        let a1 = p(&a).run.active_gun_id();
        assert_ne!(a0, a1);
        key(&mut a, KeyR);
        assert_eq!(p(&a).run.active_gun_id(), a0);
        key(&mut a, KeyY);
        assert_eq!(p(&a).run.selected_melee(), Some(MeleeId::Damper));
        key(&mut a, Tab);
        assert_eq!(p(&a).run.selected_melee(), Some(MeleeId::RushDrill));
        key(&mut a, KeyR);
        assert_eq!(p(&a).run.selected_melee(), Some(MeleeId::Damper));
        key(&mut a, KeyY);
        assert!(p(&a).run.selected_melee().is_none());
        key(&mut a, KeyI);
        key(&mut a, Tab);
        assert_eq!(p(&a).run.active_gun_id(), a0);
        key(&mut a, Escape);
        key(&mut a, KeyO);
        key(&mut a, KeyR);
        assert_eq!(p(&a).run.active_gun_id(), a0);
        key(&mut a, Escape);
        key(&mut a, Tab);
        assert_eq!(p(&a).run.active_gun_id(), a1);
        let mut one = app(config, false, false);
        key(&mut one, KeyY);
        assert_eq!(p(&one).run.selected_melee(), Some(MeleeId::Damper));
        key(&mut one, Tab);
        assert!(p(&one).run.selected_melee().is_none());
        assert_eq!(p(&one).run.active_gun_id(), a1);
    }
}
#[test]
fn tab_or_remap_should_switch_two_real_guns_in_the_physical_rest_where_hud_prompts_it() {
    let mut controls = Controls::default();
    for key_to_test in [Tab, KeyR, KeyZ] {
        if key_to_test == KeyZ {
            controls
                .set(Action::SwitchWeapon, Some(KeyZ), None)
                .unwrap();
            controls = Controls::decode(&controls.encode()).unwrap();
        }
        let mut a = app(controls.clone(), true, true);
        let old = p(&a).run.active_gun_id();
        key(&mut a, key_to_test);
        assert_ne!(
            p(&a).run.active_gun_id(),
            old,
            "{key_to_test:?} ignored in physical room"
        );
        assert_eq!(p(&a).run.mode, Mode::Fork);
    }
}

#[test]
fn a_tab_during_the_first_substep_is_queued_once_and_does_not_leak_across_inventory() {
    let mut a = app(Controls::default(), false, false);
    let old = p(&a).run.active_gun_id();
    let mut b = ButtonInput::default();
    b.press(Tab);
    a.insert_resource(b);
    a.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(1));
    a.update();
    assert_eq!(p(&a).run.active_gun_id(), old);
    frame(&mut a, None);
    assert_ne!(p(&a).run.active_gun_id(), old);
    let new = p(&a).run.active_gun_id();
    key(&mut a, KeyI);
    key(&mut a, Tab);
    key(&mut a, Escape);
    frame(&mut a, None);
    assert_eq!(p(&a).run.active_gun_id(), new);
    key(&mut a, Tab);
    assert_eq!(p(&a).run.active_gun_id(), old);
}

#[test]
#[ignore = "requires generated public v8 fixture via SPARK_PUBLIC_V8_QA"]
fn public_v8_continue_uses_legacy_controls_for_tab_and_preserves_all_original_bytes() {
    use std::fs;
    let source = PathBuf::from(std::env::var_os("SPARK_PUBLIC_V8_QA").unwrap());
    let id = format!("{:056x}", 1);
    let old = source.join("profiles-v1").join(&id);
    let root = std::env::temp_dir().join(format!("spark-tab-v8-{}", std::process::id()));
    struct Clean(PathBuf);
    impl Drop for Clean {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fs::create_dir(&root).unwrap();
    let _cleanup = Clean(root.clone());
    let profile = root.join("profiles-v1").join(id);
    fs::create_dir_all(&profile).unwrap();
    for n in ["active-game-v1.txt", "controls-v1.txt", "options-v1.txt"] {
        fs::copy(source.join(n), root.join(n)).unwrap();
    }
    for n in [
        "arena-checkpoint-v8.txt",
        "melee-kit-v1.txt",
        "story-act-v1.txt",
        "checkpoint-v2.txt",
        "town-profile-v1.txt",
    ] {
        fs::copy(old.join(n), profile.join(n)).unwrap();
    }
    let state = load_play(&[], Some(root.clone())).unwrap();
    let mut a = App::new();
    a.init_resource::<Time>()
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(state)
        .add_systems(Update, update);
    key(&mut a, Enter);
    assert!(p(&a).resumed_checkpoint);
    assert_eq!(
        (p(&a).run.room, p(&a).run.run_seed, p(&a).run.pending_case),
        (9, 14, Some(CaseReward::Spell(12)))
    );
    assert_eq!(p(&a).controls.binding(Action::Bag).primary, KeyP);
    let old_gun = p(&a).run.active_gun_id();
    key(&mut a, Tab);
    assert_ne!(p(&a).run.active_gun_id(), old_gun);
    assert_eq!(
        fs::read(profile.join("arena-checkpoint-v8.txt")).unwrap(),
        fs::read(old.join("arena-checkpoint-v8.txt")).unwrap()
    );
    assert_eq!(
        fs::read(root.join("controls-v1.txt")).unwrap(),
        fs::read(source.join("controls-v1.txt")).unwrap()
    );
}
