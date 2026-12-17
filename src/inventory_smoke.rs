// SPDX-License-Identifier: GPL-3.0-only
//! The real production painters and transactions on a disposable offscreen route.
use super::*;
use sparkshaft::delve::bench_grid::{BenchSocket, BenchSource};
use sparkshaft::hero_progress::Progress;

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
            p.run.resume_seeded(1, 0, 1, 192);
            p.run.spare_guns[0] = Some(9);
            p.run.upgrade_kits = 1;
            p.bag_open = true;
            p.bag_choice = 0;
            "spark-inventory-reserve.png"
        }
        1 => {
            let original = p.run.fusion.slots[0].expect("two starter weapons");
            p.run.bag_enter(4).expect("stow from hotbar");
            assert!(p.run.fusion.slots[0].is_none());
            let stored = p.run.spare_gun_meta[1].expect("stowed item");
            assert_eq!(stored.gun, original);
            p.run = decode_checkpoint(&checkpoint(&p.run)).expect("v8 parked gun");
            assert_eq!(p.run.spare_gun_meta[1], Some(stored));
            p.run.bag_enter(1).expect("restore whole weapon");
            assert_eq!(p.run.fusion.slots[0], Some(original));
            p.bag_choice = 4;
            "spark-inventory-hotbar.png"
        }
        2 => {
            p.bag_open = false;
            p.run.resume_seeded(5, 0, 1, 13);
            (p.run.px, p.run.py) = p.run.bench_spot();
            p.run.step(Input {
                forge: true,
                ..default()
            });
            assert!(p.run.bench_ui);
            p.run
                .bench_transfer(BenchSource::Equipped(0), BenchSocket::Base)
                .unwrap();
            p.run
                .bench_transfer(BenchSource::Equipped(1), BenchSocket::Donor)
                .unwrap();
            assert_eq!(p.run.fusion.remaining(), 3);
            assert!(p.run.bench_preview().is_ok());
            p.run.bench_cursor = 3;
            "spark-inventory-workbench-preview.png"
        }
        3 => {
            p.run.step(Input {
                select: Some(3),
                confirm: true,
                ..default()
            });
            assert_eq!(p.run.fusion.remaining(), 2);
            assert_eq!(p.run.craft_count, 1);
            "spark-inventory-workbench-result.png"
        }
        4 => {
            home(p, None);
            assert!(p.town.artifacts.grant_contract(0));
            p.town.step(TownKeys {
                inventory: true,
                ..default()
            });
            p.town.step(TownKeys {
                enter: true,
                ..default()
            });
            assert!(p.town.artifacts.worn.contains(&Some(0)));
            "spark-inventory-artifacts.png"
        }
        5 => {
            p.town.reset_ui(None);
            p.town.hero.xp = Progress::threshold(15);
            p.town.hero.tasks = 0b111;
            assert!(p.town.hero.choose_school(1));
            for id in [30, 31, 40] {
                assert!(p.town.hero.learn(id));
            }
            p.town.step(TownKeys {
                magic: true,
                ..default()
            });
            let (x, y) = crate::town_runtime::SPELL_STORE.rect(0).unwrap().center();
            assert!(p.town.select_slot_at(x, y));
            p.town.step(TownKeys {
                enter: true,
                ..default()
            });
            assert_eq!(p.town.hero.slots[0], Some(30));
            "spark-inventory-grimoire.png"
        }
        _ => {
            println!(
                "Inventory render: bag and hotbar, exact v8 weapon restoration, free preview and single charge, artifacts, grimoire."
            );
            exit.write(AppExit::Success);
            return;
        }
    });
    p.stage += 1;
    p.hold = 10;
}
