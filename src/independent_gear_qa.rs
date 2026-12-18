// SPDX-License-Identifier: GPL-3.0-only
//! Cross-version acceptance. Include as a child of inventory_controls_qa (/actual Bevy input/).
use super::*;
use sparkshaft::delve::inventory_arena::FieldCrate;

const V8: &str = concat!(
    "sparkshaft-arena-8 17 0 6 0 0 ",
    "000000000000000000000000000000000000000000000000000000000000 ",
    "f1:0.3.0:-:2:0:0:000000000000000001000000000000000000000000000000 ",
    "1 0 18 2 255 255 255 1 13 0 0 6 - - - - s 0 0 0 - - - -\n"
);
fn camp(a: &mut App, room: usize) {
    let mut p = a.world_mut().resource_mut::<ArenaPlay>();
    p.run.resume_seeded(room, 0, 1, 13);
    (p.run.px, p.run.py) = p.run.crate_spot();
}
fn setup(state: ArenaPlay) -> App {
    let mut a = App::new();
    a.init_resource::<Time>()
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(state)
        .add_systems(Update, update);
    a
}
fn complete_weapon_state(r: &Run) -> ([Option<FusedGun>; 2], [[u16; 3]; 2], [Option<u16>; 4]) {
    (
        r.fusion.slots,
        std::array::from_fn(|i| r.equipped_models(i).unwrap_or_default()),
        r.spare_guns,
    )
}
fn focus_bag(a: &mut App, id: usize) {
    use crate::slot_grid::Direction;
    use std::collections::{HashSet, VecDeque};
    let mut q = VecDeque::from([(play(a).bag_choice, vec![])]);
    let mut seen = HashSet::new();
    let path = loop {
        let (i, path) = q.pop_front().expect("reachable bag slot");
        if !seen.insert(i) {
            continue;
        }
        if i == id {
            break path;
        }
        for (d, k) in [
            (Direction::Up, ArrowUp),
            (Direction::Down, ArrowDown),
            (Direction::Left, ArrowLeft),
            (Direction::Right, ArrowRight),
        ] {
            let j = crate::arena_bag_paint::navigate(i, d);
            if j != i {
                let mut next = path.clone();
                next.push(k);
                q.push_back((j, next));
            }
        }
    };
    for k in path {
        tap(a, k);
    }
}
fn firing_scene(r: &mut Run) {
    let mut donor = Run::from_checkpoint(0, 0, Build::default(), 6).unwrap();
    let mut e = donor.enemies.remove(0);
    (e.x, e.y) = (267., 116.);
    e.hp = 100;
    e.max_hp = 100;
    e.windup = 400;
    e.attack_dir = (0., 0.);
    (r.px, r.py) = (170., 116.);
    r.layout.cover.clear();
    r.props.clear();
    r.enemies = vec![e];
    r.shots.clear();
    r.mode = Mode::Fight;
}
fn ballistic_signature(a: &mut App) -> Vec<(i32, i32)> {
    let mut b = ButtonInput::default();
    b.press(ArrowRight);
    b.press(KeyJ);
    frame(a, b);
    play(a)
        .run
        .shots
        .iter()
        .filter(|s| !s.hostile)
        .map(|s| ((s.vx * 1000.) as i32, (s.vy * 1000.) as i32))
        .collect()
}

#[test]
fn legacy_v8_route_remapped_keyboard_and_native_drag_preserve_live_hybrid_donor_models() {
    use crate::arena_bag_paint::{BAG_HOTBAR, BAG_RESERVE};
    assert_eq!(
        sparkshaft::gun_catalog::GUNS[0].chassis,
        sparkshaft::gun_catalog::GUNS[6].chassis
    );
    let mut reference = arena();
    {
        let mut p = reference.world_mut().resource_mut::<ArenaPlay>();
        p.run =
            decode_checkpoint(V8).expect("old public V8 retained hybrid and fixed plain bag item");
        firing_scene(&mut p.run);
    }
    let expected = ballistic_signature(&mut reference);
    assert!(expected.len() >= 2, "primary and real donor both fired");
    for mouse_input in [false, true] {
        let mut p = load_play(&[], None).unwrap();
        p.run = decode_checkpoint(V8).unwrap();
        p.controls
            .set(crate::controls::Action::Bag, Some(KeyO), None)
            .expect_err("settings context protected");
        p.controls
            .set(crate::controls::Action::Bag, Some(KeyZ), None)
            .unwrap();
        p.controls
            .set(crate::controls::Action::ForkInteract, Some(KeyU), None)
            .unwrap();
        assert_eq!(p.run.equipped_models(0).unwrap()[1], 18);
        let mut a = setup(p);
        tap(&mut a, KeyI);
        assert!(!play(&a).bag_open);
        tap(&mut a, KeyZ);
        assert!(play(&a).bag_open);
        if mouse_input {
            let w = pointer_window(&mut a);
            mouse(&mut a, w, center(BAG_RESERVE.rect(0).unwrap()), true);
            mouse(&mut a, w, center(BAG_HOTBAR.rect(1).unwrap()), false);
        } else {
            tap(&mut a, Enter);
        }
        let r = &play(&a).run;
        assert_eq!(r.spare_guns[0], None);
        assert_eq!(r.fusion.slots[1].unwrap().weapon, Weapon::Fan);
        assert_eq!(r.equipped_models(1).unwrap()[1], 6);
        assert_eq!(
            r.equipped_models(0).unwrap(),
            [0, 18, 2],
            "welding donor remains independent"
        );
        assert_eq!(r.fusion.reserve(), Some(Weapon::Drill));
        let save = checkpoint(r);
        assert!(save.starts_with("sparkshaft-arena-9 "));
        assert!(decode_checkpoint(&(save.trim_end().to_owned() + " forged-tail\n")).is_none());
        let resumed = decode_checkpoint(&save).expect("strict V9 survives a real physical change");
        assert_eq!(complete_weapon_state(&resumed), complete_weapon_state(r));
        tap(&mut a, Escape);
        {
            let mut p = a.world_mut().resource_mut::<ArenaPlay>();
            p.run = resumed;
            firing_scene(&mut p.run);
            p.run.melee_loadout = Some(sparkshaft::delve::melee::MeleeId::Damper);
            p.run.melee_secondary = Some(sparkshaft::delve::melee::MeleeId::RushDrill);
        }
        tap(&mut a, KeyY);
        assert_eq!(
            play(&a).run.selected_melee(),
            Some(sparkshaft::delve::melee::MeleeId::Damper)
        );
        tap(&mut a, Tab);
        assert_eq!(
            play(&a).run.selected_melee(),
            Some(sparkshaft::delve::melee::MeleeId::RushDrill)
        );
        tap(&mut a, KeyY);
        assert_eq!(play(&a).run.active_gun_id(), 0);
        assert_eq!(
            ballistic_signature(&mut a),
            expected,
            "actual donor emission unchanged by other hand"
        );
        tap(&mut a, Tab);
        assert_eq!(play(&a).run.active_gun_id(), 6);
    }
}
#[test]
fn bronze_ready_taken_and_in_bag_are_typed_and_survive_save_without_duplication() {
    let mut p = load_play(&[], None).unwrap();
    p.run = decode_checkpoint(V8).unwrap();
    p.controls
        .set(crate::controls::Action::ForkInteract, Some(KeyU), None)
        .unwrap();
    let mut a = setup(p);
    camp(&mut a, 17);
    // New routes may promote a physical chest to an authored reward; the
    // migrated Drill frame must still carry the actual offered model.
    let reward = sparkshaft::delve::ranged_wave_c::crate_reward(18).unwrap_or(2);
    assert_eq!(play(&a).run.field_crate_offer(), FieldCrate::Ready(reward));
    tap(&mut a, KeyF);
    assert!(!play(&a).run.field_crate_taken);
    tap(&mut a, KeyU);
    assert_eq!(play(&a).run.field_crate_offer(), FieldCrate::Taken);
    assert_eq!(play(&a).run.fusion.slots[1].unwrap().weapon, Weapon::Drill);
    let r = &play(&a).run;
    assert_eq!(r.equipped_models(1).unwrap()[Weapon::Drill.index()], reward);
    let v9 = checkpoint(r);
    let resumed = decode_checkpoint(&v9).unwrap();
    assert_eq!(complete_weapon_state(r), complete_weapon_state(&resumed));
    assert_eq!(resumed.field_crate_offer(), FieldCrate::Taken);
    {
        let mut p = a.world_mut().resource_mut::<ArenaPlay>();
        p.run = resumed;
        (p.run.px, p.run.py) = p.run.crate_spot();
    }
    let before = complete_weapon_state(&play(&a).run);
    tap(&mut a, KeyU);
    assert_eq!(complete_weapon_state(&play(&a).run), before);
    assert_ne!(play(&a).run.field_notice, 0);
    tap(&mut a, KeyI);
    focus_bag(&mut a, 5);
    tap(&mut a, Enter);
    tap(&mut a, Escape);
    assert!(play(&a).run.spare_gun_meta[1].is_some());
    camp(&mut a, 29);
    assert_eq!(play(&a).run.field_crate_offer(), FieldCrate::InBag);
    let before = complete_weapon_state(&play(&a).run);
    tap(&mut a, KeyU);
    assert_ne!(
        play(&a).run.field_notice,
        0,
        "bronze can't silently swallow the interaction"
    );
    assert_eq!(complete_weapon_state(&play(&a).run), before);
}

fn restore_case(a: &mut App, gun_id: u16) {
    let mut p = a.world_mut().resource_mut::<ArenaPlay>();
    let seed = (1..2000)
        .find(|&s| {
            p.run.resume_seeded(7, 0, 1, s);
            p.run.has_case() && p.run.mode == Mode::Fork
        })
        .unwrap();
    p.run.resume_seeded(7, 0, 1, seed);
    p.run.pending_case = Some(CaseReward::Gun(gun_id));
    (p.run.px, p.run.py) = p.run.case_spot();
    p.options.reduced = true;
}
#[test]
fn fixed_blue_loot_uses_free_hand_or_retains_full_pending_across_v9() {
    let mut p = load_play(&[], None).unwrap();
    p.run = decode_checkpoint(V8).unwrap();
    p.run.spare_guns[0] = None;
    let mut a = setup(p);
    restore_case(&mut a, 6);
    tap(&mut a, KeyF);
    assert_eq!(play(&a).run.equipped_models(0).unwrap()[1], 18);
    assert_eq!(play(&a).run.equipped_models(1).unwrap()[1], 6);
    assert_eq!(
        play(&a).run.fusion.reserve(),
        Some(Weapon::Drill),
        "blue case does not spend bronze reserve"
    );
    assert_eq!(play(&a).run.pending_case, None);
    assert!(play(&a).run.case_taken);

    {
        let mut p = a.world_mut().resource_mut::<ArenaPlay>();
        p.run.spare_guns = [Some(3), Some(4), Some(5), Some(7)];
    }
    restore_case(&mut a, 9);
    tap(&mut a, KeyF);
    let r = &play(&a).run;
    assert_eq!(r.pending_case, Some(CaseReward::Gun(9)));
    assert!(!r.case_taken);
    assert_eq!(
        play(&a).loot_toast.as_ref().unwrap().outcome,
        crate::case_toast::Outcome::Full
    );
    let stored = checkpoint(r);
    assert!(stored.starts_with("sparkshaft-arena-9 "));
    let loaded = decode_checkpoint(&stored).unwrap();
    assert_eq!(loaded.pending_case, Some(CaseReward::Gun(9)));
    assert_eq!(complete_weapon_state(&loaded), complete_weapon_state(r));
}

#[test]
fn failure_to_write_v9_does_not_rewrite_v8_and_retry_loads_exact_retained_weapon() {
    use std::fs;
    let root = std::env::temp_dir().join(format!("spark-independent-gear-{}", std::process::id()));
    struct Cleanup(PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fs::create_dir(&root).unwrap();
    let _cleanup = Cleanup(root.clone());
    let v8 = root.join("arena-checkpoint-v8.txt");
    let v9 = root.join("arena-checkpoint-v9.txt");
    fs::write(&v8, V8).unwrap();
    let mut a = setup(load_play(&[], Some(root.clone())).unwrap());
    tap(&mut a, Enter);
    assert!(play(&a).resumed_checkpoint);
    assert!(!v9.exists(), "loading V8 alone is read-only");
    fs::create_dir(&v9).unwrap();
    tap(&mut a, KeyI);
    tap(&mut a, Enter);
    assert!(v9.is_dir(), "atomic writer preserves unexpected path");
    assert_eq!(fs::read_to_string(&v8).unwrap(), V8);
    fs::remove_dir(&v9).unwrap();

    let mut a = setup(load_play(&[], Some(root.clone())).unwrap());
    tap(&mut a, Enter);
    tap(&mut a, KeyI);
    tap(&mut a, Enter);
    let body = fs::read_to_string(&v9).unwrap();
    assert!(body.starts_with("sparkshaft-arena-9 "));
    assert_eq!(fs::read_to_string(&v8).unwrap(), V8);
    let mut false_primary = body
        .split_whitespace()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let n = false_primary.len();
    false_primary[n - 2] = "0.99999.2".into();
    assert!(decode_checkpoint(&false_primary.join(" ")).is_none());
    let mut a = setup(load_play(&[], Some(root)).unwrap());
    tap(&mut a, Enter);
    assert_eq!(play(&a).run.equipped_models(0).unwrap()[1], 18);
    assert_eq!(play(&a).run.equipped_models(1).unwrap()[1], 6);
}
