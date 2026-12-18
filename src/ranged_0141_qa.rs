use super::*;
use KeyCode::*;
use sparkshaft::{
    delve::{melee::MeleeId, weapon_profiles::WeaponUnit},
    gun_catalog::GUNS,
};
use std::{
    fs,
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};
struct Profile(PathBuf);
impl Profile {
    fn new() -> Self {
        static ID: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "spark-wave-0141-qa-{}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Profile {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn app(path: &Path) -> App {
    let mut a = App::new();
    a.init_resource::<Time>()
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(load_play(&[], Some(path.to_owned())).unwrap())
        .add_systems(Update, update);
    a
}
fn p(a: &App) -> &ArenaPlay {
    a.world().resource::<ArenaPlay>()
}
fn key(a: &mut App, k: KeyCode) {
    let mut keys = ButtonInput::default();
    keys.press(k);
    a.world_mut().insert_resource(keys);
    a.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_micros(16667));
    a.update();
}
#[test]
fn added_models_fabricate_via_real_seeded_workbench_keyboard() {
    assert!(GUNS.len() >= 126);
    for id in 38..GUNS.len() {
        let home = Profile::new();
        let mut a = app(&home.0);
        {
            let mut p = a.world_mut().resource_mut::<ArenaPlay>();
            p.home = false;
            let depth = GUNS[id].unlock.max(42);
            let found = (depth..48).any(|available| {
                (1..255).any(|seed| {
                    p.run.resume_seeded(available - 1, 0, 1, seed);
                    p.run.forge_available() && p.run.mode == Mode::Fork
                })
            });
            assert!(
                found,
                "no actual workbench for model {id} from depth {depth} before campaign end"
            );
            (p.run.px, p.run.py) = p.run.bench_spot();
        }
        key(&mut a, KeyF);
        assert!(p(&a).run.bench_ui);
        key(&mut a, Digit6);
        key(&mut a, Enter);
        assert!(
            p(&a).run.atelier,
            "ID {id}, cursor {}",
            p(&a).run.bench_cursor
        );
        let rows = sparkshaft::blueprint_browser::ROWS;
        for _ in 0..GUNS.len() {
            let current = p(&a).run.atelier_sel;
            if current == id {
                break;
            }
            let k = if id >= current + rows {
                PageDown
            } else if id + rows <= current {
                PageUp
            } else if id > current {
                ArrowDown
            } else {
                ArrowUp
            };
            key(&mut a, k);
            assert!(p(&a).run.atelier);
        }
        assert_eq!(p(&a).run.atelier_sel, id, "model selectable without wrap");
        key(&mut a, Enter);
        assert_eq!(p(&a).run.active_gun_id(), id);
        assert_eq!(p(&a).run.fusion.remaining(), 2);
        let snapshot = decode_checkpoint(&checkpoint(&p(&a).run)).unwrap();
        assert_eq!(snapshot.active_gun_id(), id);
    }
}
#[test]
fn added_models_are_real_seeded_case_loot_and_are_saved() {
    // Find actual seeded cases once for the entire catalog. Replaying the
    // witness in the real App below tests the action, persisted ID and receipt.
    // One pass scales to the full catalog without quadratic fixture searches.
    use sparkshaft::gun_catalog::GunId;
    const ROOM: usize = 44;
    const FIRST: usize = 38;
    let mut seeds = vec![None; GUNS.len()];
    let mut unknown = GUNS.len() - FIRST;
    let mut scout = load_play(&[], None).unwrap();
    for seed in 1..150_000 {
        scout.run.resume_seeded(ROOM, 0, 1, seed);
        if scout.run.mode == Mode::Fork
            && scout.run.has_case()
            && let CaseReward::Gun(id) = choose_cache_reward(&scout)
            && usize::from(id) >= FIRST
            && seeds[usize::from(id)].is_none()
        {
            seeds[usize::from(id)] = Some(seed);
            unknown -= 1;
            if unknown == 0 {
                break;
            }
        }
    }
    for num in FIRST..GUNS.len() {
        let id = GunId::try_from(num).unwrap();
        let seed = seeds[num].unwrap_or_else(|| panic!("no natural blue-case seed for weapon {num}"));
        let home = Profile::new();
        let mut a = app(&home.0);
        {
            let mut p = a.world_mut().resource_mut::<ArenaPlay>();
            p.home = false;
            p.run.resume_seeded(ROOM, 0, 1, seed);
            assert_eq!(choose_cache_reward(&p), CaseReward::Gun(id));
            assert_eq!(p.run.mode, Mode::Fork);
            (p.run.px, p.run.py) = p.run.case_spot();
        }
        key(&mut a, KeyF);
        assert!(p(&a).run.case_taken, "case {id}");
        assert!(p(&a).run.spare_guns.contains(&Some(id)));
        assert_eq!(
            p(&a).loot_toast.unwrap().item,
            crate::case_toast::Item::Gun(id)
        );
        let snapshot = decode_checkpoint(&checkpoint(&p(&a).run)).unwrap();
        assert!(snapshot.case_taken && snapshot.spare_guns.contains(&Some(id)));
    }
}
#[test]
fn actual_pair_key_is_inert_in_combat_and_sets_wave_b_plus_melee_only_at_stand() {
    let home = Profile::new();
    let mut a = app(&home.0);
    {
        let mut p = a.world_mut().resource_mut::<ArenaPlay>();
        p.home = false;
        p.run.resume_seeded(0, 0, 1, 55);
        p.run.gun_ids[0] = 38;
        p.run.melee_loadout = Some(MeleeId::RushDrill);
        p.town.hero.award_campaign(1, false, false);
        assert_eq!(p.run.mode, Mode::Fight);
    }
    key(&mut a, KeyP);
    assert!(p(&a).pair_menu.is_none());
    {
        let mut p = a.world_mut().resource_mut::<ArenaPlay>();
        p.run.mode = Mode::Fork;
        p.run.enemies.clear();
    }
    let before = p(&a).run.tick;
    key(&mut a, KeyP);
    assert!(p(&a).pair_menu.is_some());
    key(&mut a, ArrowDown);
    key(&mut a, Enter);
    assert_eq!(
        p(&a).run.selected_weapon_pair(),
        Some([
            WeaponUnit::Ranged(38),
            WeaponUnit::Melee(MeleeId::RushDrill)
        ])
    );
    assert_eq!(p(&a).run.tick, before);
    key(&mut a, Escape);
    assert!(p(&a).pair_menu.is_none());
}

#[test]
fn full_bag_retains_actual_brace_case_and_retries_the_same_charge() {
    let home = Profile::new();
    let mut a = app(&home.0);
    {
        let mut p = a.world_mut().resource_mut::<ArenaPlay>();
        p.home = false;
        p.options.reduced = true;
        p.options.auto_aim = false;
        let seed = (1..20_000)
            .find(|&seed| {
                p.run.resume_seeded(44, 0, 1, seed);
                p.run.has_case() && choose_cache_reward(&p) == CaseReward::Gun(38)
            })
            .unwrap();
        p.run.resume_seeded(44, 0, 1, seed);
        p.run.spare_guns = [Some(5), Some(6), Some(7), Some(8)];
        (p.run.px, p.run.py) = p.run.case_spot();
    }
    key(&mut a, KeyF);
    {
        let run = &p(&a).run;
        assert!(!run.case_taken);
        assert_eq!(run.pending_case, Some(CaseReward::Gun(38)));
        let decoded = decode_checkpoint(&checkpoint(run)).unwrap();
        assert_eq!(decoded.pending_case, Some(CaseReward::Gun(38)));
        assert_eq!(
            p(&a).loot_toast.unwrap().outcome,
            crate::case_toast::Outcome::Full
        );
    }
    {
        let mut p = a.world_mut().resource_mut::<ArenaPlay>();
        p.loot_toast = None;
        p.run.spare_guns[0] = None; // fixture represents an empty receiving slot
    }
    key(&mut a, KeyF);
    assert_eq!(p(&a).run.spare_guns, [Some(38), Some(6), Some(7), Some(8)]);
    assert!(p(&a).run.case_taken && p(&a).run.pending_case.is_none());
}

#[test]
fn production_composer_renders_reduced_motion_brace_and_then_the_live_pair_modal() {
    use sparkshaft::{delve::ranged_wave_b::FieldKind, delve_layout::Rect};
    let home = Profile::new();
    let mut a = app(&home.0);
    let mut assets = Assets::<Image>::default();
    let mut image = Image::default();
    image.data = Some(vec![0; 1536 * 864 * 4]);
    let texture = assets.add(image);
    a.insert_resource(assets).insert_resource(Display {
        texture: texture.clone(),
        target: None,
    });
    a.add_systems(Update, compose.after(update));
    {
        let mut p = a.world_mut().resource_mut::<ArenaPlay>();
        p.home = false;
        p.options.reduced = true;
        p.options.auto_aim = false;
        p.run.resume_seeded(0, 0, 1, 55);
        p.run.gun_ids[0] = 38;
        p.run.melee_loadout = Some(MeleeId::RushDrill);
        p.run.melee_secondary = Some(MeleeId::Damper);
        p.run.props.clear();
        p.run.px = 110.;
        p.run.py = 100.;
        p.run.layout.cover = vec![Rect {
            x: 133,
            y: 80,
            w: 11,
            h: 42,
        }];
        p.town.hero.award_campaign(1, false, false);
    }
    key(&mut a, ArrowRight);
    for k in [KeyJ, KeyJ, KeyJ, KeyJ, KeyJ, KeyJ, KeyJ, KeyJ, KeyJ] {
        key(&mut a, k);
    }
    let f = p(&a).run.ranged_fields().next().unwrap();
    assert_eq!(f.kind, FieldKind::Brace);
    let img = |a: &App| {
        a.world()
            .resource::<Assets<Image>>()
            .get(&texture)
            .unwrap()
            .data
            .as_ref()
            .unwrap()
            .clone()
    };
    let output = img(&a);
    let (x, y) = ((f.at.0.round() as usize) * 4, (f.at.1.round() as usize) * 4);
    let cue = (y - 32..y + 20)
        .flat_map(|v| (x - 26..x + 26).map(move |u| (v * 1536 + u) * 4))
        .filter(|&i| output[i..i + 3] == [0x8c, 0xe9, 0xe7])
        .count();
    assert!(cue > 30);
    key(&mut a, KeyP);
    assert!(p(&a).pair_menu.is_none());
    {
        let mut p = a.world_mut().resource_mut::<ArenaPlay>();
        p.run.mode = Mode::Fork;
        p.run.enemies.clear();
    }
    // Same physical charge, same native image destination; modal owns no combat.
    key(&mut a, KeyU);
    let before = img(&a);
    key(&mut a, KeyP);
    assert!(p(&a).pair_menu.is_some());
    key(&mut a, ArrowDown);
    key(&mut a, Enter);
    let selected = p(&a).run.selected_weapon_pair().unwrap();
    assert!(
        selected.contains(&WeaponUnit::Ranged(38))
            && selected.contains(&WeaponUnit::Melee(MeleeId::RushDrill))
    );
    let painted = img(&a);
    assert_eq!(painted.len(), 1536 * 864 * 4);
    assert!(
        before
            .chunks_exact(4)
            .zip(painted.chunks_exact(4))
            .filter(|(a, b)| a != b)
            .count()
            > 70_000
    );
    assert_eq!(
        (p(&a).run.melee_loadout, p(&a).run.melee_secondary),
        (Some(MeleeId::RushDrill), Some(MeleeId::Damper))
    );
}

#[test]
fn thirty_four_specialty_rewards_use_physical_fixed_depth_refills_through_update() {
    use sparkshaft::delve::ranged_wave_c::TRAINING_DEPTHS;
    let schedule = TRAINING_DEPTHS
        .into_iter()
        .enumerate()
        .map(|(n, d)| (d, (46 + n) as u16))
        .chain([
            (21, 64),
            (28, 65),
            (20, 72),
            (33, 74),
            (22, 81),
            (35, 83),
            (17, 86),
            (38, 92),
            (18, 94),
            (40, 100),
            (13, 102),
            (41, 108),
            (15, 110),
            (44, 116),
            (16, 118),
            (45, 124),
            (23, 129),
            (47, 133),
            (26, 136),
            (46, 141),
            (27, 143),
            (42, 148),
            (30, 153),
            (37, 155),
            (31, 159),
            (32, 161),
        ]);
    for (depth, expected) in schedule {
        let home = Profile::new();
        let mut a = app(&home.0);
        {
            let mut p = a.world_mut().resource_mut::<ArenaPlay>();
            p.home = false;
            assert!(
                (311..511).any(|seed| {
                    p.run.resume_seeded(depth - 1, 0, 1, seed);
                    (p.run.mode == Mode::Fight && p.run.special_room == 0)
                        || (p.run.mode == Mode::Fork && p.run.forge_available())
                }),
                "no room with physical refill at depth {depth}"
            );
            p.run.enemies.clear();
        }
        key(&mut a, KeyU); // actual update advances the already cleared chamber
        if p(&a).run.mode == Mode::Reward {
            key(&mut a, Enter);
        }
        assert_eq!(p(&a).run.mode, Mode::Fork);
        {
            let mut p = a.world_mut().resource_mut::<ArenaPlay>();
            p.run.bag_transfer(5, 0).unwrap();
            (p.run.px, p.run.py) = p.run.crate_spot();
        }
        assert_eq!(p(&a).run.spatial_refill_offer(), Some(expected));
        key(&mut a, KeyF);
        assert!(p(&a).run.gun_ids.contains(&expected));
        assert_eq!(p(&a).run.field_notice, 1);
        assert!(p(&a).run.spatial_refill_offer().is_none());
    }
}

#[test]
fn wave_kit_cannot_phase_through_real_cover_when_old_module_is_installed() {
    use sparkshaft::{
        delve_build::{Effect, RANKS},
        delve_layout::Rect,
    };
    let home = Profile::new();
    let mut a = app(&home.0);
    {
        let mut p = a.world_mut().resource_mut::<ArenaPlay>();
        p.home = false;
        p.options.auto_aim = false;
        p.run.resume_seeded(0, 0, 1, 55);
        p.run.gun_ids[0] = 38; // brace
        p.run.px = 110.;
        p.run.py = 100.;
        p.run.props.clear();
        p.run.layout.cover = vec![Rect {
            x: 133,
            y: 80,
            w: 9,
            h: 41,
        }];
        p.run.build.owned[Effect::Phase as usize * RANKS] = true;
        p.run.attack_count = 6; // next actual J procs the module on a normal gun
    }
    key(&mut a, ArrowRight);
    key(&mut a, KeyJ);
    assert!(p(&a).run.shots.iter().any(|p| !p.hostile && !p.ghost));
    for _ in 0..8 {
        key(&mut a, KeyU);
    }
    let f = p(&a).run.ranged_fields().next().unwrap();
    assert!(f.at.0 < 133.);
}

#[test]
fn actual_hold_and_release_of_bound_fire_respects_wave_f_charge_window() {
    let home = Profile::new();
    let mut a = app(&home.0);
    {
        let mut p = a.world_mut().resource_mut::<ArenaPlay>();
        p.home = false;
        p.options.auto_aim = false;
        p.run.resume_seeded(0, 0, 1, 55);
        p.run.layout.cover.clear();
        p.run.props.clear();
        p.run.gun_ids[0] = 77;
    }
    key(&mut a, ArrowRight);
    for _ in 0..4 {
        key(&mut a, KeyJ);
    }
    key(&mut a, KeyU);
    assert_eq!(p(&a).run.attack_count, 0);
    for _ in 0..9 {
        key(&mut a, KeyJ);
    }
    assert_eq!(p(&a).run.attack_count, 0);
    assert!(p(&a).run.counterplay_release().unwrap().1 >= 8);
    key(&mut a, KeyU);
    assert_eq!(p(&a).run.attack_count, 1);
    assert!(p(&a).run.counterplay_release().is_none());
    assert!(p(&a).run.shots.iter().any(|b| !b.hostile && b.vx > 0.));
}

#[test]
fn remapped_release_does_not_fire_when_modal_or_focus_revokes_ownership() {
    fn frame(a: &mut App, held: &[KeyCode]) {
        let mut keys = ButtonInput::default();
        for &k in held {
            keys.press(k);
        }
        a.world_mut().insert_resource(keys);
        a.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_micros(16667));
        a.update();
    }
    let home = Profile::new();
    let mut a = app(&home.0);
    let window = a
        .world_mut()
        .spawn((
            Window {
                focused: true,
                ..Default::default()
            },
            PrimaryWindow,
        ))
        .id();
    {
        let mut v = a.world_mut().resource_mut::<ArenaPlay>();
        v.home = false;
        v.options.auto_aim = false;
        v.controls.set(Bind::Fire, Some(KeyZ), None).unwrap();
        v.run.resume_seeded(0, 0, 1, 55);
        v.run.layout.cover.clear();
        v.run.props.clear();
        v.run.gun_ids[0] = 77;
    }
    key(&mut a, ArrowRight);
    for _ in 0..10 {
        key(&mut a, KeyJ);
    }
    assert!(p(&a).run.counterplay_release().is_none(), "old binding");
    for _ in 0..9 {
        key(&mut a, KeyZ);
    }
    assert!(p(&a).run.counterplay_release().is_some());
    frame(&mut a, &[KeyZ, KeyI]);
    assert!(p(&a).bag_open);
    frame(&mut a, &[]);
    key(&mut a, Escape);
    frame(&mut a, &[]);
    assert_eq!(p(&a).run.attack_count, 0, "release occurred in inventory");
    for _ in 0..9 {
        key(&mut a, KeyZ);
    }
    a.world_mut().get_mut::<Window>(window).unwrap().focused = false;
    frame(&mut a, &[]);
    assert_eq!(
        p(&a).run.attack_count,
        0,
        "focus loss discarded its release"
    );
    a.world_mut().get_mut::<Window>(window).unwrap().focused = true;
    for _ in 0..9 {
        key(&mut a, KeyZ);
    }
    frame(&mut a, &[]);
    assert_eq!(
        p(&a).run.attack_count,
        1,
        "a fresh deliberate release still fires"
    );
}

#[test]
fn native_reduced_composer_draws_directional_wave_g_curtain() {
    let home = Profile::new();
    let mut a = app(&home.0);
    let mut assets = Assets::<Image>::default();
    let mut image = Image::default();
    image.data = Some(vec![0; 1536 * 864 * 4]);
    let texture = assets.add(image);
    a.insert_resource(assets).insert_resource(Display {
        texture: texture.clone(),
        target: None,
    });
    a.add_systems(Update, compose.after(update));
    {
        let mut v = a.world_mut().resource_mut::<ArenaPlay>();
        v.home = false;
        v.options.reduced = true;
        v.options.auto_aim = false;
        v.run.resume_seeded(0, 0, 1, 55);
        v.run.layout.cover.clear();
        v.run.props.clear();
        for e in &mut v.run.enemies {
            e.x = 320.;
            e.y = 154.;
        }
        (v.run.px, v.run.py) = (170., 100.);
        v.run.gun_ids[0] = 83;
    }
    key(&mut a, ArrowRight);
    key(&mut a, KeyJ);
    for _ in 0..10 {
        key(&mut a, KeyU);
    }
    assert_eq!(p(&a).run.attack_count, 1);
    let m = p(&a)
        .run
        .positional_curtain()
        .expect("unobstructed nine-tick fixture");
    let (x, y) = (m.at.0.round() as usize * 4, m.at.1.round() as usize * 4);
    let pix = a
        .world()
        .resource::<Assets<Image>>()
        .get(&texture)
        .unwrap()
        .data
        .as_ref()
        .unwrap();
    assert_eq!(pix.len(), 1536 * 864 * 4);
    assert!((y - 40..y + 40).any(|py| (x - 8..x + 24).any(|px| {
        let j = (py * 1536 + px) * 4;
        pix[j..j + 3] == [0xdf, 0xed, 0xa9]
    })));
}

#[test]
fn real_native_reduced_pilot_accepts_remapped_manual_control_without_autofiring() {
    let home = Profile::new();
    let mut a = app(&home.0);
    let mut assets = Assets::<Image>::default();
    let mut image = Image::default();
    image.data = Some(vec![0; 1536 * 864 * 4]);
    let texture = assets.add(image);
    a.insert_resource(assets).insert_resource(Display {
        texture: texture.clone(),
        target: None,
    });
    a.add_systems(Update, compose.after(update));
    {
        let mut v = a.world_mut().resource_mut::<ArenaPlay>();
        v.home = false;
        v.options.reduced = true;
        v.options.auto_aim = false;
        v.controls.set(Bind::AimDown, Some(KeyZ), None).unwrap();
        v.run.resume_seeded(0, 0, 1, 55);
        v.run.layout.cover.clear();
        v.run.props.clear();
        for e in &mut v.run.enemies {
            e.x = 320.;
            e.y = 154.;
        }
        (v.run.px, v.run.py) = (170., 100.);
        v.run.gun_ids[0] = 88;
    }
    key(&mut a, ArrowRight);
    key(&mut a, KeyJ);
    let original = p(&a).run.workshop_pilot().unwrap();
    for _ in 0..8 {
        key(&mut a, KeyZ);
    }
    let at = p(&a).run.workshop_pilot().unwrap();
    assert_eq!(p(&a).run.attack_count, 1);
    assert!(at.0 > original.0 && at.1 > original.1 + 10.);
    let (x, y) = (at.0.round() as usize * 4, at.1.round() as usize * 4);
    let images = a.world().resource::<Assets<Image>>();
    let buf = images.get(&texture).unwrap().data.as_ref().unwrap();
    assert!((y - 16..y + 16).any(|py| (x - 36..x + 36).any(|px| {
        let j = (py * 1536 + px) * 4;
        buf[j..j + 3] == [0xb6, 0xeb, 0xf2]
    })));
}

#[test]
fn ordinary_keyboard_swap_accelerates_one_real_scheduled_bolt_without_second_attack() {
    let home = Profile::new();
    let mut a = app(&home.0);
    {
        let mut v = a.world_mut().resource_mut::<ArenaPlay>();
        v.home = false;
        v.options.auto_aim = false;
        v.run.resume_seeded(0, 0, 1, 55);
        v.run.layout.cover.clear();
        v.run.props.clear();
        for e in &mut v.run.enemies {
            e.x = 320.;
            e.y = 154.;
        }
        (v.run.px, v.run.py) = (170., 100.);
        v.run.gun_ids[..2].copy_from_slice(&[4, 97]);
    }
    key(&mut a, ArrowRight);
    key(&mut a, KeyJ);
    assert_eq!(p(&a).run.shots.iter().filter(|s| !s.hostile).count(), 1);
    key(&mut a, KeyR);
    assert_eq!(p(&a).run.active_gun_id(), 97);
    assert_eq!(p(&a).run.attack_count, 1);
    assert_eq!(p(&a).run.shots.iter().filter(|s| !s.hostile).count(), 2);
    for _ in 0..10 {
        key(&mut a, KeyU);
    }
    assert_eq!(p(&a).run.shots.iter().filter(|s| !s.hostile).count(), 2);
}

#[test]
fn active_reduced_native_composer_displays_real_barrel_cone_in_its_direction() {
    let home = Profile::new();
    let mut a = app(&home.0);
    let mut assets = Assets::<Image>::default();
    let mut image = Image::default();
    image.data = Some(vec![0; 1536 * 864 * 4]);
    let texture = assets.add(image);
    a.insert_resource(assets).insert_resource(Display {
        texture: texture.clone(),
        target: None,
    });
    a.add_systems(Update, compose.after(update));
    {
        let mut v = a.world_mut().resource_mut::<ArenaPlay>();
        v.home = false;
        v.options.reduced = true;
        v.options.auto_aim = false;
        v.run.resume_seeded(0, 0, 1, 55);
        v.run.layout.cover.clear();
        for e in &mut v.run.enemies {
            e.x = 316.;
            e.y = 150.;
        }
        (v.run.px, v.run.py) = (168., 100.);
        v.run.gun_ids[0] = 101;
        v.run.props = vec![sparkshaft::delve::Prop {
            x: 204.,
            y: 100.,
            kind: 0,
            fuse: 22,
            spent: false,
        }];
    }
    key(&mut a, ArrowRight);
    key(&mut a, KeyJ);
    for _ in 0..21 {
        key(&mut a, KeyU);
    }
    assert!(p(&a).run.dial_cone().is_some_and(|(_, active)| active));
    assert!(p(&a).run.props[0].spent);
    let images = a.world().resource::<Assets<Image>>();
    let buf = images.get(&texture).unwrap().data.as_ref().unwrap();
    let visible = (106 * 4..130 * 4).any(|y| {
        (207 * 4..231 * 4).any(|x| {
            let j = (y * 1536 + x) * 4;
            buf[j..j + 3] == [0xff, 0xaa, 0x80]
        })
    });
    assert!(visible);
}

#[test]
fn normal_melee_toggle_banks_real_bolt_for_wave_j_and_pays_exactly_one_shot() {
    let home = Profile::new();
    let mut a = app(&home.0);
    {
        let mut v = a.world_mut().resource_mut::<ArenaPlay>();
        v.home = false;
        v.options.auto_aim = false;
        v.run.resume_seeded(0, 0, 1, 55);
        v.run.layout.cover.clear();
        v.run.props.clear();
        v.run.enemies.truncate(1);
        let e = &mut v.run.enemies[0];
        e.x = 204.;
        e.y = 100.;
        e.kind = 1;
        e.windup = 7;
        e.attack_dir = (-1., 0.);
        (v.run.px, v.run.py) = (170., 100.);
        v.run.melee_loadout = Some(MeleeId::Damper);
        v.run.gun_ids[0] = 106;
    }
    key(&mut a, ArrowRight);
    key(&mut a, KeyY);
    key(&mut a, KeyJ);
    for _ in 0..8 {
        key(&mut a, KeyU);
    }
    assert!(p(&a).run.pressure_parry().is_some());
    assert_eq!(p(&a).run.attack_count, 1);
    key(&mut a, KeyY);
    key(&mut a, ArrowLeft);
    key(&mut a, KeyJ);
    assert_eq!(p(&a).run.attack_count, 2);
    assert!(p(&a).run.pressure_parry().is_none());
    assert!(p(&a).run.shots.iter().any(|s| !s.hostile && s.vx > 0.));
}

#[test]
fn pivot_cock_shows_ready_marker_at_native_reduced_resolution_then_turns() {
    let home = Profile::new();
    let mut a = app(&home.0);
    let mut assets = Assets::<Image>::default();
    let mut image = Image::default();
    image.data = Some(vec![0; 1536 * 864 * 4]);
    let texture = assets.add(image);
    a.insert_resource(assets).insert_resource(Display {
        texture: texture.clone(),
        target: None,
    });
    a.add_systems(Update, compose.after(update));
    {
        let mut v = a.world_mut().resource_mut::<ArenaPlay>();
        v.home = false;
        v.options.reduced = true;
        v.options.auto_aim = false;
        v.run.resume_seeded(0, 0, 1, 55);
        v.run.layout.cover.clear();
        v.run.props.clear();
        for e in &mut v.run.enemies {
            e.x = 320.;
            e.y = 154.;
        }
        (v.run.px, v.run.py) = (170., 100.);
        v.run.gun_ids[0] = 108;
    }
    key(&mut a, ArrowRight);
    key(&mut a, KeyJ);
    for _ in 0..3 {
        key(&mut a, KeyU);
    }
    let (at, _, _) = p(&a).run.pressure_pivot().unwrap();
    let (x, y) = (at.0.round() as usize * 4, at.1.round() as usize * 4);
    let images = a.world().resource::<Assets<Image>>();
    let buf = images.get(&texture).unwrap().data.as_ref().unwrap();
    assert!((y - 50..y + 50).any(|py| (x - 32..x + 32).any(|px| {
        let j = (py * 1536 + px) * 4;
        buf[j..j + 3] == [0xff, 0xba, 0xaa]
    })));
    for _ in 0..13 {
        key(&mut a, ArrowUp);
    }
    assert_eq!(p(&a).run.attack_count, 1);
    assert!(p(&a).run.pressure_pivot().is_none());
    assert!(p(&a).run.shots.iter().any(|s| !s.hostile && s.vy < 0.));
}

#[test]
fn native_running_vent_shows_lift_and_real_interact_plus_direction_consumes_it() {
    let home = Profile::new();
    let mut a = app(&home.0);
    let mut assets = Assets::<Image>::default();
    let mut image = Image::default();
    image.data = Some(vec![0; 1536 * 864 * 4]);
    let texture = assets.add(image);
    a.insert_resource(assets).insert_resource(Display {
        texture: texture.clone(),
        target: None,
    });
    a.add_systems(Update, compose.after(update));
    {
        let mut v = a.world_mut().resource_mut::<ArenaPlay>();
        v.home = false;
        v.options.reduced = true;
        v.options.auto_aim = false;
        v.run.resume_seeded(0, 0, 1, 55);
        v.run.layout.cover.clear();
        v.run.props = vec![sparkshaft::delve::Prop {
            x: 204.,
            y: 100.,
            kind: 2,
            fuse: 96,
            spent: false,
        }];
        for e in &mut v.run.enemies {
            e.x = 320.;
            e.y = 154.;
        }
        (v.run.px, v.run.py) = (170., 100.);
        v.run.gun_ids[0] = 110;
    }
    key(&mut a, ArrowRight);
    key(&mut a, KeyJ);
    for _ in 0..10 {
        key(&mut a, KeyD);
    }
    assert!(p(&a).run.kinetic_lift().is_some());
    let images = a.world().resource::<Assets<Image>>();
    let buf = images.get(&texture).unwrap().data.as_ref().unwrap();
    assert!((90 * 4..110 * 4).any(|py| (210 * 4..217 * 4).any(|px| {
        let j = (py * 1536 + px) * 4;
        buf[j..j + 3] == [0xbc, 0xf6, 0xe9]
    })));
    let mut keys = ButtonInput::default();
    keys.press(KeyF);
    keys.press(KeyS);
    a.world_mut().insert_resource(keys);
    a.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_micros(16667));
    a.update();
    let run = &p(&a).run;
    assert!(run.props[0].spent && run.kinetic_lift().is_none());
    assert!(run.py > 115.);
}

#[test]
fn native_scissor_join_telegraphs_both_routes_and_real_diagonal_uses_axes() {
    let home = Profile::new();
    let mut a = app(&home.0);
    let mut physical = Assets::<Image>::default();
    let mut image = Image::default();
    image.data = Some(vec![0; 1536 * 864 * 4]);
    let texture = physical.add(image);
    a.insert_resource(physical).insert_resource(Display {
        texture: texture.clone(),
        target: None,
    });
    a.add_systems(Update, compose.after(update));
    {
        let mut v = a.world_mut().resource_mut::<ArenaPlay>();
        v.home = false;
        v.options.reduced = true;
        v.options.auto_aim = false;
        v.run.resume_seeded(0, 0, 1, 55);
        v.run.layout.cover.clear();
        v.run.props.clear();
        for e in &mut v.run.enemies {
            e.x = 322.;
            e.y = 157.;
        }
        (v.run.px, v.run.py) = (170., 100.);
        v.run.gun_ids[0] = 118;
    }
    key(&mut a, ArrowRight);
    key(&mut a, KeyJ);
    let at = p(&a).run.scissor_join().unwrap();
    let (x, y) = (at.0.round() as usize * 4, at.1.round() as usize * 4);
    let images = a.world().resource::<Assets<Image>>();
    let pix = images.get(&texture).unwrap().data.as_ref().unwrap();
    assert!((y - 24..y + 24).any(|py| (x - 28..x + 18).any(|px| {
        let j = (py * 1536 + px) * 4;
        pix[j..j + 3] == [0xd8, 0xf5, 0xbc]
    })));
    for _ in 0..9 {
        key(&mut a, KeyU);
    }
    assert!(p(&a).run.scissor_join().is_none());
    assert_eq!(p(&a).run.shots.iter().filter(|s| !s.hostile).count(), 1);
    {
        let mut v = a.world_mut().resource_mut::<ArenaPlay>();
        v.run.resume_seeded(0, 0, 1, 55);
        v.run.layout.cover.clear();
        v.run.props.clear();
        (v.run.px, v.run.py) = (170., 100.);
        v.run.gun_ids[0] = 120;
    }
    let mut keys = ButtonInput::default();
    keys.press(ArrowRight);
    keys.press(ArrowUp);
    keys.press(KeyJ);
    a.world_mut().insert_resource(keys);
    a.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_micros(16667));
    a.update();
    let vectors = p(&a)
        .run
        .shots
        .iter()
        .filter(|s| !s.hostile)
        .map(|s| (s.vx, s.vy))
        .collect::<Vec<_>>();
    assert_eq!(vectors.len(), 2);
    assert!(vectors.iter().any(|&(x, y)| x > 0. && y == 0.));
    assert!(vectors.iter().any(|&(x, y)| x == 0. && y < 0.));
}

#[test]
fn native_broad_plate_draws_the_actual_offset_hit_footprint() {
    let home = Profile::new();
    let mut a = app(&home.0);
    let mut physical = Assets::<Image>::default();
    let mut image = Image::default();
    image.data = Some(vec![0; 1536 * 864 * 4]);
    let texture = physical.add(image);
    a.insert_resource(physical).insert_resource(Display {
        texture: texture.clone(),
        target: None,
    });
    a.add_systems(Update, compose.after(update));
    {
        let mut v = a.world_mut().resource_mut::<ArenaPlay>();
        v.home = false;
        v.options.reduced = true;
        v.options.auto_aim = false;
        v.run.resume_seeded(0, 0, 1, 55);
        v.run.layout.cover.clear();
        v.run.props.clear();
        v.run.enemies.truncate(1);
        let e = &mut v.run.enemies[0];
        e.kind = 0;
        e.x = 190.;
        e.y = 111.;
        e.windup = 100;
        e.hp = 20;
        (v.run.px, v.run.py) = (170., 100.);
        v.run.gun_ids[0] = 126;
    }
    key(&mut a, ArrowRight);
    key(&mut a, KeyJ);
    let (at, _, r, _) = p(&a).run.load_footprints().next().unwrap();
    assert_eq!(r, 8.);
    let (x, y) = (at.0.round() as usize * 4, at.1.round() as usize * 4);
    let images = a.world().resource::<Assets<Image>>();
    let pix = images.get(&texture).unwrap().data.as_ref().unwrap();
    assert!((y - 31..y - 15).any(|py| (x - 5..x + 6).any(|px| {
        let j = (py * 1536 + px) * 4;
        pix[j..j + 3] == [0xd2, 0xe3, 0xf5]
    })));
    for _ in 0..6 {
        key(&mut a, KeyU);
    }
    assert_eq!(p(&a).run.enemies[0].hp, 19);
}

#[path = "ranged_signal_qa.rs"]
mod ranged_signal_qa;

#[test]
fn stormwork_all_eight_really_forge_and_drop_from_seeded_caches() {
    use sparkshaft::delve::ranged_stormwork::FIRST;
    assert!(matches!(
        GUNS[FIRST].pattern[0].motion,
        sparkshaft::gun_catalog::Motion::StormLamp
    ));
    for id in FIRST..FIRST + 8 {
        let home = Profile::new();
        let mut a = app(&home.0);
        {
            let mut p = a.world_mut().resource_mut::<ArenaPlay>();
            p.home = false;
            let depth = GUNS[id].unlock.max(42);
            let found = (depth..48).any(|slot| {
                (1..255).any(|seed| {
                    p.run.resume_seeded(slot - 1, 0, 1, seed);
                    p.run.forge_available() && p.run.mode == Mode::Fork
                })
            });
            assert!(found, "Stormwork #{id}: no physically available bench");
            (p.run.px, p.run.py) = p.run.bench_spot();
        }
        key(&mut a, KeyF);
        assert!(p(&a).run.bench_ui);
        key(&mut a, Digit6);
        key(&mut a, Enter);
        assert!(p(&a).run.atelier);
        for _ in 0..GUNS.len() {
            if p(&a).run.atelier_sel == id {
                break;
            }
            key(&mut a, ArrowDown);
        }
        assert_eq!(p(&a).run.atelier_sel, id);
        key(&mut a, Enter);
        assert_eq!(p(&a).run.active_gun_id(), id);
        assert_eq!(p(&a).run.fusion.remaining(), 2);
        let forged = decode_checkpoint(&checkpoint(&p(&a).run)).unwrap();
        assert_eq!(forged.active_gun_id(), id);

        let case = Profile::new();
        let mut b = app(&case.0);
        {
            let mut p = b.world_mut().resource_mut::<ArenaPlay>();
            p.home = false;
            let seed = (1..40_000)
                .find(|&seed| {
                    p.run.resume_seeded(44, 0, 1, seed);
                    p.run.has_case() && choose_cache_reward(&p) == CaseReward::Gun(id as _)
                })
                .expect("real stormwork cache seed");
            p.run.resume_seeded(44, 0, 1, seed);
            assert_eq!(p.run.mode, Mode::Fork);
            (p.run.px, p.run.py) = p.run.case_spot();
        }
        key(&mut b, KeyF);
        assert!(p(&b).run.case_taken);
        assert!(p(&b).run.spare_guns.contains(&Some(id as u16)));
        assert_eq!(
            p(&b).loot_toast.unwrap().item,
            crate::case_toast::Item::Gun(id as u16)
        );
        let cached = decode_checkpoint(&checkpoint(&p(&b).run)).unwrap();
        assert!(cached.spare_guns.contains(&Some(id as u16)));
    }
}

#[test]
fn stormwork_native_silhouettes_are_distinct_and_export_a_catalogue_frame() {
    use sparkshaft::delve::ranged_stormwork::FIRST;
    let w = crate::hi_canvas::WIDTH;
    let mut frame = vec![0; w * crate::hi_canvas::HEIGHT * 4];
    let mut silhouettes = std::collections::HashSet::new();
    let mut scratch = frame.clone();
    let offset = (115., 80.);
    for n in 0..8 {
        let id = FIRST + n;
        scratch.fill(0);
        crate::gun_texture::draw(&mut scratch, id, offset, (1., 0.), 2.4, 0, 0);
        let stamp: Vec<_> = scratch.chunks_exact(4).map(|p| p[3] != 0).collect();
        assert!(stamp.iter().filter(|&&bit| bit).count() > 1000);
        assert!(
            silhouettes.insert(stamp),
            "Stormwork silhouette duplicated {id}"
        );
    }
    crate::font::rect(&mut frame, 0, 0, 384, 216, 0x141c28);
    crate::font::label(
        &mut frame,
        "ШТОРМОВАЯ МАСТЕРСКАЯ",
        18,
        12,
        2,
        0xe8bd90,
    );
    crate::font::label(&mut frame, "ИСКРОШАХТА / ВОСЕМЬ ШТРЕКОВЫХ ОРУДИЙ", 19, 33, 1, 0xaee1d7);
    for n in 0..8 {
        let id = FIRST + n;
        let x = 18 + (n % 4) as i32 * 89;
        let y = 50 + (n / 4) as i32 * 76;
        crate::font::rect(&mut frame, x, y, 83, 67, 0x263444);
        crate::font::seam(&mut frame, x, y, 83, 67, 0xc69b70, 0x715a49);
        crate::gun_texture::draw(
            &mut frame,
            id,
            ((x + 12) as f32, (y + 25) as f32),
            (1., 0.),
            1.9,
            0,
            0,
        );
        let label = GUNS[id].name;
        assert!(label.chars().count()<=10);
        crate::font::label(&mut frame, label, x + 4, y + 50, 1, 0xe8bd90);
        crate::font::label(
            &mut frame,
            &format!("РУБЕЖ {}", GUNS[id].unlock),
            x + 4,
            y + 59,
            1,
            0xaee1d7,
        );
    }
    if let Some(dir) = std::env::var_os("SPARK_STORMWORK_FRAME_DIR") {
        fs::write(
            PathBuf::from(dir).join("stormwork-native-armory.rgba"),
            frame,
        )
        .unwrap();
    }
}

#[test]
fn stormwork_keyboard_forges_the_gate_and_shows_its_physical_turn() {
    let id = sparkshaft::delve::ranged_stormwork::FIRST + 7;
    let home = Profile::new();
    let mut a = app(&home.0);
    {
        let mut p = a.world_mut().resource_mut::<ArenaPlay>();
        p.home = false;
        let found = (GUNS[id].unlock.max(42)..48).any(|depth| {
            (1..255).any(|seed| {
                p.run.resume_seeded(depth - 1, 0, 1, seed);
                p.run.forge_available() && p.run.mode == Mode::Fork
            })
        });
        assert!(found);
        (p.run.px, p.run.py) = p.run.bench_spot();
    }
    key(&mut a, KeyF);
    key(&mut a, Digit6);
    key(&mut a, Enter);
    for _ in 0..GUNS.len() {
        if p(&a).run.atelier_sel == id {
            break;
        }
        key(&mut a, ArrowDown);
    }
    key(&mut a, Enter);
    assert_eq!(p(&a).run.active_gun_id(), id);
    let paid = checkpoint(&p(&a).run);
    {
        let mut state = a.world_mut().resource_mut::<ArenaPlay>();
        state.run = decode_checkpoint(&paid).unwrap();
        state.run.resume_seeded(0, 0, 1, 467);
        assert_eq!(state.run.active_gun_id(), id);
        // Fixed recording position in a fresh arena, with the genuinely
        // forged model and normal keyboard ownership, not a spawned shot.
        state.run.layout.cover.clear();
        state.run.props.clear();
        (state.run.px, state.run.py) = (193., 100.);
    }
    for _ in 0..25 {
        if p(&a).run.storm_traces().count() > 0 {
            break;
        }
        let mut keys = ButtonInput::default();
        keys.press(KeyJ);
        keys.press(ArrowUp);
        a.world_mut().insert_resource(keys);
        a.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_micros(16667));
        a.update();
    }
    assert!(
        p(&a)
            .run
            .storm_traces()
            .any(|t| t.kind == sparkshaft::gun_catalog::Motion::StormGate)
    );
    let mut frame = vec![0; crate::hi_canvas::WIDTH * crate::hi_canvas::HEIGHT * 4];
    crate::delve_paint::paint_adjusted(&mut frame, &p(&a).run, false);
    if let Some(dir) = std::env::var_os("SPARK_STORMWORK_FRAME_DIR") {
        fs::write(PathBuf::from(dir).join("stormwork-live-lintel.rgba"), frame).unwrap();
    }
}

#[test]
fn real_held_flight_pause_has_native_marker_and_inventory_cancel_never_releases() {
    let home = Profile::new();
    let mut a = app(&home.0);
    let mut physical = Assets::<Image>::default();
    let mut image = Image::default();
    image.data = Some(vec![0; 1536 * 864 * 4]);
    let texture = physical.add(image);
    a.insert_resource(physical).insert_resource(Display {
        texture: texture.clone(),
        target: None,
    });
    a.add_systems(Update, compose.after(update));
    {
        let mut v = a.world_mut().resource_mut::<ArenaPlay>();
        v.home = false;
        v.options.reduced = true;
        v.options.auto_aim = false;
        v.run.resume_seeded(0, 0, 1, 55);
        v.run.layout.cover.clear();
        v.run.props.clear();
        for e in &mut v.run.enemies {
            e.x = 320.;
            e.y = 150.;
        }
        (v.run.px, v.run.py) = (170., 100.);
        v.run.gun_ids[0] = 134;
    }
    key(&mut a, ArrowRight);
    for _ in 0..12 {
        key(&mut a, KeyJ);
    }
    let at = p(&a).run.commitment_freeze().unwrap();
    let (x, y) = (at.0.round() as usize * 4, at.1.round() as usize * 4);
    let images = a.world().resource::<Assets<Image>>();
    let pix = images.get(&texture).unwrap().data.as_ref().unwrap();
    assert!((y - 21..y + 21).any(|py| (x - 18..x + 18).any(|px| {
        let j = (py * 1536 + px) * 4;
        pix[j..j + 3] == [0xcb, 0xeb, 0xf7]
    })));
    key(&mut a, KeyI);
    key(&mut a, KeyU);
    key(&mut a, Escape);
    key(&mut a, KeyU);
    assert!(!p(&a).bag_open);
    assert!(p(&a).run.commitment_freeze().is_none() && p(&a).run.shots.iter().all(|q| q.hostile));
    assert_eq!(p(&a).run.attack_count, 1);
}

#[test]
fn real_q_grimoire_cast_powers_exactly_one_school_specific_keyboard_pattern() {
    let home = Profile::new();
    let mut a = app(&home.0);
    {
        let mut v = a.world_mut().resource_mut::<ArenaPlay>();
        v.home = false;
        v.options.auto_aim = false;
        v.run.resume_seeded(0, 0, 1, 55);
        v.run.layout.cover.clear();
        v.run.props.clear();
        for e in &mut v.run.enemies {
            e.x = 320.;
            e.y = 150.;
        }
        (v.run.px, v.run.py) = (170., 100.);
        v.run.gun_ids[0] = 140;
        v.run.set_spellbook([Some(30), None, None, None, None]);
    }
    key(&mut a, ArrowRight);
    key(&mut a, KeyQ);
    assert!(p(&a).run.spell_cooldown[0] > 0);
    assert_eq!(p(&a).run.commitment_school(), Some(1));
    a.world_mut().resource_mut::<ArenaPlay>().run.shots.clear();
    key(&mut a, KeyJ);
    let mut dy = p(&a)
        .run
        .shots
        .iter()
        .filter(|s| !s.hostile)
        .map(|s| s.vy)
        .collect::<Vec<_>>();
    dy.sort_by(f32::total_cmp);
    assert_eq!(dy.len(), 3);
    assert!(dy[0] < 0. && dy[1] == 0. && dy[2] > 0.);
    assert!(p(&a).run.commitment_school().is_none());
}

#[test]
fn native_r_switch_echo_moves_one_real_artifact_ray_to_the_previous_position() {
    use sparkshaft::artifacts::Inventory;
    let home = Profile::new();
    let mut a = app(&home.0);
    let mut physical = Assets::<Image>::default();
    let mut image = Image::default();
    image.data = Some(vec![0; 1536 * 864 * 4]);
    let texture = physical.add(image);
    a.insert_resource(physical).insert_resource(Display {
        texture: texture.clone(),
        target: None,
    });
    a.add_systems(Update, compose.after(update));
    {
        let mut v = a.world_mut().resource_mut::<ArenaPlay>();
        v.home = false;
        v.options.reduced = true;
        v.options.auto_aim = false;
        v.run.resume_seeded(0, 0, 1, 55);
        v.run.layout.cover.clear();
        v.run.props.clear();
        for e in &mut v.run.enemies {
            e.x = 325.;
            e.y = 159.;
        }
        (v.run.px, v.run.py) = (170., 100.);
        v.run.gun_ids[1] = 144;
        v.run.equip_hero(Inventory {
            owned: 1 << 5,
            worn: [Some(5), None],
            tiers: [0, 0, 0, 0, 0, 5],
        });
    }
    key(&mut a, KeyR);
    assert_eq!(p(&a).run.threshold_flank(), Some((170., 100.)));
    for _ in 0..10 {
        key(&mut a, KeyS);
    }
    assert!(p(&a).run.py > 114.);
    let images = a.world().resource::<Assets<Image>>();
    let pix = images.get(&texture).unwrap().data.as_ref().unwrap();
    assert!((95 * 4..105 * 4).any(|y| (165 * 4..175 * 4).any(|x| {
        let j = (y * 1536 + x) * 4;
        pix[j..j + 3] == [0xe9, 0xca, 0xeb]
    })));
    key(&mut a, ArrowRight);
    key(&mut a, KeyJ);
    let p = &p(&a).run;
    let own = p.shots.iter().filter(|q| !q.hostile).collect::<Vec<_>>();
    assert_eq!(own.len(), 2);
    assert!(own.iter().any(|q| q.y == 100.) && own.iter().any(|q| q.y > 114.));
    assert!(p.threshold_flank().is_none());
}

#[test]
fn rescue_native_rack_stamps_and_keyboard_interlock() {
    use sparkshaft::delve::ranged_rescue::{COUNT, FIRST};
    let mut masks = std::collections::HashSet::new();
    for id in FIRST..FIRST + COUNT {
        let mut out = vec![0; crate::hi_canvas::WIDTH * crate::hi_canvas::HEIGHT * 4];
        crate::gun_texture::draw(&mut out, id, (115., 80.), (1., 0.), 2.4, 0, 0);
        let stamp: Vec<_> = out.chunks_exact(4).map(|pixel| pixel[3] != 0).collect();
        assert!(stamp.iter().filter(|&&v| v).count() > 1000);
        assert!(masks.insert(stamp));
    }
    let home = Profile::new();
    let mut a = app(&home.0);
    {
        let mut p = a.world_mut().resource_mut::<ArenaPlay>();
        p.home = false;
        p.run.resume_seeded(10, 0, 1, 0);
        p.run.layout.cover.clear();
        p.run.gun_ids[0] = (FIRST + 1) as _;
        p.run.auto_aim = false;
        p.options.auto_aim = false;
    }
    let start = p(&a).run.attack_count;
    key(&mut a, KeyJ);
    key(&mut a, KeyJ);
    assert_eq!(p(&a).run.attack_count, start);
    // Export a partially lit ready indicator using the actual in-game painter.
    if let Some(path) = std::env::var_os("SPARK_RESCUE_FRAME") {
        let mut frame = vec![0; crate::hi_canvas::WIDTH * crate::hi_canvas::HEIGHT * 4];
        crate::delve_paint::paint(&mut frame, &p(&a).run);
        fs::write(path, frame).unwrap();
    }
    key(&mut a, KeyJ);
    assert_eq!(p(&a).run.attack_count, start + 1);
    for _ in 0..27 {
        key(&mut a, KeyJ);
    }
    assert_eq!(p(&a).run.attack_count, start + 1);
}

#[test]
fn actual_line_rake_draws_its_native_stroke_and_stops_on_one_pixel_cover() {
    let home = Profile::new();
    let mut a = app(&home.0);
    let mut physical = Assets::<Image>::default();
    let mut image = Image::default();
    image.data = Some(vec![0; 1536 * 864 * 4]);
    let texture = physical.add(image);
    a.insert_resource(physical).insert_resource(Display {
        texture: texture.clone(),
        target: None,
    });
    a.add_systems(Update, compose.after(update));
    {
        let mut v = a.world_mut().resource_mut::<ArenaPlay>();
        v.home = false;
        v.options.reduced = true;
        v.options.auto_aim = false;
        v.run.resume_seeded(0, 0, 1, 55);
        v.run.layout.cover = vec![sparkshaft::delve_layout::Rect {
            x: 201,
            y: 87,
            w: 1,
            h: 25,
        }];
        v.run.props.clear();
        v.run.enemies.truncate(1);
        let e = &mut v.run.enemies[0];
        e.x = 218.;
        e.y = 100.;
        e.kind = 0;
        e.windup = 100;
        e.hp = 20;
        (v.run.px, v.run.py) = (170., 100.);
        v.run.gun_ids[0] = 151;
    }
    key(&mut a, ArrowRight);
    key(&mut a, KeyJ);
    let a_stroke = p(&a)
        .run
        .work_stroke()
        .expect("real shot advances its first segment");
    assert!(a_stroke.a.0 < a_stroke.b.0);
    let images = a.world().resource::<Assets<Image>>();
    let buf = images.get(&texture).unwrap().data.as_ref().unwrap();
    assert!((98 * 4..102 * 4).any(|py| (174 * 4..184 * 4).any(|px| {
        let j = (py * 1536 + px) * 4;
        buf[j..j + 3] == [0xff, 0xc4, 0xa1]
    })));
    for _ in 0..13 {
        key(&mut a, KeyU);
    }
    assert_eq!(p(&a).run.enemies[0].hp, 20);
    assert!(p(&a).run.shots.iter().all(|q| q.hostile));
}

#[test]
fn rescue_distance_app_aim_and_movement_report_real_range() {
    use sparkshaft::delve::ranged_rescue::{FIRST, Spacing};
    let home = Profile::new();
    let mut a = app(&home.0);
    {
        let mut p = a.world_mut().resource_mut::<ArenaPlay>();
        p.home = false;
        p.run.resume_seeded(10, 0, 1, 0);
        p.run.layout.cover.clear();
        (p.run.px, p.run.py) = (150., 140.);
        p.run.enemies.truncate(1);
        let e = &mut p.run.enemies[0];
        (e.x, e.y, e.windup, e.kind) = (171., 140., 120, 0);
        p.run.gun_ids[0] = (FIRST + 3) as _;
        p.options.auto_aim = false;
        p.options.reduced = true;
    }
    key(&mut a, ArrowRight);
    assert!(matches!(p(&a).run.rescue_spacing_hint(), Some((_, Spacing::Near))));
    if let Some(path) = std::env::var_os("SPARK_RESCUE_DISTANCE_FRAME") {
        let mut frame = vec![0; crate::hi_canvas::WIDTH * crate::hi_canvas::HEIGHT * 4];
        crate::delve_paint::paint_adjusted(&mut frame, &p(&a).run, true);
        fs::write(path, frame).unwrap();
    }
    key(&mut a, KeyJ);
    key(&mut a, KeyA);
    key(&mut a, KeyA);
    key(&mut a, ArrowRight);
    assert!(matches!(p(&a).run.rescue_spacing_hint(), Some((_, Spacing::InBand))));
    assert_eq!(p(&a).run.attack_count, 1);
}

#[test]
fn shutter_key_firing_shows_two_open_rails_after_closed_phase_in_reduced_native_view() {
    let home = Profile::new();
    let mut a = app(&home.0);
    let mut physical = Assets::<Image>::default();
    let mut image = Image::default();
    image.data = Some(vec![0; 1536 * 864 * 4]);
    let texture = physical.add(image);
    a.insert_resource(physical).insert_resource(Display { texture: texture.clone(), target:None });
    a.add_systems(Update, compose.after(update));
    {
        let mut v=a.world_mut().resource_mut::<ArenaPlay>();
        v.home=false;
        v.options.reduced=true;
        v.options.auto_aim=false;
        v.run.resume_seeded(0,0,1,55);
        (v.run.px,v.run.py)=(160.,100.);
        v.run.layout.cover.clear();
        v.run.props.clear();
        v.run.enemies.truncate(1);
        let e=&mut v.run.enemies[0];
        (e.x,e.y,e.windup)=(333.,161.,500);
        v.run.gun_ids[0]=170;
    }
    key(&mut a, ArrowRight);
    key(&mut a, KeyJ);
    assert!(!p(&a).run.structure_layers().next().unwrap().1);
    for _ in 0..3 {key(&mut a,KeyU);}
    let ((x,y),open)=p(&a).run.structure_layers().next().unwrap();
    assert!(open);
    let (x,y)=(x.round() as usize *4,y.round() as usize*4);
    let imgs=a.world().resource::<Assets<Image>>();
    let pix=imgs.get(&texture).unwrap().data.as_ref().unwrap();
    for (a,b) in [(x-12,x-4),(x+8,x+16)] {
        assert!((y-8..y+12).any(|row| (a..b).any(|col|{
            let i=(row*1536+col)*4;
            pix[i..i+3]==[0xaa,0xe5,0xee]
        })));
    }
}

#[test]
fn staple_keyboard_draws_two_actual_contact_lobes_and_leaves_middle_foe_alone() {
    let home=Profile::new();
    let mut a=app(&home.0);
    let mut physical=Assets::<Image>::default();
    let mut image=Image::default();
    image.data=Some(vec![0;1536*864*4]);
    let texture=physical.add(image);
    a.insert_resource(physical).insert_resource(Display{texture:texture.clone(),target:None});
    a.add_systems(Update,compose.after(update));
    {
        let mut v=a.world_mut().resource_mut::<ArenaPlay>();
        v.home=false;v.options.reduced=true;v.options.auto_aim=false;
        assert!((0..12).any(|depth| {
            v.run.resume_seeded(depth,0,1,55);
            v.run.mode==Mode::Fight && v.run.enemies.len()>=3
        }));
        (v.run.px,v.run.py)=(160.,100.);
        v.run.layout.cover.clear();v.run.props.clear();
        v.run.enemies.truncate(3);
        for (n,e) in v.run.enemies.iter_mut().enumerate() {
            (e.x,e.y,e.kind,e.windup,e.hp)=(196.,[87.,113.,100.][n],0,500,20);
        }
        assert_eq!(v.run.enemies.len(),3);
        v.run.gun_ids[0]=174;
    }
    key(&mut a,ArrowRight);key(&mut a,KeyJ);
    let (p0,p1)=p(&a).run.workshop_staples().next().unwrap();
    let imgs=a.world().resource::<Assets<Image>>();
    let pix=imgs.get(&texture).unwrap().data.as_ref().unwrap();
    for (x,y) in [p0,p1] {
        let x=x.round() as usize*4;let y=y.round() as usize*4;
        assert!((y-8..y+12).any(|row|(x-4..x+8).any(|col|{
            let i=(row*1536+col)*4;
            pix[i..i+3]==[0xf3,0xde,0xb8]
        })));
    }
    for _ in 0..7 {key(&mut a,KeyU);}
    assert!(p(&a).run.enemies[..2].iter().all(|e|e.hp<20));
    assert_eq!(p(&a).run.enemies[2].hp,20);
}

#[test]
fn stride_switch_native_wake_reacts_to_keyboard_crossing_without_a_second_projectile() {
    let home = Profile::new();
    let mut a = app(&home.0);
    let mut physical = Assets::<Image>::default();
    let mut image = Image::default();
    image.data = Some(vec![0;1536*864*4]);
    let texture = physical.add(image);
    a.insert_resource(physical).insert_resource(Display { texture: texture.clone(), target: None });
    a.add_systems(Update, compose.after(update));
    {
        let mut v = a.world_mut().resource_mut::<ArenaPlay>();
        v.home = false;
        v.options.reduced = true;
        v.options.auto_aim = false;
        v.run.resume_seeded(0,0,1,55);
        (v.run.px,v.run.py)=(170.,100.);
        v.run.layout.cover.clear();
        v.run.props.clear();
        v.run.enemies.truncate(1);
        let e=&mut v.run.enemies[0];
        (e.x,e.y,e.windup)=(328.,165.,500);
        v.run.gun_ids[0]=159;
    }
    key(&mut a,ArrowRight);
    key(&mut a,KeyJ);
    for _ in 0..5 {key(&mut a,KeyS);}
    let (origin,toward)=p(&a).run.cadence_stride_guides().next().unwrap();
    assert!(toward.0>origin.0+10.);
    let (x,y)=(origin.0.round() as usize *4, origin.1.round() as usize *4);
    {
        let images=a.world().resource::<Assets<Image>>();
        let pixels=images.get(&texture).unwrap().data.as_ref().unwrap();
        assert!((y-8..y+12).any(|row|(x..x+48).any(|col|{
            let n=(row*1536+col)*4;
            pixels[n..n+3]==[0xff,0xe0,0xaa]
        })));
    }
    for _ in 0..6 {key(&mut a,KeyW);}
    let shots=&p(&a).run.shots;
    assert_eq!(shots.len(),1);
    assert!(shots[0].vx.abs()<0.01 && shots[0].vy< -2.);
    assert_eq!(p(&a).run.attack_count,1);
    assert!(p(&a).run.cadence_stride_guides().next().is_none());
}
