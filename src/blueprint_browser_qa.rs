// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use crate::controls::Action as Bind;
use bevy::prelude::*;
use sparkshaft::{
    blueprint_browser::{Filter, Focus, Group},
    gun_catalog::GUNS,
};
use std::time::Duration;
fn key(a: &mut App, k: KeyCode) {
    let mut keys = ButtonInput::default();
    keys.press(k);
    a.world_mut().insert_resource(keys);
    a.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_micros(16667));
    a.update();
}
fn p(a: &App) -> &ArenaPlay {
    a.world().resource::<ArenaPlay>()
}
fn app(depth: usize) -> App {
    let mut game = load_play(&[], None).unwrap();
    game.home = false;
    game.run.resume_seeded(depth, 0, 1, 55);
    assert!(game.run.forge_available());
    (game.run.px, game.run.py) = game.run.bench_spot();
    game.controls
        .set(Bind::MenuDown, Some(KeyCode::KeyZ), None)
        .unwrap();
    let mut a = App::new();
    a.init_resource::<Time>()
        .insert_resource(ButtonInput::<KeyCode>::default())
        .insert_resource(game)
        .add_systems(Update, update);
    a
}
fn open(a: &mut App) {
    key(a, KeyCode::KeyF);
    assert!(p(a).run.bench_ui);
    key(a, KeyCode::Digit6);
    key(a, KeyCode::Enter);
    assert!(p(a).run.atelier);
}
#[test]
fn physical_workbench_shortcuts_remapped_navigation_and_cancel_are_side_effect_free() {
    use KeyCode::*;
    let mut a = app(41);
    open(&mut a);
    let charges = p(&a).run.fusion.remaining();
    let start = p(&a).run.gun_ids;
    key(&mut a, End);
    assert_eq!(p(&a).run.atelier_sel, GUNS.len() - 1);
    key(&mut a, PageUp);
    assert_eq!(p(&a).run.atelier_sel, GUNS.len() - 1 - 6);
    key(&mut a, PageDown);
    assert_eq!(p(&a).run.atelier_sel, GUNS.len() - 1);
    key(&mut a, Home);
    assert_eq!(p(&a).run.atelier_sel, 0);
    key(&mut a, ArrowDown);
    assert_eq!(p(&a).run.atelier_sel, 0);
    key(&mut a, KeyZ);
    assert_eq!(p(&a).run.atelier_sel, 1);
    key(&mut a, Home);
    key(&mut a, ArrowUp);
    assert_eq!(p(&a).run.atelier_browser.focus, Focus::Groups);
    key(&mut a, ArrowRight);
    assert_eq!(p(&a).run.atelier_browser.group, Group::Volley);
    key(&mut a, ArrowUp);
    key(&mut a, ArrowRight);
    assert_eq!(p(&a).run.atelier_browser.filter, Filter::Eligible);
    key(&mut a, Enter);
    assert_eq!(p(&a).run.atelier_browser.focus, Focus::Rows);
    assert_eq!(p(&a).run.fusion.remaining(), charges);
    assert_eq!(p(&a).run.gun_ids, start);
    key(&mut a, Escape);
    assert!(!p(&a).run.atelier);
    assert_eq!(p(&a).run.fusion.remaining(), charges);
    assert_eq!(p(&a).run.gun_ids, start);
}
#[test]
fn physical_end_can_confirm_exact_catalog_id_and_costs_one_charge() {
    use KeyCode::*;
    let mut a = app(41);
    open(&mut a);
    let old = p(&a).run.active_gun_id();
    key(&mut a, Tab);
    assert_ne!(p(&a).run.active_gun_id(), old);
    key(&mut a, End);
    let before = p(&a).run.fusion.remaining();
    let last = p(&a).run.atelier_sel;
    assert_eq!(last, GUNS.len() - 1);
    if GUNS[last].unlock > p(&a).run.room + 1 {
        key(&mut a, Enter);
        assert_eq!(p(&a).run.fusion.remaining(), before);
        assert!(p(&a).run.atelier);
        key(&mut a, Home);
        key(&mut a, ArrowUp);
        key(&mut a, ArrowUp);
        key(&mut a, ArrowRight);
        key(&mut a, Enter);
        key(&mut a, End);
    }
    let id = p(&a).run.atelier_sel;
    assert_eq!(
        id,
        GUNS.iter()
            .rposition(|g| g.unlock <= p(&a).run.room + 1)
            .unwrap()
    );
    if let Some(dir) = std::env::var_os("SPARK_BLUEPRINT_TEST_FRAMES") {
        let mut pixels = vec![0; 1536 * 864 * 4];
        delve_paint::paint(&mut pixels, &p(&a).run);
        std::fs::write(PathBuf::from(dir).join("blueprint-native.rgba"), pixels).unwrap();
    }
    key(&mut a, Enter);
    assert_eq!(p(&a).run.active_gun_id(), id);
    assert_eq!(p(&a).run.fusion.remaining() + 1, before);
    assert!(!p(&a).run.atelier);
}

#[test]
fn exact_locked_result_and_overflow_do_not_fabricate() {
    use KeyCode::*;
    let mut a = app(5);
    open(&mut a);
    key(&mut a, End);
    let before = p(&a).run.fusion.remaining();
    let guns = p(&a).run.gun_ids;
    assert!(GUNS[p(&a).run.atelier_sel].unlock > 6);
    key(&mut a, Enter);
    assert_eq!(p(&a).run.bench_notice, 4);
    assert_eq!(p(&a).run.fusion.remaining(), before);
    assert_eq!(p(&a).run.gun_ids, guns);
    a.world_mut().resource_mut::<ArenaPlay>().run.atelier_sel = usize::MAX;
    key(&mut a, Enter);
    assert_eq!(p(&a).run.fusion.remaining(), before);
    assert_eq!(p(&a).run.gun_ids, guns);
    assert!(p(&a).run.atelier);
    key(&mut a, Escape);
    assert!(!p(&a).run.atelier);
}
