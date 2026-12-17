// SPDX-License-Identifier: GPL-3.0-only
//! Regression entry points for v0.13. All keyboard events enter the real
//! Bevy Update system and all on-disk fixtures use unique temporary roots.
use super::*;
use KeyCode::*;
use std::{
    fs,
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

struct Data(PathBuf);
impl Data {
    fn new() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "sparkshaft-013-regression-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Data {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn app(path: &Path) -> App {
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(load_play(&[], Some(path.to_owned())).unwrap())
        .add_systems(Update, update);
    app
}

fn play(app: &App) -> &ArenaPlay {
    app.world().resource::<ArenaPlay>()
}

fn frame(app: &mut App, key: Option<KeyCode>) {
    let mut keys = ButtonInput::default();
    if let Some(key) = key {
        keys.press(key);
    }
    app.world_mut().insert_resource(keys);
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_micros(16_667));
    app.update();
}

fn foma(app: &mut App) {
    let mut p = app.world_mut().resource_mut::<ArenaPlay>();
    p.home = true;
    p.town.reset_ui(None);
    (p.town.x, p.town.y) = (NPCS[0].x as f32, NPCS[0].y as f32);
    (p.town.near, p.town.dialog) = (Some(0), Some(0));
}

#[test]
fn both_whistle_choices_persist_through_reload_and_cannot_pay_out_twice() {
    for (ending, key) in [
        (StoryChoice::SoundIt, Digit1),
        (StoryChoice::KeepIt, Digit2),
    ] {
        let data = Data::new();
        let mut game = app(&data.0);
        foma(&mut game);
        frame(&mut game, Some(KeyF));
        frame(&mut game, Some(Escape));
        assert_eq!(play(&game).story, StoryAct::Unheard);
        frame(&mut game, Some(KeyF));
        frame(&mut game, Some(Enter));
        assert_eq!(play(&game).story, StoryAct::Searching);
        frame(&mut game, Some(Escape));

        {
            let mut p = game.world_mut().resource_mut::<ArenaPlay>();
            p.home = false;
            p.run.resume_seeded(0, 0, 1, 23);
            p.run.enemies.clear();
        }
        frame(&mut game, None);
        let station = sparkshaft::story_act::STATION;
        {
            let mut p = game.world_mut().resource_mut::<ArenaPlay>();
            (p.run.px, p.run.py) = (station.0 as f32, station.1 as f32);
        }
        frame(&mut game, Some(KeyF));
        assert_eq!(play(&game).story, StoryAct::HasMembrane);
        assert_eq!(play(&game).story_page, Some(StoryPage::Signal));
        frame(&mut game, Some(Enter));

        foma(&mut game);
        let wallet = play(&game).town.profile.clone();
        let hero = play(&game).town.hero.clone();
        frame(&mut game, Some(KeyF));
        frame(&mut game, Some(key));
        assert_eq!(play(&game).story, StoryAct::Resolved(ending));
        assert!(play(&game).town.profile == wallet);
        assert!(play(&game).town.hero == hero);
        let stored = fs::read(data.0.join(STORY_FILE)).unwrap();

        let mut reloaded = app(&data.0);
        assert_eq!(play(&reloaded).story, StoryAct::Resolved(ending));
        foma(&mut reloaded);
        let reloaded_wallet = play(&reloaded).town.profile.clone();
        frame(&mut reloaded, Some(KeyF));
        frame(
            &mut reloaded,
            Some(if key == Digit1 { Digit2 } else { Digit1 }),
        );
        assert_eq!(play(&reloaded).story, StoryAct::Resolved(ending));
        assert!(play(&reloaded).town.profile == reloaded_wallet);
        assert_eq!(fs::read(data.0.join(STORY_FILE)).unwrap(), stored);
    }
}

#[test]
fn story_failed_save_keeps_choice_retriable() {
    let data = Data::new();
    fs::create_dir(data.0.join(STORY_FILE)).unwrap();
    let mut game = app(&data.0);
    foma(&mut game);
    frame(&mut game, Some(KeyF));
    frame(&mut game, Some(Enter));
    assert_eq!(play(&game).story, StoryAct::Unheard);
    assert!(play(&game).story_save_error);
    fs::remove_dir(data.0.join(STORY_FILE)).unwrap();
    frame(&mut game, Some(Enter));
    assert_eq!(play(&game).story, StoryAct::Searching);
    assert!(!play(&game).story_save_error);
    assert_eq!(play(&app(&data.0)).story, StoryAct::Searching);
}

#[test]
fn rejected_binding_is_transactional_and_new_game_preserves_controls() {
    use crate::controls::{Action, ChangeError, Controls, FILE_NAME};
    let data = Data::new();
    let mut settings = Controls::default();
    settings.set(Action::Fire, Some(KeyP), None).unwrap();
    let valid = settings.encode();
    assert_eq!(
        settings.set(Action::Fire, Some(KeyA), None),
        Err(ChangeError::Conflict(Action::MoveLeft))
    );
    assert_eq!(settings.encode(), valid);
    settings.save(&data.0).unwrap();
    let saved = fs::read(data.0.join(FILE_NAME)).unwrap();

    let mut game = app(&data.0);
    frame(&mut game, Some(KeyN));
    frame(&mut game, Some(Enter));
    frame(&mut game, Some(Enter));
    assert_ne!(crate::save_slots::active(&data.0).unwrap(), data.0);
    assert_eq!(fs::read(data.0.join(FILE_NAME)).unwrap(), saved);
    assert_eq!(
        Controls::load(&data.0)
            .unwrap()
            .binding(Action::Fire)
            .primary,
        KeyP
    );

    // Both are in an uncomplicated combat fixture; J has been unbound and must
    // not leak from the old hard-coded action. P must reach gameplay once.
    let mut reloaded = app(&data.0);
    frame(&mut reloaded, Some(Enter));
    let attacks = play(&reloaded).run.attack_count;
    frame(&mut reloaded, Some(KeyJ));
    assert_eq!(play(&reloaded).run.attack_count, attacks);
    frame(&mut reloaded, Some(KeyP));
    assert_eq!(play(&reloaded).run.attack_count, attacks + 1);
}

#[test]
fn real_j_uses_melee_geometry_until_y_returns_to_the_gun() {
    use sparkshaft::delve::melee::{MeleeId, Phase};
    use sparkshaft::delve_layout::Rect;
    for cover in [false, true] {
        let data = Data::new();
        let mut game = app(&data.0);
        {
            let mut p = game.world_mut().resource_mut::<ArenaPlay>();
            p.run.resume_seeded(0, 0, 1, 192);
            p.run.px = 156.;
            p.run.py = 120.;
            p.run.layout.cover = if cover {
                vec![Rect {
                    x: 167,
                    y: 105,
                    w: 4,
                    h: 30,
                }]
            } else {
                Vec::new()
            };
            p.run.enemies.truncate(1);
            let e = p
                .run
                .enemies
                .first_mut()
                .expect("a seeded first-room target");
            (e.x, e.y) = (181., 120.);
            (e.hp, e.max_hp) = (40, 40);
            e.kind = 0;
            e.recovery = 200;
            p.run.melee_loadout = Some(MeleeId::Flywheel);
            p.run.melee_active = false;
        }
        frame(&mut game, Some(KeyY));
        assert!(play(&game).run.melee_active);
        let initial = play(&game).run.attack_count;
        frame(&mut game, Some(KeyJ));
        let run = &play(&game).run;
        assert_eq!(run.attack_count, initial + 1);
        assert_eq!(run.melee.pose().unwrap().phase, Phase::Windup);
        assert!(!run.shots.iter().any(|s| !s.hostile));
        assert_eq!(run.enemies[0].hp, 40, "windup does not hit");
        for _ in 0..MeleeId::Flywheel.spec().windup + MeleeId::Flywheel.spec().active {
            frame(&mut game, None);
        }
        let run = &play(&game).run;
        assert_eq!(run.enemies[0].hp, if cover { 40 } else { 38 });
        assert_eq!(run.attack_count, initial + 1);
        frame(&mut game, Some(KeyY));
        assert!(!play(&game).run.melee_active);
        if !cover {
            let mut keys = ButtonInput::default();
            keys.press(ArrowRight);
            keys.press(KeyJ);
            game.world_mut().insert_resource(keys);
            game.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_micros(16_667));
            game.update();
            let run = &play(&game).run;
            assert_eq!(run.attack_count, initial + 2);
            assert!(run.shots.iter().any(|s| !s.hostile));
        }
    }
}

#[test]
fn settings_capture_conflict_reserved_key_io_failure_and_escape_use_real_bevy() {
    use crate::controls::{Action, Controls, FILE_NAME};
    let data = Data::new();
    let defaults = Controls::default();
    defaults.save(&data.0).unwrap();
    let settings_file = data.0.join(FILE_NAME);
    let original = fs::read(&settings_file).unwrap();
    let mut game = app(&data.0);
    {
        let mut p = game.world_mut().resource_mut::<ArenaPlay>();
        p.run.resume_seeded(0, 0, 1, 192);
    }
    let attacks = play(&game).run.attack_count;
    let tick = play(&game).run.tick;

    frame(&mut game, Some(KeyO));
    assert!(play(&game).settings_open);
    frame(&mut game, Some(KeyC));
    assert!(play(&game).controls_menu.is_some());
    let target = Action::ALL
        .iter()
        .position(|act| *act == Action::Fire)
        .unwrap();
    for _ in 0..target {
        frame(&mut game, Some(ArrowDown));
    }
    assert_eq!(play(&game).controls_menu.as_ref().unwrap().selected, target);

    frame(&mut game, Some(Enter));
    assert!(play(&game).controls_menu.as_ref().unwrap().capturing);
    frame(&mut game, Some(KeyA)); // currently MoveLeft: same gameplay context
    assert!(play(&game).controls_menu.as_ref().unwrap().capturing);
    assert_eq!(
        play(&game).controls.binding(Action::Fire),
        defaults.binding(Action::Fire)
    );
    assert_eq!(fs::read(&settings_file).unwrap(), original);
    assert!(play(&game).controls_menu.as_ref().unwrap().notice.is_some());
    frame(&mut game, Some(NumpadEnter)); // immutable emergency confirm, cannot be captured
    assert!(play(&game).controls_menu.as_ref().unwrap().capturing);
    assert_eq!(
        play(&game).controls.binding(Action::Fire),
        defaults.binding(Action::Fire)
    );

    frame(&mut game, Some(Escape)); // first escape cancels only capture
    assert!(!play(&game).controls_menu.as_ref().unwrap().capturing);
    assert_eq!(play(&game).run.attack_count, attacks);
    assert_eq!(play(&game).run.tick, tick);
    assert_eq!(play(&game).run.mode, Mode::Fight);

    frame(&mut game, Some(Enter));
    let backup = data.0.join("qa-original-controls.txt");
    fs::rename(&settings_file, &backup).unwrap();
    fs::create_dir(&settings_file).unwrap();
    frame(&mut game, Some(KeyP)); // valid binding, impossible atomic replacement
    assert!(play(&game).controls_menu.as_ref().unwrap().capturing);
    assert_eq!(
        play(&game).controls.binding(Action::Fire),
        defaults.binding(Action::Fire)
    );
    assert_eq!(fs::read(&backup).unwrap(), original);
    assert!(settings_file.is_dir());

    fs::remove_dir(&settings_file).unwrap();
    fs::rename(&backup, &settings_file).unwrap();
    frame(&mut game, Some(KeyP)); // same capture becomes successful after restoring path
    assert!(!play(&game).controls_menu.as_ref().unwrap().capturing);
    assert_eq!(play(&game).controls.binding(Action::Fire).primary, KeyP);
    assert_eq!(
        Controls::load(&data.0)
            .unwrap()
            .binding(Action::Fire)
            .primary,
        KeyP
    );
    assert_eq!(
        play(&game).run.attack_count,
        attacks,
        "capture may not leak into combat"
    );
    frame(&mut game, Some(Escape)); // close only the capture panel
    assert!(play(&game).controls_menu.is_none());
    assert!(play(&game).settings_open);
    frame(&mut game, Some(Escape)); // global back stays usable after edit
    assert!(!play(&game).settings_open);
    assert_eq!(play(&game).run.mode, Mode::Fight);
    frame(&mut game, Some(KeyP));
    assert_eq!(play(&game).run.attack_count, attacks + 1);
}

#[test]
fn town_rack_equips_without_replacing_hotbar_and_is_reset_with_old_save() {
    use sparkshaft::delve::melee::MeleeId;
    let data = Data::new();
    let mut game = app(&data.0);
    frame(&mut game, Some(Enter)); // primary title action opens the town
    assert!(play(&game).home);
    frame(&mut game, Some(KeyL));
    assert_eq!(play(&game).melee_depot.focus, Some(0));
    frame(&mut game, Some(ArrowRight));
    frame(&mut game, Some(Enter));
    let outfitted = play(&game);
    assert_eq!(outfitted.melee_depot.equipped, Some(MeleeId::Damper));
    assert_eq!(
        fs::read_to_string(data.0.join(melee_depot::NAME)).unwrap(),
        "m2:1:-\n"
    );
    frame(&mut game, Some(Escape));
    foma(&mut game);
    frame(&mut game, Some(Enter)); // Foma starts a separate expedition; no story choice
    assert!(play(&game).difficulty_open.is_some());
    frame(&mut game, Some(Enter));
    let run = &play(&game).run;
    assert_eq!(run.melee_loadout, Some(MeleeId::Damper));
    assert_eq!(run.fusion.slots.iter().flatten().count(), 2);
    frame(&mut game, Some(KeyY));
    assert_eq!(play(&game).run.selected_melee(), Some(MeleeId::Damper));
    let mut again = app(&data.0);
    frame(&mut again, Some(Enter)); // resume after restarting
    assert_eq!(play(&again).run.melee_loadout, Some(MeleeId::Damper));
    assert!(!play(&again).run.melee_active);
    let mut fresh = app(&data.0);
    frame(&mut fresh, Some(KeyN));
    frame(&mut fresh, Some(Enter));
    frame(&mut fresh, Some(Enter));
    assert_eq!(play(&fresh).run.melee_loadout, None);
    assert!(
        !crate::save_slots::active(&data.0)
            .unwrap()
            .join(melee_depot::NAME)
            .exists()
    );
    assert!(data.0.join(melee_depot::NAME).exists()); // profile no longer active
}

#[test]
fn pointer_combat_is_optional_and_manual_buttons_still_win() {
    let data = Data::new();
    for (enable, width, height, dpi) in [
        (false, 768, 432, 1.),
        (true, 768, 432, 1.),
        (true, 1152, 648, 1.25),
    ] {
        let mut game = app(&data.0);
        let mut window = Window {
            resolution: WindowResolution::new(width, height).with_scale_factor_override(dpi),
            focused: true,
            ..Default::default()
        };
        window.set_cursor_position(Some(Vec2::new(
            window.width() * 280. / 384.,
            window.height() * 120. / 216.,
        )));
        game.world_mut().spawn((window, PrimaryWindow));
        {
            let mut p = game.world_mut().resource_mut::<ArenaPlay>();
            p.options.mouse_combat = enable;
            p.options.auto_aim = true;
            p.run.resume_seeded(0, 0, 1, 111);
            p.run.px = 160.;
            p.run.py = 120.;
            p.run.layout.cover.clear();
            for e in &mut p.run.enemies {
                e.recovery = 200;
                e.x = 153.;
                e.y = 153.;
            }
        }
        let mut mouse = ButtonInput::<MouseButton>::default();
        mouse.press(MouseButton::Left);
        game.world_mut().insert_resource(mouse);
        frame(&mut game, Some(ArrowUp));
        let run = &play(&game).run;
        assert_eq!(run.attack_count, u32::from(enable));
        assert_eq!(run.aim, (0., -1.));
        assert!(run.aim_target.is_none());
        game.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .clear_just_pressed(MouseButton::Left);
        for _ in 0..30 {
            frame(&mut game, None);
        }
        let run = &play(&game).run;
        if enable {
            assert!(
                run.attack_count > 1,
                "holding left button fires more than once"
            );
            assert!(
                run.aim.0 > 0.95,
                "manual cursor ray wins over visible enemy"
            );
        }
        frame(&mut game, Some(KeyI));
        let tick = play(&game).run.tick;
        frame(&mut game, None);
        assert_eq!(play(&game).run.tick, tick);
    }
}

#[test]
fn held_pointer_that_started_in_ui_never_becomes_a_shot() {
    let data = Data::new();
    let mut game = app(&data.0);
    let mut window = Window {
        resolution: WindowResolution::new(1152, 648).with_scale_factor_override(1.25),
        focused: true,
        ..Default::default()
    };
    window.set_cursor_position(Some(Vec2::new(
        window.width() * 0.75,
        window.height() * 0.6,
    )));
    let entity = game.world_mut().spawn((window, PrimaryWindow)).id();
    {
        let mut p = game.world_mut().resource_mut::<ArenaPlay>();
        p.run.resume_seeded(0, 0, 1, 52);
        p.options.mouse_combat = true;
    }
    frame(&mut game, Some(KeyI));
    assert!(play(&game).bag_open);
    let mut mouse = ButtonInput::<MouseButton>::default();
    mouse.press(MouseButton::Left);
    game.world_mut().insert_resource(mouse);
    frame(&mut game, None);
    game.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .clear_just_pressed(MouseButton::Left);
    frame(&mut game, Some(Escape));
    frame(&mut game, None);
    assert_eq!(play(&game).run.attack_count, 0);
    assert!(!play(&game).mouse_armed);
    let mut mouse = ButtonInput::<MouseButton>::default();
    mouse.press(MouseButton::Left);
    game.world_mut().insert_resource(mouse);
    frame(&mut game, None);
    assert_eq!(play(&game).run.attack_count, 1);
    assert!(play(&game).mouse_armed);
    game.world_mut()
        .entity_mut(entity)
        .get_mut::<Window>()
        .unwrap()
        .focused = false;
    frame(&mut game, None);
    assert!(!play(&game).mouse_armed);
}
