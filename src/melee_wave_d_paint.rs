// SPDX-License-Identifier: GPL-3.0-only
//! Distinct native tool silhouettes and stable shape cues for page IV.
use super::*;
use sparkshaft::delve::melee::WorkshopCue;
pub(super) fn draw(m: &mut Model<'_, '_>, id: MeleeId) {
    use MeleeId::*;
    m.shaft(34, 5);
    match id {
        TallyBlade => {
            m.part(
                &[
                    (26, -5),
                    (38, -11),
                    (59, -11),
                    (69, -6),
                    (58, -1),
                    (55, 5),
                    (40, 5),
                    (31, 9),
                ],
                EDGE,
            );
            m.line((38, -9), (59, -9), LIGHT);
            for x in [40, 45, 50, 55] {
                m.line((x, -7), (x, 0), COPPER);
            }
        }
        Tailcomb => {
            m.part(
                &[
                    (37, -7),
                    (46, -20),
                    (57, -19),
                    (62, -12),
                    (65, 2),
                    (61, 11),
                    (52, 13),
                    (46, 9),
                    (49, 5),
                    (56, 5),
                    (56, -6),
                    (53, -12),
                    (47, -10),
                    (45, 2),
                    (37, 4),
                ],
                IRON,
            );
            m.line((46, -18), (55, -17), LIGHT);
            m.ring((46, 0), 6, COPPER);
        }
        AxialComb => {
            m.ring((32, 0), 8, COPPER);
            for d in [-1, 1] {
                m.part(
                    &[
                        (31, 5 * d),
                        (39, 19 * d),
                        (51, 22 * d),
                        (58, 14 * d),
                        (55, 8 * d),
                        (49, 15 * d),
                        (44, 13 * d),
                        (38, 3 * d),
                    ],
                    EDGE,
                );
                m.line((40, 17 * d), (50, 20 * d), LIGHT);
            }
        }
        SafetyFork => {
            m.part(
                &[
                    (37, -5),
                    (43, -11),
                    (47, -21),
                    (52, -19),
                    (52, -7),
                    (59, -7),
                    (63, -13),
                    (67, -10),
                    (64, -3),
                    (54, 2),
                    (48, 6),
                    (39, 7),
                ],
                EDGE,
            );
            m.line((48, -17), (48, -9), LIGHT);
            m.ring((43, 1), 7, PATINA);
        }
        TorqueSling => {
            m.part(
                &[
                    (27, -6),
                    (41, -20),
                    (56, -18),
                    (66, -8),
                    (70, 4),
                    (65, 13),
                    (56, 13),
                    (62, 5),
                    (57, -3),
                    (46, -7),
                    (42, 3),
                    (36, 8),
                ],
                IRON,
            );
            for j in 0..4 {
                let x = 36 + j * 6;
                m.line((x, -5), (x + 3, 5), COPPER);
            }
            m.line((42, -18), (56, -16), LIGHT);
        }
        HallmarkCompass => {
            m.ring((33, 0), 11, EDGE);
            m.ring((33, 0), 8, IRON);
            m.rivet((33, 0));
            m.part(
                &[
                    (37, -6),
                    (48, -12),
                    (57, -13),
                    (69, 4),
                    (64, 9),
                    (54, -5),
                    (39, 1),
                ],
                LIGHT,
            );
            m.part(
                &[
                    (36, 5),
                    (48, 14),
                    (57, 16),
                    (63, 6),
                    (57, 5),
                    (52, 9),
                    (39, 1),
                ],
                COPPER,
            );
        }
        DodgeCleaver => {
            m.part(
                &[
                    (29, -4),
                    (43, -17),
                    (61, -22),
                    (70, -17),
                    (63, -1),
                    (57, 11),
                    (41, 13),
                    (33, 6),
                ],
                EDGE,
            );
            m.part(
                &[
                    (35, -3),
                    (46, -13),
                    (61, -18),
                    (66, -15),
                    (59, -1),
                    (55, 7),
                    (43, 10),
                    (36, 5),
                ],
                IRON,
            );
            m.line((45, -12), (62, -16), LIGHT);
            m.line((51, 4), (59, -5), PATINA);
        }
        VentWick => {
            m.part(
                &[
                    (32, -9),
                    (41, -15),
                    (61, -15),
                    (66, -7),
                    (65, 7),
                    (61, 15),
                    (41, 15),
                    (32, 7),
                ],
                IRON,
            );
            for y in [-9, -3, 3, 9] {
                m.line((42, y), (63, y), PATINA);
                // A louver is two native pixels tall so its material does not
                // vanish at 2× integer review/thumbnail sampling.
                m.line((43, y + 1), (62, y + 1), PATINA);
            }
            m.ring((39, 0), 7, COPPER);
        }
        _ => {}
    }
}
pub(crate) fn cue(out: &mut [u8], shape: WorkshopCue, phase: Phase) {
    if !hi_canvas::is_native(out) || phase == Phase::Recovery {
        return;
    }
    let mut c = Canvas::new(out);
    let tone = if !shape.ready {
        0xa37069
    } else if phase == Phase::Active {
        PATINA
    } else {
        0xcbb17d
    };
    let line = |c: &mut Canvas<'_>, p: (f32, f32), q: (f32, f32)| {
        for n in 0..=16 {
            let f = n as f32 / 16.;
            let x = p.0 + (q.0 - p.0) * f;
            let y = p.1 + (q.1 - p.1) * f;
            if (15. ..=369.).contains(&x) && (57. ..=201.).contains(&y) {
                c.rect((x * 4.).round() as i32, (y * 4.).round() as i32, 3, 2, tone);
            }
        }
    };
    let a = shape.here;
    let forward = |f: f32, side: f32| {
        (
            a.0 + f * shape.aim.0 - side * shape.aim.1,
            a.1 + f * shape.aim.1 + side * shape.aim.0,
        )
    };
    if shape.id == MeleeId::HallmarkCompass
        && let Some(q) = shape.point
    {
        line(&mut c, a, shape.origin);
        line(&mut c, shape.origin, q);
    } else if shape.id == MeleeId::VentWick
        && let Some(q) = shape.point
    {
        for side in [-6., 6.] {
            line(&mut c, (q.0 + side, q.1 - 27.), (q.0 + side, q.1 + 27.));
        }
    } else if shape.id == MeleeId::AxialComb {
        for sign in [-1., 1.] {
            for side in [-11., 11.] {
                line(
                    &mut c,
                    forward(sign * 8., 0.),
                    forward(sign * shape.radius, side),
                );
            }
        }
    } else if shape.id == MeleeId::TorqueSling {
        line(&mut c, a, forward(-12., 0.));
        line(&mut c, forward(-12., 0.), forward(-7., 4.));
        line(&mut c, forward(-12., 0.), forward(-7., -4.));
    } else {
        for side in [-11., 11.] {
            line(&mut c, forward(6., 0.), forward(shape.radius, side));
        }
    }
    if let Some(q) = shape.point {
        for sign in [-1., 1.] {
            line(
                &mut c,
                (q.0 + sign * 5., q.1 - 5.),
                (q.0 + sign * 5., q.1 + 5.),
            );
        }
    }
}
