// SPDX-License-Identifier: GPL-3.0-only
//! Native fourfold industrial scenery, drawn on the quarter-logical-pixel grid.
//! Eastward inspired authored material clusters and warm light pools. No assets
//! were copied. https://chucklefish.org/blog/introducing-eastward-by-pixpil/
use crate::hi_canvas::{Canvas, HEIGHT, WIDTH};
use sparkshaft::delve_layout::Rect;
use std::cell::RefCell;

const INK: u32 = 0x121a24;
const BYTES: usize = WIDTH * HEIGHT * 4;
#[derive(Clone, Copy)]
struct Mat {
    floor: u32,
    seam: u32,
    edge: u32,
    steel: u32,
    trim: u32,
    lamp: u32,
}
const MATS: [Mat; 4] = [
    Mat {
        floor: 0x2f3a47,
        seam: 0x242d36,
        edge: 0x3f4a54,
        steel: 0x404c59,
        trim: 0xad6d49,
        lamp: 0xffc583,
    },
    Mat {
        floor: 0x303a41,
        seam: 0x252e34,
        edge: 0x445159,
        steel: 0x45535d,
        trim: 0xa57d63,
        lamp: 0xe9b58e,
    },
    Mat {
        floor: 0x293941,
        seam: 0x1e2b34,
        edge: 0x3d5059,
        steel: 0x425863,
        trim: 0x977662,
        lamp: 0xd5b18a,
    },
    Mat {
        floor: 0x33394d,
        seam: 0x232b3e,
        edge: 0x474e63,
        steel: 0x465269,
        trim: 0xa17958,
        lamp: 0xffbf86,
    },
];

fn mix(a: u32, b: u32, k: u32, n: u32) -> u32 {
    [0, 8, 16]
        .iter()
        .map(|&s| (((a >> s & 255) * (n - k) + (b >> s & 255) * k) / n) << s)
        .sum()
}
fn seed(x: i32, y: i32, k: usize) -> u32 {
    let t = (x as u32).wrapping_mul(0x9e3779b9)
        ^ (y as u32).rotate_left(11)
        ^ (k as u32).wrapping_mul(0x789bac1d);
    let b = (t ^ (t >> 16)).wrapping_mul(0x7feb352d);
    b ^ (b >> 15)
}
fn edge(c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, t: u32) {
    c.rect(x + 3, y, w - 6, h, t);
    c.rect(x, y + 3, w, h - 6, t);
}
fn bolt(c: &mut Canvas, x: i32, y: i32, m: u32, hi: u32) {
    c.rect(x - 1, y - 1, 4, 4, INK);
    c.rect(x, y, 2, 2, m);
    c.pixel(x, y, hi);
}
fn slab(c: &mut Canvas, m: Mat, x: i32, y: i32, w: i32, h: i32, id: usize) {
    let t = seed(x, y, id);
    let base = mix(
        m.floor,
        if t & 1 == 0 { m.edge } else { m.seam },
        (t >> 8) & 3,
        10,
    );
    edge(c, x, y, w, h, m.seam);
    c.rect(x + 3, y + 3, w - 6, h - 7, base);
    c.rect(x + 5, y + 3, w - 10, 2, mix(base, m.edge, 1, 2));
    c.rect(x + 3, y + 7, 2, h - 14, mix(base, m.edge, 1, 2));
    c.rect(x + 4, y + h - 5, w - 8, 2, mix(base, m.seam, 1, 2));
    for n in 0..6 {
        let v = seed(x + n, y, id);
        let u = x + 8 + (v % (w - 17).max(1) as u32) as i32;
        let z = y + 8 + ((v >> 11) % (h - 17).max(1) as u32) as i32;
        let color = mix(base, m.edge, 1 + (v & 1), 4);
        c.rect(u, z, 2 + (v >> 20 & 7) as i32, 1, color);
        if n % 2 == 0 {
            c.rect(u + 2, z + 2, 3, 1, color);
        }
    }
}
fn lamp(c: &mut Canvas, m: Mat, x: i32, y: i32) {
    c.ellipse(x, y + 10, 38, 15, mix(m.floor, m.lamp, 1, 16));
    c.ellipse(x, y + 7, 24, 10, mix(m.floor, m.lamp, 1, 10));
    edge(c, x - 11, y - 6, 22, 16, INK);
    c.rect(x - 8, y - 4, 16, 11, m.trim);
    c.rect(x - 6, y - 2, 12, 6, m.lamp);
    c.rect(x - 3, y - 1, 6, 2, mix(m.lamp, 0xffedc4, 3, 5));
    for u in [-5, 0, 5] {
        c.rect(x + u, y - 4, 1, 10, m.trim);
    }
}
fn pipe(c: &mut Canvas, m: Mat, x: i32, y: i32, w: i32, copper: bool) {
    let metal = if copper { m.trim } else { m.steel };
    c.rect(x, y, w, 9, INK);
    c.rect(x, y + 1, w, 6, metal);
    c.rect(x, y + 2, w, 1, mix(metal, m.lamp, 1, 5));
    c.rect(x, y + 6, w, 1, mix(metal, INK, 1, 2));
    for i in (0..w).step_by(59) {
        c.rect(x + i, y - 2, 5.min(w - i), 13, m.seam);
        c.rect(x + i + 1, y - 1, 2.min(w - i - 1), 11, m.edge);
    }
}
fn vent(c: &mut Canvas, m: Mat, x: i32, y: i32, w: i32, h: i32) {
    edge(c, x, y, w, h, m.edge);
    c.rect(x + 3, y + 3, w - 6, h - 6, INK);
    for xi in (x + 5..x + w - 5).step_by(5) {
        c.rect(xi, y + 4, 2, h - 8, m.steel);
        c.rect(xi, y + 4, 1, 2, m.edge);
    }
}
thread_local! {
    static MINE: RefCell<Option<(usize,usize,Vec<u8>)>> = const { RefCell::new(None) };
    static TOWN: RefCell<Option<Vec<u8>>> = const { RefCell::new(None) };
}

fn background(out: &mut [u8], zone: usize, room: usize) {
    let m = MATS[zone.min(3)];
    let mut c = Canvas::new(out);
    c.rect(0, 0, WIDTH as i32, HEIGHT as i32, INK);
    c.rect(16, 188, 1504, 652, m.seam);
    c.rect(36, 220, 1464, 608, m.floor);
    for row in 0..10 {
        for col in 0..16 {
            slab(&mut c, m, 56 + col * 89, 236 + row * 57, 87, 55, room);
        }
    }
    for n in 0..12 {
        let x = 56 + n * 119;
        c.rect(x, 196, 116, 44, mix(m.steel, INK, 2, 5));
        c.rect(x + 3, 199, 111, 5, m.steel);
        c.rect(x + 3, 204, 111, 19, mix(m.steel, m.seam, 1, 3));
        c.rect(x + 4, 205, 109, 2, m.edge);
        c.rect(x + 3, 224, 111, 2, m.seam);
        bolt(&mut c, x + 8, 209, m.trim, m.steel);
        bolt(&mut c, x + 107, 209, m.trim, m.steel);
        if seed(x, zone as i32, room) % 4 != 0 {
            vent(&mut c, m, x + 45, 208, 28, 12);
        }
    }
    pipe(&mut c, m, 40, 216, 1448, true);
    pipe(&mut c, m, 40, 812, 1448, false);
    for n in 0..11 {
        let y = 236 + n * 51;
        for x in [36, 1476] {
            c.rect(x, y, 17, 48, m.seam);
            c.rect(x + 3, y, 3, 44, m.steel);
            if n % 2 == 0 {
                bolt(&mut c, x + 9, y + 13, m.trim, m.lamp);
            }
        }
    }
    for (x, y) in [(100, 248), (1432, 248), (100, 784), (1432, 784)] {
        lamp(&mut c, m, x, y);
    }
    for n in 0..8 {
        let x = 160 + n * 169 + (seed(n, 3, room + 71) % 23) as i32;
        let y = if n % 2 == 0 { 263 } else { 763 };
        if (x / 4 - 192).abs() < 30 {
            continue;
        }
        match zone % 4 {
            0 => vent(&mut c, m, x, y, 54, 10),
            1 => {
                for j in 0..6 {
                    c.ellipse(
                        x + j * 5,
                        y + (seed(j, n, room) % 13) as i32,
                        2 + j % 3,
                        2,
                        m.seam,
                    );
                }
            }
            2 => {
                for j in 0..5 {
                    c.line(
                        x + j * 5,
                        y + 7,
                        x + j * 6 + 5,
                        y + 2,
                        mix(m.edge, m.lamp, 1, 8),
                    );
                }
            }
            _ => {
                c.rect(x, y, 38, 10, m.seam);
                for j in 0..5 {
                    c.rect(x + j * 7 + 2, y + 3, 4, 2, mix(m.steel, m.lamp, 1, 6));
                }
            }
        }
    }
}
pub(crate) fn arena(out: &mut [u8], zone: usize, room: usize) {
    if out.len() != BYTES {
        return;
    }
    MINE.with_borrow_mut(|cache| {
        if cache
            .as_ref()
            .is_none_or(|(z, r, _)| *z != zone || *r != room)
        {
            let mut plane = cache.take().map_or_else(|| vec![0; BYTES], |x| x.2);
            background(&mut plane, zone, room);
            *cache = Some((zone, room, plane));
        }
        if let Some((_, _, plane)) = cache {
            out.copy_from_slice(plane);
        }
    });
}
pub(crate) fn cover(out: &mut [u8], r: &Rect, zone: usize, index: usize, room: usize) {
    let m = MATS[zone.min(3)];
    let (x, y, w, h) = (r.x * 4, r.y * 4, r.w * 4, r.h * 4);
    let mut c = Canvas::new(out);
    edge(&mut c, x + 5, y + 7, w + 4, h + 1, mix(m.seam, INK, 1, 3));
    edge(&mut c, x, y, w, h, INK);
    edge(&mut c, x + 2, y + 2, w - 4, h - 4, m.steel);
    c.rect(x + 5, y + 4, w - 10, 3, m.edge);
    c.rect(x + 4, y + h - 9, w - 8, 5, m.seam);
    for n in 0..(w / 29).max(1) {
        let ox = x + 9 + n * 29;
        if ox + 8 >= x + w {
            break;
        }
        if (index + room) % 3 == 0 {
            c.rect(ox, y + 8, 4, h - 17, m.trim);
            c.rect(ox + 1, y + 8, 1, h - 17, mix(m.trim, m.lamp, 1, 4));
        } else {
            c.rect(ox, y + 9, 13, (h - 15).clamp(2, 22), m.seam);
            c.rect(ox + 2, y + 9, 1, (h - 15).clamp(2, 22), m.edge);
        }
    }
    for ox in [x + 6, x + w - 8] {
        bolt(&mut c, ox, y + h - 6, m.steel, m.trim);
    }
}
fn town_background(out: &mut [u8]) {
    let m = MATS[0];
    let mut c = Canvas::new(out);
    c.rect(0, 0, WIDTH as i32, HEIGHT as i32, INK);
    for i in 0..7 {
        c.rect(48, 164 + i * 8, 1440, 8, mix(INK, m.seam, i as u32 + 1, 8));
    }
    c.rect(32, 220, 1472, 576, m.seam);
    for a in 0..10 {
        for b in 0..11 {
            slab(
                &mut c,
                m,
                48 + a * 144,
                224 + b * 51,
                140,
                50,
                (a + b * 5) as usize,
            );
        }
    }
    for y in [55, 123, 192] {
        pipe(&mut c, m, 52, y * 4, 1432, true);
        for x in [24, 108, 193, 279, 361] {
            lamp(&mut c, m, x * 4, y * 4 + 3);
        }
    }
    for (i, n) in sparkshaft::town::NPCS.iter().enumerate() {
        let (x, y) = (n.x * 4, n.y * 4);
        let a = [
            0x9c704b, 0x748667, 0x89969a, 0xa76d57, 0x7f809c, 0x9a7c61, 0x6d8a91, 0x877899,
            0x647e9c,
        ][i];
        edge(&mut c, x - 78, y - 67, 156, 56, INK);
        edge(&mut c, x - 74, y - 66, 148, 49, m.steel);
        c.rect(x - 71, y - 61, 142, 12, a);
        c.rect(x - 71, y - 59, 142, 2, mix(a, m.lamp, 1, 4));
        c.rect(x - 71, y - 46, 142, 4, m.seam);
        for j in 0..5 {
            let u = x - 63 + j * 26;
            let z = seed(j, i as i32, 678);
            let w = 5 + (z % 13) as i32;
            let h = 10 + (z >> 11 & 7) as i32;
            edge(&mut c, u, y - 20 - h, w, h, mix(m.steel, a, 2, 3));
            c.rect(u + 2, y - 18 - h, w - 4, 2, mix(m.lamp, a, 1, 2));
        }
        match i {
            0 => {
                c.ellipse(x, y - 48, 14, 13, INK);
                c.ellipse(x, y - 48, 10, 9, a);
                for (u, v) in [(0, -6), (7, 2), (-7, 2)] {
                    c.line(x, y - 48, x + u, y - 48 + v, m.lamp);
                }
            }
            1 => {
                c.rect(x - 10, y - 49, 20, 5, 0xd99076);
                c.rect(x - 2, y - 57, 5, 20, 0xd99076);
            }
            2 => {
                for u in [-10, 10] {
                    c.ellipse(x + u, y - 48, 8, 7, m.trim);
                    c.ellipse(x + u, y - 48, 3, 3, INK);
                }
                c.line(x - 10, y - 46, x + 11, y - 49, m.lamp);
            }
            3 => {
                c.ellipse(x, y - 42, 14, 5, a);
                for u in [-5, 0, 5] {
                    c.line(x + u, y - 48, x + u + 3, y - 59, m.lamp);
                }
            }
            4 => {
                edge(&mut c, x - 14, y - 55, 28, 14, m.lamp);
                for j in -2..=2 {
                    c.rect(x + j * 4, y - 52, 2, 6, a);
                }
            }
            5 => {
                edge(&mut c, x - 14, y - 55, 28, 13, a);
                edge(&mut c, x - 7, y - 56, 14, 8, m.lamp);
                c.rect(x - 4, y - 54, 8, 5, a);
            }
            6 => {
                c.ellipse(x, y - 48, 12, 10, a);
                c.line(x - 7, y - 43, x + 7, y - 53, m.lamp);
                c.line(x - 6, y - 54, x + 6, y - 42, m.lamp);
            }
            7 => {
                for j in -3_i32..=3 {
                    c.rect(x + j * 3, y - 56 + j.abs(), 2, 15 - j.abs(), m.lamp);
                }
            }
            _ => {
                for (a, b, d, e) in [(3, -59, -6, -47), (-6, -47, 7, -49), (7, -49, -2, -37)] {
                    c.line(x + a, y + b, x + d, y + e, 0x93d4e0);
                }
            }
        }
        c.rect(x - 74, y - 20, 148, 5, m.trim);
        bolt(&mut c, x - 68, y - 58, a, m.lamp);
        bolt(&mut c, x + 67, y - 58, a, m.lamp);
        edge(&mut c, x - 67, y + 14, 134, 25, m.edge);
        edge(&mut c, x - 63, y + 16, 126, 21, mix(a, m.floor, 1, 3));
        c.rect(x - 50, y + 30, 100, 2, mix(a, m.floor, 1, 2));
    }
    for x in [111, 274] {
        vent(&mut c, m, x * 4, 720, 40, 29);
    }
}
pub(crate) fn town(out: &mut [u8]) {
    if out.len() != BYTES {
        return;
    }
    TOWN.with_borrow_mut(|cache| {
        let p = cache.get_or_insert_with(|| {
            let mut p = vec![0; BYTES];
            town_background(&mut p);
            p
        });
        out.copy_from_slice(p);
    });
}
pub(crate) fn door(
    out: &mut [u8],
    x: i32,
    y: i32,
    color: u32,
    open: bool,
    tick: u32,
    rainbow: bool,
) {
    let mut c = Canvas::new(out);
    let (x, y) = (x * 4, y * 4);
    edge(&mut c, x - 78, y + 48, 156, 16, INK);
    edge(&mut c, x - 68, y, 136, 57, 0x526275);
    edge(&mut c, x - 57, y + 7, 114, 49, 0x1c2936);
    c.rect(x - 62, y + 2, 124, 3, 0x7d7a75);
    for o in [-64, 55] {
        c.rect(x + o, y + 7, 10, 49, 0x6d5147);
        c.rect(x + o + 2, y + 10, 1, 42, 0xba8d6a);
        for j in [17, 48] {
            bolt(&mut c, x + o + 5, y + j, 0xac875e, 0xeacc91);
        }
    }
    if open {
        edge(&mut c, x - 47, y + 35, 94, 18, mix(INK, color, 1, 4));
        for n in 0..7 {
            let u = x - 39 + n * 13;
            let v = y + 17 + ((tick / 4 + n as u32 * 13) % 29) as i32;
            c.rect(u, v, 3, 2, color);
            c.rect(u + 1, v + 2, 1, 2, mix(INK, color, 1, 2));
        }
    } else {
        for n in 0..7 {
            c.rect(x - 49, y + 12 + n * 6, 98, 5, 0x465563);
            c.rect(x - 49, y + 12 + n * 6, 98, 1, 0x5e7180);
        }
    }
    let tones = [0xfc8180, 0xffcb73, 0x8fe6ca, 0x93bdff, 0xd7b5fb];
    for n in 0..5 {
        c.rect(
            x - 48 + n * 20,
            y + 4,
            17,
            3,
            if rainbow { tones[n as usize] } else { color },
        );
    }
}

pub(crate) fn prop(out: &mut [u8], x: i32, y: i32, kind: u8, spent: bool, lit: bool) {
    let mut c = Canvas::new(out);
    let (x, y) = (x * 4, y * 4);
    c.ellipse(x, y + 21, 33, 11, INK);
    if spent {
        for n in -3..=4 {
            let t = seed(n, x, 352);
            c.line(
                x + n * 7,
                y + (t & 7) as i32,
                x + n * 7 + 4,
                y - 8 + (t >> 8 & 15) as i32,
                0x6d574e,
            );
        }
    } else if kind == 0 {
        edge(&mut c, x - 22, y - 29, 44, 55, INK);
        for n in 0..12_i32 {
            c.rect(
                x - 20 + n * 3,
                y - 24,
                4,
                44,
                mix(0x7d3935, 0xe77858, (8 - (n - 4).abs()).max(0) as u32, 11),
            );
        }
        c.ellipse(x, y - 24, 20, 7, 0xa76d52);
        c.ellipse(x, y - 25, 17, 4, 0xca8b62);
        c.rect(x - 21, y + 12, 42, 4, 0x674139);
        c.rect(x - 21, y - 12, 42, 4, 0xdeb578);
        for n in 0..4 {
            c.line(x - 18 + n * 9, y - 9, x - 13 + n * 9, y - 13, 0x674139);
        }
        c.rect(x - 3, y - 3, 6, 9, 0xffe6a8);
        c.rect(x - 3, y + 8, 6, 4, 0xffe6a8);
    } else {
        edge(&mut c, x - 30, y - 12, 60, 27, INK);
        c.rect(x - 27, y - 8, 54, 19, 0x4f8286);
        c.rect(x - 26, y - 6, 51, 3, 0x83a6a6);
        c.rect(x - 28, y - 11, 4, 25, 0xcca986);
        c.rect(x + 24, y - 11, 4, 25, 0xcca986);
        c.ellipse(x, y - 16, 16, 15, 0x1e4652);
        c.ellipse(x, y - 16, 14, 13, 0x8cc2ba);
        c.ellipse(x, y - 16, 10, 10, 0x243b45);
        for (u, v) in [(0, -9), (9, 2), (-9, 2)] {
            c.line(x, y - 16, x + u, y - 16 + v, 0xb8dbc5);
        }
        bolt(&mut c, x, y - 16, 0xba9e70, 0xffdca1);
    }
    if lit && !spent {
        c.ellipse(x + 10, y - 31, 3, 4, 0xffda92);
    }
}

pub(crate) fn chest(out: &mut [u8], x: i32, y: i32, opened: bool, gear: bool) {
    let mut c = Canvas::new(out);
    let (x, y) = (x * 4, y * 4);
    let color = if gear { 0xc49863 } else { 0x6bb2aa };
    c.ellipse(x, y + 25, 52, 10, INK);
    edge(&mut c, x - 48, y - 27, 96, 59, INK);
    edge(&mut c, x - 44, y - 23, 88, 51, 0x354858);
    c.rect(x - 41, y - 19, 82, 13, if opened { INK } else { color });
    for i in -38..39_i32 {
        c.rect(
            x + i,
            y - 19,
            1,
            2,
            if opened {
                INK
            } else {
                mix(color, 0xd0cec0, (8 - (i + 2).abs().min(8)) as u32, 15)
            },
        );
    }
    c.rect(x - 41, y - 5, 82, 3, 0x1a2532);
    c.rect(x - 42, y + 2, 84, 21, 0x465969);
    for n in [-36, 29] {
        c.rect(x + n, y - 20, 7, 45, 0x88694f);
        c.rect(x + n + 1, y - 20, 1, 44, 0xbd9869);
        bolt(&mut c, x + n + 3, y + 17, color, 0xe4c491);
    }
    edge(&mut c, x - 9, y - 9, 18, 16, 0x261f20);
    edge(&mut c, x - 7, y - 7, 14, 12, color);
    c.rect(x - 1, y - 4, 2, 5, INK);
}

pub(crate) fn workbench(out: &mut [u8], x: i32, y: i32, left: u8, tick: u32, phase: u8) {
    let mut c = Canvas::new(out);
    let (x, y) = (x * 4, y * 4);
    let m = MATS[0];
    c.ellipse(x, y + 65, 136, 20, INK);
    if left == 0 && phase < 36 {
        for n in -9..=9 {
            let t = seed(n, y, 834);
            let d = if phase == 0 {
                0
            } else {
                (36 - i32::from(phase)) * n / 8
            };
            let color = if phase > 0 && n % 3 == 0 {
                0x75e7ff
            } else {
                mix(m.trim, m.steel, t & 7, 8)
            };
            edge(
                &mut c,
                x + n * 13 + d,
                y + 33 + (t % 33) as i32,
                7 + (t % 8) as i32,
                7,
                color,
            );
        }
        return;
    }
    if phase >= 36 {
        let d = (60 - i32::from(phase)).clamp(0, 24);
        for n in 0..16 {
            c.rect(x - 131 + n * 17, y - 73 + (n % 3) * 3, 2, 10 + d, 0x75e7ff);
        }
    }
    for n in [-102, 61] {
        edge(&mut c, x + n, y + 31, 38, 42, INK);
        edge(&mut c, x + n + 4, y + 33, 30, 35, m.steel);
        c.rect(x + n + 8, y + 36, 3, 27, m.edge);
        bolt(&mut c, x + n + 29, y + 63, m.trim, m.lamp);
    }
    edge(&mut c, x - 130, y - 24, 260, 71, INK);
    edge(&mut c, x - 125, y - 22, 250, 59, m.steel);
    c.rect(x - 120, y - 19, 240, 7, 0xc79563);
    c.rect(x - 120, y - 17, 240, 2, 0xe8c08f);
    c.rect(x - 115, y - 9, 230, 2, m.seam);
    vent(&mut c, m, x - 111, y + 4, 73, 28);
    pipe(&mut c, m, x - 122, y + 32, 245, true);
    c.ellipse(x + 77, y + 10, 29, 29, INK);
    c.ellipse(x + 77, y + 10, 25, 25, m.trim);
    c.ellipse(x + 77, y + 10, 20, 20, m.seam);
    for n in 0..7 {
        let a = n as f32 * std::f32::consts::TAU / 7. + (tick % 120) as f32 * 0.05236;
        c.line(
            x + 77,
            y + 10,
            x + 77 + (a.cos() * 21.) as i32,
            y + 10 + (a.sin() * 21.) as i32,
            m.trim,
        );
    }
    c.ellipse(x + 77, y + 10, 6, 6, m.lamp);
    c.ellipse(x - 57, y - 40, 25, 24, m.trim);
    c.ellipse(x - 57, y - 40, 21, 20, 0xa18b69);
    c.ellipse(x - 57, y - 40, 18, 17, 0xefd6a1);
    for n in 0..8 {
        let a = n as f32 * 0.63 + 2.4;
        let (u, v) = (x - 57, y - 40);
        c.line(
            u + (a.cos() * 13.) as i32,
            v + (a.sin() * 13.) as i32,
            u + (a.cos() * 16.) as i32,
            v + (a.sin() * 16.) as i32,
            m.seam,
        );
    }
    c.line(x - 57, y - 39, x - 63 + 4 * i32::from(left), y - 50, m.seam);
    for n in 0..3 {
        let u = x - 19 + n * 17;
        c.ellipse(u, y + 9, 7, 7, INK);
        c.ellipse(
            u,
            y + 8,
            5,
            5,
            if n < i32::from(left) {
                0x8fddc5
            } else {
                0x3a4850
            },
        );
        if n < i32::from(left) {
            c.rect(u - 1, y + 5, 3, 2, 0xc7f7d8);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        collections::BTreeSet,
        hash::{Hash, Hasher},
    };
    #[test]
    fn all_48_rooms_have_distinct_opaque_rasterized_backdrops() {
        let mut p = vec![0; BYTES];
        let mut keys = BTreeSet::new();
        for d in 0..48 {
            let r = sparkshaft::delve_layout::room(d, 0);
            arena(&mut p, r.zone, d);
            for (i, b) in r.cover.iter().enumerate() {
                cover(&mut p, b, r.zone, i, d);
            }
            assert!(p.chunks_exact(4).all(|p| p[3] == 255));
            let mut k = std::collections::hash_map::DefaultHasher::new();
            p.hash(&mut k);
            assert!(keys.insert(k.finish()), "room {d}");
        }
    }
    #[test]
    fn native_rainbow_and_bench_states() {
        let mut p = vec![0; BYTES];
        door(&mut p, 100, 60, 0xd78de6, true, 0, true);
        assert_ne!(
            &p[(245 * WIDTH + 368) * 4..][..4],
            &p[(245 * WIDTH + 369) * 4..][..4]
        );
        let rainbow = p.clone();
        door(&mut p, 100, 60, 0xd78de6, true, 0, false);
        assert_ne!(p, rainbow);
        p.fill(0);
        workbench(&mut p, 192, 122, 3, 0, 0);
        let fresh = p.clone();
        p.fill(0);
        workbench(&mut p, 192, 122, 0, 0, 48);
        assert_ne!(p, fresh);
        let charging = p.clone();
        p.fill(0);
        workbench(&mut p, 192, 122, 0, 0, 23);
        assert_ne!(p, charging);
    }
}
