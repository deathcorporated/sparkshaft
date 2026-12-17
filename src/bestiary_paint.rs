// SPDX-License-Identifier: GPL-3.0-only
//! Original machine silhouettes for the expanded mine population.
use sparkshaft::{bestiary, bestiary_boss};

const DARK: u32 = 0x291e34;
const GOLD: u32 = 0xffd791;
const ICE: u32 = 0xb2f6ec;
const LIGHT: u32 = 0xffeed9;
const STEEL: u32 = 0x58526d;
fn mix(a: u32, b: u32, n: u32, d: u32) -> u32 {
    let c = |shift: u32| ((((a >> shift) & 255) * (d - n) + ((b >> shift) & 255) * n) / d) << shift;
    c(16) | c(8) | c(0)
}
struct Sprite<'a> {
    out: &'a mut [u8],
    x: i32,
    y: i32,
    color: u32,
    lamp: u32,
}
impl Sprite<'_> {
    fn p(&mut self, x: i32, y: i32, c: u32) {
        let (x, y) = (self.x + x, self.y + y);
        if !(0..384).contains(&x) || !(0..216).contains(&y) {
            return;
        }
        let i = ((y * 384 + x) * 4) as usize;
        self.out[i..i + 4].copy_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]);
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.p(xx, yy, c);
            }
        }
    }
    fn line(&mut self, x: i32, y: i32, tx: i32, ty: i32, c: u32) {
        let t = (tx - x).abs().max((ty - y).abs()).max(1);
        for j in 0..=t {
            self.p(x + (tx - x) * j / t, y + (ty - y) * j / t, c);
        }
    }
    fn plate(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.rect(x, y, w, h, DARK);
        self.rect(x + 1, y + 1, w - 2, h - 2, self.color);
        self.rect(x + 1, y + 1, w - 2, 1, mix(self.color, LIGHT, 3, 7));
        self.rect(x + 2, y + h - 2, w - 4, 1, mix(self.color, DARK, 3, 7));
    }
    fn disk(&mut self, x: i32, y: i32, r: i32, c: u32) {
        for yy in -r..=r {
            for xx in -r..=r {
                if xx * xx + yy * yy <= r * r + r / 4 {
                    self.p(x + xx, y + yy, c);
                }
            }
        }
    }
    fn ball(&mut self, x: i32, y: i32, r: i32) {
        self.disk(x, y, r, DARK);
        self.disk(x, y, r - 1, self.color);
        self.disk(x - 1, y - 1, (r - 3).max(1), mix(self.color, LIGHT, 1, 3));
    }
    fn eye(&mut self, x: i32, y: i32, w: i32) {
        self.rect(x - 1, y - 1, w + 2, 4, DARK);
        self.rect(x, y, w, 2, self.lamp);
        for k in 0..w {
            if k % 4 == 0 {
                self.p(x + k, y, LIGHT);
            }
        }
    }
    fn iron(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.rect(x, y, w, h, DARK);
        self.rect(x + 1, y + 1, w - 2, h - 1, STEEL);
    }
    fn star(&mut self, x: i32, y: i32, c: u32) {
        self.p(x, y, c);
        self.p(x + 1, y, c);
        self.p(x - 1, y, c);
        self.p(x, y - 1, c);
        self.p(x, y + 1, c);
    }
    fn ticks(&mut self, r: i32, c: u32) {
        for k in [-1, 1] {
            self.rect(k * r - 1, -1, 3, 2, c);
            self.rect(-1, k * r - 1, 2, 3, c);
        }
    }
}
fn mob_body(s: &mut Sprite<'_>, brain: u8, tick: u32) {
    let hips = (tick / 7 % 2) as i32;
    match brain {
        0 => {
            // Grappling tongs: narrow visor and two lowered jaws.
            for k in [-1, 1] {
                s.iron(k * 7 - 2, 0, 4, 8);
                s.rect(k * 8 - 1, 5, 3, 3, s.color);
            }
            s.plate(-6, -5, 13, 11);
            s.eye(-3, -2, 7);
            s.iron(-4, 6, 3, 3 + hips);
            s.iron(2, 6, 3, 4 - hips);
        }
        1 => {
            // Instrument on a square planted base.
            s.iron(-8, 3, 17, 5);
            s.plate(-6, -7, 13, 12);
            s.ball(0, -2, 4);
            s.eye(-1, -3, 3);
            s.rect(-9, 0, 3, 3, STEEL);
            s.rect(7, 0, 3, 3, STEEL);
        }
        2 => {
            // Chisel ahead of narrow tracks.
            s.iron(-6, 1, 5, 8);
            s.iron(2, 1, 5, 8);
            for (y, w) in [(-9, 1), (-8, 3), (-7, 5), (-6, 7), (-5, 9), (-4, 11)] {
                s.rect(-w / 2, y, w, 2, DARK);
                s.p(0, y, s.color);
            }
            s.plate(-4, -3, 9, 10);
            s.eye(-1, -1, 3);
        }
        3 => {
            // Tall shutters protect a furnace grille.
            s.iron(-9, -7, 5, 16);
            s.iron(5, -7, 5, 16);
            s.plate(-5, -6, 11, 14);
            s.eye(-3, -3, 7);
            for k in [-2, 0, 2] {
                s.rect(k, 2, 1, 4, STEEL);
            }
        }
        4 => {
            // Compact orb with moment wheels.
            s.ball(0, 0, 7);
            s.eye(-2, -1, 5);
            let d = if hips == 0 { 2 } else { -2 };
            s.ball(-8, d, 3);
            s.ball(8, -d, 3);
        }
        5 => {
            // Six-footed slag crab.
            for d in [-5, 0, 5] {
                for k in [-1, 1] {
                    s.line(k * 3, d, k * (9 - (d != 0) as i32), d + 2, DARK);
                    s.p(k * 8, d + 2, STEEL);
                }
            }
            s.plate(-6, -5, 13, 10);
            s.eye(-4, -3, 9);
            s.plate(-4, 2, 9, 8);
        }
        6 => {
            // Beveled side wings suggest flanking lanes.
            for y in -6_i32..=5 {
                let w = 10 - y.abs();
                s.rect(-w, y, 2 * w + 1, 1, DARK);
                s.rect(-w + 1, y, 2 * w - 1, 1, s.color);
            }
            s.plate(-4, -5, 9, 12);
            s.eye(-2, -1, 5);
            s.rect(-10, 2, 3, 3, STEEL);
            s.rect(8, 2, 3, 3, STEEL);
        }
        7 => {
            // Bent pipe over a boiler pedestal.
            s.iron(-8, 4, 17, 6);
            s.ball(0, 1, 7);
            s.plate(-3, -9, 7, 9);
            s.plate(-4, -9, 9, 3);
            s.eye(-3, 1, 7);
            s.p(4, -8, LIGHT);
            s.p(-4, -8, LIGHT);
        }
        8 => {
            // Thread shuttle: long diagonal tail.
            s.line(-9, 5, 8, -5, DARK);
            s.line(-8, 6, 9, -4, s.color);
            s.ball(0, 0, 5);
            s.eye(-2, 0, 5);
            s.plate(-9, 3, 5, 4);
            s.plate(5, -6, 5, 4);
        }
        _ => {
            // Ground hatch lifts before the ambush.
            s.plate(-9, 1, 19, 7);
            s.iron(-6, -1, 13, 3);
            s.plate(-4, -5 - hips, 9, 9 + hips);
            s.eye(-2, -2 - hips, 5);
            s.p(-6, 6, GOLD);
            s.p(6, 6, GOLD);
        }
    }
}
fn trick(s: &mut Sprite<'_>, id: u8, armed: bool, tick: u32) {
    let y = -10;
    let c = if armed {
        GOLD
    } else {
        mix(s.color, LIGHT, 2, 5)
    };
    match id {
        0 => {
            s.rect(-3, y, 1, 3, DARK);
            s.rect(-2, y, 4, 2, c);
        }
        1 => {
            s.rect(-7, 7, 3, 3, STEEL);
            s.rect(5, 7, 3, 3, STEEL);
            s.p(-6, 9, c);
            s.p(6, 9, c);
        }
        2 => {
            s.rect(-5, y, 11, 3, DARK);
            s.rect(-4, y, 9, 1, c);
            s.p(-4, y + 1, LIGHT);
            s.p(4, y + 1, LIGHT);
        }
        3 => {
            s.rect(-5, y + 1, 3, 3, c);
            s.rect(3, y + 1, 3, 3, c);
            if armed && tick / 4 % 2 == 1 {
                s.p(4, y, LIGHT);
            }
        }
        _ => {
            s.line(-6, -7, -9, y, c);
            s.line(6, -7, 9, y, c);
            s.p(-10, y, c);
            s.p(10, y, c);
        }
    }
}
fn boss_body(s: &mut Sprite<'_>, id: u8, phase: bool, tick: u32) {
    let step = ((tick / 7) % 3) as i32;
    match id {
        0 => {
            // Tall capped columns.
            s.plate(-14, -7, 29, 17);
            s.plate(-10, -13, 21, 19);
            for k in [-1, 1] {
                s.plate(k * 12 - 3, -13, 6, 20);
                s.rect(k * 12 - 2, -15, 4, 2, s.lamp);
            }
            s.eye(-6, -6, 13);
            s.plate(-3, -17, 7, 5);
        }
        1 => {
            // Asymmetric flywheel rivets.
            s.iron(-14, 4, 29, 8);
            s.ball(-8, 1, 9);
            s.ball(8, -1, 10);
            s.eye(-5, -4, 11);
            s.plate(-5, -11, 11, 7);
            s.star(-8 + step, 3, s.lamp);
            s.star(8 - step, 3, s.lamp);
        }
        2 => {
            // Lateral pennants framing a mask.
            s.plate(-9, -12, 19, 22);
            s.ball(0, -6, 8);
            s.eye(-4, -7, 9);
            for k in [-1, 1] {
                s.line(k * 5, -1, k * 15, 11, DARK);
                s.line(k * 5, 0, k * 14, 11, s.color);
                s.plate(k * 9 - 3, 3, 6, 7);
                s.rect(k * 13 - 2, 10, 5, 3, s.color);
            }
            s.rect(-4, -16, 9, 3, s.lamp);
        }
        3 => {
            // Wide box carriage and turning wheels.
            for k in [-1, 1] {
                s.ball(k * 11, 7, 6);
                s.star(k * 11, 7, s.lamp);
            }
            s.plate(-15, -7, 31, 15);
            s.plate(-10, -12, 21, 11);
            s.eye(-7, -3, 15);
            s.plate(-12, -15, 5, 7);
            s.plate(8, -15, 5, 7);
        }
        4 => {
            // Twin tuning forks and a central core.
            s.plate(-11, -5, 23, 16);
            s.ball(0, -2, 7);
            s.eye(-4, -2, 9);
            for k in [-1, 1] {
                s.plate(k * 12 - 3, -12, 7, 14);
                s.rect(k * 12, -12, 2, 9, DARK);
                s.p(k * 13, -11 + step, s.lamp);
            }
        }
        5 => {
            // Broken crystal crown.
            for k in [-1, 1] {
                s.line(k * 2, -8, k * 12, -15, s.color);
                s.line(k * 11, -15, k * 15, -4, LIGHT);
                s.line(k * 15, -4, k * 8, 9, s.color);
                s.plate(k * 9 - 3, -6, 7, 13);
            }
            s.ball(0, 1, 10);
            s.eye(-6, -4, 13);
            s.plate(-2, -17, 5, 8);
        }
        _ => {
            // Moving portcullis and heavy jambs.
            s.plate(-16, -13, 7, 25);
            s.plate(10, -13, 7, 25);
            s.plate(-12, -14, 25, 8);
            s.plate(-8, -7, 17, 18);
            s.eye(-5, -5, 11);
            for x in [-6, -2, 2, 6] {
                s.rect(x, 0, 2, 7 + step, STEEL);
            }
            s.rect(-4, -17, 9, 4, s.lamp);
        }
    }
    if phase {
        let gap = step + 1;
        s.star(-17, -8 - gap, ICE);
        s.star(17, 7 + gap, ICE);
        s.rect(-5, 10, 11, 2, ICE);
        s.p(0, 11, LIGHT);
    }
}

/// Draw an expanded-catalog foe. Legacy and unknown kinds are a no-op.
#[allow(clippy::too_many_arguments)]
pub fn draw(
    out: &mut [u8],
    kind: u8,
    x: i32,
    y: i32,
    tick: u32,
    phase: bool,
    windup: u16,
    recovery: u16,
    marked: bool,
) {
    if out.len() < 384 * 216 * 4 || !(-25..410).contains(&x) || !(-25..242).contains(&y) {
        return;
    }
    let b = bestiary_boss::boss(kind);
    let m = bestiary::mob(kind);
    let hue = if let Some(spec) = b {
        spec.hue
    } else if let Some(spec) = m {
        spec.hue
    } else {
        return;
    };
    let size = if b.is_some() { 20 } else { 12 };
    let armed = windup != 0;
    let color = if phase { mix(hue, 0xc17fe9, 2, 5) } else { hue };
    let color = if armed && windup <= 9 {
        mix(color, 0xff655c, 2, 5)
    } else {
        color
    };
    let lamp = if armed {
        if windup <= 9 { 0xffb679 } else { GOLD }
    } else if recovery > 0 {
        0x9eb7be
    } else if phase {
        ICE
    } else {
        LIGHT
    };
    let bob = if recovery > 0 {
        1
    } else {
        ((tick / 9 + u32::from(kind)) % 3 == 1) as i32
    };
    let mut s = Sprite {
        out,
        x,
        y: y + bob,
        color,
        lamp,
    };
    if armed {
        let c = if windup <= 9 { 0xff8a66 } else { 0xcfa77a };
        s.line(-size, 5, -size, 8, c);
        s.line(size, 5, size, 8, c);
        s.line(-size, 8, -size + 3, 8, c);
        s.line(size - 3, 8, size, 8, c);
    } else if recovery > 0 {
        let t = ((tick / 5) % 3) as i32;
        s.p(-size + 1, -4 - t, 0x80999d);
        s.p(size - 1, -5 - t, 0x80999d);
    }
    if let Some(spec) = m {
        mob_body(&mut s, spec.brain, tick);
        trick(&mut s, spec.trick, armed, tick);
    } else {
        boss_body(&mut s, kind - bestiary_boss::FIRST_KIND, phase, tick);
    }
    if marked {
        s.ticks(size + 2, ICE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    fn record(kind: u8, phase: bool, windup: u16, recovery: u16, mark: bool) -> Vec<u8> {
        let mut a = vec![0; 384 * 216 * 4];
        draw(&mut a, kind, 190, 103, 0, phase, windup, recovery, mark);
        a
    }
    fn alpha(a: Vec<u8>) -> Vec<bool> {
        a.chunks_exact(4).map(|p| p[3] != 0).collect()
    }
    #[test]
    fn ten_brains_five_tricks_and_seven_bosses_have_unique_silhouettes() {
        let mut mobs = BTreeSet::new();
        for kind in bestiary::FIRST_MOB..=bestiary::LAST_MOB {
            assert!(
                mobs.insert(alpha(record(kind, false, 0, 0, false))),
                "{kind}"
            );
        }
        assert_eq!(mobs.len(), 50);
        let mut bosses = BTreeSet::new();
        for kind in bestiary_boss::FIRST_KIND..=bestiary_boss::FIRST_KIND + 6 {
            assert!(
                bosses.insert(alpha(record(kind, false, 0, 0, false))),
                "{kind}"
            );
            assert_ne!(
                record(kind, false, 0, 0, false),
                record(kind, true, 0, 0, false)
            );
        }
    }
    #[test]
    fn tell_recovery_and_mark_are_distinct() {
        for kind in bestiary::FIRST_MOB..=bestiary_boss::FIRST_KIND + 6 {
            let set: BTreeSet<_> = [
                record(kind, false, 30, 0, false),
                record(kind, false, 3, 0, false),
                record(kind, false, 0, 30, false),
                record(kind, false, 0, 0, true),
                record(kind, false, 0, 0, false),
            ]
            .into_iter()
            .collect();
            assert_eq!(set.len(), 5);
        }
    }
}
