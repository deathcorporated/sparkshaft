// SPDX-License-Identifier: GPL-3.0-only
//! Standalone probe for purchased combat upgrades and independent town receipts.
#![allow(dead_code)]
#[path = "delve-bot.rs"]
mod bot;
#[path = "../src/delve.rs"]
mod delve;
#[path = "../src/synergy.rs"]
mod synergy;
#[path = "../src/delve_build.rs"]
mod delve_build;
#[path = "../src/delve_forge.rs"]
mod delve_forge;
#[path="../src/supercraft.rs"]
mod supercraft;
#[path="../src/gun_catalog.rs"]
mod gun_catalog;
#[path="../src/delve_atelier.rs"]
mod delve_atelier;
#[path = "../src/delve_layout.rs"]
mod delve_layout;
#[path = "../src/town.rs"]
mod town;
#[path = "../src/town_contracts.rs"]
mod town_contracts;

use delve::{Input, Mode, Run};
use town::Profile;
use town_contracts::CONTRACTS;

fn profile_with_income() -> Profile {
    let mut p = Profile::default();
    for (i, c) in CONTRACTS.iter().enumerate() {
        assert!(p.claim_contract(i, c.reward));
    }
    assert!(p.claim_depth(48));
    p
}

fn play_pair(room: usize, plain: &mut Run, upgraded: &mut Run) {
    for tick in 0..3600 {
        assert_eq!(plain.mode, upgraded.mode, "mode drift in room {room}");
        if plain.mode != Mode::Fight {
            assert_ne!(plain.mode, Mode::Dead, "bot died in room {room}");
            return;
        }
        let input = bot::combat(plain, tick, 0);
        plain.step(input);
        upgraded.step(input);
    }
    panic!("audit bot did not finish room {room}");
}

#[test]
fn bought_engineer_ranks_accelerate_stamina_recovery_after_real_dodge() {
    let mut p = profile_with_income();
    for rank in 1..=3 {
        assert!(p.buy(1));
        assert_eq!(p.ranks[0], rank);
        let mut a = Run::new();
        let mut b = Run::new();
        b.hub_dodge = p.ranks[0];
        let input = Input {
            confirm: true,
            ..Default::default()
        };
        a.step(input);
        b.step(input);
        let dodge = Input {
            dodge: true,
            dx: -1,
            ..Default::default()
        };
        a.step(dodge);
        b.step(dodge);
        assert_eq!(a.stamina, 65.);
        assert_eq!(a.stamina, b.stamina);
        for _ in 0..41 {
            a.step(Input::default());
            b.step(Input::default());
        }
        assert_eq!(a.stamina, b.stamina, "rank must not cancel recovery delay");
        a.step(Input::default());
        b.step(Input::default());
        let delta = b.stamina - a.stamina;
        assert!(
            (delta - f32::from(rank) * 0.15).abs() < 0.00002,
            "expected additive stamina, got {delta}"
        );
    }
}

#[test]
fn bought_medic_applies_after_actual_chamber_clear() {
    let mut p = profile_with_income();
    for (rank, rewarded, unrewarded) in [(1, 7, 8), (2, 5, 4), (3, 4, 5)] {
        assert!(p.buy(2));
        assert_eq!(p.ranks[1], rank);
        for (room, expected_heal) in [(rewarded, 1), (unrewarded, 0)] {
            let mut a = Run::from_checkpoint(room - 1, 0, Default::default(), 4).unwrap();
            let mut b = Run::from_checkpoint(room - 1, 0, Default::default(), 4).unwrap();
            b.hub_medic = p.ranks[1];
            play_pair(room, &mut a, &mut b);
            assert!(matches!(a.mode, Mode::Reward | Mode::Fork), "{:?}", a.mode);
            assert_eq!(a.kills, b.kills);
            assert_eq!(b.hp, a.hp + expected_heal, "medic rank {rank}, room {room}");
        }
    }
}

#[test]
fn purchasing_and_consuming_is_single_use_across_profile_reload() {
    let mut p = profile_with_income();
    assert!(p.buy(0));
    assert!(p.buy(1));
    assert!(p.buy(2));
    let before = Profile::decode(&p.encode()).unwrap();
    assert_eq!(p, before);
    assert!(p.consume_medkit());
    let mut after = Profile::decode(&p.encode()).unwrap();
    assert_eq!(after.medkits, 0);
    assert!(!after.consume_medkit());
    assert_eq!(after.ranks, [1, 1]);
    let saved_tokens = after.tokens;
    for (i, c) in CONTRACTS.iter().enumerate() {
        assert!(!after.claim_contract(i, c.reward));
    }
    assert!(!after.claim_depth(48));
    assert_eq!(after.tokens, saved_tokens);
    for invalid in [
        "sparkshaft-arena-2 0 0 6 0 0 invalid 0 0",
        "sparkshaft-town-v1 12 64 1 1 0 0",
        "sparkshaft-town-v1 12 0 4 1 0 0",
        "sparkshaft-town-v1 12 0 0 1 5 0",
        "sparkshaft-town-v1 12 0 0 1 0 2",
        "sparkshaft-town-v1 12 0 0 1 0 0 extra",
    ] {
        assert!(Profile::decode(invalid).is_none(), "{invalid}");
    }
}

#[path="../src/bestiary.rs"]
mod bestiary;

#[path="../src/bestiary_boss.rs"]
mod bestiary_boss;

#[path="../src/bestiary_waves.rs"]
mod bestiary_waves;

#[path="../src/endless.rs"]
mod endless;

#[path="../src/artifacts.rs"]
mod artifacts;

#[path="../src/hero_progress.rs"]
mod hero_progress;

#[path="../src/magic_catalog.rs"]
mod magic_catalog;

#[path="../src/academy.rs"]
mod academy;

#[path="../src/side_rooms.rs"]
mod side_rooms;
