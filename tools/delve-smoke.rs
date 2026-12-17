// SPDX-License-Identifier: GPL-3.0-only
// Run with: rustc --edition 2024 -O tools/delve-smoke.rs -o /tmp/delve-smoke
//! Deterministic keyboard-input simulation, not a balance or human playtest.
#![allow(dead_code)]
#[path = "../src/delve.rs"]
mod delve;
#[path = "../src/synergy.rs"]
mod synergy;
#[path = "../src/delve_build.rs"]
mod delve_build;
#[path="../src/delve_forge.rs"]
mod delve_forge;
#[path="../src/supercraft.rs"]
mod supercraft;
#[path="../src/gun_catalog.rs"]
mod gun_catalog;
#[path="../src/delve_atelier.rs"]
mod delve_atelier;
#[path = "../src/delve_layout.rs"]
mod delve_layout;
#[path="../src/town_contracts.rs"]
mod town_contracts;

use delve::{Input, Mode, Run};
use delve_build::{Build, CHIPS};

#[path = "delve-bot.rs"]
mod bot;
const FIVE_MIN: usize = 60 * 60 * 5;

#[derive(Default)]
struct Path {
    deepest: usize,
    kills: u32,
    synergies: u32,
    windup: bool,
    recovery: bool,
    choices: usize,
    dodged: bool,
    route_seen: bool,
    transit: bool,
    paused: bool,
    retries: usize,
    ticks: usize,
    won: bool,
    spell_grants: u8,
    spell_casts: usize,
    spell_cast_slots: u8,
    pulse_visible: bool,
    locked_denied: bool,
    retry_kept_spells: bool,
}

fn simulate(policy: usize, route: usize, force_spell_retry: bool) -> Path {
    let mut g = Run::new();
    let mut p = Path::default();
    let mut ended: Vec<usize> = Vec::new();
    let mut pause_phase = 0;
    let mut fail_room = None;
    let mut grants = Vec::new();
    for frame in 0..FIVE_MIN {
        let was = g.mode;
        let previous_owned = g.build.owned;
        let spells_before = g.spells_unlocked;
        let cooldowns_before = g.spell_cooldown;
        let stamina_before = g.stamina;
        let room_before = g.room;
        let route_before = g.route;
        let boss_before = g.layout.boss;
        let input = match g.mode {
            Mode::Title => Input {
                confirm: true,
                ..Input::default()
            },
            Mode::Fight => {
                if pause_phase == 0 && frame > 40 {
                    pause_phase = 1;
                    Input {
                        escape: true,
                        ..Input::default()
                    }
                } else {
                    let mut move_input = bot::combat(&g, frame, p.retries);
                    let ready = cooldowns_before
                        .iter()
                        .enumerate()
                        .find(|&(n, cd)| *cd == 0 && spells_before & (1 << n) != 0)
                        .map(|(n, _)| n);
                    // Press Q once in the opening easy room. It must not cast while locked.
                    if frame == 2 {
                        move_input.spell = Some(0);
                    }
                    if route == 1 && g.room >= 2 && ready.is_some() {
                        move_input.spell = ready;
                    }
                    if force_spell_retry
                        && p.spell_casts > 0
                        && spells_before != 0
                        && p.retries == 0
                    {
                        fail_room = Some(g.room);
                        Input::default()
                    } else {
                        move_input
                    }
                }
            }
            Mode::Reward => {
                if !ended.contains(&g.room) {
                    ended.push(g.room);
                }
                let candidates = g
                    .offers
                    .iter()
                    .enumerate()
                    .filter(|x| x.1.is_some())
                    .map(|x| x.0)
                    .collect::<Vec<_>>();
                let slot = if candidates.is_empty() {
                    None
                } else {
                    Some(candidates[(policy + p.choices) % candidates.len()])
                };
                Input {
                    select: slot,
                    confirm: true,
                    ..Input::default()
                }
            }
            Mode::Fork => {
                if !ended.contains(&g.room) {
                    ended.push(g.room);
                }
                Input {
                    select: Some(route),
                    confirm: true,
                    ..Input::default()
                }
            }
            Mode::Pause => {
                p.paused = true;
                Input {
                    escape: true,
                    ..Input::default()
                }
            }
            Mode::Dead => {
                p.retries += 1;
                if p.retries >= 9 {
                    break;
                }
                Input {
                    confirm: true,
                    ..Input::default()
                }
            }
            Mode::Won => break,
            Mode::Transit => Input::default(),
            #[allow(unreachable_patterns)]
            _ => Input {
                confirm: true,
                ..Input::default()
            },
        };
        g.step(input);
        assert_eq!(
            spells_before & g.spells_unlocked,
            spells_before,
            "a spell already granted was revoked"
        );
        let unlocked = g.spells_unlocked & !spells_before;
        if unlocked != 0 {
            assert!(matches!(was, Mode::Fight) && !matches!(g.mode, Mode::Fight | Mode::Dead));
            assert!(
                route_before == 1 || boss_before,
                "room {} awarded a spell outside elite/boss combat",
                room_before + 1
            );
            assert_eq!(unlocked.count_ones(), 1);
            assert!(
                !grants.contains(&room_before),
                "a room repeatedly awarded spells"
            );
            grants.push(room_before);
            p.spell_grants |= unlocked;
        }
        if matches!(was, Mode::Dead) && spells_before != 0 && Some(g.room) == fail_room {
            assert!(matches!(g.mode, Mode::Fight));
            assert_eq!(spells_before, g.spells_unlocked);
            assert_eq!(previous_owned, g.build.owned);
            p.retry_kept_spells = true;
        }
        if let Some(slot) = input.spell {
            if spells_before & (1 << slot) == 0 {
                assert_eq!(g.spell_cooldown[slot], 0, "locked spell went on cooldown");
                p.locked_denied = true;
            } else if g.spell_cooldown[slot] > cooldowns_before[slot] {
                p.spell_casts += 1;
                p.spell_cast_slots |= 1 << slot;
                assert!(g.stamina < stamina_before, "spell cast consumed no stamina");
                if slot == 0 {
                    assert!(
                        g.effects.iter().any(|fx| fx.kind == 1 && fx.radius >= 47.0),
                        "Q went on cooldown, but no real repulsion pulse was emitted"
                    );
                    p.pulse_visible = true;
                }
            }
        }
        if room_before == 0 {
            assert_eq!(g.spells_unlocked, 0, "opening easy room granted a spell");
        }
        p.ticks = frame + 1;
        p.won |= matches!(g.mode, Mode::Won);
        p.deepest = p.deepest.max(g.room);
        p.kills = p.kills.max(g.kills);
        p.synergies = p.synergies.max(g.synergies);
        p.windup |= g.enemies.iter().any(|e| e.windup > 0);
        p.recovery |= g.enemies.iter().any(|e| e.recovery > 0);
        p.dodged |= g.dodge > 0;
        p.route_seen |= g.room > 0 && g.route as usize == route;
        p.transit |= matches!(g.mode, Mode::Transit);
        if matches!(was, Mode::Reward) {
            let owned = g.build.owned;
            assert!(
                previous_owned
                    .iter()
                    .zip(owned.iter())
                    .all(|(a, b)| !*a || *b),
                "reward in room {} removed an already installed chip",
                g.room + 1
            );
            let added = owned
                .iter()
                .zip(previous_owned.iter())
                .filter(|(new, old)| **new && !**old)
                .count();
            assert!(added <= 1, "one reward added multiple chips");
            p.choices += added;
        }
    }
    println!(
        "Actual Input simulation / budget 5 minutes, policy {} route {}: deepest room {}, max {} kills on one run, {} selected chips across retries, {} deaths handled; pause={} dodge={} route={} transit={}.",
        policy,
        route,
        p.deepest + 1,
        p.kills,
        p.choices,
        p.retries,
        p.paused,
        p.dodged,
        p.route_seen,
        p.transit
    );
    println!(
        "Actual combined-effect events: {}; windup={}, recovery={}; completed={}; elapsed simulator ticks={} ({:.1}s).",
        p.synergies,
        p.windup,
        p.recovery,
        p.won,
        p.ticks,
        p.ticks as f32 / 60.0
    );
    println!(
        "Spell rewards={:05b}, cast slots={:05b}, real casts={}, denied locked={}, retry retained={}.",
        p.spell_grants, p.spell_cast_slots, p.spell_casts, p.locked_denied, p.retry_kept_spells
    );
    if g.room < 3 && matches!(g.mode, Mode::Fight) {
        println!(
            "Bot stopped in mode {:?}, pos ({:.1},{:.1}), hp {}, room {} {:?}, cover={:?}",
            g.mode,
            g.px,
            g.py,
            g.hp,
            g.room + 1,
            g.layout.title,
            g.layout.cover
        );
        for e in g.enemies.iter().filter(|e| e.hp > 0) {
            println!(
                "Unresolved foe (kind {}, hp {}, pos {:.1}/{:.1})",
                e.kind, e.hp, e.x, e.y
            );
        }
    }
    p
}

fn offers_audit() {
    // Abstract reward opportunities: advance the depth input without pretending to have fought late rooms.
    for policy in 0usize..9 {
        let mut b = Build::default();
        let mut chosen = 0;
        let mut late_multi = 0;
        let mut checkpoints = Vec::new();
        let mut highest = 0;
        for depth in 1..=48 {
            let route = if depth == 1 {
                0
            } else {
                ((policy + depth / 8) % 3) as u8
            };
            let layout = delve_layout::room(depth - 1, route);
            if depth == 48
                || layout.rest
                || (depth > 2 && depth % 3 == 0 && route != 2 && !layout.boss)
            {
                continue;
            }
            let options = b.offers(depth, route);
            let ids = options.into_iter().flatten().collect::<Vec<_>>();
            for (i, &id) in ids.iter().enumerate() {
                assert!(id < CHIPS.len(), "nonexistent reward");
                assert!(!b.owned[id], "already owned chip offered at depth {depth}");
                assert!(!ids[..i].contains(&id), "duplicate chip at depth {depth}");
                let mut probe = b.clone();
                assert!(
                    probe.take(id, depth),
                    "offered chip {} isn't takeable",
                    CHIPS[id].name
                );
            }
            if depth >= 25 && ids.len() >= 2 {
                late_multi += 1;
            }
            if [4, 12, 24, 36, 47].contains(&depth) {
                checkpoints.push((depth, ids.len()));
            }
            if !ids.is_empty() {
                let idx = match policy / 3 {
                    0 => policy % ids.len(),
                    1 => (chosen + policy) % ids.len(),
                    _ => {
                        ids.iter()
                            .enumerate()
                            .max_by_key(|(_, id)| CHIPS[**id].tier)
                            .unwrap()
                            .0
                    }
                };
                let id = ids[idx];
                let prior = b.owned;
                assert!(b.take(id, depth));
                assert!(b.owned[id]);
                assert!(prior.iter().zip(b.owned.iter()).all(|(a, c)| !*a || *c));
                assert!(!b.take(id, depth), "reacquired an already owned chip");
                chosen += 1;
                highest = highest.max(CHIPS[id].tier);
            }
        }
        assert!(
            late_multi >= 4,
            "policy {policy} ran out of competing offers in later half: {late_multi}"
        );
        assert!(
            chosen >= 12,
            "policy {policy} did not sustain acquisition: {chosen} selected"
        );
        println!(
            "Abstract progression depth audit / policy {policy}: {chosen} distinct chips, highest tier {highest}, {late_multi} late depths with competing offers; checkpoint (depth,choices) {checkpoints:?}."
        );
    }
}

fn main() {
    offers_audit();
    let attempts = [
        simulate(0, 0, false),
        simulate(1, 1, false),
        simulate(2, 2, false),
    ];
    assert!(attempts.iter().all(|p| p.locked_denied));
    assert_ne!(
        attempts[1].spell_grants, 0,
        "not all five spells awarded through hard-route combat"
    );
    assert!(
        attempts[1].spell_cast_slots == 0b11111 && attempts[1].pulse_visible,
        "not all unlocked spells were cast through input and visible pulse effect"
    );
    let retry = simulate(1, 1, true);
    assert!(
        retry.retry_kept_spells,
        "retry did not exercise retained spells and modifications"
    );
    assert!(
        attempts.iter().any(|p| p.windup && p.recovery),
        "did not exercise a telegraph-to-recovery enemy cycle"
    );
    assert!(
        attempts.iter().all(|p| p.dodged && p.paused),
        "dodge and pause were not reached through the actual input path"
    );
    assert!(
        attempts.iter().any(|p| p.deepest >= 2
            && p.choices >= 2
            && p.kills >= 3
            && p.route_seen
            && p.transit
            && p.synergies > 0),
        "bot did not clear multiple rooms and accumulate multiple rewards while crossing the chosen route"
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
