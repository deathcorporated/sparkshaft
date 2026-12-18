// SPDX-License-Identifier: GPL-3.0-only
//! Drive the same keyboard dispatch system that the installed game uses.
//! Synthetic App inputs are reproducible and touch no player profile files.
use super::*;
use KeyCode::*;
use sparkshaft::delve_forge::{FusedGun, Weapon};

fn arena() -> App {
    let mut p = load_play(&[], None).unwrap();
    p.run.resume_seeded(0, 0, 1, 192);
    assert_eq!(p.run.mode, Mode::Fight);
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(p)
        .add_systems(Update, update);
    app
}

fn play(app: &App) -> &ArenaPlay {
    app.world().resource::<ArenaPlay>()
}

fn frame(app: &mut App, keys: ButtonInput<KeyCode>) {
    app.world_mut().insert_resource(keys);
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_micros(16_667));
    app.update();
}

fn tap(app: &mut App, key: KeyCode) {
    let mut keys = ButtonInput::default();
    keys.press(key);
    frame(app, keys);
}

fn bag_assets(
    run: &Run,
) -> (
    [Option<FusedGun>; 2],
    [Option<sparkshaft::gun_catalog::GunId>; 4],
    [sparkshaft::gun_catalog::GunId; 3],
) {
    (run.fusion.slots, run.spare_guns, run.gun_ids)
}

fn step_to(app: &mut App, index: usize, arrow: KeyCode) {
    for _ in 0..16 {
        if play(app).bag_choice == index {
            return;
        }
        tap(app, arrow);
    }
    assert_eq!(play(app).bag_choice, index, "unreachable via {arrow:?}");
}

#[test]
fn inventory_enter_moves_once_then_held_button_does_not_repeat() {
    let mut app = arena();
    {
        let mut p = app.world_mut().resource_mut::<ArenaPlay>();
        p.run.fusion.slots[1] = None;
        p.run.spare_guns[0] = Some(5);
    }
    let tick = play(&app).run.tick;
    tap(&mut app, KeyI);
    assert!(play(&app).bag_open);
    assert_eq!(play(&app).bag_choice, 0);
    assert_eq!(
        play(&app).run.tick,
        tick,
        "inventory input pauses the combat tick"
    );
    tap(&mut app, Enter);
    let p = play(&app);
    assert_eq!(p.run.spare_guns[0], None);
    assert_eq!(p.run.fusion.slots.iter().flatten().count(), 2);
    let after = bag_assets(&p.run);
    let mut hold = ButtonInput::default();
    hold.press(Enter);
    hold.clear_just_pressed(Enter);
    frame(&mut app, hold.clone());
    frame(&mut app, hold);
    assert_eq!(bag_assets(&play(&app).run), after);
    tap(&mut app, Escape);
    assert!(!play(&app).bag_open);
    assert_eq!(
        bag_assets(&play(&app).run),
        after,
        "Escape only closes the menu"
    );
}

#[test]
fn full_bag_and_full_hotbar_refuse_without_destroying_anything() {
    let mut app = arena();
    {
        let mut p = app.world_mut().resource_mut::<ArenaPlay>();
        p.run.spare_guns = [Some(19), Some(20), Some(21), Some(22)];
    }
    let before = bag_assets(&play(&app).run);
    tap(&mut app, KeyI);
    tap(&mut app, Enter);
    assert_eq!(bag_assets(&play(&app).run), before);
    assert!(
        play(&app).bag_notice.is_some(),
        "full hotbar needs an explanation"
    );
    step_to(&mut app, 5, ArrowRight);
    tap(&mut app, Enter);
    assert_eq!(bag_assets(&play(&app).run), before);
    assert!(
        play(&app).bag_notice.is_some(),
        "full bag needs an explanation"
    );
    tap(&mut app, KeyI);
    assert!(!play(&app).bag_open);
    assert_eq!(bag_assets(&play(&app).run), before);
}

#[test]
fn keyboard_can_roundtrip_a_whole_hybrid_without_flattening_any_parts() {
    let mut app = arena();
    let hybrid = FusedGun {
        weapon: Weapon::Fan,
        patterns: 3,
        relics: 3,
    };
    {
        let mut p = app.world_mut().resource_mut::<ArenaPlay>();
        use sparkshaft::delve_forge::Item::{MarkSeal, RingEtching};
        assert!(p.run.fusion.open(6, true, false));
        for relic in [RingEtching, MarkSeal] {
            assert!(p.run.fusion.award_relic(relic));
            p.run.fusion.fuse_relic(1, relic).unwrap();
        }
        p.run.fusion.leave();
        p.run.fusion.slots[1].as_mut().unwrap().patterns |= 1;
        assert_eq!(p.run.fusion.slots[1], Some(hybrid));
        p.run.gun_ids[1] = 18;
    }
    tap(&mut app, KeyI);
    step_to(&mut app, 5, KeyD);
    tap(&mut app, Enter);
    assert_eq!(play(&app).run.fusion.slots[1], None);
    assert_eq!(play(&app).run.spare_guns[0], Some(18));
    // Archive the whole object, not just its catalog ID. Restore first, then
    // use the real keyboard to move it back onto the hotbar.
    let parked = decode_checkpoint(&checkpoint(&play(&app).run)).unwrap();
    assert_eq!(parked.spare_gun_meta[0].unwrap().gun, hybrid);
    app.world_mut().resource_mut::<ArenaPlay>().run = parked;
    step_to(&mut app, 0, ArrowLeft);
    tap(&mut app, Enter);
    let p = play(&app);
    assert_eq!(p.run.fusion.slots[1], Some(hybrid));
    assert_eq!(p.run.gun_ids[1], 18);
    assert_eq!(p.run.spare_guns[0], None);
}

fn bench(app: &mut App) {
    {
        let mut p = app.world_mut().resource_mut::<ArenaPlay>();
        p.run.resume_seeded(5, 0, 1, 13);
        assert!(p.run.forge_available() && p.run.enemies.is_empty());
        (p.run.px, p.run.py) = p.run.bench_spot();
    }
    tap(app, KeyF);
    assert!(play(app).run.bench_ui);
}
fn bench_focus(app: &mut App, index: usize) {
    // Put the cursor on a specific cell to test Enter independently of the
    // directional layout. A separate public test covers traversal.
    app.world_mut().resource_mut::<ArenaPlay>().run.bench_cursor = index;
}

#[test]
fn forge_preview_unload_escape_are_free_and_result_enter_consumes_one_charge() {
    use sparkshaft::delve::bench_grid::{BenchSocket, BenchSource};
    let mut app = arena();
    bench(&mut app);
    let before = bag_assets(&play(&app).run);
    let full = play(&app).run.fusion.remaining();

    bench_focus(&mut app, 3);
    tap(&mut app, Enter);
    assert_eq!(play(&app).run.fusion.remaining(), full);
    assert_ne!(play(&app).run.bench_notice, 0);

    bench_focus(&mut app, 7);
    tap(&mut app, Enter);
    bench_focus(&mut app, 8);
    tap(&mut app, Enter);
    let preview = play(&app).run.bench_preview().unwrap();
    let planned = play(&app).run.bench_draft.loaded;
    assert_eq!(
        planned[BenchSocket::Base as usize],
        Some(BenchSource::Equipped(0))
    );
    assert_eq!(
        planned[BenchSocket::Donor as usize],
        Some(BenchSource::Equipped(1))
    );
    assert_eq!(play(&app).run.fusion.remaining(), full);
    assert_eq!(bag_assets(&play(&app).run), before);

    tap(&mut app, Enter);
    assert_eq!(
        play(&app).run.bench_draft.loaded,
        planned,
        "a source cannot be reserved twice"
    );
    assert_eq!(play(&app).run.fusion.remaining(), full);
    bench_focus(&mut app, 1);
    tap(&mut app, Enter);
    assert!(play(&app).run.bench_draft.loaded[BenchSocket::Donor as usize].is_none());
    assert_eq!(bag_assets(&play(&app).run), before);
    tap(&mut app, Escape);
    assert!(!play(&app).run.bench_ui);
    assert_eq!(bag_assets(&play(&app).run), before);
    assert_eq!(play(&app).run.fusion.spent_at(6), Some(0));

    tap(&mut app, KeyF);
    assert!(play(&app).run.bench_ui);
    assert_eq!(play(&app).run.bench_draft.loaded, [None; 3]);
    for cell in [7, 8, 3] {
        bench_focus(&mut app, cell);
        tap(&mut app, Enter);
    }
    let p = play(&app);
    assert_eq!(p.run.fusion.remaining(), full - 1);
    assert_eq!(p.run.fusion.spent_at(6), Some(1));
    assert_eq!(p.run.fusion.slots, [Some(preview.gun), None]);
    assert_eq!(p.run.bench_draft.loaded, [None; 3]);
    tap(&mut app, Enter);
    assert_eq!(
        play(&app).run.fusion.remaining(),
        full - 1,
        "no double fabrication"
    );
}

#[test]
fn grimoire_access_and_roundtrip_are_keyboard_only_and_keep_the_spell() {
    let mut app = arena();
    {
        let mut p = app.world_mut().resource_mut::<ArenaPlay>();
        p.home = true;
        p.town.hero.recognize_completion(true, 6, true);
        assert!(p.town.hero.choose_school(1));
        assert!(p.town.hero.learn(30));
    }
    tap(&mut app, KeyB);
    assert!(play(&app).town.magic_menu);
    tap(&mut app, Tab);
    assert_eq!(play(&app).town.magic_focus, Some(0));
    tap(&mut app, Enter);
    assert_eq!(
        play(&app).town.hero.slots,
        [Some(30), None, None, None, None]
    );
    tap(&mut app, Enter);
    assert_eq!(play(&app).town.hero.slots.iter().flatten().count(), 1);
    tap(&mut app, ArrowDown);
    tap(&mut app, KeyS);
    assert_eq!(play(&app).town.magic_focus, Some(10));
    tap(&mut app, Enter);
    assert_eq!(play(&app).town.hero.slots, [None; 5]);
    assert!(play(&app).town.hero.knows(30));
    tap(&mut app, Escape);
    assert!(!play(&app).town.magic_menu);
    assert!(play(&app).town.hero.knows(30));
}

#[test]
fn city_artifact_equip_unequip_has_no_cost_and_never_destroys_owned_item() {
    let mut app = arena();
    {
        let mut p = app.world_mut().resource_mut::<ArenaPlay>();
        p.home = true;
        assert!(p.town.artifacts.owns(0));
        p.town.artifacts.worn = [None; 2];
    }
    let wallet = play(&app).town.profile.tokens;
    tap(&mut app, KeyI);
    assert!(play(&app).town.artifact_menu);
    tap(&mut app, Enter);
    assert_eq!(play(&app).town.artifacts.worn, [Some(0), None]);
    tap(&mut app, Enter);
    assert_eq!(play(&app).town.artifacts.worn, [Some(0), None]);
    tap(&mut app, ArrowDown);
    assert!(play(&app).town.artifact_hot);
    tap(&mut app, Enter);
    tap(&mut app, Escape);
    assert!(!play(&app).town.artifact_menu);
    assert_eq!(play(&app).town.artifacts.worn, [None; 2]);
    assert!(play(&app).town.artifacts.owns(0));
    assert_eq!(play(&app).town.profile.tokens, wallet);
}

#[test]
fn pointer_matches_half_open_grid_at_1x_4x_and_fractional_dpi_and_cancels_gaps() {
    use super::inventory_pointer::PointerFrame;
    use crate::slot_grid::Grid;
    let grid = Grid::new(12, 20, 2, 1, 24, 3);
    for (w, h, dpi) in [
        (384, 216, 1.),
        (1536, 864, 1.),
        (1280, 800, 1.25),
        (1600, 900, 2.),
    ] {
        let mut window = Window {
            resolution: WindowResolution::new(w, h).with_scale_factor_override(dpi),
            ..default()
        };
        let point = |window: &mut Window, x: f32, y: f32| {
            window.set_cursor_position(Some(Vec2::new(
                x / 384. * window.width(),
                y / 216. * window.height(),
            )));
        };
        let hit = |p: PointerFrame| p.point.and_then(|(x, y)| grid.hit(x, y));
        for (x, result) in [
            (12.5, Some(0)),
            (35.5, Some(0)),
            (36.5, None),
            (38.5, None),
            (39.5, Some(1)),
            (63.5, None),
        ] {
            point(&mut window, x, 24.5);
            assert_eq!(
                hit(PointerFrame::new(None, Some(&window))),
                result,
                "{w}×{h}@{dpi} x={x}"
            );
        }
        let mut capture = None;
        let mut mouse = ButtonInput::default();
        point(&mut window, 18.5, 24.5);
        mouse.press(MouseButton::Left);
        let press = PointerFrame::new(Some(&mouse), Some(&window));
        assert_eq!(press.drag(&mut capture, hit(press)), None);
        assert_eq!(capture, Some(0));
        mouse.clear_just_pressed(MouseButton::Left);
        point(&mut window, 38.5, 24.5);
        mouse.release(MouseButton::Left);
        let release = PointerFrame::new(Some(&mouse), Some(&window));
        assert_eq!(release.drag(&mut capture, hit(release)), None);
        assert_eq!(capture, None);
    }
}

fn pointer_window(app: &mut App) -> Entity {
    // Deliberately non-integer DPI and different aspect ratio than 384×216.
    app.world_mut().init_resource::<ButtonInput<MouseButton>>();
    app.world_mut()
        .spawn((
            Window {
                resolution: WindowResolution::new(1280, 800).with_scale_factor_override(1.25),
                ..default()
            },
            PrimaryWindow,
        ))
        .id()
}

fn mouse(app: &mut App, window: Entity, logical: (f32, f32), pressed: bool) {
    {
        let mut window = app.world_mut().get_mut::<Window>(window).unwrap();
        let physical_ui_point = Vec2::new(
            logical.0 * window.width() / 384.,
            logical.1 * window.height() / 216.,
        );
        window.set_cursor_position(Some(physical_ui_point));
    }
    {
        let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
        buttons.clear_just_pressed(MouseButton::Left);
        buttons.clear_just_released(MouseButton::Left);
        if pressed {
            buttons.press(MouseButton::Left);
        } else {
            buttons.release(MouseButton::Left);
        }
    }
    frame(app, ButtonInput::default());
}

fn center(rect: crate::slot_grid::SlotRect) -> (f32, f32) {
    let (x, y) = rect.center();
    (x as f32 + 0.5, y as f32 + 0.5)
}

#[test]
fn real_arena_drag_changes_inventory_only_at_valid_release() {
    use crate::arena_bag_paint::{BAG_HOTBAR, BAG_RESERVE};
    let mut app = arena();
    let window = pointer_window(&mut app);
    {
        let mut p = app.world_mut().resource_mut::<ArenaPlay>();
        p.run.fusion.slots[1] = None;
        p.run.spare_guns[0] = Some(5);
    }
    tap(&mut app, KeyI);
    let before = bag_assets(&play(&app).run);
    let source = center(BAG_RESERVE.rect(0).unwrap());
    let occupied = BAG_HOTBAR.rect(0).unwrap();
    let empty = center(BAG_HOTBAR.rect(1).unwrap());
    let gap = ((occupied.x + occupied.w) as f32 + 0.5, source.1);
    assert_eq!(
        crate::arena_bag_paint::hit(gap.0 as i32, gap.1 as i32),
        None
    );

    mouse(&mut app, window, source, true);
    assert_eq!(bag_assets(&play(&app).run), before, "press cannot transfer");
    mouse(&mut app, window, gap, false);
    assert_eq!(
        bag_assets(&play(&app).run),
        before,
        "release in gap cancels"
    );

    mouse(&mut app, window, source, true);
    mouse(&mut app, window, center(occupied), false);
    assert_eq!(
        bag_assets(&play(&app).run),
        before,
        "occupied destination refuses"
    );
    assert!(play(&app).bag_notice.is_some());

    mouse(&mut app, window, source, true);
    mouse(&mut app, window, empty, false);
    let now = &play(&app).run;
    assert_eq!(now.spare_guns[0], None);
    assert_eq!(now.fusion.slots[0], before.0[0]);
    assert_eq!(now.fusion.slots[1].unwrap().weapon, Weapon::Fan);
    assert_eq!(now.gun_ids[Weapon::Fan.index()], 5);
    let moved = bag_assets(now);
    frame(&mut app, ButtonInput::default());
    assert_eq!(
        bag_assets(&play(&app).run),
        moved,
        "same release cannot duplicate"
    );
}

#[test]
fn real_town_grimoire_drag_uses_exact_slot_and_rejects_duplicate() {
    use crate::town_runtime::{SPELL_HOTBAR, SPELL_STORE};
    let mut app = arena();
    let window = pointer_window(&mut app);
    {
        let mut p = app.world_mut().resource_mut::<ArenaPlay>();
        p.home = true;
        p.town.hero.recognize_completion(true, 6, true);
        assert!(p.town.hero.choose_school(1));
        assert!(p.town.hero.learn(30));
    }
    tap(&mut app, KeyB);
    tap(&mut app, Tab);
    let learned = center(SPELL_STORE.rect(0).unwrap());
    let wanted = center(SPELL_HOTBAR.rect(3).unwrap());
    mouse(&mut app, window, learned, true);
    assert_eq!(play(&app).town.hero.slots, [None; 5]);
    mouse(&mut app, window, wanted, false);
    assert_eq!(
        play(&app).town.hero.slots,
        [None, None, None, Some(30), None]
    );

    mouse(&mut app, window, learned, true);
    mouse(
        &mut app,
        window,
        center(SPELL_HOTBAR.rect(0).unwrap()),
        false,
    );
    assert_eq!(
        play(&app).town.hero.slots,
        [None, None, None, Some(30), None]
    );

    mouse(&mut app, window, wanted, true);
    mouse(&mut app, window, learned, false);
    assert_eq!(play(&app).town.hero.slots, [None; 5]);
    assert!(play(&app).town.hero.knows(30));
}

#[test]
fn real_forge_drag_reserves_and_click_consumes_exactly_one_use() {
    use crate::delve_paint::bench_grid_paint::hit;
    use sparkshaft::delve::bench_grid::BenchSource;
    let mut app = arena();
    let window = pointer_window(&mut app);
    bench(&mut app);
    let base_src = (71.5, 83.5);
    let donor_src = (159.5, 83.5);
    let base_dst = (312.5, 84.5);
    let donor_dst = (312.5, 99.5);
    let result = (284.5, 157.5);
    for (point, id) in [
        (base_src, 7),
        (donor_src, 8),
        (base_dst, 0),
        (donor_dst, 1),
        (result, 3),
    ] {
        assert_eq!(hit(point.0 as i32, point.1 as i32), Some(id));
    }
    let original = bag_assets(&play(&app).run);
    mouse(&mut app, window, base_src, true);
    mouse(&mut app, window, base_dst, false);
    mouse(&mut app, window, donor_src, true);
    mouse(&mut app, window, donor_dst, false);
    assert_eq!(
        play(&app).run.bench_draft.loaded,
        [
            Some(BenchSource::Equipped(0)),
            Some(BenchSource::Equipped(1)),
            None
        ]
    );
    assert_eq!(bag_assets(&play(&app).run), original);
    assert_eq!(play(&app).run.fusion.remaining(), 3);
    mouse(&mut app, window, result, true);
    assert_eq!(play(&app).run.fusion.remaining(), 3);
    mouse(&mut app, window, result, false);
    assert_eq!(play(&app).run.fusion.remaining(), 2);
    assert_eq!(play(&app).run.fusion.slots[1], None);
    frame(&mut app, ButtonInput::default());
    assert_eq!(play(&app).run.fusion.remaining(), 2);
}

#[path = "independent_gear_qa.rs"]
mod independent_gear_qa;

#[test]
fn module_stamps_focus_and_enter_use_actual_kit_once() {
    use sparkshaft::delve_build::Effect;
    let mut app = arena();
    {
        let mut p = app.world_mut().resource_mut::<ArenaPlay>();
        p.run.resume_seeded(15, 0, 1, 192);
        p.run.upgrade_kits = 1;
    }
    tap(&mut app, KeyI);
    assert!(play(&app).bag_open);
    step_to(&mut app, 6, ArrowRight);
    assert_eq!(play(&app).run.build.stats().level(Effect::Bounce), 0);
    tap(&mut app, Enter);
    let p = play(&app);
    assert_eq!(p.run.upgrade_kits, 0);
    assert_eq!(p.run.build.stats().level(Effect::Bounce), 3);
    assert_eq!(p.run.build.stats().level(Effect::Pierce), 0);
    for (width, height, env) in [
        (1536, 864, "SPARK_MODULE_FRAME"),
        (384, 216, "SPARK_MODULE_FALLBACK"),
    ] {
        let mut pixels = vec![0; width * height * 4];
        crate::arena_bag_paint::paint(&mut pixels, &p.run, p.bag_choice, None, None, None);
        assert!(pixels.iter().any(|&v| v != 0));
        if let Some(path) = std::env::var_os(env) {
            std::fs::write(path, pixels).unwrap();
        }
    }
    tap(&mut app, Enter);
    assert_eq!(play(&app).run.build.stats().level(Effect::Bounce), 3);
    tap(&mut app, Escape);
    assert!(!play(&app).bag_open);
}
