// SPDX-License-Identifier: GPL-3.0-only
//! Runtime smoke of the naked weapon catalog; no weapon names, textures,
//! purchased modules, donor patterns, or fused relics count as differences.
#![allow(dead_code)]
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
#[path = "../src/delve_layout.rs"]
mod delve_layout;
#[path = "../src/gun_catalog.rs"]
mod gun_catalog;
#[path = "../src/town_contracts.rs"]
mod town_contracts;

use delve::{Input, Mode, Run};
use delve_build::Build;
use gun_catalog::GunId;
use std::collections::BTreeMap;

const MODELS: usize = gun_catalog::GUNS.len();
const _: () = assert!(MODELS >= 30);
const WINDOW: usize = 180;

type Sample = Vec<[i32; 4]>;

fn equipped(id: GunId) -> Run {
    let mut run = Run::from_checkpoint(0, 0, Build::default(), 6).expect("first-room fixture");
    let chassis = gun_catalog::GUNS[id as usize].chassis;
    if chassis == 2 {
        assert!(run.fusion.open(6, false, false));
        run.fusion
            .swap_plain_reserve(0)
            .expect("equip reserve chassis without fusion");
        run.fusion.leave();
    }
    run.gun_ids[chassis] = id;
    run.weapon = chassis;
    assert_eq!(run.active_gun_id(), id as usize);
    assert_eq!(
        run.active_gun().unwrap().patterns,
        1 << chassis,
        "no donor frame"
    );
    assert_eq!(run.active_gun().unwrap().relics, 0, "no relic");
    run
}

fn measure(id: GunId, ax: i8, ay: i8) -> (Vec<Sample>, u32, bool, bool) {
    let mut run = equipped(id);
    let mut path = Vec::with_capacity(WINDOW);
    let mut reflected = false;
    let mut hit = false;
    let mut finite = true;
    for _ in 0..WINDOW {
        run.step(Input {
            ax,
            ay,
            fire: true,
            ..Input::default()
        });
        let mut sample = Vec::new();
        for p in &run.shots {
            if p.hostile {
                continue;
            }
            reflected |= p.bounced;
            finite &= [p.x, p.y, p.vx, p.vy].into_iter().all(f32::is_finite);
            sample.push([p.x, p.y, p.vx, p.vy].map(|n| (n * 100.).round() as i32));
        }
        // Canonicalize ordering: check cadence and physical trajectories, not
        // changes to iteration order, IDs, hidden flags, or visual properties.
        sample.sort_unstable();
        path.push(sample);
        hit |= run.enemies.iter().any(|e| e.hp < e.max_hp) || run.kills > 0;
        if run.mode == Mode::Dead {
            break;
        }
    }
    assert!(finite, "non-finite projectile state for model {id}");
    (path, run.attack_count, reflected, hit)
}

fn native_mechanics() {
    // "Скоба" supplies its own reflectors; a downward shot reaches the
    // nearby boundary before any enemies interfere.
    let (_, _, native, _) = measure(5, 0, 1);
    let (_, _, baseline, _) = measure(0, 0, 1);
    assert!(native && !baseline, "native reflection failed");

    // One "Струна" trigger releases its second pulse after eight ticks
    // even though the fire key has already been released.
    let mut r = equipped(4);
    r.step(Input {
        ax: 1,
        fire: true,
        ..Input::default()
    });
    let count = |r: &Run| r.shots.iter().filter(|s| !s.hostile).count();
    assert_eq!(count(&r), 1);
    for _ in 1..8 {
        r.step(Input::default());
        assert_eq!(count(&r), 1);
    }
    r.step(Input::default());
    assert_eq!(count(&r), 2);
    assert_eq!(r.attack_count, 1);

    // Kрюк must turn back while an ordinary shot is still going outward.
    let returning = measure(8, 1, 0).0;
    assert!(
        returning
            .iter()
            .any(|frame| frame.iter().any(|s| s[2] < -100))
    );
    let straight = measure(0, 1, 0).0;
    assert!(!straight.iter().any(|frame| frame.iter().any(|s| s[2] < 0)));
    println!(
        "Native ricochet, delayed follow-up after a single keypress, and returning trajectory verified."
    );
}

fn main() {
    native_mechanics();
    let mut traces = BTreeMap::<Vec<Sample>, Vec<GunId>>::new();
    let mut horizontal = BTreeMap::<Vec<Sample>, Vec<GunId>>::new();
    let mut hit_models = 0;
    let mut reflecting_models = 0;
    for id in (0..MODELS).map(|n| GunId::try_from(n).unwrap()) {
        let (first, events1, r1, h1) = measure(id, 1, 0);
        let (second, events2, r2, h2) = measure(id, 0, -1);
        assert!(events1 > 0 && events2 > 0, "model {id} did not fire");
        assert!(
            first.iter().chain(&second).any(|s| !s.is_empty()),
            "model {id} produced no live projectile"
        );
        horizontal.entry(first.clone()).or_default().push(id);
        let combined = first.into_iter().chain(second).collect();
        traces.entry(combined).or_default().push(id);
        hit_models += usize::from(h1 || h2);
        reflecting_models += usize::from(r1 || r2);
    }
    let collisions: Vec<_> = traces.values().filter(|v| v.len() > 1).collect();
    println!(
        "Weapon smoke: {} distinct live traces across two headings ({} using horizontal alone), {hit_models} models hit an enemy, {reflecting_models} reflected from a surface",
        traces.len(),
        horizontal.len()
    );
    assert!(hit_models > 0, "test must exercise enemy collision");
    assert_eq!(
        traces.len(),
        MODELS,
        "indistinguishable projectile traces: {collisions:?}"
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

#[path="../src/delve_atelier.rs"]
mod delve_atelier;

#[path="../src/hero_progress.rs"]
mod hero_progress;

#[path="../src/magic_catalog.rs"]
mod magic_catalog;

#[path="../src/academy.rs"]
mod academy;

#[path="../src/side_rooms.rs"]
mod side_rooms;
