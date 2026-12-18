// SPDX-License-Identifier: GPL-3.0-only
//! A copper and steel operator's panel for the game settings.
use crate::{
    controls::{Action, Controls, key_label},
    font,
};
use sparkshaft::options::Options;

const W: i32 = 384;
const H: i32 = 216;
const TOP: i32 = 37;
const HEIGHT: i32 = 14;
type C = u32;
const INK: C = 0x111a26;
const DARK: C = 0x202c3b;
const STEEL: C = 0x324252;
const BRASS: C = 0xc98950;
const GOLD: C = 0xefb46d;
const PAPER: C = 0xf2deb7;
const ICE: C = 0x88d7cf;
const MUTE: C = 0xb6b8bf;
struct Canvas<'a>(&'a mut [u8]);
impl Canvas<'_> {
    fn r(&mut self, x: i32, y: i32, w: i32, h: i32, c: C) {
        font::rect(self.0, x, y, w, h, c);
    }

    fn p(&mut self, x: i32, y: i32, col: C) {
        self.r(x, y, 1, 1, col)
    }
    fn border(&mut self, x: i32, y: i32, w: i32, h: i32, col: C) {
        self.r(x + 1, y, w - 2, 1, col);
        self.r(x + 1, y + h - 1, w - 2, 1, col);
        self.r(x, y + 1, 1, h - 2, col);
        self.r(x + w - 1, y + 1, 1, h - 2, col);
        font::seam(self.0, x, y, w, h, 0xd7a279, 0x443c44);
    }

    fn t(&mut self, s: &str, x: i32, y: i32, scale: i32, col: C) {
        font::label(self.0, s, x, y, scale, col);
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
    font::bolt(c.0, x, y);
}

fn line(c: &mut Canvas<'_>, a: (i32, i32), b: (i32, i32), col: C) {
    if font::density(c.0) == 4 {
        font::native_line(c.0, 4, (a.0 * 4, a.1 * 4), (b.0 * 4, b.1 * 4), 3, col);
        return;
    }
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let steps = dx.abs().max(dy.abs()).max(1);
    for i in 0..=steps {
        c.p(a.0 + dx * i / steps, a.1 + dy * i / steps, col);
    }
}

fn arc(c: &mut Canvas<'_>, x: i32, y: i32, r: i32, col: C) {
    if font::density(c.0) == 4 {
        let r = r * 4;
        let mut last = (x * 4 - r, y * 4);
        for h in -r..=r {
            let v = ((r * r - h * h) as f32).sqrt().round() as i32;
            let pos = (x * 4 + h, y * 4 - v);
            font::native_line(c.0, 4, last, pos, 2, col);
            last = pos;
        }
        return;
    }
    for h in -r..=r {
        let v = ((r * r - h * h) as f32).sqrt().round() as i32;
        c.p(x + h, y - v, col);
    }
}

fn frame(c: &mut Canvas<'_>) {
    c.dim();
    c.r(14, 11, 359, 200, INK);
    c.r(12, 8, 360, 202, DARK);
    font::brushed_face(c.0, 12, 8, 360, 202, DARK);
    c.border(12, 8, 360, 202, BRASS);
    c.border(15, 11, 354, 196, 0x68505a);
    c.r(19, 14, 346, 21, 0x3e3542);
    c.r(19, 13, 346, 2, 0xa26b58);
    c.r(19, 32, 346, 2, 0x935e4c);
    for x in [21, 361] {
        for y in [17, 185] {
            screw(c, x, y);
        }
    }
    c.t("ПУЛЬТ НАСТРОЕК", 31, 17, 2, GOLD);
    c.t("ВЕРХНЯЯ СТАНЦИЯ", 257, 21, 1, MUTE);
    // Outer copper pipes and couplings.
    for x in [22, 359] {
        c.r(x, TOP, 4, 135, 0x442d37);
        c.r(x + 1, TOP + 2, 2, 131, BRASS);
        for y in [47, 110, 163] {
            c.r(x - 1, y, 6, 3, 0x98675a);
            c.p(x + 1, y, GOLD);
        }
    }
}

fn row(c: &mut Canvas<'_>, y: i32, focused: bool, index: usize, title: &str) {
    let border = if focused { GOLD } else { 0x736064 };
    c.r(31, y, 322, HEIGHT, if focused { 0x4c3e47 } else { STEEL });
    c.border(31, y, 322, HEIGHT, border);
    c.r(33, y + 1, 317, 1, if focused { 0x66505b } else { 0x4b4a57 });
    c.r(37, y + 2, 16, 11, if focused { 0x69515a } else { 0x3a303c });
    c.border(37, y + 2, 16, 11, if focused { BRASS } else { 0x604e59 });
    c.t(
        &(index + 1).to_string(),
        42,
        y + 4,
        1,
        if focused { GOLD } else { MUTE },
    );
    c.fit(title, 60, y + 4, 29, if focused { PAPER } else { GOLD });
}

fn volume(c: &mut Canvas<'_>, y: i32, percent: u8, focused: bool) {
    let amount = i32::from(percent.min(100));
    let usable = 72;
    let x = 252;
    c.r(x - 3, y + 7, usable + 6, 7, 0x24212c);
    c.r(x, y + 9, usable, 4, 0x583f4a);
    c.r(
        x,
        y + 9,
        amount * usable / 100,
        4,
        if focused { GOLD } else { BRASS },
    );
    for i in 0..=6 {
        let x = x + i * 12;
        c.r(x, y + 7, 1, 2, 0x927678);
    }
    let cx = x + amount * usable / 100;
    c.r(cx - 2, y + 7, 5, 7, 0x1b1825);
    c.r(cx - 1, y + 8, 3, 5, if focused { PAPER } else { 0xca9f75 });
    c.fit(&format!("{:>3} %", amount), 263, y + 1, 7, PAPER);
    let (gx, gy) = (338, y + 13);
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
    c.r(x, y + 3, 59, 11, 0x24212d);
    c.border(x, y + 3, 59, 11, 0x896657);
    c.r(x + 2, y + 5, 55, 7, 0x3c343f);
    c.r(x + 29, y + 4, 2, 9, 0x987262);
    let pos = if on { x + 43 } else { x + 14 };
    line(c, (x + 30, y + 12), (pos, y + 4), 0x241928);
    line(c, (x + 30, y + 10), (pos, y + 3), GOLD);
    c.r(pos - 3, y + 2, 7, 5, BRASS);
    c.r(pos - 2, y + 2, 5, 2, if focused { PAPER } else { GOLD });
    c.r(x - 30, y + 3, 27, 11, 0x282232);
    c.border(x - 30, y + 3, 27, 11, 0x745654);
    c.t(
        if on { "ВКЛ" } else { "ВЫКЛ" },
        x - 28,
        y + 6,
        1,
        if on { ICE } else { MUTE },
    );
}

pub const KEY_ROW: usize = Options::ROWS;
pub const RESET_ROW: usize = Options::ROWS + 1;
pub const ACCESS_ROW: usize = Options::ROWS + 2;

pub fn paint(out: &mut [u8], options: &Options, selected: usize) {
    paint_with_error(out, options, selected, false, None);
}
pub fn paint_with_error(
    out: &mut [u8],
    options: &Options,
    selected: usize,
    save_error: bool,
    controls: Option<&Controls>,
) {
    if out.len() < (W * H * 4) as usize {
        return;
    }
    let selected = selected.min(ACCESS_ROW);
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
        ("АВТОПРИЦЕЛ", "РУЧНОЙ ПРИЦЕЛ В ПРИОРИТЕТЕ", options.auto_aim),
        (
            "МЕТКА ЦЕЛИ",
            "РАМКА ВОКРУГ ЦЕЛИ АВТОПРИЦЕЛА",
            options.target_marker,
        ),
        ("ПОДСКАЗКИ", "ПОКАЗЫВАТЬ ПОДСКАЗКИ В ИГРЕ", options.hints),
        (
            "БОЕВАЯ МЫШЬ",
            "ЛКМ: НАВЕСТИСЬ И АТАКОВАТЬ",
            options.mouse_combat,
        ),
    ];
    for (index, (title, _, value)) in sliders.into_iter().enumerate() {
        let y = TOP + index as i32 * HEIGHT;
        row(&mut c, y, selected == index, index, title);
        volume(&mut c, y, value, selected == index);
    }
    for (index, (title, _, value)) in toggles.into_iter().enumerate() {
        let index = index + sliders.len();
        let y = TOP + index as i32 * HEIGHT;
        row(&mut c, y, selected == index, index, title);
        lever(&mut c, y, value, selected == index);
    }
    let y = TOP + 8 * HEIGHT;
    row(&mut c, y, selected == 8, 8, "РАЗМЕР ОКНА");
    let scale = u16::from(options.window_scale);
    c.t(
        &format!("{}x{}", 384 * scale, 216 * scale),
        263,
        y + 4,
        1,
        ICE,
    );
    // Give the selected setting its own line rather than putting two
    // engravings in a short row. At 2× the glyphs must not share a pixel.
    let detail = sliders
        .into_iter()
        .map(|(_, desc, _)| desc)
        .chain(toggles.into_iter().map(|(_, desc, _)| desc))
        .chain([
            "ИГРОВОЙ КАДР, БЕЗ ОБРЕЗКИ",
            "НАСТРОИТЬ ДВА НАЗНАЧЕНИЯ",
            "СБРОСИТЬ ЗВУК, ОКНО И ИНДИКАТОРЫ",
            "КОНТРАСТ И КЛАВИШИ В БОЮ",
        ])
        .nth(selected)
        .unwrap_or("");
    c.r(31, 164, 322, 10, 0x242d39);
    c.t(detail, 39, 166, 1, ICE);
    for (id, x, label) in [
        (KEY_ROW, 31, "КЛАВИШИ"),
        (RESET_ROW, 141, "ENTER: СБРОС"),
        (ACCESS_ROW, 251, "ДОСТУПНОСТЬ"),
    ] {
        let active = selected == id;
        c.r(x, 177, 102, 15, if active { 0x51404a } else { STEEL });
        c.border(x, 177, 102, 15, if active { GOLD } else { 0x736064 });
        c.t(label, x + 7, 182, 1, if active { PAPER } else { MUTE });
    }
    let assigned;
    let footer = if save_error {
        "НЕ СОХРАНИЛОСЬ. ПРЕЖНИЕ ПАРАМЕТРЫ НЕ ИЗМЕНЕНЫ."
    } else if let Some(keys) = controls {
        let key = |a| key_label(keys.binding(a).primary);
        assigned = format!(
            "{}/{} ВЫБОР / {}/{} ЗНАЧЕНИЕ / ENTER / ESC",
            key(Action::MenuUp),
            key(Action::MenuDown),
            key(Action::MenuLeft),
            key(Action::MenuRight)
        );
        &assigned
    } else {
        "↑↓ ВЫБОР / ←→ ЗНАЧЕНИЕ / ENTER / ESC НАЗАД"
    };
    c.fit(
        footer,
        31,
        197,
        54,
        if save_error { 0xf0a28c } else { PAPER },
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
            let start = ((TOP as usize + index * HEIGHT as usize) * W as usize) * 4;
            let end = start + HEIGHT as usize * W as usize * 4;
            assert_ne!(out[start..end], baseline[start..end], "row {index}");
            assert_eq!(out[..start], baseline[..start], "above row {index}");
            assert_eq!(out[end..], baseline[end..], "below row {index}");
        }
        let reset_border = ((177 * W + 199) * 4) as usize;
        paint(&mut out, &original, RESET_ROW);
        assert_eq!(&out[reset_border..reset_border + 4], &[239, 180, 109, 255]);
    }
}
