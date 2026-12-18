// SPDX-License-Identifier: GPL-3.0-only
//! Native reliefs of the eight Threadwork devices; no geometric HUD symbols
//! stand in for the actual implemented shape of a tool.
use super::{BOLT, EDGE, INK, Q, STEEL, Stamp};
const GOLD: u32 = 0xf1c17c;
const BRASS: u32 = 0x9b7257;
const DARK: u32 = 0x262938;
const ICE: u32 = 0xb4e7dc;
const TEAL: u32 = 0x528983;
const LILAC: u32 = 0xc6aed9;
const VIOLET: u32 = 0x745b87;
const FIRE: u32 = 0xe28a70;

fn rivet(s: &mut Stamp, x: i32, y: i32, c: u32) {
    s.micro(x * Q - 2, y * Q - 2, 5, 5, DARK);
    s.micro(x * Q - 1, y * Q - 1, 2, 2, c);
}
fn grip(s: &mut Stamp, c: u32, a: u32) {
    s.plate(-4, -1, 7, 5, DARK, EDGE);
    s.plate(1, -3, 9, 7, c, a);
    s.line(2, 2, -1, 7, 2, INK);
    s.line(2, 3, 0, 6, 1, c);
    rivet(s, 5, -1, BOLT);
}
fn rod(s: &mut Stamp, a: (i32, i32), b: (i32, i32), c: u32, t: u32) {
    let ((x, y), (u, v)) = (a, b);
    s.line(x, y, u, v, 3, INK);
    s.line(x, y, u, v, 2, c);
    s.line(x, y, u, v, 1, t);
}

pub(super) fn stamp(s: &mut Stamp, id: usize) -> bool {
    if id >= 8 {
        return false;
    }
    s.0.fill(0);
    match id {
        // Two needle guides, alternating stitched clamps and a clear split muzzle.
        0 => {
            grip(s, TEAL, ICE);
            s.plate(8, -3, 9, 6, 0x596a67, ICE);
            rod(s, (12, -2), (18, -6), TEAL, ICE);
            rod(s, (12, 1), (18, 6), TEAL, ICE);
            s.plate(18, -7, 12, 3, 0x56736b, ICE);
            s.plate(18, 5, 12, 3, 0x6b705f, GOLD);
            rod(s, (21, -5), (24, 5), BRASS, GOLD);
            rod(s, (24, -5), (27, 5), TEAL, ICE);
            s.micro(27 * Q, -5 * Q, 10, 3, ICE);
            s.micro(27 * Q, 7 * Q, 10, 3, GOLD);
            rivet(s, 20, -6, ICE);
            rivet(s, 20, 6, GOLD);
        }
        // Side-travelling reel carriage between two transverse ways.
        1 => {
            grip(s, 0x916748, GOLD);
            s.plate(7, -2, 22, 5, 0x5f6468, EDGE);
            s.plate(11, -9, 4, 18, BRASS, GOLD);
            s.plate(20, -8, 4, 15, BRASS, GOLD);
            s.spindle(17, 1, 6, 0x84765c, ICE);
            s.plate(23, -3, 5, 7, STEEL, EDGE);
            for y in [-6, 3, 7] {
                s.micro(12 * Q, y * Q, 8, 2, GOLD);
            }
            rivet(s, 22, -6, ICE);
        }
        // Opposed cutting heads and a diagonal moving cutter linkage.
        2 => {
            grip(s, 0x784b60, LILAC);
            s.plate(8, -3, 8, 7, 0x6b5068, LILAC);
            rod(s, (10, -7), (23, 6), VIOLET, LILAC);
            rod(s, (10, 7), (23, -6), BRASS, GOLD);
            s.disc(17, 0, 4, 0x5b484f);
            s.plate(22, -7, 7, 4, BRASS, FIRE);
            s.plate(22, 5, 7, 4, VIOLET, LILAC);
            rod(s, (26, -4), (29, -1), BRASS, FIRE);
            rod(s, (26, 6), (29, 2), VIOLET, LILAC);
            rivet(s, 17, 0, GOLD);
        }
        // Three angular copper steps, deliberately readable as an orthogonal route.
        3 => {
            grip(s, 0x626981, ICE);
            s.plate(8, -2, 6, 5, 0x605d7f, LILAC);
            s.plate(12, -5, 7, 6, STEEL, EDGE);
            s.plate(17, -8, 6, 7, VIOLET, LILAC);
            s.plate(22, -5, 7, 6, TEAL, ICE);
            for (x, y) in [(13, -4), (18, -7), (24, -4)] {
                s.box_at(x, y, 3, 1, ICE);
                rivet(s, x + 1, y + 3, LILAC);
            }
            s.plate(24, 1, 5, 5, 0x4c6969, ICE);
            s.micro(25 * Q, 2 * Q, 11, 2, GOLD);
        }
        // Open returning hoop, one narrow line and a visible rearward guide.
        4 => {
            grip(s, 0x604c66, LILAC);
            s.plate(8, -2, 21, 5, 0x574965, LILAC);
            s.disc(16, -3, 8, INK);
            s.disc(16, -3, 7, VIOLET);
            s.disc(16, -3, 5, 0);
            rod(s, (13, 3), (17, 1), 0x775770, LILAC);
            rod(s, (17, -8), (9, -5), BRASS, GOLD);
            s.plate(24, -3, 5, 6, BRASS, GOLD);
            s.box_at(26, -1, 3, 2, 0x4f4a55);
            rivet(s, 13, -8, GOLD);
            rivet(s, 24, 0, LILAC);
        }
        // Both outlets face sideways, then turn on visible external elbows.
        5 => {
            grip(s, 0x4b6871, ICE);
            s.plate(7, -4, 13, 8, 0x586f75, ICE);
            s.plate(15, -9, 4, 18, STEEL, EDGE);
            s.plate(18, -9, 5, 4, 0x7e6256, GOLD);
            s.plate(18, 6, 5, 4, TEAL, ICE);
            rod(s, (22, -8), (26, -4), BRASS, GOLD);
            rod(s, (22, 7), (26, 3), TEAL, ICE);
            s.plate(26, -5, 4, 3, BRASS, GOLD);
            s.plate(26, 3, 4, 3, TEAL, ICE);
            rivet(s, 17, -6, ICE);
            rivet(s, 17, 6, GOLD);
        }
        // Open hooked claw, lower tether-eye mount, and inward release lip.
        6 => {
            grip(s, 0x746448, GOLD);
            s.plate(8, -3, 14, 6, BRASS, GOLD);
            rod(s, (20, -1), (26, -7), BRASS, GOLD);
            rod(s, (26, -7), (29, -4), BRASS, GOLD);
            rod(s, (29, -4), (26, 2), 0x8c6255, FIRE);
            s.spindle(16, 4, 5, TEAL, ICE);
            s.disc(16, 4, 2, DARK);
            s.plate(23, 2, 4, 4, STEEL, EDGE);
            rivet(s, 22, 0, GOLD);
        }
        // Asymmetric lateral teeth on an exposed axle, not a solid plate.
        7 => {
            grip(s, 0x496975, ICE);
            s.plate(8, -2, 19, 6, 0x5c737e, ICE);
            s.plate(18, -7, 4, 16, STEEL, EDGE);
            for (y, x) in [(-8, 22), (-4, 25), (0, 23), (4, 27), (8, 25)] {
                s.plate(20, y, x - 18, 2, TEAL, ICE);
                s.micro((x - 1) * Q, y * Q, 7, 2, GOLD);
            }
            rivet(s, 19, 0, GOLD);
            rivet(s, 24, -3, ICE);
        }
        _ => unreachable!(),
    }
    true
}

#[cfg(test)]
mod tests {
    use super::super::{SH, SW};
    use super::*;
    use std::collections::HashSet;
    #[test]
    fn distinct_original_readable_colors_and_masks_in_both_densities() {
        for stride in [1, 2] {
            let mut masks = HashSet::new();
            for u in 0..8 {
                let mut s = Stamp([0; (SW * SH) as usize]);
                assert!(stamp(&mut s, u));
                let samples = (0..SH as usize)
                    .step_by(stride)
                    .flat_map(|y| {
                        (0..SW as usize)
                            .step_by(stride)
                            .map(move |x| y * SW as usize + x)
                    })
                    .map(|i| s.0[i])
                    .collect::<Vec<_>>();
                assert!(
                    samples
                        .iter()
                        .copied()
                        .filter(|&p| p != 0)
                        .collect::<HashSet<_>>()
                        .len()
                        >= 12
                );
                assert!(
                    masks.insert(samples.iter().map(|&p| p != 0).collect::<Vec<_>>()),
                    "duplicate shape {u}"
                );
            }
        }
    }
}
