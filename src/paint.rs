use crate::{
    font,
    pixel::{self, Art},
};
use sparkshaft::{
    arsenal::WEAPONS,
    campaign::{ROUTE_HINTS, ROUTE_NAMES},
    game::{Game, HP, Mode, Reward},
    level::{Block, EnemyKind, ROOM_COUNT, SECTOR_LEN},
};
const W: i32 = 384;
const H: i32 = 216;
const LIGHT: [u8; 3] = [255, 241, 199];
const DIM: [u8; 3] = [172, 180, 185];
const GOLD: [u8; 3] = [255, 198, 85];
const TEAL: [u8; 3] = [106, 232, 218];
const RED: [u8; 3] = [255, 104, 119];
const TRACK: [u8; 3] = [65, 69, 92];
const INK: [u8; 3] = [18, 19, 32];
const ROUTE_COLORS: [[u8; 3]; 3] = [TEAL, RED, GOLD];

fn route_color(route: usize) -> [u8; 3] {
    ROUTE_COLORS.get(route).copied().unwrap_or(TEAL)
}

fn route_name(route: usize) -> &'static str {
    ROUTE_NAMES.get(route).copied().unwrap_or("МАРШРУТ")
}

type Texture = (u32, u32, Vec<u8>);
pub struct ArtCache {
    stage: [Texture; 4],
    native_stage: [Vec<u8>; 4],
    tile: [[Texture; 2]; 4],
    sprites: Vec<(Art, Vec<Texture>)>,
}
impl ArtCache {
    pub fn new() -> Self {
        let sprites = [
            Art::Player,
            Art::Runner,
            Art::Hopper,
            Art::Turret,
            Art::Wasp,
            Art::Shield,
            Art::Boss,
            Art::Pickup,
            Art::Door,
            Art::DoorOpen,
            Art::Spike,
        ]
        .into_iter()
        .map(|art| {
            (
                art,
                (0..pixel::FRAMES).map(|f| pixel::sprite(art, f)).collect(),
            )
        })
        .collect();
        Self {
            stage: std::array::from_fn(pixel::backdrop),
            native_stage: std::array::from_fn(classic_stage),
            tile: std::array::from_fn(|s| [pixel::tile(s, false), pixel::tile(s, true)]),
            sprites,
        }
    }
    fn art(&self, a: Art, f: usize) -> &Texture {
        &self.sprites.iter().find(|x| x.0 == a).unwrap().1[f % pixel::FRAMES]
    }
}
const N: i32 = crate::hi_canvas::SCALE;
type Native<'a> = crate::hi_canvas::Canvas<'a>;

#[derive(Clone, Copy)]
struct Stratum {
    deep: u32,
    haze: u32,
    wall: u32,
    girder: u32,
    edge: u32,
    metal: u32,
    glow: u32,
}
const STRATA: [Stratum; 4] = [
    Stratum {
        deep: 0x18202d,
        haze: 0x2d3e51,
        wall: 0x303a47,
        girder: 0x5c514c,
        edge: 0x64778a,
        metal: 0xb58357,
        glow: 0xffc88a,
    },
    Stratum {
        deep: 0x1c2231,
        haze: 0x3e4655,
        wall: 0x373f4a,
        girder: 0x695951,
        edge: 0x697786,
        metal: 0x9c806e,
        glow: 0xffb98a,
    },
    Stratum {
        deep: 0x132730,
        haze: 0x294a51,
        wall: 0x31464c,
        girder: 0x4e5e62,
        edge: 0x7d979c,
        metal: 0x80999c,
        glow: 0x9bd5c5,
    },
    Stratum {
        deep: 0x21203b,
        haze: 0x453e5b,
        wall: 0x3a3b52,
        girder: 0x545471,
        edge: 0x7e7793,
        metal: 0xb18070,
        glow: 0xf1ad9c,
    },
];

fn rgb(c: [u8; 3]) -> u32 {
    u32::from(c[0]) << 16 | u32::from(c[1]) << 8 | u32::from(c[2])
}
fn tone(a: u32, b: u32, t: u32, n: u32) -> u32 {
    [0, 8, 16]
        .iter()
        .map(|&s| (((a >> s & 255) * (n - t) + (b >> s & 255) * t) / n) << s)
        .sum()
}
fn speck(a: i32, b: i32, k: usize) -> u32 {
    let t = (a as u32).wrapping_mul(0x9e3779b9)
        ^ (b as u32).rotate_left(16)
        ^ (k as u32).wrapping_mul(0x85ebca6b);
    let z = (t ^ t >> 16).wrapping_mul(0x27d4eb2d);
    z ^ z >> 15
}

fn classic_stage(sector: usize) -> Vec<u8> {
    let mut p = vec![0; crate::hi_canvas::WIDTH * crate::hi_canvas::HEIGHT * 4];
    let mut c = Native::new(&mut p);
    let m = STRATA[sector];
    let (w, h) = (W * N, H * N);
    for y in 0..h {
        let q = if y < 470 { y / 16 } else { (h - y) / 12 };
        c.rect(0, y, w, 1, tone(m.deep, m.haze, q.clamp(0, 29) as u32, 36));
    }
    for i in -1..11 {
        let x = i * 173 + sector as i32 * 31;
        let y = 110 + (speck(i, 16, sector) % 116) as i32;
        c.poly(
            &[
                (x - 96, 0),
                (x + 206, 0),
                (x + 150, y - 29),
                (x + 101, y + 35),
                (x + 52, y + 13),
                (x - 22, y + 65),
            ],
            tone(m.deep, m.haze, 3, 14),
        );
        c.line(x - 22, y + 66, x + 52, y + 13, tone(m.haze, m.wall, 2, 7));
        c.line(x + 52, y + 13, x + 104, y + 37, tone(m.haze, m.wall, 2, 7));
    }
    for i in 0..10 {
        let x = 35 + (i * 163 + sector as i32 * 43) % w;
        let y = 280 + (speck(i, 5, sector) % 75) as i32;
        let shadow = tone(m.wall, m.deep, 1, 3);
        match sector {
            0 => {
                c.ellipse(x, y + 143, 56, 143, shadow);
                c.rect(x - 53, y + 68, 106, 178, shadow);
                c.ellipse(x, y + 69, 51, 25, tone(m.wall, m.deep, 1, 6));
                for z in [38, 139, 220] {
                    c.rect(x - 53, y + z, 106, 7, tone(m.girder, m.deep, 2, 3));
                    c.rect(x - 50, y + z, 98, 1, m.wall);
                }
                c.ellipse(x, y + 112, 15, 16, m.deep);
                for (u, v) in [(0, -11), (10, 6), (-10, 6)] {
                    c.line(x, y + 112, x + u, y + 112 + v, m.girder);
                }
            }
            1 => {
                c.poly(
                    &[
                        (x - 63, y),
                        (x + 59, y),
                        (x + 52, y + 197),
                        (x + 8, y + 244),
                        (x - 18, y + 244),
                        (x - 55, y + 199),
                    ],
                    shadow,
                );
                c.line(x - 56, y + 8, x - 47, y + 193, m.wall);
                c.line(x - 47, y + 193, x - 16, y + 237, m.wall);
                c.rect(x - 64, y, 124, 5, m.girder);
                for q in (0..190).step_by(12) {
                    c.rect(x + 69, y + q, 4, 8, m.girder);
                    c.rect(x + 70, y + q + 5, 3, 4, m.wall);
                }
            }
            2 => {
                for j in -2..=2 {
                    let u = x + j * 18;
                    let cap = y + 61 + (speck(i, j, sector) % 107) as i32;
                    c.poly(
                        &[
                            (u - 18, y + 256),
                            (u - 10, cap + 37),
                            (u + 3, cap),
                            (u + 14, cap + 39),
                            (u + 20, y + 256),
                        ],
                        shadow,
                    );
                    c.line(u - 9, cap + 38, u + 3, cap, m.wall);
                    c.line(u + 3, cap, u + 14, cap + 38, tone(m.edge, m.deep, 2, 3));
                    c.line(u + 3, cap, u + 2, y + 250, tone(m.edge, m.deep, 3, 4));
                }
            }
            _ => {
                c.ellipse(x, y + 130, 62, 99, shadow);
                c.ellipse(x, y + 121, 47, 83, m.deep);
                c.ellipse(x, y + 122, 38, 77, m.wall);
                for q in (0..144).step_by(14) {
                    c.rect(x - 31, y + 48 + q, 62, 4, m.girder);
                    c.rect(x - 31, y + 48 + q, 62, 1, m.edge);
                }
                c.ellipse(x, y + 123, 9, 13, m.metal);
                c.rect(x - 3, y + 93, 6, 59, m.deep);
            }
        }
        c.ellipse(x + 51, y - 10, 28, 12, tone(m.glow, m.haze, 9, 10));
        c.rect(x + 44, y - 12, 13, 3, tone(m.glow, m.haze, 2, 3));
    }
    for y in [187, 664] {
        c.rect(0, y, w, 9, m.deep);
        c.rect(0, y + 1, w, 1, m.girder);
        for x in (0..w).step_by(37) {
            c.line(x, y + 7, x + 21, y + 2, m.wall);
            c.pixel(x, y + 2, m.girder);
        }
    }
    for i in 0..230_i32 {
        let a = speck(i, 1, sector);
        let x = (a % w as u32) as i32;
        let y = 203 + ((a >> 13) % 575) as i32;
        c.rect(x, y, 1 + (a & 3) as i32, 1, tone(m.wall, m.edge, 1, 5));
    }
    p
}
fn block_px(b: &Block) -> (i32, i32, i32, i32) {
    (
        b.x as i32 * N,
        (H - (b.y + b.h) as i32) * N,
        b.w as i32 * N,
        b.h as i32 * N,
    )
}

fn native_platform(out: &mut [u8], b: &Block, sector: usize) {
    let (x, y, w, h) = block_px(b);
    let m = STRATA[sector];
    let mut c = Native::new(out);
    c.rect(x, y, w, h, m.deep);
    c.rect(x + 2, y + 2, w - 4, h - 4, m.wall);
    c.rect(x + 3, y + 3, w - 6, 5, m.girder);
    c.rect(x + 3, y + 2, w - 6, 2, m.metal);
    c.rect(x + 3, y + 8, w - 6, 1, m.edge);
    c.rect(x + 3, y + h - 5, w - 6, 2, m.deep);
    for i in (0..w).step_by(48) {
        let a = (w - i).min(48);
        if a < 9 {
            break;
        }
        c.rect(
            x + i + 2,
            y + 9,
            a - 3,
            h - 14,
            tone(m.wall, m.girder, (i / 48 % 4) as u32, 8),
        );
        c.rect(x + i + 3, y + 9, 1, h - 14, m.edge);
        c.rect(x + i + a - 2, y + 9, 1, h - 14, m.deep);
        c.rect(x + i + 6, y + 12, 3, 3, m.deep);
        c.pixel(x + i + 7, y + 12, m.metal);
        for j in 0..4 {
            if h < 21 {
                break;
            }
            let r = speck(x + i + j, y, sector);
            c.rect(
                x + i + 4 + (r % (a - 8) as u32) as i32,
                y + 16 + (r % (h - 20) as u32) as i32,
                1 + (r & 3) as i32,
                1,
                m.girder,
            );
        }
    }
}

fn native_spikes(out: &mut [u8], b: &Block, sector: usize) {
    let (x, y, w, h) = block_px(b);
    let m = STRATA[sector];
    let mut c = Native::new(out);
    for i in (0..w).step_by(29) {
        let a = (w - i).min(29);
        if a < 5 {
            break;
        }
        let z = x + i;
        c.poly(
            &[(z, y + h - 2), (z + a / 2, y), (z + a - 1, y + h - 2)],
            m.deep,
        );
        c.poly(
            &[
                (z + 2, y + h - 3),
                (z + a / 2, y + 3),
                (z + a - 2, y + h - 3),
            ],
            m.metal,
        );
        c.line(z + a / 2, y + 3, z + a / 2 + 2, y + h - 3, m.glow);
    }
    c.rect(x, y + h - 3, w, 3, m.girder);
}

fn native_gate(out: &mut [u8], x: i32, y: i32, open: bool, sector: usize, tick: usize) {
    let m = STRATA[sector];
    let mut c = Native::new(out);
    let (x, y) = (x * N, y * N);
    c.rect(x - 43, y - 3, 86, 5, m.deep);
    c.poly(
        &[
            (x - 42, y),
            (x - 42, y - 82),
            (x - 29, y - 99),
            (x + 29, y - 99),
            (x + 42, y - 82),
            (x + 42, y),
        ],
        m.girder,
    );
    c.poly(
        &[
            (x - 34, y - 5),
            (x - 34, y - 78),
            (x - 24, y - 88),
            (x + 24, y - 88),
            (x + 34, y - 78),
            (x + 34, y - 5),
        ],
        m.deep,
    );
    c.rect(x - 25, y - 98, 50, 3, m.metal);
    c.rect(x - 23, y - 94, 46, 2, m.edge);
    for a in [-41, 36] {
        for j in [17, 39, 69] {
            c.rect(x + a, y - j, 5, 5, m.deep);
            c.rect(x + a + 1, y - j, 2, 2, m.metal);
        }
    }
    if open {
        c.ellipse(x, y - 11, 28, 4, m.haze);
        for i in 0..5 {
            c.rect(
                x - 25 + i as i32 * 12,
                y - 11 - ((tick + i * 23) % 74) as i32,
                2,
                3,
                m.glow,
            );
        }
    } else {
        for i in 0..9 {
            c.rect(x - 30, y - 81 + i * 8, 60, 6, m.wall);
            c.rect(x - 30, y - 81 + i * 8, 60, 1, m.edge);
        }
        c.rect(x - 5, y - 49, 10, 9, m.metal);
        c.rect(x - 2, y - 46, 4, 5, m.deep);
    }
    c.rect(x - 40, y - 3, 80, 2, m.metal);
}

fn native_drop(out: &mut [u8], x: i32, y: i32, tick: usize) {
    let mut c = Native::new(out);
    let (x, y) = (x * N, y * N - 11 - (tick % 3) as i32);
    c.poly(
        &[
            (x - 2, y - 11),
            (x + 7, y - 8),
            (x + 11, y + 2),
            (x + 2, y + 13),
            (x - 9, y + 8),
            (x - 11, y - 1),
        ],
        0x1e2f42,
    );
    c.poly(
        &[
            (x - 2, y - 9),
            (x + 6, y - 6),
            (x + 9, y + 2),
            (x + 1, y + 11),
            (x - 7, y + 7),
            (x - 9, y - 1),
        ],
        0x85d3bd,
    );
    c.line(x - 2, y - 8, x, y + 10, 0x4d8c8f);
    c.line(x - 1, y - 6, x + 6, y + 1, 0xc0f3db);
}

struct Canvas<'a>(&'a mut [u8]);
impl Canvas<'_> {
    fn p(&mut self, x: i32, y: i32, c: [u8; 3]) {
        self.rect(x, y, 1, 1, c);
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: [u8; 3]) {
        font::rect(self.0, x, y, w, h, rgb(c));
    }
    fn shade(&mut self, f: f32) {
        for p in self.0.chunks_exact_mut(4) {
            for i in 0..3 {
                p[i] = (p[i] as f32 * f) as u8;
            }
        }
    }
    fn tex(&mut self, t: &Texture, x: i32, y: i32, flip: bool, flash: bool, clip: (i32, i32)) {
        let (w, h, src) = t;
        for v in 0..(*h as i32).min(clip.1) {
            if !(0..H).contains(&(y + v)) {
                continue;
            }
            for u in 0..(*w as i32).min(clip.0) {
                if !(0..W).contains(&(x + u)) {
                    continue;
                }
                let u0 = if flip { *w as i32 - 1 - u } else { u };
                let a = ((v * *w as i32 + u0) * 4) as usize;
                let alpha = src[a + 3];
                if alpha == 0 {
                    continue;
                }
                if flash {
                    self.p(x + u, y + v, [255, 246, 196])
                } else {
                    if alpha == 255 {
                        self.p(x + u, y + v, [src[a], src[a + 1], src[a + 2]]);
                    } else {
                        let at = (((y + v) * W + x + u) * 4) as usize;
                        for i in 0..3 {
                            let blend = |fg, bg| {
                                let t = alpha as u16;
                                ((fg as u16 * t + bg as u16 * (255 - t)) / 255) as u8
                            };
                            self.0[at + i] = blend(src[a + i], self.0[at + i]);
                        }
                    }
                }
            }
        }
    }
    fn object(&mut self, t: &Texture, x: f32, y: f32, flip: bool, flash: bool) {
        self.tex(
            t,
            x.round() as i32 - t.0 as i32 / 2,
            (H as f32 - y).round() as i32 - t.1 as i32,
            flip,
            flash,
            (999, 999),
        );
    }
    fn line(&mut self, x: i32, y: i32, x1: i32, y1: i32, col: [u8; 3]) {
        let dx = x1 - x;
        let dy = y1 - y;
        let n = dx.abs().max(dy.abs()).max(1);
        for i in 0..=n {
            self.p(x + dx * i / n, y + dy * i / n, col);
        }
    }
    fn text(&mut self, s: &str, x: i32, y: i32, scale: i32, c: [u8; 3]) {
        font::label(self.0, s, x, y, scale, rgb(c));
    }
    fn center(&mut self, s: &str, y: i32, scale: i32, c: [u8; 3]) {
        self.text(
            s,
            ((W - s.chars().count() as i32 * 6 * scale) / 2).max(0),
            y,
            scale,
            c,
        );
    }
    fn fit(&mut self, s: &str, x: i32, y: i32, width: i32, c: [u8; 3]) {
        let n = (width / 6).max(0) as usize;
        if s.chars().count() > n && n >= 3 {
            let short: String = s.chars().take(n - 3).collect();
            self.text(&format!("{short}..."), x, y, 1, c);
        } else {
            self.text(s, x, y, 1, c);
        }
    }
    fn wrap(&mut self, s: &str, x: i32, y: i32, width: usize, c: [u8; 3]) {
        let mut buf = String::new();
        let mut j = 0;
        for word in s.split_whitespace() {
            if !buf.is_empty() && buf.chars().count() + 1 + word.chars().count() > width {
                self.text(&buf, x, y + j * 10, 1, c);
                buf.clear();
                j += 1;
            }
            if !buf.is_empty() {
                buf.push(' ');
            }
            buf.push_str(word);
        }
        if !buf.is_empty() {
            self.text(&buf, x, y + j * 10, 1, c);
        }
    }
    fn panel(&mut self, x: i32, y: i32, w: i32, h: i32, c: [u8; 3]) {
        self.rect(x + 3, y + 3, w, h, [14, 15, 26]);
        self.rect(x, y, w, h, [34, 29, 48]);
        self.rect(x + 2, y + 2, w - 4, h - 4, [26, 26, 41]);
        for i in [0, w - 4] {
            self.rect(x + i, y, 4, 2, c);
            self.rect(x + i, y + h - 2, 4, 2, c);
        }
        self.rect(x + 4, y, w - 8, 1, [105, 83, 74]);
        self.rect(x + 4, y + h - 1, w - 8, 1, [105, 83, 74]);
        if crate::hi_canvas::is_native(self.0) {
            crate::font::seam(self.0, x, y, w, h, rgb(c), 0x554650);
            for (u, v) in [
                (x + 3, y + 3),
                (x + w - 4, y + 3),
                (x + 3, y + h - 4),
                (x + w - 4, y + h - 4),
            ] {
                crate::font::bolt(self.0, u, v);
            }
        }
    }
    fn platform(&mut self, b: &Block, tiles: &[Texture; 2]) {
        let x = b.x as i32;
        let y = H - (b.y + b.h) as i32;
        let w = b.w as i32;
        let h = b.h as i32;
        let tw = tiles[0].0 as i32;
        let th = tiles[0].1 as i32;
        for row in (0..h).step_by(th as usize) {
            for col in (0..w).step_by(tw as usize) {
                self.tex(
                    &tiles[if row == 0 { 1 } else { 0 }],
                    x + col,
                    y + row,
                    false,
                    false,
                    (w - col, h - row),
                );
            }
        }
    }
}
pub fn draw(pixels: &mut [u8], g: &Game, art: &ArtCache) {
    let s = g.room.sector.min(3);
    let native = crate::hi_canvas::is_native(pixels);
    pixels.copy_from_slice(if native {
        &art.native_stage[s]
    } else {
        &art.stage[s].2
    });
    let mut c = Canvas(pixels);
    if native {
        let phase = (g.total * 21.) as i32;
        let mut raster = Native::new(c.0);
        for i in 0..41 {
            let t = speck(i, s as i32, 172);
            let x = (t as i32)
                .wrapping_add(phase.wrapping_mul(1 + (t & 3) as i32))
                .rem_euclid(W * N);
            let y = 208 + (((t >> 12) as i32) - phase).rem_euclid(616);
            let color = tone(STRATA[s].wall, STRATA[s].glow, 1 + (t & 1), 12);
            raster.rect(x, y, 2 + (t & 1) as i32, 1, color);
        }
    } else {
        c.tex(
            &pixel::overlay(s, (g.total * 8.) as usize % 8),
            0,
            0,
            false,
            false,
            (W, H),
        );
    }
    for b in &g.room.platforms {
        if native {
            native_platform(c.0, b, s);
        } else {
            c.platform(b, &art.tile[s]);
        }
    }
    for b in &g.room.hazards {
        if native {
            native_spikes(c.0, b, s);
        } else {
            let t = art.art(Art::Spike, 0);
            let x = b.x as i32;
            let w = b.w as i32;
            let y = H - (b.y + b.h) as i32;
            for u in (0..w).step_by(t.0 as usize) {
                c.tex(t, x + u, y, false, false, (w - u, 20));
            }
        }
    }
    let anim = (g.clock * 11.) as usize;
    let (ex, ey) = g.room.exit;
    if native {
        native_gate(
            c.0,
            ex.round() as i32,
            H - ey.round() as i32,
            g.gate,
            s,
            anim,
        );
    } else {
        c.object(
            art.art(if g.gate { Art::DoorOpen } else { Art::Door }, anim),
            ex,
            ey,
            false,
            false,
        );
    }
    if g.mode == Mode::Play {
        door_tag(&mut c, g, ex, ey);
    }
    for e in g.enemies.iter().filter(|e| e.alive) {
        let t = match e.kind {
            EnemyKind::Runner => Art::Runner,
            EnemyKind::Hopper => Art::Hopper,
            EnemyKind::Turret => Art::Turret,
            EnemyKind::Wasp => Art::Wasp,
            EnemyKind::Shield => Art::Shield,
            EnemyKind::Boss => Art::Boss,
        };
        let eframe = if e.tell > 0.62 { 2 + (anim % 2) } else { anim };
        if native {
            let kind = match e.kind {
                EnemyKind::Runner => 0,
                EnemyKind::Hopper => 2,
                EnemyKind::Turret => 1,
                EnemyKind::Wasp => 5,
                EnemyKind::Shield => 3,
                EnemyKind::Boss => 4,
            };
            let y = H - e.y.round() as i32 - (e.height() * 0.49).round() as i32;
            crate::bestiary_paint::draw(
                c.0,
                kind,
                e.x.round() as i32,
                y,
                eframe as u32 * 7,
                e.hp * 2 <= e.max_hp,
                (e.tell * 15.) as u16,
                0,
                e.flash > 0.06,
            );
        } else {
            c.object(art.art(t, eframe), e.x, e.y, e.face < 0., e.flash > 0.06);
        }
        if e.tell > 0. && e.tell < 1. {
            let atx = e.x.round() as i32;
            let aty = H - (e.y + e.height() + 6.) as i32;
            c.rect(atx - 6, aty, 12, 2, [54, 25, 39]);
            c.rect(atx - 6, aty, (e.tell * 12.) as i32, 2, [255, 102, 120]);
        }
        if e.kind == EnemyKind::Boss {
            c.rect(112, 34, 160, 4, [53, 30, 45]);
            c.rect(
                112,
                34,
                (160. * e.hp.max(0) as f32 / e.max_hp as f32) as i32,
                4,
                [255, 103, 116],
            );
            c.center("СТРАЖ ШАХТЫ", 40, 1, LIGHT);
        }
    }
    for p in &g.drops {
        if native {
            native_drop(c.0, p.x.round() as i32, H - p.y.round() as i32, anim);
        } else {
            c.object(art.art(Art::Pickup, anim), p.x, p.y, false, false);
        }
    }
    for b in &g.bullets {
        let r = b.v.radius.ceil() as i32;
        let x = b.x.round() as i32;
        let y = H - b.y.round() as i32;
        let col = if b.hostile {
            [255, 75, 137]
        } else {
            WEAPONS[b.weapon].color
        };
        if native {
            let nx = x * N;
            let ny = y * N;
            let mut canvas = Native::new(c.0);
            if !b.v.mine {
                let (u, v) = (
                    (b.trail.0 * N as f32).round() as i32,
                    (H as f32 * N as f32 - b.trail.1 * N as f32).round() as i32,
                );
                canvas.line(u, v, nx, ny, rgb(col));
                canvas.line(u, v + 1, nx, ny + 1, rgb(col));
            }
            canvas.ellipse(nx, ny, (r * N).max(3), (r * N * 3 / 4).max(2), rgb(col));
            canvas.ellipse(
                nx - 1,
                ny - 1,
                (r * N / 2).max(2),
                (r * N / 3).max(2),
                if b.hostile { 0xffe0ea } else { 0xfffed6 },
            );
        } else {
            if !b.v.mine {
                c.line(
                    b.trail.0.round() as i32,
                    H - b.trail.1.round() as i32,
                    x,
                    y,
                    col,
                );
            }
            c.rect(x - r, y - 1, r * 2 + 1, 3, col);
            c.rect(x - 1, y - r, 3, r * 2 + 1, col);
            c.rect(
                x - 1,
                y - 1,
                2,
                2,
                if b.hostile {
                    [255, 224, 234]
                } else {
                    [255, 254, 214]
                },
            );
        }
    }
    for p in &g.sparks {
        if p.life > 0.05 {
            c.rect(
                p.x as i32,
                H - p.y as i32,
                p.size as i32,
                p.size as i32,
                p.color,
            );
        }
    }
    if g.p.inv <= 0. || (g.clock * 22.) as usize % 2 == 0 || g.mode == Mode::Title {
        let p = &g.p;
        if p.dash > 0. {
            for i in 1..5 {
                c.rect(
                    (p.x - p.face * (i * 6) as f32) as i32,
                    H - p.y as i32 - 9,
                    7 - i,
                    2,
                    TEAL,
                );
            }
        }
        let f = if !p.ground {
            2
        } else if p.vx.abs() > 10. {
            anim
        } else {
            0
        };
        if native {
            crate::hi_actors::hero(
                c.0,
                p.x.round() as i32,
                H - p.y.round() as i32 - 7,
                (p.face, 0.),
                f as u32 * 3,
                p.dash > 0.,
                p.inv > 0.,
                false,
            );
        } else {
            c.object(art.art(Art::Player, f), p.x, p.y, p.face < 0., false);
        }
        let x = p.x.round() as i32;
        let y = H - p.y.round() as i32 - 10;
        let dir = p.face as i32;
        let muzzle = [10, 10, 13, 9, 12, 8, 11, 12, 14, 8, 13, 11][g.weapon % 12];
        let tint = WEAPONS[g.weapon].color;
        if native {
            crate::gun_texture::draw(
                c.0,
                g.weapon,
                (x as f32 + p.face * 9., y as f32),
                (p.face, 0.),
                0.48,
                anim as u32,
                0,
            );
        } else {
            // Deep outline and an unequal front/back silhouette imply a held tool,
            // not an abstract muzzle particle. Direction follows the player sprite.
            for u in 3..muzzle {
                c.rect(x + u * dir, y - 2, 1, 5, [26, 22, 32]);
                c.p(x + u * dir, y - 1, tint);
                if u < 8 || matches!(g.weapon, 1 | 4 | 5) {
                    c.p(x + u * dir, y, tint);
                }
            }
            c.p(x + 4 * dir, y + 3, [167, 114, 64]);
        }
        if p.guard {
            c.line(
                p.x as i32 - 8,
                H - p.y as i32 - 18,
                p.x as i32 + 8,
                H - p.y as i32 - 18,
                TEAL,
            );
        }
    }
    if g.mode != Mode::Title {
        hud(&mut c, g);
    }
    match g.mode {
        Mode::Title => {
            c.shade(0.71);
            title(&mut c, g)
        }
        Mode::Play => {}
        Mode::Reward => {
            c.shade(0.60);
            reward(&mut c, g)
        }
        Mode::Fork => {
            c.shade(0.44);
            fork(&mut c, g, art);
        }
        Mode::Transit => transit(&mut c, g, art),
        Mode::Armory => {
            c.shade(0.47);
            armory(&mut c, g);
        }
        Mode::Pause | Mode::Lost | Mode::Won => {
            c.shade(0.57);
            c.panel(58, 53, 268, 114, GOLD);
            let (head, a, b) = match g.mode {
                Mode::Pause => ("ПАУЗА", "ПРОДОЛЖИТЬ", "В ГЛАВНОЕ МЕНЮ"),
                Mode::Lost => ("КОРПУС РАЗБИТ", "ПОВТОР КОМНАТЫ", "В ГЛАВНОЕ МЕНЮ"),
                _ => ("ШАХТА ПРОЙДЕНА", "В ГЛАВНОЕ МЕНЮ", ""),
            };
            c.center(head, 65, 2, LIGHT);
            c.text(a, 91, 99, 1, if g.cursor == 0 { GOLD } else { LIGHT });
            if !b.is_empty() {
                c.text(b, 91, 119, 1, if g.cursor == 1 { GOLD } else { LIGHT });
            }
            c.text(">", 76, 99 + 20 * g.cursor as i32, 1, GOLD);
            if g.mode == Mode::Pause {
                c.center("Q/E ОРУЖИЕ  /  ↑ У ВОРОТ  /  M ЗВУК", 145, 1, TEAL);
            }
            if g.mode == Mode::Won {
                c.center(
                    &format!("КРУПИЦЫ: {}   ПОПЫТКИ: {}", g.scrap, g.deaths + 1),
                    143,
                    1,
                    TEAL,
                );
            }
        }
    }
}
fn diamond(c: &mut Canvas, x: i32, y: i32, col: [u8; 3]) {
    c.rect(x + 2, y, 1, 5, col);
    c.rect(x + 1, y + 1, 3, 3, col);
    c.rect(x, y + 2, 5, 1, col);
}

fn door_tag(c: &mut Canvas, g: &Game, x: f32, y: f32) {
    let (label, col) = if g.gate {
        if g.ix + 1 == ROOM_COUNT {
            ("↑ ФИНИШ", GOLD)
        } else if (g.ix + 1).is_multiple_of(SECTOR_LEN) {
            ("↑ СЕКТОР", TEAL)
        } else if (g.ix + 2).is_multiple_of(SECTOR_LEN) {
            ("↑ К СТРАЖУ", RED)
        } else {
            ("↑ РАЗВИЛКА", TEAL)
        }
    } else if g.ix + 1 >= ROOM_COUNT || (g.ix + 1).is_multiple_of(SECTOR_LEN) {
        ("! СТРАЖ", RED)
    } else {
        match g.route {
            1 => ("! ОПАСНО", RED),
            2 => ("+ ТАЙНИК", GOLD),
            _ => ("ЗАПЕРТО", DIM),
        }
    };
    let w = label.chars().count() as i32 * 6 + 8;
    let x = (x.round() as i32 - w / 2).clamp(2, W - w - 3);
    let y = (H - y.round() as i32 - 40).max(44);
    c.rect(x, y, w, 12, INK);
    c.rect(x, y + 11, w, 1, col);
    c.text(label, x + 4, y + 2, 1, col);
}

fn hud(c: &mut Canvas, g: &Game) {
    c.rect(0, 0, W, 31, INK);
    c.rect(0, 30, W, 1, TRACK);
    for x in [88, 265] {
        c.rect(x, 4, 1, 22, TRACK);
    }
    c.text("КОРПУС", 8, 5, 1, DIM);
    let segments = (76 / HP.max(1)).clamp(3, 11);
    for i in 0..HP {
        let x = 8 + i * segments;
        let filled = i < g.p.hp;
        c.rect(x, 17, segments - 2, 7, if filled { RED } else { TRACK });
        if filled {
            c.rect(x + 1, 18, segments - 4, 1, [255, 165, 148]);
        }
    }
    let sector = ["ЛИТЕЙНАЯ", "ШТОЛЬНИ", "СИНЯЯ ШАХТА", "ЯДРО"][g.room.sector.min(3)];
    let at = g.ix % SECTOR_LEN;
    c.fit(
        &format!("{sector} {:02}/{:02}", at + 1, SECTOR_LEN),
        97,
        5,
        164,
        LIGHT,
    );
    c.rect(99, 20, (SECTOR_LEN as i32 - 1) * 8 + 1, 1, TRACK);
    let tint = route_color(g.route);
    for i in 0..SECTOR_LEN {
        let x = 97 + i as i32 * 8;
        diamond(
            c,
            x,
            18,
            if i < at {
                TEAL
            } else if i == at {
                tint
            } else {
                TRACK
            },
        );
        if i == at {
            c.p(x + 2, 20, LIGHT);
        }
    }
    c.text(
        &format!(
            "{}/{} X{}",
            g.wave + 1,
            if g.route == 1 { 2 } else { 1 },
            g.alive()
        ),
        205,
        17,
        1,
        tint,
    );

    let w = &WEAPONS[g.weapon];
    c.fit(w.name, 274, 5, 100, w.color);
    for i in 0..2 {
        let x = 275 + i as i32 * 10;
        c.rect(x, 17, 8, 7, TRACK);
        c.rect(x + 1, 18, 6, 5, INK);
        if g.mods[g.weapon][i].is_some() {
            diamond(c, x + 2, 18, w.color);
        }
    }
    diamond(c, 300, 18, GOLD);
    c.text(&format!("{}", g.relics.count_ones()), 308, 17, 1, LIGHT);
    if g.muted {
        c.text("M0", 364, 17, 1, DIM);
    }

    if g.mode == Mode::Play {
        if g.wave_pause > 0. {
            c.panel(105, 47, 174, 33, RED);
            c.center("ПОДКРЕПЛЕНИЕ", 59, 1, RED);
        } else if g.notice.1 > 0. {
            c.panel(103, 47, 178, 35, TEAL);
            c.center("НОВЫЙ ИНСТРУМЕНТ", 53, 1, TEAL);
            c.center(g.notice.0, 67, 1, LIGHT);
        }
        if g.ix == 0 {
            c.rect(0, 205, W, 11, INK);
            c.center(
                "←→ ХОД  SPACE ПРЫЖОК  J ОГОНЬ  SHIFT РЫВОК  ↑↓ ПРИЦЕЛ",
                207,
                1,
                LIGHT,
            );
        }
    }
}
fn title(c: &mut Canvas, g: &Game) {
    c.panel(42, 19, 300, 177, GOLD);
    c.center("ИСКРОШАХТА", 31, 3, GOLD);
    c.center("АРКАДА СМЕННОГО МАСТЕРА", 60, 1, TEAL);
    c.center(
        &format!(
            "4 СЕКТОРА / {ROOM_COUNT} КОМНАТ / {} ИНСТРУМЕНТОВ",
            WEAPONS.len()
        ),
        77,
        1,
        DIM,
    );
    for (i, label) in ["НОВАЯ СМЕНА", "С ЧЕКПОЙНТА", "МАСТЕРСКАЯ"]
        .into_iter()
        .enumerate()
    {
        let y = 93 + 23 * i as i32;
        let active = i == g.cursor;
        let enabled = i != 1 || g.saved;
        if active {
            c.rect(73, y, 238, 20, [48, 47, 65]);
            c.rect(73, y, 2, 20, GOLD);
        }
        let col = if !enabled {
            DIM
        } else if active {
            GOLD
        } else {
            LIGHT
        };
        c.text(label, 111, y + 3, 2, col);
        if active {
            c.text(">", 90, y + 6, 1, GOLD);
        }
    }
    c.center(&format!("ЯДЕР В БАНКЕ: {}", g.bank), 166, 1, GOLD);
    c.center("↑↓ ВЫБОР / ENTER ПРИНЯТЬ / M ЗВУК", 182, 1, TEAL);
}

fn armory(c: &mut Canvas, g: &Game) {
    c.panel(29, 37, 326, 163, GOLD);
    c.text("МАСТЕРСКАЯ", 42, 46, 2, GOLD);
    c.fit(&format!("ЯДРА: {}", g.bank), 218, 51, 120, TEAL);
    let list = g.armory();
    let first = g.cursor.saturating_sub(1).min(list.len().saturating_sub(3));
    for (i, &(name, desc, cost, owned)) in list.iter().enumerate().skip(first).take(3) {
        let y = 66 + 37 * (i - first) as i32;
        let equipped = i == g.starter;
        let focused = i == g.cursor;
        let col = if equipped {
            TEAL
        } else if owned || g.bank >= cost {
            GOLD
        } else {
            DIM
        };
        option(c, y, i, focused, col);
        c.fit(name, 78, y + 5, 169, if focused { col } else { LIGHT });
        let status = if equipped {
            "ВЫБРАНО".to_owned()
        } else if owned {
            "ОТКРЫТО".to_owned()
        } else {
            format!("ЯДЕР: {cost}")
        };
        c.fit(&status, 251, y + 5, 87, col);
        c.wrap(desc, 78, y + 15, 43, DIM);
    }
    c.center(
        "↑↓ ВЫБОР / ENTER ОТКРЫТЬ ИЛИ НАДЕТЬ / ESC НАЗАД",
        185,
        1,
        TEAL,
    );
}
fn option(c: &mut Canvas, y: i32, i: usize, focused: bool, accent: [u8; 3]) {
    c.rect(
        40,
        y,
        304,
        34,
        if focused { [48, 47, 65] } else { [31, 32, 49] },
    );
    c.rect(40, y, 2, 34, if focused { accent } else { TRACK });
    c.rect(46, y + 5, 15, 14, INK);
    c.text(&(i + 1).to_string(), 51, y + 8, 1, accent);
    if focused {
        c.text(">", 66, y + 8, 1, accent);
        c.rect(42, y + 33, 302, 1, accent);
    }
}
fn reward(c: &mut Canvas, g: &Game) {
    c.panel(29, 37, 326, 163, TEAL);
    c.text("ВЕРСТАК", 42, 46, 2, GOLD);
    c.text("ВЫБЕРИ УЛУЧШЕНИЕ", 224, 51, 1, TEAL);
    for (i, r) in g.reward.iter().take(3).enumerate() {
        let y = 66 + 37 * i as i32;
        let focused = g.cursor == i;
        let (tag, col) = match r {
            Reward::Chip { .. } => (r.weapon().unwrap_or("МОДУЛЬ"), TEAL),
            Reward::Core(_) => ("МОДУЛЬ", TEAL),
            Reward::Relic(_) => ("РЕЛИКВИЯ", GOLD),
            Reward::Repair => ("КОРПУС", RED),
        };
        option(c, y, i, focused, col);
        let (name, desc) = r.lines();
        c.fit(name, 78, y + 5, 164, if focused { col } else { LIGHT });
        c.fit(tag, 247, y + 5, 90, col);
        c.wrap(desc, 78, y + 15, 43, DIM);
    }
    c.center("↑↓ ВЫБОР / ENTER ПРИНЯТЬ / 1-3 СРАЗУ", 185, 1, TEAL);
}

fn fork(c: &mut Canvas, g: &Game, art: &ArtCache) {
    c.panel(29, 37, 326, 163, TEAL);
    c.text("РАЗВИЛКА", 42, 46, 2, GOLD);
    c.text("СЛЕДУЮЩИЙ ЗАЛ", 244, 51, 1, TEAL);
    for (i, &route) in g.forks.iter().take(3).enumerate() {
        let y = 66 + 37 * i as i32;
        let selected = i == g.cursor;
        let col = route_color(route);
        option(c, y, i, selected, col);
        c.fit(
            route_name(route),
            78,
            y + 5,
            233,
            if selected { col } else { LIGHT },
        );
        c.wrap(
            ROUTE_HINTS.get(route).copied().unwrap_or(""),
            78,
            y + 15,
            38,
            DIM,
        );
        let door = art.art(
            if selected { Art::DoorOpen } else { Art::Door },
            (g.total * 10.) as usize,
        );
        if crate::hi_canvas::is_native(c.0) {
            native_gate(
                c.0,
                324,
                y + 29,
                selected,
                g.room.sector.min(3),
                (g.total * 10.) as usize,
            );
        } else {
            c.tex(door, 313, y + 3, false, false, (24, 28));
        }
        c.rect(316, y + 31, 17, 1, col);
    }
    c.center("↑↓ ВЫБОР / ENTER ВОЙТИ / 1-3 / ESC НАЗАД", 185, 1, TEAL);
}

fn transit(c: &mut Canvas, g: &Game, art: &ArtCache) {
    let p = g.transit.clamp(0., 1.);
    let col = route_color(g.target_route);
    c.shade(0.45);
    let lid = ((p * std::f32::consts::PI).sin() * 110.) as i32;
    c.rect(0, 0, W, lid, INK);
    c.rect(0, H - lid, W, lid, INK);
    if lid > 0 {
        c.rect(0, lid - 1, W, 1, col);
        c.rect(0, H - lid, W, 1, col);
    }
    let travel = (p * 38.) as i32;
    for i in 0..12 {
        let x = (i * 34 - travel).rem_euclid(W);
        c.rect(x, 9, 14, 1, TRACK);
        c.rect(W - 1 - x, H - 11, 14, 1, TRACK);
    }
    c.panel(70, 70, 244, 76, col);
    c.rect(91, 126, 202, 7, TRACK);
    c.rect(93, 128, (198. * p) as i32, 3, col);
    c.center(route_name(g.target_route), 80, 2, LIGHT);
    c.center("ПЕРЕХОД", 99, 1, col);
    if crate::hi_canvas::is_native(c.0) {
        crate::hi_actors::hero(
            c.0,
            (94. + 193. * p).round() as i32,
            120,
            (1., 0.),
            (p * 48.) as u32,
            false,
            false,
            false,
        );
    } else {
        c.object(
            art.art(Art::Player, (p * 16.) as usize),
            94. + 193. * p,
            (H - 127) as f32,
            false,
            false,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_classic_rasters_all_modes_and_strata() {
        let art = ArtCache::new();
        let mut game = Game::new(None);
        let mut p = vec![0; crate::hi_canvas::WIDTH * crate::hi_canvas::HEIGHT * 4];
        game.forks = vec![0, 1, 2];
        game.transit = 0.1;
        for i in 0..4 {
            game.room.sector = i;
            for mode in [
                Mode::Title,
                Mode::Play,
                Mode::Reward,
                Mode::Fork,
                Mode::Armory,
                Mode::Transit,
            ] {
                game.mode = mode;
                draw(&mut p, &game, &art);
                assert!(p.chunks_exact(4).all(|p| p[3] == 255));
            }
        }
        let block = Block {
            x: 40.,
            y: 31.,
            w: 60.,
            h: 12.,
        };
        p.fill(0);
        native_platform(&mut p, &block, 0);
        let width = crate::hi_canvas::WIDTH;
        let y = (H - 43) * N;
        let pixel = |u: i32, v: i32| &p[(v as usize * width + u as usize) * 4..][..4];
        assert_ne!(
            pixel(42 * N, y + 1),
            pixel(42 * N, y + 2),
            "surface bevel must use native subpixels"
        );
    }

    #[test]
    fn raster_supports_last_room_last_weapon_and_new_menus() {
        let art = ArtCache::new();
        let mut g = Game::new(None);
        let mut pixels = vec![0; (W * H * 4) as usize];
        g.ix = ROOM_COUNT - 1;
        g.weapon = WEAPONS.len() - 1;
        g.forks = vec![0, 1, 2];
        g.reward = vec![
            Reward::Chip {
                weapon: g.weapon,
                mod_index: 3,
            },
            Reward::Relic(4),
            Reward::Repair,
        ];
        for mode in [
            Mode::Title,
            Mode::Play,
            Mode::Reward,
            Mode::Fork,
            Mode::Armory,
        ] {
            g.mode = mode;
            draw(&mut pixels, &g, &art);
            assert!(pixels.chunks_exact(4).all(|p| p[3] == 255));
        }
        g.mode = Mode::Transit;
        g.transit = 0.1;
        g.target_route = 2;
        draw(&mut pixels, &g, &art);
        let start = pixels.clone();
        let badge_x = 70;
        let badge_y = 70;
        let badge_pixel = ((badge_y * W + badge_x) * 4) as usize;
        assert_eq!(&pixels[badge_pixel..badge_pixel + 3], &GOLD);
        g.transit = 0.5;
        draw(&mut pixels, &g, &art);
        assert!(pixels.chunks_exact(4).all(|p| p[3] == 255));
        assert_ne!(pixels, start);
    }
}
