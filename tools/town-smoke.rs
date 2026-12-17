// SPDX-License-Identifier: GPL-3.0-only
//! Deterministic keyboard-input smoke test, not a balance or human playtest.
#![allow(dead_code)]
extern crate self as sparkshaft;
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
#[path = "../src/hi_canvas.rs"]
mod hi_canvas;
#[path = "../src/slot_grid.rs"]
mod slot_grid;
#[path = "../src/town_runtime.rs"]
mod town_runtime;
use delve::{Input, Mode, Run};
use town::{NPCS, Profile};
use town_contracts::CONTRACTS;
use town_runtime::{Action, Keys, Town};

fn meet(h: &mut Town, who: usize) {
    let n = &NPCS[who];
    for _ in 0..250 {
        if h.near == Some(who) {
            assert_eq!(
                h.step(Keys {
                    talk: true,
                    ..Keys::default()
                }),
                Action::None
            );
            assert_eq!(h.dialog, Some(who));
            return;
        }
        let axis = |d: f32| if d.abs() < 1.15 { 0 } else { d.signum() as i8 };
        h.step(Keys {
            dx: axis(n.x as f32 - h.x),
            dy: axis(n.y as f32 - h.y),
            ..Keys::default()
        });
    }
    panic!("cannot reach NPC {who} with movement inputs");
}

fn board(h: &mut Town, index: usize) -> Action {
    assert!(h.contract_menu);
    h.step(Keys {
        select: Some(index),
        enter: true,
        ..Keys::default()
    })
}

fn fight(index: usize) -> Option<(usize, usize)> {
    let info = &CONTRACTS[index];
    let mut r = Run::from_contract(index).expect("contract layout");
    assert_eq!(r.mode, Mode::Fight);
    assert_eq!(r.hp, info.hp);
    assert_eq!(r.spells_unlocked, info.spell_mask);
    assert!(!r.enemies.is_empty());
    let mut deaths = 0;
    for frame in 0..27_000 {
        match r.mode {
            Mode::Won => {
                assert!(r.enemies.iter().all(|e| e.hp <= 0));
                assert!(r.kills > 0);
                return Some((frame, deaths));
            }
            Mode::Dead => {
                deaths += 1;
                if deaths > 8 {
                    return None;
                }
                r.step(Input {
                    confirm: true,
                    ..Input::default()
                });
                assert_eq!(r.mode, Mode::Fight);
                assert_eq!(r.hp, info.hp);
            }
            Mode::Fight => {
                let mut k = bot::combat(&r, frame, deaths);
                if frame % 260 == 83 && info.spell_mask != 0 && r.stamina > 52. {
                    k.spell = (0..5)
                        .rev()
                        .find(|&s| info.spell_mask & (1 << s) != 0 && r.spell_cooldown[s] == 0);
                }
                r.step(k);
            }
            m => panic!("contract moved into campaign mode {m:?}"),
        }
    }
    None
}

fn main() {
    let mut h = Town::default();
    let first_bank = h.profile.tokens;
    for (i, n) in NPCS.iter().enumerate() {
        meet(&mut h, i);
        assert_eq!(h.line, 0);
        h.step(Keys {
            talk: true,
            ..Keys::default()
        });
        assert_eq!(h.line, 1 % n.lines.len());
        if i == 1 {
            let price = h.profile.price(0).expect("opening medkit");
            h.step(Keys {
                enter: true,
                ..Keys::default()
            });
            assert_eq!(h.profile.tokens, first_bank - price);
            assert_eq!(h.profile.medkits, 1);
        }
        h.step(Keys {
            back: true,
            ..Keys::default()
        });
        assert_eq!(h.dialog, None);
    }
    meet(&mut h, 4);
    h.step(Keys {
        enter: true,
        ..Keys::default()
    });
    assert!(h.contract_menu);
    assert_eq!(board(&mut h, 2), Action::None);
    let mut wins = 0;
    for (i, c) in CONTRACTS.iter().enumerate() {
        if board(&mut h, i) != Action::Contract(i) {
            println!(
                "Contract {} remains locked; prerequisite bot clears not reached",
                i + 1
            );
            continue;
        }
        let Some((frames, deaths)) = fight(i) else {
            println!("Contract {} timed out or exhausted retry budget", i + 1);
            continue;
        };
        let before = h.profile.tokens;
        assert!(h.profile.claim_contract(i, c.reward));
        assert_eq!(h.profile.tokens, before + c.reward);
        assert_ne!(h.profile.completed & (1 << i), 0);
        h.profile = Profile::decode(&h.profile.encode()).expect("profile reload");
        assert_eq!(h.profile.tokens, before + c.reward);
        assert!(!h.profile.claim_contract(i, c.reward));
        assert_eq!(h.profile.tokens, before + c.reward);
        if i < 2 {
            assert_eq!(wins, i);
        }
        wins += 1;
        println!(
            "Contract {} won: {frames} input frames, {deaths} retries, {} tokens once",
            i + 1,
            c.reward
        );
    }
    assert_eq!(
        h.profile.completed & 3,
        3,
        "both starting quests must be beaten"
    );
    println!(
        "Town smoke: walked to all {} NPCs, dialogue and shop passed, {wins}/{} quests cleared using the combat input bot, wallet roundtrip and duplicate claim denied",
        NPCS.len(),
        CONTRACTS.len()
    );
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
