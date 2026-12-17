// SPDX-License-Identifier: GPL-3.0-only
//! Tight native-raster effects: empty interiors preserve enemies and attack telegraphs.
use crate::hi_canvas::{Canvas, HEIGHT, SCALE, WIDTH};
const SLATE: u32 = 0x182435;
const FIRE: u32 = 0xf98b59;
const PAPER: u32 = 0xffeed3;
const ICE: u32 = 0x8ce9e7;
const RED: u32 = 0xff7468;
const VIOLET: u32 = 0xd4a5ff;
const GOLD: u32 = 0xffc478;

pub fn available(out: &[u8]) -> bool {
    out.len() >= WIDTH * HEIGHT * 4
}
fn q(v: f32) -> i32 {
    (v * SCALE as f32).round() as i32
}

pub fn shot(
    out: &mut [u8],
    at: (f32, f32),
    v: (f32, f32),
    hostile: bool,
    bounced: bool,
    ghost: bool,
) {
    let c = &mut Canvas::new(out);
    let (x, y) = (q(at.0), q(at.1));
    let (vx, vy) = (q(v.0 * 1.6), q(v.1 * 1.6));
    let signal = if hostile { RED } else { ICE };
    let rim = if bounced { GOLD } else { signal };
    c.line(x - vx, y - vy, x, y, signal);
    c.line(x - vx / 2, y - vy / 2 + 1, x, y + 1, rim);
    if hostile {
        c.poly(&[(x, y - 6), (x + 6, y), (x, y + 6), (x - 6, y)], SLATE);
        c.poly(&[(x, y - 4), (x + 4, y), (x, y + 4), (x - 4, y)], rim);
    } else {
        c.ellipse(x, y, 4, 4, SLATE);
        c.ellipse(x, y, 3, 3, rim);
    }
    c.rect(x - 1, y - 1, 3, 3, if ghost { VIOLET } else { PAPER });
}

pub fn muzzle(out: &mut [u8], at: (f32, f32), dir: (f32, f32), recoil: i32) {
    let c = &mut Canvas::new(out);
    let (x, y) = (q(at.0), q(at.1));
    let t = (recoil - 3).clamp(2, 4);
    let (fx, fy) = (q(dir.0 * t as f32), q(dir.1 * t as f32));
    let (wx, wy) = (-fy / 2, fx / 2);
    c.poly(
        &[
            (x - fx / 3, y - fy / 3),
            (x + wx, y + wy),
            (x + fx, y + fy),
            (x - wx, y - wy),
        ],
        FIRE,
    );
    c.line(x, y, x + fx * 3 / 4, y + fy * 3 / 4, GOLD);
    c.ellipse(x, y, 3, 3, PAPER);
}

pub fn spell(out: &mut [u8], at: (f32, f32), radius: f32, ttl: u16, kind: u8, reduced: bool) {
    let c = &mut Canvas::new(out);
    let (x, y) = (q(at.0), q(at.1));
    let r = q(radius.clamp(1.0, 90.0)) as f32;
    let color = [ICE, GOLD, VIOLET, RED, PAPER][usize::from(kind % 5)];
    let segments = [8, 12, 6, 8, 10][usize::from(kind % 5)];
    let phase = if reduced {
        0.0
    } else {
        f32::from(ttl % 32) * 0.018
    };
    let pt = |a: f32, d: f32| {
        (
            x + (a.cos() * d).round() as i32,
            y + (a.sin() * d).round() as i32,
        )
    };
    let step = std::f32::consts::TAU / segments as f32;
    for i in 0..segments {
        let start = i as f32 * step + phase;
        for sub in 0..4 {
            let (a, b) = (
                start + sub as f32 * step * 0.16,
                start + (sub + 1) as f32 * step * 0.16,
            );
            let ((ax, ay), (bx, by)) = (pt(a, r), pt(b, r));
            c.line(ax, ay, bx, by, color);
        }
        let (ax, ay) = pt(start, r);
        let (bx, by) = pt(start, (r - 3.).max(1.));
        c.line(ax, ay, bx, by, color);
        if !reduced && i % 2 == 0 {
            let (sx, sy) = pt(start + step * 0.33, r + 4.);
            c.pixel(sx, sy, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn effects_preserve_center_and_reduced_motion_freezes_phase() {
        let mut a = vec![0; WIDTH * HEIGHT * 4];
        let mut b = a.clone();
        assert!(available(&a));
        spell(&mut a, (100.25, 115.75), 20., 39, 3, true);
        spell(&mut b, (100.25, 115.75), 20., 20, 3, true);
        assert_eq!(a, b);
        assert!(a.iter().any(|&v| v != 0));
        let center = (463 * WIDTH + 401) * 4;
        assert_eq!(&a[center..center + 4], &[0; 4]);
        shot(&mut a, (100.25, 115.75), (5., 1.), true, false, false);
        assert_eq!(&a[center..center + 4], &[255, 238, 211, 255]);
        muzzle(&mut a, (100., 110.), (0., 1.), 7);
        assert_ne!(a, b);
    }
}
