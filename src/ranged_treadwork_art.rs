// SPDX-License-Identifier: GPL-3.0-only
use super::{BOLT, EDGE, INK, Q, STEEL, Stamp};
const BLUE: u32 = 0x5799a9;
const ICE: u32 = 0xa9e5e6;
const BRONZE: u32 = 0xa46543;
const GOLD: u32 = 0xefc080;
const CORAL: u32 = 0xe1a195;
const RED: u32 = 0x9d574a;
const PLUM: u32 = 0x775d8d;
const LAV: u32 = 0xd6b8e4;
const GREEN: u32 = 0x64876b;
const MINT: u32 = 0xc4e2ac;
const DARK: u32 = 0x2c2e3c;

fn join(s: &mut Stamp, a: (i32, i32), b: (i32, i32), paint: u32, glow: u32) {
    s.line(a.0, a.1, b.0, b.1, 4, INK);
    s.line(a.0, a.1, b.0, b.1, 2, paint);
    s.line(a.0, a.1, b.0, b.1, 1, glow);
}
fn tang(s: &mut Stamp) {
    s.plate(-4, -2, 11, 5, DARK, EDGE);
    s.line(2, 2, 0, 7, 3, INK);
    s.line(1, 4, -1, 7, 1, BRONZE);
    s.micro(0, -3, 3, 3, BOLT);
}
fn screw(s: &mut Stamp, x: i32, y: i32, c: u32) {
    s.micro(x * Q - 2, y * Q - 2, 6, 6, INK);
    s.micro(x * Q - 1, y * Q - 1, 3, 3, c);
    s.micro(x * Q, y * Q, 2, 1, DARK);
}
pub(super) fn stamp(s: &mut Stamp, i: usize) -> bool {
    if i >= 6 {
        return false;
    }
    s.0.fill(0);
    match i {
        0 => {
            // Visible twin carriage rails with offset toothed clamp.
            tang(s);
            s.plate(5, -3, 16, 7, BLUE, ICE);
            // The guides bolt to the carriage body, not hover around it.
            join(s, (13, -6), (13, 6), STEEL, EDGE);
            join(s, (23, -6), (23, 7), BRONZE, GOLD);
            for y in [-7, 6] {
                s.plate(11, y, 18, 3, STEEL, EDGE);
                for x in [16, 21, 26] {
                    s.micro(x * Q, y * Q + 2, 2, 6, GOLD);
                }
            }
            for (x, y) in [(12, -7), (23, 0), (26, 7)] {
                s.plate(x, y - 2, 4, 6, PLUM, LAV);
                screw(s, x + 2, y, ICE);
            }
            s.plate(27, -3, 3, 7, DARK, ICE);
        }
        1 => {
            // High scope and angled open support on two grounded heels.
            tang(s);
            s.plate(5, -2, 19, 5, BRONZE, GOLD);
            join(s, (13, -5), (13, -1), STEEL, EDGE);
            s.plate(10, -10, 7, 7, STEEL, ICE);
            s.box_at(12, -9, 3, 3, BLUE);
            join(s, (19, 2), (12, 8), BRONZE, GOLD);
            join(s, (22, 2), (28, 7), STEEL, EDGE);
            s.plate(7, 7, 6, 2, RED, CORAL);
            s.plate(26, 7, 5, 2, RED, CORAL);
            screw(s, 20, 1, ICE);
            s.plate(24, -3, 5, 6, DARK, LAV);
        }
        2 => {
            // Two nested torque collars and long downward run-up.
            tang(s);
            s.plate(7, -3, 15, 6, GREEN, MINT);
            s.spindle(13, 1, 6, BRONZE, GOLD);
            s.spindle(23, 1, 4, BLUE, ICE);
            s.plate(22, -1, 8, 3, DARK, MINT);
            for x in [7, 12, 17, 23, 26] {
                s.micro(x * Q, 5 * Q, 3, 8, CORAL);
            }
            join(s, (5, 6), (25, 7), RED, CORAL);
            screw(s, 13, 1, MINT);
        }
        3 => {
            // Bent two-joint linkage; off-center fork implies alternate foot.
            tang(s);
            s.plate(6, -2, 13, 5, PLUM, LAV);
            join(s, (10, -2), (15, -8), RED, CORAL);
            join(s, (15, -8), (23, -8), BRONZE, GOLD);
            join(s, (20, 1), (25, 6), BLUE, ICE);
            s.plate(24, 4, 6, 4, GREEN, MINT);
            s.plate(23, -10, 4, 6, DARK, LAV);
            for (x, y) in [(15, -8), (20, 1), (25, 6)] {
                screw(s, x, y, GOLD);
            }
            s.plate(28, -1, 3, 3, STEEL, ICE);
        }
        4 => {
            // Cross-line jaws: unequal top and bottom returns form one caliper.
            tang(s);
            s.plate(5, -3, 16, 6, RED, CORAL);
            join(s, (17, -1), (17, -8), BRONZE, GOLD);
            join(s, (17, -8), (27, -6), BLUE, ICE);
            join(s, (12, 1), (20, 7), BRONZE, GOLD);
            join(s, (20, 7), (29, 6), GREEN, MINT);
            s.plate(26, -8, 4, 6, STEEL, EDGE);
            s.plate(26, 2, 5, 3, DARK, CORAL);
            screw(s, 16, -5, LAV);
            screw(s, 22, 5, ICE);
        }
        5 => {
            // Reservoir and long hold-and-release valve linked to a breathing reed.
            tang(s);
            s.plate(6, -3, 19, 6, BLUE, ICE);
            join(s, (11, -5), (12, 1), GREEN, MINT);
            s.plate(8, -8, 7, 5, GREEN, MINT);
            s.plate(14, 3, 7, 5, PLUM, LAV);
            s.spindle(11, -5, 3, STEEL, GOLD);
            s.spindle(18, 6, 3, BRONZE, CORAL);
            for y in [-5, 4] {
                s.plate(22, y, 7, 3, STEEL, EDGE);
                s.micro(24 * Q, y * Q + 3, 14, 2, ICE);
            }
            s.plate(28, -4, 3, 9, DARK, ICE);
        }
        _ => unreachable!(),
    }
    true
}

#[cfg(test)]
mod tests {
    use crate::gun_texture::{SH, SW, shape};
    use sparkshaft::gun_catalog::TREADWORK_FIRST;
    use std::collections::BTreeSet;

    #[test]
    fn treadwork_all_4x_2x_shapes_differ_and_have_color_depth() {
        for step in [1, 2] {
            let mut models = BTreeSet::new();
            for i in 0..6 {
                let s = shape(TREADWORK_FIRST + i, 0, 0);
                let pixels = (0..SH)
                    .step_by(step)
                    .flat_map(|y| (0..SW).step_by(step).map(move |x| (y * SW + x) as usize))
                    .map(|p| s.0[p])
                    .collect::<Vec<_>>();
                assert!(
                    pixels
                        .iter()
                        .copied()
                        .filter(|x| *x != 0)
                        .collect::<BTreeSet<_>>()
                        .len()
                        >= 12
                );
                assert!(models.insert(pixels.into_iter().map(|x| x != 0).collect::<Vec<_>>()));
            }
        }
    }
}
