// SPDX-License-Identifier: GPL-3.0-only
//! Eight original auxiliary ranged mechanisms. Indices are relative to the
//! owning range; art never decides catalogue IDs, physics or unlock state.
use super::{BOLT, EDGE, INK, Q, STEEL, Stamp};

const BRASS: u32 = 0xa2734e;
const GOLD: u32 = 0xf4cb84;
const TEAL: u32 = 0x387c7d;
const ICE: u32 = 0xb0ebdb;
const BAKELITE: u32 = 0x663e48;
const CORAL: u32 = 0xf39b7c;
const LILAC: u32 = 0xc5aed5;
const PORCELAIN: u32 = 0x92a3b5;
const DARK: u32 = 0x222637;

fn stock(s: &mut Stamp, color: u32) {
    s.plate(-4, 0, 6, 5, DARK, PORCELAIN);
    s.plate(0, -3, 9, 7, color, EDGE);
    s.line(2, 2, -1, 7, 2, INK);
    s.line(2, 3, 0, 6, 1, color);
    s.micro(5, 3, 4, 2, BOLT);
}
fn pin(s: &mut Stamp, x: i32, y: i32, light: u32) {
    s.micro(x * Q - 2, y * Q - 2, 5, 5, DARK);
    s.micro(x * Q - 1, y * Q - 1, 2, 2, light);
}
fn tag(s: &mut Stamp, x: i32, y: i32, hue: u32, rise: u32) {
    s.plate(x, y, 5, 5, hue, EDGE);
    s.box_at(x + 1, y + 1, 3, 2, DARK);
    s.micro((x + 2) * Q, (y + 1) * Q, 3, 4, rise);
}

/// Writes a complete native stamp. False means relative index is outside this
/// wave; the destination is not touched. Shared relic sockets are applied by
/// the caller after this artwork, exactly as for all existing mechanisms.
pub(super) fn stamp(s: &mut Stamp, relative: usize) -> bool {
    match relative {
        // Two mechanical counters: one tongue up, one tongue still home.
        0 => {
            stock(s, BRASS);
            s.plate(6, -3, 15, 7, STEEL, EDGE);
            s.plate(19, -2, 10, 4, 0x8c795e, GOLD);
            s.plate(7, -9, 7, 8, 0x806144, GOLD);
            s.plate(16, -9, 7, 8, 0x806144, GOLD);
            s.box_at(9, -7, 3, 3, DARK);
            s.box_at(18, -7, 3, 3, DARK);
            s.micro(9 * Q, -6 * Q, 5, 3, ICE);
            s.micro(18 * Q, -7 * Q, 8, 7, GOLD);
            s.line(12, 3, 21, 3, 1, TEAL);
            pin(s, 8, 1, GOLD);
            pin(s, 17, 1, GOLD);
        }
        // Needle gauge on a raised bleed pipe; inlet is larger than the exit.
        1 => {
            stock(s, TEAL);
            s.plate(8, -3, 18, 7, 0x366063, ICE);
            s.line(8, -2, 13, -8, 2, BRASS);
            s.disc(14, -6, 5, INK);
            s.disc(14, -6, 4, 0x819a96);
            s.disc(14, -6, 3, 0x243d48);
            s.line(14, -6, 16, -8, 1, GOLD);
            s.micro(13 * Q, -8 * Q, 4, 2, ICE);
            s.plate(25, -5, 4, 11, 0x604d53, CORAL);
            s.box_at(26, -1, 3, 2, DARK);
            s.line(20, 2, 24, 6, 1, BRASS);
            pin(s, 19, 0, ICE);
        }
        // Clear lower comb: a wide lateral brush rather than a second barrel.
        2 => {
            stock(s, 0x4e6557);
            s.plate(7, -1, 21, 4, 0x66755c, ICE);
            s.line(8, -1, 21, 4, 2, INK);
            s.line(8, 0, 21, 4, 1, TEAL);
            s.plate(9, 4, 17, 3, 0x696145, GOLD);
            for x in [10, 13, 16, 19, 22, 25] {
                s.line(x, 6, x + 1, 9, 1, BRASS);
                s.micro((x + 1) * Q, 9 * Q, 3, 2, GOLD);
            }
            s.plate(25, -2, 4, 4, TEAL, ICE);
            pin(s, 7, 0, ICE);
        }
        // Swap rails: parallel through-slots remain separated at the muzzle.
        3 => {
            stock(s, 0x63567b);
            s.plate(5, -3, 11, 6, 0x5a5671, LILAC);
            s.line(8, -1, 12, -7, 2, INK);
            s.line(8, 1, 12, 6, 2, INK);
            s.plate(12, -8, 17, 4, TEAL, ICE);
            s.plate(12, 5, 17, 4, 0x996c50, GOLD);
            for x in [14, 19, 24] {
                s.micro(x * Q, -7 * Q, 2, 5, ICE);
                s.micro(x * Q, 6 * Q, 2, 5, GOLD);
            }
            s.box_at(27, -8, 2, 4, INK);
            s.box_at(27, 5, 2, 4, INK);
            s.line(12, -5, 15, 5, 1, LILAC);
            s.line(15, -5, 12, 5, 1, TEAL);
            pin(s, 9, 0, LILAC);
        }
        // Long, unbroken shaft plus closely spaced grain-mill barrel bands.
        4 => {
            stock(s, 0x855b42);
            s.plate(5, -3, 23, 5, 0x6d5650, GOLD);
            s.plate(5, -4, 6, 8, BRASS, GOLD);
            s.plate(12, -4, 16, 6, 0x575b61, EDGE);
            for x in [14, 17, 20, 23, 26] {
                s.plate(x, -5, 2, 8, 0x826744, GOLD);
                s.micro(x * Q + 1, -3 * Q, 2, 10, DARK);
            }
            s.plate(28, -3, 2, 4, DARK, EDGE);
            s.box_at(9, 2, 4, 3, BAKELITE);
            s.micro(11 * Q, 2 * Q, 7, 2, CORAL);
            pin(s, 7, -1, GOLD);
        }
        // Closed waiting chamber, opposed shutter flaps, small red countdown.
        5 => {
            stock(s, BAKELITE);
            s.plate(5, -4, 10, 9, 0x77505a, CORAL);
            s.disc(19, 0, 8, INK);
            s.disc(19, 0, 7, 0x785461);
            s.disc(19, 0, 5, 0x392d3c);
            s.plate(15, -3, 8, 3, 0x8b6072, LILAC);
            s.plate(15, 1, 8, 3, 0x69444d, CORAL);
            s.micro(18 * Q, -1 * Q, 9, 3, CORAL);
            s.plate(26, -4, 3, 8, STEEL, EDGE);
            pin(s, 12, 0, CORAL);
            pin(s, 19, -6, LILAC);
        }
        // An X of two different stamped metal guides, with a fork on both ends.
        6 => {
            stock(s, 0x3d6c6b);
            s.plate(7, -3, 9, 7, 0x4d626c, ICE);
            s.line(11, -8, 27, 6, 3, INK);
            s.line(11, -7, 27, 6, 2, TEAL);
            s.line(11, -7, 27, 6, 1, ICE);
            s.line(12, 7, 27, -8, 3, INK);
            s.line(12, 7, 27, -8, 2, BRASS);
            s.line(12, 7, 27, -8, 1, GOLD);
            for (x, y, c) in [(12, -8, ICE), (12, 6, GOLD), (26, -8, GOLD), (27, 6, ICE)] {
                s.plate(x, y, 3, 3, DARK, c);
            }
            s.disc(19, 0, 3, 0x8c775c);
            pin(s, 19, 0, GOLD);
        }
        // Rearward bell collects the last hit; the forward barrel stays narrow.
        7 => {
            stock(s, 0x674b6e);
            s.plate(7, -2, 21, 5, 0x554b70, LILAC);
            s.line(17, -3, 10, -7, 3, INK);
            s.line(17, -3, 9, -8, 2, 0x8b6675);
            s.line(17, 3, 9, 6, 2, 0x84607c);
            s.plate(7, -9, 4, 17, BAKELITE, LILAC);
            s.box_at(8, -6, 1, 11, DARK);
            s.line(11, -6, 14, -3, 1, CORAL);
            s.line(11, 5, 14, 3, 1, ICE);
            s.plate(20, -3, 3, 7, 0x545d74, EDGE);
            s.plate(26, -2, 3, 5, BRASS, GOLD);
            tag(s, 14, 4, 0x625974, LILAC);
        }
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use super::super::{SH, SW};
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn aux_wave_has_eight_material_and_shape_distinctions_at_native_and_half_size() {
        for step in [1, 2] {
            let mut masks = HashSet::new();
            for id in 0..8 {
                let mut s = Stamp([0; (SW * SH) as usize]);
                assert!(stamp(&mut s, id));
                let sampled = (0..SH as usize)
                    .step_by(step)
                    .flat_map(|y| {
                        (0..SW as usize)
                            .step_by(step)
                            .map(move |x| y * SW as usize + x)
                    })
                    .map(|p| s.0[p])
                    .collect::<Vec<_>>();
                let colors = sampled
                    .iter()
                    .copied()
                    .filter(|&p| p != 0)
                    .collect::<HashSet<_>>();
                assert!(
                    colors.len() >= 12,
                    "material relief lost in artwork {id} at step {step}"
                );
                let mask = sampled.iter().map(|&p| p != 0).collect::<Vec<_>>();
                assert!(
                    masks.insert(mask),
                    "same silhouette for profile {id} at step {step}"
                );
            }
        }
        let mut invalid = Stamp([0; (SW * SH) as usize]);
        assert!(!stamp(&mut invalid, 8));
        assert!(invalid.0.iter().all(|&v| v == 0));
    }
}
