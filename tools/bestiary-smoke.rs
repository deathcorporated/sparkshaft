// SPDX-License-Identifier: GPL-3.0-only
//! Live campaign spawn/AI smoke; the isolated phase-two probe starts at half
//! health on purpose. The separately reported wins never alter combat state.
#![allow(dead_code)]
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
#[path = "../src/gun_catalog.rs"]
mod gun_catalog;
#[path = "../src/supercraft.rs"]
mod supercraft;
#[path = "../src/town_contracts.rs"]
mod town_contracts;
use bestiary::{FIRST_MOB, LAST_MOB, MOBS};
use bestiary_boss::{BOSSES, FIRST_KIND};
use delve::{Input, Mode, Run};
use delve_build::Build;
use delve_layout::{Layout, ROOM_COUNT};
use std::collections::BTreeSet;

fn campaign_positions() {
    let mut normal = BTreeSet::new();
    let mut all = BTreeSet::new();
    for room in 0..ROOM_COUNT {
        for route in 0..=2 {
            let r = Run::from_checkpoint(room, route, Build::default(), 6).unwrap();
            for e in &r.enemies {
                if let Some(spec) = bestiary::mob(e.kind) {
                    assert!(e.hp >= spec.hp, "invalid spawn health: {}", spec.name);
                    if route == 0 {
                        normal.insert(e.kind);
                    }
                    all.insert(e.kind);
                }
            }
        }
    }
    let missing: Vec<_> = (FIRST_MOB..=LAST_MOB)
        .filter(|k| !all.contains(k))
        .collect();
    assert_eq!(
        all.len(),
        MOBS.len(),
        "unreachable campaign kind IDs {missing:?}"
    );
    println!(
        "Actual campaign entry: {}/{} mob IDs in 144 routes ({} on standard route).",
        all.len(),
        MOBS.len(),
        normal.len()
    );
}

#[derive(Default, Debug)]
struct Cycle {
    max_tell: u16,
    max_recovery: u16,
    attacks: usize,
    shot_peak: usize,
    hurt: bool,
    moved: bool,
    mortar: bool,
    attack: Option<&'static bestiary_boss::Attack>,
}

fn probe(mut r: Run, index: usize) -> Cycle {
    let e = &r.enemies[index];
    let (ex, ey) = (e.x, e.y);
    let hp = r.hp;
    let mut p = Cycle::default();
    let mut was_windup = false;
    for _ in 0..400 {
        if r.mode != Mode::Fight {
            break;
        }
        r.step(Input::default());
        let Some(e) = r.enemies.get(index) else {
            break;
        };
        assert!(
            e.x.is_finite() && e.y.is_finite(),
            "non-finite mob position"
        );
        p.moved |= (ex - e.x).abs() + (ey - e.y).abs() > 0.3;
        p.hurt |= r.hp < hp;
        p.mortar |= r.effects.iter().any(|fx| fx.kind == 9);
        if e.windup > 0 {
            p.max_tell = p.max_tell.max(e.windup);
            if let Some(pattern) = e.arena_attack() {
                p.attack = Some(pattern);
            }
        }
        p.max_recovery = p.max_recovery.max(e.recovery);
        if was_windup && e.windup == 0 && e.recovery > 0 {
            p.attacks += 1;
        }
        was_windup = e.windup > 0;
        p.shot_peak = p
            .shot_peak
            .max(r.shots.iter().filter(|s| s.hostile).count());
        if p.attacks > 0 && r.shots.len() > 0 && p.attacks > 1 {
            break;
        }
    }
    p
}

fn solo(kind: u8) -> Run {
    Run::from_bestiary_test(Layout {
        zone: 0,
        title: "БЕСТИАРИЙ",
        cover: vec![],
        spawn: vec![(192, 140, kind)],
        boss: false,
        rest: false,
    })
}

fn tick_to(r: &mut Run, condition: impl Fn(&Run) -> bool) {
    for _ in 0..400 {
        if condition(r) {
            return;
        }
        assert_eq!(r.mode, Mode::Fight);
        r.step(Input::default());
    }
    assert!(condition(r), "tick-to condition failed");
}

fn mob_tricks() {
    // All four representatives share Aim/brain 1. Compare their tricks, not
    // different brains or HP. Brace is covered by the per-mob cycle below.
    let mut feint = solo(FIRST_MOB + 5);
    tick_to(&mut feint, |r| r.enemies[0].windup > 0);
    let initial = feint.enemies[0].attack_dir;
    while feint.enemies[0].windup > 10 {
        feint.step(Input {
            dx: 1,
            ..Input::default()
        });
    }
    assert!(feint.enemies[0].attack_dir.0 - initial.0 > 0.1);

    let mut backstep = solo(FIRST_MOB + 6);
    tick_to(&mut backstep, |r| r.enemies[0].recovery > 0);
    let before = (backstep.enemies[0].x - backstep.px).hypot(backstep.enemies[0].y - backstep.py);
    for _ in 0..10 {
        backstep.step(Input::default());
    }
    let after = (backstep.enemies[0].x - backstep.px).hypot(backstep.enemies[0].y - backstep.py);
    assert!(after > before + 3.);

    let mut echo = solo(FIRST_MOB + 8);
    tick_to(&mut echo, |r| r.enemies[0].recovery > 0);
    let near_source = |r: &Run| {
        r.shots
            .iter()
            .any(|b| b.hostile && (b.x - r.enemies[0].x).hypot(b.y - r.enemies[0].y) < 7.)
    };
    assert!(near_source(&echo));
    for _ in 0..17 {
        echo.step(Input::default());
    }
    assert!(!near_source(&echo));
    echo.step(Input::default());
    assert!(
        near_source(&echo),
        "echo must emit a second round during recovery"
    );

    let mut fork = solo(FIRST_MOB + 9);
    tick_to(&mut fork, |r| r.enemies[0].recovery > 0);
    assert_eq!(fork.shots.iter().filter(|b| b.hostile).count(), 3);
    println!(
        "Actual Aim-family variants: late retarget, retreat in recovery, delayed echo, and three-ray fork verified."
    );
}

fn mob_cycles() {
    let mut output_brains = BTreeSet::new();
    for (i, spec) in MOBS.iter().enumerate() {
        let kind = FIRST_MOB + i as u8;
        let r = solo(kind);
        assert_eq!(r.enemies[0].kind, kind);
        assert!(r.enemies[0].hp >= spec.hp);
        let c = probe(r, 0);
        assert!(
            c.max_tell >= spec.windup.saturating_sub(1)
                && c.attacks > 0
                && c.max_recovery >= spec.recovery.saturating_sub(1),
            "missing visible attack cycle for kind {kind} '{}': {c:?}",
            spec.name
        );
        assert!(
            c.shot_peak > 0 || c.hurt || c.mortar,
            "no projectile, hit or hazard for kind {kind} '{}': {c:?}",
            spec.name
        );
        output_brains.insert(spec.brain);
    }
    assert_eq!(output_brains.len(), 10);
    println!(
        "Isolated live AI: all 50 mobs showed windup, attack output, and recovery; all 10 brains reached."
    );
}

fn boss_phases() {
    for (index, spec) in BOSSES.iter().enumerate() {
        let kind = FIRST_KIND + index as u8;
        for half in [false, true] {
            let mut r = Run::from_trial(index).expect("boss trial");
            let pos = r
                .enemies
                .iter()
                .position(|e| e.kind == kind)
                .expect("boss spawn");
            assert_eq!(r.enemies[pos].hp, spec.hp);
            if half {
                r.enemies[pos].hp = spec.hp / 2;
            }
            let expected = spec.pattern(r.enemies[pos].hp);
            let c = probe(r, pos);
            assert_eq!(
                c.attack,
                Some(expected),
                "wrong live pattern in {} phase {}",
                spec.name,
                usize::from(half) + 1
            );
            assert!(
                c.max_tell >= u16::from(expected.windup.saturating_sub(1))
                    && c.attacks > 0
                    && c.max_recovery >= u16::from(expected.recovery.saturating_sub(1))
                    && c.shot_peak > 0,
                "incomplete live cycle for {} phase {}: {c:?}",
                spec.name,
                usize::from(half) + 1
            );
        }
    }
    println!(
        "All 7 bosses emitted attacks in both phases in authored trial arenas (phase two initialized at half HP)."
    );
}

fn phase_latch() {
    // When the boss is damaged mid-tell, the phase-one visual must still
    // correspond to the attack that fires. Only the next tell may switch.
    let mut r = Run::from_trial(0).expect("first boss trial");
    let spec = &BOSSES[0];
    let i = r.enemies.iter().position(|e| e.kind == FIRST_KIND).unwrap();
    tick_to(&mut r, |r| r.enemies[i].windup > 0);
    let initial = r.enemies[i].arena_attack();
    assert_eq!(initial, Some(spec.pattern(spec.hp)));
    r.enemies[i].hp = spec.hp / 2;
    while r.enemies[i].windup > 0 {
        assert_eq!(r.enemies[i].arena_attack(), initial);
        r.step(Input::default());
    }
    assert!(r.enemies[i].recovery > 0);
    tick_to(&mut r, |r| r.enemies[i].windup > 0);
    assert_eq!(r.enemies[i].arena_attack(), Some(spec.pattern(spec.hp / 2)));
    println!(
        "Boss keeps the original mid-tell pattern when damaged across half HP; next tell switches."
    );
}

fn trial_wins() {
    let mut won = 0;
    for (index, spec) in BOSSES.iter().enumerate() {
        let mut r = Run::from_trial(index).expect("boss trial");
        let mut retries = 0;
        for frame in 0..18_000 {
            match r.mode {
                Mode::Fight => {
                    let mut keys = bot::combat(&r, frame, retries);
                    if frame % 180 == 77 && r.stamina > 52. {
                        keys.spell = (0..5).rev().find(|&s| {
                            r.spell_cooldown[s] == 0 && r.spells_unlocked & (1 << s) != 0
                        });
                    }
                    r.step(keys);
                }
                Mode::Dead => {
                    retries += 1;
                    if retries >= 4 {
                        break;
                    }
                    r.step(Input {
                        confirm: true,
                        ..Input::default()
                    });
                    assert!(r.enemies.iter().any(|e| e.kind == FIRST_KIND + index as u8));
                }
                Mode::Won => {
                    assert!(r.enemies.iter().all(|e| e.hp <= 0));
                    println!(
                        "Input-only boss win '{}': {frame} frames, {retries} retries.",
                        spec.name
                    );
                    won += 1;
                    break;
                }
                mode => panic!("boss trial entered incorrect mode {mode:?}"),
            }
        }
        if r.mode != Mode::Won {
            println!(
                "Input-only bot did not finish '{}' within retry/time budget.",
                spec.name
            );
        }
    }
    println!(
        "Actual keyboard-input bot finished {won}/{} boss trials; not manual difficulty evidence.",
        BOSSES.len()
    );
}

fn main() {
    campaign_positions();
    mob_cycles();
    mob_tricks();
    boss_phases();
    phase_latch();
    trial_wins();
}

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
