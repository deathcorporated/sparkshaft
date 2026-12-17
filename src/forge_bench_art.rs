// SPDX-License-Identifier: GPL-3.0-only
//! Code-native steampunk forge. Paints directly into the 384×216 RGBA canvas.

const W: i32 = 384;
const H: i32 = 216;
const INK: u32 = 0x15141c;
const SHADOW: u32 = 0x24222b;
const IRON_DARK: u32 = 0x35333f;
const IRON: u32 = 0x52505c;
const IRON_HI: u32 = 0x726777;
const COPPER_DARK: u32 = 0x703f39;
const COPPER: u32 = 0xbb7047;
const COPPER_HI: u32 = 0xf3b772;
const PAPER: u32 = 0xf9dfaa;
const AZURE: u32 = 0x69e7ff;
const BLUE: u32 = 0x329bef;

struct Canvas<'a> {
    out: &'a mut [u8],
    x: i32,
    y: i32,
}

impl Canvas<'_> {
    fn blend(&mut self, x: i32, y: i32, color: u32, a: u8) {
        let u = i64::from(self.x) + i64::from(x);
        let v = i64::from(self.y) + i64::from(y);
        if u < 0 || u >= i64::from(W) || v < 0 || v >= i64::from(H) {
            return;
        }
        let i = ((v * i64::from(W) + u) * 4) as usize;
        let a = u32::from(a);
        for (j, shift) in [16, 8, 0].into_iter().enumerate() {
            let from = u32::from(self.out[i + j]);
            let to = (color >> shift) & 255;
            self.out[i + j] = ((from * (255 - a) + to * a + 127) / 255) as u8;
        }
        let alpha = u32::from(self.out[i + 3]);
        self.out[i + 3] = (alpha + ((255 - alpha) * a + 127) / 255) as u8;
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        for j in y..y + h {
            for i in x..x + w {
                self.blend(i, j, color, 255);
            }
        }
    }

    fn line(&mut self, a: (i32, i32), b: (i32, i32), color: u32, alpha: u8) {
        let (mut x, mut y) = a;
        let dx = (b.0 - x).abs();
        let dy = -(b.1 - y).abs();
        let sx = (b.0 - x).signum();
        let sy = (b.1 - y).signum();
        let mut err = dx + dy;
        loop {
            self.blend(x, y, color, alpha);
            if (x, y) == b {
                break;
            }
            let e = 2 * err;
            if e >= dy {
                err += dy;
                x += sx;
            }
            if e <= dx {
                err += dx;
                y += sy;
            }
        }
    }

    fn circle(&mut self, x: i32, y: i32, r: i32, color: u32) {
        for dy in -r..=r {
            for dx in -r..=r {
                if dx * dx + dy * dy <= r * r + r / 2 {
                    self.blend(x + dx, y + dy, color, 255);
                }
            }
        }
    }
}

/// Centered around `(x,y)`; normal footprint 76×44. Use remaining 3→0 for
/// the lamps; on successful third fusion animate burst 60→1 then use 0.
/// 60..=36: neon charge; 35..=1: break and particles; 0: stable wreck.
pub fn draw(out: &mut [u8], x: i32, y: i32, remaining: u8, tick: u32, burst: u8) {
    if out.len() < (W * H * 4) as usize {
        return;
    }
    let mut c = Canvas { out, x, y };
    let remaining = remaining.min(3);
    let elapsed = if burst > 0 { 60 - burst.min(60) } else { 60 };
    let charging = burst > 0 && elapsed < 25;
    let broken = remaining == 0 && elapsed >= 25;
    let power = (f32::from(elapsed) / 24.).clamp(0., 1.);
    if charging {
        charge_aura(&mut c, tick, power, false);
    }

    // Broad silhouette, pipework and brass collars. The casing is shaded
    // top-left; the lip, corners and rivets stay legible on a dark plate.
    c.rect(-36, 16, 72, 4, SHADOW);
    for x in [-28, 20] {
        c.rect(x - 2, 8, 13, 11, INK);
        c.rect(x, 8, 8, 9, IRON_DARK);
        c.rect(x + 1, 8, 2, 8, IRON_HI);
        c.rect(x - 3, 17, 15, 2, COPPER_DARK);
    }
    c.rect(-36, -6, 10, 4, INK);
    c.rect(-37, -16, 5, 11, INK);
    c.rect(-36, -15, 3, 10, COPPER_DARK);
    c.rect(-36, -15, 1, 10, COPPER);
    c.rect(-37, -17, 6, 3, COPPER);
    c.rect(-36, -18, 5, 1, COPPER_HI);
    c.rect(-35, -5, 8, 2, COPPER);
    c.rect(28, -10, 8, 5, INK);
    c.rect(33, -16, 4, 10, COPPER_DARK);
    c.rect(34, -16, 2, 9, COPPER);
    c.rect(32, -17, 6, 2, COPPER_HI);
    c.rect(30, -9, 6, 2, COPPER);
    if broken {
        // Two separate half-casings slump against their own feet.
        c.rect(-31, -8, 27, 24, INK);
        c.rect(-29, -7, 23, 21, IRON);
        c.rect(-6, -5, 6, 12, INK);
        c.rect(-6, 9, 3, 5, IRON_DARK);
        c.rect(12, -6, 19, 22, INK);
        c.rect(14, -5, 15, 20, IRON);
        c.rect(8, -3, 8, 9, INK);
        c.rect(8, 7, 8, 6, IRON_DARK);
        c.rect(-4, 14, 3, 2, COPPER_DARK);
        c.rect(1, 16, 5, 1, SHADOW);
        c.rect(11, 17, 2, 1, COPPER);
    } else {
        c.rect(-31, -8, 62, 24, INK);
        c.rect(-29, -7, 58, 21, IRON);
    }
    c.rect(-27, -2, 26, 13, INK);
    c.rect(-26, -1, 24, 11, IRON_DARK);
    c.rect(-25, 0, 22, 1, IRON_HI);
    for x in [-24, -20, -16, -12, -8] {
        c.rect(x, 2, 2, 6, SHADOW);
        c.rect(x + 1, 3, 1, 4, COPPER_DARK);
    }

    if broken {
        // Torn lip and broken belt, with alternating sharply cut edges.
        c.rect(-29, -9, 22, 3, COPPER);
        c.rect(-28, -10, 19, 1, COPPER_HI);
        c.rect(-9, -8, 5, 3, COPPER_DARK);
        c.rect(-4, -6, 7, 2, INK);
        c.rect(3, -7, 4, 4, SHADOW);
        c.rect(7, -9, 23, 3, COPPER_DARK);
        c.rect(8, -9, 22, 1, COPPER);
        c.line((-18, 1), (-12, 4), INK, 255);
        c.line((-12, 4), (-16, 8), INK, 255);
        c.line((22, 2), (25, 9), INK, 255);
        c.rect(3, -7, 1, 1, BLUE);
    } else {
        c.rect(-32, -10, 64, 5, INK);
        c.rect(-31, -10, 62, 1, COPPER_HI);
        c.rect(-30, -9, 60, 2, COPPER);
        c.rect(-31, -7, 62, 1, COPPER_DARK);
        c.rect(-17, -14, 7, 4, INK);
        c.rect(-16, -13, 5, 3, IRON);
        c.rect(-21, -16, 15, 3, IRON_DARK);
        c.rect(-20, -16, 13, 1, IRON_HI);
        c.rect(-18, -17, 9, 1, COPPER);
    }

    // Boiler wheel and barometer: a spinning square-ended six-spoke wheel
    // reads better than scaled antialiased art at native resolution.
    let wheel_y = if broken { 8 } else { 4 };
    c.circle(21, wheel_y, 9, INK);
    c.circle(21, wheel_y, 8, COPPER_DARK);
    c.circle(21, wheel_y, 6, COPPER);
    c.circle(21, wheel_y, 5, SHADOW);
    let wheel = if broken {
        1.1
    } else {
        (tick % 96) as f32 * std::f32::consts::TAU / 96.0
    };
    for i in 0..6 {
        let theta = wheel + i as f32 * std::f32::consts::TAU / 6.0;
        let (s, t) = theta.sin_cos();
        c.line(
            (21, wheel_y),
            (
                21 + (t * 5.0).round() as i32,
                wheel_y + (s * 5.0).round() as i32,
            ),
            COPPER,
            255,
        );
    }
    c.circle(21, wheel_y, 2, COPPER_HI);
    c.rect(20, wheel_y - 1, 1, 1, PAPER);
    if !broken {
        c.rect(7, -13, 4, 5, COPPER);
        c.circle(9, -17, 6, INK);
        c.circle(9, -17, 5, COPPER_DARK);
        c.circle(9, -17, 4, PAPER);
        c.rect(8, -20, 1, 1, COPPER_DARK);
        c.rect(11, -18, 1, 1, COPPER_DARK);
        let shake = if charging {
            ((tick % 512) as f32 * 0.83).sin() * (0.25 + 0.77 * power)
        } else {
            ((tick % 512) as f32 * 0.16).sin() * 0.38
        };
        let pressure = -2.6 + f32::from(3 - remaining) * 0.78 + shake;
        c.line(
            (9, -16),
            (
                9 + (pressure.cos() * 3.4).round() as i32,
                -16 + (pressure.sin() * 3.4).round() as i32,
            ),
            COPPER_DARK,
            255,
        );
    }
    for (n, x) in [0, 5, 10].into_iter().enumerate() {
        if broken {
            if n == 1 {
                c.rect(x, 11, 3, 2, IRON_DARK);
            }
            continue;
        }
        c.rect(x - 1, 1, 5, 6, INK);
        c.rect(
            x,
            2,
            3,
            4,
            if n < remaining as usize {
                BLUE
            } else {
                IRON_DARK
            },
        );
        if n < remaining as usize {
            c.rect(x, 2, 2, 2, AZURE);
            c.blend(x + 1, 2, 0xd7fcff, 210);
        }
    }
    for x in [-27, -1, 13, 27] {
        if !broken || !(-6..=13).contains(&x) {
            c.rect(x, 12, 1, 1, COPPER_HI);
        }
    }
    if broken {
        c.rect(-29, 15, 24, 1, COPPER_DARK);
        c.rect(13, 16, 16, 1, COPPER_DARK);
    } else {
        c.rect(-29, 15, 58, 1, COPPER_DARK);
    }

    if charging {
        charge_aura(&mut c, tick, power, true);
    } else if burst > 0 {
        sparks(&mut c, elapsed - 25);
    } else if remaining > 0 {
        steam(&mut c, tick);
    }
}

// A cold halo hugs the silhouette, leaving the copper readable. The broad
// accents build gradually; two bright heads travel in opposite directions.
fn charge_aura(c: &mut Canvas<'_>, tick: u32, power: f32, foreground: bool) {
    const OUTLINE: [(i32, i32); 19] = [
        (-37, -19),
        (-30, -21),
        (-22, -21),
        (-17, -23),
        (-9, -21),
        (2, -22),
        (9, -25),
        (16, -23),
        (25, -20),
        (35, -21),
        (39, -15),
        (38, 1),
        (39, 16),
        (32, 21),
        (11, 21),
        (-11, 21),
        (-32, 21),
        (-38, 16),
        (-39, 0),
    ];
    let pulse = 0.75 + ((tick % 120) as f32 * 0.55).sin() * 0.16;
    let strength = 0.29 + power.powf(1.25) * 0.71;
    for (n, &a) in OUTLINE.iter().enumerate() {
        let b = OUTLINE[(n + 1) % OUTLINE.len()];
        if foreground {
            let wave1 = (n as u32 * 3 + (tick % 57) * 2 % 57) % 57;
            let wave2 = (n as u32 * 3 + 57 - tick % 57) % 57;
            if wave1 < 13 || wave2 < 7 || power > 0.80 {
                c.line(a, b, 0x9df5ff, (strength * pulse * 248.) as u8);
            }
        } else {
            for i in -1..=1 {
                c.line(
                    (a.0 + i, a.1 - 1),
                    (b.0 + i, b.1 - 1),
                    0x3268e2,
                    (strength * 67.) as u8,
                );
                c.line(
                    (a.0 + i, a.1 + 1),
                    (b.0 + i, b.1 + 1),
                    BLUE,
                    (strength * 78.) as u8,
                );
            }
            c.line(a, b, 0x427aff, (strength * 189.) as u8);
        }
    }
    if foreground && power > 0.53 {
        let p = ((tick as usize + 3) % 10) as i32;
        c.line((-32 + p, -11), (-31 + p, -13), AZURE, (power * 225.) as u8);
        c.line((22 - p, -11), (23 - p, -13), AZURE, (power * 225.) as u8);
        c.blend(8, -20, 0xd7fcff, (power * 201.) as u8);
    }
}

fn steam(c: &mut Canvas<'_>, tick: u32) {
    for (j, x) in [-35, 35].into_iter().enumerate() {
        for p in 0..3 {
            let t = (tick % 72 + p * 24 + j as u32 * 13) % 72;
            let f = t as f32 / 72.;
            let px = x + ((f * 13. + p as f32).sin() * 2. * f).round() as i32;
            let py = -19 - (f * 12.).round() as i32;
            let a = ((1. - f).powf(1.7) * 120.) as u8;
            c.blend(px, py, 0xc3b5b6, a);
            c.blend(px + 1, py, 0xc3b5b6, a / 2);
        }
    }
}

fn hash(mut n: u32) -> u32 {
    n ^= n >> 16;
    n = n.wrapping_mul(0x7feb_352d);
    n ^= n >> 15;
    n.wrapping_mul(0x846c_a68b) ^ (n >> 16)
}

fn sparks(c: &mut Canvas<'_>, elapsed: u8) {
    let t = f32::from(elapsed) / 35.0;
    let ease = |q: f32| 1. - (1. - q.clamp(0., 1.)).powi(3);
    let origin = (0., -9.);
    if elapsed < 13 {
        let flash = (1. - f32::from(elapsed) / 13.).powi(2);
        let r = 2 + (ease(t * 3.) * 10.).round() as i32;
        for y in -r..=r {
            for x in -r..=r {
                let fade = 1. - ((x * x + y * y) as f32).sqrt() / r as f32;
                if fade > 0. {
                    c.blend(x, y - 9, AZURE, (fade * flash * 210.) as u8);
                }
            }
        }
    }

    for i in 0..9_u32 {
        // Individual chunks from the housing continue along short arcs,
        // visibly detaching only after the charging outline has peaked.
        let h = hash(i + 361);
        let x0 = (h & 31) as i32 - 15;
        let y0 = -12 + ((h >> 8) & 7) as i32;
        let dx = x0.signum() as f32 * (13. + ((h >> 14) & 7) as f32);
        let dy = 9. + ((h >> 20) & 7) as f32 * 0.83;
        let x = x0 + (dx * ease(t)).round() as i32;
        let y = y0 + (-dy * ease(t) + 32. * t * t).round() as i32;
        let a = ((1. - t.clamp(0., 1.)) * 220.) as u8;
        let color = if i % 3 == 0 { COPPER_HI } else { COPPER };
        c.blend(x, y, color, a);
        c.blend(x + 1, y + 1, BLUE, a / 2);
    }

    for i in 0..32_u32 {
        let h = hash(i + 93);
        let delay = ((h >> 16) & 7) as f32 / 60.;
        let dt = (t - delay).max(0.);
        if dt == 0. && delay != 0. {
            continue;
        }
        let theta = ((h & 255) as f32 / 255.) * std::f32::consts::PI + std::f32::consts::PI;
        let (vy, vx) = theta.sin_cos();
        let distance = 15. + ((h >> 8) & 31) as f32 * 0.46;
        let at = |d: f32| {
            let e = ease(d);
            (
                (origin.0 + vx * distance * e).round() as i32,
                (origin.1 + vy * distance * e + 29. * d * d).round() as i32,
            )
        };
        let (x, y) = at(dt);
        let a = ((1. - (dt * 1.15).min(1.)).powf(1.65) * 255.) as u8;
        let color = match h & 3 {
            0 => 0xc5faff,
            1 => AZURE,
            2 => BLUE,
            _ => 0x545ff9,
        };
        c.line(at((dt - 0.055).max(0.)), (x, y), color, a / 3);
        c.blend(x, y, color, a);
        if i % 4 == 0 && elapsed < 31 {
            c.blend(x + 1, y, color, a / 2);
            c.blend(x, y - 1, color, a / 2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pixel(buf: &[u8], x: i32, y: i32) -> &[u8] {
        let at = ((y * W + x) * 4) as usize;
        &buf[at..at + 4]
    }
    #[test]
    fn three_lamps_discharge_and_blue_burst_changes_then_finishes() {
        let blank = vec![0_u8; (W * H * 4) as usize];
        let mut normal = blank.clone();
        let mut two = blank.clone();
        let mut charge = blank.clone();
        let mut blast = blank.clone();
        let mut late = blank.clone();
        let mut spent = blank.clone();
        draw(&mut normal, 192, 109, 3, 101, 0);
        draw(&mut two, 192, 109, 2, 101, 0);
        draw(&mut charge, 192, 109, 0, 101, 44);
        draw(&mut blast, 192, 109, 0, 101, 26);
        draw(&mut late, 192, 109, 0, 101, 8);
        draw(&mut spent, 192, 109, 0, 101, 0);
        assert_eq!(pixel(&normal, 192, 111), pixel(&two, 192, 111));
        assert_eq!(pixel(&normal, 197, 111), pixel(&two, 197, 111));
        assert_ne!(pixel(&normal, 202, 111), pixel(&two, 202, 111));
        assert_ne!(charge, blast);
        assert!(pixel(&charge, 153, 109)[2] > pixel(&spent, 153, 109)[2]);
        assert_ne!(blast, spent);
        assert_ne!(blast, late);
        assert!(
            blast
                .chunks_exact(4)
                .zip(spent.chunks_exact(4))
                .any(|(b, s)| b[2] > 100 && b[2] > b[0] + 30 && s[3] == 0)
        );
        let mut still = blank;
        draw(&mut still, 192, 109, 0, 987, 0);
        assert_eq!(spent, still);
    }

    #[test]
    fn edges_and_tiny_destination_are_safe() {
        let mut out = vec![0_u8; (W * H * 4) as usize];
        draw(&mut out, 0, 0, 0, u32::MAX, 10);
        draw(&mut out, W - 1, H - 1, 1, u32::MAX, 0);
        draw(&mut out, i32::MIN, i32::MAX, 3, 0, 0);
        draw(&mut [0_u8; 4], 0, 0, 0, 0, 0);
        assert!(out.iter().any(|&v| v != 0));
    }
}
