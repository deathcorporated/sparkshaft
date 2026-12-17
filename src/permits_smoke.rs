// SPDX-License-Identifier: GPL-3.0-only
//! Render the real lock, equipment, exosuit and gadget surfaces in one clean run.
use super::*;
use sparkshaft::delve::mech::Mech;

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
            open_difficulty(p, StartScope::FullGame);
            assert_eq!(
                selector_progress(p, StartScope::FullGame).highest_unlocked(),
                1
            );
            "spark-permits-fresh.png"
        }
        1 => {
            p.difficulty_open = None;
            home(p, None);
            assert!(p.difficulty_progress.record_clear(1));
            assert!(p.difficulty_progress.record_clear(2));
            p.loadout = 1;
            p.loadout_menu = Some(1);
            "spark-permits-garage.png"
        }
        2 => {
            p.home = false;
            p.loadout_menu = None;
            p.run.resume_seeded(0, 0, 2, 192);
            field_loadout::prepare(&mut p.run, 1, p.difficulty_progress);
            assert_eq!(p.run.mech, Mech::Available);
            p.run.enemies.iter_mut().for_each(|e| e.hp = 0);
            p.run.step(Input::default());
            if p.run.mode == Mode::Reward {
                p.run.step(Input {
                    confirm: true,
                    ..default()
                });
            }
            assert_eq!(p.run.mode, Mode::Fork);
            let pos = p.run.mech.parked_at().expect("exosuit after first clear");
            (p.run.px, p.run.py) = pos;
            "spark-permits-parked.png"
        }
        3 => {
            p.run.step(Input {
                mech: true,
                ..default()
            });
            assert!(p.run.mech.mounted());
            p.run.resume_seeded(1, 0, 2, 192);
            let x = p.run.px;
            let before = p.run.attack_count;
            for _ in 0..5 {
                p.run.step(Input {
                    dx: 1,
                    fire: true,
                    ..default()
                });
            }
            assert!(p.run.px != x && p.run.attack_count > before);
            p.run.step(Input {
                dodge: true,
                ..default()
            });
            assert!(p.run.mech_wave_cd > 0);
            let restored = decode_checkpoint(&checkpoint(&p.run)).expect("mounted checkpoint");
            assert_eq!(restored.mech, p.run.mech);
            assert_eq!(restored.mech_wave_cd, p.run.mech_wave_cd);
            "spark-permits-wave.png"
        }
        4 => {
            p.run = Run::new();
            p.run.resume_seeded(1, 0, 3, 192);
            field_loadout::prepare(&mut p.run, 2, p.difficulty_progress);
            p.run.step(Input {
                tool: true,
                ..default()
            });
            assert_eq!(p.run.expedition_field().map(|f| f.tool), Some(Tool::Decoy));
            let restored = decode_checkpoint(&checkpoint(&p.run)).expect("charged checkpoint");
            assert_eq!(restored.equipped_expedition_tool(), Some(Tool::Decoy));
            assert!(restored.tool_used());
            "spark-permits-decoy.png"
        }
        _ => {
            println!(
                "Permits render: fresh lock, garage, parked mech, moving and firing mech with wave, one-use decoy."
            );
            exit.write(AppExit::Success);
            return;
        }
    });
    p.stage += 1;
    p.hold = 10;
}
