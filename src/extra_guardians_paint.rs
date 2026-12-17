// SPDX-License-Identifier: GPL-3.0-only
use crate::hi_canvas::{self, Canvas};
use sparkshaft::delve::extra_guardians::{Cue, GuardianId, Phase, Shape};
use sparkshaft::delve_layout::Rect;

fn physical(x: f32) -> i32 {
    (x * 4.).round() as i32
}
const TELL: u32 = 0xc59461;
const LIVE: u32 = 0xcf6e52;
const SAFE: u32 = 0x83b9b1;
const INK: u32 = 0x1a1925;
const IRON: u32 = 0x515260;
const BRASS: u32 = 0xa77155;

fn tick_line(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, col: u32) {
    let n = w.abs().max(h.abs());
    if n == 0 {
        return;
    }
    for s in (0..=n).step_by(15) {
        c.rect(x + s * w / n, y + s * h / n, 5, 2, col);
    }
}

fn blocked_at(cover: &[Rect], x: f32, y: f32) -> bool {
    cover.iter().any(|b| {
        x >= b.x as f32 && x < (b.x + b.w) as f32 && y >= b.y as f32 && y < (b.y + b.h) as f32
    })
}
fn dash_ray(c: &mut Canvas, cover: &[Rect], origin: (f32, f32), angle: f32, range: f32, col: u32) {
    for n in 1..=range as i32 {
        let (x, y) = (
            origin.0 + angle.cos() * n as f32,
            origin.1 + angle.sin() * n as f32,
        );
        if blocked_at(cover, x, y) || !(16. ..=368.).contains(&x) || !(57. ..=203.).contains(&y) {
            break;
        }
        if n % 4 == 1 {
            c.rect(physical(x), physical(y), 3, 2, col);
        }
    }
}

pub(crate) fn telegraph(out: &mut [u8], cue: Cue, cover: &[Rect], reduced: bool) {
    if !hi_canvas::is_native(out) || cue.phase == Phase::Recovery {
        return;
    }
    let mut c = Canvas::new(out);
    let color = if cue.phase == Phase::Live { LIVE } else { TELL };
    match cue.shape {
        Shape::PairedLanes {
            center,
            half,
            vertical,
        } => {
            let pos = physical(center);
            let h = physical(half);
            for d in [-h, h] {
                if vertical {
                    c.rect(pos + d, 228, 2, 584, SAFE);
                    tick_line(
                        &mut c,
                        pos + d + if d < 0 { -32 } else { 32 },
                        228,
                        0,
                        584,
                        color,
                    );
                } else {
                    c.rect(64, pos + d, 1408, 2, SAFE);
                    tick_line(
                        &mut c,
                        64,
                        pos + d + if d < 0 { -32 } else { 32 },
                        1408,
                        0,
                        color,
                    );
                }
            }
            if !reduced && cue.phase == Phase::Live && cue.elapsed == 6 {
                if vertical {
                    c.rect(65, 237, (pos - h - 65).max(0), 3, color);
                } else {
                    c.rect(69, 230, 3, (pos - h - 230).max(0), color);
                }
            }
        }
        Shape::Press {
            gap,
            half,
            begin,
            end,
        } => {
            let lo = physical(gap - half).clamp(64, 1472);
            let hi = physical(gap + half).clamp(64, 1472);
            let a = physical(begin);
            let b = physical(end);
            c.rect(lo, a, 2, b - a, SAFE);
            c.rect(hi, a, 2, b - a, SAFE);
            for y in [a, b] {
                tick_line(&mut c, 64, y, lo - 64, 0, color);
                tick_line(&mut c, hi, y, 1472 - hi, 0, color);
            }
            if cue.phase == Phase::Live {
                // Reduced effects keeps movement here: the moving front *is*
                // the hazard. There are no full-field strobes in either path.
                let y = physical(begin + (end - begin) * f32::from(cue.elapsed) / 29.);
                c.rect(64, y, (lo - 64).max(0), 3, color);
                c.rect(hi, y, (1472 - hi).max(0), 3, color);
            }
        }
        Shape::Beam {
            from,
            toward,
            spread,
            range,
        } => {
            let a = toward.1.atan2(toward.0);
            let span = spread.acos();
            let active_idx = usize::from(cue.elapsed.min(23) / 8);
            for (idx, side) in [0., -0.22, 0.22].into_iter().enumerate() {
                let hue = if cue.phase == Phase::Live && idx == active_idx {
                    LIVE
                } else {
                    TELL
                };
                dash_ray(&mut c, cover, from, a + side, range, hue);
                dash_ray(&mut c, cover, from, a + side - span, range, hue);
                dash_ray(&mut c, cover, from, a + side + span, range, hue);
            }
        }
        Shape::Echoes {
            centers,
            count,
            radius,
        } => {
            for (i, (x, y)) in centers.into_iter().take(count).enumerate() {
                let hue = if cue.phase == Phase::Live && usize::from(cue.elapsed / 12) == i {
                    LIVE
                } else {
                    TELL
                };
                if cue.phase == Phase::Live && usize::from(cue.elapsed / 12) > i {
                    continue;
                }
                for k in (0..64).step_by(2) {
                    let a = k as f32 * std::f32::consts::TAU / 64.;
                    let to = (x + radius * a.cos(), y + radius * a.sin());
                    let stops = (1..=10).any(|j| {
                        let t = j as f32 / 10.;
                        blocked_at(cover, x + (to.0 - x) * t, y + (to.1 - y) * t)
                    });
                    if !stops {
                        c.rect(physical(to.0), physical(to.1), 3, 2, hue);
                    }
                }
                for k in 0..=i {
                    c.rect(physical(x) - 8 + 6 * k as i32, physical(y), 3, 6, hue);
                }
            }
        }
    }
}

pub(crate) fn draw_guardian(out: &mut [u8], id: GuardianId, at: (f32, f32), phase: Phase) {
    if !hi_canvas::is_native(out) {
        return;
    }
    let (x, y) = (physical(at.0), physical(at.1));
    let mut c = Canvas::new(out);
    let lens = match phase {
        Phase::Tell => TELL,
        Phase::Live => LIVE,
        Phase::Recovery => SAFE,
    };
    c.ellipse(x, y + 34, 48, 11, INK);
    use GuardianId::*;
    match id {
        LinkWarden => {
            for h in [-40, 40] {
                c.ellipse(x + h, y - 2, 21, 29, INK);
                c.ellipse(x + h, y - 2, 17, 25, BRASS);
                c.ellipse(x + h, y - 2, 10, 18, INK);
                c.line(x + h - 9, y - 21, x + h + 6, y - 23, TELL);
            }
            c.poly(
                &[
                    (x - 30, y - 16),
                    (x - 14, y - 41),
                    (x + 17, y - 41),
                    (x + 31, y - 15),
                    (x + 23, y + 23),
                    (x - 21, y + 21),
                ],
                INK,
            );
            c.poly(
                &[
                    (x - 25, y - 14),
                    (x - 12, y - 34),
                    (x + 13, y - 34),
                    (x + 25, y - 13),
                    (x + 17, y + 18),
                    (x - 17, y + 16),
                ],
                IRON,
            );
            c.rect(x - 12, y - 21, 24, 7, lens);
        }
        PressMaster => {
            c.rect(x - 46, y - 32, 92, 56, INK);
            c.rect(x - 41, y - 26, 82, 44, BRASS);
            c.rect(x - 28, y - 22, 56, 23, IRON);
            for i in [-34, -20, -6, 8, 22, 36] {
                c.rect(x + i, y + 8, 6, 21, INK);
                c.rect(x + i + 2, y + 9, 2, 13, lens);
            }
            c.rect(x - 14, y - 19, 28, 5, lens);
        }
        RailWeaver => {
            for s in [-1, 1] {
                c.poly(
                    &[
                        (x + 18 * s, y - 16),
                        (x + 49 * s, y - 31),
                        (x + 58 * s, y - 15),
                        (x + 55 * s, y - 8),
                        (x + 34 * s, y - 8),
                        (x + 53 * s, y + 12),
                        (x + 47 * s, y + 22),
                        (x + 17 * s, y + 8),
                    ],
                    INK,
                );
                c.line(x + s * 25, y - 13, x + s * 51, y - 24, BRASS);
                c.line(x + s * 28, y + 4, x + s * 48, y + 16, BRASS);
            }
            c.poly(
                &[(x - 28, y - 10), (x, y - 34), (x + 28, y - 10), (x, y + 32)],
                IRON,
            );
            for k in [-1, 0, 1] {
                c.rect(x + 9 * k - 3, y - 10, 6, 18, lens);
            }
        }
        EchoKeeper => {
            for offset in [-28, 28] {
                c.ellipse(x + offset, y - 12, 24, 32, INK);
                c.ellipse(x + offset, y - 12, 20, 27, IRON);
                c.ellipse(x + offset, y - 12, 14, 20, INK);
            }
            c.ellipse(x, y - 15, 29, 35, INK);
            c.ellipse(x, y - 15, 25, 30, BRASS);
            c.ellipse(x, y - 15, 18, 24, INK);
            for i in [-12, 0, 12] {
                c.rect(x + i - 2, y - 24, 4, 17, lens);
            }
        }
    }
    for (dx, dy) in [(-16, -13), (17, -13), (-13, 12), (14, 12)] {
        c.ellipse(x + dx, y + dy, 2, 2, 0xf4c193);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reduced_geometry_stays_visible_and_static_across_live_pulse() {
        let mut a = vec![0; hi_canvas::WIDTH * hi_canvas::HEIGHT * 4];
        let mut b = a.clone();
        let cue = Cue {
            id: GuardianId::LinkWarden,
            phase: Phase::Live,
            elapsed: 6,
            shape: Shape::PairedLanes {
                center: 192.,
                half: 20.,
                vertical: true,
            },
        };
        telegraph(&mut a, cue, &[], true);
        telegraph(&mut b, Cue { elapsed: 7, ..cue }, &[], true);
        assert_eq!(a, b);
        assert!(a.iter().any(|b| *b != 0));
        b.fill(0);
        telegraph(&mut b, cue, &[], false);
        assert_ne!(a, b);
    }
    #[test]
    fn actors_not_palette_swaps() {
        let mut silhouettes = std::collections::HashSet::new();
        for id in [
            GuardianId::LinkWarden,
            GuardianId::PressMaster,
            GuardianId::RailWeaver,
            GuardianId::EchoKeeper,
        ] {
            let mut a = vec![0; hi_canvas::WIDTH * hi_canvas::HEIGHT * 4];
            draw_guardian(&mut a, id, (192., 108.), Phase::Tell);
            assert!(silhouettes.insert(a.chunks_exact(4).map(|p| p[3] > 0).collect::<Vec<_>>()));
        }
    }
}
