// SPDX-License-Identifier: GPL-3.0-only
//! A copper and steel operator's panel for the game settings.
use crate::font;
use sparkshaft::options::Options;

const W: i32 = 384;
const H: i32 = 216;
type C = u32;
const INK: C = 0x141321;
const DARK: C = 0x232030;
const STEEL: C = 0x343543;
const BRASS: C = 0xc98950;
const GOLD: C = 0xefb46d;
const PAPER: C = 0xf2deb7;
const ICE: C = 0x88d7cf;
const MUTE: C = 0xb3a99f;
struct Canvas<'a>(&'a mut [u8]);
impl Canvas<'_> {
    fn r(&mut self, x: i32, y: i32, w: i32, h: i32, c: C) {
        if w <= 0 || h <= 0 {
            return;
        }
        let c = [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255];
        for v in y.max(0)..(y + h).min(H) {
            for u in x.max(0)..(x + w).min(W) {
                let a = ((v * W + u) * 4) as usize;
                self.0[a..a + 4].copy_from_slice(&c);
            }
        }
    }

    fn p(&mut self, x: i32, y: i32, col: C) {
        self.r(x, y, 1, 1, col)
    }
    fn border(&mut self, x: i32, y: i32, w: i32, h: i32, col: C) {
        self.r(x + 1, y, w - 2, 1, col);
        self.r(x + 1, y + h - 1, w - 2, 1, col);
        self.r(x, y + 1, 1, h - 2, col);
        self.r(x + w - 1, y + 1, 1, h - 2, col);
    }

    fn t(&mut self, s: &str, x: i32, y: i32, scale: i32, col: C) {
        for (i, ch) in s.chars().flat_map(char::to_uppercase).enumerate() {
            let glyph = if ch == '%' {
                [25, 26, 4, 4, 11, 19, 0]
            } else {
                font::glyph(ch)
            };
            for (j, m) in glyph.into_iter().enumerate() {
                for k in 0..5 {
                    if m & (16 >> k) != 0 {
                        self.r(
                            x + (i as i32 * 6 + k) * scale,
                            y + j as i32 * scale,
                            scale,
                            scale,
                            col,
                        );
                    }
                }
            }
        }
    }
    fn fit(&mut self, s: &str, x: i32, y: i32, n: usize, c: C) {
        let s: String = if s.chars().count() > n {
            s.chars()
                .take(n.saturating_sub(2))
                .chain(['.', '.'])
                .collect()
        } else {
            s.to_owned()
        };
        self.t(&s, x, y, 1, c);
    }
    fn dim(&mut self) {
        for p in self.0.chunks_exact_mut(4) {
            for rgb in &mut p[..3] {
                *rgb = (*rgb as u16 * 3 / 8) as u8;
            }
        }
    }
}

fn screw(c: &mut Canvas<'_>, x: i32, y: i32) {
    c.r(x - 1, y - 2, 4, 6, 0x151522);
    c.r(x - 2, y - 1, 6, 4, 0x151522);
    c.r(x - 1, y - 1, 4, 4, 0x886b60);
    c.r(x - 1, y - 1, 4, 1, 0xcba382);
    c.r(x, y + 1, 2, 1, 0x4f4246);
}

fn line(c: &mut Canvas<'_>, a: (i32, i32), b: (i32, i32), col: C) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let steps = dx.abs().max(dy.abs()).max(1);
    for i in 0..=steps {
        c.p(a.0 + dx * i / steps, a.1 + dy * i / steps, col);
    }
}

fn arc(c: &mut Canvas<'_>, x: i32, y: i32, r: i32, col: C) {
    for h in -r..=r {
        let v = ((r * r - h * h) as f32).sqrt().round() as i32;
        c.p(x + h, y - v, col);
    }
}

fn frame(c: &mut Canvas<'_>) {
    c.dim();
    c.r(14, 18, 359, 193, INK);
    c.r(12, 14, 360, 196, DARK);
    c.border(12, 14, 360, 196, BRASS);
    c.border(15, 17, 354, 190, 0x68505a);
    c.r(19, 20, 346, 26, 0x3e3542);
    c.r(19, 19, 346, 2, 0xa26b58);
    c.r(19, 43, 346, 2, 0x935e4c);
    for x in [21, 361] {
        for y in [22, 185] {
            screw(c, x, y);
        }
    }
    c.t("ПУЛЬТ НАСТРОЕК", 31, 24, 2, GOLD);
    c.t("ВЕРХНЯЯ СТАНЦИЯ", 257, 28, 1, MUTE);
    // Outer copper pipes and couplings.
    for x in [22, 359] {
        c.r(x, 49, 4, 125, 0x442d37);
        c.r(x + 1, 51, 2, 121, BRASS);
        for y in [55, 123, 164] {
            c.r(x - 1, y, 6, 3, 0x98675a);
            c.p(x + 1, y, GOLD);
        }
    }
}

fn row(c: &mut Canvas<'_>, y: i32, focused: bool, index: usize, title: &str, desc: &str) {
    let border = if focused { GOLD } else { 0x736064 };
    c.r(31, y, 322, 24, if focused { 0x4c3e47 } else { STEEL });
    c.border(31, y, 322, 24, border);
    c.r(33, y + 1, 317, 1, if focused { 0x66505b } else { 0x4b4a57 });
    c.r(37, y + 5, 16, 14, if focused { 0x69515a } else { 0x3a303c });
    c.border(37, y + 5, 16, 14, if focused { BRASS } else { 0x604e59 });
    c.t(
        &(index + 1).to_string(),
        42,
        y + 9,
        1,
        if focused { GOLD } else { MUTE },
    );
    c.fit(title, 60, y + 4, 25, if focused { PAPER } else { GOLD });
    c.fit(desc, 60, y + 14, 31, MUTE);
}

fn volume(c: &mut Canvas<'_>, y: i32, percent: u8, focused: bool) {
    let amount = i32::from(percent.min(100));
    let usable = 72;
    let x = 252;
    c.r(x - 3, y + 11, usable + 6, 10, 0x24212c);
    c.r(x, y + 14, usable, 4, 0x583f4a);
    c.r(
        x,
        y + 14,
        amount * usable / 100,
        4,
        if focused { GOLD } else { BRASS },
    );
    for i in 0..=6 {
        let x = x + i * 12;
        c.r(x, y + 9, 1, 3, 0x927678);
    }
    let cx = x + amount * usable / 100;
    c.r(cx - 2, y + 11, 5, 9, 0x1b1825);
    c.r(cx - 1, y + 12, 3, 7, if focused { PAPER } else { 0xca9f75 });
    c.fit(&format!("{:>3} %", amount), 263, y + 2, 7, PAPER);
    let (gx, gy) = (338, y + 20);
    arc(c, gx, gy, 10, 0x5d4653);
    arc(c, gx, gy, 9, 0xb18a6b);
    let a = (amount as f32 / 100.) * std::f32::consts::PI;
    line(
        c,
        (gx, gy),
        (
            gx + (-a.cos() * 7.).round() as i32,
            gy - (a.sin() * 7.).round() as i32,
        ),
        if focused { PAPER } else { GOLD },
    );
    c.r(gx - 1, gy - 1, 3, 3, ICE);
}

fn lever(c: &mut Canvas<'_>, y: i32, on: bool, focused: bool) {
    let x = 286;
    c.r(x, y + 6, 59, 12, 0x24212d);
    c.border(x, y + 6, 59, 12, 0x896657);
    c.r(x + 2, y + 8, 55, 8, 0x3c343f);
    c.r(x + 29, y + 7, 2, 10, 0x987262);
    let pos = if on { x + 43 } else { x + 14 };
    line(c, (x + 30, y + 14), (pos, y + 6), 0x241928);
    line(c, (x + 30, y + 12), (pos, y + 5), GOLD);
    c.r(pos - 3, y + 3, 7, 5, BRASS);
    c.r(pos - 2, y + 3, 5, 2, if focused { PAPER } else { GOLD });
    c.r(x - 30, y + 6, 27, 12, 0x282232);
    c.border(x - 30, y + 6, 27, 12, 0x745654);
    c.t(
        if on { "ВКЛ" } else { "ВЫКЛ" },
        x - 28,
        y + 9,
        1,
        if on { ICE } else { MUTE },
    );
}

pub fn paint(out: &mut [u8], options: &Options, selected: usize) {
    if out.len() < (W * H * 4) as usize {
        return;
    }
    let selected = selected.min(5);
    let mut c = Canvas(out);
    frame(&mut c);
    row(
        &mut c,
        50,
        selected == 0,
        0,
        "МУЗЫКА",
        "ГРОМКОСТЬ ФОНОВОЙ ДОРОЖКИ",
    );
    volume(&mut c, 50, options.music, selected == 0);
    row(
        &mut c,
        75,
        selected == 1,
        1,
        "ЭФФЕКТЫ",
        "ГРОМКОСТЬ ЗВУКОВ ИГРЫ",
    );
    volume(&mut c, 75, options.effects, selected == 1);
    row(
        &mut c,
        100,
        selected == 2,
        2,
        "ПОЛНЫЙ ЭКРАН",
        "РАЗВЕРНУТЬ ОКНО ИГРЫ",
    );
    lever(&mut c, 100, options.fullscreen, selected == 2);
    row(
        &mut c,
        125,
        selected == 3,
        3,
        "МЯГКИЕ ВСПЫШКИ",
        "ПРИГЛУШИТЬ ЯРКИЕ ЭФФЕКТЫ",
    );
    lever(&mut c, 125, options.reduced, selected == 3);
    row(
        &mut c,
        150,
        selected == 4,
        4,
        "АВТОПРИЦЕЛ",
        "УДЕРЖИВАЙ J. СТРЕЛКИ ВРУЧНУЮ.",
    );
    lever(&mut c, 150, options.auto_aim, selected == 4);
    c.r(
        31,
        176,
        322,
        14,
        if selected == 5 { 0x51404a } else { STEEL },
    );
    c.border(
        31,
        176,
        322,
        14,
        if selected == 5 { GOLD } else { 0x736064 },
    );
    c.t(
        "6 СБРОСИТЬ",
        39,
        180,
        1,
        if selected == 5 { PAPER } else { GOLD },
    );
    c.t("ENTER: ЗАВОДСКИЕ НАСТРОЙКИ", 181, 180, 1, MUTE);
    c.fit(
        "↑↓ ВЫБОР / ←→ УРОВЕНЬ / ENTER ПЕРЕКЛ. / ESC ИЛИ O",
        31,
        197,
        54,
        PAPER,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn raster_tracks_all_four_values_and_focus_makes_reset_visible() {
        let mut o = Options::default();
        let mut baseline = vec![0; (W * H * 4) as usize];
        let mut out = baseline.clone();
        paint(&mut baseline, &o, 0);
        o.music = if o.music == 0 { 100 } else { 0 };
        paint(&mut out, &o, 0);
        assert_ne!(out, baseline);
        o.effects = if o.effects == 0 { 100 } else { 0 };
        paint(&mut baseline, &o, 0);
        assert_ne!(out, baseline);
        o.fullscreen = !o.fullscreen;
        paint(&mut out, &o, 0);
        assert_ne!(out, baseline);
        o.reduced = !o.reduced;
        paint(&mut baseline, &o, 0);
        assert_ne!(out, baseline);
        paint(&mut out, &o, 4);
        assert_ne!(out, baseline);
    }
}
