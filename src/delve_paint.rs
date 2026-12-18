// SPDX-License-Identifier: GPL-3.0-only
//! Hardware-inspired pixel readout and top-down mining chambers.
use crate::font;
#[path = "ranged_signal_paint.rs"]
mod ranged_signal_paint;
#[path = "ranged_threadwork_paint.rs"]
mod ranged_threadwork_paint;
#[path = "ranged_clearance_paint.rs"]
mod ranged_clearance_paint;

#[path = "pair_panel.rs"]
pub mod pair_panel;
use sparkshaft::{
    delve::{Mode, Run, SPELL_DESC, SPELL_NAMES, WEAPON_NAMES},
    delve_build::{CHIP_COUNT, CHIPS, RANKS},
    delve_layout::{self, Rect},
};

#[path = "bench_grid_paint.rs"]
pub(crate) mod bench_grid_paint;
#[path = "blueprint_browser_paint.rs"]
pub(crate) mod blueprint_browser_paint;

const W: i32 = 384;
const H: i32 = 216;
type C = u32;
const INK: C = 0x100e19;
const DARK: C = 0x191724;
const MUTE: C = 0xa7a1a1;
const PAPER: C = 0xffeed3;
const GOLD: C = 0xffc478;
const ICE: C = 0x8ce9e7;
const RED: C = 0xff7468;
const VIOLET: C = 0xd4a5ff;
const ROUTE: [C; 3] = [ICE, RED, GOLD];
use crate::controls::{Action as BindingAction, Controls, quick_key, SPELL_ACTIONS};
const SPELL_HUD: [&str; 5] = ["ОТБОЙ", "МАЯК", "ПРИЗМА", "СТЯЖКА", "РЕСТАРТ"];
const MODULE_TONES: [C; 10] = [
    ICE, GOLD, VIOLET, 0x82b9ff, 0x6cbda3, 0xe29dc5, RED, 0xffd49a, 0xff9a64, 0xa9a2ff,
];
const THEMES: [[C; 7]; 4] = [
    [
        0x33262e, 0x44333b, 0x221b28, 0x5d4650, 0x725556, 0xc45d57, 0xffa777,
    ],
    [
        0x22363d, 0x2d4750, 0x162732, 0x38575c, 0x45646b, 0x54aeb3, 0x9de8d0,
    ],
    [
        0x463632, 0x574139, 0x29212a, 0x755446, 0x8b674b, 0xc68a55, 0xffc77d,
    ],
    [
        0x312c42, 0x423753, 0x1e1a31, 0x574865, 0x69597c, 0x9a6fba, 0xeab6fc,
    ],
];
struct Canvas<'a>(&'a mut [u8]);
impl Canvas<'_> {
    fn r(&mut self, x: i32, y: i32, w: i32, h: i32, c: C) {
        if w <= 0 || h <= 0 {
            return;
        }
        if crate::hi_canvas::is_native(self.0) {
            use crate::hi_canvas::{Canvas, SCALE};
            Canvas::new(self.0).rect(x * SCALE, y * SCALE, w * SCALE, h * SCALE, c);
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
    fn line(&mut self, a: (i32, i32), b: (i32, i32), col: C, dash: bool) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let n = dx.abs().max(dy.abs()).max(1);
        for i in 0..=n {
            if !dash || i % 6 < 3 {
                self.p(a.0 + dx * i / n, a.1 + dy * i / n, col);
            }
        }
    }
    fn circle(&mut self, x: i32, y: i32, r: i32, col: C, dashed: bool) {
        let r = r.clamp(1, 90);
        for b in -r..=r {
            let a = ((r * r - b * b) as f32).sqrt().round() as i32;
            if !dashed || b.rem_euclid(5) < 3 {
                self.p(x + a, y + b, col);
                self.p(x - a, y + b, col);
            }
        }
        for a in -r..=r {
            let b = ((r * r - a * a) as f32).sqrt().round() as i32;
            if !dashed || a.rem_euclid(5) < 3 {
                self.p(x + a, y + b, col);
                self.p(x + a, y - b, col);
            }
        }
    }
    fn t(&mut self, s: &str, x: i32, y: i32, scale: i32, col: C) {
        if crate::hi_canvas::is_native(self.0) {
            font::label(self.0, s, x, y, scale, col);
            return;
        }
        for (i, ch) in s.chars().flat_map(char::to_uppercase).enumerate() {
            for (j, m) in font::glyph(ch).into_iter().enumerate() {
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
    fn center(&mut self, s: &str, x: i32, y: i32, scale: i32, c: C) {
        self.t(
            s,
            x - (s.chars().count() as i32 * 6 * scale - 1) / 2,
            y,
            scale,
            c,
        );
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
    fn wrap(&mut self, s: &str, x: i32, y: i32, n: usize, lines: usize, c: C) {
        let mut line = String::new();
        let mut row = 0;
        for word in s.split_whitespace() {
            if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > n {
                self.fit(&line, x, y + row * 9, n, c);
                line.clear();
                row += 1;
            }
            if row >= lines as i32 {
                return;
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        if !line.is_empty() {
            self.fit(&line, x, y + row * 9, n, c);
        }
    }
    fn dim(&mut self) {
        for p in self.0.chunks_exact_mut(4) {
            for rgb in &mut p[..3] {
                *rgb = (*rgb as u16 * 3 / 8) as u8;
            }
        }
    }
    fn plate(&mut self, x: i32, y: i32, w: i32, h: i32, col: C) {
        if w >= 100 && h >= 65 && crate::hi_canvas::is_native(self.0) {
            self.r(x - 3, y + 3, w + 5, h + 2, INK);
            self.r(x, y, w, h, col);
            self.r(x + 1, y + 1, w - 2, h - 2, 0x151d27);
            self.r(x + 2, y + 2, w - 4, h - 4, 0x202c3b);
            font::brushed_face(self.0, x + 2, y + 2, w - 4, h - 4, 0x202c3b);
            font::seam(self.0, x, y, w, h, 0xe7b286, 0x6a483d);
            for u in [x + 5, x + w - 6] {
                for v in [y + 5, y + h - 6] {
                    font::bolt(self.0, u, v);
                }
            }
            return;
        }
        self.r(x - 3, y + 3, w + 5, h + 2, INK);
        self.r(x, y, w, h, DARK);
        self.border(x, y, w, h, col);
        self.r(x + 1, y + 1, w - 2, 2, 0x352a36);
        for x in [x + 3, x + w - 5] {
            self.r(x, y + 4, 2, 2, col);
            self.r(x, y + h - 5, 2, 2, col);
        }
    }
}
fn mix(a: C, b: C, num: u32, den: u32) -> C {
    let mut c = 0;
    for k in [0, 8, 16] {
        c |= ((((a >> k) & 255) * (den - num) + ((b >> k) & 255) * num) / den) << k;
    }
    c
}
fn code(x: i32, y: i32, z: usize) -> u32 {
    let k = (x as u32).wrapping_mul(79631)
        ^ (y as u32).wrapping_mul(56457)
        ^ (z as u32).wrapping_mul(33223);
    (k ^ (k >> 13)).wrapping_mul(0x136951b5) ^ (k >> 7)
}
fn gate(c: &mut Canvas<'_>, x: i32, y: i32, open: bool, col: C, t: u32) {
    if crate::hi_canvas::is_native(c.0) {
        crate::hi_environment::door(c.0, x, y, col, open, t, false);
        return;
    }
    c.r(x - 20, y + 13, 40, 4, INK);
    c.r(x - 17, y, 34, 14, 0x45323a);
    c.r(x - 15, y, 30, 3, 0x8c665e);
    c.r(x - 13, y + 3, 26, 12, INK);
    for a in [-15, 13] {
        c.r(x + a, y + 3, 3, 13, 0x745255);
        c.r(x + a, y + 4, 1, 9, 0xc6a090);
        c.p(x + a + 1, y + 12, col);
    }
    if open {
        c.r(x - 9, y + 10, 18, 3, mix(INK, col, 1, 3));
        c.r(x - 5, y + 11, 10, 1, col);
        for k in 0..4 {
            let yy = y + 4 + (t as i32 / 4 + k * 3).rem_euclid(10);
            c.p(x + (k * 7) % 17 - 8, yy, col);
        }
    } else {
        c.r(x - 12, y + 5, 24, 7, 0x49404a);
        for a in (-11..11).step_by(4) {
            c.r(x + a, y + 7, 2, 4, 0x75616a);
        }
        c.r(x - 3, y + 7, 6, 4, INK);
        c.r(x - 2, y + 8, 4, 2, col);
    }
}
fn terrain(c: &mut Canvas<'_>, zone: usize, room: usize, t: u32, open: Option<bool>) {
    if crate::hi_canvas::is_native(c.0) {
        crate::hi_environment::arena(c.0, zone, room);
        if let Some(open) = open {
            gate(c, 192, 46, open, if open { ICE } else { RED }, t);
        }
        return;
    }
    let [base, tile, soil, wall, face, metal, lamp] = THEMES[zone];
    c.r(0, 0, W, H, INK);
    c.r(4, 48, 376, 164, wall);
    c.r(8, 50, 368, 157, soil);
    c.r(14, 56, 356, 148, base);
    for j in 0..10 {
        let y = 57 + 15 * j;
        for i in 0..22 {
            let x = 16 + i * 16;
            let n = code(i + room as i32 * 2, j, zone);
            c.r(x, y, 15, 14, mix(base, tile, n % 5, 7));
            if n & 3 == 0 {
                c.r(x + 2 + (n % 10) as i32, y + 4, 2, 1, tile);
            }
            if n % 31 == 0 {
                c.line((x + 3, y + 2), (x + 8, y + 7), soil, false);
                c.line((x + 8, y + 7), (x + 6, y + 11), soil, false);
            }
        }
    }
    for yy in [79, 172] {
        for i in 0..3 {
            let xx = 35 + i * 136 + (room % 3) as i32 * 8;
            let grate = mix(soil, face, 2, 7);
            c.r(xx, yy, 27, 6, soil);
            c.border(xx, yy, 27, 6, grate);
            for k in (3..24).step_by(4) {
                c.r(xx + k, yy + 1, 2, 4, grate);
                c.p(xx + k + 1, yy + 1, mix(grate, metal, 1, 6));
            }
        }
    }
    for i in 0..22 {
        let x = 16 + i * 16;
        let y = if (i + zone as i32) % 3 == 0 { 51 } else { 52 };
        c.r(x, y, 15, 4, face);
        c.r(x, y, 14, 1, mix(face, lamp, 1, 5));
        c.r(x, 204, 15, 3, face);
    }
    for (x, y) in [(25, 62), (358, 62), (25, 197), (358, 197)] {
        for k in (3..12).rev() {
            let col = mix(base, lamp, (12 - k) as u32, 18);
            c.r(x - k, y - k / 2, 2 * k, k, col);
        }
        c.r(x - 3, y - 3, 6, 6, INK);
        c.r(x - 2, y - 2, 4, 3, metal);
        c.p(
            x,
            y - 1,
            if (t / 7 + x as u32) % 4 == 0 {
                PAPER
            } else {
                lamp
            },
        );
    }
    for x in [9, 373] {
        c.r(x, 55, 2, 146, face);
        for y in (58..203).step_by(14) {
            c.r(x, y, 2, 4, wall);
            c.p(x + 1, y, metal);
        }
    }
    if let Some(open) = open {
        gate(c, 192, 46, open, if open { ICE } else { RED }, t);
    }
    c.r(176, 197, 32, 1, wall);
    for x in (179..205).step_by(6) {
        c.r(x, 199, 3, 3, metal);
    }
}
fn cover(c: &mut Canvas<'_>, r: &Rect, zone: usize, n: usize) {
    let Rect { x, y, w, h } = *r;
    let [_, _, soil, wall, face, metal, lamp] = THEMES[zone];
    c.r(x + 3, y + 3, w + 2, h, soil);
    c.r(x, y, w, h, INK);
    c.r(x + 1, y + 1, w - 2, h - 2, wall);
    c.r(x + 2, y + 2, w - 4, (h - 7).max(1), face);
    c.r(x + 3, y + 2, w - 6, 1, mix(face, lamp, 1, 3));
    c.r(x + 2, y + h - 5, w - 4, 2, soil);
    if n % 3 == 0 && w > 12 && h > 10 {
        for row in (y + 5..y + h - 6).step_by(4) {
            c.r(x + 4, row, w - 8, 2, wall);
            c.r(x + 4, row, w - 8, 1, metal);
        }
    } else {
        for col in (x + 5..x + w - 5).step_by(8) {
            c.r(col, y + 5, 3, 1, metal);
            c.p(col, y + h - 6, metal);
        }
    }
}
fn miner(c: &mut Canvas<'_>, x: i32, y: i32, aim: (f32, f32), tick: u32, dash: bool, inv: bool) {
    crate::hi_actors::hero(c.0, x, y, aim, tick, dash, inv, false);
}

fn enemy(
    c: &mut Canvas<'_>,
    x: i32,
    y: i32,
    kind: u8,
    flash: bool,
    weak: bool,
    marked: bool,
    t: u32,
) {
    crate::bestiary_paint::draw(
        c.0,
        kind,
        x,
        y,
        t,
        false,
        if flash { 5 } else { 0 },
        if weak { 5 } else { 0 },
        marked,
    );
}

fn hud(c: &mut Canvas<'_>, r: &Run, controls: Option<&Controls>) {
    let dispatcher = r.guardian_trial.is_some()
        || r.guardian_wave_b_trial.is_some()
        || r.guardian_wave_c_trial.is_some()
        || r.guardian_program.is_some();
    c.r(0, 0, W, 45, INK);
    c.r(0, 44, W, 1, 0x684958);
    c.t("ИСКРОШАХТА", 10, 7, 1, GOLD);
    c.fit(r.layout.title, 10, 19, 25, PAPER);
    c.t(
        if r.layout.boss {
            "БОСС"
        } else if r.layout.rest {
            "ПРИВАЛ"
        } else {
            "КОНТУР"
        },
        10,
        32,
        1,
        ROUTE[r.route.min(2) as usize],
    );
    if r.max_hp() > 10 {
        c.t(&format!("{}/{}", r.hp, r.max_hp()), 170, 7, 1, PAPER);
        c.r(207, 7, 38, 7, 0x482733);
        c.r(
            208,
            8,
            36 * i32::from(r.hp.min(r.max_hp())) / i32::from(r.max_hp()),
            5,
            RED,
        );
    } else {
        for i in 0..r.max_hp() as i32 {
            let col = if i < r.hp as i32 { RED } else { 0x482733 };
            let x = 170 + i * 8;
            c.r(x, 8, 7, 5, col);
            c.r(x + 1, 7, 5, 7, col);
            if i < r.hp as i32 {
                c.r(x + 1, 8, 2, 1, PAPER);
            }
        }
    }
    c.t("РЫВОК", 170, 19, 1, MUTE);
    c.r(206, 19, 37, 7, 0x343042);
    let st = (r.stamina.clamp(0.0, 100.0) * 0.35) as i32;
    c.r(207, 20, st, 5, if r.stamina < 35.0 { GOLD } else { ICE });
    let room_text = if dispatcher {
        "ИСП.".into()
    } else if r.endless_floor > 0 {
        format!("Э{:04}", r.endless_floor.min(9999))
    } else if let Some(i) = r.trial {
        if i == sparkshaft::story_expeditions::STORY_TRIAL {
            "СЮЖЕТ".into()
        } else if i >= 7 {
            format!("УРОК {}", i - 6)
        } else {
            format!("СТРАЖ {}", i + 1)
        }
    } else if r.contract.is_some() {
        "КОНТР.".into()
    } else {
        format!("{:02}/48", r.room + 1)
    };
    c.t(&room_text, 254, 7, 1, PAPER);
    if let Some(tool) = r.selected_melee() {
        crate::melee_paint::draw(c.0, tool, (309., 11.), (1., 0.));
        c.fit(tool.spec().name, 326, 7, 9, GOLD);
    } else {
        crate::ui_icons::draw(
            c.0,
            crate::ui_icons::Icon::Gun(r.active_gun_id()),
            315,
            7,
            1,
            false,
        );
        c.fit(
            sparkshaft::gun_catalog::GUNS[r.active_gun_id()].name,
            326,
            7,
            9,
            GOLD,
        );
    }
    c.t(
        &format!("МОДУЛИ {:02}", r.build.owned_count()),
        254,
        19,
        1,
        ICE,
    );
    c.t(
        if r.selected_melee().is_some() {
            "БЛИЖ."
        } else {
            quick_key(controls, BindingAction::SwitchWeapon)
        },
        350,
        19,
        1,
        MUTE,
    );
    for (slot, active) in r.hero.worn.iter().enumerate() {
        if let Some(i) = active {
            crate::ui_icons::draw(
                c.0,
                crate::ui_icons::Icon::Artifact(*i),
                326 + slot as i32 * 10,
                19,
                1,
                false,
            );
        }
    }

    if dispatcher {
        let hint = if let Some(e) = r.guardian_program {
            if e.lock_ready() {
                sparkshaft::delve::guardian_programs::protocol(e.key).map_or(
                    "ПЕРЕДЫШКА",
                    |q| {
                        use sparkshaft::delve::guardian_programs::Seal;
                        if q.seal == Seal::Sequence && q.third.is_some() {
                            "ТРИ ФАЗЫ ПРОЙДЕНЫ"
                        } else {
                            q.seal.hint()
                        }
                    },
                )
            } else {
                e.cue.map_or("АРХИВ ИСПЫТАНИЙ", |c| c.kind.instruction())
            }
        } else if let Some(trial) = r.guardian_wave_c_trial {
            trial.id.plan().hint
        } else if let Some(trial) = r.guardian_wave_b_trial {
            match trial.id {
                sparkshaft::delve::guardian_wave_b::GuardianB::Sluice => "ДВА ПРОХОДА В ЗАСЛОНКАХ",
                sparkshaft::delve::guardian_wave_b::GuardianB::Deflector => {
                    "УЙДИ СО СПИЦЫ ИЛИ ЗА УКРЫТИЕ"
                }
                sparkshaft::delve::guardian_wave_b::GuardianB::Polar => {
                    "ЗЕЛЁНЫЙ КРУГ: СЛЕДУЮЩАЯ ЗАЩИТА"
                }
                sparkshaft::delve::guardian_wave_b::GuardianB::Collector => {
                    "F У ГРОМООТВОДА ДО РАЗРЯДА"
                }
            }
        } else if let Some(trial) = r.guardian_trial {
            match trial.id {
                sparkshaft::delve::guardian_trials::TrialId::Ground => {
                    "F У ЗАЗЕМЛИТЕЛЯ В ПЕРЕДЫШКУ"
                }
                sparkshaft::delve::guardian_trials::TrialId::Echo => "F У ПУЛЬТОВ ПО ПОРЯДКУ",
                _ => "УКЛОНИСЬ И АТАКУЙ В ПЕРЕДЫШКУ",
            }
        } else {
            "ИСПЫТАНИЕ"
        };
        c.fit(hint, 72, 32, 36, PAPER);
        if let Some(e) = r.guardian_program
            && let Some((total, active, clear)) = e.protocol_progress()
        {
            for i in 0..total {
                let x = 280 + i as i32 * 8;
                let cleared = clear & (1 << i) != 0 || !e.sealed;
                c.r(
                    x,
                    32,
                    6,
                    6,
                    if cleared {
                        ICE
                    } else if active == i {
                        GOLD
                    } else {
                        MUTE
                    },
                );
                if !cleared {
                    c.r(x + 1, 33, 4, 4, INK);
                }
            }
            c.t(
                if e.sealed {
                    "БРОНЯ"
                } else {
                    "ОТКРЫТ"
                },
                308,
                32,
                1,
                if e.sealed { GOLD } else { ICE },
            );
        }
        return;
    }
    for i in 0..48 {
        let x = 72 + i * 6 + i / 12 * 3;
        let col = if i == r.room as i32 {
            PAPER
        } else if i < r.room as i32 {
            ICE
        } else if (i + 1) % 12 == 0 {
            0xa26469
        } else {
            0x3e344a
        };
        c.r(x, 32, 4, if (i + 1) % 12 == 0 { 7 } else { 4 }, col);
    }
}
fn heading(c: &mut Canvas<'_>, s: &str, t: &str, col: C) {
    c.center(s, 192, 50, 2, col);
    c.center(t, 192, 69, 1, PAPER);
    c.r(35, 81, 314, 1, 0x53404b);
    for x in [35, 347] {
        c.r(x, 80, 2, 3, col);
    }
}
fn progress_marks(c: &mut Canvas<'_>, r: &Run) {
    let mut active = 0;
    for (i, on) in r.build.owned.iter().enumerate() {
        if *on {
            active += 1;
            let col = [ICE, GOLD, VIOLET, RED][(CHIPS[i].tier - 1).min(3)];
            c.r(43 + (active - 1) * 4, 180, 3, 4, col);
        }
    }
}
fn gun_model(r: &Run, with: Option<usize>) -> crate::forge_visual::DisplayGun {
    let mut ranks = r.build.stats().levels;
    if let Some(chip) = with.and_then(|i| CHIPS.get(i)) {
        ranks[chip.effect as usize] = chip.tier as u8;
    }
    let (part, relic, pattern_marks, relic_marks) =
        r.active_gun().map_or((None, None, 0, 0), |g| {
            let other = g.patterns & !(1 << g.weapon.index());
            (
                (other != 0).then(|| other.trailing_zeros() as u8),
                (g.relics != 0).then(|| g.relics.trailing_zeros() as u8),
                other,
                g.relics,
            )
        });
    crate::forge_visual::DisplayGun {
        frame: r.weapon,
        ranks,
        part,
        relic,
        pattern_marks,
        relic_marks,
        tick: r.tick,
    }
}

fn workshop(c: &mut Canvas<'_>, r: &Run) {
    use sparkshaft::{
        supercraft::{MASTERWORKS, master_synergies},
    };
    c.dim();
    c.plate(17, 42, 350, if r.master_menu { 153 } else { 162 }, ICE);
    if r.master_menu {
        let q = &MASTERWORKS[r.master_sel];
        c.center("СВЕРХКРАФТ", 192, 51, 2, ICE);
        c.center(
            &format!("{}/3 / {}", r.master_sel + 1, q.name),
            192,
            73,
            1,
            GOLD,
        );
        c.wrap(q.desc, 37, 93, 49, 2, PAPER);
        let b = master_synergies(r.master_sel, &r.build);
        c.wrap(q.need, 37, 118, 49, 2, if b[0] && b[1] { ICE } else { RED });
        let parts = r.master_stock.relics;
        c.center(
            &format!(
                "РЕЛИКВИИ {} / {} / {} / {}   ·   РУБЕЖ {}",
                parts[0], parts[1], parts[2], parts[3], q.depth
            ),
            192,
            144,
            1,
            PAPER,
        );
        c.center(
            if r.master_stock.recipes & (1 << r.master_sel) == 0 {
                "ЧЕРТЁЖ ПРОДАЁТ ГРИГ В ГОРОДЕ"
            } else if r.bench_notice == 6 {
                "НЕ СОШЛИСЬ РЕЛИКВИИ, СИНЕРГИИ ИЛИ ГЛУБИНА"
            } else if r.bench_notice == 5 {
                "УЖЕ СОБРАНО НА ЭТОЙ ПУШКЕ"
            } else {
                "ПО ОДНОЙ РЕЛИКВИИ. МОДУЛИ НЕ ТРАТЯТСЯ."
            },
            192,
            161,
            1,
            ICE,
        );
        c.center("1-3 / СТРЕЛКИ · ENTER СОБРАТЬ · F НАЗАД", 192, 178, 1, GOLD);
    } else {
        blueprint_browser_paint::draw(c,r);
    }
}
fn slot_name(r: &Run, slot: usize) -> &str {
    r.fusion.slots[slot].map_or("ПУСТО", |g| {
        let frame = g.weapon.index();
        sparkshaft::gun_catalog::GUNS
            .get(r.gun_ids[frame] as usize)
            .map_or(WEAPON_NAMES[frame], |spec| spec.name)
    })
}

fn smith(c: &mut Canvas<'_>, r: &Run, reduced: bool) {
    if r.atelier || r.master_menu {
        workshop(c, r);
        return;
    }
    if r.run_seed != 0 && r.bench_burst == 0 && r.fusion.remaining() > 0 {
        bench_grid_paint::draw(c, r);
        return;
    }
    c.dim();
    let remaining = r.fusion.remaining();
    let col = if r.bench_burst > 0 { ICE } else { GOLD };
    c.plate(17, 42, 350, 155, col);
    c.center("МЕДНЫЙ ВЕРСТАК", 192, 51, 2, col);
    c.center(&format!("ЗАРЯДОВ {}/3", remaining), 192, 70, 1, PAPER);
    c.r(145, 82, 1, 86, 0x76504d);
    let pulse = if reduced && r.bench_burst > 0 {
        if r.bench_burst > 35 { 45 } else { 23 }
    } else {
        r.bench_burst
    };
    if crate::hi_canvas::is_native(c.0) {
        crate::hi_environment::workbench(
            c.0,
            82,
            122,
            remaining,
            if reduced { 0 } else { r.tick },
            pulse,
        );
    } else {
        crate::forge_bench_art::draw(
            c.0,
            82,
            122,
            remaining,
            if reduced { 0 } else { r.tick },
            pulse,
        );
    }
    if r.bench_burst > 0 {
        c.t(
            if r.bench_burst > 35 {
                "ДАВЛЕНИЕ РАСТЁТ"
            } else {
                "КОРПУС РАЗЛЕТЕЛСЯ"
            },
            160,
            112,
            1,
            ICE,
        );
        c.t("СЛИЯНИЕ СОХРАНЕНО", 160, 129, 1, PAPER);
    } else if remaining == 0 {
        c.t("ВЕРСТАК ИСЧЕРПАН", 160, 112, 1, ICE);
        c.t("ВСЁ СОБРАННОЕ У ТЕБЯ", 160, 129, 1, PAPER);
    } else {
        let held = r.fusion.held_relics();
        let free = r.fusion.slots.iter().any(Option::is_none);
        let labels = [
            "СЛИТЬ ДВЕ ПУШКИ",
            "ВПАЯТЬ КОЛЬЦО",
            "ВПАЯТЬ ПЕЧАТЬ",
            "ВПАЯТЬ ИСКРУ",
            if r.run_seed == 0 {
                "ОБМЕНЯТЬ С РЕЗЕРВОМ"
            } else {
                "ЗАПАСНАЯ ПУШКА: ЯЩИК"
            },
            "НОВАЯ ПУШКА",
            "СВЕРХКРАФТ",
        ];
        let ready = [
            !free,
            held & 1 != 0,
            held & 2 != 0,
            held & 4 != 0,
            r.run_seed == 0
                && r.fusion.reserve().is_some()
                && (free
                    || r.active_gun()
                        .is_some_and(|g| g.patterns.count_ones() == 1 && g.relics == 0)),
            true,
            true,
        ];
        for (i, label) in labels.into_iter().enumerate() {
            let y = 83 + i as i32 * 12;
            let focus = i == r.bench_cursor;
            if focus {
                c.r(153, y - 2, 202, 12, 0x40313d);
            }
            c.t(
                &format!("{} {}", i + 1, label),
                159,
                y,
                1,
                if focus {
                    GOLD
                } else if ready[i] {
                    PAPER
                } else {
                    MUTE
                },
            );
            if !ready[i] {
                c.t("X", 343, y, 1, RED);
            }
        }
    }
    let keep = r
        .fusion
        .slots
        .iter()
        .position(|g| g.is_some_and(|g| g.weapon.index() == r.weapon))
        .unwrap_or(0);
    for slot in 0..2 {
        let y = 82 + slot as i32 * 11;
        c.fit(
            &format!(
                "{} {}",
                if slot == keep {
                    "ОСНОВА"
                } else {
                    "ДОНОР"
                },
                slot_name(r, slot)
            ),
            29,
            y,
            18,
            if slot == keep { GOLD } else { PAPER },
        );
    }
    let line = match r.bench_notice {
        1 => "СОБРАНО",
        2 => "НУЖНА РЕЛИКВИЯ",
        3 => "НЕ ХВАТАЕТ ДЕТАЛИ. ЗАРЯД НЕ ПОТРАЧЕН.",
        _ if r.bench_cursor == 0 => "ОСНОВА ОСТАНЕТСЯ. ДОНОР ДОБАВИТ ЗАЛП И РЕЛИКВИИ.",
        _ => "РЕЛИКВИЯ ДОБАВЛЯЕТСЯ К ОСНОВЕ, НЕ ЗАМЕНЯЯ ДРУГИЕ.",
    };
    gun_model(r, None).rail(c.0, 41, 151);
    c.center(
        line,
        192,
        168,
        1,
        if r.bench_notice >= 2 { RED } else { PAPER },
    );
    c.center(
        if r.bench_burst > 0 {
            "АВАРИЙНЫЙ СБРОС ДАВЛЕНИЯ"
        } else if remaining == 0 {
            "ENTER / F НАЗАД"
        } else {
            "TAB ОСНОВА / ENTER СОБРАТЬ / F НАЗАД"
        },
        192,
        184,
        1,
        ICE,
    );
}

fn draft(c: &mut Canvas<'_>, r: &Run, controls: Option<&Controls>) {
    c.dim();
    c.plate(21, 43, 342, 153, ICE);
    heading(
        c,
        "МОДУЛИ",
        "МОДУЛИ СКЛАДЫВАЮТСЯ. НИЧЕГО НЕ ЗАМЕНЯЕТСЯ.",
        ICE,
    );
    if let Some(spell) = r.last_spell_reward.filter(|&i| i < SPELL_NAMES.len()) {
        c.r(28, 66, 330, 13, DARK);
        c.center(
            &format!(
                "{} {} / {}",
                quick_key(controls, SPELL_ACTIONS[spell]), SPELL_NAMES[spell], SPELL_DESC[spell]
            ),
            192,
            70,
            1,
            ICE,
        );
    }
    for n in 0..3 {
        let x = 32 + n * 108;
        let focus = r.selected == n as usize;
        let col = if focus { GOLD } else { 0x806980 };
        c.plate(x, 87, 104, 75, col);
        c.r(x + 5, 92, 10, 9, if focus { GOLD } else { 0x4f3c55 });
        c.t(
            &(n + 1).to_string(),
            x + 8,
            93,
            1,
            if focus { INK } else { PAPER },
        );
        if let Some(i) = r.offers[n as usize] {
            let item = &CHIPS[i];
            c.t(&format!("РАНГ {}/{}", item.tier, RANKS), x + 20, 93, 1, col);
            let family_col = MODULE_TONES[item.effect as usize];
            c.fit(
                item.name,
                x + 6,
                107,
                15,
                if focus { PAPER } else { family_col },
            );
            c.r(x + 7, 155, 90, 1, 0x463c50);
            for index in 0..RANKS {
                c.r(
                    x + 7 + (index as i32) * 15,
                    154,
                    11,
                    2,
                    if index < item.tier {
                        family_col
                    } else {
                        0x3e344a
                    },
                );
            }
            c.wrap(item.desc, x + 6, 119, 15, 3, MUTE);
            if r.active_gun_id() < 3 {
                gun_model(r, Some(i)).draw(c.0, ((x + 55) as f32, 143.), (1., 0.), 0.74, false);
            } else {
                crate::gun_texture::draw(
                    c.0,
                    r.active_gun_id(),
                    ((x + 55) as f32, 143.),
                    (1., 0.),
                    0.74,
                    r.tick,
                    r.active_gun().map_or(0, |g| g.relics),
                );
            }
        } else {
            c.t("НЕТ МОДУЛЯ", x + 7, 107, 1, MUTE);
        }
    }
    c.t("СОБРАНО", 38, 168, 1, ICE);
    c.t(
        &format!("{}/{}", r.build.owned_count(), CHIP_COUNT),
        87,
        168,
        1,
        PAPER,
    );
    c.t("1-3 / СТРЕЛКИ, ENTER", 224, 168, 1, GOLD);
    if let Some(hint) = r
        .offers
        .get(r.selected)
        .copied()
        .flatten()
        .and_then(|i| r.build.synergy_hint(i))
    {
        c.t("СИНЕРГИЯ", 37, 181, 1, GOLD);
        c.fit(hint, 93, 181, 41, PAPER);
    } else {
        progress_marks(c, r);
    }
}
#[path = "stormwork_cues.rs"]
mod stormwork_cues;

fn hazard_tiles(c: &mut Canvas<'_>, r: &Run) {
    for h in &r.hazards {
        if h.warn == 0 && h.active == 0 {
            continue;
        }
        let (x, y) = (h.x as i32, h.y as i32);
        let radius = h.radius.round() as i32;
        let edge = match h.kind {
            0 => GOLD,
            1 => PAPER,
            2 => VIOLET,
            _ => ICE,
        };
        let live = h.active > 0;
        let fill = mix(DARK, edge, if live { 5 } else { 2 }, 9);
        if h.kind == 2 {
            let gap = r
                .workshop_i_gap()
                .filter(|(center, _)| (*center - h.x).abs() < 0.25);
            let in_gap = |v: i32| {
                gap.is_some_and(|(_, y)| {
                    (v as f32 - y).abs() <= sparkshaft::delve::masterwork_i::GAP_HALF
                })
            };
            for y in 62..196 {
                if in_gap(y) {
                    continue;
                }
                for xx in x - radius..=x + radius {
                    if (xx + y * 2).rem_euclid(if live { 5 } else { 9 }) == 0 {
                        c.p(xx, y, fill);
                    }
                }
            }
            for e in [x - radius, x + radius] {
                if let Some((_, y)) = gap {
                    let start = (y - sparkshaft::delve::masterwork_i::GAP_HALF).ceil() as i32;
                    let end = (y + sparkshaft::delve::masterwork_i::GAP_HALF).floor() as i32;
                    c.line((e, 61), (e, (start - 1).max(61)), edge, !live);
                    c.line((e, (end + 1).min(196)), (e, 196), edge, !live);
                } else {
                    c.line((e, 61), (e, 196), edge, !live);
                }
            }
            c.center("!", x, 72, 1, edge);
        } else {
            for yy in (y - radius).max(62)..=(y + radius).min(196) {
                for xx in x - radius..=x + radius {
                    if (xx - x).pow(2) + (yy - y).pow(2) <= radius.pow(2)
                        && (xx + yy * 3).rem_euclid(if live { 5 } else { 9 }) == 0
                    {
                        c.p(xx, yy, fill);
                    }
                }
            }
            c.circle(x, y, radius, edge, !live);
            match h.kind {
                1 => {
                    for dx in [-5, 0, 5] {
                        c.line((x + dx - 1, y + 5), (x + dx + 2, y - 5), edge, !live);
                    }
                }
                3 => {
                    for d in [-1, 1] {
                        c.line((x + d * 11, y - 4), (x + d * 5, y), edge, false);
                        c.line((x + d * 11, y + 4), (x + d * 5, y), edge, false);
                    }
                }
                _ => c.center("!", x, y - 3, 1, edge),
            }
        }
    }
}

fn arena_props(c: &mut Canvas<'_>, r: &Run) {
    for (a,b) in r.workshop_staples() {
        for (x,y) in [a,b] {
            let (x,y)=(x.round() as i32,y.round() as i32);
            c.r(x-1,y-2,3,1,0xf3deb8);
            c.r(x-1,y+2,3,1,0xf3deb8);
            c.p(x-2,y,0xa99779);
            c.p(x+2,y,0xa99779);
        }
    }
    if let Some(((x,y),watched))=r.workshop_trap() {
        let (x,y)=(x.round() as i32,y.round() as i32);
        c.r(x-4,y+3,9,2,0x765a45);
        c.r(x-2,y+1,5,2,0xffd09e);
        if watched {
            c.line((x-5,y-3),(x,y-8),0xffd09e,false);
            c.line((x,y-8),(x+5,y-3),0xffd09e,false);
        } else {
            c.p(x,y-2,0x8c725b);
        }
    }
    if let Some((at, origin, remaining)) = r.structure_pin() {
        let (x,y) = (at.0.round() as i32, at.1.round() as i32);
        c.r(x-4,y-4,9,2,0xf6d99d);
        c.r(x-2,y-2,5,4,0x6b574c);
        let (x,y) = (origin.0.round() as i32, origin.1.round() as i32);
        c.p(x-5,y+11,0xf6d99d);
        c.p(x+5,y+11,0xf6d99d);
        c.r(x-4,y+11,(i32::from(remaining)+11)/12,1,0xf6d99d);
    }
    for ((x,y), open) in r.structure_layers() {
        let (x,y)=(x.round() as i32,y.round() as i32);
        if open {
            c.r(x-3,y-2,2,5,0xaae5ee);
            c.r(x+2,y-2,2,5,0xaae5ee);
        } else {
            c.r(x-3,y,7,1,0x4d8293);
        }
    }
    if let Some(n) = r.cadence_next() {
        let (x, y) = (r.px.round() as i32 - 4, r.py.round() as i32 + 12);
        for i in 0..3 {
            c.r(x + i * 3, y, 2, 2, if i + 1 == i32::from(n) { 0xbcf1dd } else { 0x374950 });
        }
    }
    for (a, b) in r.cadence_stride_guides() {
        let (ax,ay,bx,by)=(a.0.round() as i32,a.1.round() as i32,b.0.round() as i32,b.1.round() as i32);
        c.line((ax,ay),(bx,by),0xffe0aa,true);
        c.p(ax,ay-2,0xffe0aa); c.p(ax,ay+2,0xffe0aa);
        c.p(bx,by-2,0xffe0aa); c.p(bx,by+2,0xffe0aa);
    }
    for (a, b) in r.cadence_tails() {
        let (a, b) = ((a.0.round() as i32, a.1.round() as i32), (b.0.round() as i32, b.1.round() as i32));
        c.line(a, b, 0xb4dbf4, false);
        if crate::hi_canvas::is_native(c.0) {
            c.line((a.0, a.1 + 1), (b.0, b.1 + 1), 0x608ab3, true);
        }
    }
    for ((x, y), visible) in r.cadence_sight() {
        let (x, y) = (x.round() as i32, y.round() as i32);
        let col = if visible { 0xadebf1 } else { 0x475e6b };
        c.p(x - 3, y, col); c.p(x + 3, y, col);
        if visible { c.p(x, y - 3, col); c.p(x, y + 3, col); }
    }
    if let Some(s) = r.work_stroke() {
        let a = (s.a.0.round() as i32, s.a.1.round() as i32);
        let b = (s.b.0.round() as i32, s.b.1.round() as i32);
        c.line(a, b, 0xffc4a1, false);
        c.line((a.0, a.1 + 1), (b.0, b.1 + 1), 0xbd9380, false);
    }
    if let Some((at, rad)) = r.work_ring() {
        c.circle(
            at.0.round() as i32,
            at.1.round() as i32,
            i32::from(rad),
            0xf3c4e3,
            false,
        );
    }
    if let Some((via, goal)) = r.work_corner() {
        let a = (via.0.round() as i32, via.1.round() as i32);
        let b = (goal.0.round() as i32, goal.1.round() as i32);
        c.circle(a.0, a.1, 4, 0xcde4f4, false);
        c.line(a, b, 0xcde4f4, true);
    }
    for (at, d, l, rr, w) in r.work_frames() {
        let n = (-d.1, d.0);
        for (draw, sign) in [(l, -1.), (rr, 1.)] {
            if !draw {
                continue;
            }
            let x = (at.0 + n.0 * w * sign).round() as i32;
            let y = (at.1 + n.1 * w * sign).round() as i32;
            let h = ((d.0 * 4.).round() as i32, (d.1 * 4.).round() as i32);
            c.line((x - h.0, y - h.1), (x + h.0, y + h.1), 0xd9efbe, false);
        }
    }

    if let Some(q) = r.threshold_gate() {
        let (x, y) = (q.at.0.round() as i32, q.at.1.round() as i32);
        let n = (
            (-q.dir.1 * 10.).round() as i32,
            (q.dir.0 * 10.).round() as i32,
        );
        let d = ((q.dir.0 * 3.).round() as i32, (q.dir.1 * 3.).round() as i32);
        for sign in [-1, 1] {
            let at = (x + d.0 * sign, y + d.1 * sign);
            c.line(
                (at.0 - n.0, at.1 - n.1),
                (at.0 + n.0, at.1 + n.1),
                0xbef0d9,
                true,
            );
        }
    }
    if let Some(q) = r.threshold_prize() {
        let (x, y) = (q.at.0.round() as i32, q.at.1.round() as i32);
        c.circle(x, y, 6, 0xe2d3f3, false);
        c.r(x - 4, y - 1, 9, 3, 0xe2d3f3);
        c.r(x - 1, y - 4, 3, 9, 0xe2d3f3);
    }
    if let Some((x, y)) = r.threshold_flank() {
        let (x, y) = (x.round() as i32, y.round() as i32);
        c.circle(x, y, 5, 0xe9caeb, true);
        c.r(x - 1, y - 1, 3, 3, 0xe9caeb);
    }
    if r.threshold_sweep().is_some() {
        let (x, y) = (r.px.round() as i32, r.py.round() as i32);
        c.line((x - 7, y + 11), (x + 7, y + 11), 0xd6e8f2, false);
        c.line((x - 7, y + 11), (x - 4, y + 14), 0xd6e8f2, false);
        c.line((x + 7, y + 11), (x + 4, y + 14), 0xd6e8f2, false);
    }

    for (cue, color, round) in [
        (r.commitment_frost(), 0xc4f5fa, true),
        (r.commitment_brake(), 0xf2ddae, false),
    ] {
        if let Some(q) = cue {
            let (x, y) = (q.at.0.round() as i32, q.at.1.round() as i32);
            if round {
                c.circle(x, y, 10, color, true);
                c.line((x - 5, y + 4), (x + 5, y - 4), color, false);
            } else {
                c.plate(x - 6, y - 4, 12, 8, 0x594936);
                c.r(x - 3, y - 2, 6, 4, color);
            }
        }
    }
    if let Some(i) = r.commitment_orbit() {
        if let Some(e) = r.enemies.get(i).filter(|e| e.hp > 0) {
            let (x, y) = (e.x.round() as i32, e.y.round() as i32);
            c.circle(x, y, 21, 0xefcfef, true);
        }
    }
    if let Some((x, y)) = r.commitment_freeze() {
        let (x, y) = (x.round() as i32, y.round() as i32);
        c.r(x - 4, y - 6, 2, 12, 0xcbebf7);
        c.r(x + 3, y - 6, 2, 12, 0xcbebf7);
    }
    if let Some((a, b)) = r.commitment_valve() {
        let (x, y) = (a.0.round() as i32, a.1.round() as i32);
        let (u, v) = (b.0.round() as i32, b.1.round() as i32);
        c.line((x, y), (u, v), 0xf7b5a5, true);
        c.circle(u, v, 4, 0xf7b5a5, false);
    }
    if let Some(i) = r.commitment_school() {
        let (x, y) = (r.px.round() as i32, r.py.round() as i32);
        let col = [0xb79ae9, 0xf3987a, 0xc4f5fa, 0xf2ddae, 0xc1e6a4][usize::from(i).min(4)];
        c.r(x - 3, y + 12, 7, 2, col);
        c.r(x - 1, y + 10, 3, 6, col);
    }

    ranged_signal_paint::show(c.0, r);
    if let Some(q) = r.load_decoy() {
        let (x, y) = (q.at.0.round() as i32, q.at.1.round() as i32);
        c.plate(x - 4, y - 5, 9, 10, 0x435568);
        c.r(x - 2, y - 4, 5, 9, 0xd3eafb);
        c.r(x - 1, y - 9, 3, 4, 0xd3eafb);
    }
    if let Some(q) = r.load_relay() {
        let (x, y) = (q.at.0.round() as i32, q.at.1.round() as i32);
        c.circle(x, y, 7, 0xdfcff5, false);
        let d = (q.dir.0 * 9., q.dir.1 * 9.);
        c.line(
            (x + d.0.round() as i32, y + d.1.round() as i32),
            (x, y),
            0xdfcff5,
            false,
        );
    }
    if let Some((d, _)) = r.load_guard_memory() {
        let (x, y) = (r.px.round() as i32, r.py.round() as i32);
        let tip = (
            x + (d.0 * 14.).round() as i32,
            y + (d.1 * 14.).round() as i32,
        );
        c.circle(tip.0, tip.1, 3, 0xdeefb8, false);
        c.line((x, y), tip, 0xdeefb8, true);
    }
    for (at, d, radius, round) in r.load_footprints() {
        let (x, y) = (at.0.round() as i32, at.1.round() as i32);
        if round {
            c.circle(x, y, radius.round() as i32, 0xf3edb3, false);
        } else {
            let n = (
                (-d.1 * radius).round() as i32,
                (d.0 * radius).round() as i32,
            );
            c.line((x + n.0, y + n.1), (x - n.0, y - n.1), 0xd2e3f5, false);
        }
    }

    if let Some(at) = r.scissor_join() {
        let (x, y) = (at.0.round() as i32, at.1.round() as i32);
        c.line((x - 6, y - 4), (x, y), 0xd8f5bc, false);
        c.line((x - 6, y + 4), (x, y), 0xd8f5bc, false);
        c.circle(x + 1, y, 3, 0xd8f5bc, false);
    }
    for at in r.triangle_nails() {
        let (x, y) = (at.0.round() as i32, at.1.round() as i32);
        c.line((x - 4, y + 6), (x + 4, y + 6), 0xf6b4ae, false);
        c.r(x - 1, y + 5, 3, 4, 0xf6b4ae);
    }
    if let Some(t) = r.spatial_triangle() {
        let [a, b, d] = t.points.map(|p| (p.0.round() as i32, p.1.round() as i32));
        for (p, q) in [(a, b), (b, d), (d, a)] {
            c.line(p, q, 0xf6b4ae, true);
        }
    }
    if let Some(at) = r.steam_sample() {
        let (x, y) = (at.0.round() as i32, at.1.round() as i32);
        c.line((x - 4, y - 2), (x - 1, y + 2), 0xffcb9d, false);
        c.line((x + 4, y - 2), (x + 1, y + 2), 0xffcb9d, false);
    }

    if let Some(q) = r.kinetic_lift() {
        let (x, y) = (q.at.0.round() as i32, q.at.1.round() as i32);
        c.line((x + 9, y - 9), (x + 9, y + 9), 0xbcf6e9, false);
        for d in [-1, 1] {
            c.line((x + 6, y + d * 6), (x + 9, y + d * 10), 0xbcf6e9, false);
            c.line((x + 12, y + d * 6), (x + 9, y + d * 10), 0xbcf6e9, false);
        }
    }
    if let Some(q) = r.kinetic_cart() {
        let (x, y) = (q.at.0.round() as i32, q.at.1.round() as i32);
        c.plate(x - 7, y - 4, 14, 8, 0x725a46);
        c.line((x - 5, y - 2), (x + 5, y - 2), 0xf5d19f, false);
        c.r(x - 5, y + 3, 3, 2, 0x302941);
        c.r(x + 3, y + 3, 3, 2, 0x302941);
    }
    if let Some(at) = r.kinetic_crossed() {
        let (x, y) = (at.0.round() as i32, at.1.round() as i32);
        c.line((x - 5, y - 5), (x - 2, y - 2), 0xd1c5ef, false);
        c.line((x + 5, y - 5), (x + 2, y - 2), 0xd1c5ef, false);
        c.line((x - 5, y + 5), (x - 2, y + 2), 0xd1c5ef, false);
        c.line((x + 5, y + 5), (x + 2, y + 2), 0xd1c5ef, false);
    }
    if r.kinetic_steady() || r.kinetic_lining().is_some() {
        let (x, y) = (r.px.round() as i32, r.py.round() as i32);
        let col = if r.kinetic_steady() {
            0xc8e2f2
        } else {
            0xe1f3b8
        };
        c.r(x - 6, y + 11, 4, 2, col);
        c.r(x + 3, y + 11, 4, 2, col);
    }

    if let Some(p) = r.pressure_pad() {
        let (x, y) = (p.at.0.round() as i32, p.at.1.round() as i32);
        let along = (
            (-p.normal.1 * 7.).round() as i32,
            (p.normal.0 * 7.).round() as i32,
        );
        for d in [0, 3] {
            let at = (
                x + (p.normal.0 * d as f32).round() as i32,
                y + (p.normal.1 * d as f32).round() as i32,
            );
            c.line(
                (at.0 - along.0, at.1 - along.1),
                (at.0 + along.0, at.1 + along.1),
                0xe4ccff,
                false,
            );
        }
    }
    if let Some(t) = r.pressure_parry() {
        let (x, y) = (r.px.round() as i32, r.py.round() as i32);
        c.r(x - 8, y + 11, 17, 4, INK);
        c.r(x - 7, y + 12, (i32::from(t) * 14 / 76).max(1), 2, 0xe0f8c2);
    }
    if let Some((at, dir, time)) = r.pressure_pivot() {
        let (x, y) = (at.0.round() as i32, at.1.round() as i32);
        c.circle(x, y, 7, 0xffbaaa, false);
        let side = (-dir.1, dir.0);
        for d in [-1., 1.] {
            let from = (
                x + (side.0 * d * 7.).round() as i32,
                y + (side.1 * d * 7.).round() as i32,
            );
            let to = (
                x + (side.0 * d * 12.).round() as i32,
                y + (side.1 * d * 12.).round() as i32,
            );
            c.line(from, to, 0xffbaaa, false);
        }
        c.r(
            x - 5,
            y + 9,
            (i32::from(13u16.saturating_sub(time)) * 10 / 13).max(1),
            2,
            0xffbaaa,
        );
    }

    if let Some(m) = r.dial_anchor() {
        let (x, y) = (m.at.0.round() as i32, m.at.1.round() as i32);
        c.circle(x, y, 6, 0xd4edba, false);
        c.circle(x, y, 3, 0xd4edba, true);
        c.line((x - 4, y + 5), (x - 8, y + 9), 0xd4edba, false);
    }
    if let Some(m) = r.dial_source() {
        let (x, y) = (m.at.0.round() as i32, m.at.1.round() as i32);
        c.plate(x - 10, y - 9, 20, 5, INK);
        for j in [-7, 0, 7] {
            c.line((x + j - 2, y - 8), (x + j + 2, y - 8), 0xf4b1ce, false);
        }
        c.line((x, y - 4), (x, y - 1), 0xf4b1ce, false);
    }
    if let Some((m, active)) = r.dial_cone() {
        let (x, y) = (m.at.0.round() as i32, m.at.1.round() as i32);
        let len = if active { 44. } else { 21. };
        let edges = [-0.902f32, 0.902].map(|a| {
            let (si, co) = a.sin_cos();
            (
                x + ((m.dir.0 * co - m.dir.1 * si) * len).round() as i32,
                y + ((m.dir.0 * si + m.dir.1 * co) * len).round() as i32,
            )
        });
        for tip in edges {
            c.line((x, y), tip, 0xffaa80, false);
        }
    }

    if let Some((x, y)) = r.workshop_wire() {
        let (x, y) = (x.round() as i32, y.round() as i32);
        c.line((x - 8, y - 7), (x + 8, y - 7), 0xfbb0a4, false);
        c.line((x - 8, y - 7), (x - 8, y - 3), 0xfbb0a4, false);
        c.line((x + 8, y - 7), (x + 8, y - 3), 0xfbb0a4, false);
        c.r(x - 1, y - 12, 3, 7, 0xfbb0a4);
    }
    if let Some((x, y)) = r.workshop_key() {
        let (x, y) = (x.round() as i32, y.round() as i32);
        c.r(x - 6, y - 4, 13, 9, INK);
        c.circle(x - 3, y, 3, 0xd9edaf, false);
        c.r(x, y - 1, 6, 3, 0xd9edaf);
        c.r(x + 3, y + 1, 2, 3, 0xd9edaf);
    }
    if let Some((x, y)) = r.workshop_pilot() {
        let (x, y) = (x.round() as i32, y.round() as i32);
        c.line((x - 6, y - 5), (x - 6, y + 5), 0xb6ebf2, false);
        c.line((x + 6, y - 5), (x + 6, y + 5), 0xb6ebf2, false);
    }

    if let Some(m) = r.positional_curtain() {
        let (x, y) = (m.at.0.round() as i32, m.at.1.round() as i32);
        let d = ((m.dir.0 * 5.).round() as i32, (m.dir.1 * 5.).round() as i32);
        let n = (
            (-m.dir.1 * 11.).round() as i32,
            (m.dir.0 * 11.).round() as i32,
        );
        c.line((x + n.0, y + n.1), (x - n.0, y - n.1), 0xdfeda9, false);
        for t in [-1, 0, 1] {
            let u = (x + n.0 * t * 2 / 3, y + n.1 * t * 2 / 3);
            c.line(u, (u.0 + d.0, u.1 + d.1), 0xdfeda9, false);
        }
    }
    if let Some(dir) = r.positional_hub() {
        let at = (r.px.round() as i32, r.py.round() as i32);
        let h = ((dir.0 * 14.).round() as i32, (dir.1 * 14.).round() as i32);
        let tip = (at.0 + h.0, at.1 + h.1);
        c.circle(tip.0, tip.1, 4, 0xe5d4ab, false);
        c.line((at.0 + h.0 / 2, at.1 + h.1 / 2), tip, 0xe5d4ab, false);
    }
    if let Some((_, m)) = r.positional_lure() {
        let (x, y) = (m.at.0.round() as i32, m.at.1.round() as i32);
        c.circle(x, y, 7, 0xbedde3, true);
        c.r(x - 3, y - 1, 7, 3, 0xbedde3);
        c.r(x - 1, y - 3, 3, 7, 0xbedde3);
    }
    for (i, color) in [
        (r.positional_offer(), 0xedbbd5),
        (r.positional_breach(), 0xffd7a8),
    ] {
        if let Some(e) = i.and_then(|n| r.enemies.get(n)).filter(|e| e.hp > 0) {
            let (x, y) = (e.x.round() as i32, e.y.round() as i32);
            c.line((x - 9, y + 10), (x, y + 14), color, false);
            c.line((x, y + 14), (x + 9, y + 10), color, false);
        }
    }

    if let Some(screen) = r.counterplay_screen() {
        let (x, y) = (screen.at.0.round() as i32, screen.at.1.round() as i32);
        c.circle(x, y, 13, INK, false);
        c.circle(x, y, 12, 0xb4e3c2, false);
        c.r(x - 3, y - 2, 7, 5, 0x405e56);
        c.r(x - 1, y - 4, 3, 9, 0xb4e3c2);
    }
    if let Some(at) = r.counterplay_shunt() {
        let (x, y) = (at.0.round() as i32, at.1.round() as i32);
        c.r(x - 5, y - 3, 11, 7, INK);
        c.line((x - 5, y + 2), (x - 2, y - 2), 0x83cee9, false);
        c.line((x - 1, y + 2), (x + 2, y - 2), 0x83cee9, false);
        c.line((x + 3, y + 2), (x + 6, y - 2), 0x83cee9, false);
    }
    if let Some(e) = r
        .counterplay_bearer()
        .and_then(|i| r.enemies.get(i))
        .filter(|e| e.hp > 0)
    {
        let (x, y) = (e.x.round() as i32, e.y.round() as i32);
        c.circle(x, y, 12, INK, false);
        c.circle(x, y, 11, 0xbfe9a6, true);
        c.r(x - 2, y - 12, 5, 3, 0xbfe9a6);
    }
    if r.ui_hints && let Some(left) = r.primer_next_left() {
        let x=(r.px.round() as i32-27).clamp(10,303);
        let y=(r.py.round() as i32+17).clamp(68,164);
        c.r(x-2,y-2,81,11,INK);
        c.t(if left {"ДУЛО: ЛЕВОЕ"} else {"ДУЛО: ПРАВОЕ"},x,y,1,GOLD);
    }
    if r.ui_hints && let Some(hint) = r.guardrail_hint() {
        let (label, hue) = match hint {
            1 => ("ОТПУСТИ: ОДИН ВЫСТРЕЛ", GOLD),
            2 => ("ВЫСТРЕЛ В ОЧЕРЕДИ", GOLD),
            3 => ("БОЧКИ ЗАЩИЩЕНЫ", ICE),
            _ => ("ОТПУСТИ: ДРУГАЯ РУКА", VIOLET),
        };
        let x=(r.px.round() as i32-49).clamp(9,244);
        let y=(r.py.round() as i32+16).clamp(69,164);
        c.r(x-2,y-2,138,11,INK);
        c.t(label,x,y,1,hue);
    }
    if let Some((dir, ticks)) = r.counterplay_release() {
        let (x, y) = (r.px.round() as i32, r.py.round() as i32);
        let ready = ticks >= 8;
        let color = if ready { 0xd4e7a5 } else { 0xb2a5d4 };
        let from = (
            x + (dir.0 * 10.).round() as i32,
            y + (dir.1 * 10.).round() as i32,
        );
        let to = (
            x + (dir.0 * 21.).round() as i32,
            y + (dir.1 * 21.).round() as i32,
        );
        c.line(from, to, color, false);
        c.r(to.0 - 1, to.1 - 1, 3, 3, color);
        c.r(x - 8, y + 12, 17, 3, INK);
        c.r(
            x - 7,
            y + 13,
            ((i32::from(ticks) * 14) / 18).max(1),
            1,
            color,
        );
    }
    use sparkshaft::delve::ranged_wave_e::BeatPhase;
    if let Some(beat) = r.signal_beat() {
        let (x, y) = (beat.pos.0.round() as i32, beat.pos.1.round() as i32);
        let col = match beat.phase {
            BeatPhase::Before => 0xb88b60,
            BeatPhase::Open => 0xf2d999,
        };
        c.circle(x, y, 7, INK, false);
        c.circle(x, y, 6, col, false);
        c.r(x - 3, y - 1, 7, 2, col);
        c.p(x, y, PAPER);
        if r.ui_hints && r.active_gun_id() == 65 && (67..=184).contains(&y) {
            world_label(
                c,
                x,
                y + 9,
                if beat.phase == BeatPhase::Open {
                    "ТАКТ"
                } else {
                    "ЖДИ ТАКТ"
                },
                col,
            );
        } else {
            for j in 0..beat.ticks.div_ceil(5).min(5) {
                c.p(x - 4 + j as i32 * 2, y + 5, col);
            }
        }
    }
    if let Some((pos, left)) = r.signal_suspended() {
        let (x, y) = (pos.0.round() as i32, pos.1.round() as i32);
        c.r(x - 5, y - 5, 11, 11, INK);
        c.border(x - 4, y - 4, 9, 9, 0xc0b5eb);
        c.p(x, y, RED);
        c.r(x - 4, y + 6, i32::from(left.min(8)), 1, VIOLET);
    }
    if let Some(dir) = r.signal_spell_direction()
        && r.active_gun_id() == 63
        && r.active_melee_tool().is_none()
    {
        let (x, y) = (r.px.round() as i32, r.py.round() as i32);
        let a = (
            x + (dir.0 * 12.).round() as i32,
            y + (dir.1 * 12.).round() as i32,
        );
        let b = (
            x + (dir.0 * 20.).round() as i32,
            y + (dir.1 * 20.).round() as i32,
        );
        c.line(a, b, 0xc5ddff, false);
        c.r(b.0 - 1, b.1 - 1, 3, 3, 0xab9de6);
    }
    if let Some((a, b)) = r.optical_leash_line() {
        let (a, b) = (
            (a.0.round() as i32, a.1.round() as i32),
            (b.0.round() as i32, b.1.round() as i32),
        );
        c.line(a, b, 0xa5aeef, false);
        c.circle(a.0, a.1, 3, 0xbecdf1, false);
        c.r(b.0 - 3, b.1 - 11, 7, 2, 0xbecdf1);
    }
    for (x, y) in r.optical_delayed() {
        let (x, y) = (x.round() as i32, y.round() as i32);
        c.circle(x, y, 7, 0xf6e3aa, false);
        c.r(x - 5, y - 8, 11, 2, INK);
        c.line((x - 3, y - 7), (x - 1, y - 7), GOLD, false);
        c.line((x + 1, y - 7), (x + 3, y - 7), GOLD, false);
    }
    if let Some(thread) = r.spatial_thread() {
        let (a, b) = (
            (thread.a.0.round() as i32, thread.a.1.round() as i32),
            (thread.b.0.round() as i32, thread.b.1.round() as i32),
        );
        c.line((a.0 + 1, a.1 + 1), (b.0 + 1, b.1 + 1), INK, false);
        c.line(a, b, 0xee9fb7, false);
        for at in [a, b] {
            c.r(at.0 - 2, at.1 - 2, 5, 5, INK);
            c.r(at.0 - 1, at.1 - 1, 3, 3, 0xf1b87b);
        }
    }
    if let Some(dock) = r.spatial_dock() {
        let (x, y) = (dock.at.0.round() as i32, dock.at.1.round() as i32);
        c.circle(x, y, 7, INK, false);
        c.circle(x, y, 6, 0x78c6c5, false);
        c.line((x - 3, y + 1), (x, y - 2), ICE, false);
        c.line((x, y - 2), (x + 3, y + 1), ICE, false);
        c.r(x - 1, y + 2, 3, 2, GOLD);
    }
    use sparkshaft::delve::ranged_wave_b::FieldKind;
    for field in r.ranged_fields() {
        let (x, y) = (field.at.0.round() as i32, field.at.1.round() as i32);
        let col = match field.kind {
            FieldKind::Brace => ICE,
            FieldKind::Signal => GOLD,
            FieldKind::Lantern => 0xd8ed99,
        };
        let body = 0x304044;
        c.r(x - 6, y + 2, 13, 4, INK);
        c.r(x - 5, y + 2, 11, 2, body);
        match field.kind {
            FieldKind::Brace => {
                c.line((x - 5, y - 2), (x, y - 7), col, false);
                c.line((x, y - 7), (x + 5, y - 2), col, false);
                c.r(x - 5, y - 2, 11, 3, col);
                c.r(x - 2, y - 4, 5, 7, INK);
                c.p(x, y - 4, PAPER);
            }
            FieldKind::Signal => {
                c.circle(x, y - 1, 5, col, false);
                c.r(x - 2, y - 7, 5, 3, INK);
                c.r(x - 1, y - 7, 3, 2, col);
                c.r(x - 2, y - 2, 5, 3, INK);
                c.p(x, y - 1, PAPER);
            }
            FieldKind::Lantern => {
                c.r(x - 4, y - 6, 9, 10, INK);
                c.r(x - 3, y - 5, 7, 8, col);
                c.r(x - 1, y - 4, 3, 6, PAPER);
                c.r(x - 5, y - 2, 11, 1, body);
            }
        }
        for n in 0..(field.ttl.div_ceil(45)).min(4) {
            c.p(x - 4 + i32::from(n) * 2, y + 4, col);
        }
    }
    if let Some(e) = r.ranged_seam_target().and_then(|n| r.enemies.get(n)) {
        let (x, y) = (e.x.round() as i32, e.y.round() as i32);
        c.line((x - 3, y - 9), (x + 3, y - 14), 0xf4a9cd, false);
        c.line((x + 1, y - 9), (x + 7, y - 14), 0xf4a9cd, false);
    }
    for (idx, p) in r.props.iter().enumerate() {
        let (x, y) = (p.x.round() as i32, p.y.round() as i32);
        if p.kind == sparkshaft::delve::VENT {
            let active = (1..=sparkshaft::delve::VENT_ACTIVE).contains(&p.fuse);
            let half = sparkshaft::delve::VENT_HALF as i32;
            let ink = if p.spent { MUTE } else { ICE };
            if p.fuse > 0 {
                let normal = r.workshop_f_vent_normal(idx);
                for u in (-half..=half).step_by(if active { 3 } else { 7 }) {
                    let a = (
                        (x as f32 - u as f32 * normal.1).round() as i32,
                        (y as f32 + u as f32 * normal.0).round() as i32,
                    );
                    let k = if active { 0x56ada9 } else { 0xa77b52 };
                    let nx = (2. * normal.0).round() as i32;
                    let ny = (2. * normal.1).round() as i32;
                    c.line((a.0 - nx, a.1 - ny), (a.0 + nx, a.1 + ny), k, false);
                }
            }
            c.r(x - 9, y - 6, 18, 13, INK);
            c.r(x - 7, y - 4, 14, 9, 0x465460);
            c.r(x - 7, y - 4, 14, 1, GOLD);
            c.r(x - 4, y - 1, 8, 2, ink);
            c.r(x - 1, y - 3, 2, 6, ink);
            if r.mode == Mode::Fight && r.nearest_vent() == Some(idx) {
                world_label(
                    c,
                    x,
                    y + 10,
                    if p.fuse == 0 {
                        "F: ВЕНТИЛЬ"
                    } else {
                        "F: ВЫКЛЮЧИТЬ"
                    },
                    ink,
                );
            }
            continue;
        }
        if crate::hi_canvas::is_native(c.0) {
            crate::hi_environment::prop(c.0, x, y, p.kind, p.spent, p.fuse > 0);
        } else {
            c.r(x - 8, y + 5, 16, 3, 0x201822);
            if p.spent {
                c.r(x - 7, y + 3, 14, 3, 0x574155);
                c.r(x - 2, y + 2, 4, 2, 0x91685c);
            } else if p.kind == 0 {
                c.r(x - 5, y - 7, 10, 14, INK);
                c.r(x - 4, y - 6, 8, 12, 0xa0403c);
                c.r(x - 3, y - 5, 2, 10, 0xe87555);
                c.r(x - 5, y - 4, 10, 1, GOLD);
                c.r(x - 5, y + 3, 10, 1, 0x60303a);
                c.t("!", x - 2, y - 3, 1, PAPER);
            } else {
                c.r(x - 7, y - 4, 14, 8, INK);
                c.r(x - 6, y - 3, 12, 6, 0x4e8d89);
                c.r(x - 7, y - 2, 2, 4, PAPER);
                c.r(x + 5, y - 2, 2, 4, PAPER);
                c.circle(x, y - 5, 4, ICE, false);
                c.r(x - 1, y - 8, 2, 7, ICE);
            }
        }
        if p.fuse > 0 && !p.spent {
            let (radius, col) = if p.kind == 0 { (44, RED) } else { (54, ICE) };
            c.circle(x, y, radius, col, true);
            c.r(x - 8, y - 14, 16, 3, INK);
            let time = (p.fuse as i32 * 15 / if p.kind == 0 { 24 } else { 10 }).max(1);
            c.r(x - 7, y - 13, time, 1, col);
        }
    }
}

fn world_label(c: &mut Canvas<'_>, x: i32, y: i32, label: &str, ink: C) {
    let width = label.chars().count() as i32 * 6 + 8;
    let x = x.clamp(width / 2 + 3, W - width / 2 - 3);
    c.plate(x - width / 2, y, width, 13, ink);
    c.center(label, x, y + 3, 1, ink);
}

fn world_fixtures(
    c: &mut Canvas<'_>, r: &Run, reduced: bool, controls: Option<&crate::controls::Controls>,
) {
    use crate::controls::{Action, key_label};
    let key = |binding: Action| controls.map_or_else(
        || key_label(binding.default_binding().primary),
        |map| key_label(map.binding(binding).primary),
    );
    let interact = key(Action::ForkInteract);
    let swap = key(Action::SwitchWeapon);
    let bag = key(Action::Bag);
    let close = |x: f32, y: f32| (r.px - x).hypot(r.py - y) <= 24.;
    if r.forge_available() {
        let (x, y) = r.bench_spot();
        let remaining = 3u8.saturating_sub(r.fusion.spent_at(r.room + 1).unwrap_or(0));
        if crate::hi_canvas::is_native(c.0) {
            crate::hi_environment::workbench(
                c.0,
                x as i32,
                y as i32,
                remaining,
                if reduced { 0 } else { r.tick },
                0,
            );
        } else {
            crate::forge_bench_art::draw(
                c.0,
                x as i32,
                y as i32,
                remaining,
                if reduced { 0 } else { r.tick },
                0,
            );
        }
        let label = if remaining == 0 {
            "ВЕРСТАК ИСЧЕРПАН".to_owned()
        } else if close(x, y) {
            format!("{interact} ВЕРСТАК")
        } else {
            "ВЕРСТАК".to_owned()
        };
        world_label(c, x as i32, (y as i32 + 22).min(183), &label, GOLD);
    }
    if r.has_case() {
        let (x, y) = r.case_spot();
        let (xx, yy) = (x as i32, y as i32);
        if crate::hi_canvas::is_native(c.0) {
            crate::hi_environment::chest(c.0, xx, yy, r.case_taken, false);
        } else {
            c.r(xx - 13, yy + 5, 26, 4, INK);
            c.plate(
                xx - 12,
                yy - 8,
                24,
                16,
                if r.case_taken { MUTE } else { ICE },
            );
            c.r(xx - 12, yy - 1, 24, 1, INK);
            c.r(xx - 2, yy - 3, 4, 5, if r.case_taken { INK } else { GOLD });
            if r.case_taken {
                c.r(xx - 9, yy - 5, 18, 5, INK);
            }
        }
        let label = if r.case_taken {
            "КЕЙС ОТКРЫТ".to_owned()
        } else if close(x, y) {
            format!("{interact} ОТКРЫТЬ КЕЙС")
        } else {
            "КЕЙС С ДОБЫЧЕЙ".to_owned()
        };
        world_label(c, xx, yy + 11, &label, ICE);
    }
    use sparkshaft::delve::inventory_arena::FieldCrate;
    let offer = r.field_crate_offer();
    if offer != FieldCrate::Hidden {
        let (x, y) = r.crate_spot();
        let (xx, yy) = (x as i32, y as i32);
        let ready = matches!(offer, FieldCrate::Ready(_) | FieldCrate::Full);
        if crate::hi_canvas::is_native(c.0) {
            crate::hi_environment::chest(c.0, xx, yy, !ready, true);
        } else {
            c.plate(xx - 11, yy - 7, 22, 14, if ready { GOLD } else { MUTE });
            c.line((xx - 8, yy + 4), (xx + 8, yy - 4), 0x946753, false);
            c.r(xx - 4, yy, 8, 2, GOLD);
        }
        let label = match offer {
            FieldCrate::Ready(id) if close(x, y) =>
                format!("{interact}: {}", sparkshaft::gun_catalog::GUNS[usize::from(id)].name),
            FieldCrate::Ready(_) => "ЗАПАСНАЯ ПУШКА".into(),
            FieldCrate::Full => "СУМКА И РУКИ ПОЛНЫ".into(),
            FieldCrate::InBag => format!("ЗАПАСНАЯ УЖЕ В СУМКЕ · {bag}"),
            FieldCrate::Taken => "РЕЗЕРВ ЗАБРАН".into(),
            FieldCrate::Hidden => unreachable!("hidden crate has no label"),
        };
        world_label(c, xx, yy + 10, &label, if ready { GOLD } else { MUTE });
    }
    let message = match r.field_notice {
        1 => Some(format!("ВТОРАЯ ПУШКА · {swap} СМЕНИТЬ")),
        2 => Some(format!("ПУШКА В СУМКЕ · {bag} ОТКРЫТЬ")),
        3 => Some(format!("ЗАПАСНАЯ В СУМКЕ · {bag}, ENTER В РУКИ")),
        4 => Some("НЕТ МЕСТА · ПУШКА ОСТАЛАСЬ В СУНДУКЕ".to_owned()),
        5 => Some("РЕЗЕРВ УЖЕ ЗАБРАН".to_owned()),
        6 => Some("НЕ СОХРАНЕНО · ПУШКА ОСТАЛАСЬ В СУНДУКЕ".to_owned()),
        _ => None,
    };
    if let Some(label) = message {
        let color = if matches!(r.field_notice, 4 | 6) { RED } else { GOLD };
        world_label(c, 192, 185, &label, color);
    }
}

fn world_contour(c: &mut Canvas<'_>, r: &Run, controls: Option<&Controls>) {
    use sparkshaft::delve::side_contour::{Contour, EVENT, PANELS};
    if r.side_event != EVENT {
        return;
    }
    let order = Contour::order(r.run_seed, r.room);
    let near = Contour::near(r.px, r.py);
    let done = r.contour.progress == 3;
    for (i, (x, y)) in PANELS.into_iter().enumerate() {
        let live = order[..r.contour.progress.min(3) as usize].contains(&i);
        let glow = if done {
            GOLD
        } else if live {
            ICE
        } else {
            MUTE
        };
        c.r(x - 9, y - 9, 18, 16, INK);
        c.r(x - 8, y - 8, 16, 13, 0x3b414b);
        c.r(x - 8, y - 8, 16, 1, glow);
        c.r(x - 6, y + 2, 12, 2, 0x986c4d);
        c.t(
            &format!("{}", i + 1),
            x - 2,
            y - 6,
            1,
            if near == Some(i) { PAPER } else { glow },
        );
    }
    let msg = if done {
        "КОНТУР НАСТРОЕН".to_owned()
    } else {
        let cue = if r.contour.fault {
            "СБРОС"
        } else {
            quick_key(controls, BindingAction::ForkInteract)
        };
        format!("{cue}: {} > {} > {}", order[0] + 1, order[1] + 1, order[2] + 1)
    };
    world_label(
        c,
        192,
        162,
        &msg,
        if r.contour.fault {
            RED
        } else if done {
            GOLD
        } else {
            ICE
        },
    );
}

fn world_doors(c: &mut Canvas<'_>, r: &Run, reduced: bool) {
    let nearest = r.nearest_door();
    for d in r.room_doors() {
        let (x, y) = (d.x.round() as i32, d.y.round() as i32);
        let here = nearest.is_some_and(|n| n.route == d.route);
        if crate::hi_canvas::is_native(c.0) {
            crate::hi_environment::door(
                c.0,
                x,
                y - 10,
                d.color,
                true,
                if reduced { 0 } else { r.tick },
                d.route == 3,
            );
        } else {
            gate(
                c,
                x,
                y - 10,
                true,
                d.color,
                if reduced { 0 } else { r.tick },
            );
            if d.route == 3 {
                for (i, col) in [RED, GOLD, ICE, 0x82b9ff, VIOLET].into_iter().enumerate() {
                    c.r(x - 15 + i as i32 * 6, y - 10, 6, 2, col);
                }
            }
        }
        let label_y = if y > 172 { y - 25 } else { y + 9 };
        world_label(c, x, label_y, d.label, if here { PAPER } else { d.color });
    }
}

fn world_route(c: &mut Canvas<'_>, r: &Run) {
    c.r(0, 201, W, 15, INK);
    c.fit(&format!("ПЕРВАЯ: {}", slot_name(r, 0)), 7, 205, 27, GOLD);
    c.fit(&format!("ВТОРАЯ: {}", slot_name(r, 1)), 182, 205, 27, ICE);
    if r.ui_hints
        && let Some(d) = r.nearest_door()
    {
        world_label(c, 192, 46, &format!("ENTER ВОЙТИ: {}", d.label), PAPER);
    }
}

fn forks(c: &mut Canvas<'_>, r: &Run, reduced: bool, controls: Option<&Controls>) {
    if r.bench_ui {
        smith(c, r, reduced);
        return;
    }
    if r.run_seed != 0 {
        world_route(c, r);
        return;
    }
    c.dim();
    c.plate(21, 43, 342, 153, GOLD);
    let next = if r.endless_floor > 0 {
        sparkshaft::endless::floor(r.endless_floor.saturating_add(1), 0)
    } else {
        delve_layout::room(r.room + 1, 0)
    };
    if next.boss || next.rest {
        let title = if next.boss {
            "ШЛЮЗ СТРАЖА"
        } else {
            "ПРИВАЛ"
        };
        let col = if next.boss { RED } else { ICE };
        heading(c, title, next.title, col);
        gate(c, 192, 109, true, col, r.tick);
        c.center(
            if next.boss {
                "ПРОХОД ОТКРОЕТ ТОЛЬКО ПОБЕДА"
            } else {
                "ЗДОРОВЬЕ ВОССТАНОВИТСЯ"
            },
            192,
            142,
            1,
            PAPER,
        );
        if let Some(spell) = r.last_spell_reward.filter(|&i| i < SPELL_NAMES.len()) {
            c.center(
                &format!("{} {}", quick_key(controls, SPELL_ACTIONS[spell]), SPELL_NAMES[spell]),
                192,
                157,
                1,
                ICE,
            );
        }
        c.center(
            if r.run_seed == 0 && r.forge_available() {
                "ENTER ВОЙТИ / F ВЕРСТАК"
            } else {
                "ENTER ВОЙТИ"
            },
            192,
            177,
            1,
            col,
        );
        return;
    }
    heading(
        c,
        "ТРИ ШЛЮЗА",
        if r.layout.rest {
            "ПРИВАЛ ВОССТАНОВИЛ ЗДОРОВЬЕ"
        } else {
            "ЗАЧИСТКА ОКОНЧЕНА. КУДА ДАЛЬШЕ?"
        },
        GOLD,
    );
    if let Some(spell) = r.last_spell_reward.filter(|&i| i < SPELL_NAMES.len()) {
        c.r(28, 66, 330, 13, DARK);
        c.center(
            &format!(
                "{} {} / {}",
                quick_key(controls, SPELL_ACTIONS[spell]), SPELL_NAMES[spell], SPELL_DESC[spell]
            ),
            192,
            70,
            1,
            ICE,
        );
    }
    let labels = ["ШТОЛЬНЯ", "ПЕРЕГРУЗКА", "ТАЙНИК"];
    let details = [
        "Обычная схватка и стандартная награда.",
        "Больше угроз. Может открыть чары.",
        "Другие враги. Модуль гарантирован.",
    ];
    for n in 0..3 {
        let x = 32 + n as i32 * 108;
        let lit = r.selected == n;
        let col = ROUTE[n];
        c.plate(x, 88, 104, 78, if lit { col } else { 0x624f6a });
        gate(c, x + 52, 94, lit, col, r.tick);
        c.center(&format!("{} {}", n + 1, labels[n]), x + 52, 117, 1, col);
        c.wrap(details[n], x + 8, 132, 15, 3, PAPER);
    }
    c.center(
        if r.run_seed == 0 && r.forge_available() {
            "ENTER ВОЙТИ / F ВЕРСТАК"
        } else {
            "1-3 ИЛИ СТРЕЛКИ / ENTER ВОЙТИ"
        },
        192,
        177,
        1,
        PAPER,
    );
}
fn contract(c: &mut Canvas<'_>, r: &Run, mode: &Mode) {
    c.dim();
    c.plate(37, 54, 310, 119, GOLD);
    if *mode == Mode::Won
        && (r.guardian_trial.is_some()
            || r.guardian_wave_b_trial.is_some()
            || r.guardian_wave_c_trial.is_some()
            || r.guardian_program.is_some())
    {
        c.center("ИСПЫТАНИЕ ПРОЙДЕНО", 192, 66, 2, GOLD);
        c.center(r.layout.title, 192, 91, 1, PAPER);
        return;
    }
    let (a, b, f) = match mode {
        Mode::Pause => (
            "ПАУЗА",
            "СМЕНА ПРИОСТАНОВЛЕНА",
            "ENTER ПРОДОЛЖИТЬ / H ГОРОД",
        ),
        Mode::Won if r.contract.is_some() => ("КОНТРАКТ ЗАКРЫТ", r.layout.title, "ENTER В ГОРОД"),
        Mode::Dead => ("СМЕНА ПРЕРВАНА", "ШАХТА ЖДЁТ СНОВА", "ENTER / ПОВТОРИТЬ"),
        _ => (
            "ШАХТА ПРОЙДЕНА",
            if r.trial.is_some() {
                "СТРАЖ ПОВЕРЖЕН"
            } else {
                "ПОСЛЕДНИЙ СТРАЖ ПОВЕРЖЕН"
            },
            if r.is_campaign() {
                "ENTER ГОРОД / 3 БЕСКОНЕЧНЫЙ СПУСК"
            } else {
                "ENTER В ГОРОД"
            },
        ),
    };
    c.center(a, 192, 66, 2, GOLD);
    c.center(b, 192, 91, 1, PAPER);
    c.center(
        &format!("КОМНАТА {:02} / ПОВЕРЖЕНО {}", r.room + 1, r.kills),
        192,
        110,
        1,
        ICE,
    );
    c.center(f, 192, 149, 1, PAPER);
    if *mode == Mode::Pause {
        c.center("O / F10 НАСТРОЙКИ", 192, 161, 1, GOLD);
    }
    if *mode == Mode::Won && r.is_campaign() {
        c.wrap(sparkshaft::endless::story_at(48), 50, 121, 47, 3, ICE);
    }
}
fn title(c: &mut Canvas<'_>, r: &Run) {
    terrain(c, 0, 9, r.tick, Some(true));
    for x in [44, 90, 294, 340] {
        cover(
            c,
            &Rect {
                x,
                y: 137,
                w: 18,
                h: 30,
            },
            0,
            (x / 3) as usize,
        );
    }
    miner(c, 192, 188, (0.0, -1.0), r.tick, false, false);
    c.plate(33, 63, 318, 107, GOLD);
    c.center("ИСКРОШАХТА", 192, 72, 3, GOLD);
    c.center("ГЛУБОКАЯ СМЕНА / НОВЫЙ КОНТУР", 192, 100, 1, ICE);
    c.r(48, 112, 288, 1, 0x674457);
    c.center("ENTER В МЕДНЫЙ ПОСЁЛОК", 192, 120, 1, PAPER);
    c.center("ВЫЛАЗКИ / ЛАВКИ / КОНТРАКТЫ", 192, 136, 1, MUTE);
    c.center("O / F10 НАСТРОЙКИ", 192, 145, 1, GOLD);
    c.center("WASD ХОД / СТРЕЛКИ ПРИЦЕЛ", 192, 157, 1, MUTE);
    c.center("J ОГОНЬ / SPACE РЫВОК / TAB ОРУЖИЕ", 192, 205, 1, ICE);
}
fn telegraph(c: &mut Canvas<'_>, kind: u8, p: (i32, i32), dir: (f32, f32), left: u16) {
    let bright = left < 11;
    let col = if bright { RED } else { 0xde8b78 };
    let length = match kind {
        0 => 18.0,
        1 => 48.0,
        2 => 29.0,
        3 => 18.0,
        _ => 38.0,
    };
    let q = (
        (p.0 + (dir.0 * length) as i32).clamp(16, 367),
        (p.1 + (dir.1 * length) as i32).clamp(57, 202),
    );
    if sparkshaft::delve::guardian(kind) {
        c.circle(p.0, p.1, 24, col, !bright);
    }
    let perp = ((-dir.1 * 3.0) as i32, (dir.0 * 3.0) as i32);
    c.line(
        (p.0 + perp.0, p.1 + perp.1),
        (q.0 + perp.0, q.1 + perp.1),
        col,
        !bright,
    );
    c.line(
        (p.0 - perp.0, p.1 - perp.1),
        (q.0 - perp.0, q.1 - perp.1),
        col,
        !bright,
    );
    c.circle(q.0, q.1, if bright { 3 } else { 2 }, col, false);
}
fn spells(c: &mut Canvas<'_>, r: &Run, controls: Option<&Controls>) {
    c.r(0, 204, W, 12, INK);
    for (i, action) in SPELL_ACTIONS.into_iter().enumerate() {
        let key = quick_key(controls, action);
        let x = 6 + i as i32 * 75;
        let id = r.spellbook.and_then(|book| book[i]);
        let spec = id.and_then(sparkshaft::magic_catalog::spell);
        let label = spec.map_or(
            if r.spellbook.is_some() {
                "ПУСТО"
            } else {
                SPELL_HUD[i]
            },
            |s| s.name,
        );
        let unlocked = r.spell_cost(i).is_some();
        let cd = r.spell_cooldown[i];
        let col = if !unlocked {
            0x8e849a
        } else if cd > 0 {
            GOLD
        } else if r.spell_cost(i).is_some_and(|cost| r.stamina < cost) {
            RED
        } else {
            ICE
        };
        let cells = key.chars().count();
        let extra = (cells.saturating_sub(1) * 6) as i32;
        c.r(x, 205, 72, 10, if unlocked { 0x242431 } else { DARK });
        c.r(x, 205, 9 + extra, 10, if unlocked { 0x42565a } else { 0x322d3e });
        c.t(key, x + 2, 207, 1, col);
        if let Some(icon) = id.map(crate::ui_icons::Icon::SpellId).or_else(|| {
            r.spellbook
                .is_none()
                .then_some(crate::ui_icons::Icon::Spell(i))
        }) {
            crate::ui_icons::draw(c.0, icon, x + 11 + extra, 206, 1, !unlocked);
        }
        if cd > 0 && unlocked {
            c.fit(label, x + 21 + extra, 207, 6 - cells.saturating_sub(1), col);
            c.t(&format!("{}", cd.div_ceil(60)), x + 60, 207, 1, PAPER);
        } else {
            c.fit(label, x + 21 + extra, 207, (if unlocked { 8 } else { 7 }) - cells.saturating_sub(1), col);
            if !unlocked {
                c.border(x + 65, 207, 5, 6, col);
                c.r(x + 65, 209, 5, 4, col);
                c.p(x + 67, 211, INK);
            }
        }
        if cd > 0 && unlocked {
            let width = {
                let max = r.spell_max_cooldown(i).unwrap_or(1).max(1);
                72 * i32::from(max.saturating_sub(cd)) / i32::from(max)
            };
            c.r(x, 215, width, 1, col);
        }
    }
}
// Directional tells and marks are rings or beams. Separate the auto-target
// readout into four static, open corners, leaving the enemy and its HP legible.
const TARGET_CYAN: C = 0x8bfdff;
const TARGET_SHADOW: C = 0x203446;

fn aim_brackets(c: &mut Canvas<'_>, r: &Run) {
    if !r.auto_aim || !r.show_target || r.mode != Mode::Fight {
        return;
    }
    let Some(e) = r
        .display_aim_target()
        .and_then(|i| r.enemies.get(i))
        .filter(|e| e.hp > 0)
    else {
        return;
    };
    let (x, y) = (e.x.round() as i32, e.y.round() as i32);
    let (wide, high, low, arm) = if sparkshaft::delve::guardian(e.kind) {
        (23, 21, 15, 6)
    } else {
        (13, 12, 12, 4)
    };
    let mut pixel = |x: i32, y: i32, tone| {
        if (16..368).contains(&x) && (57..204).contains(&y) {
            c.p(x, y, tone);
        }
    };
    for (outset, tone) in [(1, TARGET_SHADOW), (0, TARGET_CYAN)] {
        for xs in [-1, 1] {
            for (ys, tall) in [(-1, high), (1, low)] {
                let xx = x + xs * (wide + outset);
                let yy = y + ys * (tall + outset);
                for i in 0..arm {
                    pixel(xx - xs * i, yy, tone);
                    pixel(xx, yy - ys * i, tone);
                }
            }
        }
    }
}

#[allow(dead_code)]
/// Native-pixel cast-iron shell, with a brass manifold, powered eye and
/// articulated shin pistons. The logical fallback has identical footprint.
fn rudohod(c: &mut Canvas, x: i32, y: i32, armor: u8, mounted: bool, gait: i32) {
    if crate::hi_canvas::is_native(c.0) {
        let mut a = crate::hi_canvas::Canvas::new(c.0);
        let (x, y) = (x * 4, y * 4);
        a.ellipse(x, y + 31, 51, 12, 0x192129);
        for side in [-1, 1] {
            let leg = x + side * 25;
            let dy = side * gait;
            a.poly(
                &[
                    (leg - 13, y + 2),
                    (leg + 13, y + 1),
                    (leg + 15, y + 34 + dy),
                    (leg - 16, y + 34 + dy),
                ],
                0x151920,
            );
            a.rect(leg - 10, y + 12, 20, 16 + dy, 0x52545a);
            a.rect(leg - 7, y + 13, 5, 15 + dy, 0xd9b080);
            a.rect(leg - 15, y + 29 + dy, 31, 8, 0x2b3038);
            for t in [-10, -2, 6] {
                a.rect(leg + t, y + 33 + dy, 4, 3, 0x9a755c);
            }
            let arm = x + side * 40;
            a.ellipse(arm, y - 12, 14, 22, 0x191c26);
            a.ellipse(arm, y - 16, 11, 15, 0x8d593c);
            a.rect(arm - 8, y - 9, 16, 14, 0xba8357);
            a.line(arm - 6, y + 2, arm + 6, y + 2, 0xe1aa76);
            a.rect(arm - 9, y + 7, 18, 8, 0x3c454d);
        }
        let shell = [
            (x - 32, y - 20),
            (x - 21, y - 39),
            (x + 22, y - 39),
            (x + 33, y - 22),
            (x + 31, y + 9),
            (x + 21, y + 21),
            (x - 22, y + 21),
            (x - 32, y + 10),
        ];
        a.poly(&shell, 0x181b22);
        a.poly(
            &[
                (x - 28, y - 19),
                (x - 17, y - 35),
                (x + 18, y - 35),
                (x + 29, y - 21),
                (x + 27, y + 7),
                (x + 18, y + 17),
                (x - 18, y + 17),
                (x - 28, y + 7),
            ],
            0xa37558,
        );
        a.poly(
            &[
                (x - 25, y - 17),
                (x - 16, y - 31),
                (x + 17, y - 31),
                (x + 26, y - 19),
                (x + 22, y - 2),
                (x - 23, y - 2),
            ],
            0x48515a,
        );
        a.line(x - 24, y - 18, x - 16, y - 31, 0xe8b281);
        a.line(x - 16, y - 31, x + 17, y - 31, 0xca9a74);
        a.rect(x - 16, y - 23, 32, 14, 0x151e2a);
        a.line(
            x - 10,
            y - 18,
            x + 11,
            y - 18,
            if mounted { 0x99f3eb } else { 0x83a5ac },
        );
        a.line(
            x - 7,
            y - 20,
            x + 4,
            y - 20,
            if mounted { 0x498d9a } else { 0x53616b },
        );
        for side in [-1, 1] {
            for cy in [-16, 10] {
                a.ellipse(x + side * 22, y + cy, 3, 3, 0x342924);
                a.pixel(x + side * 22 - 1, y + cy - 1, 0xe2b08c);
            }
        }
        for n in 0..7 {
            a.rect(
                x - 19 + 6 * n,
                y + 6,
                4,
                5,
                if n < i32::from(armor) {
                    0x68d3bc
                } else {
                    0x514039
                },
            );
        }
        if armor <= 3 {
            a.line(x + 17, y - 26, x + 10, y - 15, 0x201a1a);
            a.line(x + 10, y - 15, x + 14, y - 11, 0x201a1a);
        }
    } else {
        c.r(x - 13, y - 4, 26, 9, INK);
        c.r(x - 8, y - 9, 16, 16, 0xa37558);
        c.r(x - 5, y - 6, 10, 5, 0x354451);
        c.r(x - 4, y - 4, 8, 1, ICE);
        c.r(x - 6, y + 1, i32::from(armor) * 2, 2, ICE);
        c.r(x - 10, y + 5, 7, 4, 0x515a64);
        c.r(x + 3, y + 5, 7, 4, 0x515a64);
    }
}

/// Keep the genuine pair strip and marked-target notch above optional overlays.
pub(crate) fn paint_pair_cues(out: &mut [u8], run: &Run) {
    if run.mode == Mode::Fight {
        pair_panel::combat_hud(&mut Canvas(out), run);
    }
}

pub fn paint(out: &mut [u8], r: &Run) {
    paint_adjusted(out, r, false);
}
pub fn paint_adjusted(out: &mut [u8], r: &Run, reduced: bool) {
    paint_adjusted_bound(out, r, reduced, None);
}
pub fn paint_adjusted_bound(
    out: &mut [u8], r: &Run, reduced: bool, controls: Option<&crate::controls::Controls>,
) {
    let mut c = Canvas(out);
    if matches!(r.mode, Mode::Title) {
        title(&mut c, r);
        return;
    }
    let zone = r.layout.zone.min(3);
    terrain(
        &mut c,
        zone,
        r.room,
        r.tick,
        (r.run_seed == 0).then_some(!matches!(r.mode, Mode::Fight)),
    );
    hazard_tiles(&mut c, r);
    for (n, b) in r.layout.cover.iter().enumerate() {
        if crate::hi_canvas::is_native(c.0) {
            crate::hi_environment::cover(c.0, b, zone, n, r.room);
        } else {
            cover(&mut c, b, zone, n);
        }
    }
    arena_props(&mut c, r);
    if let Some(view) = r.melee_wave_f_field() {
        crate::melee_paint::wave_f_placed(c.0, view);
    }
    if let Some(field) = r.expedition_field() {
        let (x, y, radius) = (field.x as i32, field.y as i32, field.radius as i32);
        let color = field.tool.color();
        c.circle(x, y, radius, color, true);
        c.r(x - 3, y - 1, 7, 3, color);
        c.r(x - 1, y - 3, 3, 7, color);
        for n in 0..field.charges {
            c.r(x - 8 + i32::from(n) * 2, y + 6, 1, 3, color);
        }
    }
    if matches!(r.mode, Mode::Fork) && r.run_seed != 0 && !r.bench_ui {
        world_doors(&mut c, r, reduced);
        world_fixtures(&mut c, r, reduced, controls);
        world_contour(&mut c, r, controls);
    }
    if let Some(encounter) = r.guardian_program {
        crate::guardian_programs_paint::protocol_mark(c.0, encounter);
    }
    if let Some(cue) = r.guardian_program.and_then(|e| e.cue) {
        crate::guardian_programs_paint::cue(c.0, cue, &r.layout.cover, reduced);
    } else if let Some(cue) = r.extra_guardians.cue() {
        crate::extra_guardians_paint::telegraph(c.0, cue, &r.layout.cover, reduced);
    } else if let Some(cue) = r.guardian_wave_b_trial.and_then(|t| t.cue) {
        crate::guardian_wave_b_paint::cue(c.0, cue, &r.layout.cover, reduced);
    } else if let Some(cue) = r.guardian_wave_c_trial.and_then(|t| t.cue) {
        crate::guardian_wave_c_paint::telegraph(c.0, cue, &r.layout.cover, reduced);
    }
    for e in &r.enemies {
        if e.hp > 0 && e.windup > 0 {
            telegraph(
                &mut c,
                e.kind,
                (e.x as i32, e.y as i32),
                {
                    let (dx, dy) = e.attack_dir;
                    let len = dx.hypot(dy).max(1.);
                    (dx / len, dy / len)
                },
                e.windup,
            );
        }
    }
    if let Some(cue) = r.wave_a.cue() {
        crate::supercraft_wave_a_paint::cue(c.0, cue);
    }
    for fx in &r.effects {
        if crate::forge_visual::effects::available(c.0) {
            crate::forge_visual::effects::spell(
                c.0,
                (fx.x, fx.y),
                fx.radius as f32,
                fx.ttl,
                fx.kind,
                reduced,
            );
            continue;
        }
        let col = match fx.kind % 5 {
            0 => ICE,
            1 => GOLD,
            2 => VIOLET,
            3 => RED,
            _ => PAPER,
        };
        c.circle(
            fx.x as i32,
            fx.y as i32,
            fx.radius as i32,
            col,
            !reduced && fx.ttl % 4 < 2,
        );
    }
    if let Some(((tx, ty), spacing)) = r.rescue_spacing_hint() {
        use sparkshaft::delve::ranged_rescue::Spacing;
        let (label, color) = match spacing {
            Spacing::Near => ("СЛИШКОМ БЛИЗКО", GOLD),
            Spacing::InBand => ("В ДИАПАЗОНЕ", ICE),
            Spacing::Far => ("СЛИШКОМ ДАЛЕКО", GOLD),
        };
        let x = (r.px as i32 + 12).clamp(10, 273);
        let y = (r.py as i32 + 12).clamp(55, 185);
        c.r(x - 2, y - 2, 103, 12, INK);
        c.t(label, x, y, 1, color);
        let (tx, ty) = (tx as i32, ty as i32);
        c.r(tx - 10, ty + 9, 5, 1, color);
        c.r(tx + 6, ty + 9, 5, 1, color);
    }
    if r.rescue_survey_ready() {
        let x = r.px as i32;
        let y = r.py as i32 + 12;
        c.r(x - 5, y, 11, 1, ICE);
        c.r(x - 5, y - 2, 1, 2, ICE);
        c.r(x + 5, y - 2, 1, 2, ICE);
    }
    if let Some(((dx, dy), settled, discharged)) = r.rescue_interlock()
        && settled > 0
    {
        // Read alongside the muzzle; don't overlay the native weapon sprite.
        let x = (r.px + dx * 10. - dy * 14.).clamp(12., 372.) as i32;
        let y = (r.py + dy * 10. + dx * 14.).clamp(56., 190.) as i32;
        c.r(x - 7, y - 4, 14, 8, INK);
        for i in 0..3 {
            let color = if discharged || i >= i32::from(settled) { MUTE } else { GOLD };
            c.r(x - 5 + i * 4, y - 2, 2, 3, color);
        }
    }
    for e in &r.enemies {
        if e.hp <= 0 {
            continue;
        }
        let (x, y) = (e.x as i32, e.y as i32);
        if std::ptr::eq(e, &r.enemies[0])
            && r.guardian_program.is_some()
            && crate::hi_canvas::is_native(c.0)
        {
            let rule = r.guardian_program.unwrap();
            let phase = rule
                .cue
                .map_or(sparkshaft::delve::guardian_programs::Phase::Tell, |q| {
                    q.phase
                });
            crate::guardian_programs_paint::actor(c.0, rule.key, (e.x, e.y), phase, reduced);
        } else if std::ptr::eq(e, &r.enemies[0])
            && r.guardian_trial.is_some()
            && crate::hi_canvas::is_native(c.0)
        {
            let trial = r.guardian_trial.unwrap();
            let phase = r
                .extra_guardians
                .cue()
                .map_or(sparkshaft::delve::extra_guardians::Phase::Tell, |q| q.phase);
            crate::extra_guardians_paint::draw_guardian(
                c.0,
                trial.id.guardian(),
                (e.x, e.y),
                phase,
            );
        } else if std::ptr::eq(e, &r.enemies[0])
            && r.guardian_wave_b_trial.is_some()
            && crate::hi_canvas::is_native(c.0)
        {
            let trial = r.guardian_wave_b_trial.unwrap();
            let phase = trial
                .cue
                .map_or(sparkshaft::delve::guardian_wave_b::Phase::Tell, |q| q.phase);
            crate::guardian_wave_b_paint::boss(c.0, trial.id, (e.x, e.y), phase, reduced);
        } else if std::ptr::eq(e, &r.enemies[0])
            && r.guardian_wave_c_trial.is_some()
            && crate::hi_canvas::is_native(c.0)
        {
            let trial = r.guardian_wave_c_trial.unwrap();
            let phase = trial
                .cue
                .map_or(sparkshaft::delve::guardian_wave_c::Phase::Tell, |q| q.phase);
            crate::guardian_wave_c_paint::boss(c.0, trial.id, (e.x, e.y), phase, reduced);
        } else if e.kind >= 5 {
            crate::bestiary_paint::draw(
                c.0,
                e.kind,
                x,
                y,
                r.tick,
                e.hp * 2 <= e.max_hp,
                e.windup,
                e.recovery,
                e.marked > 0,
            );
        } else {
            enemy(
                &mut c,
                x,
                y,
                e.kind,
                e.windup > 0 && e.windup < 11,
                e.recovery > 0,
                e.marked > 0,
                r.tick,
            );
        }
        if e.hp < e.max_hp || sparkshaft::delve::guardian(e.kind) {
            let width = if sparkshaft::delve::guardian(e.kind) {
                32
            } else {
                14
            };
            let y = y - if sparkshaft::delve::guardian(e.kind) {
                17
            } else {
                15
            };
            c.r(x - width / 2, y, width, 2, INK);
            c.r(
                x - width / 2,
                y,
                width * e.hp as i32 / (e.max_hp as i32).max(1),
                1,
                RED,
            );
        }
    }
    if !reduced && r.dodge > 0 {
        for (i, (x, y)) in r.trail.iter().copied().enumerate().rev() {
            let glow = [0x658eaa, 0x57758b, 0x43566d, 0x374756][i];
            c.circle(x as i32, y as i32, (6 - i) as i32, glow, true);
        }
    }
    if let Some((x, y)) = r.mech.parked_at() {
        rudohod(&mut c, x as i32, y as i32, r.mech.armor(), false, 0);
        if r.mech_interaction_available() && r.ui_hints {
            c.t(
                "G: РУДОХОД",
                (x as i32 - 30).clamp(12, 315),
                y as i32 - 19,
                1,
                ICE,
            );
        }
    }
    if r.mech.mounted() {
        let moving = (r.px - r.trail[2].0).abs() + (r.py - r.trail[2].1).abs() > 0.8;
        let gait = if !reduced && moving {
            [0, 2, 4, 2, 0, -2, -4, -2][(r.tick / 3 % 8) as usize]
        } else {
            0
        };
        rudohod(&mut c, r.px as i32, r.py as i32, r.mech.armor(), true, gait);
        if r.mode == Mode::Fight && r.ui_hints {
            let (x, y) = (r.px as i32 - 14, r.py as i32 - 13);
            c.r(x, y, 29, 2, INK);
            c.r(
                x,
                y,
                29 * (90 - i32::from(r.mech_wave_cd.min(90))) / 90,
                1,
                ICE,
            );
        }
        if r.mech_interaction_available() && r.ui_hints {
            c.t(
                "G: ВЫЙТИ",
                (r.px as i32 - 23).clamp(12, 327),
                r.py as i32 - 19,
                1,
                ICE,
            );
        }
    } else {
        miner(
            &mut c,
            r.px as i32,
            r.py as i32,
            r.aim,
            r.tick,
            r.dodge > 0,
            r.invuln > 0,
        );
    }
    let back = (r.recoil as f32 / 7.).powi(2) * 3.;
    let held = (
        r.px + r.aim.0 * (7. - back) + r.aim.1 * 4.,
        r.py + r.aim.1 * (7. - back) - r.aim.0 * 4.,
    );
    if let Some(tool) = r.selected_melee() {
        let pose = r.melee.pose();
        let dir = pose.map_or(r.aim, |p| p.aim);
        let grip = (
            r.px + dir.0 * 6. + dir.1 * 3.,
            r.py + dir.1 * 6. - dir.0 * 3.,
        );
        crate::melee_paint::draw(c.0, tool, grip, dir);
        if let Some(pose) = pose {
            // Phase outlines encode a different shape even with reduced flashes.
            if let Some(shape) = r.melee_wave_f_cue() {
                crate::melee_paint::wave_f_cue(c.0, shape, pose.phase);
            } else if let Some(shape) = r.melee_wave_e_cue() {
                crate::melee_paint::wave_e_cue(c.0, shape, pose.phase);
            } else if let Some(shape) = r.melee_wave_d_cue() {
                crate::melee_paint::wave_d_cue(c.0, shape, pose.phase);
            } else if let Some(shape) = r.melee_wave_c_cue() {
                crate::melee_paint::wave_c_cue(c.0, shape, pose.phase);
            } else if let Some(shape) = r.melee_wave_b_cue() {
                crate::melee_paint::wave_b_cue(c.0, shape, pose.phase);
            } else {
                crate::melee_paint::telegraph(c.0, (r.px, r.py), pose);
            }
        }
    } else if r.active_gun_id() < 3 {
        gun_model(r, None).draw(c.0, held, r.aim, 0.66, true);
    } else {
        crate::gun_texture::draw(
            c.0,
            r.active_gun_id(),
            held,
            r.aim,
            0.66,
            r.tick,
            r.active_gun().map_or(0, |g| g.relics),
        );
    }
    if r.masterguns[r.weapon.min(2)] < 3 {
        c.circle(
            r.px as i32,
            r.py as i32,
            11,
            [ICE, VIOLET, GOLD][r.masterguns[r.weapon.min(2)] as usize],
            true,
        );
    }
    if !reduced && r.selected_melee().is_none() && r.recoil >= 5 {
        let x = (held.0 + r.aim.0 * 15.0) as i32;
        let y = (held.1 + r.aim.1 * 15.0) as i32;
        if (59..201).contains(&y) {
            if crate::forge_visual::effects::available(c.0) {
                crate::forge_visual::effects::muzzle(
                    c.0,
                    (x as f32, y as f32),
                    r.aim,
                    i32::from(r.recoil),
                );
            } else {
                c.circle(x, y, (r.recoil - 3) as i32, 0xfbce93, false);
                c.p(x, y, PAPER);
            }
        }
    }
    stormwork_cues::render(c.0, r);
    for b in &r.shots {
        if b.tech_brake_crossed() {
            let (x,y)=(b.x.round() as i32,b.y.round() as i32);
            c.line((x-4,y-3),(x+4,y+3),0xf2ce84,false);
            c.line((x-4,y+3),(x+4,y-3),0x91d7e5,false);
            c.p(x,y,PAPER);
        }
        if let Some((a,d))=r.primer_visible_bar(b) {
            let (x,y)=(b.x.round() as i32,b.y.round() as i32);
            let a=(a.0.round() as i32,a.1.round() as i32);
            let d=(d.0.round() as i32,d.1.round() as i32);
            c.line(a,d,0xe1a985,false);
            c.line((a.0-1,a.1+1),(d.0-1,d.1+1),0x855a58,false);
            c.r(x-1,y-1,3,3,PAPER);
            continue;
        }
        if let Some((a,d))=r.apprentice_visible_rotor(b) {
            let a=(a.0.round() as i32,a.1.round() as i32);
            let d=(d.0.round() as i32,d.1.round() as i32);
            c.line(a,d,0xcda2db,false);
            c.p(b.x.round() as i32,b.y.round() as i32,PAPER);
            continue;
        }
        if b.apprentice_high() && !b.hostile {
            let (x,y)=(b.x.round() as i32,b.y.round() as i32);
            c.line((x,y),(x,y-5),0xc5a178,false);
            c.circle(x,y-6,2,0xf4d6a5,true);
            continue;
        }
        if let Some(mark) = b.treadwork_cue() {
            let (x,y)=(b.x.round() as i32,b.y.round() as i32);
            if (19..366).contains(&x) && (59..199).contains(&y) {
                let tone = [0xa9e5e6,0xefc080,0xffd298,0xc4e2ac,0xd6b8e4,0xe1a195,0xa9e5e7][mark as usize];
                match mark {
                    0 | 3 => { c.r(x-4,y-3,3,1,tone); c.r(x+2,y+3,3,1,tone); }
                    1 | 2 => { c.r(x-3,y-4,7,1,tone); c.r(x-3,y+4,7,1,tone); }
                    4 => { c.line((x-3,y+3),(x+3,y-3),tone,false); c.p(x+3,y-4,tone); }
                    _ => { c.r(x-4,y-3,1,7,tone); c.r(x+4,y-3,1,7,tone); }
                }
            }
        }

        if b.conduit_next_screen() {
            let (x,y)=(b.x.round() as i32,b.y.round() as i32);
            c.circle(x,y,5,0xf2cd91,false);
            c.r(x-2,y-2,5,5,0x575d65);
            c.p(x,y,PAPER);
            continue;
        }
        if let Some((radius,color)) = b.aux_v_readout() {
            for i in 0..12 {
                let a=f32::from(i as u8)*std::f32::consts::TAU/12.;
                let x=(b.x+a.cos()*radius).round() as i32;
                let y=(b.y+a.sin()*radius).round() as i32;
                if (15..=369).contains(&x)&&(57..=200).contains(&y) {
                    c.p(x,y,color);
                }
            }
        }
        if let Some((kind, color)) = b.aux_machine_readout() {
            let (x, y) = (b.x.round() as i32, b.y.round() as i32);
            if (19..=365).contains(&x) && (61..=196).contains(&y) {
                match kind {
                    0 => {
                        c.circle(x, y, 3, color, false);
                        c.p(x, y, color);
                        continue;
                    }
                    1 => {
                        c.circle(x, y, 4, color, false);
                        c.line((x-3,y),(x+3,y),color,false);
                        c.line((x,y-3),(x,y+3),color,false);
                        if let Some((dx, dy)) = b.aux_machine_heading() {
                            let tip = (x + (dx * 7.).round() as i32, y + (dy * 7.).round() as i32);
                            c.line((x, y), tip, color, false);
                            c.p(tip.0, tip.1, PAPER);
                        }
                        continue;
                    }
                    2 => c.circle(x, y, 3, color, false),
                    _ => c.p(x, y, color),
                }
            }
        }
        if let Some(tips) = b.aux_shear_edges() {
            for (x, y) in tips.map(|(x, y)| (x.round() as i32, y.round() as i32)) {
                if (15..=369).contains(&x) && (57..=200).contains(&y) {
                    c.circle(x, y, 2, 0x274c40, true);
                    c.p(x, y, 0xccf9bf);
                    c.p(x + 1, y, 0x7edca4);
                }
            }
            // The rotating tips, not the center, can hit.
            continue;
        }
        if b.conduit_held() {
            let (x,y)=(b.x.round() as i32,b.y.round() as i32);
            c.circle(x, y, 4, 0xa4e0fa, false);
            c.line((x-5,y),(x-2,y),0xc5f1f3,false);
            c.line((x+2,y),(x+5,y),0xc5f1f3,false);
            c.p(x, y, PAPER);
            continue;
        }
        if r.optical_shadow_held(b) {
            let (x, y) = (b.x.round() as i32, b.y.round() as i32);
            c.circle(x, y, 3, 0xad9bdf, false);
            c.p(x, y, PAPER);
            continue;
        }
        if crate::forge_visual::effects::available(c.0) {
            crate::forge_visual::effects::shot(
                c.0,
                (b.x, b.y),
                (b.vx, b.vy),
                b.hostile,
                b.bounced,
                b.ghost,
            );
            continue;
        }
        let (x, y) = (b.x as i32, b.y as i32);
        let col = if b.hostile { RED } else { ICE };
        c.line(
            (x - (b.vx * 1.6) as i32, y - (b.vy * 1.6) as i32),
            (x, y),
            col,
            false,
        );
        c.r(x - 1, y - 1, 3, 3, if b.bounced { GOLD } else { col });
        c.p(x, y, if b.ghost { VIOLET } else { PAPER });
    }
    ranged_threadwork_paint::show(c.0, r);
    ranged_clearance_paint::show(c.0, r);
    aim_brackets(&mut c, r);
    hud(&mut c, r, controls);
    if r.mode == Mode::Fight {
        pair_panel::combat_hud(&mut c, r);
    }
    match r.mode {
        Mode::Reward => draft(&mut c, r, controls),
        Mode::Fork => forks(&mut c, r, reduced, controls),
        Mode::Pause | Mode::Dead | Mode::Won => contract(&mut c, r, &r.mode),
        Mode::Transit => {
            let blades = (15 - (r.transit as i32 - 15).abs()).max(0);
            let blade = (W / 2) * blades / 15;
            for x in [0, W - blade] {
                c.r(x, 0, blade, H, INK);
                c.r(x + blade - 2, 0, 2, H, 0x824950);
            }
            if blades > 7 {
                let next = if r.endless_floor > 0 {
                    sparkshaft::endless::floor(r.endless_floor.saturating_add(1), r.next_route)
                } else {
                    delve_layout::room(r.room + 1, r.next_route)
                };
                c.center("ШЛЮЗ", 192, 95, 2, GOLD);
                c.center(next.title, 192, 114, 1, PAPER);
            }
        }
        Mode::Fight => spells(&mut c, r, controls),
        Mode::Title => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sparkshaft::{delve::Input, delve_layout};

    #[test]
    fn seeded_fork_does_not_dim_the_arena() {
        let mut r = Run::new();
        r.mode = Mode::Fork;
        r.run_seed = 1;
        r.bench_ui = false;
        let mut out = vec![0; (W * H * 4) as usize];
        let mut c = Canvas(&mut out);
        c.r(0, 0, W, H, 0x223344);
        forks(&mut c, &r, true, None);
        let middle = ((100 * W + 192) * 4) as usize;
        assert_eq!(&out[middle..middle + 4], &[0x22, 0x33, 0x44, 255]);
        let footer = ((204 * W + 365) * 4) as usize;
        assert_eq!(&out[footer..footer + 4], &[0x10, 0x0e, 0x19, 255]);
    }

    #[test]
    fn rainbow_contour_draws_the_same_binding_used_by_its_footstep_interaction() {
        use bevy::prelude::{ButtonInput, KeyCode};
        use sparkshaft::delve::side_contour::{Contour, EVENT, PANELS};
        let mut r = Run::new();
        let seed = (1..4096)
            .find(|&s| {
                r.resume_seeded(3, 3, 1, s);
                r.side_event == EVENT
            })
            .unwrap();
        assert_eq!(r.mode, Mode::Fork);
        let order = Contour::order(seed, r.room);
        let position = PANELS[order[0]];
        (r.px, r.py) = (position.0 as f32, position.1 as f32);

        for density in [1, 4] {
            let stride = (W * density * 4) as usize;
            let caption = |out: &[u8]| {
                ((161 * density) as usize..(178 * density) as usize)
                    .flat_map(|y| {
                        let row = y * stride;
                        &out[row + (140 * density * 4) as usize..row + (244 * density * 4) as usize]
                    })
                    .copied()
                    .collect::<Vec<_>>()
            };
            let frame = |controls: Option<&Controls>| {
                let mut out = vec![0; stride * (H * density) as usize];
                world_contour(&mut Canvas(&mut out), &r, controls);
                caption(&out)
            };
            let expected = |key| {
                let mut out = vec![0; stride * (H * density) as usize];
                let text = format!("{key}: {} > {} > {}", order[0]+1, order[1]+1, order[2]+1);
                world_label(&mut Canvas(&mut out), 192, 162, &text, ICE);
                caption(&out)
            };
            let mut keys = Controls::default();
            assert_eq!(frame(None), expected("F"));
            assert_eq!(frame(Some(&keys)), expected("F"));
            keys.set(BindingAction::ForkInteract, Some(KeyCode::F12), None).unwrap();
            assert_eq!(frame(Some(&keys)), expected("F12"));
            assert_ne!(frame(None), frame(Some(&keys)));
        }
        let mut controls = Controls::default();
        controls.set(BindingAction::ForkInteract, Some(KeyCode::F12), None).unwrap();
        for (key, progress) in [(KeyCode::KeyF, 0), (KeyCode::F12, 1)] {
            let mut input = ButtonInput::default();
            input.press(key);
            let forge = controls.just(&input, BindingAction::ForkInteract);
            r.step(Input { forge, ..Input::default() });
            assert_eq!(r.contour.progress, progress);
        }
    }

    #[test]
    fn auto_target_corners_mark_only_one_live_enemy_and_clip_to_the_arena() {
        let mut r = Run::new();
        r.step(Input {
            confirm: true,
            ..Default::default()
        });
        assert!(!r.enemies.is_empty());
        r.enemies[0].x = 182.;
        r.enemies[0].y = 120.;
        r.enemies[0].kind = 0;
        r.auto_aim = true;
        r.aim_target = Some(0);
        let mut out = vec![0; (W * H * 4) as usize];
        aim_brackets(&mut Canvas(&mut out), &r);
        let base = ((120 - 12) * W + 182 - 13) as usize * 4;
        assert_eq!(&out[base..base + 4], &[0x8b, 0xfd, 0xff, 255]);
        let altered: Vec<_> = out
            .chunks_exact(4)
            .enumerate()
            .filter(|(_, pix)| pix[3] != 0)
            .map(|(i, _)| (i as i32 % W, i as i32 / W))
            .collect();
        assert_eq!(altered.len(), 56);
        assert!(
            altered
                .iter()
                .all(|&(x, y)| (168..=196).contains(&x) && (107..=133).contains(&y))
        );

        r.enemies[0].kind = 4;
        r.enemies[0].x = 18.;
        r.enemies[0].y = 59.;
        out.fill(0);
        aim_brackets(&mut Canvas(&mut out), &r);
        assert!(out.chunks_exact(4).any(|p| p[3] != 0));
        assert!(out.chunks_exact(4).enumerate().all(|(i, p)| p[3] == 0
            || (16..368).contains(&(i as i32 % W)) && (57..204).contains(&(i as i32 / W))));

        out.fill(0);
        r.auto_aim = false;
        aim_brackets(&mut Canvas(&mut out), &r);
        r.auto_aim = true;
        r.mode = Mode::Pause;
        aim_brackets(&mut Canvas(&mut out), &r);
        r.mode = Mode::Fight;
        r.enemies[0].hp = 0;
        aim_brackets(&mut Canvas(&mut out), &r);
        r.aim_target = None;
        aim_brackets(&mut Canvas(&mut out), &r);
        assert!(out.iter().all(|&b| b == 0));
    }

    #[test]
    fn raster_modes_real_font_and_spell_states() {
        let mut r = Run::new();
        let mut out = vec![0; (W * H * 4) as usize];
        paint(&mut out, &r);
        assert!(out.chunks_exact(4).all(|p| p[3] == 255));
        let title = out.clone();
        r.step(Input {
            confirm: true,
            ..Default::default()
        });
        paint(&mut out, &r);
        assert_ne!(out, title);
        let locked = out.clone();
        r.spells_unlocked = 0b00101;
        paint(&mut out, &r);
        let bottom = (W * 204 * 4) as usize;
        assert_ne!(out[bottom..], locked[bottom..]);
        let ready = out.clone();
        r.spell_cooldown[2] = sparkshaft::delve::SPELL_COOLDOWNS[2];
        paint(&mut out, &r);
        assert_ne!(out[bottom..], ready[bottom..]);
        for mode in [
            Mode::Pause,
            Mode::Dead,
            Mode::Reward,
            Mode::Fork,
            Mode::Won,
            Mode::Transit,
        ] {
            r.mode = mode;
            r.offers = r.build.offers(1, 0);
            r.last_spell_reward = Some(0);
            r.transit = 15;
            paint(&mut out, &r);
            assert_ne!(out, ready);
        }
        let mut palettes = Vec::new();
        r.mode = Mode::Fight;
        for n in [0, 12, 24, 36] {
            r.room = n;
            r.layout = delve_layout::room(n, 0);
            paint(&mut out, &r);
            let xy = (W * 172 + 96) * 4;
            palettes.push(out[xy as usize..(xy + 3) as usize].to_vec());
        }
        palettes.sort();
        palettes.dedup();
        assert_eq!(palettes.len(), 4);
    }
}

#[cfg(test)]
mod spatial_raster_tests {
    use super::paint_adjusted;
    use sparkshaft::delve::{Input, Mode, Run};
    fn clear(id: usize) -> Run {
        let mut r = Run::new();
        r.step(Input {
            confirm: true,
            ..Default::default()
        });
        assert_eq!(r.mode, Mode::Fight);
        r.layout.cover.clear();
        r.props.clear();
        r.px = 130.;
        r.py = 110.;
        r.auto_aim = false;
        for (i, e) in r.enemies.iter_mut().enumerate() {
            e.x = 283. + i as f32 * 30.;
            e.y = 154.;
            e.hp = 20;
        }
        r.gun_ids[0] = id as u16;
        r
    }
    #[test]
    fn real_spatial_thread_and_dock_are_visible_in_reduced_motion() {
        for id in [51, 53] {
            let mut run = clear(id);
            run.step(Input {
                fire: true,
                ax: 1,
                ..Default::default()
            });
            for _ in 0..9 {
                run.step(Input::default());
            }
            let (at, col) = if id == 51 {
                let t = run.spatial_thread().unwrap();
                (
                    ((t.a.0 + t.b.0) / 2., (t.a.1 + t.b.1) / 2.),
                    [0xee, 0x9f, 0xb7],
                )
            } else {
                (run.spatial_dock().unwrap().at, [0x78, 0xc6, 0xc5])
            };
            let mut native = vec![0; 1536 * 864 * 4];
            paint_adjusted(&mut native, &run, true);
            let (x, y) = ((at.0.round() as usize) * 4, (at.1.round() as usize) * 4);
            let n = (y - 20..y + 20)
                .flat_map(|v| (x - 27..x + 27).map(move |u| 4 * (v * 1536 + u)))
                .filter(|&n| native[n..n + 3] == col)
                .count();
            assert!(n > 48, "model {id}");
        }
    }
}

#[cfg(test)]
mod optical_raster_tests {
    use super::paint_adjusted;
    use sparkshaft::delve::{Hazard, Input, Run};

    #[test]
    fn real_warning_and_bodily_leash_are_legible_at_native_reduced_motion() {
        for id in [57u16, 58] {
            let mut r = Run::new();
            r.step(Input {
                confirm: true,
                ..Input::default()
            });
            r.layout.cover.clear();
            r.props.clear();
            r.px = 152.;
            r.py = 110.;
            r.auto_aim = false;
            for (i, e) in r.enemies.iter_mut().enumerate() {
                e.x = 189. + i as f32 * 55.;
                e.y = if id == 58 { 110. } else { 145. };
                e.hp = 60;
                e.windup = 70;
            }
            r.gun_ids[0] = id;
            if id == 57 {
                r.difficulty = 4;
                r.hazards.push(Hazard {
                    kind: 0,
                    x: 185.,
                    y: 110.,
                    radius: 18.,
                    warn: 60,
                    active: 8,
                });
            }
            r.step(Input {
                fire: true,
                ax: 1,
                ..Input::default()
            });
            for _ in 0..9 {
                r.step(Input::default());
            }
            let (center, tone) = if id == 57 {
                (r.optical_delayed().next().unwrap(), [0xf6, 0xe3, 0xaa])
            } else {
                (r.optical_leash_line().unwrap().1, [0xbe, 0xcd, 0xf1])
            };
            let mut dst = vec![0; 1536 * 864 * 4];
            paint_adjusted(&mut dst, &r, true);
            let (x, y) = (
                (center.0.round() as usize) * 4,
                (center.1.round() as usize) * 4,
            );
            let pixels = (y - 48..y + 18)
                .flat_map(|v| (x - 30..x + 30).map(move |u| (v * 1536 + u) * 4))
                .filter(|&i| dst[i..i + 3] == tone)
                .count();
            assert!(pixels > 20, "missing world-space cue for {id}");
        }
    }
}

#[cfg(test)]
mod signal_raster_tests {
    use super::paint_adjusted;
    use sparkshaft::delve::{Input, Run, ranged_wave_e::BeatPhase};

    fn duel(id: u16) -> Run {
        let mut r = Run::new();
        r.step(Input {
            confirm: true,
            ..Input::default()
        });
        r.layout.cover.clear();
        r.props.clear();
        r.px = 155.;
        r.py = 110.;
        r.auto_aim = false;
        r.gun_ids[0] = id;
        for (i, e) in r.enemies.iter_mut().enumerate() {
            e.x = 260. + i as f32 * 36.;
            e.y = 159.;
            e.hp = 60;
            e.windup = 100;
        }
        r
    }
    fn fire(r: &mut Run) {
        r.step(Input {
            fire: true,
            ax: 1,
            ..Input::default()
        });
    }
    fn native_tone(r: &Run, (x, y): (f32, f32), tone: [u8; 3]) -> usize {
        let mut dst = vec![0; 1536 * 864 * 4];
        paint_adjusted(&mut dst, r, true);
        let (x, y) = (x.round() as usize * 4, y.round() as usize * 4);
        (y - 27..y + 27)
            .flat_map(|v| (x - 27..x + 27).map(move |u| (v * 1536 + u) * 4))
            .filter(|&i| dst[i..i + 3] == tone)
            .count()
    }
    #[test]
    fn actual_reflected_beat_has_steady_distinct_early_and_open_materials() {
        let mut r = duel(65);
        fire(&mut r);
        let mark = r.signal_beat().unwrap();
        assert_eq!(mark.phase, BeatPhase::Before);
        assert!(native_tone(&r, mark.pos, [0xb8, 0x8b, 0x60]) > 50);
        for _ in 0..9 {
            r.step(Input {
                dy: 1,
                ..Input::default()
            });
        }
        for _ in 0..21 {
            r.step(Input::default());
        }
        let mark = r.signal_beat().unwrap();
        assert_eq!(mark.phase, BeatPhase::Open);
        assert!(native_tone(&r, mark.pos, [0xf2, 0xd9, 0x99]) > 50);
    }
    #[test]
    fn actual_paused_hostile_round_keeps_a_visible_steady_cue() {
        let mut r = duel(66);
        r.enemies[0].kind = 1;
        r.enemies[0].x = 189.;
        r.enemies[0].y = 110.;
        r.enemies[0].windup = 1;
        r.enemies[0].attack_dir = (-1., 0.);
        fire(&mut r);
        for _ in 0..8 {
            if r.signal_suspended().is_some() {
                break;
            }
            r.step(Input::default());
        }
        let (pos, _) = r.signal_suspended().unwrap();
        assert!(native_tone(&r, pos, [0xc0, 0xb5, 0xeb]) > 40);
    }
}

#[cfg(test)]
mod counterplay_raster_tests {
    use super::paint_adjusted;
    use sparkshaft::delve::{Input, Run};
    #[test]
    fn actual_dash_trigger_and_release_window_keep_distinct_native_cues() {
        for id in [72, 77] {
            let mut r = Run::new();
            r.step(Input {
                confirm: true,
                ..Input::default()
            });
            r.layout.cover.clear();
            r.props.clear();
            r.px = 140.;
            r.py = 110.;
            r.auto_aim = false;
            r.gun_ids[0] = id;
            for (i, e) in r.enemies.iter_mut().enumerate() {
                e.x = 260. + i as f32 * 36.;
                e.y = 159.;
                e.hp = 60;
                e.windup = 100;
            }
            let held = Input {
                fire: true,
                ax: 1,
                ..Input::default()
            };
            r.step(held);
            for _ in 0..8 {
                r.step(if id == 72 { Input::default() } else { held });
            }
            let (at, tone) = if id == 72 {
                (r.counterplay_shunt().unwrap(), [0x83, 0xce, 0xe9])
            } else {
                assert!(r.shots.is_empty() && r.counterplay_release().unwrap().1 >= 8);
                ((r.px, r.py + 13.), [0xd4, 0xe7, 0xa5])
            };
            let mut dst = vec![0; 1536 * 864 * 4];
            paint_adjusted(&mut dst, &r, true);
            let (x, y) = (at.0.round() as usize * 4, at.1.round() as usize * 4);
            let hits = (y - 16..y + 17)
                .flat_map(|v| (x - 25..x + 26).map(move |u| (v * 1536 + u) * 4))
                .filter(|&i| dst[i..i + 3] == tone)
                .count();
            assert!(hits > 30, "missing reduced-motion cue for {id}");
        }
    }
}
