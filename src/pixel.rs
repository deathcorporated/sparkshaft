#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Art {
    Player,
    Runner,
    Hopper,
    Turret,
    Wasp,
    Shield,
    Boss,
    Pickup,
    Door,
    DoorOpen,
    Spike,
}
pub const FRAMES: usize = 4;
type Rgba = (u32, u32, Vec<u8>);
struct Canvas {
    w: i32,
    h: i32,
    p: Vec<u8>,
}
impl Canvas {
    fn new(w: i32, h: i32) -> Self {
        Self {
            w,
            h,
            p: vec![0; (w * h * 4) as usize],
        }
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        let color = [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255];
        for j in y.max(0)..(y + h).min(self.h) {
            for i in x.max(0)..(x + w).min(self.w) {
                let n = ((j * self.w + i) * 4) as usize;
                self.p[n..n + 4].copy_from_slice(&color);
            }
        }
    }
    fn blend(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32, alpha: u8) {
        self.rect(x, y, w, h, c);
        for j in y.max(0)..(y + h).min(self.h) {
            for i in x.max(0)..(x + w).min(self.w) {
                self.p[((j * self.w + i) * 4 + 3) as usize] = alpha;
            }
        }
    }
    fn rounded(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        self.rect(x + 2, y, w - 4, h, c);
        self.rect(x, y + 2, w, h - 4, c);
    }
    fn finish(self) -> Rgba {
        (self.w as u32, self.h as u32, self.p)
    }
}
const INK: u32 = 0x17142d;
pub fn sprite(kind: Art, frame: usize) -> Rgba {
    let f = frame % FRAMES;
    use Art::*;
    let (w, h) = match kind {
        Player => (18, 22),
        Runner => (20, 15),
        Hopper => (21, 19),
        Turret => (21, 18),
        Wasp => (24, 17),
        Shield => (24, 21),
        Boss => (44, 38),
        Pickup => (12, 12),
        Door | DoorOpen => (24, 32),
        Spike => (16, 8),
    };
    let mut a = Canvas::new(w, h);
    match kind {
        Player => {
            let y = [0, 1, 0, -1][f];
            a.rect(2, 9 + y, 5, 9, INK);
            a.rect(3, 10 + y, 3, 7, 0xae3745);
            for (x, dy) in [(5, [0, 1, 0, -2][f]), (10, [0, -2, 0, 1][f])] {
                a.rect(x, 15 + dy, 4, 6, INK);
                a.rect(x, 16 + dy, 3, 3, 0xb94544);
                a.rect(x + 1, 19 + dy, 5, 3.min(3 - dy), INK);
                a.rect(x + 2, 19 + dy, 3, 1, 0xda743e);
            }
            a.rounded(4, 8 + y, 12, 11, INK);
            a.rect(6, 10 + y, 8, 7, 0xdc494b);
            a.rect(6, 10 + y, 3, 5, 0xff8054);
            a.rect(7, 16 + y, 7, 1, 0x662647);
            a.rect(13, 13 + y, 4, 4, INK);
            a.rect(14, 13 + y, 2, 2, 0xffb76b);
            a.rounded(3, 1 + y, 14, 12, INK);
            a.rect(5, 6 + y, 10, 5, 0x874c4e);
            a.rect(9, 7 + y, 6, 3, 0xffc88a);
            a.rect(12, 7 + y, 2, 2, INK);
            a.rect(5, 3 + y, 10, 4, 0xffc047);
            a.rect(6, 2 + y, 7, 2, 0xffe270);
            a.rect(4, 6 + y, 12, 2, 0xf18a32);
            a.rect(12, 4 + y, 4, 2, 0xffffb3);
            a.rect(6, 7 + y, 2, 3, 0xbd6b40);
            // Square miner's respirator, a cool visor and a trailing red scarf.
            a.rect(8, 7 + y, 8, 4, 0x302744);
            a.rect(10, 7 + y, 5, 2, 0x80e8dc);
            a.rect(13, 7 + y, 2, 1, 0xdcfff2);
            a.rect(12, 10 + y, 3, 1, 0x688393);
            a.rect(2, 11 + y, 6, 2, 0xff694c);
            a.rect(0, 12 + y + (f % 2) as i32, 4, 2, 0xd94554);
            a.rect(7, 13 + y, 2, 2, 0xffdf7c);
            a.rect(7, 13 + y, 1, 1, [0xfff5aa, 0xffd079, 0xffa464, 0xffc079][f]);
            a.rect(6, 2 + y, 3, 1, 0xfff0a2);
        }
        Runner | Hopper | Turret | Wasp | Shield | Boss => {
            let (base, lit, dark, eye) = match kind {
                Runner => (0xf08d4a, 0xffd074, 0xa53b48, 0xfff49e),
                Hopper => (0x61d88d, 0xc0fb98, 0x267d71, 0xffe69b),
                Turret => (0x9993ef, 0xcbc8ff, 0x554988, 0xff959f),
                Wasp => (0x50cde3, 0xb4ffff, 0x316cbd, 0xfff49e),
                Shield => (0xd98bff, 0xffb9e8, 0x7949b0, 0x8cfff8),
                _ => (0xe05291, 0xfeb7cc, 0x8f396f, 0xffef84),
            };
            let y = match kind {
                Runner => [4, 3, 4, 5][f],
                Hopper => [5, 3, 1, 6][f],
                Wasp => [6, 5, 4, 5][f],
                Boss => [6, 5, 4, 5][f],
                _ => 4,
            };
            let bh = match kind {
                Wasp => 9,
                Boss => 24,
                Hopper if f == 3 => 9,
                Hopper => 11,
                _ => h - 7,
            };
            if kind == Wasp {
                let wy = [1, 3, 0, 3][f];
                a.rounded(2, wy, 9, 10, INK);
                a.rect(4, wy + 2, 6, 5, 0x82e0ed);
                a.rounded(13, wy, 9, 10, INK);
                a.rect(15, wy + 2, 5, 5, 0x82e0ed);
                a.rect(1, y + 4, 4, 2, lit);
            } else {
                for (x, j) in [(3, f), (w - 8, (f + 2) % 4)] {
                    let fy = match kind {
                        Runner | Hopper | Boss => [0, 2, 0, 1][j],
                        _ => 0,
                    };
                    a.rect(x, h - 6 - fy, 6, 6, INK);
                    a.rect(x + 1, h - 5 - fy, 4, 3, dark);
                    a.rect(x + 2, h - 4 - fy, 3, 1, lit);
                }
            }
            a.rounded(1, y, w - 2, bh, INK);
            a.rounded(3, y + 1, w - 6, bh - 2, base);
            a.rect(5, y + 2, w - 10, 2, lit);
            a.rect(3, y + bh - 4, w - 6, 2, dark);
            let cx = w / 2;
            a.rounded(cx - 4, y + 4, 9, 6, INK);
            a.rect(cx - 2, y + 5, 5, 2, eye);
            a.rect(cx + 1, y + 5, 2, 1, 0xffffff);
            if kind == Turret {
                a.rect(0, 0, 12, 6, INK);
                a.rect(1, 1, 10, 3, dark);
                a.rect(1, 1, 5, 1, lit);
                a.rect(1, 4, 1, 1, eye);
            }
            if kind == Hopper {
                a.rect(5, y - 2, 2, 4, INK);
                a.rect(5, y - 2, 1, 2, lit);
                a.rect(w - 7, y - 2, 2, 4, INK);
                a.rect(w - 7, y - 2, 1, 2, lit);
            }
            if kind == Shield {
                a.rounded(14, 5, 10, 14, INK);
                a.rounded(15, 6, 8, 12, dark);
                a.rect(17, 7, 4, 7, base);
                a.rect(19, 8, 1, 6, eye);
                a.rect(17, 10, 5, 1, eye);
            }
            if kind == Boss {
                // The Kiln Warden: split furnace shell, exhaust crown and claw feet.
                for (i, x) in [2, 32].into_iter().enumerate() {
                    let bob = [0, 1, 2, 1][(f + i * 2) % FRAMES];
                    a.rounded(x, y + 8, 10, 22, INK);
                    a.rect(x + 2, y + 10, 6, 17, dark);
                    a.rect(x + 2, y + 10, 5, 3, lit);
                    for k in 0..3 {
                        a.rect(x + 1 + k * 3, y + 26 + bob, 2, 5, INK);
                        a.rect(x + 1 + k * 3, y + 26 + bob, 2, 2, base);
                    }
                }
                for (x, height) in [(9, 6), (14, 3), (28, 4), (33, 7)] {
                    a.rect(x, 0, 5, height + 5, INK);
                    a.rect(x + 1, 1, 3, height, dark);
                    a.rect(x + 1, 1, 2, 1, lit);
                }
                a.rounded(10, y + 1, 24, 23, INK);
                a.rect(13, y + 3, 18, 19, dark);
                a.rect(14, y + 4, 16, 3, base);
                a.rect(17, y + 8, 10, 3, INK);
                a.rect(19, y + 8, 6, 1, 0xff886e);
                let heat = [0xf7ac59, 0xffd675, 0xfff1a4, 0xffc267][f];
                for (dy, w) in [(0, 4), (1, 6), (2, 8), (3, 8), (4, 6), (5, 4)] {
                    a.rect(cx - w / 2, y + 13 + dy, w, 1, heat);
                }
                a.rect(cx - 1, y + 15, 2, 2, 0xfff9d8);
                a.rect(cx - 7, y + 21, 14, 1, base);
            }
        }
        Pickup => {
            let w = [8, 6, 4, 6][f];
            let x = (12 - w) / 2;
            a.rounded(x, 1, w, 10, INK);
            a.rect(x, 4, w, 4, INK);
            a.rect(x + 1, 4, w - 2, 4, 0xff923c);
            a.rect(x + 2, 2, w - 4, 7, 0xffce56);
            a.rect(5, 3, 2, 4, 0xffffb0);
        }
        Door | DoorOpen => {
            a.rounded(0, 0, 24, 32, INK);
            a.rounded(2, 2, 20, 30, 0x513356);
            a.rect(4, 3, 16, 2, 0xb97688);
            a.rect(4, 6, 16, 26, 0x281f41);
            for x in [2, 20] {
                a.rect(x, 10, 2, 18, 0x996071);
                a.rect(x, 26, 2, 2, 0xffab7a);
            }
            if kind == Door {
                a.rect(5, 7, 14, 25, 0x754867);
                a.rect(5, 8, 14, 3, 0xa2697e);
                a.rect(11, 11, 2, 21, 0x443053);
                for y in [13, 20, 27] {
                    a.rect(6, y, 4, 2, 0x996071);
                    a.rect(14, y, 4, 2, 0x996071);
                }
                a.rect(9, 14, 6, 5, INK);
                a.rect(11, 15, 2, 3, [0xe87d69, 0xffaa66, 0xffe6a0, 0xffaa66][f]);
                for i in 0..3 {
                    let x = 7 + i * 4;
                    a.rect(
                        x,
                        5,
                        2,
                        1,
                        if i == (f % 3) as i32 {
                            0xffc17f
                        } else {
                            0x95616e
                        },
                    );
                }
            } else {
                a.rect(6, 8, 2, 22, 0x694783);
                a.rect(17, 8, 2, 22, 0x794f8f);
                a.rect(5, 30, 14, 2, 0x53b0ac);
                let shift = f as i32;
                for i in 0..3 {
                    let y = 9 + (i * 7 + 24 - shift * 3) % 21;
                    let light = [0x447256, 0x5ca78d, 0x8befbc][i as usize];
                    a.rect(8 + i, y, 9 - i, 1, light);
                    a.rect(11, y - 1, 3, 1, light);
                }
                let y = 19 - shift * 2;
                a.rect(11, y, 2, 2, 0xb5ffca);
                a.rect(10, y + 1, 4, 1, 0xb5ffca);
            }
            a.rect(9, 3, 6, 2, if kind == Door { 0xffa767 } else { 0x8bffbd });
        }
        Spike => {
            for x in [0, 8] {
                for y in 0..7 {
                    let r = (y + 1) / 2;
                    a.rect(x + 3 - r, y, 2 * r + 2, 1, INK);
                    if y > 1 {
                        a.rect(x + 4 - r, y, 2 * r, 1, 0xb982c1);
                    }
                    if y > 2 {
                        a.rect(x + 4 - r, y, 1, 1, 0xf9d1c5);
                    }
                }
            }
            a.rect(0, 7, 16, 1, 0x632f68);
        }
    }
    a.finish()
}

pub fn tile(sector: usize, edge: bool) -> Rgba {
    let (a, b, c, d, e) = [
        (0x4a284d, 0x743c55, 0xad655d, 0xe68c65, 0xffc777),
        (0x153851, 0x23546b, 0x38877f, 0x61c599, 0xadf2a4),
        (0x25284e, 0x394476, 0x5863a2, 0x7d8bcc, 0xb4dbff),
        (0x421f54, 0x632868, 0x924377, 0xcf6892, 0xffbd9b),
    ][sector % 4];
    let mut p = Canvas::new(16, 16);
    p.rect(0, 0, 16, 16, a);
    for (x, y, w) in [
        (0, 1, 7),
        (8, 1, 8),
        (2, 6, 9),
        (12, 6, 4),
        (0, 11, 5),
        (6, 11, 10),
    ] {
        p.rect(x, y, w, 4, b);
        p.rect(x + 1, y + 1, w - 2, 1, blend_rgb(b, c, 156));
        match sector % 4 {
            0 => p.rect(x + w - 3, y + 2, 2, 1, blend_rgb(b, c, 54)),
            1 => {
                p.rect(x + 2, y + 2, 1, 2, c);
                p.rect(x + 3, y + 3, 2, 1, c);
            }
            2 => {
                p.rect(x + 1, y + 2, 1, 1, d);
                p.rect(x + w - 2, y + 2, 1, 1, d);
            }
            _ => {
                p.rect(x + w - 3, y + 1, 1, 2, c);
                p.rect(x + w - 4, y + 2, 1, 1, c);
            }
        }
    }
    p.rect(1, 8, 2, 1, b);
    p.rect(10, 14, 2, 1, a);
    if edge {
        p.rect(0, 0, 16, 4, c);
        p.rect(0, 0, 16, 2, d);
        p.rect(1, 0, 6, 1, e);
        p.rect(10, 0, 4, 1, e);
        p.rect(3, 3, 2, 2, c);
        p.rect(11, 3, 3, 1, d);
    }
    p.finish()
}

pub fn backdrop(sector: usize) -> Rgba {
    let s = sector % 4;
    let (sky, band, haze, far, near, accent, glint) = [
        (
            0x241d47, 0x422552, 0x643152, 0x572a50, 0x361f43, 0x942f59, 0xfea475,
        ),
        (
            0x121f38, 0x182b48, 0x1d3d50, 0x1d3d55, 0x162b42, 0x2d6872, 0x70b89c,
        ),
        (
            0x151935, 0x21214b, 0x242b56, 0x282e59, 0x191e42, 0x494978, 0x8795c4,
        ),
        (
            0x271638, 0x371945, 0x4a2051, 0x4e2254, 0x311941, 0x833750, 0xe47a88,
        ),
    ][s];
    let mut p = Canvas::new(384, 216);
    p.rect(0, 0, 384, 216, sky);
    for y in (0..216).step_by(2) {
        let c = if y < 104 {
            blend_rgb(sky, band, y * 255 / 104)
        } else {
            blend_rgb(band, haze, (y - 104) * 255 / 112)
        };
        p.rect(0, y, 384, 2, c);
    }
    for i in 0..19 {
        let x = (i * 137 + 15) % 384;
        let y = 28 + (i * 41) % 129;
        p.rect(x, y, 8 + (i * 13) % 49, 1, blend_rgb(sky, band, 145));
    }
    for i in 0..28 {
        let x = (39 + i * 161) % 384;
        let y = 21 + (i * 73) % 103;
        p.rect(x, y, 2, 1, accent);
        if i % 7 == 0 {
            p.rect(x, y, 1, 2, glint);
        }
    }
    match s {
        0 => {
            // A banded copper sun behind furnace chimneys.
            for j in -39_i32..=39 {
                let r = ((39 * 39 - j * j) as f32).sqrt() as i32;
                let c = if j < -7 {
                    0x975468
                } else if j < 17 {
                    0x86445f
                } else {
                    accent
                };
                if j < 12 || j % 6 < 3 {
                    p.rect(265 - r, 81 + j, r * 2 + 1, 1, c);
                }
            }
            for (x, y, w) in [
                (11, 94, 58),
                (79, 122, 42),
                (134, 74, 30),
                (180, 112, 65),
                (242, 131, 28),
                (276, 109, 48),
                (339, 90, 35),
            ] {
                p.rect(x, y, w, 216 - y, far);
                p.rect(x - 3, y, w + 6, 3, accent);
                p.rect(x + 4, y - 15, 7, 17, far);
                p.rect(x + 3, y - 16, 9, 3, far);
                for i in 0..3 {
                    p.rect(x + 7 + i * 8, y + 13, 3, 5, accent);
                }
            }
            for (x, y, w) in [(0, 161, 75), (104, 169, 61), (174, 151, 66), (301, 144, 63)] {
                p.rect(x, y, w, 216 - y, near);
                p.rect(x + 6, y - 7, w - 10, 7, near);
                p.rect(x + 10, y + 13, w - 20, 2, accent);
            }
        }
        1 => {
            for (x, y, w) in [
                (8, 74, 44),
                (72, 109, 34),
                (113, 65, 56),
                (179, 139, 32),
                (225, 76, 45),
                (281, 119, 38),
                (323, 60, 55),
            ] {
                p.rect(x + w / 2 - 3, y + 10, 7, 216 - y, far);
                p.rect(x + 7, y - 4, w - 14, 6, far);
                p.rounded(x, y, w, 13, far);
                p.rect(x + 5, y + 5, w - 10, 2, accent);
                p.rect(x + 12, y + 5, 4, 1, glint);
                p.rect(x + w - 13, y + 8, 4, 1, accent);
            }
            for (x, w) in [(25, 9), (143, 12), (253, 8), (346, 13)] {
                p.rect(x, 0, w, 109, near);
                p.rect(x + w - 2, 0, 2, 87, accent);
                p.rect(x + 1, 108, w - 2, 19, far);
                p.rect(x + w / 2, 135, 2, 7, glint);
                p.rect(x - 10, 157, w + 20, 3, accent);
                p.rect(x - 5, 161, w + 9, 1, glint);
            }
            p.rect(0, 192, 384, 24, near);
            for i in 0..12 {
                p.rect((i * 73) % 372, 186 + (i * 3) % 17, 17, 2, accent);
            }
        }
        2 => {
            for x in [20, 85, 155, 228, 306, 365] {
                p.rect(x, 0, 14, 216, near);
                p.rect(x + 2, 0, 1, 216, accent);
                p.rect(x + 12, 0, 1, 216, far);
                for y in [13, 60, 107, 154, 201] {
                    p.rect(x - 2, y, 18, 3, far);
                }
            }
            for (x, y, w) in [
                (0, 87, 117),
                (118, 136, 135),
                (250, 54, 134),
                (242, 176, 142),
            ] {
                p.rect(x, y, w, 6, far);
                p.rect(x, y, w, 1, accent);
                for i in 0..w / 15 {
                    p.rect(x + i * 15, y + 7, 2, 4, near);
                }
            }
            p.rect(184, 13, 3, 169, near);
            p.rect(203, 13, 3, 169, near);
            for j in 0..11 {
                p.rect(184, 14 + j * 15, 22, 2, far);
            }
            p.rounded(178, 95, 34, 25, far);
            p.rect(182, 97, 26, 2, accent);
            p.rect(186, 102, 7, 7, near);
            p.rect(197, 102, 7, 7, near);
            p.rect(181, 113, 4, 2, glint);
            p.rect(205, 113, 4, 2, glint);
        }
        _ => {
            for (x, y, w) in [
                (0, 63, 38),
                (47, 102, 37),
                (123, 73, 39),
                (218, 89, 43),
                (303, 70, 44),
                (346, 112, 38),
            ] {
                p.rect(x, y, w, 216 - y, far);
                p.rect(x + 4, y - 10, w - 8, 11, far);
                p.rect(x + 8, y + 10, 3, 120, accent);
                p.rect(x + 10, y + 11, 1, 42, glint);
            }
            for j in 0..41 {
                let k = (20_i32 - j).abs();
                let r = 47 - k * 2;
                p.rect(191 - r, 46 + j * 3, 2 * r + 1, 3, far);
                if j % 5 != 0 {
                    p.rect(191 - r + 4, 46 + j * 3, 2 * r - 7, 1, accent);
                    if k < 9 {
                        p.rect(190 - r / 2, 46 + j * 3, r + 2, 1, glint);
                    }
                }
            }
            p.rect(187, 30, 9, 20, near);
            p.rect(187, 167, 9, 49, near);
            for (x, y, w) in [(0, 168, 103), (92, 181, 82), (212, 179, 93), (300, 161, 84)] {
                p.rect(x, y, w, 216 - y, near);
                p.rect(x + 2, y, w - 4, 2, accent);
                p.rect(x + 9, y, w / 3, 1, glint);
            }
        }
    }
    p.finish()
}

fn blend_rgb(a: u32, b: u32, mix: i32) -> u32 {
    [0, 8, 16].into_iter().fold(0, |c, shift| {
        let ai = ((a >> shift) & 255) as i32;
        let bi = ((b >> shift) & 255) as i32;
        c | (((ai * (255 - mix) + bi * mix) / 255) as u32) << shift
    })
}

/// Sparse transparent midground for gentle camera parallax. Draw before gameplay art.
pub fn overlay(sector: usize, phase: usize) -> Rgba {
    let mut p = Canvas::new(384, 216);
    let s = sector % 4;
    let (crane, light) = [
        (0x20172e, 0xe9a07c),
        (0x101f31, 0x73c1a8),
        (0x11182f, 0x8ea7d5),
        (0x25142f, 0xdf86a4),
    ][s];
    // Small structures on different depth planes, leaving the center open for hazards.
    for i in 0..3 {
        let x = [25, 115, 317][i] + (s as i32 * 7);
        let y = [51, 24, 43][i] + (s as i32 * 3);
        p.blend(x, 0, 3, y, crane, 100);
        p.blend(x + 4, 0, 1, y - 4, crane, 88);
        p.blend(x - 5, y - 3, 14, 4, crane, 138);
        p.blend(x - 2, y + 2, 8, 1, light, 70);
    }
    for i in 0..25 {
        let drift = (phase % 1536) as i32;
        let x = (17 + i * 71 + drift / 4) % 384;
        let y = 22 + (i * 61 - drift / (2 + i % 3)).rem_euclid(192);
        let alpha = (22 + (i * 9 + drift) % 33) as u8;
        p.blend(x, y, 1 + i % 3 / 2, 1, light, alpha);
    }
    p.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_portals_and_main_characters_have_unique_frames() {
        for art in [Art::Door, Art::DoorOpen, Art::Boss, Art::Player] {
            let frames: Vec<_> = (0..FRAMES).map(|f| sprite(art, f)).collect();
            for (i, (w, h, rgba)) in frames.iter().enumerate() {
                assert_eq!(rgba.len(), (*w * *h * 4) as usize);
                assert!(rgba.chunks_exact(4).any(|p| p[3] == 0));
                assert!(frames[..i].iter().all(|other| other.2 != *rgba));
            }
        }
    }

    #[test]
    fn room_overlay_is_sparse_and_fully_transparent_between_clusters() {
        for s in 0..4 {
            let (w, h, pixels) = overlay(s, 0);
            let back = backdrop(s);
            assert_eq!((w, h, pixels.len()), (back.0, back.1, back.2.len()));
            assert!(back.2.chunks_exact(4).all(|p| p[3] == 255));
            let ink = pixels.chunks_exact(4).filter(|p| p[3] != 0).count();
            assert!(ink > 0 && ink < (w * h / 60) as usize);
            assert!(pixels.chunks_exact(4).all(|p| p[3] < 160));
            assert_ne!(pixels, overlay(s, 7).2);
            assert_ne!(tile(s, false).2, tile(s, true).2);
        }
    }
}
