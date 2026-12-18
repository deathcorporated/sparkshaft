// SPDX-License-Identifier: GPL-3.0-only
//! Shipping render path for physical armory slots and pair selection.
//! The disposable scenario advances actual inventory and workshop commands.
use super::*;
use sparkshaft::delve::{melee::MeleeId, weapon_profiles::WeaponUnit};

pub(super) fn advance(p: &mut ArenaPlay, exit: &mut MessageWriter<AppExit>) {
    p.frame += 1;
    if p.frame <= 24 {
        return;
    }
    if p.hold > 0 {
        p.hold -= 1;
        return;
    }
    let empty = inventory_pointer::PointerFrame::new(None, None);
    p.shot = Some(match p.stage {
        0 => {
            home(p, None);
            assert!(melee_depot::controls(
                p, true, false, false, None, false, empty
            ));
            p.melee_depot.focus = Some(MeleeId::Damper as usize);
            assert!(melee_depot::controls(
                p, false, false, true, None, false, empty
            ));
            assert!(melee_depot::controls(
                p, false, false, true, None, true, empty
            ));
            assert_eq!(
                p.melee_depot.kits(),
                [Some(MeleeId::Damper), Some(MeleeId::RushDrill)]
            );
            "spark-014-two-melee.png"
        }
        1 => {
            apply_town(p, TownAction::New);
            assert_eq!(p.run.melee_loadout, Some(MeleeId::Damper));
            assert_eq!(p.run.melee_secondary, Some(MeleeId::RushDrill));
            p.run.enemies.clear();
            let before = p.run.mode;
            p.run.step(Input::default());
            assert!(reward_after_tick(p, before));
            if p.run.mode == Mode::Reward {
                p.run.step(Input {
                    confirm: true,
                    ..default()
                });
            }
            assert_eq!(p.run.mode, Mode::Fork);
            assert!(pair_setup::controls(p, true, false, false, 0, empty));
            for _ in 0..5 {
                assert!(pair_setup::controls(p, false, false, false, 1, empty));
            }
            assert!(pair_setup::controls(p, false, false, true, 0, empty));
            assert_eq!(
                p.run.selected_weapon_pair(),
                Some([
                    WeaponUnit::Melee(MeleeId::Damper),
                    WeaponUnit::Melee(MeleeId::RushDrill)
                ])
            );
            "spark-014-pair-console.png"
        }
        2 => {
            assert!(pair_setup::controls(p, false, true, false, 0, empty));
            p.run = Run::from_checkpoint(17, 0, Build::default(), 6).expect("workshop");
            p.run.step(Input {
                forge: true,
                ..default()
            });
            assert!(p.run.bench_ui);
            p.run.atelier = true;
            p.run.atelier_sel = 30;
            let charges = p.run.fusion.remaining();
            p.run.step(Input {
                confirm: true,
                ..default()
            });
            assert_eq!(p.run.active_gun_id(), 30);
            assert_eq!(p.run.fusion.remaining(), charges - 1);
            let mut guide = crate::field_guide::Guide::default();
            guide.move_by(30);
            guide.pin();
            p.field_guide = Some(guide);
            "spark-014-new-weapon.png"
        }
        _ => {
            println!(
                "0.14 rendered both real melee slots, applied a pair in a cleared room, and fabricated Wave A at a workshop."
            );
            exit.write(AppExit::Success);
            return;
        }
    });
    p.stage += 1;
    p.hold = 10;
}
