// SPDX-License-Identifier: GPL-3.0-only
//! Large loot illustrations, drawn directly in the original 112-unit plate space.
pub(super) enum Item {
    Blueprint,
    UpgradeKit,
    Supplies,
}
struct Plate<'a> {
    out: &'a mut [u8],
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    size: i32,
    muted: bool,
}
impl Plate<'_> {
    fn pixel(&mut self, x: i32, y: i32, color: u32) {
        let (x, y) = (self.x + x, self.y + y);
        if !(0..self.w).contains(&x) || !(0..self.h).contains(&y) {
            return;
        }
        let n = ((y * self.w + x) * 4) as usize;
        let mut rgb = [(color >> 16) as u8, (color >> 8) as u8, color as u8, 255];
        if self.muted {
            for (i, s) in rgb.iter_mut().take(3).enumerate() {
                *s = ((u16::from(*s) + u16::from([105u8, 116, 140][i])) / 2) as u8;
            }
        }
        self.out[n..n + 4].copy_from_slice(&rgb);
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        let size = self.size;
        let q = |a: i32| (a * size + 56) / 112;
        for yy in q(y)..q(y + h) {
            for xx in q(x)..q(x + w) {
                self.pixel(xx, yy, c);
            }
        }
    }
    fn line(&mut self, x: i32, y: i32, u: i32, v: i32, c: u32) {
        let size = self.size;
        let q = |a: i32| (a * size + 56) / 112;
        let (x, y, u, v) = (q(x), q(y), q(u), q(v));
        let n = (u - x).abs().max((v - y).abs()).max(1);
        for i in 0..=n {
            self.pixel(x + (u - x) * i / n, y + (v - y) * i / n, c);
        }
    }
    fn disc(&mut self, x: i32, y: i32, r: i32, c: u32) {
        for j in -r..=r {
            let a = ((r * r - j * j) as f32).sqrt().floor() as i32;
            self.rect(x - a, y + j, 2 * a + 1, 1, c);
        }
    }
}

pub(super) fn draw(out: &mut [u8], item: Item, x: i32, y: i32, scale: i32, muted: bool) {
    let d = if out.len() >= 1536 * 864 * 4 { 4 } else { 1 };
    let mut p = Plate {
        out,
        x: x * d,
        y: y * d,
        w: 384 * d,
        h: 216 * d,
        size: 7 * scale * d,
        muted,
    };
    match item {
        Item::Blueprint => {
            p.rect(16, 21, 80, 74, 0x151f38);
            p.rect(20, 18, 74, 71, 0x3c7ba9);
            p.rect(24, 22, 65, 58, 0x1d4775);
            p.rect(26, 84, 66, 8, 0x2d5a89);
            p.rect(19, 18, 7, 70, 0x649fc4);
            p.rect(21, 19, 3, 68, 0x8bc1d1);
            p.rect(23, 89, 6, 6, 0x69a0bd);
            p.rect(88, 19, 6, 60, 0x79aacf);
            for j in (28..77).step_by(7) {
                p.line(28, j, 83, j, 0x306692);
            }
            for i in (28..84).step_by(7) {
                p.line(i, 28, i, 76, 0x306692);
            }
            let outline = [
                (34, 59),
                (40, 49),
                (49, 49),
                (49, 42),
                (62, 42),
                (62, 49),
                (79, 49),
                (79, 57),
                (62, 57),
                (62, 61),
                (55, 61),
                (51, 70),
                (44, 70),
                (46, 61),
                (34, 61),
                (34, 59),
            ];
            for pair in outline.windows(2) {
                p.line(pair[0].0, pair[0].1, pair[1].0, pair[1].1, 0xc0e7e8);
            }
            p.line(48, 38, 64, 38, 0xc7ab77);
            p.line(52, 36, 49, 40, 0xc7ab77);
            p.line(66, 36, 63, 40, 0xc7ab77);
            p.line(33, 74, 81, 74, 0x66afcf);
            for tick in (36..81).step_by(5) {
                p.line(tick, 73, tick, 76, 0x89c4d6);
            }
        }
        Item::UpgradeKit => {
            p.rect(15, 35, 82, 57, 0x241d31);
            p.rect(18, 38, 76, 49, 0x7d503a);
            p.rect(20, 40, 72, 17, 0xca8b57);
            p.rect(20, 59, 72, 25, 0x975e45);
            p.rect(34, 25, 44, 12, 0x4c3334);
            p.rect(38, 28, 36, 4, 0xe3aa6a);
            p.rect(22, 42, 68, 2, 0xf5c384);
            p.rect(24, 59, 7, 25, 0x563e3c);
            p.rect(81, 59, 7, 25, 0x563e3c);
            p.rect(50, 45, 12, 19, 0xe8c780);
            p.rect(53, 50, 6, 8, 0x735546);
            p.disc(56, 74, 9, 0x583944);
            p.line(51, 78, 61, 68, 0xffd595);
            p.line(52, 79, 62, 69, 0xffd595);
            p.rect(58, 68, 5, 4, 0xffd595);
            for x in [25, 31, 80, 85] {
                p.rect(x, 80, 2, 2, 0xf8c58a);
            }
        }
        Item::Supplies => {
            p.rect(17, 34, 78, 59, 0x1e2b2c);
            p.rect(21, 38, 70, 50, 0x4a6450);
            p.rect(24, 40, 64, 5, 0xa0ad6b);
            p.rect(24, 47, 64, 33, 0x607a55);
            p.rect(24, 82, 64, 4, 0x9b925e);
            p.rect(27, 36, 7, 54, 0xbf995e);
            p.rect(77, 36, 7, 54, 0xbf995e);
            for x in [29, 79] {
                p.rect(x, 43, 3, 4, 0xead393);
                p.rect(x, 80, 3, 4, 0x3c4639);
            }
            p.rect(40, 52, 32, 25, 0x284c47);
            p.rect(42, 54, 28, 21, 0xc6ceaa);
            p.rect(53, 57, 6, 15, 0x588464);
            p.rect(48, 61, 16, 6, 0x588464);
            p.line(35, 51, 39, 47, 0x87a069);
            p.line(74, 49, 77, 46, 0x87a069);
        }
    }
}
