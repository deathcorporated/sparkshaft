// SPDX-License-Identifier: GPL-3.0-only
//! Runtime bridge to a separate, disposable Run. No profile is passed to it.
use super::*;

pub(super) fn available(p: &ArenaPlay) -> bool {
    if !p.home
        || p.pair_menu.is_some()
        || p.story_battle.is_some()
        || p.settings_open
        || p.controls_menu.is_some()
        || p.difficulty_open.is_some()
        || p.story_page.is_some()
        || p.field_guide.is_some()
        || p.loadout_menu.is_some()
        || p.bag_open
        || p.guardian_desk.open
        || p.guardian_desk.arena().is_some()
        || p.master_wave_a.open()
        || p.master_c.open()
    {
        return false;
    }
    if p.melee_depot.focus.is_some() {
        return true;
    }
    let t = &p.town;
    t.dialog.is_none()
        && !t.magic_menu
        && !t.artifact_menu
        && !t.contract_menu
        && !t.arsenal_menu
        && !t.trial_menu
        && !t.master_shop
        && !t.academy_menu
        && !t.whistle_page
}

/// Shared entry for the free town and melee workshop. Returns whether this
/// modal owns the frame; Esc never falls through and closes an underlying view.
pub(super) fn take_frame(
    p: &mut ArenaPlay,
    keys: &ButtonInput<KeyCode>,
    seconds: f32,
    focused: bool,
) -> bool {
    if let Some(yard) = p.training_yard.as_mut() {
        if focused {
            if yard.update(keys, &p.controls, seconds) {
                p.training_yard = None;
            }
        } else {
            yard.suspend();
        }
        return true;
    }
    if focused && available(p) && p.controls.just(keys, Bind::TownTraining) {
        p.training_yard = Some(training_yard::TrainingYard::default());
        return true;
    }
    false
}

pub(super) fn paint(out: &mut [u8], p: &ArenaPlay) {
    if p.settings_open {
        return;
    }
    if let Some(yard) = &p.training_yard {
        training_yard::paint(out, yard, &p.controls);
    } else if available(p) && (p.town.message.is_none() || p.melee_depot.focus.is_some()) {
        let key = crate::controls::key_label(p.controls.binding(Bind::TownTraining).primary);
        let text = format!("{key}: УЧЕБНАЯ ПЛОЩАДКА");
        let width = text.chars().count() as i32 * 6;
        let x = (384 - width) / 2;
        crate::font::rect(out, x - 4, 193, width + 8, 10, 0x172334);
        crate::font::label(out, &text, x, 195, 1, 0xc3ede2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use training_yard::Drill;

    fn frame(app: &mut App, key: Option<KeyCode>) {
        frame_keys(app, key);
    }

    fn frame_keys(app: &mut App, pressed: impl IntoIterator<Item = KeyCode>) {
        let mut keys = ButtonInput::default();
        for key in pressed {
            keys.press(key);
        }
        app.insert_resource(keys);
        app.update();
    }
    #[test]
    fn live_update_trains_real_hit_and_exit_does_not_change_game_or_profile() {
        use KeyCode::*;
        use sparkshaft::delve::melee::MeleeId;
        let root = std::env::temp_dir().join(format!("spark-yard-entry-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let sentinel = root.join("checkpoint.txt");
        std::fs::write(&sentinel, b"original save").unwrap();
        let mut play = load_play(&[], None).unwrap();
        home(&mut play, None);
        play.file = Some(sentinel.clone());
        play.data_root = Some(root.clone());
        play.melee_depot.equipped = Some(MeleeId::Ram);
        let before = (
            checkpoint(&play.run),
            play.run.tick,
            play.town.tick,
            play.town.profile.encode(),
            play.town.hero.encode(),
            play.town.x,
            play.town.y,
            play.melee_depot.equipped,
        );
        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_secs_f32(1. / 60.));
        app.insert_resource(time)
            .insert_resource(play)
            .add_systems(Update, update);
        frame(&mut app, Some(KeyT));
        assert!(
            app.world()
                .resource::<ArenaPlay>()
                .training_yard
                .as_ref()
                .is_some_and(|yard| yard.drill == Drill::Dodge)
        );
        frame(&mut app, Some(Tab));
        frame(&mut app, Some(Tab));
        assert_eq!(
            app.world()
                .resource::<ArenaPlay>()
                .training_yard
                .as_ref()
                .unwrap()
                .drill,
            Drill::Timing
        );
        frame(&mut app, Some(F10));
        assert!(app.world().resource::<ArenaPlay>().settings_open);
        frame(&mut app, Some(Escape));
        assert!(!app.world().resource::<ArenaPlay>().settings_open);
        assert_eq!(
            app.world()
                .resource::<ArenaPlay>()
                .training_yard
                .as_ref()
                .unwrap()
                .drill,
            Drill::Timing
        );
        for _ in 0..18 {
            frame_keys(&mut app, [ArrowRight, KeyJ]);
        }
        {
            let p = app.world().resource::<ArenaPlay>();
            assert!(
                p.training_yard.as_ref().unwrap().done,
                "real Damper impact did not register"
            );
            let mut native = vec![0; crate::hi_canvas::WIDTH * crate::hi_canvas::HEIGHT * 4];
            paint(&mut native, p);
            assert!(native.chunks_exact(4).all(|pixel| pixel[3] == 255));
        }
        frame(&mut app, Some(Escape));
        let p = app.world().resource::<ArenaPlay>();
        assert!(p.home && p.training_yard.is_none());
        assert_eq!(
            before,
            (
                checkpoint(&p.run),
                p.run.tick,
                p.town.tick,
                p.town.profile.encode(),
                p.town.hero.encode(),
                p.town.x,
                p.town.y,
                p.melee_depot.equipped
            )
        );
        assert_eq!(std::fs::read(&sentinel).unwrap(), b"original save");
        assert_eq!(std::fs::read_dir(&root).unwrap().count(), 1);
        {
            let mut p = app.world_mut().resource_mut::<ArenaPlay>();
            p.melee_depot.focus = Some(2);
            p.controls
                .set(Bind::TownTraining, Some(KeyP), None)
                .unwrap();
        }
        frame(&mut app, Some(KeyT));
        assert!(app.world().resource::<ArenaPlay>().training_yard.is_none());
        frame(&mut app, Some(KeyP));
        assert!(app.world().resource::<ArenaPlay>().training_yard.is_some());
        frame(&mut app, Some(Escape));
        assert_eq!(
            app.world().resource::<ArenaPlay>().melee_depot.focus,
            Some(2)
        );
        std::fs::remove_dir_all(root).unwrap();
    }
}
