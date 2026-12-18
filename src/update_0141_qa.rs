// SPDX-License-Identifier: GPL-3.0-only
// Cross-feature ingress proof: production Bevy keyboard routes, disposable former profile.
use super::*;
use KeyCode::*;
use sparkshaft::delve::melee::MeleeId;
use std::fs;

fn key(a: &mut App, key: KeyCode) {
    let mut keys = ButtonInput::default();
    keys.press(key);
    a.insert_resource(keys);
    a.world_mut().resource_mut::<Time>().advance_by(Duration::from_micros(16667));
    a.update();
}
fn game(a: &App) -> &ArenaPlay {
    a.world().resource::<ArenaPlay>()
}
fn copy_profile(from: &std::path::Path, to: &std::path::Path) -> PathBuf {
    fs::create_dir(to).unwrap();
    let id = format!("{:056x}", 1);
    let rel = PathBuf::from("profiles-v1").join(id);
    fs::create_dir_all(to.join(&rel)).unwrap();
    for name in ["active-game-v1.txt", "options-v1.txt", "controls-v1.txt"] {
        fs::copy(from.join(name), to.join(name)).unwrap();
    }
    for name in ["arena-checkpoint-v8.txt", "melee-kit-v1.txt", STORY_FILE, "checkpoint-v2.txt", "town-profile-v1.txt"] {
        fs::copy(from.join(&rel).join(name), to.join(&rel).join(name)).unwrap();
    }
    to.join(rel)
}
fn app(root: &std::path::Path) -> App {
    let mut a = App::new();
    a.init_resource::<Time>()
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(load_play(&[], Some(root.to_owned())).unwrap())
        .add_systems(Update, update);
    a
}
fn move_town(a: &mut App, x: f32, y: f32) {
    let mut p = a.world_mut().resource_mut::<ArenaPlay>();
    (p.town.x, p.town.y) = (x, y);
    p.town.dialog = None;
}
fn master_visible(a: &App) -> bool {
    let mut buf = vec![0; 384 * 216 * 4];
    master_wave_a_runtime::paint(&mut buf, game(a));
    buf.iter().any(|&byte| byte != 0)
}
#[test]
#[ignore = "requires generated public .13 V8 fixture via SPARK_PUBLIC_V8_QA"]
fn old_v8_new_rack_guardian_desk_master_shop_and_pair_ui_do_not_steal_each_others_inputs() {
    use crate::controls::{Action, Controls};
    let root = std::env::temp_dir().join(format!("sparkshaft-0141-profile-{}", std::process::id()));
    let source = PathBuf::from(std::env::var_os("SPARK_PUBLIC_V8_QA").expect("public dummy profile"));
    let active = copy_profile(&source, &root);
    struct Cleanup(PathBuf);
    impl Drop for Cleanup { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
    let _guard = Cleanup(root.clone());

    let mut a = app(&root);
    key(&mut a, Enter); // exact v8 Continue
    assert_eq!(game(&a).run.pending_case, Some(CaseReward::Spell(12)));
    assert_eq!(game(&a).run.gun_ids[1], 18);
    assert_eq!(game(&a).run.melee_loadout, Some(MeleeId::Damper));
    assert_ne!(game(&a).controls.binding(Action::PairConsole).primary, KeyP);
    key(&mut a, KeyP); // old user map belongs to bag, not Pair Console
    assert!(game(&a).bag_open && game(&a).pair_menu.is_none());
    key(&mut a, Escape);
    {
        let mut p = a.world_mut().resource_mut::<ArenaPlay>();
        // Settle a genuine first-clear proof into the town save, but keep the exact live expedition.
        p.town.hero.award_campaign(1, false, false);
        save_town(&mut p);
    }
    let town_bytes = fs::read(active.join("town-profile-v1.txt")).unwrap();
    // Open title/town on a fresh process with default bindings for exact P overlap.
    // The test checks the legacy control bytes above, before deliberately changing this fixture copy.
    assert_eq!(fs::read(root.join("controls-v1.txt")).unwrap(), fs::read(source.join("controls-v1.txt")).unwrap());
    fs::write(root.join("controls-v1.txt"), Controls::default().encode()).unwrap();
    let mut a = app(&root);
    key(&mut a, Enter);
    { let mut p = a.world_mut().resource_mut::<ArenaPlay>(); home(&mut p, None); }

    key(&mut a, KeyL);
    key(&mut a, Tab);
    key(&mut a, PageDown);
    key(&mut a, Enter);
    assert_eq!(fs::read_to_string(active.join("melee-kit-v1.txt")).unwrap(), "m2:1:8\n");
    key(&mut a, Escape);

    move_town(&mut a, 80., 180.);
    key(&mut a, KeyP);
    assert!(!master_visible(&a));
    let n = guardian_desk_runtime::town_toggle(&game(&a).controls);
    key(&mut a, n);
    assert!(game(&a).guardian_desk.open);
    key(&mut a, ArrowRight);
    key(&mut a, Enter);
    assert!(game(&a).guardian_desk.arena().unwrap().guardian_wave_b_trial.is_some());
    key(&mut a, Escape);
    assert!(game(&a).guardian_desk.arena().is_none());
    assert!(!game(&a).guardian_desk.proof(4), "retreat grants no reward");

    move_town(&mut a, 233., 85.);
    key(&mut a, KeyP);
    assert!(master_visible(&a) && game(&a).pair_menu.is_none());
    key(&mut a, Escape);
    {
        let mut p = a.world_mut().resource_mut::<ArenaPlay>();
        let campaign = decode_checkpoint(&fs::read_to_string(active.join("arena-checkpoint-v8.txt")).unwrap()).unwrap();
        p.run = campaign;
        enter_run(&mut p, TownAction::Resume, false);
    }
    key(&mut a, KeyP);
    assert!(game(&a).pair_menu.is_some() && !master_visible(&a));
    assert_eq!(game(&a).run.melee_secondary, Some(MeleeId::GroundAnchor));
    assert_eq!(fs::read(active.join("town-profile-v1.txt")).unwrap(), town_bytes);
    let old = source.join("profiles-v1").join(format!("{:056x}", 1));
    for name in ["arena-checkpoint-v8.txt", STORY_FILE, "checkpoint-v2.txt"] {
        assert_eq!(fs::read(old.join(name)).unwrap(), fs::read(active.join(name)).unwrap());
    }
}
