// SPDX-License-Identifier: GPL-3.0-only
// Headless CPU paint from Run::step input: raw 384x216 RGBA at 60 fps.
// Build with cargo run --locked --no-default-features --features game --example forge-reel.
// Send stdout to a file/player; stderr is the cue log. This is not OS keyboard input.
#![allow(dead_code)]
#[path = "delve-bot.rs"]
mod delve_bot;
#[path = "../src/delve_paint.rs"]
mod delve_paint;
#[path = "../src/font.rs"]
mod font;
#[path = "../src/forge_bench_art.rs"]
mod forge_bench_art;
#[path = "../src/forge_visual/mod.rs"]
mod forge_visual;
use sparkshaft::{delve};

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

#[path="../src/bestiary_paint.rs"]
mod bestiary_paint;

#[path="../src/ui_icons.rs"]
mod ui_icons;

#[path = "../src/controls.rs"]
mod controls;
#[path = "../src/extra_guardians_paint.rs"]
mod extra_guardians_paint;
#[path = "../src/guardian_programs_paint.rs"]
mod guardian_programs_paint;
#[path = "../src/guardian_wave_b_paint.rs"]
mod guardian_wave_b_paint;
#[path = "../src/guardian_wave_c_paint.rs"]
mod guardian_wave_c_paint;
#[path = "../src/gun_texture.rs"]
mod gun_texture;
#[path = "../src/hi_actors.rs"]
mod hi_actors;
#[path = "../src/hi_environment.rs"]
mod hi_environment;
#[path = "../src/melee_paint.rs"]
mod melee_paint;
#[path = "../src/supercraft_wave_a_paint.rs"]
mod supercraft_wave_a_paint;
#[path = "../src/inventory_icons.rs"]
mod inventory_icons;
#[path = "../src/slot_grid.rs"]
mod slot_grid;
#[path = "../src/hi_canvas.rs"]
mod hi_canvas;
