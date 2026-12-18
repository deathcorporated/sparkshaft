// SPDX-License-Identifier: GPL-3.0-only
//! Native geometry for the fifth tool page and maintenance tells.
use super::*;
use sparkshaft::delve::melee::WorkshopCue;
pub(super) fn draw(m: &mut Model<'_, '_>, id: MeleeId) {
    use MeleeId::*;
    m.shaft(35, 5);
    match id {
        MarkFerry => {
            for x in [44, 62] {
                m.part(&[(x - 8, -1), (x, -13), (x + 8, -1), (x, 11)], EDGE);
                m.part(&[(x - 5, -1), (x, -9), (x + 5, -1), (x, 7)], PATINA);
            }
            m.line((40, 0), (66, 0), COPPER);
        }
        GroundPlate => {
            m.part(
                &[
                    (34, -7),
                    (43, -20),
                    (61, -20),
                    (67, -6),
                    (67, 6),
                    (61, 20),
                    (43, 20),
                    (34, 7),
                ],
                IRON,
            );
            m.part(
                &[(43, -15), (57, -15), (62, -5), (62, 5), (57, 15), (43, 15)],
                COPPER,
            );
            for y in [-9, 0, 9] {
                m.line((47, y), (57, y), LIGHT);
            }
        }
        SnapTether => {
            m.ring((40, 0), 10, EDGE);
            m.ring((40, 0), 7, COPPER);
            m.part(
                &[
                    (47, -4),
                    (58, -9),
                    (68, -5),
                    (66, 3),
                    (60, 6),
                    (57, 2),
                    (63, -1),
                    (58, -4),
                    (46, 3),
                ],
                LIGHT,
            );
            m.line((38, -5), (38, 5), PATINA);
        }
        ShotTurner => {
            m.part(
                &[
                    (30, -6),
                    (43, -17),
                    (64, -15),
                    (57, -9),
                    (48, -3),
                    (52, 4),
                    (67, 9),
                    (63, 14),
                    (49, 15),
                    (39, 7),
                    (30, 4),
                ],
                IRON,
            );
            m.line((43, -15), (60, -13), LIGHT);
            m.line((50, 3), (64, 10), COPPER);
            m.rivet((43, 0));
        }
        CorridorGauge => {
            for d in [-1, 1] {
                m.part(
                    &[
                        (32, 4 * d),
                        (40, 18 * d),
                        (52, 18 * d),
                        (57, 13 * d),
                        (49, 8 * d),
                        (41, 9 * d),
                        (37, 3 * d),
                    ],
                    COPPER,
                );
                m.line((42, 16 * d), (51, 16 * d), LIGHT);
            }
            m.ring((44, 0), 7, EDGE);
            m.rivet((44, 0));
        }
        CrownShear => {
            for d in [-1, 1] {
                m.part(
                    &[
                        (34, 3 * d),
                        (46, 4 * d),
                        (58, 18 * d),
                        (66, 17 * d),
                        (69, 8 * d),
                        (60, 12 * d),
                        (55, 5 * d),
                        (45, 1 * d),
                        (34, -2 * d),
                    ],
                    LIGHT,
                );
                m.line((46, 3 * d), (60, 15 * d), COPPER);
            }
            m.rivet((43, 0));
        }
        PortFitter => {
            for (x, y) in [(43, -7), (59, 7)] {
                m.ring((x, y), 12, EDGE);
                m.ring((x, y), 9, IRON);
                m.ring((x, y), 5, COPPER);
                m.line((x - 4, y), (x + 4, y), PATINA);
            }
            m.line((45, -5), (56, 5), LIGHT);
        }
        ChainPress => {
            m.part(
                &[
                    (32, -7),
                    (42, -17),
                    (60, -17),
                    (65, -11),
                    (55, -6),
                    (45, -7),
                    (38, -2),
                ],
                COPPER,
            );
            m.part(
                &[
                    (32, 7),
                    (42, 17),
                    (60, 17),
                    (65, 11),
                    (55, 6),
                    (45, 7),
                    (38, 2),
                ],
                IRON,
            );
            for x in [46, 52, 58] {
                m.line((x, -12), (x, 12), LIGHT);
            }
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
        0x9f6c68
    } else if phase == Phase::Active {
        PATINA
    } else {
        0xd8ac78
    };
    let draw = |c: &mut Canvas<'_>, q: (f32, f32)| {
        if (14. ..=370.).contains(&q.0) && (57. ..=202.).contains(&q.1) {
            c.rect(
                (q.0 * 4.).round() as i32,
                (q.1 * 4.).round() as i32,
                3,
                2,
                tone,
            );
        }
    };
    let line = |c: &mut Canvas<'_>, a: (f32, f32), b: (f32, f32)| {
        for n in 0..=16 {
            let t = n as f32 / 16.;
            draw(c, (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
        }
    };
    let ring = |c: &mut Canvas<'_>, p: (f32, f32), rad: f32| {
        for n in 0..30 {
            let alpha = n as f32 * std::f32::consts::TAU / 30.;
            draw(c, (p.0 + alpha.cos() * rad, p.1 + alpha.sin() * rad));
        }
    };
    let (x, y) = shape.here;
    use MeleeId::*;
    if let Some(p) = shape.point {
        match shape.id {
            MarkFerry | PortFitter | ChainPress => {
                ring(&mut c, shape.origin, 5.);
                line(&mut c, shape.origin, p);
                ring(&mut c, p, 5.);
            }
            GroundPlate | CrownShear => {
                line(&mut c, (x, y), p);
                ring(&mut c, p, if shape.id == GroundPlate { 13. } else { 20. });
            }
            ShotTurner => {
                let a = shape.aim.1.atan2(shape.aim.0) + 0.50;
                line(&mut c, (x, y), p);
                line(&mut c, p, (p.0 + a.cos() * 14., p.1 + a.sin() * 14.));
            }
            _ => {
                line(&mut c, (x, y), p);
                ring(&mut c, p, 4.);
            }
        }
    } else {
        let a = shape.aim.1.atan2(shape.aim.0);
        for side in [-0.48, 0.48] {
            let q = (
                x + (a + side).cos() * shape.radius,
                y + (a + side).sin() * shape.radius,
            );
            line(&mut c, (x, y), q);
        }
    }
}
