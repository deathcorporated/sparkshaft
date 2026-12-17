// SPDX-License-Identifier: GPL-3.0-only
//! Drives the production update system, not a reimplementation of its key map.
use super::*;
use KeyCode::*;
use sparkshaft::delve::side_contour::{Contour, EVENT, PANELS};

fn app() -> App {
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(load_play(&[], None).unwrap())
        .add_systems(Update, update);
    app
}

fn tap(app: &mut App, pressed: &[KeyCode]) {
    let mut keys = ButtonInput::default();
    for &key in pressed {
        keys.press(key);
    }
    app.world_mut().insert_resource(keys);
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_micros(16_667));
    app.update();
}

#[test]
fn f_calibrates_seeded_contour_without_changing_the_room_route() {
    let mut app = app();
    let (order, exits, chest) = {
        let mut p = app.world_mut().resource_mut::<ArenaPlay>();
        let seed = (1..1000)
            .find(|&seed| {
                p.run.resume_seeded(7, 3, 1, seed);
                p.run.side_event == EVENT
            })
            .unwrap();
        (
            Contour::order(seed, 7),
            p.run.room_doors(),
            p.run.chest_roll(),
        )
    };
    let press = |app: &mut App, index: usize| {
        let (x, y) = PANELS[index];
        {
            let mut p = app.world_mut().resource_mut::<ArenaPlay>();
            (p.run.px, p.run.py) = (x as f32, y as f32);
        }
        tap(app, &[KeyF]);
    };
    press(&mut app, order[1]);
    assert!(app.world().resource::<ArenaPlay>().run.contour.fault);
    for index in order {
        press(&mut app, index);
    }
    let run = &app.world().resource::<ArenaPlay>().run;
    assert_eq!(run.contour.progress, 3);
    assert_eq!(run.room_doors(), exits);
    assert_eq!(run.chest_roll(), chest);
}

#[test]
fn town_whistle_uses_real_talk_and_answer_keys_without_cash() {
    let mut app = app();
    let wallet = {
        let mut p = app.world_mut().resource_mut::<ArenaPlay>();
        p.home = true;
        p.town.profile.clone()
    };
    let visit = |app: &mut App, n: usize| {
        {
            let mut p = app.world_mut().resource_mut::<ArenaPlay>();
            p.town.reset_ui(None);
            (p.town.x, p.town.y) = (NPCS[n].x as f32, NPCS[n].y as f32);
        }
        tap(app, &[KeyF]);
        tap(app, &[Digit4]);
    };
    visit(&mut app, 0);
    tap(&mut app, &[Digit2]);
    assert!(!app.world().resource::<ArenaPlay>().town.whistle_solved);
    visit(&mut app, 4);
    visit(&mut app, 2);
    visit(&mut app, 0);
    tap(&mut app, &[Digit1]);
    assert!(!app.world().resource::<ArenaPlay>().town.whistle_solved);
    tap(&mut app, &[Digit2]);
    let town = &app.world().resource::<ArenaPlay>().town;
    assert!(town.whistle_solved);
    assert!(town.profile == wallet);
}

#[test]
fn guide_uses_k_page_enter_escape_without_advancing_arena() {
    let mut app = app();
    let before = {
        let mut p = app.world_mut().resource_mut::<ArenaPlay>();
        p.run.resume_seeded(0, 0, 1, 192);
        p.run.tick
    };
    tap(&mut app, &[KeyK]);
    tap(&mut app, &[ArrowRight]);
    tap(&mut app, &[Enter]);
    let p = app.world().resource::<ArenaPlay>();
    assert_eq!(p.field_guide.as_ref().unwrap().selected, 6);
    assert_eq!(p.run.tick, before);
    tap(&mut app, &[Escape]);
    assert!(app.world().resource::<ArenaPlay>().field_guide.is_none());
}

fn spell_app(slot: usize) -> App {
    let mut app = app();
    {
        let mut p = app.world_mut().resource_mut::<ArenaPlay>();
        p.options.auto_aim = true;
        p.options.target_marker = true;
        p.run.resume_seeded(0, 0, 1, 192);
        p.run.mode = Mode::Fight;
        p.run.layout.cover.clear();
        let (x, y) = (p.run.px, p.run.py);
        p.run.enemies.truncate(1);
        let enemy = p
            .run
            .enemies
            .first_mut()
            .expect("seeded arena has an enemy");
        (enemy.x, enemy.y) = (x + 28., y - 10.);
        (enemy.hp, enemy.max_hp) = (40, 40);
        let mut slots = [None; 5];
        slots[slot] = Some(0);
        p.run.set_spellbook(slots);
    }
    app
}

#[test]
fn five_spell_keys_aim_and_cast_in_their_equipped_slot() {
    for (slot, key) in [KeyQ, KeyE, Digit1, Digit2, Digit3].into_iter().enumerate() {
        let mut app = spell_app(slot);
        tap(&mut app, &[key]);
        let run = &app.world().resource::<ArenaPlay>().run;
        assert!(run.spell_cooldown[slot] > 0, "slot {slot}");
        assert_eq!(run.display_aim_target(), Some(0), "slot {slot}");
        assert!(run.aim.0 > 0., "slot {slot}");
        for _ in 0..12 {
            tap(&mut app, &[]);
        }
        let run = &app.world().resource::<ArenaPlay>().run;
        assert!(run.enemies.first().is_none_or(|e| e.hp < 40), "slot {slot}");
    }
}

#[test]
fn simultaneous_manual_aim_overrides_spell_assist() {
    let mut app = spell_app(0);
    tap(&mut app, &[ArrowLeft, KeyQ]);
    let run = &app.world().resource::<ArenaPlay>().run;
    assert!(run.spell_cooldown[0] > 0);
    assert_eq!(run.display_aim_target(), None);
    assert!(run.aim.0 < 0.);
}
