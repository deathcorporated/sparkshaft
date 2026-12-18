// SPDX-License-Identifier: GPL-3.0-only
//! Inventory-scale drawings, distinct from the lightweight combat HUD glyphs.
pub(crate) use crate::slot_grid::SlotRect as Frame;
use crate::{
    hi_canvas,
    ui_icons::{self, Icon},
};

pub(crate) fn gun(out: &mut [u8], id: usize, frame: Frame, relics: u8) {
    if id >= sparkshaft::gun_catalog::GUNS.len() || frame.w < 2 || frame.h < 2 {
        return;
    }
    // Weapon art is drawn directly at target density. These bounds include
    // the stock and muzzle as well as the tallest relic/receiver treatment.
    let zoom = (frame.w as f32 / 37.).min(frame.h as f32 / 24.);
    let center_x = frame.x as f32 + frame.w as f32 * 0.5;
    let center_y = frame.y as f32 + frame.h as f32 * 0.5;
    crate::gun_texture::draw(
        out,
        id,
        (center_x - 12.5 * zoom, center_y),
        (1., 0.),
        zoom,
        0,
        relics,
    );
}

pub(crate) fn melee(out: &mut [u8], id: sparkshaft::delve::melee::MeleeId, frame: Frame) {
    // One fixed model origin in the authored tool painter; the selection
    // crest coexists with the exact tool silhouette (no bitmap enlargement).
    if hi_canvas::is_native(out) && frame.w >= 21 && frame.h >= 16 {
        crate::melee_paint::draw(
            out,
            id,
            (frame.x as f32 + 3., frame.y as f32 + frame.h as f32 * 0.5),
            (1., 0.),
        );
    }
}

pub(crate) fn draw(out: &mut [u8], icon: Icon, frame: Frame, muted: bool) {
    let Frame { x, y, w, h } = frame;
    if w < 7 || h < 7 {
        return;
    }
    if let Icon::Gun(id) = icon {
        return gun(out, id, frame, 0);
    }
    if !hi_canvas::is_native(out) {
        let z = (w.min(h) / 7).clamp(1, 4);
        return ui_icons::draw(
            out,
            icon,
            x + (w - 7 * z) / 2,
            y + (h - 7 * z) / 2,
            z,
            muted,
        );
    }
    match icon {
        Icon::Artifact(id) if id < 6 => metal(out, Piece::Artifact(id), frame, muted),
        Icon::Coin => metal(out, Piece::Token, frame, muted),
        Icon::Medkit => metal(out, Piece::Medkit, frame, muted),
        Icon::Contract => metal(out, Piece::Book, frame, muted),
        Icon::Blueprint => metal(out, Piece::Blueprint, frame, muted),
        _ => {
            let z = (w.min(h) / 7).clamp(1, 4);
            ui_icons::draw(
                out,
                icon,
                x + (w - 7 * z) / 2,
                y + (h - 7 * z) / 2,
                z,
                muted,
            );
        }
    }
}

#[derive(Clone, Copy)]
enum Piece {
    Artifact(usize),
    Token,
    Medkit,
    Book,
    Blueprint,
    Material(usize),
}

struct Ink<'a> {
    canvas: hi_canvas::Canvas<'a>,
    x: i32,
    y: i32,
    size: i32,
    muted: bool,
}
impl Ink<'_> {
    fn p(&self, x: i32, y: i32) -> (i32, i32) {
        (self.x + x * self.size / 64, self.y + y * self.size / 64)
    }
    fn color(&self, col: u32) -> u32 {
        if !self.muted {
            return col;
        }
        let [_, r, g, b] = col.to_be_bytes();
        let gray = ((u16::from(r) + u16::from(g) + u16::from(b)) / 3) as u8;
        u32::from_be_bytes([0, gray / 2 + 30, gray / 2 + 34, gray / 2 + 40])
    }
    fn r(&mut self, x: i32, y: i32, w: i32, h: i32, col: u32) {
        let (l, t) = self.p(x, y);
        let (r, b) = self.p(x + w, y + h);
        self.canvas
            .rect(l, t, (r - l).max(1), (b - t).max(1), self.color(col));
    }
    fn line(&mut self, x: i32, y: i32, u: i32, v: i32, col: u32) {
        let (x, y) = self.p(x, y);
        let (u, v) = self.p(u, v);
        self.canvas.line(x, y, u, v, self.color(col));
    }
    fn disc(&mut self, x: i32, y: i32, r: i32, col: u32) {
        let (x, y) = self.p(x, y);
        let r = (r * self.size / 64).max(1);
        self.canvas.ellipse(x, y, r, r, self.color(col));
    }
    fn poly(&mut self, points: &[(i32, i32)], col: u32) {
        let mut fine = [(0, 0); 12];
        for (p, &(x, y)) in fine.iter_mut().zip(points) {
            *p = self.p(x, y)
        }
        self.canvas.poly(&fine[..points.len()], self.color(col));
    }
    fn bolt(&mut self, x: i32, y: i32) {
        self.disc(x, y, 3, 0x34242d);
        self.line(x - 1, y - 1, x + 1, y + 1, 0xffd6a1);
    }
    fn box_face(&mut self, x: i32, y: i32, w: i32, h: i32, dark: u32, bright: u32) {
        self.r(x, y, w, h, 0x262330);
        self.r(x + 2, y + 2, w - 4, h - 4, dark);
        self.line(x + 3, y + 3, x + w - 4, y + 3, bright);
        self.line(x + 3, y + 3, x + 3, y + h - 4, bright);
    }
}
pub(crate) fn material(out: &mut [u8], id: usize, frame: Frame, muted: bool) {
    if id >= 4 {
        return;
    }
    if hi_canvas::is_native(out) {
        metal(out, Piece::Material(id), frame, muted);
    } else {
        draw(out, Icon::Relic(id + 3), frame, muted);
    }
}
fn metal(out: &mut [u8], piece: Piece, frame: Frame, muted: bool) {
    let Frame { x, y, w, h } = frame;
    let size = w.min(h) * 4 - 4;
    let mut a = Ink {
        canvas: hi_canvas::Canvas::new(out),
        x: x * 4 + (4 * w - size) / 2,
        y: y * 4 + (4 * h - size) / 2,
        size,
        muted,
    };
    const D: u32 = 0x262330;
    const B: u32 = 0xd09b59;
    const G: u32 = 0xffdf96;
    const T: u32 = 0x52908c;
    const L: u32 = 0xc9f9d9;
    const R: u32 = 0xd56b5b;
    match piece {
        Piece::Artifact(0) => {
            a.box_face(18, 9, 28, 47, 0x6b4a39, G);
            a.r(24, 16, 16, 32, 0x317680);
            a.r(27, 18, 4, 27, L);
            a.line(29, 44, 35, 22, G);
            a.line(31, 45, 37, 23, 0xffb969);
            for y in [10, 48] {
                a.r(16, y, 32, 7, B);
                a.bolt(22, y + 3);
                a.bolt(42, y + 3);
            }
        }
        Piece::Artifact(1) => {
            a.poly(
                &[(12, 13), (17, 8), (41, 18), (48, 29), (32, 43), (24, 35)],
                D,
            );
            a.line(16, 12, 36, 27, G);
            a.line(15, 15, 36, 29, B);
            a.poly(
                &[(33, 24), (46, 28), (57, 49), (49, 54), (30, 41), (25, 36)],
                0x8e543d,
            );
            for i in 0..6 {
                a.line(
                    31 + i * 3,
                    34 - i,
                    41 + i * 3,
                    50 + i / 2,
                    [G, B, 0x60433d][i as usize % 3],
                );
            }
            a.bolt(34, 35);
        }
        Piece::Artifact(2) => {
            a.poly(
                &[
                    (13, 18),
                    (28, 11),
                    (30, 6),
                    (35, 6),
                    (38, 12),
                    (50, 20),
                    (46, 49),
                    (40, 56),
                    (22, 56),
                    (16, 48),
                ],
                D,
            );
            a.poly(
                &[(15, 24), (24, 17), (45, 18), (48, 25), (43, 49), (20, 49)],
                B,
            );
            a.r(23, 23, 19, 23, 0x806337);
            a.r(25, 26, 15, 17, 0xf2aa56);
            a.disc(32, 34, 6, 0xffeead);
            a.r(22, 23, 3, 25, D);
            a.r(40, 23, 3, 25, D);
            a.line(22, 48, 42, 48, G);
            a.bolt(32, 51);
        }
        Piece::Artifact(3) => {
            a.box_face(17, 13, 30, 41, 0x784b49, R);
            a.r(21, 6, 22, 12, 0x577c8e);
            a.line(23, 8, 42, 8, 0xbae1dd);
            a.r(22, 21, 4, 24, 0xfc9e82);
            a.r(26, 32, 17, 10, 0xd4bf86);
            a.line(28, 36, 40, 36, 0x634c49);
            a.line(28, 39, 36, 39, 0x86605d);
            a.r(20, 48, 24, 4, D);
            a.bolt(39, 50);
        }
        Piece::Artifact(4) => {
            for (x, y) in [
                (27, 5),
                (27, 50),
                (5, 27),
                (50, 27),
                (12, 12),
                (43, 12),
                (12, 43),
                (43, 43),
            ] {
                a.box_face(x, y, 9, 9, 0x6f735f, G);
            }
            a.disc(32, 32, 22, D);
            a.disc(32, 32, 19, T);
            a.disc(32, 32, 14, 0x32434a);
            for (x, y) in [(32, 15), (17, 35), (40, 47)] {
                a.line(x, y, 32, 32, L);
                a.bolt(x, y);
            }
            a.disc(32, 32, 7, B);
            a.bolt(32, 32);
        }
        Piece::Artifact(5) => {
            a.poly(
                &[(8, 25), (30, 12), (56, 22), (54, 46), (30, 57), (9, 46)],
                D,
            );
            a.poly(
                &[(11, 27), (29, 17), (52, 24), (50, 43), (31, 53), (12, 42)],
                0x735379,
            );
            a.line(11, 27, 30, 35, 0xf4b6ce);
            a.line(30, 35, 52, 24, G);
            a.line(31, 38, 31, 50, 0xd589b2);
            a.line(13, 37, 30, 44, B);
            a.line(31, 44, 51, 34, L);
            for (x, y) in [(15, 30), (47, 27), (34, 48)] {
                a.bolt(x, y);
            }
        }
        Piece::Artifact(_) => (),
        Piece::Token => {
            a.disc(32, 33, 25, D);
            a.disc(32, 31, 22, B);
            a.disc(32, 31, 18, G);
            a.disc(32, 31, 15, 0xa06a40);
            a.poly(
                &[(22, 28), (32, 19), (42, 28), (39, 38), (32, 43), (25, 38)],
                G,
            );
            a.r(29, 28, 6, 9, 0x80583f);
            for (x, y) in [(16, 31), (48, 31), (32, 14), (32, 48)] {
                a.bolt(x, y);
            }
        }
        Piece::Medkit => {
            a.box_face(9, 17, 46, 34, 0x934950, 0xffa889);
            a.r(25, 10, 14, 6, 0x8b786c);
            a.r(26, 12, 12, 3, D);
            a.r(27, 24, 10, 20, 0xffd7ba);
            a.r(21, 29, 22, 10, 0xffd7ba);
            for x in [14, 50] {
                a.bolt(x, 43);
            }
        }
        Piece::Book => {
            a.box_face(10, 10, 42, 46, 0x793f4d, 0xdb8d61);
            a.r(16, 15, 32, 37, 0xc4ae89);
            a.r(13, 13, 4, 40, 0x673745);
            for y in [22, 28, 34, 42] {
                a.line(23, y, 42 - y / 7, y, 0x765244);
            }
            a.r(39, 40, 7, 7, 0x994547);
        }
        Piece::Material(0) => {
            for (y, hue) in [(14, 0x81b2a8), (19, 0x498e8a), (24, 0xb5dbc2)] {
                a.line(12, y + 27, 51, y, hue);
                a.line(12, y + 28, 51, y + 1, 0x3d5961);
            }
            for (x, y) in [(18, 35), (45, 20)] {
                a.disc(x, y, 5, B);
                a.bolt(x, y);
            }
        }
        Piece::Material(1) => {
            a.box_face(12, 16, 40, 35, 0x976047, 0xe4a77b);
            a.poly(&[(18, 28), (33, 19), (48, 29), (36, 43), (20, 40)], R);
            a.line(22, 29, 39, 36, G);
            a.line(26, 23, 35, 42, D);
            a.bolt(17, 19);
            a.bolt(47, 46);
        }
        Piece::Material(2) => {
            a.box_face(13, 12, 38, 37, 0x455d74, 0x9fd5e0);
            for x in [19, 28, 37] {
                a.r(x, 46, 5, 9, B);
            }
            a.r(20, 21, 24, 8, 0x243c51);
            a.line(24, 36, 39, 33, 0x86fac9);
            a.r(37, 19, 5, 5, L);
            a.bolt(21, 34);
            a.bolt(43, 42);
        }
        Piece::Material(3) => {
            a.disc(32, 32, 24, D);
            a.disc(32, 32, 21, 0x75609f);
            a.disc(32, 32, 16, 0xc29ddf);
            a.disc(32, 32, 12, D);
            a.poly(&[(10, 25), (15, 12), (27, 10), (19, 25)], 0x9be2d8);
            a.line(41, 47, 50, 35, 0xede0ef);
            a.bolt(47, 26);
        }
        Piece::Material(_) => (),
        Piece::Blueprint => {
            a.box_face(9, 11, 46, 42, 0x285876, 0x96d9df);
            for i in (16..50).step_by(7) {
                a.line(i, 15, i, 49, 0x407a90);
            }
            for i in (18..49).step_by(7) {
                a.line(14, i, 50, i, 0x407a90);
            }
            a.poly(
                &[
                    (15, 32),
                    (21, 26),
                    (43, 24),
                    (50, 28),
                    (49, 34),
                    (34, 35),
                    (30, 42),
                    (25, 42),
                    (27, 34),
                ],
                0xc4eac8,
            );
            a.line(36, 29, 47, 29, 0x317291);
            a.bolt(13, 15);
            a.bolt(50, 49);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    #[test]
    fn all_ranged_portraits_are_unique_colored_and_fit_inventory_and_bench() {
        for (w, h) in [(21, 21), (16, 8), (72, 22)] {
            let q = Frame { x: 40, y: 33, w, h };
            let mut all = HashSet::new();
            let mut out = vec![0; hi_canvas::WIDTH * hi_canvas::HEIGHT * 4];
            for id in 0..sparkshaft::gun_catalog::GUNS.len() {
                out.fill(0);
                gun(&mut out, id, q, 7);
                let pixels = (q.y * 4..(q.y + q.h) * 4)
                    .flat_map(|y| {
                        let start =
                            ((y as usize * hi_canvas::WIDTH + q.x as usize * 4) * 4) as usize;
                        &out[start..start + q.w as usize * 16]
                    })
                    .copied()
                    .collect::<Vec<_>>();
                let count = pixels.chunks_exact(4).filter(|c| c[3] != 0).count();
                let drawn = out.chunks_exact(4).filter(|c| c[3] != 0).count();
                assert_eq!(count, drawn, "outside portrait {id} at {w}x{h}");
                assert!(
                    count >= 32
                        && pixels
                            .chunks_exact(4)
                            .filter(|c| c[3] != 0)
                            .map(|c| (c[0], c[1], c[2]))
                            .collect::<HashSet<_>>()
                            .len()
                            >= 5
                );
                assert!(all.insert(pixels), "repeated gun {id} at {w}x{h}");
            }
        }
    }
    #[test]
    fn artifact_portraits_are_native_multicolor_with_distinct_silhouettes() {
        let mut all = HashSet::new();
        let mut out = vec![0; hi_canvas::WIDTH * hi_canvas::HEIGHT * 4];
        for id in 0..6 {
            out.fill(0);
            draw(
                &mut out,
                Icon::Artifact(id),
                Frame {
                    x: 5,
                    y: 5,
                    w: 20,
                    h: 20,
                },
                false,
            );
            let inside = out[..hi_canvas::WIDTH * 101 * 4].chunks_exact(4);
            assert!(
                inside
                    .clone()
                    .filter(|c| c[3] != 0)
                    .map(|c| (c[0], c[1], c[2]))
                    .collect::<HashSet<_>>()
                    .len()
                    >= 5
            );
            assert!(all.insert(inside.map(|c| c[3] != 0).collect::<Vec<_>>()));
        }
    }
}
