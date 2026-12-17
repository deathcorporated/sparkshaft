// SPDX-License-Identifier: GPL-3.0-only
// Raw RGBA footage of real game input: 384x216 at 60 fps. Stderr is the cue log.
#![allow(dead_code)]
extern crate self as sparkshaft;
#[path = "../src/delve.rs"]
mod delve;
#[path = "../src/synergy.rs"]
mod synergy;
#[path = "delve-bot.rs"]
mod delve_bot;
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
#[path="../src/town_contracts.rs"]
mod town_contracts;
#[path = "../src/delve_paint.rs"]
mod delve_paint;
#[path = "../src/font.rs"]
mod font;
#[path = "../src/forge_bench_art.rs"]
mod forge_bench_art;
#[path = "../src/forge_visual/mod.rs"]
mod forge_visual;
use delve::{Input, Mode, Run};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut r = Run::new();
    for frame in 0..5000 {
        if r.mode == Mode::Fork && r.room == 1 {
            break;
        }
        let keys = if r.mode == Mode::Fork && r.room == 0 {
            Input {
                select: Some(1),
                confirm: true,
                ..Default::default()
            }
        } else {
            delve_bot::autopilot(&r, frame)
        };
        r.step(keys);
    }
    assert_eq!((r.mode, r.room), (Mode::Fork, 1));
    assert_ne!(r.fusion.held_relics() & 1, 0);
    r.step(Input {
        forge: true,
        ..Default::default()
    });
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    let mut rgba = vec![0; 384 * 216 * 4];
    // These frame counts are literal keyboard input timing, not editorial shots.
    for n in 0..335 {
        let keys = match n {
            46 => Input {
                select: Some(0),
                confirm: true,
                ..Default::default()
            },
            99 => Input {
                select: Some(1),
                confirm: true,
                ..Default::default()
            },
            149 => Input {
                select: Some(4),
                confirm: true,
                ..Default::default()
            },
            173 => Input {
                select: Some(0),
                confirm: true,
                ..Default::default()
            },
            263 => Input {
                forge: true,
                ..Default::default()
            },
            270 => Input {
                select: Some(0),
                confirm: true,
                ..Default::default()
            },
            305 => Input {
                spell: Some(0),
                fire: true,
                ..Default::default()
            },
            307.. => Input {
                fire: true,
                ax: -1,
                ay: -1,
                dx: 1,
                ..Default::default()
            },
            _ => Input::default(),
        };
        let old = r.craft_count;
        let old_burst = r.bench_burst;
        let old_fire = r.attack_count;
        let old_spell = r.spell_cooldown;
        r.step(keys);
        if r.craft_count != old && r.bench_burst == 0 {
            eprintln!("{} forge-confirm", n);
        }
        if old_burst == 36 && r.bench_burst == 35 {
            eprintln!("{} forge-shatter", n);
        }
        if r.attack_count != old_fire {
            eprintln!("{} forge-impulse", n);
        }
        if r.spell_cooldown.iter().zip(old_spell).any(|(&n, o)| n > o) {
            eprintln!("{} forge-cast", n);
        }
        delve_paint::paint(&mut rgba, &r);
        out.write_all(&rgba)?;
    }
    assert_eq!(r.craft_count, 3);
    assert_eq!(r.fusion.spent_at(2), Some(3));
    let g = r.active_gun().unwrap();
    assert_eq!((g.patterns, g.relics), (7, 1));
    assert!(r.spell_cooldown[0] > 0);
    out.flush()
}

#[path="../src/bestiary.rs"]
mod bestiary;

#[path="../src/bestiary_boss.rs"]
mod bestiary_boss;

#[path="../src/bestiary_waves.rs"]
mod bestiary_waves;

#[path="../src/endless.rs"]
mod endless;

#[path="../src/bestiary_paint.rs"]
mod bestiary_paint;

#[path="../src/artifacts.rs"]
mod artifacts;

#[path="../src/ui_icons.rs"]
mod ui_icons;

#[path="../src/hero_progress.rs"]
mod hero_progress;

#[path="../src/magic_catalog.rs"]
mod magic_catalog;

#[path="../src/academy.rs"]
mod academy;

#[path="../src/side_rooms.rs"]
mod side_rooms;
