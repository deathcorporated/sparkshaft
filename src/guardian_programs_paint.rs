// SPDX-License-Identifier: GPL-3.0-only
use crate::{
    font,
    hi_canvas::{self, Canvas},
};
use sparkshaft::delve::guardian_programs::{Cue, Desk, Mechanic, PAGE, Phase, Point};
use sparkshaft::delve::guardian_trials::GuardianDesk;
use sparkshaft::delve_layout::Rect;
const INK: u32 = 0x211c29;
const METAL: u32 = 0x52636c;
const BRASS: u32 = 0xb5805b;
const WARN: u32 = 0xc3a475;
const HOT: u32 = 0xdb865f;
const SAFE: u32 = 0x87c9b8;
fn px(n: f32) -> i32 {
    (n * 4.).round() as i32
}
fn range(p: Point) -> bool {
    (16. ..=368.).contains(&p.0) && (57. ..=203.).contains(&p.1)
}
fn rock(cover: &[Rect], p: Point) -> bool {
    cover.iter().any(|r| {
        p.0 >= r.x as f32
            && p.0 < (r.x + r.w) as f32
            && p.1 >= r.y as f32
            && p.1 < (r.y + r.h) as f32
    })
}
fn dash(c: &mut Canvas, a: Point, b: Point, col: u32, cover: &[Rect]) {
    let d = (b.0 - a.0, b.1 - a.1);
    let n = d.0.hypot(d.1).ceil().clamp(1., 420.) as usize;
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let p = (a.0 + d.0 * t, a.1 + d.1 * t);
        if rock(cover, p) {
            break;
        }
        if i % 3 == 0 && range(p) {
            c.rect(px(p.0), px(p.1), 4, 2, col);
        }
    }
}
fn ring(c: &mut Canvas, p: Point, r: f32, col: u32) {
    for k in 0..56 {
        let angle = k as f32 * std::f32::consts::TAU / 56.;
        let q = (p.0 + r * angle.cos(), p.1 + r * angle.sin());
        if range(q) {
            c.rect(px(q.0), px(q.1), 4, 2, col);
        }
    }
}
pub(crate) fn cue(out: &mut [u8], s: Cue, cover: &[Rect], reduced: bool) {
    if !hi_canvas::is_native(out) || s.phase == Phase::Rest {
        return;
    }
    let mut c = Canvas::new(out);
    let primary = if s.phase == Phase::Live { HOT } else { WARN };
    let core = (192., 90.);
    use Mechanic::*;
    match s.kind {
        Spokes => {
            let angle = (s.point.1 - core.1).atan2(s.point.0 - core.0)
                + if s.phase == Phase::Live && s.tick >= 15 {
                    0.52
                } else {
                    0.
                };
            for k in 0..6 {
                let a = angle + k as f32 * std::f32::consts::PI / 3.;
                dash(
                    &mut c,
                    core,
                    (core.0 + a.cos() * 215., core.1 + a.sin() * 215.),
                    primary,
                    cover,
                );
            }
        }
        Sump => {
            let (a, b) = if s.point.0 >= 192. {
                (201., 368.)
            } else {
                (16., 183.)
            };
            let col = if s.marked { SAFE } else { primary };
            for y in [62., 196.] {
                dash(&mut c, (a, y), (b, y), col, &[]);
            }
            ring(&mut c, s.pin, 14., col);
        }
        Memory => {
            for (i, p) in s.history.into_iter().enumerate() {
                if s.phase != Phase::Tell || s.tick >= [12, 27, 42][i] {
                    ring(
                        &mut c,
                        p,
                        17.,
                        if s.phase == Phase::Live && usize::from(s.tick / 9) == i {
                            HOT
                        } else {
                            WARN
                        },
                    );
                    for n in 0..=i {
                        c.rect(px(p.0) - 7 + n as i32 * 6, px(p.1), 3, 5, WARN);
                    }
                }
            }
        }
        Brake => {
            dash(&mut c, core, s.point, primary, cover);
            for y in [102, 108, 115] {
                c.rect(px(188.), px(y as f32), 32, 3, primary);
            }
        }
        Noise => {
            ring(
                &mut c,
                s.history[2],
                if s.marked { 26. } else { 7. },
                if s.marked { primary } else { SAFE },
            );
        }
        Airlock => ring(&mut c, s.pin, 23., SAFE),
        Counterflow => {
            let sign = if s.point.0 >= 192. { -1. } else { 1. }; // actionable safe direction.
            for y in [89., 136., 184.] {
                let p = (192. + 40. * sign, y);
                dash(&mut c, (192., y), p, SAFE, &[]);
                dash(&mut c, (p.0 - sign * 11., y - 7.), p, SAFE, &[]);
                dash(&mut c, (p.0 - sign * 11., y + 7.), p, SAFE, &[]);
            }
        }
        Cantilever => {
            let start = if s.point.0 < 192. { 99. } else { 287. };
            let end = 384. - start;
            let col = primary;
            for dy in [-12., 0., 12.] {
                dash(
                    &mut c,
                    (start, s.pin.1 + dy),
                    (end, s.pin.1 + dy),
                    col,
                    cover,
                );
            }
        }
        GateLatch => {
            let hue = if s.marked { SAFE } else { primary };
            dash(&mut c, (s.pin.0, 148.), (s.pin.0, 201.), hue, &[]);
            ring(&mut c, s.pin, 11., hue);
        }
        Watchglass => {
            dash(&mut c, s.pin, s.point, primary, cover);
            ring(&mut c, s.pin, 6., WARN);
        }
        Tension => ring(&mut c, core, 87., SAFE),
        GravitySeal => {
            ring(&mut c, s.point, 47., primary);
            if !reduced && s.phase == Phase::Live && s.tick == 8 {
                ring(&mut c, s.point, 42., BRASS);
            }
        }
        Orientation => {
            ring(&mut c, s.pin, 10., SAFE);
            let d = (s.pin.0 - s.point.0, s.pin.1 - s.point.1);
            let near = (s.pin.0 - d.0 * 0.23, s.pin.1 - d.1 * 0.23);
            dash(&mut c, near, s.pin, SAFE, cover);
            c.rect(px(s.pin.0) - 6, px(s.pin.1) - 2, 12, 4, primary);
        }
        TwoFuses => {
            for (i, p) in [s.pin, (227., 151.)].into_iter().enumerate() {
                let active = i < usize::from(s.progress);
                ring(&mut c, p, 13., if active { SAFE } else { primary });
                for k in 0..=i {
                    c.rect(
                        px(p.0) - 6 + k as i32 * 7,
                        px(p.1),
                        5,
                        8,
                        if active { SAFE } else { primary },
                    );
                }
            }
        }
        Dwell => {
            ring(&mut c, s.pin, 15., if s.marked { SAFE } else { primary });
            c.rect(px(s.pin.0) - 24, px(s.pin.1) + 13, 48, 5, INK);
            c.rect(
                px(s.pin.0) - 24,
                px(s.pin.1) + 13,
                48 * i32::from(s.progress.min(18)) / 18,
                5,
                SAFE,
            );
        }
        Baffle => {
            let hue = if s.marked { SAFE } else { primary };
            ring(&mut c, s.pin, 8., hue);
            c.rect(px(s.pin.0) - 12, px(s.pin.1) - 9, 24, 18, METAL);
            c.rect(px(s.pin.0) - 6, px(s.pin.1) - 3, 12, 6, hue);
        }
        WeaponScan => {
            let y = px(s.point.1) - 38;
            let x = px(s.point.0);
            c.rect(x - 13, y - 8, 26, 16, INK);
            c.rect(x - 9, y - 5, 18, 4, primary);
            c.rect(x - 5, y + 1, 4, 5, SAFE);
        }
        HaulTether => {
            ring(&mut c, s.pin, 54., SAFE);
            ring(&mut c, s.pin, 8., if s.marked { SAFE } else { primary });
        }
        SteppingStones => {
            for (i, p) in [s.pin, (224., 136.)].into_iter().enumerate() {
                let due = if s.phase == Phase::Tell || s.tick <= 7 {
                    i == 0
                } else {
                    i == 1
                };
                ring(&mut c, p, 19., if due { SAFE } else { primary });
                for n in 0..=i {
                    c.rect(
                        px(p.0) - 8 + n as i32 * 7,
                        px(p.1),
                        4,
                        7,
                        if due { SAFE } else { primary },
                    );
                }
            }
        }
        BlueShift => {
            let hue = if s.marked { SAFE } else { primary };
            let (x, y) = s.pin;
            for d in [-5., 5.] {
                dash(&mut c, (x + d, y - 24.), (x + d, y + 24.), hue, &[]);
            }
        }
    }
}
fn shape(c: &mut Canvas, center: Point, points: &[(i32, i32)], hue: u32) {
    let mut projected = [(0, 0); 14];
    let (x, y) = (px(center.0), px(center.1));
    for (i, &(u, v)) in points.iter().enumerate() {
        projected[i] = (x + u, y + v);
    }
    c.poly(&projected[..points.len()], hue);
}
const BODIES: [&[(i32, i32)]; 20] = [
    &[
        (-35, 3),
        (-22, -17),
        (-15, -12),
        (-11, -37),
        (11, -37),
        (15, -12),
        (22, -17),
        (35, 3),
        (18, 16),
        (15, 30),
        (-15, 30),
        (-18, 16),
    ],
    &[
        (-34, -21),
        (32, -20),
        (32, 13),
        (18, 25),
        (-20, 25),
        (-34, 13),
    ],
    &[
        (-28, -28),
        (26, -31),
        (34, -9),
        (25, 23),
        (-23, 23),
        (-32, -7),
    ],
    &[
        (-41, -13),
        (-24, -31),
        (21, -31),
        (38, -12),
        (31, 20),
        (-32, 20),
    ],
    &[
        (-16, -30),
        (17, -30),
        (29, -14),
        (41, -8),
        (34, 21),
        (-25, 25),
        (-43, 2),
        (-39, -17),
    ],
    &[
        (-36, -30),
        (-6, -30),
        (-6, -9),
        (6, -9),
        (6, -30),
        (36, -30),
        (36, 20),
        (14, 27),
        (-14, 27),
        (-36, 20),
    ],
    &[
        (-39, -12),
        (-23, -24),
        (-8, -17),
        (8, -31),
        (26, -16),
        (39, 10),
        (21, 26),
        (-23, 25),
    ],
    &[
        (-54, -11),
        (17, -25),
        (39, -11),
        (32, 15),
        (12, 26),
        (-22, 19),
        (-34, 0),
        (-53, 2),
    ],
    &[
        (-23, -36),
        (22, -34),
        (39, -18),
        (32, 10),
        (10, 15),
        (7, 32),
        (-11, 30),
        (-14, 13),
        (-34, 8),
    ],
    &[
        (-36, -8),
        (-22, -29),
        (0, -36),
        (25, -26),
        (37, -6),
        (25, 22),
        (0, 28),
        (-27, 16),
    ],
    &[
        (-37, -6),
        (-25, -22),
        (-11, -18),
        (-11, -36),
        (12, -37),
        (16, -19),
        (28, -22),
        (38, -4),
        (22, 18),
        (-22, 20),
    ],
    &[
        (-28, -32),
        (27, -32),
        (42, -10),
        (43, 12),
        (21, 30),
        (-21, 30),
        (-42, 14),
        (-41, -10),
    ],
    &[
        (-43, -3),
        (-17, -31),
        (18, -34),
        (39, -6),
        (25, 24),
        (-22, 25),
    ],
    &[
        (-31, -22),
        (-18, -28),
        (-10, -9),
        (10, -9),
        (17, -28),
        (29, -22),
        (35, 15),
        (19, 27),
        (-19, 27),
        (-35, 14),
    ],
    &[
        (-38, -13),
        (-17, -34),
        (19, -33),
        (40, -14),
        (36, 22),
        (-36, 22),
    ],
    &[
        (-42, -20),
        (-18, -20),
        (-14, -29),
        (18, -27),
        (22, -17),
        (41, -12),
        (26, 26),
        (-27, 26),
    ],
    &[
        (-23, -35),
        (24, -35),
        (24, -20),
        (35, -15),
        (25, 28),
        (-25, 28),
        (-35, -15),
        (-23, -20),
    ],
    &[
        (-48, -14),
        (-25, -15),
        (-18, -31),
        (17, -31),
        (26, -15),
        (46, -3),
        (36, 17),
        (12, 26),
        (-24, 22),
    ],
    &[
        (-39, -17),
        (-17, -17),
        (-17, -33),
        (14, -33),
        (14, -15),
        (39, -14),
        (36, 22),
        (-38, 22),
    ],
    &[
        (-37, -31),
        (-12, -27),
        (-3, -8),
        (3, -8),
        (11, -27),
        (39, -28),
        (39, 25),
        (17, 26),
        (-17, 26),
        (-37, 25),
    ],
];
pub(crate) fn actor(out: &mut [u8], key: u16, center: Point, phase: Phase, reduced: bool) {
    if !hi_canvas::is_native(out) {
        return;
    }
    if let Some(q) = sparkshaft::delve::guardian_programs::protocol(key) {
        protocol_actor(out, q, center, phase, reduced);
        return;
    }
    if !(14..34).contains(&key) {
        return;
    }
    let i = usize::from(key - 14);
    let (x, y) = (px(center.0), px(center.1));
    let mut c = Canvas::new(out);
    c.ellipse(x, y + 33, 43, 9, INK);
    shape(&mut c, center, BODIES[i], INK);
    let pose = match phase {
        Phase::Tell => 3,
        Phase::Live if !reduced => 8,
        _ => 0,
    };
    let lens = match phase {
        Phase::Tell => WARN,
        Phase::Live => HOT,
        Phase::Rest => SAFE,
    };
    let strip = [
        5, 14, 9, 12, 8, 17, 11, 7, 10, 16, 13, 18, 19, 20, 9, 7, 12, 10, 22, 14,
    ][i];
    shape(
        &mut c,
        center,
        &[
            (-strip - 6, -23),
            (strip + 5, -22),
            (strip + 2, 17),
            (-strip - 5, 16),
        ],
        METAL,
    );
    for side in [-1, 1] {
        let hx = x + side * (strip + 5 + pose);
        c.rect(hx - 3, y - 10, 6, 17, BRASS);
        c.ellipse(hx, y - 11, 4, 4, INK);
        c.line(x + side * strip, y - 17, hx, y - 22, lens);
    }
    for k in 0..=i % 4 {
        c.rect(x - 8 + 6 * k as i32, y - 8 + (i / 4) as i32 * 5, 4, 8, lens);
    }
}
fn protocol_actor(
    out: &mut [u8],
    q: &sparkshaft::delve::guardian_programs::Protocol,
    center: Point,
    phase: Phase,
    reduced: bool,
) {
    use sparkshaft::delve::guardian_programs::Seal;
    let mut c = Canvas::new(out);
    let (x, y) = (px(center.0), px(center.1));
    let (l, r) = (
        q.leading.attacks[0].mechanic as usize,
        q.leading.attacks[1].mechanic as usize,
    );
    let hue = match phase {
        Phase::Tell => WARN,
        Phase::Live => HOT,
        Phase::Rest => SAFE,
    };
    let offset = match phase {
        Phase::Tell => 2,
        Phase::Live if !reduced => 7,
        _ => 0,
    };
    c.ellipse(x, y + 35, 52, 9, INK);
    shape(&mut c, center, BODIES[l], INK);
    let left = (center.0 - 5. - offset as f32 / 4., center.1 - 1.);
    let right = (center.0 + 6. + offset as f32 / 4., center.1 + 1.);
    let door = (l as i32 % 5) * 3;
    let part = (r as i32 % 7) * 3;
    shape(
        &mut c,
        left,
        &[(-35 - door, -9), (-22, -17), (-12, 9), (-28 - door, 21)],
        INK,
    );
    shape(
        &mut c,
        right,
        &[(35 + part, -21 + part), (25, -31), (12, 4), (27 + part, 20)],
        INK,
    );
    shape(
        &mut c,
        center,
        &[(-20, -21), (20, -26), (29, -9), (16, 21), (-19, 18)],
        METAL,
    );
    match q.seal {
        Seal::Sequence => {
            c.rect(x - 12, y - 34, 7, 21, BRASS);
            c.rect(x + 8, y - 34, 7, 21, BRASS);
        }
        Seal::Brace => {
            c.rect(x - 16, y + 20, 33, 11, BRASS);
            c.rect(x - 7, y - 14, 13, 13, INK);
        }
        Seal::Bond => {
            c.ellipse(x, y - 32, 10, 15, BRASS);
            c.ellipse(x, y - 32, 5, 7, INK);
        }
        Seal::Swap => {
            c.rect(x - 22, y - 31, 44, 11, BRASS);
            c.rect(x - 15, y - 14, 30, 7, INK);
        }
        Seal::Withdraw => {
            shape(
                &mut c,
                center,
                &[(-15, -23), (0, -44), (18, -21), (0, -15)],
                BRASS,
            );
        }
        Seal::Aim => {
            c.ellipse(x, y - 24, 16, 12, BRASS);
            c.ellipse(x, y - 26, 8, 6, INK);
        }
    }
    if let Some(pattern) = q.third {
        use sparkshaft::delve::guardian_programs::Mechanic::*;
        // Stage-three hardware is independently legible in silhouette. The
        // same weapon family is used by the projected arena telegraph.
        let silhouette: &[(i32, i32)] = match pattern.mechanic {
            Brake => &[
                (-18, -25),
                (-18, -52),
                (-9, -60),
                (18, -60),
                (11, -49),
                (-8, -49),
                (-8, -25),
            ],
            Noise => &[
                (-12, -25),
                (-29, -55),
                (-14, -52),
                (0, -41),
                (14, -52),
                (29, -55),
                (12, -25),
            ],
            Counterflow => &[
                (-13, -25),
                (-13, -44),
                (-25, -59),
                (-4, -53),
                (0, -44),
                (4, -53),
                (25, -59),
                (13, -44),
                (13, -25),
            ],
            Orientation => &[
                (-13, -25),
                (-6, -54),
                (0, -68),
                (8, -52),
                (15, -25),
                (0, -39),
            ],
            Dwell => &[
                (-11, -25),
                (-11, -49),
                (-26, -49),
                (-26, -58),
                (26, -58),
                (26, -49),
                (11, -49),
                (11, -25),
            ],
            WeaponScan => &[
                (-9, -25),
                (-9, -65),
                (-2, -65),
                (-2, -52),
                (14, -52),
                (14, -43),
                (6, -43),
                (6, -25),
            ],
            Airlock => &[
                (-18, -25),
                (-22, -54),
                (0, -65),
                (22, -54),
                (18, -25),
                (10, -25),
                (10, -48),
                (-10, -48),
                (-10, -25),
            ],
            Sump => &[
                (-12, -25),
                (-25, -46),
                (-20, -63),
                (-10, -63),
                (-9, -49),
                (9, -49),
                (10, -63),
                (20, -63),
                (25, -46),
                (12, -25),
            ],
            Memory => &[
                (-16, -25),
                (-16, -54),
                (-9, -54),
                (-9, -64),
                (8, -64),
                (8, -54),
                (16, -54),
                (16, -25),
            ],
            Tension => &[
                (-7, -25),
                (-7, -60),
                (-30, -60),
                (-24, -66),
                (24, -66),
                (30, -60),
                (7, -60),
                (7, -25),
            ],
            BlueShift => &[
                (-15, -25),
                (-15, -44),
                (0, -67),
                (15, -44),
                (15, -25),
                (0, -38),
            ],
            Baffle => &[
                (-13, -25),
                (-27, -52),
                (-22, -60),
                (27, -53),
                (21, -46),
                (8, -47),
                (13, -25),
            ],
            TwoFuses => &[
                (-19, -25),
                (-19, -62),
                (-10, -62),
                (-10, -47),
                (10, -47),
                (10, -62),
                (19, -62),
                (19, -25),
            ],
            HaulTether => &[
                (-13, -25),
                (-6, -60),
                (8, -66),
                (25, -66),
                (25, -53),
                (17, -53),
                (17, -58),
                (8, -57),
                (3, -25),
            ],
            SteppingStones => &[
                (-19, -25),
                (-19, -46),
                (-6, -46),
                (-6, -54),
                (7, -54),
                (7, -62),
                (21, -62),
                (21, -25),
            ],
            _ => &[(-8, -25), (-8, -52), (8, -52), (8, -25)],
        };
        // Only the authored protocol families above are present today.
        shape(&mut c, center, silhouette, BRASS);
        c.rect(x - 3, y - 41, 6, 16, INK);
        c.rect(x - 2, y - 40, 4, 10, hue);
    }
    // Functional terminal attachment follows the second attack family.
    c.rect(x - 13, y - 1, 26, 5, hue);
    c.rect(x - 7, y + 6, 14, 1, BRASS);
    c.rect(
        x + 43 + (r % 3) as i32,
        y - 15 + (r / 3) as i32,
        5,
        4,
        BRASS,
    );
}
pub(crate) fn protocol_mark(out: &mut [u8], e: sparkshaft::delve::guardian_programs::Encounter) {
    if !hi_canvas::is_native(out) || !e.lock_ready() {
        return;
    }
    let Some(spec) = sparkshaft::delve::guardian_programs::protocol(e.key) else {
        return;
    };
    let mut c = Canvas::new(out);
    ring(&mut c, spec.lock, 15., SAFE);
    c.rect(px(spec.lock.0) - 9, px(spec.lock.1) - 8, 18, 5, BRASS);
    c.rect(px(spec.lock.0) - 2, px(spec.lock.1) - 3, 5, 13, SAFE);
}

pub(crate) fn page(out: &mut [u8], first: GuardianDesk, desk: Desk) {
    if !hi_canvas::is_native(out) {
        return;
    }
    let mut c = Canvas::new(out);
    c.rect(29 * 4, 32 * 4, 326 * 4, 153 * 4, BRASS);
    c.rect(31 * 4, 34 * 4, 322 * 4, 149 * 4, INK);
    let pages = sparkshaft::delve::guardian_programs::COUNT.div_ceil(PAGE);
    font::label(
        out,
        &format!("АРХИВ ИСПЫТАНИЙ / {}/{}", desk.page() + 1, pages),
        46,
        45,
        1,
        WARN,
    );
    for (i, s) in sparkshaft::delve::guardian_programs::catalog()
        .skip(desk.page() * PAGE)
        .take(PAGE)
        .enumerate()
    {
        let y = 58 + i as i32 * 17;
        let mut c = Canvas::new(out);
        c.rect(
            46 * 4,
            y * 4,
            292 * 4,
            14 * 4,
            if desk.cursor() == i {
                0x4b3935
            } else {
                0x2a2530
            },
        );
        font::label(out, s.title, 52, y + 4, 1, WARN);
        if desk.has(s.key) {
            font::label(out, "ПРОЙДЕНО", 274, y + 4, 1, SAFE);
        } else {
            font::label(out, "НЕ ПРОЙДЕНО", 274, y + 4, 1, 0xe1d1bd);
        }
    }
    use sparkshaft::delve::guardian_programs::{program, protocol};
    if let Some(p) = program(desk.selected()) {
        let a = p.attacks[0].mechanic.label();
        let b = p.attacks[1].mechanic.label();
        let detail = match protocol(p.key).and_then(|q| q.third) {
            Some(c) => format!("ФАЗЫ: {a} / {b} / {}", c.mechanic.label()),
            None => format!("ФАЗЫ: {a} / {b}"),
        };
        font::label(out, &detail, 46, 161, 1, WARN);
        let lock = protocol(p.key).map_or("БРОНИ НЕТ", |q| match q.seal {
            sparkshaft::delve::guardian_programs::Seal::Sequence => "ЧИСТЫЙ ЦИКЛ",
            sparkshaft::delve::guardian_programs::Seal::Brace => "ВСТАТЬ НА ПЛОМБУ",
            sparkshaft::delve::guardian_programs::Seal::Bond => "ВСКРЫТЬ ПЛОМБУ",
            sparkshaft::delve::guardian_programs::Seal::Swap => "СМЕНИТЬ ОРУЖИЕ",
            sparkshaft::delve::guardian_programs::Seal::Withdraw => "ОТОЙТИ ОТ ПЛОМБЫ",
            sparkshaft::delve::guardian_programs::Seal::Aim => "ЦЕЛИТЬСЯ В ПЛОМБУ",
        });
        font::label(
            out,
            if first.unlocked() {
                lock
            } else {
                "НУЖНА ПЕРВАЯ ЗАЧИСТКА"
            },
            46,
            172,
            1,
            SAFE,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_archived_native_shapes_have_distinct_alpha_silhouettes_and_recovery() {
        let mut silhouette = std::collections::HashSet::new();
        for p in sparkshaft::delve::guardian_programs::catalog() {
            let mut out = vec![0; hi_canvas::WIDTH * hi_canvas::HEIGHT * 4];
            actor(&mut out, p.key, (192., 100.), Phase::Tell, true);
            let mask = (325..440)
                .flat_map(|y| {
                    let row =
                        &out[(y * hi_canvas::WIDTH + 682) * 4..(y * hi_canvas::WIDTH + 854) * 4];
                    row.chunks_exact(4).map(|p| p[3] != 0)
                })
                .collect::<Vec<_>>();
            assert!(silhouette.insert(mask), "duplicate alpha on {}", p.key);
            out.fill(0);
            actor(&mut out, p.key, (192., 100.), Phase::Rest, true);
            assert!(out.iter().any(|&v| v != 0));
        }
    }
}
