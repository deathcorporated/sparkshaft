// SPDX-License-Identifier: GPL-3.0-only
//! Native 4× artwork for eight original Sparkshaft melee tools.
use crate::hi_canvas::{self, Canvas};
use sparkshaft::delve::melee::{MeleeId, MeleePose, Phase};

#[path = "melee_wave_b_paint.rs"]
mod melee_wave_b_paint;
pub(crate) use melee_wave_b_paint::cue as wave_b_cue;
#[path = "melee_wave_c_paint.rs"]
mod melee_wave_c_paint;
pub(crate) use melee_wave_c_paint::cue as wave_c_cue;
#[path = "melee_wave_d_paint.rs"]
mod melee_wave_d_paint;
pub(crate) use melee_wave_d_paint::cue as wave_d_cue;
#[path = "melee_wave_e_paint.rs"]
mod melee_wave_e_paint;
pub(crate) use melee_wave_e_paint::cue as wave_e_cue;
#[path = "melee_wave_f_paint.rs"]
mod melee_wave_f_paint;
#[path = "melee_wave_g_paint.rs"]
mod melee_wave_g_paint;
#[path = "melee_wave_h_paint.rs"]
mod melee_wave_h_paint;
#[path = "melee_wave_i_paint.rs"]
mod melee_wave_i_paint;
#[path = "melee_wave_j_paint.rs"]
mod melee_wave_j_paint;
pub(crate) use melee_wave_f_paint::{cue as wave_f_cue, placed as wave_f_placed};

const EDGE: u32 = 0x191823;
const IRON: u32 = 0x575d67;
const LIGHT: u32 = 0xa0afb6;
const COPPER: u32 = 0xa96c43;
const PATINA: u32 = 0x81d8ca;

struct Model<'a, 'b> {
    draw: &'a mut Canvas<'b>,
    pivot: (i32, i32),
    aim: (f32, f32),
}

impl Model<'_, '_> {
    fn point(&self, (x, y): (i32, i32)) -> (i32, i32) {
        let (a, b) = self.aim;
        (
            self.pivot.0 + (x as f32 * a - y as f32 * b).round() as i32,
            self.pivot.1 + (x as f32 * b + y as f32 * a).round() as i32,
        )
    }
    fn part(&mut self, points: &[(i32, i32)], hue: u32) {
        let world: Vec<_> = points.iter().map(|&p| self.point(p)).collect();
        self.draw.poly(&world, hue);
    }
    fn line(&mut self, src: (i32, i32), dst: (i32, i32), hue: u32) {
        let (x, y) = self.point(src);
        let (u, v) = self.point(dst);
        self.draw.line(x, y, u, v, hue);
    }
    fn ring(&mut self, at: (i32, i32), radius: i32, hue: u32) {
        let (x, y) = self.point(at);
        self.draw.ellipse(x, y, radius, radius, EDGE);
        self.draw.ellipse(x, y, radius - 2, radius - 2, hue);
        self.draw
            .ellipse(x, y, (radius - 5).max(2), (radius - 5).max(2), EDGE);
    }
    fn rivet(&mut self, at: (i32, i32)) {
        let (x, y) = self.point(at);
        self.draw.ellipse(x, y, 2, 2, COPPER);
        self.draw.pixel(x - 1, y - 1, 0xffca98);
    }
    fn shaft(&mut self, length: i32, width: i32) {
        self.part(
            &[(-9, -width), (length, -width), (length, width), (-9, width)],
            EDGE,
        );
        self.part(
            &[
                (-6, -width + 2),
                (length, -width + 2),
                (length, width - 2),
                (-6, width - 2),
            ],
            IRON,
        );
        self.line((2, -width + 2), (length, -width + 2), LIGHT);
        for x in (-4..length).step_by(6) {
            self.line((x, -width + 2), (x - 2, width - 2), COPPER);
        }
    }
}

pub(crate) fn draw(out: &mut [u8], id: MeleeId, at: (f32, f32), aim: (f32, f32)) {
    if !hi_canvas::is_native(out) {
        return;
    }
    let pivot = ((at.0 * 4.).round() as i32, (at.1 * 4.).round() as i32);
    let len = aim.0.hypot(aim.1);
    let aim = if len.is_finite() && len > 0.1 {
        (aim.0 / len, aim.1 / len)
    } else {
        (1., 0.)
    };
    let mut canvas = Canvas::new(out);
    let mut m = Model {
        draw: &mut canvas,
        pivot,
        aim,
    };
    use MeleeId::*;
    match id {
        RushDrill => {
            m.shaft(29, 7);
            m.part(&[(22, -15), (50, -15), (72, 0), (50, 15), (22, 15)], EDGE);
            m.part(&[(24, -12), (49, -12), (67, 0), (49, 12), (24, 12)], IRON);
            for (u, w) in [(29, 12), (42, 10), (53, 7)] {
                m.line((u, -w), (u + 7, w), COPPER);
                m.line((u + 1, -w), (u + 8, w - 1), LIGHT);
            }
            m.rivet((24, 3));
            m.rivet((27, -8));
        }
        Damper => {
            m.shaft(31, 9);
            m.part(
                &[
                    (21, -26),
                    (42, -31),
                    (50, -15),
                    (50, 15),
                    (42, 31),
                    (21, 26),
                    (14, 0),
                ],
                EDGE,
            );
            m.part(
                &[
                    (24, -23),
                    (40, -27),
                    (46, -13),
                    (46, 13),
                    (40, 27),
                    (24, 23),
                    (18, 0),
                ],
                COPPER,
            );
            m.part(
                &[
                    (28, -19),
                    (35, -24),
                    (43, -13),
                    (43, 13),
                    (35, 24),
                    (28, 19),
                    (23, 0),
                ],
                IRON,
            );
            for y in [-17, -9, 0, 9, 17] {
                m.line((28, y), (41, y), PATINA);
            }
            m.rivet((24, -21));
            m.rivet((24, 21));
        }
        ChainHook => {
            m.shaft(20, 5);
            for (i, x) in (20..=59).step_by(7).enumerate() {
                m.ring(
                    (x, if i % 2 == 0 { 1 } else { -2 }),
                    5,
                    if i % 2 == 0 { LIGHT } else { COPPER },
                );
            }
            m.part(
                &[
                    (55, -8),
                    (69, -12),
                    (79, -6),
                    (77, 9),
                    (65, 16),
                    (60, 12),
                    (69, 6),
                    (70, 0),
                    (57, 3),
                ],
                EDGE,
            );
            m.part(
                &[
                    (58, -6),
                    (69, -10),
                    (76, -5),
                    (75, 7),
                    (65, 13),
                    (64, 12),
                    (72, 5),
                    (72, -2),
                    (58, 1),
                ],
                IRON,
            );
            m.line((59, -6), (69, -10), LIGHT);
        }
        Flywheel => {
            m.shaft(29, 8);
            for i in 0..10 {
                let a = i as f32 * std::f32::consts::TAU / 10.;
                let base = (43 + (a.cos() * 19.) as i32, (a.sin() * 19.) as i32);
                let tip = (43 + (a.cos() * 24.) as i32, (a.sin() * 24.) as i32);
                m.line(base, tip, LIGHT);
            }
            m.ring((43, 0), 22, COPPER);
            m.ring((43, 0), 14, IRON);
            for p in [(43, 0), (43, -12), (43, 12), (31, 0), (55, 0)] {
                m.rivet(p);
            }
            m.line((32, 8), (54, -8), PATINA);
        }
        Clamp => {
            m.shaft(29, 8);
            m.ring((29, 0), 13, COPPER);
            for sign in [-1, 1] {
                m.part(
                    &[
                        (24, sign * 6),
                        (33, sign * 18),
                        (49, sign * 26),
                        (63, sign * 25),
                        (66, sign * 16),
                        (57, sign * 9),
                        (54, sign * 17),
                        (47, sign * 17),
                        (38, sign * 10),
                    ],
                    EDGE,
                );
                m.part(
                    &[
                        (27, sign * 6),
                        (35, sign * 16),
                        (49, sign * 23),
                        (61, sign * 23),
                        (64, sign * 17),
                        (58, sign * 13),
                        (55, sign * 19),
                        (47, sign * 19),
                        (37, sign * 12),
                    ],
                    IRON,
                );
                m.line((36, sign * 16), (48, sign * 23), LIGHT);
                m.rivet((50, sign * 21));
            }
        }
        Quencher => {
            m.shaft(43, 6);
            for sign in [-1, 1] {
                m.part(
                    &[
                        (17, sign * 2),
                        (23, sign * 9),
                        (44, sign * 15),
                        (60, sign * 10),
                        (66, sign * 3),
                        (54, sign * 5),
                        (40, sign * 7),
                        (23, sign * 4),
                    ],
                    EDGE,
                );
                m.line((24, sign * 7), (44, sign * 12), COPPER);
                m.line((44, sign * 12), (61, sign * 6), LIGHT);
                m.line((37, sign * 5), (53, sign * 5), PATINA);
            }
            m.rivet((20, 0));
        }
        Ram => {
            m.shaft(33, 10);
            m.part(
                &[
                    (24, -22),
                    (51, -24),
                    (61, -12),
                    (60, 18),
                    (49, 25),
                    (24, 24),
                    (18, 16),
                    (18, -16),
                ],
                EDGE,
            );
            m.part(
                &[
                    (24, -19),
                    (50, -21),
                    (58, -12),
                    (57, 16),
                    (49, 22),
                    (24, 21),
                    (21, 15),
                    (21, -15),
                ],
                COPPER,
            );
            m.part(
                &[
                    (40, -18),
                    (50, -19),
                    (56, -11),
                    (55, 14),
                    (48, 19),
                    (40, 20),
                ],
                IRON,
            );
            for y in [-15, -8, -1, 6, 13] {
                m.line((44, y), (54, y), LIGHT);
            }
            m.rivet((26, -12));
            m.rivet((28, 13));
            m.rivet((49, 17));
        }
        FanTooth => {
            m.shaft(30, 5);
            m.part(
                &[
                    (23, -6),
                    (37, -15),
                    (46, -26),
                    (58, -18),
                    (69, -8),
                    (72, 3),
                    (65, 17),
                    (53, 24),
                    (43, 20),
                    (37, 10),
                    (23, 7),
                ],
                EDGE,
            );
            m.part(
                &[
                    (25, -4),
                    (38, -13),
                    (46, -23),
                    (56, -17),
                    (66, -8),
                    (69, 3),
                    (62, 15),
                    (52, 21),
                    (45, 18),
                    (38, 8),
                    (25, 5),
                ],
                IRON,
            );
            m.line((47, -22), (67, -5), LIGHT);
            m.line((67, -5), (69, 3), LIGHT);
            m.line((69, 3), (52, 21), LIGHT);
            for tip in [(51, -17), (59, -10), (65, 0), (60, 9), (53, 16)] {
                m.line((40, 0), tip, COPPER);
            }
            m.rivet((43, 0));
        }
        _ if (id as u16) < 16 => melee_wave_b_paint::draw(&mut m, id),
        _ if (id as u16) < 24 => melee_wave_c_paint::draw(&mut m, id),
        _ if (id as u16) < 32 => melee_wave_d_paint::draw(&mut m, id),
        _ if (id as u16) < 40 => melee_wave_e_paint::draw(&mut m, id),
        _ if (id as u16) >= 72 => melee_wave_j_paint::draw(&mut m, id),
        _ if (id as u16) >= 64 => melee_wave_i_paint::draw(&mut m, id),
        _ if (id as u16) >= 56 => melee_wave_h_paint::draw(&mut m, id),
        _ if (id as u16) >= 48 => melee_wave_g_paint::draw(&mut m, id),
        _ => melee_wave_f_paint::draw(&mut m, id),
    }
}

/// Stable dashed boundary for windup/active: no blinking in reduced effects,
/// and no fake full circle on narrow attacks. Paint prior to the held item.
pub(crate) fn telegraph(out: &mut [u8], player: (f32, f32), pose: MeleePose) {
    if !hi_canvas::is_native(out) || pose.phase == Phase::Recovery {
        return;
    }
    if pose.id as u16 >= 8 {
        return;
    } // use wave_b_cue with the locked world geometry
    let spec = pose.id.spec();
    let angle = pose.aim.1.atan2(pose.aim.0);
    let span = spec.cone.acos();
    let (origin, start, end) = match pose.id {
        MeleeId::Ram => (
            (player.0 + pose.aim.0 * 17., player.1 + pose.aim.1 * 17.),
            angle - span,
            angle + span,
        ),
        MeleeId::FanTooth => {
            let a = angle
                + if pose.phase == Phase::Windup || pose.tick < 5 {
                    -0.72
                } else {
                    0.72
                };
            (player, a - span, a + span)
        }
        _ => (player, angle - span, angle + span),
    };
    let c = if pose.phase == Phase::Windup {
        0xa88554
    } else {
        PATINA
    };
    let mut canvas = Canvas::new(out);
    for radius in [spec.inner, spec.outer] {
        if radius <= 1. {
            continue;
        }
        for i in (0..32).step_by(2) {
            let a = start + (end - start) * i as f32 / 32.;
            if pose.id == MeleeId::Clamp && (a - angle).cos() > 0.93 {
                continue;
            }
            let (x, y) = (origin.0 + radius * a.cos(), origin.1 + radius * a.sin());
            canvas.rect((x * 4.) as i32, (y * 4.) as i32, 2, 2, c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recovery_has_no_hint_and_active_has_different_boundary_color() {
        let mut out = vec![0; hi_canvas::WIDTH * hi_canvas::HEIGHT * 4];
        let mut pose = MeleePose {
            id: MeleeId::FanTooth,
            phase: Phase::Recovery,
            tick: 0,
            aim: (1., 0.),
        };
        telegraph(&mut out, (192., 108.), pose);
        assert!(out.iter().all(|&b| b == 0));
        pose.phase = Phase::Windup;
        telegraph(&mut out, (192., 108.), pose);
        assert!(out.chunks_exact(4).any(|p| p == [0xa8, 0x85, 0x54, 255]));
        out.fill(0);
        pose.phase = Phase::Active;
        pose.tick = 8;
        telegraph(&mut out, (192., 108.), pose);
        assert!(out.chunks_exact(4).any(|p| p == [0x81, 0xd8, 0xca, 255]));
    }

    #[test]
    fn wave_b_anchored_ring_is_stable_and_ready_state_is_visible() {
        let mut unavailable = vec![0; hi_canvas::WIDTH * hi_canvas::HEIGHT * 4];
        let mut ready = unavailable.clone();
        let cue = sparkshaft::delve::melee::WaveCue {
            id: MeleeId::EchoAnvil,
            center: (192., 108.),
            direction: (1., 0.),
            radius: 19.,
            ready: false,
        };
        wave_b_cue(&mut unavailable, cue, Phase::Windup);
        wave_b_cue(
            &mut ready,
            sparkshaft::delve::melee::WaveCue { ready: true, ..cue },
            Phase::Windup,
        );
        assert!(unavailable.iter().any(|p| *p != 0));
        assert!(ready.chunks_exact(4).any(|p| p == [0xab, 0x89, 0x5a, 255]));
        assert_eq!(
            unavailable
                .chunks_exact(4)
                .map(|p| p[3])
                .collect::<Vec<_>>(),
            ready.chunks_exact(4).map(|p| p[3]).collect::<Vec<_>>()
        );
        assert_ne!(unavailable, ready);
    }

    #[test]
    fn all_native_profiles_are_nonempty_and_unique() {
        let mut hashes = std::collections::HashSet::new();
        for i in 0..16 {
            let mut out = vec![0; hi_canvas::WIDTH * hi_canvas::HEIGHT * 4];
            draw(
                &mut out,
                MeleeId::from_index(i).unwrap(),
                (192., 108.),
                (1., 0.),
            );
            let mut count = 0;
            let mut hash = 0u64;
            for (i, p) in out.chunks_exact(4).enumerate() {
                if p[3] > 0 {
                    count += 1;
                    hash = hash.wrapping_mul(0x100000001b3)
                        ^ i as u64
                        ^ u64::from(u32::from_le_bytes(p.try_into().unwrap()));
                }
            }
            assert!(count > 400);
            assert!(hashes.insert(hash));
        }
    }
}
