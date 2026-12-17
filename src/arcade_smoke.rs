// SPDX-License-Identifier: GPL-3.0-only
//! Offscreen integration of the new native overlays via the production painter.
use super::*;
use sparkshaft::delve::{
    VENT, VENT_ACTIVE,
    side_contour::{Contour, EVENT, PANELS},
};

pub(super) fn advance(p: &mut ArenaPlay, exit: &mut MessageWriter<AppExit>) {
    p.frame += 1;
    if p.frame <= 24 {
        return;
    }
    if p.hold > 0 {
        p.hold -= 1;
        return;
    }
    p.shot = Some(match p.stage {
        0 => {
            let mut guide = crate::field_guide::Guide::default();
            guide.move_by(4);
            guide.pin();
            guide.move_by(7);
            p.field_guide = Some(guide);
            "spark-arcade-guide.png"
        }
        1 | 2 => {
            p.field_guide = None;
            if p.stage == 1 {
                let seed = (1..1000)
                    .find(|&s| {
                        p.run.resume_seeded(7, 3, 1, s);
                        p.run.side_event == EVENT
                    })
                    .expect("tuning chamber fixture");
                assert_eq!(p.run.mode, Mode::Fork);
                let order = Contour::order(seed, 7);
                let (x, y) = PANELS[order[0]];
                (p.run.px, p.run.py) = (x as f32, y as f32);
                "spark-arcade-contour.png"
            } else {
                let order = Contour::order(p.run.run_seed, 7);
                for n in order {
                    let (x, y) = PANELS[n];
                    (p.run.px, p.run.py) = (x as f32, y as f32);
                    p.run.step(Input {
                        forge: true,
                        ..default()
                    });
                }
                assert_eq!(p.run.contour.progress, 3);
                assert!(!p.run.case_taken);
                "spark-arcade-calibrated.png"
            }
        }
        3 => {
            home(p, None);
            let wallet = p.town.profile.clone();
            for n in [0, 2, 4, 0] {
                p.town.reset_ui(None);
                (p.town.x, p.town.y) = (NPCS[n].x as f32, NPCS[n].y as f32);
                p.town.step(TownKeys {
                    talk: true,
                    ..default()
                });
                p.town.step(TownKeys {
                    select: Some(3),
                    ..default()
                });
            }
            assert!(p.town.whistle_page);
            assert_eq!(p.town.whistle_clues, 3);
            p.town.step(TownKeys {
                select: Some(1),
                ..default()
            });
            assert!(p.town.whistle_solved && p.town.profile == wallet);
            "spark-arcade-mystery.png"
        }
        4 => {
            p.home = false;
            let (idx, x, y) = (0..sparkshaft::delve_layout::ROOM_COUNT)
                .filter(|n| (n + 1) % 4 == 0)
                .flat_map(|n| [1, 13, 192, 809].into_iter().map(move |seed| (n, seed)))
                .find_map(|(n, seed)| {
                    p.run.resume_seeded(n, 0, 1, seed);
                    p.run
                        .props
                        .iter()
                        .enumerate()
                        .find(|(_, v)| v.kind == VENT)
                        .map(|(n, v)| (n, v.x, v.y))
                })
                .expect("vent fixture");
            (p.run.px, p.run.py) = (x, y);
            p.run.step(Input {
                forge: true,
                ..default()
            });
            assert!(p.run.props[idx].fuse > VENT_ACTIVE);
            for _ in 0..32 {
                p.run.step(Input::default());
            }
            assert!((1..=VENT_ACTIVE).contains(&p.run.props[idx].fuse));
            "spark-arcade-wind.png"
        }
        5 => {
            p.run = Run::new();
            p.run.resume_seeded(0, 0, 1, 192);
            p.run.layout.cover.clear();
            p.run.enemies.truncate(1);
            let target = (p.run.px + 29., p.run.py - 16.);
            let victim = &mut p.run.enemies[0];
            (victim.x, victim.y) = target;
            victim.hp = 40;
            victim.max_hp = 40;
            p.run.auto_aim = true;
            p.run.set_spellbook([Some(0), None, None, None, None]);
            p.run.step(Input {
                spell: Some(0),
                ..default()
            });
            assert_eq!(p.run.display_aim_target(), Some(0));
            assert!(p.run.enemies[0].hp < 40);
            assert!(p.run.effects.iter().any(|f| (f.x - target.0).abs() < 0.01));
            "spark-arcade-spell-aim.png"
        }
        _ => {
            println!(
                "Arcade render: weapon compare, contour, town puzzle, arena wind, aimed spell."
            );
            exit.write(AppExit::Success);
            return;
        }
    });
    p.stage += 1;
    p.hold = 10;
}
