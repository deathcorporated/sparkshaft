// SPDX-License-Identifier: GPL-3.0-only
use crate::hi_canvas::{self, Canvas};
use sparkshaft::delve::supercraft_wave_b::{Cue, Id};

const EDGE: u32 = 0x201925;
const AMBER: u32 = 0xefb675;
const MINT: u32 = 0x85cebf;
const IRON: u32 = 0x665665;

fn at(n: f32) -> i32 {
    (n * 4.).round() as i32
}
pub(crate) fn sigil(out: &mut [u8], id: Id, p: (f32, f32)) {
    if !hi_canvas::is_native(out) {
        return;
    }
    let (x, y) = (at(p.0), at(p.1));
    let mut c = Canvas::new(out);
    use Id::*;
    match id {
        SplitSeam => {
            for d in [-1, 1] {
                c.poly(
                    &[
                        (x + d * 23, y - 11),
                        (x + d * 11, y - 13),
                        (x + d * 4, y - 4),
                        (x + d * 5, y + 9),
                        (x + d * 17, y + 14),
                        (x + d * 25, y + 8),
                    ],
                    EDGE,
                );
                c.line(x + d * 20, y - 7, x + d * 8, y - 5, AMBER);
                c.line(x + d * 19, y + 8, x + d * 8, y + 3, MINT);
            }
        }
        RetreatScreen => {
            c.poly(
                &[
                    (x - 20, y - 11),
                    (x + 20, y - 11),
                    (x + 22, y + 6),
                    (x + 12, y + 17),
                    (x - 9, y + 17),
                    (x - 21, y + 6),
                ],
                EDGE,
            );
            c.rect(x - 15, y - 8, 29, 13, IRON);
            for k in [-8, 0, 8] {
                c.rect(x + k - 1, y - 6, 3, 9, AMBER);
            }
            c.line(x - 12, y + 5, x + 12, y + 5, MINT);
        }
        ShelterMirror => {
            c.poly(
                &[
                    (x, y - 25),
                    (x + 20, y - 9),
                    (x + 16, y + 12),
                    (x, y + 24),
                    (x - 16, y + 12),
                    (x - 20, y - 9),
                ],
                EDGE,
            );
            c.poly(
                &[
                    (x, y - 20),
                    (x + 15, y - 8),
                    (x + 12, y + 10),
                    (x, y + 19),
                    (x - 12, y + 10),
                    (x - 15, y - 8),
                ],
                AMBER,
            );
            c.poly(
                &[
                    (x, y - 15),
                    (x + 11, y - 6),
                    (x + 8, y + 9),
                    (x, y + 14),
                    (x - 8, y + 9),
                    (x - 11, y - 6),
                ],
                IRON,
            );
            c.line(x - 8, y + 4, x + 7, y - 10, MINT);
        }
        PairDynamo => {
            for d in [-1, 1] {
                c.ellipse(x + d * 12, y, 11, 14, EDGE);
                c.ellipse(x + d * 12, y, 8, 11, if d < 0 { AMBER } else { MINT });
                c.ellipse(x + d * 12, y, 5, 7, EDGE);
            }
            c.rect(x - 11, y - 2, 21, 4, IRON);
            c.rect(x - 4, y - 2, 8, 4, AMBER);
        }
    }
}
fn line(c: &mut Canvas, a: (f32, f32), b: (f32, f32), color: u32) {
    c.line(at(a.0), at(a.1), at(b.0), at(b.1), color);
}
fn mix(a: (f32, f32), b: (f32, f32), t: f32) -> (f32, f32) {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}
pub(crate) fn cue(out: &mut [u8], kind: Cue, hero: (f32, f32)) {
    if !hi_canvas::is_native(out) {
        return;
    }
    match kind {
        Cue::Seam { ends: [a, b], .. } => {
            let mut c = Canvas::new(out);
            for (lo, hi) in [(0., 0.34), (0.66, 1.)] {
                let start = mix(a, b, lo);
                let end = mix(a, b, hi);
                line(&mut c, start, end, MINT);
                for n in 0..6 {
                    let xy = mix(start, end, n as f32 / 5.);
                    c.ellipse(at(xy.0), at(xy.1), 4, 4, AMBER);
                }
            }
        }
        Cue::Screen {
            at: (x, y),
            normal: (u, v),
            ..
        } => {
            let mut c = Canvas::new(out);
            let (a, b) = ((x + v * 22., y - u * 22.), (x - v * 22., y + u * 22.));
            line(&mut c, a, b, MINT);
            for n in 0..8 {
                let p = mix(a, b, n as f32 / 7.);
                line(&mut c, p, (p.0 - u * 3., p.1 - v * 3.), AMBER);
            }
        }
        Cue::Mirror { at: anchor, .. } => {
            sigil(out, Id::ShelterMirror, anchor);
            let mut c = Canvas::new(out);
            for k in 1..10 {
                let p = mix(hero, anchor, k as f32 / 10.);
                c.rect(at(p.0), at(p.1), 3, 2, AMBER);
            }
        }
        Cue::Dynamo { beats, .. } => {
            let mut c = Canvas::new(out);
            for i in 0..3 {
                c.rect(
                    at(hero.0 - 9. + i as f32 * 6.),
                    at(hero.1 - 16.),
                    14,
                    5,
                    if i < beats { MINT } else { IRON },
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wave_b_shapes_differ_and_gap_remains_empty() {
        let mut seen = std::collections::HashSet::new();
        for id in Id::ALL {
            let mut p = vec![0; hi_canvas::WIDTH * hi_canvas::HEIGHT * 4];
            sigil(&mut p, id, (190., 113.));
            assert!(p.iter().any(|&v| v > 0));
            assert!(seen.insert(p.chunks_exact(4).map(|px| px[3] > 0).collect::<Vec<_>>()));
        }
        let mut p = vec![0; hi_canvas::WIDTH * hi_canvas::HEIGHT * 4];
        cue(
            &mut p,
            Cue::Seam {
                ends: [(100., 100.), (200., 100.)],
                ticks: 5,
            },
            (150., 110.),
        );
        assert_eq!(p[(400 * hi_canvas::WIDTH + 600) * 4 + 3], 0);
        assert_eq!(p[(400 * hi_canvas::WIDTH + 420) * 4 + 3], 255);
    }
}
