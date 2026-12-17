// SPDX-License-Identifier: GPL-3.0-only
//! Separate, native 4× shape vocabulary for the second rack page.
use super::*;
use sparkshaft::delve::melee::WaveCue;

pub(super) fn draw(m: &mut Model<'_, '_>, id: MeleeId) {
    use MeleeId::*;
    match id {
        GroundAnchor => {
            m.shaft(35, 6);
            m.ring((35, 0), 11, COPPER);
            m.part(
                &[
                    (29, -22),
                    (44, -20),
                    (42, 20),
                    (28, 22),
                    (22, 16),
                    (28, 8),
                    (31, 12),
                    (34, -12),
                    (28, -9),
                    (23, -16),
                ],
                EDGE,
            );
            m.part(
                &[
                    (30, -20),
                    (41, -18),
                    (39, 17),
                    (29, 20),
                    (25, 16),
                    (29, 12),
                    (33, 16),
                    (36, -16),
                    (29, -12),
                    (26, -16),
                ],
                IRON,
            );
            m.line((31, -19), (38, -17), LIGHT);
            m.line((28, 17), (37, 14), PATINA);
        }
        EaveSpear => {
            m.shaft(61, 5);
            m.part(
                &[
                    (32, -13),
                    (46, -9),
                    (64, -11),
                    (79, -4),
                    (70, 3),
                    (55, 2),
                    (48, 11),
                    (39, 10),
                    (43, 0),
                    (31, -3),
                ],
                EDGE,
            );
            m.part(
                &[
                    (34, -11),
                    (46, -7),
                    (63, -9),
                    (76, -4),
                    (70, 1),
                    (54, 0),
                    (47, 8),
                    (42, 8),
                    (45, -2),
                    (33, -4),
                ],
                IRON,
            );
            m.line((49, -6), (73, -5), LIGHT);
            m.rivet((43, 1));
        }
        RetreatStake => {
            m.shaft(27, 8);
            m.part(
                &[
                    (23, -14),
                    (36, -14),
                    (42, -9),
                    (73, 0),
                    (42, 9),
                    (36, 14),
                    (23, 14),
                ],
                EDGE,
            );
            m.part(
                &[
                    (26, -12),
                    (35, -12),
                    (43, -6),
                    (68, 0),
                    (42, 6),
                    (35, 12),
                    (26, 12),
                ],
                IRON,
            );
            for k in [-1, 1] {
                m.part(
                    &[(30, 4 * k), (38, 6 * k), (43, 20 * k), (32, 21 * k)],
                    COPPER,
                );
                m.line((43, 4 * k), (64, k), LIGHT);
            }
            m.rivet((29, 3));
        }
        TwinVice => {
            m.shaft(33, 6);
            m.ring((32, 0), 9, COPPER);
            for k in [-1, 1] {
                m.part(
                    &[
                        (29, 3 * k),
                        (39, 11 * k),
                        (54, 27 * k),
                        (61, 23 * k),
                        (63, 9 * k),
                        (57, 7 * k),
                        (53, 17 * k),
                        (40, 7 * k),
                    ],
                    EDGE,
                );
                m.part(
                    &[
                        (31, 4 * k),
                        (39, 10 * k),
                        (54, 24 * k),
                        (59, 21 * k),
                        (61, 10 * k),
                        (58, 10 * k),
                        (53, 20 * k),
                        (40, 9 * k),
                    ],
                    IRON,
                );
                m.line((43, 14 * k), (54, 24 * k), LIGHT);
                m.rivet((55, 19 * k));
            }
        }
        MirrorStamp => {
            m.shaft(24, 8);
            m.part(
                &[
                    (20, -22),
                    (37, -26),
                    (55, -11),
                    (56, 10),
                    (38, 26),
                    (18, 22),
                    (12, 0),
                ],
                EDGE,
            );
            m.part(
                &[
                    (22, -19),
                    (36, -23),
                    (53, -10),
                    (53, 9),
                    (37, 23),
                    (20, 20),
                    (16, 0),
                ],
                COPPER,
            );
            m.part(
                &[
                    (24, -16),
                    (36, -19),
                    (48, -9),
                    (48, 8),
                    (37, 18),
                    (22, 16),
                    (20, 0),
                ],
                0x456675,
            );
            m.line((25, 11), (42, -13), PATINA);
            m.line((29, 12), (46, -12), LIGHT);
        }
        EchoAnvil => {
            m.shaft(30, 7);
            m.part(
                &[
                    (20, -15),
                    (45, -16),
                    (54, -22),
                    (63, -17),
                    (60, -10),
                    (52, -5),
                    (49, 9),
                    (56, 15),
                    (55, 21),
                    (21, 20),
                    (19, 12),
                    (32, 6),
                    (31, -3),
                    (20, -9),
                ],
                EDGE,
            );
            m.part(
                &[
                    (23, -12),
                    (44, -13),
                    (54, -19),
                    (60, -16),
                    (57, -12),
                    (50, -6),
                    (46, 9),
                    (52, 15),
                    (51, 18),
                    (24, 17),
                    (22, 14),
                    (34, 8),
                    (34, -4),
                    (22, -10),
                ],
                IRON,
            );
            m.line((25, -12), (56, -16), LIGHT);
            m.line((24, 15), (50, 15), COPPER);
            m.rivet((41, 4));
        }
        CounterLever => {
            m.shaft(34, 6);
            m.part(
                &[
                    (-28, -11),
                    (-18, -17),
                    (-4, -16),
                    (6, -10),
                    (13, 4),
                    (22, 6),
                    (28, 2),
                    (32, 6),
                    (28, 16),
                    (18, 21),
                    (8, 14),
                    (-2, 2),
                    (-16, -3),
                    (-24, -2),
                ],
                EDGE,
            );
            m.part(
                &[
                    (-24, -11),
                    (-18, -14),
                    (-5, -14),
                    (4, -9),
                    (11, 6),
                    (22, 9),
                    (28, 6),
                    (28, 14),
                    (18, 17),
                    (10, 12),
                    (0, 0),
                    (-15, -6),
                    (-23, -5),
                ],
                COPPER,
            );
            m.line((-22, -11), (-5, -11), LIGHT);
            m.rivet((17, 11));
            m.rivet((-11, -11));
        }
        RatchetLoop => {
            m.shaft(24, 6);
            m.ring((41, 0), 21, COPPER);
            for (x, y) in [
                (37, -21),
                (49, -17),
                (59, -10),
                (61, 5),
                (52, 16),
                (41, 20),
                (29, 15),
            ] {
                m.part(&[(x - 3, y - 2), (x + 5, y - 1), (x + 2, y + 5)], IRON);
            }
            m.part(
                &[(28, 11), (37, 17), (53, 11), (51, 6), (41, 9), (35, 5)],
                PATINA,
            );
            m.rivet((37, 11));
            m.rivet((49, 10));
        }
        _ => unreachable!("only Wave B routes here"),
    }
}

pub(crate) fn cue(out: &mut [u8], shape: WaveCue, phase: Phase) {
    if !hi_canvas::is_native(out) || phase == Phase::Recovery {
        return;
    }
    let mut c = Canvas::new(out);
    let tone = if !shape.ready {
        0xa66461
    } else if phase == Phase::Active {
        PATINA
    } else {
        0xab895a
    };
    let (x, y) = shape.center;
    let (u, v) = shape.direction;
    let angle = v.atan2(u);
    let mut pixel =
        |x: f32, y: f32| c.rect((x * 4.).round() as i32, (y * 4.).round() as i32, 3, 2, tone);
    use MeleeId::*;
    match shape.id {
        GroundAnchor => {
            for n in -12..=12 {
                let t = n as f32 * shape.radius / 12.;
                pixel(x + t * u, y + t * v);
            }
        }
        RetreatStake | EchoAnvil => {
            for n in (0..64).step_by(2) {
                let a = n as f32 * std::f32::consts::TAU / 64.;
                pixel(x + shape.radius * a.cos(), y + shape.radius * a.sin());
            }
            for n in -5..=5 {
                pixel(x + n as f32, y);
                pixel(x, y + n as f32);
            }
        }
        TwinVice => {
            for side in [-1., 1.] {
                let a = angle + side * 0.55;
                for n in (4..=28).step_by(2) {
                    let r = shape.radius * n as f32 / 28.;
                    pixel(x + r * a.cos(), y + r * a.sin());
                }
            }
        }
        _ => {
            let spread = match shape.id {
                EaveSpear => 0.2,
                MirrorStamp => 0.67,
                CounterLever => 0.91,
                RatchetLoop => 0.45,
                _ => 0.4,
            };
            for side in [-1., 1.] {
                let a = angle + side * spread;
                for n in (5..=28).step_by(3) {
                    let r = shape.radius * n as f32 / 28.;
                    pixel(x + r * a.cos(), y + r * a.sin());
                }
            }
        }
    }
}
