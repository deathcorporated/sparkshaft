// SPDX-License-Identifier: GPL-3.0-only
mod drill;
mod fan;
mod impulse;

const GW: i32 = 35;
const GH: i32 = 23;
const LOCAL_X: i32 = 4;
const LOCAL_Y: i32 = 11;
const COLORS: [u32; 10] = [
    0x7ecddd, 0xf6be7c, 0xc695ef, 0x66e0c3, 0x8fece9, 0x969fff, 0xf8a1ac, 0xc5e78d, 0xf59458,
    0xe7d2fa,
];

struct Rig<'a>(&'a mut [u32; (GW * GH) as usize]);
impl Rig<'_> {
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        for py in (y + LOCAL_Y).max(0)..(y + LOCAL_Y + h).min(GH) {
            for px in (x + LOCAL_X).max(0)..(x + LOCAL_X + w).min(GW) {
                self.0[(py * GW + px) as usize] = color;
            }
        }
    }
}

fn model(
    frame: usize,
    ranks: &[u8; 10],
    part: Option<u8>,
    relic: Option<u8>,
    tick: u32,
) -> [u32; (GW * GH) as usize] {
    let mut px = [0; (GW * GH) as usize];
    let mut r = Rig(&mut px);
    match frame {
        1 => fan::draw(&mut r, ranks, part, relic, tick),
        2 => drill::draw(&mut r, ranks, part, relic, tick),
        _ => impulse::draw(&mut r, ranks, part, relic, tick),
    }
    for (i, &rank) in ranks.iter().enumerate() {
        for step in 0..rank.min(6) {
            let at = i as i32 % 5 * 6 + step as i32;
            r.rect(at - 2, if i < 5 { 9 } else { -10 }, 1, 2, COLORS[i]);
        }
    }
    px
}

fn dot(out: &mut [u8], x: i32, y: i32, rgb: u32) {
    if (0..384).contains(&x) && (0..216).contains(&y) {
        let n = ((y * 384 + x) * 4) as usize;
        out[n..n + 4].copy_from_slice(&[(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, 255]);
    }
}

pub struct DisplayGun {
    pub frame: usize,
    pub ranks: [u8; 10],
    pub part: Option<u8>,
    pub relic: Option<u8>,
    pub pattern_marks: u8,
    pub relic_marks: u8,
    pub tick: u32,
}

impl DisplayGun {
    pub fn draw(&self, out: &mut [u8], at: (f32, f32), dir: (f32, f32), zoom: f32, clip: bool) {
        let mut pixels = model(self.frame, &self.ranks, self.part, self.relic, self.tick);
        let mut rig = Rig(&mut pixels);
        for i in 0..3 {
            if self.pattern_marks & (1 << i) != 0 {
                rig.rect(
                    2 + i * 4,
                    -5,
                    2,
                    2,
                    [0xebae63, 0xca94d0, 0x9fe0dd][i as usize],
                );
            }
            if self.relic_marks & (1 << i) != 0 {
                rig.rect(
                    4 + i * 4,
                    5,
                    2,
                    2,
                    [0x9ff1e9, 0x94bbf9, 0xf5c985][i as usize],
                );
            }
        }
        let (ux, uy) = dir;
        let width = (35.0 * zoom).ceil() as i32;
        let flip = if ux < -0.02 { -1. } else { 1. };
        let (ax, ay) = (at.0.floor() as i32, at.1.floor() as i32);
        for y in -width..=width {
            for x in -width..=width {
                let xx = ((x as f32 * ux + y as f32 * uy) / zoom).round() as i32 + LOCAL_X;
                let yy = ((-x as f32 * uy + y as f32 * ux) * flip / zoom).round() as i32 + LOCAL_Y;
                if (0..GW).contains(&xx) && (0..GH).contains(&yy) {
                    let color = pixels[(yy * GW + xx) as usize];
                    let py = ay + y;
                    if color != 0 && (!clip || (57..204).contains(&py)) {
                        dot(out, ax + x, py, color);
                    }
                }
            }
        }
    }

    pub fn rail(&self, out: &mut [u8], x: i32, y: i32) {
        for (i, &rank) in self.ranks.iter().enumerate() {
            for j in 0..6 {
                let color = if j < rank { COLORS[i] } else { 0x3e344a };
                for dy in 0..2 {
                    dot(out, x + i as i32 * 9 + j as i32, y + dy, color);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_has_48_distinct_raster_models() {
        let mut sprites = std::collections::HashSet::new();
        for p in sparkshaft::delve_forge::WEAPON_PRESETS {
            let donor = p.patterns & !(1 << p.frame);
            let d = DisplayGun {
                frame: p.frame,
                ranks: [0; 10],
                part: (donor != 0).then(|| donor.trailing_zeros() as u8),
                relic: (p.relics != 0).then(|| p.relics.trailing_zeros() as u8),
                pattern_marks: donor,
                relic_marks: p.relics,
                tick: 20,
            };
            let mut out = vec![0; 384 * 216 * 4];
            d.draw(&mut out, (132., 100.), (1., 0.), 2.5, false);
            assert!(
                sprites.insert(out),
                "duplicate outline or visible marks for {}",
                p.name
            );
        }
    }

    #[test]
    fn new_ranks_remain_visible_with_every_other_upgrade() {
        for frame in 0..3 {
            for f in 0..10 {
                for rank in 0..6 {
                    let mut ranks = [6; 10];
                    ranks[f] = rank;
                    let a = DisplayGun {
                        frame,
                        ranks,
                        part: Some(0),
                        relic: Some(1),
                        pattern_marks: 1,
                        relic_marks: 2,
                        tick: 10,
                    };
                    ranks[f] += 1;
                    let b = DisplayGun { frame, ranks, ..a };
                    let mut aa = vec![0; 384 * 216 * 4];
                    let mut bb = aa.clone();
                    a.draw(&mut aa, (100., 80.), (1., 0.), 2., false);
                    a.rail(&mut aa, 40, 130);
                    b.draw(&mut bb, (100., 80.), (1., 0.), 2., false);
                    b.rail(&mut bb, 40, 130);
                    assert_ne!(aa, bb, "weapon {frame}, family {f}, rank {rank}");
                }
            }
        }
    }
}
