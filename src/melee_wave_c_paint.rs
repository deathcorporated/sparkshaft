// SPDX-License-Identifier: GPL-3.0-only
//! Original native motifs for the third rack page. Different silhouettes use
//! geometry, not simple palette replacement.
use super::*;
use sparkshaft::delve::melee::WorkshopCue;

pub(super) fn draw(m: &mut Model<'_, '_>, id: MeleeId) {
    use MeleeId::*;
    match id {
        FerrulePin => {
            m.shaft(32, 5);
            m.part(
                &[
                    (29, -13),
                    (43, -13),
                    (43, -5),
                    (60, -5),
                    (69, 0),
                    (60, 5),
                    (43, 5),
                    (43, 13),
                    (29, 13),
                ],
                EDGE,
            );
            m.part(&[(32, -10), (40, -10), (40, 10), (32, 10)], COPPER);
            m.line((42, 0), (64, 0), LIGHT);
            m.rivet((36, 0));
        }
        BracketJaw => {
            m.shaft(28, 6);
            for sign in [-1, 1] {
                m.part(
                    &[
                        (27, sign * 4),
                        (38, sign * 19),
                        (54, sign * 18),
                        (62, sign * 6),
                        (52, sign * 10),
                        (43, sign * 10),
                        (34, sign * 3),
                    ],
                    IRON,
                );
                m.line((38, sign * 18), (54, sign * 17), LIGHT);
                m.line((45, sign * 10), (56, sign * 10), COPPER);
            }
            m.ring((30, 0), 9, EDGE);
            m.rivet((30, 0));
        }
        CableWinch => {
            m.shaft(42, 5);
            m.ring((38, 0), 15, EDGE);
            m.ring((38, 0), 11, COPPER);
            m.ring((38, 0), 7, IRON);
            for d in [-5, 0, 5] {
                m.line((33, d), (43, d), PATINA);
            }
            m.part(
                &[
                    (50, -4),
                    (63, -9),
                    (69, -6),
                    (65, 2),
                    (58, 5),
                    (55, 1),
                    (62, -2),
                    (50, 1),
                ],
                LIGHT,
            );
        }
        SootSpreader => {
            m.shaft(27, 5);
            m.part(
                &[
                    (27, -6),
                    (37, -16),
                    (51, -16),
                    (59, -8),
                    (63, -8),
                    (63, 8),
                    (59, 8),
                    (51, 16),
                    (37, 16),
                    (27, 6),
                ],
                EDGE,
            );
            m.part(
                &[
                    (34, -5),
                    (39, -12),
                    (49, -12),
                    (56, -5),
                    (56, 5),
                    (49, 12),
                    (39, 12),
                    (34, 5),
                ],
                COPPER,
            );
            for y in [-5, 0, 5] {
                m.line((42, y), (59, y), PATINA);
                m.rivet((37, y));
            }
        }
        BaffleRake => {
            m.shaft(37, 5);
            m.part(
                &[
                    (34, -18),
                    (47, -18),
                    (47, -11),
                    (64, -11),
                    (64, -6),
                    (48, -6),
                    (48, -2),
                    (67, -2),
                    (67, 2),
                    (48, 2),
                    (48, 6),
                    (64, 6),
                    (64, 11),
                    (47, 11),
                    (47, 18),
                    (34, 18),
                ],
                EDGE,
            );
            m.line((38, -14), (38, 14), COPPER);
            for y in [-8, 0, 8] {
                m.line((44, y), (62, y), LIGHT);
            }
        }
        OrbitCutter => {
            m.shaft(36, 5);
            for (x, y) in [(42, -10), (53, 8)] {
                m.ring((x, y), 13, EDGE);
                m.ring((x, y), 10, PATINA);
                m.ring((x, y), 7, IRON);
                m.line((x - 6, y - 4), (x + 6, y + 4), LIGHT);
            }
            m.rivet((47, 0));
        }
        BoilerBrake => {
            m.shaft(40, 8);
            m.part(
                &[
                    (34, -9),
                    (42, -18),
                    (61, -18),
                    (60, -10),
                    (69, -10),
                    (69, 10),
                    (60, 10),
                    (61, 18),
                    (42, 18),
                    (34, 9),
                ],
                IRON,
            );
            m.part(&[(43, -14), (56, -14), (56, 14), (43, 14)], COPPER);
            for x in [45, 50, 54] {
                m.line((x, -11), (x, 11), LIGHT);
            }
            m.rivet((64, -5));
            m.rivet((64, 5));
        }
        RivetDismantler => {
            m.shaft(42, 5);
            m.part(
                &[
                    (43, -6),
                    (50, -17),
                    (63, -17),
                    (69, -10),
                    (63, -4),
                    (57, -7),
                    (52, -3),
                    (52, 3),
                    (57, 7),
                    (63, 4),
                    (69, 10),
                    (63, 17),
                    (50, 17),
                    (43, 6),
                ],
                EDGE,
            );
            m.line((52, -14), (62, -14), LIGHT);
            m.line((52, 14), (62, 14), LIGHT);
            m.ring((45, 0), 8, COPPER);
            m.rivet((45, 0));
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
        0xa36c66
    } else if phase == Phase::Active {
        PATINA
    } else {
        0xd6ac6a
    };
    let (a, b) = (shape.here, shape.origin);
    let angle = shape.aim.1.atan2(shape.aim.0);
    let pixels = |c: &mut Canvas<'_>, x: f32, y: f32| {
        if (14. ..=370.).contains(&x) && (57. ..=202.).contains(&y) {
            c.rect((x * 4.).round() as i32, (y * 4.).round() as i32, 3, 2, tone);
        }
    };
    let ring = |c: &mut Canvas<'_>, q: (f32, f32), rad: f32| {
        for k in (0..60).step_by(2) {
            let t = std::f32::consts::TAU * k as f32 / 60.;
            pixels(c, q.0 + t.cos() * rad, q.1 + t.sin() * rad);
        }
    };
    let line = |c: &mut Canvas<'_>, q: (f32, f32), r: (f32, f32)| {
        for k in 0..=17 {
            let f = k as f32 / 17.;
            pixels(c, q.0 + (r.0 - q.0) * f, q.1 + (r.1 - q.1) * f);
        }
    };
    match shape.id {
        MeleeId::OrbitCutter => {
            ring(&mut c, b, shape.radius);
            ring(&mut c, a, shape.radius);
        }
        MeleeId::SootSpreader if shape.point.is_some() => {
            ring(&mut c, shape.point.unwrap(), 17.);
        }
        MeleeId::CableWinch if shape.point.is_some() => {
            line(&mut c, a, shape.point.unwrap());
        }
        MeleeId::BoilerBrake => {
            for side in [-1., 1.] {
                let u = angle + side * 0.97;
                line(&mut c, a, (a.0 + 25. * u.cos(), a.1 + 25. * u.sin()));
                let q = (b.0 + side * 4., b.1 - 4.);
                line(&mut c, q, (q.0, q.1 + 8.));
            }
        }
        _ => {
            let spread = shape.id.spec().cone.clamp(-1., 1.).acos().min(1.05);
            for side in [-1., 1.] {
                let t = angle + side * spread;
                line(
                    &mut c,
                    a,
                    (a.0 + shape.radius * t.cos(), a.1 + shape.radius * t.sin()),
                );
            }
        }
    }
    if let Some(q) = shape.point {
        for offset in [-5., 0., 5.] {
            pixels(&mut c, q.0 + offset, q.1 - 5.);
            pixels(&mut c, q.0 + offset, q.1 + 5.);
            pixels(&mut c, q.0 - 5., q.1 + offset);
            pixels(&mut c, q.0 + 5., q.1 + offset);
        }
    }
}
