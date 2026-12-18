// SPDX-License-Identifier: GPL-3.0-only
//! Original silhouettes carry visible intent/geometry hints before a shot.
use super::{BOLT, EDGE, INK, Q, STEEL, Stamp};
const STEAM: u32 = 0x4f8c85;
const ICE: u32 = 0xa7e1d1;
const HEAT: u32 = 0xd77b62;
const BRASS: u32 = 0xab794d;
const GOLD: u32 = 0xecbf7c;
const GLASS: u32 = 0x517cac;
const LILAC: u32 = 0xc5a9dd;
const DARK: u32 = 0x242a37;

fn rivet(s: &mut Stamp, x: i32, y: i32, c: u32) {
    s.micro(x * Q - 2, y * Q - 2, 5, 5, DARK);
    s.micro(x * Q - 1, y * Q - 1, 2, 2, c);
}
fn grip(s: &mut Stamp, c: u32, edge: u32) {
    s.plate(-4, 0, 7, 4, DARK, EDGE);
    s.plate(1, -3, 9, 7, c, edge);
    s.line(2, 2, 0, 7, 2, INK);
    s.line(2, 3, 0, 6, 1, c);
    rivet(s, 5, -1, BOLT);
}
fn join(s: &mut Stamp, a: (i32, i32), b: (i32, i32), face: u32, lead: u32) {
    let ((x, y), (u, v)) = (a, b);
    s.line(x, y, u, v, 3, INK);
    s.line(x, y, u, v, 2, face);
    s.line(x, y, u, v, 1, lead);
}

pub(super) fn stamp(s: &mut Stamp, id: usize) -> bool {
    if id >= 8 {
        return false;
    }
    s.0.fill(0);
    match id {
        // The wedge and compressing spring say "meet a lunge", not chase it.
        0 => {
            grip(s, 0x775941, GOLD);
            s.plate(8, -3, 13, 7, BRASS, GOLD);
            for x in [11, 14, 17] {
                s.plate(x, -5, 2, 10, STEEL, EDGE);
            }
            join(s, (20, -7), (29, -2), BRASS, GOLD);
            join(s, (20, 6), (29, 0), BRASS, HEAT);
            s.plate(23, -3, 6, 8, 0x865f4b, GOLD);
            s.box_at(28, -1, 2, 3, HEAT);
            rivet(s, 25, 1, BOLT);
        }
        // Two rearward-chevrons mounted on a pendulous sight.
        1 => {
            grip(s, 0x655477, LILAC);
            s.plate(8, -1, 21, 4, 0x625b76, LILAC);
            s.plate(11, -6, 4, 9, STEEL, EDGE);
            join(s, (12, 2), (8, 8), 0x866583, LILAC);
            join(s, (8, 8), (13, 8), 0x866583, LILAC);
            join(s, (23, -2), (17, -8), GLASS, LILAC);
            join(s, (17, -8), (24, -8), GLASS, ICE);
            s.plate(26, -2, 4, 4, DARK, LILAC);
            rivet(s, 12, -3, ICE);
        }
        // An opposed gate with a narrow slot between two actual doors.
        2 => {
            grip(s, 0x49665d, ICE);
            s.plate(8, -2, 13, 5, STEAM, ICE);
            s.line(18, -1, 21, -6, 1, 0x536c63);
            s.line(18, 2, 21, 6, 1, 0x536c63);
            s.plate(20, -9, 4, 6, 0x63806a, ICE);
            s.plate(20, 4, 4, 6, 0x63806a, ICE);
            join(s, (21, -6), (27, -3), STEAM, ICE);
            join(s, (21, 7), (27, 3), STEAM, ICE);
            s.plate(27, -3, 3, 2, BRASS, GOLD);
            s.plate(27, 3, 3, 2, BRASS, GOLD);
            s.micro(17 * Q, -2 * Q, 2, 16, BOLT);
            rivet(s, 22, -7, ICE);
            rivet(s, 22, 6, ICE);
        }
        // A true trigger is low; its false/off-axis striker tilts upward.
        3 => {
            grip(s, 0x7d5261, HEAT);
            s.plate(8, 1, 21, 5, 0x735869, LILAC);
            join(s, (10, -4), (20, -9), 0x977162, HEAT);
            s.plate(20, -9, 7, 3, 0x725364, LILAC);
            s.plate(14, -2, 4, 7, STEEL, EDGE);
            s.box_at(23, 2, 5, 2, DARK);
            s.micro(26 * Q, 3 * Q, 8, 2, GOLD);
            rivet(s, 16, 1, HEAT);
            rivet(s, 25, -8, LILAC);
        }
        // Open woven net frame, not a copied circular muzzle badge.
        4 => {
            grip(s, 0x497477, ICE);
            s.plate(8, -2, 10, 5, STEAM, ICE);
            join(s, (16, 0), (21, -7), STEAM, ICE);
            join(s, (16, 0), (21, 7), STEAM, ICE);
            s.plate(20, -8, 10, 2, STEEL, EDGE);
            s.plate(20, 7, 10, 2, STEEL, EDGE);
            for x in [21, 24, 27] {
                s.line(x, -6, x, 7, 1, 0x77ae98);
            }
            for y in [-4, 0, 4] {
                s.micro(21 * Q, y * Q, 27, 2, GOLD);
            }
            rivet(s, 18, 0, ICE);
        }
        // Semi-open reel recovers a route once, with an exposed tapered thread.
        5 => {
            grip(s, 0x4f626c, ICE);
            s.plate(8, -2, 18, 5, 0x506665, ICE);
            s.spindle(14, -3, 7, BRASS, GOLD);
            s.disc(14, -3, 3, DARK);
            s.micro(13 * Q, -3 * Q, 10, 3, STEAM);
            join(s, (19, -4), (24, 0), STEAM, ICE);
            join(s, (24, 0), (29, 4), STEAM, ICE);
            s.plate(28, 2, 2, 4, STEEL, EDGE);
            rivet(s, 23, 0, GOLD);
        }
        // One visible winding ratchet and one idle fork in a shared yoke.
        6 => {
            grip(s, 0x6c5752, GOLD);
            s.plate(8, -3, 12, 7, 0x826353, GOLD);
            s.line(17, -1, 19, -7, 1, 0x7b6258);
            s.line(18, 0, 18, 6, 1, 0x5a6d77);
            s.plate(17, -8, 10, 3, BRASS, GOLD);
            for x in [18, 21, 24] {
                s.plate(x, -5, 2, 2, 0x986756, HEAT);
            }
            s.plate(15, 5, 14, 3, 0x546575, ICE);
            for x in [18, 25] {
                s.line(x, 6, x + 2, 4, 1, ICE);
            }
            s.plate(26, -2, 3, 4, DARK, BOLT);
            rivet(s, 13, 0, GOLD);
        }
        // Long open whistle profile with a clearly unarmed, separate mouthpiece.
        7 => {
            grip(s, 0x4d6472, ICE);
            s.plate(8, -2, 17, 4, 0x648294, ICE);
            s.line(14, -2, 14, -5, 1, STEAM);
            s.line(17, -2, 17, -5, 1, STEAM);
            s.plate(12, -6, 7, 3, 0x78909c, ICE);
            s.box_at(14, -5, 3, 2, DARK);
            join(s, (23, -1), (29, -5), STEAM, ICE);
            join(s, (23, 1), (29, 5), STEAM, ICE);
            s.plate(27, -6, 3, 2, STEAM, ICE);
            s.plate(27, 5, 3, 2, STEAM, ICE);
            rivet(s, 20, 0, ICE);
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
    fn all_eight_signal_shapes_have_native_and_half_resolution_materials() {
        for stride in [1, 2] {
            let mut silhouettes = HashSet::new();
            for id in 0..8 {
                let mut s = Stamp([0; (SW * SH) as usize]);
                assert!(stamp(&mut s, id));
                let pixels = (0..SH as usize)
                    .step_by(stride)
                    .flat_map(|y| {
                        (0..SW as usize)
                            .step_by(stride)
                            .map(move |x| y * SW as usize + x)
                    })
                    .map(|i| s.0[i])
                    .collect::<Vec<_>>();
                assert!(
                    pixels
                        .iter()
                        .copied()
                        .filter(|&c| c != 0)
                        .collect::<HashSet<_>>()
                        .len()
                        >= 12
                );
                assert!(silhouettes.insert(pixels.iter().map(|&c| c != 0).collect::<Vec<_>>()));
            }
        }
    }
}
