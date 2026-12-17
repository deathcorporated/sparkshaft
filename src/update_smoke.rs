// SPDX-License-Identifier: GPL-3.0-only
//! Visual smoke on the shipping Bevy/Vulkan entry point, using no user save.
use super::*;
use sparkshaft::delve::melee::MeleeId;

pub(super) fn advance(p: &mut ArenaPlay, exit: &mut MessageWriter<AppExit>) {
    p.frame += 1;
    if p.frame < 25 {
        return;
    }
    if p.hold > 0 {
        p.hold -= 1;
        return;
    }
    let none = inventory_pointer::PointerFrame::new(None, None);
    p.shot = Some(match p.stage {
        0 => {
            home(p, None);
            assert!(melee_depot::controls(
                p, true, false, false, None, false, none
            ));
            p.melee_depot.focus = Some(MeleeId::Flywheel as usize);
            assert!(melee_depot::controls(
                p, false, false, true, None, false, none
            ));
            assert_eq!(p.melee_depot.equipped, Some(MeleeId::Flywheel));
            "spark-013-armory.png"
        }
        1 => {
            apply_town(p, TownAction::New);
            assert_eq!(p.run.melee_loadout, Some(MeleeId::Flywheel));
            p.run.auto_aim = false;
            (p.run.px, p.run.py) = (170., 142.);
            p.run.layout.cover.clear();
            p.run.step(Input {
                ax: 1,
                fire: true,
                melee_toggle: true,
                ..default()
            });
            assert_eq!(p.run.melee.pose().map(|x| x.id), Some(MeleeId::Flywheel));
            for _ in 0..MeleeId::Flywheel.spec().windup + 1 {
                p.run.step(Input::default());
            }
            assert_eq!(p.run.selected_melee(), Some(MeleeId::Flywheel));
            "spark-013-melee.png"
        }
        2 => {
            p.settings_open = true;
            p.settings_selected = 7;
            "spark-013-settings.png"
        }
        3 => {
            let mut menu = ControlsMenu::default();
            menu.selected = Bind::Fire as usize;
            let mut keys = ButtonInput::default();
            keys.press(KeyCode::Enter);
            assert!(!menu.update(&keys, &mut p.controls, None));
            keys.reset_all();
            keys.press(KeyCode::KeyP);
            assert!(!menu.update(&keys, &mut p.controls, None));
            assert_eq!(p.controls.binding(Bind::Fire).primary, KeyCode::KeyP);
            p.controls_menu = Some(menu);
            "spark-013-controls.png"
        }
        4 => {
            p.settings_open = false;
            p.controls_menu = None;
            home(p, None);
            p.town.dialog = Some(0);
            let mut keys = ButtonInput::default();
            keys.press(KeyCode::KeyF);
            assert!(story_controls(p, &keys, false));
            assert_eq!(p.story_page, Some(StoryPage::Foma));
            "spark-013-story.png"
        }
        _ => {
            println!(
                "0.13 rendered native armory, real melee windup/hit, options, key rebinding, and playable story entry."
            );
            exit.write(AppExit::Success);
            return;
        }
    });
    p.stage += 1;
    p.hold = 10;
}
