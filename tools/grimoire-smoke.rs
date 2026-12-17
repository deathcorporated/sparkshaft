// SPDX-License-Identifier: GPL-3.0-only
//! Live town keyboard and combat smoke. Level receipts and phase-zero trial
//! fixtures are explicitly seeded where this is not an end-to-end campaign.
#![allow(dead_code)]
extern crate self as sparkshaft;
#[path = "../src/academy.rs"]
mod academy;
#[path = "../src/artifacts.rs"]
mod artifacts;
#[path = "../src/bestiary.rs"]
mod bestiary;
#[path = "../src/bestiary_boss.rs"]
mod bestiary_boss;
#[path = "../src/bestiary_waves.rs"]
mod bestiary_waves;
#[path = "delve-bot.rs"]
mod bot;
#[path = "../src/delve.rs"]
mod delve;
#[path = "../src/synergy.rs"]
mod synergy;
#[path = "../src/delve_atelier.rs"]
mod delve_atelier;
#[path = "../src/delve_build.rs"]
mod delve_build;
#[path = "../src/delve_forge.rs"]
mod delve_forge;
#[path = "../src/delve_layout.rs"]
mod delve_layout;
#[path = "../src/endless.rs"]
mod endless;
#[path = "../src/gun_catalog.rs"]
mod gun_catalog;
#[path = "../src/hero_progress.rs"]
mod hero_progress;
#[path = "../src/magic_catalog.rs"]
mod magic_catalog;
#[path = "../src/supercraft.rs"]
mod supercraft;
#[path = "../src/town.rs"]
mod town;
#[path = "../src/town_contracts.rs"]
mod town_contracts;
#[path = "../src/hi_canvas.rs"]
mod hi_canvas;
#[path = "../src/slot_grid.rs"]
mod slot_grid;
#[path = "../src/town_runtime.rs"]
mod town_runtime;

use academy::{LESSONS, MageProgress};
use delve::{Input, Mode, Run};
use hero_progress::{BAG_SIZE, Progress, SCHOOL_COUNT, SCHOOL_NAMES};
use magic_catalog::{SCHOOLS, SPELLS, spell};
use town_runtime::{Action, Keys, Town};

fn meet_mage(h: &mut Town) {
    let n = &town::NPCS[8];
    let axis = |d: f32| if d.abs() < 1.15 { 0 } else { d.signum() as i8 };
    for _ in 0..250 {
        if h.near == Some(8) {
            assert_eq!(
                h.step(Keys {
                    talk: true,
                    ..Keys::default()
                }),
                Action::None
            );
            assert_eq!(h.dialog, Some(8));
            return;
        }
        h.step(Keys {
            dx: axis(n.x as f32 - h.x),
            dy: axis(n.y as f32 - h.y),
            ..Keys::default()
        });
    }
    panic!("cannot walk to the mage");
}

fn enter(h: &mut Town) -> Action {
    h.step(Keys {
        enter: true,
        ..Keys::default()
    })
}

fn choose(h: &mut Town, school: u8) {
    assert_eq!(h.hero.school, None);
    assert!(h.magic_menu);
    h.step(Keys {
        select: Some(school as usize),
        ..Keys::default()
    });
    enter(h);
    assert_eq!(
        h.hero.school, None,
        "single press committed permanent choice"
    );
    enter(h);
    assert_eq!(h.hero.school, Some(school));
}

fn point(h: &mut Town, row: usize) {
    for _ in 0..30 {
        if h.magic_selected == row {
            return;
        }
        h.step(Keys {
            nav: 1,
            ..Keys::default()
        });
    }
    panic!("grimoire cursor cannot reach row {row}");
}

fn choose_slot(h: &mut Town, slot: usize) {
    h.step(Keys {
        select: Some(slot),
        ..Keys::default()
    });
    assert_eq!(h.magic_slot, slot);
}

fn level_gate_fixture(level: u8) -> Town {
    let mut h = Town::default();
    for depth in 1..=8 {
        assert!(
            h.hero
                .award_campaign(depth, depth == 2 && level >= 10, false)
        );
    }
    if level >= 5 {
        assert!(h.hero.award_contract(0));
    }
    if level >= 15 {
        assert!(h.hero.award_forge());
    }
    if level >= 20 {
        assert!(h.hero.award_campaign(12, false, true));
    }
    if level >= 25 {
        assert!(h.hero.award_guardian(0));
    }
    if level >= 30 {
        assert!(h.hero.award_endless(12));
    }
    // Seed XP only above rank 5 so starting rank uses real amount of
    // distinct reward receipts; the individual task gates are tested below.
    if level > 5 {
        h.hero.xp = Progress::threshold(level);
    }
    assert_eq!(h.hero.level(), level);
    h
}

fn milestones() {
    let mut p = Progress::default();
    p.xp = Progress::threshold(30);
    assert_eq!(p.level(), 4);
    assert!(!p.choose_school(0));
    assert!(p.award_contract(0));
    assert_eq!(p.level(), 9);
    assert!(!p.award_contract(0));
    assert!(p.award_campaign(2, true, false));
    assert_eq!(p.level(), 14);
    assert!(p.award_forge());
    assert_eq!(p.level(), 19);
    assert!(!p.award_forge());
    assert!(p.award_campaign(12, false, true));
    assert_eq!(p.level(), 24);
    assert!(p.award_guardian(0));
    assert_eq!(p.level(), 29);
    assert!(!p.award_guardian(0));
    assert!(p.award_endless(12));
    assert_eq!(p.level(), 30);
    assert!(!p.award_endless(12));
    assert_eq!(Progress::decode(&p.encode()), Some(p));
}

fn locked_hero() {
    let mut h = level_gate_fixture(4);
    meet_mage(&mut h);
    enter(&mut h);
    assert!(h.magic_menu);
    enter(&mut h);
    enter(&mut h);
    assert_eq!(h.hero.school, None);
    assert_eq!(h.hero.bag, [None; BAG_SIZE]);

    let mut r = Run::from_contract(4).expect("contract with old borrowed spells");
    // Install the real hero's empty book over the old borrowed loadout,
    // then try all keys on a live Run with the obsolete bits forced on.
    r.set_spellbook(h.hero.slots);
    r.spells_unlocked = 0b1_1111;
    let original = r.stamina;
    for slot in 0..5 {
        assert_eq!(r.spell_cost(slot), None);
        r.step(Input {
            spell: Some(slot),
            ..Input::default()
        });
        assert_eq!(r.spell_cooldown[slot], 0);
        assert_eq!(r.stamina, original);
    }
}

fn schools_and_live_casts() {
    assert_eq!(SPELLS.len(), 150);
    assert_eq!(SCHOOL_COUNT as usize, SCHOOLS.len());
    for school in 0..SCHOOL_COUNT {
        assert_eq!(
            SCHOOL_NAMES[school as usize].to_lowercase(),
            SCHOOLS[school as usize].to_lowercase()
        );
        let mut h = level_gate_fixture(5);
        meet_mage(&mut h);
        enter(&mut h);
        choose(&mut h, school);
        let base = u16::from(school) * 30;
        let mut tiers = [0; 3];
        for row in 0..30 {
            point(&mut h, row);
            let id = base + row as u16;
            let info = spell(id).expect("catalogue row");
            assert_eq!(info.tier as usize, row / 10 + 1);
            tiers[usize::from(info.tier) - 1] += 1;
            assert_eq!(
                h.hero.can_learn(id),
                row < 10,
                "level-5 tier gate for id {id}"
            );
        }
        assert_eq!(tiers, [10, 10, 10]);
        point(&mut h, 0);
        choose_slot(&mut h, 4);
        enter(&mut h);
        assert_eq!(h.hero.slots[4], Some(base));
        point(&mut h, 1);
        choose_slot(&mut h, 0);
        enter(&mut h);
        assert_eq!(h.hero.slots[0], Some(base + 1));
        assert!(!h.hero.choose_school((school + 1) % SCHOOL_COUNT));

        for (slot, id) in [(0, base + 1), (4, base)] {
            let mut r = Run::from_trial(7).expect("mage lesson fight fixture");
            r.set_spellbook(h.hero.slots);
            let old = r.stamina;
            let cost = r
                .spell_cost(slot)
                .expect("prepared spell must not depend on school matching slot");
            assert_eq!(cost, spell(id).unwrap().cost);
            r.step(Input {
                spell: Some(slot),
                ..Input::default()
            });
            assert!(
                r.spell_cooldown[slot] > 0,
                "cast failed for school {school}, slot {slot}"
            );
            assert!(r.stamina + 0.1 < old);
            assert!(
                !r.effects.is_empty() || r.shots.iter().any(|b| !b.hostile) || r.hp != r.entry_hp
            );
        }
    }
}

fn every_catalog_spell_dispatches() {
    for (id, info) in SPELLS.iter().enumerate() {
        let mut r = Run::from_trial(7).expect("mage trial fixture");
        let slot = (id * 3 + 1) % 5;
        let mut prepared = [None; 5];
        prepared[slot] = Some(id as u16);
        r.set_spellbook(prepared);
        assert_eq!(r.spell_cost(slot), Some(info.cost));
        r.step(Input {
            spell: Some(slot),
            ..Input::default()
        });
        assert!(
            r.spell_cooldown[slot] > 0 && r.stamina < 100.,
            "bad dispatch for {id}"
        );
    }
    let mut r = Run::from_trial(7).unwrap();
    r.set_spellbook([Some(8), Some(8), Some(500), None, None]);
    assert_eq!(r.spellbook, Some([Some(8), None, None, None, None]));
    assert_eq!(r.spells_unlocked, 1);
    println!(
        "150/150 catalogue spells dispatched through live combat input; duplicate/out-of-range slot IDs rejected."
    );
}

fn full_book_and_scrap() {
    let mut h = level_gate_fixture(15);
    h.step(Keys {
        magic: true,
        ..Keys::default()
    });
    choose(&mut h, 0);
    for row in 0..BAG_SIZE {
        point(&mut h, row);
        enter(&mut h);
        assert!(h.hero.knows(row as u16));
    }
    assert_eq!(h.hero.bag.iter().flatten().count(), 10);
    // Capacity rather than tier: row 10 is a tier-II spell granted at level 15.
    point(&mut h, 10);
    enter(&mut h);
    assert!(!h.hero.knows(10));
    assert_eq!(h.hero.bag.iter().flatten().count(), 10);
    assert!(h.message.is_some_and(|s| s.contains("ГРИМУАР ПОЛОН")));

    // Replacing a prepared slot does not destroy its former spell.
    point(&mut h, 1);
    choose_slot(&mut h, 0);
    enter(&mut h);
    assert_eq!(h.hero.slots[0], Some(1));
    assert!(h.hero.knows(0));
    let before = h.hero.xp;
    let scrap = Keys {
        artifact_remove: true,
        ..Keys::default()
    };
    h.step(scrap);
    assert_eq!(h.hero.xp, before);
    h.step(scrap);
    assert_eq!(h.hero.xp, before + 24);
    assert_eq!(h.hero.slots[0], None);
    assert!(!h.hero.knows(1));
    assert!(h.hero.is_scrapped(1));
    assert_eq!(h.hero.bag.iter().flatten().count(), 9);
    h.hero = Progress::decode(&h.hero.encode()).expect("XP and permanent scrap survive save");
    assert_eq!(h.hero.xp, before + 24);
    assert!(h.hero.is_scrapped(1));
    enter(&mut h);
    assert!(!h.hero.knows(1));
    h.step(scrap);
    h.step(scrap);
    assert_eq!(h.hero.xp, before + 24);
    point(&mut h, 10);
    enter(&mut h);
    assert!(h.hero.knows(10) && h.hero.bag.iter().flatten().count() == 10);
    assert!(!h.hero.can_learn(20), "tier III locked below level 25");
}

fn lesson(h: &mut Town, idx: usize) -> Action {
    h.step(Keys {
        select: Some(idx),
        enter: true,
        ..Keys::default()
    })
}

fn academy() {
    let mut h = level_gate_fixture(25);
    meet_mage(&mut h);
    h.step(Keys {
        blueprints: true,
        ..Keys::default()
    });
    assert!(h.academy_menu);
    assert_eq!(lesson(&mut h, 0), Action::None, "no grimoire: no lesson");
    h.step(Keys {
        magic: true,
        ..Keys::default()
    });
    choose(&mut h, 2);
    enter(&mut h);
    h.step(Keys {
        magic: true,
        ..Keys::default()
    });
    assert_eq!(lesson(&mut h, 2), Action::None, "future lesson locked");
    for (i, lesson_spec) in LESSONS.iter().enumerate() {
        assert_eq!(lesson(&mut h, i), Action::Lesson(i));
        let mut r = Run::from_trial(i + 7).expect("academy trial layout");
        assert_eq!(r.layout.title, lesson_spec.name);
        r.set_spellbook(h.hero.slots);
        let mut success = false;
        let mut casts = 0;
        for frame in 0..9000 {
            if r.mode == Mode::Won {
                success = true;
                break;
            }
            if r.mode != Mode::Fight {
                break;
            }
            let mut keys = bot::combat(&r, frame, 0);
            if frame % 145 == 19 && r.stamina > 52. {
                keys.spell = Some(0);
            }
            let cd = r.spell_cooldown[0];
            r.step(keys);
            casts += usize::from(r.spell_cooldown[0] > cd);
        }
        assert!(
            success && casts > 0,
            "input-only academy clear {i}: mode {:?}, casts={casts}",
            r.mode
        );
        assert!(h.academy.claim(i));
        assert_eq!(h.academy.mastery() as usize, i + 1);
        assert!(!h.academy.claim(i));
        h.academy = MageProgress::decode(&h.academy.encode()).expect("persisted mastery");
        assert!(!h.academy.claim(i));
        println!(
            "Academy arena {} won with live spell inputs; claim is one-time.",
            i + 1
        );
    }
}

fn main() {
    milestones();
    locked_hero();
    schools_and_live_casts();
    every_catalog_spell_dispatches();
    full_book_and_scrap();
    academy();
    println!(
        "Grimoire smoke: all level gates, five school choices, 150 rows, arbitrary equipped slots, 10-item capacity, permanent salvage, and three mage lessons verified."
    );
}

#[path="../src/side_rooms.rs"]
mod side_rooms;
