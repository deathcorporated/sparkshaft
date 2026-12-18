// SPDX-License-Identifier: GPL-3.0-only
use crate::{
    font,
    hi_canvas::{self, Canvas},
};
use sparkshaft::delve::{
    Run,
    guardian_trials::GuardianDesk,
    guardian_wave_c::{Cue, DeskC, GuardianC, Phase, Point, Shape},
};
use sparkshaft::delve_layout::Rect;
const DARK: u32 = 0x211c29;
const IRON: u32 = 0x53636c;
const COPPER: u32 = 0xb27d5c;
const TELL: u32 = 0xc69a68;
const LIVE: u32 = 0xe88e67;
const CLEAR: u32 = 0x8ed4c8;
fn px(x: f32) -> i32 {
    (x * 4.).round() as i32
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
fn path(c: &mut Canvas, a: Point, b: Point, color: u32, cover: &[Rect]) -> bool {
    let d = (b.0 - a.0, b.1 - a.1);
    let n = d.0.hypot(d.1).ceil().clamp(1., 512.) as usize;
    for i in 0..=n {
        let t = i as f32 / n as f32;
        let p = (a.0 + d.0 * t, a.1 + d.1 * t);
        if rock(cover, p) {
            return false;
        }
        if range(p) && i % 3 == 0 {
            c.rect(px(p.0), px(p.1), 4, 2, color);
        }
    }
    true
}
fn ring(c: &mut Canvas, o: Point, r: f32, col: u32, cover: &[Rect]) {
    let len = ((r * 0.95) as usize).clamp(24, 80);
    for i in 0..len {
        let theta = i as f32 * std::f32::consts::TAU / len as f32;
        let p = (o.0 + theta.cos() * r, o.1 + theta.sin() * r);
        if range(p)
            && !(1..=10).any(|j| {
                let t = j as f32 / 10.;
                rock(cover, (o.0 + (p.0 - o.0) * t, o.1 + (p.1 - o.1) * t))
            })
        {
            c.rect(px(p.0), px(p.1), 3, 2, col);
        }
    }
}
pub(crate) fn telegraph(out: &mut [u8], cue: Cue, cover: &[Rect], reduced: bool) {
    if !hi_canvas::is_native(out) || cue.phase == Phase::Recovery {
        return;
    }
    let mut c = Canvas::new(out);
    let col = if cue.phase == Phase::Live { LIVE } else { TELL };
    match cue.shape {
        Shape::Cable { points: [a, b, d] } => {
            if path(&mut c, a, b, col, cover) {
                path(&mut c, b, d, col, cover);
            }
            c.ellipse(px(b.0), px(b.1), 6, 6, IRON);
            if !reduced && cue.pulse() {
                c.ellipse(px(d.0), px(d.1), 7, 7, col);
            }
        }
        Shape::Heat { vents } => {
            for (i, a) in vents.into_iter().enumerate() {
                ring(&mut c, a, 9., TELL, cover);
                if let Some(r) = cue.heat_rings()[i] {
                    ring(&mut c, a, r, col, cover);
                }
            }
        }
        Shape::Scribe { origin, dir } => {
            for k in [-1., 1.] {
                let n = (-dir.1 * k * 8., dir.0 * k * 8.);
                let o = (origin.0 + n.0, origin.1 + n.1);
                for sign in [-1., 1.] {
                    path(
                        &mut c,
                        o,
                        (o.0 + dir.0 * 118. * sign, o.1 + dir.1 * 118. * sign),
                        col,
                        cover,
                    );
                }
            }
        }
        Shape::Valve {
            axis,
            hot_right,
            switch,
            tripped,
        } => {
            let left = axis - 7.;
            let right = axis + 7.;
            path(
                &mut c,
                (left, 57.),
                (left, 203.),
                if hot_right { CLEAR } else { col },
                &[],
            );
            path(
                &mut c,
                (right, 57.),
                (right, 203.),
                if hot_right { col } else { CLEAR },
                &[],
            );
            let (a, b) = if hot_right {
                (right, 368.)
            } else {
                (16., left)
            };
            path(&mut c, (a, 62.), (b, 62.), col, &[]);
            path(&mut c, (a, 197.), (b, 197.), col, &[]);
            ring(
                &mut c,
                switch,
                12.,
                if tripped { CLEAR } else { TELL },
                cover,
            );
        }
        Shape::Frame { anchor: (x, y) } => {
            let r = cue.frame_radius();
            let v = r - 14.;
            for d in [-1., 1.] {
                path(&mut c, (x - v, y + d * r), (x + v, y + d * r), col, &[]);
                path(&mut c, (x + d * r, y - v), (x + d * r, y + v), col, &[]);
                for s in [-1., 1.] {
                    path(
                        &mut c,
                        (x + d * v, y + s * v),
                        (x + d * r, y + s * r),
                        CLEAR,
                        &[],
                    );
                }
            }
        }
        Shape::Clock { moving, previous } => {
            let (x, y) = previous;
            let warn = cue.phase == Phase::Live && matches!(cue.elapsed,3..=8|22..=27);
            let col = if warn && moving {
                LIVE
            } else if warn {
                CLEAR
            } else {
                TELL
            };
            ring(&mut c, (x, y), 15., col, &[]);
            let (a, b) = (px(x), px(y - 22.));
            c.rect(a - 10, b, 6, 12, col);
            c.rect(a + 4, b, 6, 12, col);
        }
    }
}

fn polygon(c: &mut Canvas, x: i32, y: i32, points: &[(i32, i32)], hue: u32) {
    let mut buf = [(0, 0); 12];
    for (i, (a, b)) in points.iter().copied().enumerate() {
        buf[i] = (x + a, y + b);
    }
    c.poly(&buf[..points.len()], hue);
}
pub(crate) fn boss(out: &mut [u8], id: GuardianC, at: Point, phase: Phase, reduced: bool) {
    if !hi_canvas::is_native(out) {
        return;
    }
    let (x, y) = (px(at.0), px(at.1));
    let mut c = Canvas::new(out);
    let pose = match phase {
        Phase::Tell => 4,
        Phase::Live if !reduced => 10,
        _ => 0,
    };
    let lens = match phase {
        Phase::Tell => TELL,
        Phase::Live => LIVE,
        Phase::Recovery => CLEAR,
    };
    c.ellipse(x, y + 34, 42, 10, DARK);
    use GuardianC::*;
    match id {
        Tug => {
            polygon(
                &mut c,
                x,
                y,
                &[
                    (-35, -13),
                    (-16, -37),
                    (17, -37),
                    (35, -15),
                    (27, 25),
                    (-26, 25),
                ],
                DARK,
            );
            for d in [-1, 1] {
                c.ellipse(x + d * (28 + pose), y - 6, 15, 23, COPPER);
                c.ellipse(x + d * (28 + pose), y - 6, 8, 15, DARK);
                c.line(x + d * 29, y + 20, x + d * 40, y + 26, IRON);
            }
            c.rect(x - 16, y - 23, 32, 41, IRON);
            c.rect(x - 11, y - 15, 22, 6, lens);
        }
        Kiln => {
            polygon(
                &mut c,
                x,
                y,
                &[
                    (-36, 17),
                    (-23, -29),
                    (-12, -40),
                    (13, -40),
                    (26, -29),
                    (37, 19),
                    (27, 25),
                    (-27, 25),
                ],
                DARK,
            );
            c.rect(x - 28, y - 10, 56, 29, COPPER);
            for d in [-1, 1] {
                c.rect(x + d * 14 - 7, y - 33 - pose, 14, 38 + pose, IRON);
                for n in 0..3 {
                    c.rect(x + d * 14 - 5, y - 15 + n * 6, 10, 3, lens);
                }
            }
            c.rect(x - 9, y + 7, 18, 9, DARK);
        }
        Ledger => {
            polygon(
                &mut c,
                x,
                y,
                &[
                    (-37, -18),
                    (-23, -31),
                    (20, -32),
                    (42, -10),
                    (23, 22),
                    (-22, 25),
                ],
                DARK,
            );
            polygon(
                &mut c,
                x,
                y,
                &[
                    (-27, -15),
                    (-20, -25),
                    (17, -25),
                    (34, -10),
                    (20, 17),
                    (-18, 19),
                ],
                IRON,
            );
            c.line(x - 30, y + pose, x + 45, y - pose, COPPER);
            c.line(x - 29, y + pose + 2, x + 43, y - pose + 2, lens);
            c.rect(x - 7, y - 19, 14, 23, DARK);
        }
        Valve => {
            c.ellipse(x, y - 4, 34, 31, DARK);
            c.ellipse(x, y - 4, 29, 26, COPPER);
            c.ellipse(x, y - 4, 22, 20, IRON);
            for d in [-1, 1] {
                c.line(
                    x - 37,
                    y + d * (10 + pose),
                    x + 36,
                    y + d * (10 + pose),
                    DARK,
                );
                c.line(
                    x - 35,
                    y + d * (10 + pose) + 2,
                    x + 34,
                    y + d * (10 + pose) + 2,
                    lens,
                );
            }
            c.ellipse(x, y - 4, 7, 7, DARK);
        }
        Mortise => {
            c.rect(x - 38, y - 36, 76, 66, DARK);
            c.rect(x - 32, y - 31, 64, 55, IRON);
            c.rect(
                x - 19 + pose,
                y - 17 + pose,
                38 - pose * 2,
                28 - pose * 2,
                DARK,
            );
            for d in [-1, 1] {
                for e in [-1, 1] {
                    c.rect(x + d * 29 - 4, y + e * 25 - 4, 9, 9, COPPER);
                }
                c.line(
                    x + d * (22 - pose),
                    y - 20,
                    x + d * (22 - pose),
                    y + 17,
                    lens,
                );
            }
        }
        Clock => {
            polygon(
                &mut c,
                x,
                y,
                &[
                    (-24, -34),
                    (24, -34),
                    (35, -21),
                    (17, 1),
                    (31, 24),
                    (19, 32),
                    (-19, 32),
                    (-31, 24),
                    (-17, 1),
                    (-34, -21),
                ],
                DARK,
            );
            polygon(
                &mut c,
                x,
                y,
                &[
                    (-22, -25),
                    (22, -25),
                    (13, -5),
                    (4, 2),
                    (16, 15),
                    (21, 24),
                    (-21, 24),
                    (-16, 15),
                    (-4, 2),
                    (-13, -5),
                ],
                COPPER,
            );
            c.line(x - 14, y - 16 + pose, x + 14, y - 16 + pose, lens);
            c.line(x - 11, y + 21 - pose, x + 11, y + 21 - pose, lens);
            c.rect(x - 2, y - 7, 4, 19, IRON);
        }
    }
}
pub(crate) fn desk(out: &mut [u8], first: GuardianDesk, page: DeskC) {
    if !hi_canvas::is_native(out) {
        return;
    }
    let mut c = Canvas::new(out);
    c.rect(32 * 4, 34 * 4, 320 * 4, 156 * 4, COPPER);
    c.rect(34 * 4, 36 * 4, 316 * 4, 152 * 4, DARK);
    font::label(out, "ДИСПЕТЧЕРСКАЯ / III", 48, 44, 1, TELL);
    for (i, id) in GuardianC::ALL.into_iter().enumerate() {
        let y = 59 + i as i32 * 17;
        let chosen = page.selected() == id;
        let mut c = Canvas::new(out);
        c.rect(
            48 * 4,
            y * 4,
            288 * 4,
            14 * 4,
            if chosen { 0x4d3435 } else { 0x2b2530 },
        );
        font::label(
            out,
            id.plan().title,
            53,
            y + 4,
            1,
            if chosen { TELL } else { 0xffe1c7 },
        );
        if page.earned(id) {
            font::label(out, "ПРОЙДЕНО", 279, y + 4, 1, CLEAR);
        }
    }
    font::label(
        out,
        if first.unlocked() {
            "ENTER ВХОД / ESC НАЗАД"
        } else {
            "ПОСЛЕ ПЕРВОЙ ЗАЧИСТКИ"
        },
        48,
        169,
        1,
        TELL,
    );
}
pub(crate) fn objective(out: &mut [u8], r: &Run, interact: &str) {
    if !hi_canvas::is_native(out) {
        return;
    }
    let Some(e) = r.guardian_wave_c_trial else {
        return;
    };
    if let Some(Cue {
        phase: Phase::Tell,
        shape:
            Shape::Valve {
                switch,
                tripped: false,
                ..
            },
        elapsed,
        ..
    }) = e.cue
        && elapsed < 34
    {
        let text = format!("{interact}: КЛАПАН");
        let width = text.chars().count() as i32 * 6;
        font::label(
            out,
            &text,
            (switch.0 as i32 - width / 2).clamp(13, 371 - width),
            switch.1 as i32 - 18,
            1,
            CLEAR,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rgba() -> Vec<u8> {
        vec![0; hi_canvas::WIDTH * hi_canvas::HEIGHT * 4]
    }
    #[test]
    fn six_native_bodies_and_recovery_pose_are_distinguishable() {
        let mut seen = std::collections::HashSet::new();
        for id in GuardianC::ALL {
            let mut a = rgba();
            let mut b = rgba();
            boss(&mut a, id, (192., 107.), Phase::Tell, true);
            boss(&mut b, id, (192., 107.), Phase::Recovery, true);
            assert!(seen.insert(a.chunks_exact(4).map(|p| p[3] > 0).collect::<Vec<_>>()));
            assert_ne!(a, b);
        }
    }
    #[test]
    fn essential_tether_spokes_survive_reduced_without_endcap_flash() {
        let mut a = rgba();
        let mut b = rgba();
        let cue = Cue {
            id: GuardianC::Tug,
            phase: Phase::Live,
            elapsed: 0,
            shape: Shape::Cable {
                points: [(153., 79.), (211., 123.), (189., 176.)],
            },
        };
        telegraph(&mut a, cue, &[], false);
        telegraph(&mut b, cue, &[], true);
        assert!(b.iter().any(|&v| v != 0));
        assert_ne!(a, b);
        let count = |rgba: &[u8]| rgba.chunks_exact(4).filter(|p| p[3] > 0).count();
        assert!(count(&a) > count(&b));
    }
}
