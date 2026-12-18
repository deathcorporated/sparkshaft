// SPDX-License-Identifier: GPL-3.0-only
//! Static accessibility overlays for the arena. Draw after normal arena art,
//! before a room receipt or modal. Shapes indicate state without relying on hue.
use crate::{
    controls::{Action, Controls, key_label},
    font,
};
use sparkshaft::delve::{Mode, Run, guardian};

const DARK: u32 = 0x11151b;
const LIGHT: u32 = 0xfff4d5;
const FIELD: (i32, i32) = (57, 202);
const HINT_TOP: i32 = 45;
const HINT_BOTTOM: i32 = 55;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct OverlayState {
    pub high_contrast: bool,
    pub hints: bool,
}

#[derive(Clone, Copy)]
enum Mark {
    Square,
    Triangle,
    Diamond,
    Cross,
    DoubleDiamond,
    Claw,
}
type Segment = ((i32, i32), (i32, i32));
const SQUARE: &[Segment] = &[
    ((-4, -4), (4, -4)),
    ((4, -4), (4, 4)),
    ((4, 4), (-4, 4)),
    ((-4, 4), (-4, -4)),
];
const TRIANGLE: &[Segment] = &[((0, -5), (5, 4)), ((5, 4), (-5, 4)), ((-5, 4), (0, -5))];
const DIAMOND: &[Segment] = &[
    ((0, -5), (5, 0)),
    ((5, 0), (0, 5)),
    ((0, 5), (-5, 0)),
    ((-5, 0), (0, -5)),
];
const CROSS: &[Segment] = &[((0, -5), (0, 5)), ((-5, 0), (5, 0))];
const DOUBLE_DIAMOND: &[Segment] = &[
    ((0, -6), (6, 0)),
    ((6, 0), (0, 6)),
    ((0, 6), (-6, 0)),
    ((-6, 0), (0, -6)),
    ((0, -2), (2, 0)),
    ((2, 0), (0, 2)),
    ((0, 2), (-2, 0)),
    ((-2, 0), (0, -2)),
];
const CLAW: &[Segment] = &[((-5, -4), (-5, 4)), ((0, -4), (0, 4)), ((5, -4), (5, 4))];

impl Mark {
    fn segments(self) -> &'static [Segment] {
        match self {
            Self::Square => SQUARE,
            Self::Triangle => TRIANGLE,
            Self::Diamond => DIAMOND,
            Self::Cross => CROSS,
            Self::DoubleDiamond => DOUBLE_DIAMOND,
            Self::Claw => CLAW,
        }
    }
}

fn ink(out: &mut [u8], x: i32, y: i32, size: i32, color: u32) {
    let x0 = (x - size / 2).max(0);
    let x1 = (x + (size + 1) / 2).min(384);
    let y0 = (y - size / 2).max(FIELD.0);
    let y1 = (y + (size + 1) / 2).min(FIELD.1);
    if x1 > x0 && y1 > y0 {
        font::rect(out, x0, y0, x1 - x0, y1 - y0, color);
    }
}
fn segment(out: &mut [u8], a: (i32, i32), b: (i32, i32), width: i32, color: u32) {
    let (mut x, mut y) = a;
    let (dx, dy) = ((b.0 - x).abs(), -(b.1 - y).abs());
    let mut err = dx + dy;
    loop {
        ink(out, x, y, width, color);
        if (x, y) == b {
            break;
        }
        let e = err * 2;
        if e >= dy {
            err += dy;
            x += (b.0 - x).signum();
        }
        if e <= dx {
            err += dx;
            y += (b.1 - y).signum();
        }
    }
}
fn mark(out: &mut [u8], p: (i32, i32), mark: Mark) {
    for (width, color) in [(3, DARK), (1, LIGHT)] {
        for &(a, b) in mark.segments() {
            segment(
                out,
                (p.0 + a.0, p.1 + a.1),
                (p.0 + b.0, p.1 + b.1),
                width,
                color,
            );
        }
    }
}
fn door_mark(route: u8, label: &str) -> Mark {
    match label {
        "БОСС" | "СТРАЖ СПУСКА" => Mark::DoubleDiamond,
        "МАСТЕРСКАЯ" => Mark::Cross,
        "ЗАЛ С КЕЙСОМ" => Mark::Square,
        _ => match route {
            0 => Mark::Square,
            1 => Mark::Triangle,
            2 => Mark::Diamond,
            _ => Mark::Claw,
        },
    }
}
fn attack(out: &mut [u8], p: (i32, i32), kind: u8, dir: (f32, f32)) {
    let mag = dir.0.hypot(dir.1);
    // Short direction cue, not a promise of the eventual impact area.
    if mag > 0.01 && mag.is_finite() {
        let (dx, dy) = (dir.0 / mag, dir.1 / mag);
        let pt = |forward: f32, side: f32| {
            (
                p.0 + (dx * forward - dy * side).round() as i32,
                p.1 + (dy * forward + dx * side).round() as i32,
            )
        };
        for (width, color) in [(4, DARK), (2, LIGHT)] {
            segment(out, pt(9., 0.), pt(18., 0.), width, color);
            segment(out, pt(13., 4.), pt(18., 0.), width, color);
            segment(out, pt(13., -4.), pt(18., 0.), width, color);
        }
    }
    mark(
        out,
        (p.0 + 11, p.1 - 10),
        if guardian(kind) {
            Mark::DoubleDiamond
        } else {
            Mark::Triangle
        },
    );
}

fn hint(out: &mut [u8], run: &Run, bindings: &Controls) {
    // The main HUD ends at y44 and the walkable world begins y57. This
    // intentionally shares neither region with the spellbar or case receipt.
    let key = |action| key_label(bindings.binding(action).primary);
    let text = if run.mech.mounted() {
        format!(
            "{} ОГОНЬ  {} ИМПУЛЬС  {} СНАРЯЖЕНИЕ",
            key(Action::Fire),
            key(Action::Tool),
            key(Action::Bag)
        )
    } else {
        format!(
            "{} ОГОНЬ  {} РЫВОК  {} СНАРЯЖЕНИЕ",
            key(Action::Fire),
            key(Action::Dodge),
            key(Action::Bag)
        )
    };
    let width = text.chars().count() as i32 * 6;
    let x = (384 - width) / 2;
    font::rect(
        out,
        x - 4,
        HINT_TOP,
        width + 8,
        HINT_BOTTOM - HINT_TOP,
        DARK,
    );
    font::label(out, &text, x, HINT_TOP + 1, 1, LIGHT);
}

pub fn paint_overlay(out: &mut [u8], run: &Run, state: OverlayState, bindings: &Controls) {
    if !(out.len() == 384 * 216 * 4 || crate::hi_canvas::is_native(out)) {
        return;
    }
    match run.mode {
        Mode::Fight => {
            if state.high_contrast {
                for foe in &run.enemies {
                    if foe.hp > 0 && foe.windup > 0 {
                        attack(
                            out,
                            (foe.x.round() as i32, foe.y.round() as i32),
                            foe.kind,
                            foe.attack_dir,
                        );
                    }
                }
                for zone in &run.hazards {
                    if zone.warn > 0 || zone.active > 0 {
                        mark(
                            out,
                            (zone.x.round() as i32, zone.y.round() as i32),
                            if zone.active > 0 {
                                Mark::Cross
                            } else {
                                Mark::Diamond
                            },
                        );
                    }
                }
            }
            if state.hints {
                hint(out, run, bindings);
            }
        }
        Mode::Fork
            if state.high_contrast
                && run.run_seed != 0
                && !run.bench_ui
                && !run.master_menu
                && !run.atelier =>
        {
            for door in run.room_doors() {
                let x = door.x.round() as i32;
                let y = (door.y.round() as i32 - 9).max(FIELD.0 + 7);
                // Marker is alongside doorway rather than over its existing text.
                mark(out, (x - 21, y), door_mark(door.route, door.label));
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::KeyCode;
    #[test]
    fn contrast_and_color_independent_shapes() {
        let luminance = |c: u32| {
            let s = |shift: u32| {
                let n = ((c >> shift) & 255) as f64 / 255.;
                if n <= 0.04045 {
                    n / 12.92
                } else {
                    ((n + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * s(16) + 0.7152 * s(8) + 0.0722 * s(0)
        };
        assert!((luminance(LIGHT) + 0.05) / (luminance(DARK) + 0.05) > 14.);
        for (w, h) in [(384, 216), (1536, 864)] {
            let mut rendered = vec![];
            for shape in [
                Mark::Square,
                Mark::Triangle,
                Mark::Diamond,
                Mark::Cross,
                Mark::DoubleDiamond,
                Mark::Claw,
            ] {
                let mut out = vec![0; w * h * 4];
                mark(&mut out, (192, 100), shape);
                let signature = out
                    .chunks_exact(4)
                    .enumerate()
                    .filter_map(|(i, p)| (p[0] == 255).then_some(i))
                    .collect::<Vec<_>>();
                assert!(!signature.is_empty());
                assert!(!rendered.contains(&signature));
                rendered.push(signature);
            }
        }
    }
    #[test]
    fn overlays_leave_other_regions_intact_and_hints_follow_bindings() {
        let mut run = Run::new();
        run.mode = Mode::Fight;
        let mut bindings = Controls::default();
        let mut changed = bindings.clone();
        changed
            .set(Action::Fire, Some(KeyCode::KeyZ), None)
            .unwrap();
        for (w, h, d) in [(384, 216, 1), (1536, 864, 4)] {
            let mut baseline = vec![42; w * h * 4];
            let mut custom = baseline.clone();
            paint_overlay(&mut baseline, &run, OverlayState::default(), &bindings);
            assert_eq!(&baseline, &custom);
            let enabled = OverlayState {
                high_contrast: false,
                hints: true,
            };
            paint_overlay(&mut baseline, &run, enabled, &bindings);
            paint_overlay(&mut custom, &run, enabled, &changed);
            let row = w * d * 4;
            assert_eq!(&baseline[..row * 45], &custom[..row * 45]);
            assert_ne!(&baseline[row * 45..row * 55], &custom[row * 45..row * 55]);
            assert!(baseline[row * 55..].iter().all(|&n| n == 42));
            run.mode = Mode::Reward;
            let mut modal = vec![42; w * h * 4];
            paint_overlay(
                &mut modal,
                &run,
                OverlayState {
                    high_contrast: true,
                    hints: true,
                },
                &bindings,
            );
            assert!(modal.iter().all(|&n| n == 42));
            run.mode = Mode::Fight;
        }
        bindings
            .set(Action::Fire, Some(KeyCode::KeyX), None)
            .unwrap();
    }
}
