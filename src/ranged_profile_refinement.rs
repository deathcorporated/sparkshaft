// SPDX-License-Identifier: GPL-3.0-only
//! Silhouette replacements for three recorded catalogue art collisions.
//! IDs are stable. The common caller finishes the original relic sockets.
use super::{EDGE, INK, Q, STEEL, Stamp};

const RECESS: u32 = 0x1c2732;
const BOLT: u32 = 0xffda91;
const IVORY: u32 = 0xa8ddcc;
const STEAM: u32 = 0x4e8471;
const GOLD: u32 = 0xe5a761;
const COPPER: u32 = 0x86614b;
const KEY: u32 = 0x65798e;
const EXIT: u32 = 0xffc197;

fn stock(s: &mut Stamp, face: u32, accent: u32) {
    s.plate(-4, 0, 6, 4, RECESS, EDGE);
    s.plate(1, -3, 9, 7, face, accent);
    s.line(2, 2, -1, 6, 2, INK);
    s.line(2, 3, 0, 6, 1, face);
    s.micro(5 * Q, 2, 4, 2, BOLT);
}
fn hinge(s: &mut Stamp, x: i32, y: i32, accent: u32) {
    s.disc(x, y, 1, INK);
    s.micro(x * Q - 1, y * Q - 1, 3, 3, accent);
}
fn profile_line(s: &mut Stamp, a: (i32, i32), b: (i32, i32), face: u32, highlight: u32) {
    let ((x, y), (u, v)) = (a, b);
    s.line(x, y, u, v, 3, INK);
    s.line(x, y, u, v, 2, face);
    s.line(x, y, u, v, 1, highlight);
}

/// Replaces the base profile for exactly the three IDs in this pass. All other
/// IDs leave the provided stamp untouched. This is pure art, not gameplay.
pub(super) fn stamp(s: &mut Stamp, id: usize) -> bool {
    if !matches!(id, 83 | 85 | 92) {
        return false;
    }
    s.0.fill(0);
    match id {
        // Шторка: three articulated leaves on different pivot heights. Actual
        // gaps silhouetted between leaves make this a moving shutter, not a plate.
        83 => {
            stock(s, STEAM, IVORY);
            s.plate(8, -2, 11, 5, 0x506d5e, IVORY);
            s.plate(17, -4, 3, 9, STEEL, EDGE);
            for (i, (x, y, len, h)) in [(18, -9, 11, 3), (19, -2, 9, 3), (17, 5, 13, 3)]
                .into_iter()
                .enumerate()
            {
                s.plate(x, y, len, h, 0x58785d, IVORY);
                s.box_at(x + len - 2, y + 1, 2, 1, BOLT);
                s.micro((x + 3) * Q, (y + 2) * Q, (len - 5) * Q, 2, RECESS);
                hinge(s, x + 1, y + 1, if i & 1 == 0 { IVORY } else { BOLT });
            }
            s.line(13, -3, 18, -8, 1, 0x6e806f);
            s.line(13, 2, 17, 6, 1, 0x6e806f);
        }
        // Уступ: one interrupted three-level stair toward the AIM-side ledge;
        // an open lower muzzle prevents it reading as the splayed Overtone.
        85 => {
            stock(s, COPPER, GOLD);
            s.plate(8, -2, 7, 5, COPPER, GOLD);
            s.plate(14, 0, 6, 5, 0x86604e, GOLD);
            s.plate(19, 3, 6, 5, 0x694d44, EXIT);
            s.plate(24, 6, 5, 4, 0x6d5755, EXIT);
            profile_line(s, (11, -1), (18, 1), COPPER, GOLD);
            profile_line(s, (17, 1), (24, 5), COPPER, EXIT);
            s.plate(27, 6, 3, 4, 0x80493f, EXIT);
            for (x, y) in [(12, 0), (17, 2), (22, 5), (27, 7)] {
                s.micro(x * Q, y * Q, 3, 2, BOLT);
            }
            s.box_at(29, 7, 1, 2, EXIT);
            hinge(s, 16, 4, EXIT);
        }
        // Возвратный ключ: open bow with a triangular cutout, visibly cut teeth
        // on the long key blade. No rectangular key graphic over the old case.
        92 => {
            stock(s, KEY, IVORY);
            profile_line(s, (7, 2), (11, -7), KEY, IVORY);
            profile_line(s, (11, -7), (20, -6), KEY, IVORY);
            profile_line(s, (20, -6), (17, 5), KEY, IVORY);
            profile_line(s, (17, 5), (7, 2), KEY, IVORY);
            // Negative triangular center stays intentionally transparent.
            s.plate(15, -2, 15, 4, KEY, IVORY);
            s.plate(22, 0, 3, 5, 0x75675e, GOLD);
            s.plate(27, 0, 3, 7, 0x75675e, GOLD);
            s.box_at(23, 3, 1, 2, BOLT);
            s.box_at(28, 5, 1, 2, BOLT);
            hinge(s, 17, 0, IVORY);
        }
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use super::super::{SH, SW, shape};
    use super::*;
    use std::collections::HashSet;
    fn mask(s: &Stamp, step: usize) -> HashSet<usize> {
        (0..SH as usize)
            .step_by(step)
            .flat_map(|y| {
                (0..SW as usize)
                    .step_by(step)
                    .map(move |x| y * SW as usize + x)
            })
            .filter(|&i| s.0[i] != 0)
            .collect()
    }
    fn iou(a: &HashSet<usize>, b: &HashSet<usize>) -> f32 {
        a.intersection(b).count() as f32 / a.union(b).count() as f32
    }
    #[test]
    fn audited_neighbor_silhouettes_are_less_similar_at_actual_native_and_half_density() {
        for (id, neighbors) in [(83, [19, 61]), (85, [62, 19]), (92, [86, 6])] {
            let mut now = Stamp([0; (SW * SH) as usize]);
            assert!(stamp(&mut now, id));
            for step in [1, 2] {
                let evolved = mask(&now, step);
                let palette = evolved.iter().map(|&k| now.0[k]).collect::<HashSet<_>>();
                assert!(palette.len() >= 10);
                for n in neighbors {
                    let other = mask(&shape(n, 0, 0), step);
                    let next = iou(&evolved, &other);
                    eprintln!("{id} vs {n} @ stride {step}: {next:.3}");
                    assert!(next < 0.70, "refinement must change form, not merely color");
                }
            }
        }
        let mut unchanged = Stamp([0; (SW * SH) as usize]);
        assert!(!stamp(&mut unchanged, 84));
        assert!(unchanged.0.iter().all(|&c| c == 0));
    }
}
