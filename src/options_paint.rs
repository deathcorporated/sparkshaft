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
        c.r(x, 49, 4, 132, 0x442d37);
        c.r(x + 1, 51, 2, 128, BRASS);
        for y in [55, 123, 164] {
            c.r(x - 1, y, 6, 3, 0x98675a);
            c.p(x + 1, y, GOLD);
        }
    }
}

fn row(c: &mut Canvas<'_>, y: i32, focused: bool, index: usize, title: &str, desc: &str) {
    let border = if focused { GOLD } else { 0x736064 };
    c.r(31, y, 322, 18, if focused { 0x4c3e47 } else { STEEL });
    c.border(31, y, 322, 18, border);
    c.r(33, y + 1, 317, 1, if focused { 0x66505b } else { 0x4b4a57 });
    c.r(37, y + 3, 16, 12, if focused { 0x69515a } else { 0x3a303c });
    c.border(37, y + 3, 16, 12, if focused { BRASS } else { 0x604e59 });
    c.t(
        &(index + 1).to_string(),
        42,
        y + 6,
        1,
        if focused { GOLD } else { MUTE },
    );
    c.fit(title, 60, y + 2, 25, if focused { PAPER } else { GOLD });
    c.fit(desc, 60, y + 10, 31, MUTE);
}

fn volume(c: &mut Canvas<'_>, y: i32, percent: u8, focused: bool) {
    let amount = i32::from(percent.min(100));
    let usable = 72;
    let x = 252;
    c.r(x - 3, y + 8, usable + 6, 8, 0x24212c);
    c.r(x, y + 10, usable, 4, 0x583f4a);
    c.r(
        x,
        y + 10,
        amount * usable / 100,
        4,
        if focused { GOLD } else { BRASS },
    );
    for i in 0..=6 {
        let x = x + i * 12;
        c.r(x, y + 7, 1, 2, 0x927678);
    }
    let cx = x + amount * usable / 100;
    c.r(cx - 2, y + 8, 5, 8, 0x1b1825);
    c.r(cx - 1, y + 9, 3, 6, if focused { PAPER } else { 0xca9f75 });
    c.fit(&format!("{:>3} %", amount), 263, y + 1, 7, PAPER);
    let (gx, gy) = (338, y + 15);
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
    c.r(x, y + 4, 59, 12, 0x24212d);
    c.border(x, y + 4, 59, 12, 0x896657);
    c.r(x + 2, y + 6, 55, 8, 0x3c343f);
    c.r(x + 29, y + 5, 2, 10, 0x987262);
    let pos = if on { x + 43 } else { x + 14 };
    line(c, (x + 30, y + 12), (pos, y + 4), 0x241928);
    line(c, (x + 30, y + 10), (pos, y + 3), GOLD);
    c.r(pos - 3, y + 2, 7, 5, BRASS);
    c.r(pos - 2, y + 2, 5, 2, if focused { PAPER } else { GOLD });
    c.r(x - 30, y + 4, 27, 12, 0x282232);
    c.border(x - 30, y + 4, 27, 12, 0x745654);
    c.t(
        if on { "ВКЛ" } else { "ВЫКЛ" },
        x - 28,
        y + 7,
        1,
        if on { ICE } else { MUTE },
    );
}

pub fn paint(out: &mut [u8], options: &Options, selected: usize) {
    if out.len() < (W * H * 4) as usize {
        return;
    }
    let selected = selected.min(Options::ROWS);
    let mut c = Canvas(out);
    frame(&mut c);
    let sliders = [
        ("МУЗЫКА", "ГРОМКОСТЬ ФОНОВОЙ ДОРОЖКИ", options.music),
        ("ЭФФЕКТЫ", "ГРОМКОСТЬ ЗВУКОВ ИГРЫ", options.effects),
    ];
    let toggles = [
        ("ПОЛНЫЙ ЭКРАН", "РАЗВЕРНУТЬ ОКНО ИГРЫ", options.fullscreen),
        (
            "МЯГКИЕ ВСПЫШКИ",
            "ПРИГЛУШИТЬ ЯРКИЕ ЭФФЕКТЫ",
            options.reduced,
        ),
        (
            "АВТОПРИЦЕЛ",
            "УДЕРЖИВАЙ J. СТРЕЛКИ ВРУЧНУЮ.",
            options.auto_aim,
        ),
        (
            "МЕТКА ЦЕЛИ",
            "РАМКА ВОКРУГ ЦЕЛИ АВТОПРИЦЕЛА",
            options.target_marker,
        ),
        ("ПОДСКАЗКИ", "ПОКАЗЫВАТЬ ПОДСКАЗКИ В ИГРЕ", options.hints),
    ];
    for (index, (title, desc, value)) in sliders.into_iter().enumerate() {
        let y = 49 + index as i32 * 19;
        row(&mut c, y, selected == index, index, title, desc);
        volume(&mut c, y, value, selected == index);
    }
    for (index, (title, desc, value)) in toggles.into_iter().enumerate() {
        let index = index + sliders.len();
        let y = 49 + index as i32 * 19;
        row(&mut c, y, selected == index, index, title, desc);
        lever(&mut c, y, value, selected == index);
    }
    let reset = selected == Options::ROWS;
    c.r(31, 182, 322, 13, if reset { 0x51404a } else { STEEL });
    c.border(31, 182, 322, 13, if reset { GOLD } else { 0x736064 });
    c.t(
        &format!("{} СБРОСИТЬ", Options::ROWS + 1),
        39,
        185,
        1,
        if reset { PAPER } else { GOLD },
    );
    c.t("ENTER: ЗАВОДСКИЕ НАСТРОЙКИ", 181, 185, 1, MUTE);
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
    fn raster_tracks_every_setting_and_shows_reset_focus() {
        let original = Options::default();
        let size = (W * H * 4) as usize;
        let mut baseline = vec![0; size];
        let mut out = baseline.clone();
        paint(&mut baseline, &original, 0);
        for index in 0..Options::ROWS {
            let mut changed = original;
            assert!(changed.adjust(index, 1));
            out.fill(0);
            paint(&mut out, &changed, 0);
            let start = ((49 + index * 19) * W as usize) * 4;
            let end = start + 18 * W as usize * 4;
            assert_ne!(out[start..end], baseline[start..end], "row {index}");
            assert_eq!(out[..start], baseline[..start], "above row {index}");
            assert_eq!(out[end..], baseline[end..], "below row {index}");
        }
        let reset_border = ((182 * W + 32) * 4) as usize;
        paint(&mut out, &original, Options::ROWS);
        assert_eq!(&out[reset_border..reset_border + 4], &[239, 180, 109, 255]);
    }
}
