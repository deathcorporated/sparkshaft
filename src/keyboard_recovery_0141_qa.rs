// SPDX-License-Identifier: GPL-3.0-only
//! Fixed emergency settings key must work while a transient guide owns arrows.
use super::*;
use KeyCode::*;

#[test]
fn guide_cannot_swallow_fixed_f10_settings_and_underlying_run_never_advances() {
    use crate::controls::{Action, Controls};
    let mut p = load_play(&[], None).unwrap();
    p.run.mode = Mode::Fight;
    p.controls = Controls::default();
    p.controls.set(Action::Settings, Some(KeyZ), None).unwrap();
    let mut a = App::new();
    a.init_resource::<Time>()
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(p)
        .add_systems(Update, update);
    let press = |a: &mut App, key| {
        let mut input = ButtonInput::default();
        input.press(key);
        a.insert_resource(input);
        a.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_micros(16667));
        a.update();
    };
    press(&mut a, KeyK);
    let p = a.world().resource::<ArenaPlay>();
    assert!(p.field_guide.is_some());
    assert!(!p.settings_open);
    let before = (p.run.attack_count, p.run.hp, p.run.px, p.run.py);
    press(&mut a, F10);
    let p = a.world().resource::<ArenaPlay>();
    assert!(
        p.settings_open,
        "F10 should reach emergency settings even while guide is open and Settings is remapped"
    );
    assert_eq!((p.run.attack_count, p.run.hp, p.run.px, p.run.py), before);
    press(&mut a, KeyC);
    assert!(a.world().resource::<ArenaPlay>().controls_menu.is_some());
    press(&mut a, Escape);
    press(&mut a, Escape);
    press(&mut a, KeyK);
    assert!(a.world().resource::<ArenaPlay>().field_guide.is_some());
    press(&mut a, KeyZ);
    let p = a.world().resource::<ArenaPlay>();
    assert!(p.settings_open && p.field_guide.is_none());
}

#[test]
fn f10_in_open_key_editor_still_requests_reset_and_escape_returns_to_settings_then_game() {
    let mut p = load_play(&[], None).unwrap();
    p.run.mode = Mode::Fight;
    let mut a = App::new();
    a.init_resource::<Time>()
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(p)
        .add_systems(Update, update);
    let press = |a: &mut App, key| {
        let mut k = ButtonInput::default();
        k.press(key);
        a.insert_resource(k);
        a.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_micros(16667));
        a.update();
    };
    press(&mut a, KeyK);
    press(&mut a, F10);
    press(&mut a, KeyC);
    press(&mut a, F10);
    assert!(
        a.world()
            .resource::<ArenaPlay>()
            .controls_menu
            .as_ref()
            .unwrap()
            .restoring
    );
    press(&mut a, Escape);
    assert!(
        !a.world()
            .resource::<ArenaPlay>()
            .controls_menu
            .as_ref()
            .unwrap()
            .restoring
    );
    press(&mut a, Escape);
    assert!(a.world().resource::<ArenaPlay>().settings_open);
    press(&mut a, Escape);
    let p = a.world().resource::<ArenaPlay>();
    assert!(!p.settings_open && p.field_guide.is_none());
    assert_eq!(p.run.mode, Mode::Fight);
}
