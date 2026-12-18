// SPDX-License-Identifier: GPL-3.0-only
use crate::{
    font,
    hi_canvas::{self, Canvas},
};
use sparkshaft::delve::{
    Run,
    guardian_trials::GuardianDesk,
    guardian_wave_b::{Cue, DeskB, GuardianB, Phase, Shape},
};
use sparkshaft::delve_layout::Rect;
const EDGE: u32 = 0x191725;
const BRASS: u32 = 0xb17a56;
const IRON: u32 = 0x53606b;
const TELL: u32 = 0xd3a66f;
const LIVE: u32 = 0xd27055;
const SAFE: u32 = 0x82cbb8;
fn at(n: f32) -> i32 {
    (n * 4.).round() as i32
}
fn rect(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, t: u32) {
    c.rect(at(x), at(y), at(w), at(h), t);
}
fn ring(c: &mut Canvas, center: (f32, f32), r: f32, col: u32) {
    if r < 1. {
        c.ellipse(at(center.0), at(center.1), 4, 4, col);
        return;
    }
    let n = (r as usize).clamp(28, 76);
    for i in 0..n {
        let a = i as f32 * std::f32::consts::TAU / n as f32;
        let (x, y) = (center.0 + r * a.cos(), center.1 + r * a.sin());
        if (16. ..=368.).contains(&x) && (57. ..=203.).contains(&y) {
            c.rect(at(x), at(y), 4, 2, col);
        }
    }
}
fn beam(c: &mut Canvas, cover: &[Rect], a: (f32, f32), b: (f32, f32), col: u32) -> bool {
    let d = (b.0 - a.0, b.1 - a.1);
    let steps = d.0.hypot(d.1).ceil() as usize;
    if steps == 0 {
        return false;
    }
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let (x, y) = (a.0 + d.0 * t, a.1 + d.1 * t);
        if cover.iter().any(|r| {
            x >= r.x as f32 && x < (r.x + r.w) as f32 && y >= r.y as f32 && y < (r.y + r.h) as f32
        }) {
            return false;
        }
        if i % 3 == 0 {
            rect(c, x, y, 1., 0.65, col);
        }
    }
    true
}

pub(crate) fn cue(out: &mut [u8], cue: Cue, cover: &[Rect], reduced: bool) {
    if !hi_canvas::is_native(out) || cue.phase == Phase::Recovery {
        return;
    }
    let mut c = Canvas::new(out);
    match cue.shape {
        Shape::Sluice { gaps, half } => {
            for (i, gap) in gaps.into_iter().enumerate() {
                let edge = if i == 0 { 68. } else { 315. };
                for y in [gap - half, gap + half] {
                    rect(&mut c, edge, y, 13., 0.65, SAFE);
                }
            }
            if let Some((x, i)) = cue.sluice_bar() {
                let g = gaps[i];
                rect(&mut c, x - 1., 57., 2., (g - half - 57.).max(0.), LIVE);
                rect(
                    &mut c,
                    x - 1.,
                    g + half,
                    2.,
                    (203. - g - half).max(0.),
                    LIVE,
                );
                rect(&mut c, x - 4., g - half, 8., 0.65, SAFE);
                rect(&mut c, x - 4., g + half, 8., 0.65, SAFE);
            }
        }
        Shape::Deflect { start, mirror, end } => {
            let initial = beam(
                &mut c,
                cover,
                start,
                mirror,
                if cue.phase == Phase::Live && cue.elapsed <= 2 {
                    LIVE
                } else {
                    TELL
                },
            );
            c.ellipse(at(mirror.0), at(mirror.1), 7, 7, IRON);
            c.line(
                at(mirror.0) - 5,
                at(mirror.1) + 4,
                at(mirror.0) + 5,
                at(mirror.1) - 4,
                SAFE,
            );
            if initial {
                beam(
                    &mut c,
                    cover,
                    mirror,
                    end,
                    if cue.phase == Phase::Live && (12..=15).contains(&cue.elapsed) {
                        LIVE
                    } else {
                        TELL
                    },
                );
            }
        }
        Shape::Polar { poles, radius } => {
            for (i, p) in poles.into_iter().enumerate() {
                let due = if cue.phase == Phase::Tell {
                    i == 0
                } else if cue.elapsed <= 5 {
                    i == 0
                } else {
                    i == 1
                };
                ring(&mut c, p, radius, if due { SAFE } else { TELL });
                for k in 0..=i {
                    rect(
                        &mut c,
                        p.0 - 2. + k as f32 * 3.,
                        p.1 - 2.,
                        1.,
                        4.,
                        if due { SAFE } else { TELL },
                    );
                }
            }
        }
        Shape::Collector {
            origin,
            rod,
            drained,
        } => {
            ring(&mut c, rod, 12., SAFE);
            if drained {
                rect(&mut c, rod.0 - 4., rod.1 - 3., 8., 6., SAFE);
            } else if let Some(front) = cue.collector_front() {
                ring(&mut c, origin, front, LIVE);
            } else if cue.phase == Phase::Tell {
                ring(&mut c, origin, 12., TELL);
            }
            if !reduced && drained && cue.phase == Phase::Live && cue.elapsed < 5 {
                ring(&mut c, rod, 17., SAFE);
            }
        }
    }
}

pub(crate) fn boss(
    out: &mut [u8],
    id: GuardianB,
    position: (f32, f32),
    phase: Phase,
    reduced: bool,
) {
    if !hi_canvas::is_native(out) {
        return;
    }
    let (x, y) = (at(position.0), at(position.1));
    let lens = match phase {
        Phase::Tell => TELL,
        Phase::Live => LIVE,
        Phase::Recovery => SAFE,
    };
    let spread = match phase {
        Phase::Tell => 4,
        Phase::Live if !reduced => 10,
        _ => 0,
    };
    let mut c = Canvas::new(out);
    c.ellipse(x, y + 35, 46, 10, EDGE);
    match id {
        GuardianB::Sluice => {
            c.poly(
                &[
                    (x - 49, y - 11),
                    (x - 36, y - 37),
                    (x + 36, y - 37),
                    (x + 49, y - 11),
                    (x + 35, y + 25),
                    (x - 35, y + 25),
                ],
                EDGE,
            );
            c.rect(x - 34, y - 31, 68, 51, BRASS);
            for d in [-1, 1] {
                c.rect(x + d * (20 + spread) - 9, y - 28, 18, 43, IRON);
                for b in [-18, -9, 0, 9] {
                    c.rect(x + d * (20 + spread) - 8, y + b, 16, 2, BRASS);
                }
            }
            c.rect(x - 7, y - 25, 14, 35, EDGE);
            c.rect(x - 4, y - 11, 8, 12, lens);
        }
        GuardianB::Deflector => {
            c.poly(
                &[
                    (x - 43, y - 11),
                    (x - 25, y - 37),
                    (x + 25, y - 31),
                    (x + 44, y - 2),
                    (x + 19, y + 26),
                    (x - 23, y + 25),
                ],
                EDGE,
            );
            c.poly(
                &[
                    (x - 33, y - 12),
                    (x - 21, y - 29),
                    (x + 21, y - 23),
                    (x + 35, y - 5),
                    (x + 17, y + 18),
                    (x - 18, y + 17),
                ],
                IRON,
            );
            c.poly(
                &[
                    (x - 25, y + 9),
                    (x + 8 + spread, y - 23),
                    (x + 26 + spread, y - 3),
                    (x - 14, y + 18),
                ],
                lens,
            );
            c.line(x - 21, y + 8, x + 13 + spread, y - 14, 0xffdbad);
        }
        GuardianB::Polar => {
            for s in [-1, 1] {
                c.ellipse(x + s * (27 + spread), y - 6, 21, 23, EDGE);
                c.ellipse(x + s * (27 + spread), y - 6, 16, 18, BRASS);
                c.ellipse(
                    x + s * (27 + spread),
                    y - 6,
                    12,
                    14,
                    if s > 0 { SAFE } else { lens },
                );
                c.rect(x + s * (27 + spread) - 5, y - 7, 10, 2, EDGE);
            }
            c.poly(
                &[
                    (x - 19, y - 36),
                    (x + 15, y - 36),
                    (x + 25, y + 5),
                    (x + 9, y + 22),
                    (x - 9, y + 22),
                    (x - 25, y + 5),
                ],
                IRON,
            );
            c.line(x - 12, y - 27, x + 9, y - 27, TELL);
            c.ellipse(x, y - 9, 8, 8, EDGE);
            c.rect(x - 3, y - 13, 6, 8, lens);
        }
        GuardianB::Collector => {
            c.poly(
                &[
                    (x - 28, y - 22),
                    (x - 17, y - 40),
                    (x + 17, y - 40),
                    (x + 28, y - 22),
                    (x + 41, y + 14),
                    (x + 27, y + 27),
                    (x - 27, y + 27),
                    (x - 41, y + 14),
                ],
                EDGE,
            );
            c.rect(x - 20, y - 32, 40, 51, BRASS);
            for d in [-1, 1] {
                c.line(x + d * 14, y - 27, x + d * (37 + spread), y - 38, lens);
                c.ellipse(x + d * (37 + spread), y - 38, 5, 5, IRON);
            }
            for i in 0..4 {
                c.ellipse(x, y - 18 + i * 9, 16 - i * 2, 4, IRON);
            }
            c.rect(x - 3, y - 21, 6, 38, lens);
        }
    }
}

pub(crate) fn desk_page(out: &mut [u8], a: GuardianDesk, b: DeskB) {
    if !hi_canvas::is_native(out) {
        return;
    }
    let mut c = Canvas::new(out);
    rect(&mut c, 32., 37., 320., 149., BRASS);
    rect(&mut c, 34., 39., 316., 145., EDGE);
    font::label(out, "ДИСПЕТЧЕРСКАЯ / II", 48, 51, 1, TELL);
    for (idx, id) in GuardianB::ALL.into_iter().enumerate() {
        let y = 69 + idx as i32 * 19;
        let mut c = Canvas::new(out);
        rect(
            &mut c,
            47.,
            y as f32,
            290.,
            15.,
            if b.selected() == id {
                0x4a3738
            } else {
                0x29242b
            },
        );
        font::label(
            out,
            id.sign(),
            53,
            y + 4,
            1,
            if b.selected() == id { TELL } else { 0xe4d5c2 },
        );
        if b.claimed(id) {
            font::label(out, "ПРОЙДЕНО", 270, y + 4, 1, SAFE);
        }
    }
    font::label(
        out,
        if a.unlocked() {
            "ENTER ВХОД / ESC НАЗАД"
        } else {
            "ПОСЛЕ ПЕРВОЙ ЗАЧИСТКИ"
        },
        48,
        162,
        1,
        TELL,
    );
}

pub(crate) fn collector_hint(out: &mut [u8], run: &Run, interact: &str) {
    if !hi_canvas::is_native(out) {
        return;
    }
    let Some(cue) = run.guardian_wave_b_trial.and_then(|s| s.cue) else {
        return;
    };
    let Shape::Collector { rod, drained, .. } = cue.shape else {
        return;
    };
    if cue.phase == Phase::Tell && !drained {
        let text = format!("{interact}: ГРОМООТВОД");
        let width = text.chars().count() as i32 * 6;
        font::label(
            out,
            &text,
            (rod.0 as i32 - width / 2).clamp(13, 371 - width),
            rod.1 as i32 - 22,
            1,
            SAFE,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn buf() -> Vec<u8> {
        vec![0; hi_canvas::WIDTH * hi_canvas::HEIGHT * 4]
    }
    #[test]
    fn four_boss_silhouettes_are_unique_and_recovery_is_readable_without_flashes() {
        let mut shapes = std::collections::HashSet::new();
        for id in GuardianB::ALL {
            let mut a = buf();
            let mut b = buf();
            boss(&mut a, id, (192., 105.), Phase::Tell, true);
            boss(&mut b, id, (192., 105.), Phase::Recovery, true);
            assert!(shapes.insert(a.chunks_exact(4).map(|p| p[3] > 0).collect::<Vec<_>>()));
            assert_ne!(a, b);
            assert!(b.iter().any(|b| *b != 0));
        }
    }
    #[test]
    fn reduced_mode_preserves_moving_sluice_and_drops_optional_collector_halo() {
        let mut a = buf();
        let mut b = buf();
        let s = Cue {
            id: GuardianB::Sluice,
            phase: Phase::Live,
            elapsed: 22,
            shape: Shape::Sluice {
                gaps: [100., 157.],
                half: 16.,
            },
        };
        cue(&mut a, s, &[], false);
        cue(&mut b, s, &[], true);
        assert_eq!(a, b);
        assert!(a.iter().any(|b| *b != 0));
        a.fill(0);
        b.fill(0);
        let s = Cue {
            id: GuardianB::Collector,
            phase: Phase::Live,
            elapsed: 2,
            shape: Shape::Collector {
                origin: (192., 180.),
                rod: (142., 168.),
                drained: true,
            },
        };
        cue(&mut a, s, &[], false);
        cue(&mut b, s, &[], true);
        assert_ne!(a, b);
        assert!(b.iter().any(|b| *b != 0));
    }
    #[test]
    fn page_b_menu_can_render_locked_without_touching_a_state() {
        let mut a = buf();
        let mut b = buf();
        let a_desk = GuardianDesk::default();
        desk_page(&mut a, a_desk, DeskB::default());
        let r = Run::from_guardian_wave_b(GuardianB::Collector);
        collector_hint(&mut b, &r, "F");
        assert!(a.iter().any(|b| *b != 0));
        assert!(b.iter().all(|b| *b == 0));
        assert!(!a_desk.unlocked());
    }
}
