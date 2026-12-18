// SPDX-License-Identifier: GPL-3.0-only
//! Sixth rack page tools and their placed geometry. This layer is read-only.
use super::*;
use sparkshaft::delve::melee::{FieldView, WorkshopCue};
pub(super) fn draw(m: &mut Model<'_, '_>, id: MeleeId) {
    use MeleeId::*;
    match id {
        TripwireFork => {
            m.shaft(32, 5);
            m.part(
                &[
                    (30, -4),
                    (40, -14),
                    (61, -14),
                    (62, -8),
                    (47, -8),
                    (43, -3),
                    (43, 3),
                    (47, 8),
                    (62, 8),
                    (61, 14),
                    (40, 14),
                    (30, 4),
                ],
                IRON,
            );
            m.line((58, -12), (59, 12), LIGHT);
            m.rivet((36, 0));
        }
        RivetDrum => {
            m.shaft(34, 5);
            m.ring((48, 0), 16, EDGE);
            m.ring((48, 0), 12, COPPER);
            m.ring((48, 0), 7, IRON);
            for d in [-1, 1] {
                m.part(&[(46, 3 * d), (56, 9 * d), (44, 12 * d)], PATINA);
            }
            m.rivet((48, 0));
        }
        FluxVaner => {
            m.shaft(32, 4);
            m.part(
                &[
                    (30, -4),
                    (44, -14),
                    (65, -6),
                    (58, 1),
                    (65, 7),
                    (44, 13),
                    (30, 4),
                ],
                EDGE,
            );
            m.part(
                &[
                    (37, -4),
                    (44, -10),
                    (59, -6),
                    (53, 1),
                    (59, 7),
                    (44, 9),
                    (37, 3),
                ],
                PATINA,
            );
            m.line((44, -8), (44, 8), LIGHT);
        }
        ReturnReel => {
            m.shaft(42, 5);
            for (x, y) in [(41, -4), (52, 4)] {
                m.ring((x, y), 10, IRON);
                m.ring((x, y), 7, COPPER);
                m.rivet((x, y));
            }
            m.part(
                &[
                    (59, -8),
                    (68, -6),
                    (70, 3),
                    (66, 8),
                    (61, 8),
                    (66, 3),
                    (63, -2),
                ],
                LIGHT,
            );
        }
        FootCounter => {
            m.shaft(36, 5);
            m.part(
                &[
                    (33, -8),
                    (43, -17),
                    (62, -17),
                    (64, -10),
                    (66, 10),
                    (62, 17),
                    (43, 17),
                    (33, 8),
                ],
                IRON,
            );
            for y in [-8, 8] {
                m.part(
                    &[(44, y - 3), (60, y - 3), (64, y), (60, y + 3), (44, y + 3)],
                    COPPER,
                );
            }
            m.rivet((40, 0));
        }
        GuardianMeter => {
            m.shaft(35, 5);
            m.part(
                &[
                    (32, -5),
                    (41, -18),
                    (57, -18),
                    (65, -7),
                    (65, 7),
                    (57, 18),
                    (41, 18),
                    (32, 5),
                ],
                EDGE,
            );
            m.ring((49, 0), 13, IRON);
            m.line((49, 0), (55, -8), LIGHT);
            m.ring((49, 0), 3, COPPER);
        }
        ShotLens => {
            m.shaft(34, 5);
            m.part(&[(37, 0), (51, -20), (64, 0), (51, 20)], EDGE);
            m.part(&[(42, 0), (51, -15), (59, 0), (51, 15)], PATINA);
            m.line((47, -5), (56, 4), LIGHT);
            m.rivet((39, 0));
        }
        VoltmeterSeal => {
            m.shaft(33, 5);
            m.part(
                &[
                    (36, -9),
                    (44, -15),
                    (61, -14),
                    (65, -6),
                    (64, 7),
                    (57, 15),
                    (42, 15),
                    (35, 6),
                ],
                COPPER,
            );
            m.part(
                &[
                    (44, -10),
                    (51, -10),
                    (47, -2),
                    (58, -2),
                    (49, 11),
                    (49, 2),
                    (41, 2),
                ],
                LIGHT,
            );
        }
        _ => {}
    }
}
fn paint_shape(c: &mut Canvas<'_>, view: FieldView, armed: bool) {
    let a = view.at;
    let (x, y) = a;
    let color = if armed { 0xa0d8cf } else { 0xbe9c72 };
    let point = |c: &mut Canvas<'_>, x: f32, y: f32| {
        if (15. ..=369.).contains(&x) && (57. ..=201.).contains(&y) {
            c.rect(
                (x * 4.).round() as i32,
                (y * 4.).round() as i32,
                3,
                3,
                color,
            );
        }
    };
    let line = |c: &mut Canvas<'_>, p: (f32, f32), q: (f32, f32)| {
        for i in 0..=20 {
            let t = i as f32 / 20.;
            point(c, p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
        }
    };
    let ring = |c: &mut Canvas<'_>, radius: f32| {
        for i in 0..32 {
            let a = i as f32 * std::f32::consts::TAU / 32.;
            point(c, x + a.cos() * radius, y + a.sin() * radius);
        }
    };
    let (dx, dy) = view.dir;
    use MeleeId::*;
    match view.id {
        TripwireFork => {
            let rad = view.radius;
            line(
                c,
                (x - dy * rad, y + dx * rad),
                (x + dy * rad, y - dx * rad),
            );
            for sign in [-1., 1.] {
                let u = x - dy * rad * sign;
                let v = y + dx * rad * sign;
                line(c, (u - 3., v - 3.), (u + 3., v + 3.));
                line(c, (u - 3., v + 3.), (u + 3., v - 3.));
            }
        }
        RivetDrum => {
            ring(c, if view.age <= 8 { 15. } else { 26. });
            ring(c, 5.);
        }
        FluxVaner => {
            for f in [-8., 0., 8.] {
                line(
                    c,
                    (x - dy * f, y + dx * f),
                    (
                        x - dy * f + 7. * dx - 5. * dy,
                        y + dx * f + 7. * dy + 5. * dx,
                    ),
                );
            }
        }
        ReturnReel => {
            ring(c, 5.);
            ring(c, 8.);
            line(c, (x - 5., y), (x + 5., y));
        }
        FootCounter => {
            line(c, (x - 7., y - 7.), (x + 7., y - 7.));
            line(c, (x - 7., y + 7.), (x + 7., y + 7.));
            line(c, (x - 7., y - 7.), (x - 7., y + 7.));
            line(c, (x + 7., y - 7.), (x + 7., y + 7.));
        }
        GuardianMeter => {
            ring(c, 7.);
            line(c, (x, y), (x + 4., y - 5.));
        }
        ShotLens => {
            line(c, (x - 8., y), (x, y - 8.));
            line(c, (x, y - 8.), (x + 8., y));
            line(c, (x + 8., y), (x, y + 8.));
            line(c, (x, y + 8.), (x - 8., y));
        }
        VoltmeterSeal => {
            ring(c, view.radius);
            line(c, (x - 4., y), (x + 4., y));
            line(c, (x, y - 4.), (x, y + 4.));
        }
        ManaDynamo => {
            ring(c, view.radius);
            for f in [-0.28, 0., 0.28] {
                let v = (dx - dy * f, dy + dx * f);
                line(c, a, (x + v.0 * 13., y + v.1 * 13.));
            }
        }
        GearLedger => {
            ring(c, view.radius);
            for h in [-5., 0., 5.] {
                line(c, (x - 7., y + h), (x + 7., y + h + 2.));
            }
        }
        AfterglowClamp => {
            ring(c, view.radius);
            line(c, (x - 7., y - 6.), (x - 4., y + 2.));
            line(c, (x - 4., y + 2.), (x + 4., y - 2.));
            line(c, (x + 4., y - 2.), (x + 7., y + 6.));
        }
        FalseNeedle => {
            ring(c, view.radius);
            line(c, (x - dx * 9., y - dy * 9.), (x + dx * 13., y + dy * 13.));
            line(
                c,
                (x + dx * 13., y + dy * 13.),
                (x + dx * 5. - dy * 6., y + dy * 5. + dx * 6.),
            );
        }
        AftershockProbe => {
            ring(c, view.radius);
            ring(c, 7.);
            ring(c, 3.);
        }
        DashDynamo => {
            ring(c, view.radius);
            for h in [-5., 5.] {
                line(c, (x + h - 3., y - 4.), (x + h + 1., y));
                line(c, (x + h + 1., y), (x + h - 3., y + 4.));
            }
        }
        PairTribunal => {
            ring(c, view.radius);
            line(c, (x - 8., y + 2.), (x + 4., y - 7.));
            line(c, (x - 4., y + 7.), (x + 8., y - 2.));
        }
        KillAbacus => {
            ring(c, view.radius);
            ring(c, 12.);
            for u in [-5., 0., 5.] {
                line(c, (x + u, y - 3.), (x + u, y + 3.));
            }
        }
        WardRoot => {
            ring(c, view.radius);
            line(c, (x - 7., y), (x - 4., y - 5.));
            line(c, (x - 4., y - 5.), (x + 4., y - 5.));
            line(c, (x + 4., y - 5.), (x + 7., y));
        }
        SwapCam => {
            ring(c, view.radius);
            for u in [-6., 4.] {
                line(c, (x + u, y - 5.), (x + u + 3., y));
                line(c, (x + u + 3., y), (x + u, y + 5.));
            }
        }
        SpringJaw => {
            ring(c, view.radius);
            line(c, (x - 7., y + 4.), (x, y - 5.));
            line(c, (x, y - 5.), (x + 7., y + 4.));
        }
        FuseTong => {
            ring(c, view.radius);
            line(c, (x - 5., y - 5.), (x + 5., y + 5.));
            line(c, (x + 5., y - 5.), (x - 5., y + 5.));
        }
        VentLoom => {
            ring(c, view.radius);
            for u in [-6., 0., 6.] {
                line(c, (x + u, y + 4.), (x + u + 2., y - 6.));
            }
        }
        CoverLatch => {
            ring(c, 12.);
            for h in [-5., 5.] {
                line(c, (x - 6., y + h), (x + 6., y + h));
            }
            line(c, (x - 6., y - 5.), (x - 6., y + 5.));
        }
        TwinForging => {
            ring(c, view.radius);
            line(c, (x - 8., y - 4.), (x + 8., y - 4.));
            line(c, (x - 5., y + 4.), (x + 5., y + 4.));
        }
        CrownCounter => {
            ring(c, view.radius);
            line(c, (x - 7., y + 4.), (x - 5., y - 5.));
            line(c, (x - 5., y - 5.), (x, y + 1.));
            line(c, (x, y + 1.), (x + 5., y - 5.));
            line(c, (x + 5., y - 5.), (x + 7., y + 4.));
        }
        _ => {}
    }
    if armed {
        let fill = 32.0 * (view.ttl.saturating_sub(view.age) as f32) / view.ttl.max(1) as f32;
        if (57. ..=198.).contains(&y) && (19. ..=363.).contains(&x) {
            c.rect((x * 4.) as i32 - 16, (y * 4.) as i32 + 5, 32, 3, 0x1f2d37);
            c.rect(
                (x * 4.) as i32 - 16,
                (y * 4.) as i32 + 5,
                fill.ceil() as i32,
                2,
                color,
            );
        }
    }
}
pub(crate) fn cue(out: &mut [u8], shape: WorkshopCue, phase: Phase) {
    if !hi_canvas::is_native(out) || phase == Phase::Recovery || !shape.ready {
        return;
    }
    paint_shape(
        &mut Canvas::new(out),
        FieldView {
            id: shape.id,
            at: shape.origin,
            dir: shape.aim,
            age: 0,
            ttl: 0,
            radius: shape.radius,
        },
        false,
    );
}
pub(crate) fn placed(out: &mut [u8], view: FieldView) {
    if hi_canvas::is_native(out) {
        paint_shape(&mut Canvas::new(out), view, true);
    }
}
