// SPDX-License-Identifier: GPL-3.0-only
//! Original native silhouettes for the Clearance instruments.
use super::{BOLT, EDGE, INK, Q, STEEL, Stamp};
const JADE: u32 = 0x4d9581;
const MINT: u32 = 0xb1e8ce;
const BRASS: u32 = 0xaa7850;
const GOLD: u32 = 0xf2bf80;
const ROSE: u32 = 0xcf7d74;
const INDIGO: u32 = 0x635479;
const LILAC: u32 = 0xb79dd5;
const DARK: u32 = 0x242a37;

fn grip(s: &mut Stamp, c: u32, a: u32) {
    s.plate(-4, -1, 7, 5, DARK, EDGE);
    s.plate(1, -3, 10, 7, c, a);
    s.line(2, 2, 0, 7, 2, INK);
    s.line(2, 3, 0, 6, 1, c);
    pin(s, 4, -1, BOLT);
}
fn pin(s: &mut Stamp, x: i32, y: i32, c: u32) {
    s.micro(x * Q - 2, y * Q - 2, 5, 5, DARK);
    s.micro(x * Q - 1, y * Q - 1, 2, 2, c);
}
fn arm(s: &mut Stamp, a: (i32, i32), b: (i32, i32), c: u32, h: u32) {
    let ((x, y), (u, v)) = (a, b);
    s.line(x, y, u, v, 3, INK);
    s.line(x, y, u, v, 2, c);
    s.line(x, y, u, v, 1, h);
}
pub(super) fn stamp(s: &mut Stamp, i: usize) -> bool {
    if i >= 6 {
        return false;
    }
    s.0.fill(0);
    match i {
        // A single embossed name card feeding into a one-pass punch.
        0 => {
            grip(s, INDIGO, LILAC);
            s.plate(10, -2, 18, 4, 0x64617b, LILAC);
            s.plate(12, -9, 10, 8, 0x7d654c, GOLD);
            s.box_at(14, -7, 6, 4, 0x54433e);
            for y in [-7, -5] {
                s.micro(15 * Q, y * Q, 16, 2, MINT);
            }
            s.plate(22, -3, 7, 6, STEEL, EDGE);
            s.box_at(26, -1, 3, 2, DARK);
            s.plate(15, 3, 5, 5, 0x785976, LILAC);
            pin(s, 17, -8, GOLD);
            pin(s, 24, 0, MINT);
        }
        // A crescent cradle with a stamped outer radius and a sideways tool shoe.
        1 => {
            grip(s, JADE, MINT);
            s.plate(8, -2, 11, 5, 0x578777, MINT);
            arm(s, (14, 1), (18, 6), BRASS, GOLD);
            arm(s, (18, 6), (24, 7), BRASS, GOLD);
            arm(s, (24, 7), (28, 3), JADE, MINT);
            arm(s, (28, 3), (28, -3), JADE, MINT);
            s.plate(24, -6, 5, 4, 0x635d71, LILAC);
            s.box_at(27, -5, 3, 2, MINT);
            s.box_at(19, -2, 4, 4, 0x506d72);
            pin(s, 23, 6, GOLD);
            pin(s, 28, 3, MINT);
        }
        // Wide lateral moving shoe on a heavy actual press guide.
        2 => {
            grip(s, 0x775752, GOLD);
            s.plate(9, -3, 15, 7, BRASS, GOLD);
            s.plate(13, -5, 4, 10, STEEL, EDGE);
            s.plate(17, -6, 7, 12, 0x705d63, ROSE);
            s.plate(22, 4, 7, 6, 0x85544f, ROSE);
            s.plate(26, -3, 4, 7, STEEL, EDGE);
            s.line(18, 2, 22, 7, 1, GOLD);
            s.micro(26 * Q, 7 * Q, 10, 2, MINT);
            pin(s, 19, 1, GOLD);
            pin(s, 24, 7, ROSE);
        }
        // Sturdy face shield, outward cutaway goes around a protected body.
        3 => {
            grip(s, 0x5d626d, MINT);
            s.plate(8, -2, 15, 5, 0x506b76, MINT);
            s.plate(20, -7, 8, 13, 0x536875, EDGE);
            s.plate(22, -8, 5, 15, STEEL, EDGE);
            arm(s, (19, -4), (24, -9), JADE, MINT);
            arm(s, (24, -9), (29, -7), JADE, MINT);
            s.box_at(24, 2, 2, 4, DARK);
            s.box_at(27, -4, 3, 5, 0x43535e);
            pin(s, 24, -6, MINT);
            pin(s, 24, 1, GOLD);
        }
        // A compact orthogonal marking blade with a physically open seam.
        4 => {
            grip(s, 0x795a51, GOLD);
            s.plate(8, -2, 14, 5, 0x6c5765, LILAC);
            s.plate(19, -8, 4, 17, BRASS, GOLD);
            s.plate(21, -8, 7, 3, INDIGO, LILAC);
            s.plate(21, 7, 7, 3, INDIGO, LILAC);
            s.box_at(25, -1, 4, 2, DARK);
            s.micro(20 * Q, -5 * Q, 2, 26, MINT);
            s.micro(22 * Q, 2 * Q, 10, 2, ROSE);
            pin(s, 20, -7, GOLD);
            pin(s, 20, 7, GOLD);
        }
        // Back-triggering dog lever sits behind the long forward barrel.
        5 => {
            grip(s, 0x725d4f, GOLD);
            s.plate(9, -2, 20, 5, 0x4b7774, MINT);
            s.plate(11, -5, 6, 5, STEEL, EDGE);
            arm(s, (13, -5), (7, -8), BRASS, GOLD);
            arm(s, (7, -8), (3, -6), BRASS, GOLD);
            s.plate(1, -8, 4, 5, 0x8e695c, ROSE);
            s.spindle(15, 1, 4, 0x626e6d, MINT);
            s.plate(23, -3, 6, 6, 0x476762, MINT);
            s.box_at(26, -1, 3, 2, DARK);
            pin(s, 4, -6, ROSE);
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
    fn native_and_half_density_have_six_exactly_different_clearance_silhouettes() {
        for stride in [1, 2] {
            let mut variants = HashSet::new();
            for id in 0..6 {
                let mut s = Stamp([0; (SW * SH) as usize]);
                assert!(stamp(&mut s, id));
                let data = (0..SH as usize)
                    .step_by(stride)
                    .flat_map(|y| {
                        (0..SW as usize)
                            .step_by(stride)
                            .map(move |x| y * SW as usize + x)
                    })
                    .map(|i| s.0[i])
                    .collect::<Vec<_>>();
                assert!(
                    data.iter()
                        .copied()
                        .filter(|&c| c != 0)
                        .collect::<HashSet<_>>()
                        .len()
                        >= 12
                );
                assert!(variants.insert(data.iter().map(|&c| c != 0).collect::<Vec<_>>()));
            }
        }
    }
}
