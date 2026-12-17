// SPDX-License-Identifier: GPL-3.0-only
//! Production Bevy screenshot route for optional story acts IV and V.
//! It shortens enemy waves but never invokes a test-only painter.
use super::*;
use sparkshaft::story_act::Witness;

pub(super) const FLAG: &str = "--story-acts-render-smoke";

fn key(p: &mut ArenaPlay, key: KeyCode) {
    let mut input = ButtonInput::default();
    input.press(key);
    assert!(story_controls(p, &input, Controls::confirm(&input)));
}

fn tick(p: &mut ArenaPlay, code: Option<KeyCode>) {
    let mut input = ButtonInput::default();
    if let Some(code) = code {
        input.press(code);
    }
    let enter = Controls::confirm(&input);
    assert!(battle_controls(p, &input, enter, 1. / 60., None));
}

fn offer(p: &mut ArenaPlay, episode: Episode, recipient: Recipient) {
    if p.story_battle.is_some() {
        tick(p, Some(KeyCode::Escape));
    }
    p.home = false;
    p.story_page = None;
    p.story = StoryAct::Resolved(StoryChoice::KeepIt);
    p.relay = Relay::Reported;
    p.roster = Roster::Warned(Witness::Lamp, recipient);
    p.story_exp = StoryExpeditions {
        echo_done: episode == Episode::Outpost,
        outpost_done: false,
    };
    p.run.resume_seeded(0, 0, 1, 57);
    p.run.enemies.clear();
    p.run.step(Input::default());
    if p.run.mode == Mode::Reward {
        p.run.step(Input {
            confirm: true,
            ..default()
        });
    }
    assert_eq!(p.run.mode, Mode::Fork);
    (p.run.px, p.run.py) = (192., 180.);
    key(p, p.controls.binding(Bind::ForkInteract).primary);
    assert!(matches!(p.story_page,Some(StoryPage::BattleOffer(case)) if case.episode==episode));
}

fn enter(p: &mut ArenaPlay) {
    key(p, KeyCode::Enter);
    assert!(p.story_battle.is_some());
    p.run.invuln = 320; // Prevent fixture health from varying with draw timing.
}

fn walk(p: &mut ArenaPlay, x: f32, y: f32) {
    for _ in 0..120 {
        let dx = x - p.run.px;
        let dy = y - p.run.py;
        if dx.abs() < 4. && dy.abs() < 4. {
            return;
        }
        let code = if dy.abs() > 4. {
            if dy > 0. {
                KeyCode::KeyS
            } else {
                KeyCode::KeyW
            }
        } else if dx > 0. {
            KeyCode::KeyD
        } else {
            KeyCode::KeyA
        };
        tick(p, Some(code));
        if p.story_battle.as_ref().unwrap().phase == StoryPhase::Won {
            return;
        }
    }
    panic!(
        "unreachable visual fixture ({x}, {y}) from ({}, {})",
        p.run.px, p.run.py
    );
}

fn ground(p: &mut ArenaPlay, recipient: Recipient) {
    offer(p, Episode::Outpost, recipient);
    enter(p);
    // Offset to the post before moving laterally to keep both fixtures clear.
    walk(p, 192., 82.);
    let (x, y) = p.story_battle.as_ref().unwrap().case.scene_spot();
    walk(p, x as f32, y as f32);
    if p.story_battle.as_ref().unwrap().phase == StoryPhase::Shielded {
        tick(p, None);
    }
    assert_eq!(p.story_battle.as_ref().unwrap().phase, StoryPhase::Grounded);
    assert!((p.run.px > 192.) == (recipient == Recipient::Sonya));
}

fn finish(p: &mut ArenaPlay) {
    p.run.enemies.clear();
    tick(p, None);
    assert_eq!(p.story_battle.as_ref().unwrap().phase, StoryPhase::Won);
}

pub(super) fn advance(p: &mut ArenaPlay, exit: &mut MessageWriter<AppExit>) {
    assert!(p.file.is_none() && p.data_root.is_none() && p.profile_file.is_none());
    p.frame += 1;
    if p.frame < 22 {
        return;
    }
    if p.hold > 0 {
        p.hold -= 1;
        return;
    }
    p.shot = Some(match p.stage {
        0 => {
            p.controls
                .set(Bind::Fire, Some(KeyCode::KeyP), None)
                .unwrap();
            offer(p, Episode::Echo, Recipient::Foma);
            "story-acts-01-offer-iv.png"
        }
        1 => {
            enter(p);
            tick(p, Some(KeyCode::KeyP));
            assert_eq!(p.run.attack_count, 1);
            "story-acts-02-fight-iv.png"
        }
        2 => {
            p.run.enemies.clear();
            tick(p, None);
            assert_eq!(p.story_battle.as_ref().unwrap().phase, StoryPhase::Inspect);
            walk(p, 192., 82.);
            let (x, y) = p.story_battle.as_ref().unwrap().case.scene_spot();
            walk(p, x as f32, y as f32);
            assert_eq!(p.story_battle.as_ref().unwrap().phase, StoryPhase::Won);
            assert!(p.story_exp.echo_done);
            "story-acts-03-jumper-iv.png"
        }
        3 => {
            offer(p, Episode::Outpost, Recipient::Foma);
            enter(p);
            tick(p, None);
            assert_eq!(p.story_battle.as_ref().unwrap().phase, StoryPhase::Shielded);
            assert!(p.story_battle.as_ref().unwrap().case.scene_spot().0 < 192);
            "story-acts-04-shield-left-v.png"
        }
        4 => {
            ground(p, Recipient::Sonya);
            "story-acts-05-ground-right-v.png"
        }
        5 => {
            finish(p);
            "story-acts-06a-sonya-v.png"
        }
        6 => {
            ground(p, Recipient::Foma);
            finish(p);
            "story-acts-06b-foma-v.png"
        }
        _ => {
            println!(
                "Story acts IV/V rendered in seven native frames: offer, fire, jumper, mirrored shield/ground, both outcomes; no save."
            );
            exit.write(AppExit::Success);
            return;
        }
    });
    p.stage += 1;
    p.hold = 18;
}
