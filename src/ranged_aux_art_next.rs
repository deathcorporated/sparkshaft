// SPDX-License-Identifier: GPL-3.0-only
//! The next eight independent auxiliary devices, indexed from their own wave.
//! Authored directly in Stamp's native quarter-pixel coordinate system.
use super::{BOLT, EDGE, INK, Q, STEEL, Stamp};

const MORTAR: u32 = 0xb18871;
const BRICK: u32 = 0xa96251;
const BRASS: u32 = 0xad7c55;
const WARM: u32 = 0xf2b77b;
const TEAL: u32 = 0x52908c;
const ICE: u32 = 0xb5f0d8;
const GLASS: u32 = 0x64a4ae;
const RUBY: u32 = 0xdd897c;
const LILAC: u32 = 0xdababf;
const DARK: u32 = 0x252a39;

fn grip(s: &mut Stamp, face: u32, edge: u32) {
    s.plate(-4, 0, 7, 4, DARK, EDGE);
    s.plate(1, -3, 8, 7, face, edge);
    s.line(2, 2, -1, 7, 2, INK);
    s.line(2, 3, 0, 6, 1, face);
    rivet(s, 2, 0, BOLT);
}
fn rivet(s: &mut Stamp, x: i32, y: i32, gleam: u32) {
    s.micro(x * Q - 2, y * Q - 2, 5, 5, DARK);
    s.micro(x * Q - 1, y * Q - 1, 2, 2, gleam);
}
fn seam(s: &mut Stamp, x: i32, y: i32, u: i32, v: i32, c: u32) {
    s.line(x, y, u, v, 2, INK);
    s.line(x, y, u, v, 1, c);
}

/// Write a complete stamp for sub-wave relative index 0..7. All other inputs
/// leave the stamp untouched; no model, ballistic or numeric ID metadata changed.
pub(super) fn stamp(s: &mut Stamp, relative: usize) -> bool {
    match relative {
        // Кирпичная нить: two hooked seam rollers clasp staggered brick shoes.
        0 => {
            grip(s, 0x82554c, WARM);
            s.plate(7, -2, 10, 6, 0x76534f, MORTAR);
            s.plate(12, -7, 8, 4, BRICK, MORTAR);
            s.plate(20, -5, 8, 4, BRICK, MORTAR);
            s.plate(16, 4, 8, 4, BRICK, MORTAR);
            s.plate(24, 6, 5, 3, BRICK, MORTAR);
            seam(s, 15, -6, 19, 0, ICE);
            seam(s, 25, 7, 26, 0, ICE);
            s.box_at(19, -1, 3, 2, TEAL);
            s.box_at(25, -1, 4, 2, STEEL);
            s.micro(17 * Q, -6 * Q, 2, 8, INK);
            s.micro(23 * Q, -4 * Q, 3, 7, INK);
            s.micro(20 * Q, 5 * Q, 3, 7, INK);
            rivet(s, 14, -4, WARM);
        }
        // Короткий ремень: running coil with a visible brake band and clasp.
        1 => {
            grip(s, 0x4d555d, WARM);
            s.plate(7, -2, 22, 5, 0x4b5d63, EDGE);
            s.spindle(15, -1, 7, 0x8a6753, 0x588f82);
            seam(s, 9, -7, 21, -7, RUBY);
            seam(s, 21, -7, 25, 0, RUBY);
            seam(s, 25, 0, 25, 5, RUBY);
            s.plate(23, 4, 5, 3, 0x85664e, WARM);
            s.box_at(27, -2, 3, 4, BRASS);
            for x in [10, 13, 16, 19] {
                s.micro(x * Q, -8 * Q + 2, 4, 2, WARM);
            }
            rivet(s, 26, 5, WARM);
        }
        // Отбойник обвала: flared stone shield and an actual stepped fracture.
        2 => {
            grip(s, 0x5d6159, ICE);
            s.plate(7, -2, 12, 6, 0x63736b, ICE);
            s.line(16, -1, 24, -8, 4, INK);
            s.line(16, -1, 24, 5, 4, INK);
            s.line(16, -1, 24, -8, 3, 0x62736b);
            s.line(16, -1, 24, 5, 3, 0x62736b);
            s.plate(25, -9, 4, 7, 0x746e61, WARM);
            s.plate(25, 3, 4, 7, 0x746e61, WARM);
            s.plate(22, -4, 4, 4, 0x82715c, WARM);
            s.plate(23, 0, 5, 3, 0x82715c, WARM);
            seam(s, 27, -5, 24, -1, ICE);
            seam(s, 24, -1, 28, 1, ICE);
            seam(s, 28, 1, 26, 6, RUBY);
            rivet(s, 20, -3, WARM);
            rivet(s, 20, 4, WARM);
        }
        // Тихое клеймо: a short pad and broad ink platen instead of a barrel.
        3 => {
            grip(s, 0x744c57, LILAC);
            s.plate(8, -3, 14, 5, 0x735460, LILAC);
            s.plate(11, -9, 11, 4, 0x80545e, LILAC);
            s.plate(16, -6, 4, 11, STEEL, EDGE);
            s.plate(10, 4, 15, 4, 0x986150, WARM);
            s.plate(9, 8, 18, 2, 0x724653, LILAC);
            s.box_at(23, -2, 4, 4, 0x5c5265);
            s.micro(14 * Q, 5 * Q, 9, 3, RUBY);
            s.micro(17 * Q, 5 * Q + 2, 12, 2, LILAC);
            rivet(s, 17, -7, LILAC);
            rivet(s, 23, 5, WARM);
        }
        // Тонкое стекло: one clear prism aperture; the backing is not doubled.
        4 => {
            grip(s, 0x3d6c76, ICE);
            s.plate(8, -2, 10, 4, 0x4b687b, ICE);
            seam(s, 13, 0, 20, -8, GLASS);
            seam(s, 20, -8, 27, 0, ICE);
            seam(s, 27, 0, 20, 8, GLASS);
            seam(s, 20, 8, 13, 0, TEAL);
            seam(s, 18, -3, 22, 2, 0x81b3c0);
            s.plate(25, -2, 5, 4, 0x5e7b88, ICE);
            s.micro(19 * Q, -4 * Q, 2, 7, ICE);
            rivet(s, 20, -8, ICE);
        }
        // Двойной подхват: staggered paired feed paths, one narrow joining exit.
        5 => {
            grip(s, 0x655273, LILAC);
            s.plate(7, -3, 7, 7, 0x615b78, LILAC);
            s.plate(8, -8, 11, 3, 0x6a6282, LILAC);
            s.plate(13, 5, 11, 3, TEAL, ICE);
            seam(s, 18, -7, 24, -2, LILAC);
            seam(s, 23, 6, 25, 1, ICE);
            s.plate(24, -3, 6, 6, 0x56616f, WARM);
            s.box_at(27, -1, 3, 2, INK);
            for x in [10, 14] {
                s.micro(x * Q, -7 * Q, 4, 3, LILAC);
            }
            for x in [15, 20] {
                s.micro(x * Q, 6 * Q, 6, 3, ICE);
            }
            rivet(s, 25, 1, WARM);
        }
        // Корона отдачи: a backward-faced guard and open, outward pointer arc.
        6 => {
            grip(s, 0x794e55, RUBY);
            s.plate(7, -3, 11, 6, 0x775a69, LILAC);
            s.plate(17, 0, 12, 4, 0x855d62, WARM);
            s.plate(12, -8, 4, 11, 0x98665b, WARM);
            s.plate(16, -5, 4, 7, 0x805767, RUBY);
            s.plate(21, -8, 4, 9, 0x98665b, WARM);
            seam(s, 11, -6, 7, -9, RUBY);
            seam(s, 7, -9, 6, -6, WARM);
            seam(s, 17, 3, 20, 7, LILAC);
            seam(s, 20, 7, 26, 6, RUBY);
            s.plate(28, -1, 2, 6, 0x675a74, LILAC);
            rivet(s, 13, -5, WARM);
            rivet(s, 22, -5, WARM);
        }
        // Фитильная коробка: empty cartridge wells and a perpendicular outlet.
        7 => {
            grip(s, 0x705747, WARM);
            s.plate(7, -5, 17, 10, 0x6e605d, WARM);
            for x in [10, 15, 20] {
                s.plate(x, -7, 4, 5, STEEL, EDGE);
                s.box_at(x + 1, -6, 2, 3, DARK);
                s.micro((x + 1) * Q, -5 * Q, 3, 2, 0x806750);
                rivet(s, x + 2, 0, WARM);
            }
            s.plate(22, 0, 5, 9, 0x736054, WARM);
            s.plate(26, 6, 4, 3, 0x837163, LILAC);
            s.box_at(28, 7, 2, 1, DARK);
            s.box_at(24, 3, 2, 2, RUBY);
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
    fn second_aux_wave_retains_distinct_shapes_and_materials_in_two_densities() {
        for step in [1, 2] {
            let mut masks = HashSet::new();
            for id in 0..8 {
                let mut s = Stamp([0; (SW * SH) as usize]);
                assert!(stamp(&mut s, id));
                let palette = (0..SH as usize)
                    .step_by(step)
                    .flat_map(|y| {
                        (0..SW as usize)
                            .step_by(step)
                            .map(move |x| y * SW as usize + x)
                    })
                    .map(|p| s.0[p])
                    .collect::<Vec<_>>();
                let unique = palette
                    .iter()
                    .copied()
                    .filter(|&p| p != 0)
                    .collect::<HashSet<_>>();
                assert!(
                    unique.len() >= 12,
                    "material relief lost in profile {id} at step {step}"
                );
                assert!(
                    masks.insert(palette.iter().map(|&p| p != 0).collect::<Vec<_>>()),
                    "silhouette collision in {id} at step {step}"
                );
            }
        }
        let mut s = Stamp([0; (SW * SH) as usize]);
        assert!(!stamp(&mut s, 8));
        assert!(s.0.iter().all(|&p| p == 0));
    }
}
