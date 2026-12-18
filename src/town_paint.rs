// SPDX-License-Identifier: GPL-3.0-only
//! The surface station, drawn in the same fixed pixel plane as the mine.
use crate::{font, town_runtime::Town};
use sparkshaft::{
    town::{NPCS, SHOP_DESC, SHOP_NAMES},
    town_contracts::CONTRACTS,
};

const W: i32 = 384;
const H: i32 = 216;
type C = u32;
const INK: C = 0x111a26;
const DARK: C = 0x202c3b;
const GOLD: C = 0xefb46d;
const PAPER: C = 0xf2deb7;
const ICE: C = 0x88d7cf;
const MUTE: C = 0xb6b8bf;
const RUST: C = 0x855446;
const RED: C = 0xd07667;
struct Canvas<'a>(&'a mut [u8]);
impl Canvas<'_> {
    fn r(&mut self, x: i32, y: i32, w: i32, h: i32, c: C) {
        font::rect(self.0, x, y, w, h, c);
    }
    fn icon(&mut self, kind: crate::ui_icons::Icon, x: i32, y: i32) {
        crate::inventory_icons::draw(
            self.0,
            kind,
            crate::inventory_icons::Frame { x, y, w: 7, h: 7 },
            false,
        );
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
        font::label(self.0, s, x, y, scale, col);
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
        self.r(x - 3, y + 3, w + 5, h + 2, INK);
        self.r(x, y, w, h, DARK);
        font::brushed_face(self.0, x, y, w, h, DARK);
        self.border(x, y, w, h, col);
        self.r(x + 1, y + 1, w - 2, 2, 0x352a36);
        for x in [x + 3, x + w - 5] {
            self.r(x, y + 4, 2, 2, col);
            self.r(x, y + h - 5, 2, 2, col);
            font::bolt(self.0, x + 1, y + 4);
            font::bolt(self.0, x + 1, y + h - 4);
        }
    }
}
const STATION: [&str; 9] = [
    "ПОДЪЁМНИК",
    "ЛАВКА",
    "МЕХАНИК",
    "КУХНЯ",
    "КОНТРАКТЫ",
    "СНАБЖЕНИЕ",
    "КАРТЫ",
    "АРХИВ",
    "МАГ",
];
const COLORS: [C; 9] = [
    0xe9a062, 0x9aca98, 0xe9b35d, 0x93d9cb, 0xe9958e, 0xbd9be3, 0x7bb4e1, 0xe0b894, 0xc98ce4,
];

fn noise(x: i32, y: i32) -> u32 {
    ((x as u32).wrapping_mul(2654435761) ^ ((y as u32).wrapping_mul(2246822519))).rotate_right(11)
}

fn rivet(c: &mut Canvas<'_>, x: i32, y: i32) {
    c.r(x, y, 2, 2, 0x7d695b);
    c.p(x, y, 0xb29777);
    c.p(x + 1, y + 1, 0x342936);
}

fn lamp(c: &mut Canvas<'_>, x: i32, y: i32, color: C, tick: u32) {
    c.r(x - 3, y - 3, 7, 10, INK);
    c.r(x - 2, y - 2, 5, 7, RUST);
    c.r(x - 1, y, 3, 3, color);
    if tick / 37 % 5 != 4 {
        c.p(x, y + 1, PAPER);
    }
    c.r(x - 1, y + 5, 3, 2, 0x9c6a51);
    c.r(x - 8, y + 7, 17, 1, 0x665041);
}

fn crate_stack(c: &mut Canvas<'_>, x: i32, y: i32, w: i32) {
    c.r(x + 2, y + 2, w, 10, 0x282132);
    c.r(x, y, w, 9, 0x6a443a);
    c.r(x, y, w, 2, 0xa47453);
    c.border(x, y, w, 9, 0x875b46);
    c.line((x + 1, y + 7), (x + w - 2, y + 1), 0xaa7757, false);
    c.p(x + 1, y + 1, 0xd18e64);
}

fn place(c: &mut Canvas<'_>, i: usize, x: i32, y: i32, active: bool, tick: u32) {
    let gold = COLORS[i];
    if i == 8 {
        // Ruta stands in the aisle rather than building a stall across it.
        c.r(x - 15, y - 32, 31, 10, INK);
        c.border(x - 15, y - 32, 31, 10, if active { gold } else { RUST });
        c.center(STATION[i], x, y - 30, 1, if active { PAPER } else { gold });
        c.circle(x, y - 1, 15, 0x826191, true);
        for dx in [-17, 16] {
            c.r(x + dx - 1, y + 1, 3, 4, 0xab784f);
            c.r(x + dx - 2, y + 4, 5, 2, 0x6a483d);
            let tint = if (tick / 12 + (dx > 0) as u32) % 4 == 0 {
                ICE
            } else {
                gold
            };
            c.p(x + dx, y, tint);
            c.p(x + dx, y - 1, tint);
        }
        c.r(x - 23, y + 5, 47, 10, INK);
        c.border(x - 23, y + 5, 47, 10, if active { gold } else { 0x755473 });
        return;
    }
    // All stall sprites are drawn behind their owner and leave the tile promenade open.
    c.r(x - 32, y - 34, 64, 23, 0x272031);
    c.r(x - 29, y - 33, 58, 18, 0x3a3038);
    c.r(x - 25, y - 31, 50, 16, 0x4d393d);
    c.r(x - 30, y - 35, 60, 2, 0x947056);
    c.r(x - 31, y - 32, 3, 20, 0x674750);
    c.r(x + 28, y - 32, 3, 20, 0x674750);
    c.r(x - 29, y - 15, 58, 2, 0x8d6856);
    c.r(x - 28, y - 13, 56, 2, INK);
    for e in [-29, 27] {
        rivet(c, x + e, y - 32);
    }
    match i {
        0 => {
            c.r(x - 12, y - 31, 24, 17, INK);
            c.r(x - 9, y - 30, 18, 15, 0x4e3b46);
            for k in -2..=2 {
                c.r(x + k * 4, y - 29, 2, 13, 0x9e7956);
            }
            c.r(x - 12, y - 22, 24, 2, 0xc1895b);
            c.r(x + 15, y - 30, 9, 10, 0x785645);
            c.p(x + 18, y - 25, ICE);
            c.r(x - 20, y - 25, 4, 10, 0xb67c53);
        }
        1 => {
            for s in 0..4 {
                c.r(x - 21 + s * 11, y - 29, 9, 13, 0x674245);
                c.r(
                    x - 20 + s * 11,
                    y - 28,
                    7,
                    9,
                    if s % 2 == 0 { 0xd99770 } else { 0x9f6570 },
                );
                c.r(x - 20 + s * 11, y - 22, 7, 2, 0x5d4149);
            }
            crate_stack(c, x - 24, y - 18, 13);
            crate_stack(c, x + 13, y - 17, 12);
        }
        2 => {
            c.circle(x + 12, y - 24, 7, 0xb77b50, false);
            c.circle(x + 12, y - 24, 4, 0xc08d60, false);
            let spoke = [(0, 5), (3, 3), (5, 0), (3, -3)][(tick as usize / 8) % 4];
            c.line(
                (x + 12 - spoke.0, y - 24 - spoke.1),
                (x + 12 + spoke.0, y - 24 + spoke.1),
                GOLD,
                false,
            );
            c.r(x - 21, y - 29, 5, 15, 0x8e593e);
            c.r(x - 19, y - 27, 14, 4, 0xa86d4f);
            c.r(x - 20, y - 22, 11, 5, 0x454451);
            c.p(x - 14, y - 20, ICE);
        }
        3 => {
            c.r(x - 8, y - 31, 17, 15, 0x426064);
            c.r(x - 2, y - 28, 5, 10, 0xafd9bc);
            c.r(x - 5, y - 25, 11, 4, 0xafd9bc);
            for q in 0..3 {
                c.r(
                    x + 12 + q * 4,
                    y - 24,
                    2,
                    8,
                    [0x81b3aa, 0xbfa18a, 0x689da4][q as usize],
                );
                c.p(x + 12 + q * 4, y - 25, PAPER);
            }
        }
        4 => {
            c.border(x - 20, y - 31, 40, 17, 0xaa7453);
            c.r(x - 19, y - 30, 38, 15, 0x573e38);
            for q in 0..4 {
                let v = y - 29 + (q * 7) % 4;
                c.r(
                    x - 16 + q * 8,
                    v,
                    6,
                    9,
                    if q == 0 { GOLD } else { 0xc5ac87 },
                );
                c.r(x - 15 + q * 8, v + 3, 4, 1, 0x8c6b5b);
                c.p(x - 13 + q * 8, v, RED);
            }
        }
        5 => {
            crate_stack(c, x - 22, y - 24, 17);
            crate_stack(c, x - 10, y - 31, 12);
            crate_stack(c, x + 8, y - 24, 17);
            c.r(x + 16, y - 30, 5, 8, 0x9a7365);
        }
        6 => {
            c.r(x - 22, y - 29, 33, 13, 0xb8a084);
            c.r(x - 21, y - 28, 31, 11, 0xd0b698);
            c.line((x - 19, y - 20), (x - 8, y - 25), 0x6c8984, false);
            c.line((x - 8, y - 25), (x + 4, y - 20), 0x6c8984, false);
            c.circle(x + 18, y - 24, 5, 0xb68252, false);
            c.line((x + 15, y - 21), (x + 21, y - 27), ICE, false);
        }
        _ => {
            for j in -2..=2 {
                c.r(x + j * 9 - 4, y - 29, 8, 13, 0x654e4b);
                c.r(
                    x + j * 9 - 3,
                    y - 27 + (j & 1),
                    2,
                    8,
                    [0x847197, 0xaa725c, 0xbd956d][(j + 2) as usize % 3],
                );
                c.r(x + j * 9, y - 27, 2, 8, 0xaa8e68);
            }
            c.r(x - 23, y - 20, 46, 2, 0x916a52);
        }
    }
    lamp(c, x - 32, y - 18, gold, tick + i as u32 * 7);
    lamp(c, x + 32, y - 18, gold, tick + i as u32 * 7);
    c.r(
        x - 23,
        y + 5,
        47,
        10,
        if active { 0x553f35 } else { 0x292434 },
    );
    c.border(x - 23, y + 5, 47, 10, if active { gold } else { 0x59474c });
    // Name is above the kiosk. Station fascia gives functional wayfinding.
    c.center(STATION[i], x, y - 44, 1, if active { PAPER } else { gold });
}

fn sprite(c: &mut Canvas<'_>, i: usize, x: i32, y: i32, tick: u32, player: bool) {
    if player {
        crate::hi_actors::hero(c.0, x, y, (0.0, 0.0), tick, false, false, true);
    } else {
        crate::hi_actors::npc(c.0, i, x, y, tick);
    }
}

fn station_screen(c: &mut Canvas<'_>, h: &Town, controls: Option<&crate::controls::Controls>) {
    use crate::controls::{Action, key_label};
    let key = |action: Action| {
        key_label(controls.map_or_else(|| action.default_binding(), |map| map.binding(action)).primary)
    };
    let talk = key(Action::TownTalk);
    let bag = key(Action::Bag);

    let native = crate::hi_canvas::is_native(c.0);
    if native {
        crate::hi_environment::town(c.0);
    } else {
        c.r(0, 0, W, H, 0x211c28);
        // Riveted masonry above a continuous open floor; brass conduits frame both rows.
        for y in (28..195).step_by(9) {
            for x in (11..379).step_by(17) {
                let v = noise(x, y) % 4;
                c.r(
                    x - (y % 2) * 7,
                    y,
                    16,
                    8,
                    [0x342c36, 0x362e38, 0x393038, 0x373035][v as usize],
                );
                if v == 2 {
                    c.p(x + 3, y + 1, 0x4a3b3d);
                    c.p(x + 4, y + 1, 0x4a3b3d);
                }
            }
        }
        for y in [28, 99, 166] {
            c.r(4, y, 376, 2, 0x5c4a4b);
            c.r(6, y + 2, 372, 5, 0x4b3b40);
            c.r(10, y + 6, 364, 1, 0xa67658);
            for x in (14..378).step_by(24) {
                rivet(c, x, y + 3);
            }
        }
        for x in [9, 104, 192, 278, 373] {
            c.r(x, 30, 4, 162, 0x342833);
            c.r(x, 32, 1, 156, 0x755347);
            for y in [33, 92, 114, 159, 182] {
                c.r(x - 1, y, 6, 3, 0x9a6d54);
                c.p(x, y, 0xc38963);
            }
        }
        for y in [108, 174, 189] {
            c.r(15, y, 355, 1, 0x504047);
            for x in (18..370).step_by(11) {
                c.r(x, y + 3, 4, 1, 0x514246);
            }
        }
        // Left-to-right central track with brass crossing buttons; every NPC has a nameplate.
        for x in (16..374).step_by(14) {
            c.r(x, 112, 3, 1, 0x936b52);
            c.r(x + 1, 113, 1, 1, 0x826149);
        }
    }
    for (i, n) in NPCS.iter().enumerate() {
        let active = h.near == Some(i);
        if !native {
            place(c, i, n.x, n.y, active, h.tick);
        }
        if active {
            c.circle(n.x, n.y - 1, 12, 0xb9855f, true);
            c.p(n.x, n.y - 20, GOLD);
        }
        sprite(c, i, n.x, n.y, h.tick, false);
        c.center(n.name, n.x, n.y + 7, 1, if active { GOLD } else { PAPER });
    }
    sprite(c, 9, h.x.round() as i32, h.y.round() as i32, h.tick, true);
    c.r(0, 0, W, 28, INK);
    c.r(0, 27, W, 1, RUST);
    c.t("МЕДНЫЙ ПОСЁЛОК", 12, 5, 2, GOLD);
    c.t("ПОСЛЕДНЯЯ СТАНЦИЯ ПЕРЕД ШАХТОЙ", 13, 19, 1, MUTE);
    c.icon(crate::ui_icons::Icon::Artifact(0), 207, 8);
    let artifact_key = if bag.chars().count() <= 5 {
        format!("{bag}: ВЕЩИ")
    } else {
        bag.to_owned()
    };
    c.t(&artifact_key, 217, 8, 1, ICE);
    c.icon(crate::ui_icons::Icon::Coin, 286, 7);
    c.icon(crate::ui_icons::Icon::Contract, 284, 19);
    c.t(&format!("ЖЕТОНЫ {:03}", h.profile.tokens), 295, 7, 1, GOLD);
    c.t(
        &format!(
            "ДЕЛА {}/{}",
            h.profile.completed.count_ones(),
            CONTRACTS.len()
        ),
        294,
        19,
        1,
        ICE,
    );
    c.r(0, 193, W, 23, INK);
    c.r(0, 193, W, 1, RUST);
    if let Some(i) = h.near.and_then(|i| NPCS.get(i)) {
        c.center(
            &format!("{talk} / ENTER  ПОГОВОРИТЬ: {}", i.name),
            192,
            204,
            1,
            GOLD,
        );
    } else {
        let walk = [Action::TownMoveLeft, Action::TownMoveUp, Action::TownMoveDown, Action::TownMoveRight];
        let shown = walk.into_iter()
            .map(|action| key(action))
            .collect::<Vec<_>>().join(" ");
        c.center(&format!("{shown} ХОД    {talk} / ENTER РАЗГОВОР"), 192, 204, 1, PAPER);
    }
}

fn conversation(c: &mut Canvas<'_>, h: &Town, i: usize) {
    let Some(n) = NPCS.get(i) else { return };
    c.dim();
    let accent = COLORS[i];
    c.plate(20, 46, 344, 137, accent);
    c.r(32, 59, 40, 44, 0x372c39);
    c.border(32, 59, 40, 44, RUST);
    sprite(c, i, 52, 90, h.tick, false);
    c.t(n.name, 83, 56, 2, accent);
    c.fit(n.role, 84, 76, 43, MUTE);
    c.r(83, 86, 268, 1, RUST);
    let talk = n
        .lines
        .get(h.line % n.lines.len().max(1))
        .copied()
        .unwrap_or("");
    c.wrap(talk, 84, 94, 43, 3, PAPER);
    if i == 0 {
        c.fit(
            if h.resumable {
                "1 ПРОДОЛЖИТЬ ВЫЛАЗКУ   2 НОВАЯ"
            } else {
                "2 НАЧАТЬ НОВУЮ ВЫЛАЗКУ"
            },
            33,
            131,
            52,
            ICE,
        );
    } else if (1..=3).contains(&i) {
        let item = i - 1;
        let icon = if i == 2 {
            crate::ui_icons::Icon::Stamina
        } else if i == 3 {
            crate::ui_icons::Icon::Artifact(3)
        } else {
            crate::ui_icons::Icon::Medkit
        };
        c.icon(icon, 345, 58);
        let qty = if item == 0 {
            h.profile.medkits
        } else {
            h.profile.ranks[item - 1]
        };
        c.fit(SHOP_NAMES[item], 34, 121, 25, accent);
        let price = h
            .profile
            .price(item)
            .map(|p| format!("{} ЖЕТОНОВ", p))
            .unwrap_or_else(|| "ПРЕДЕЛ".into());
        c.fit(&format!("{} / У ТЕБЯ {}", price, qty), 183, 121, 28, PAPER);
        c.wrap(SHOP_DESC[item], 34, 132, 52, 2, MUTE);
        c.t("ENTER КУПИТЬ", 34, 151, 1, ICE);
        if i == 2 {
            c.icon(crate::ui_icons::Icon::Blueprint, 183, 151);
            c.t("G ЧЕРТЕЖИ", 193, 151, 1, GOLD);
        }
    } else if i == 4 || i == 5 {
        c.t("ENTER ОТКРЫТЬ КОНТРАКТЫ", 34, 135, 1, ICE);
        if i == 5 {
            c.t("G ЗАЛ СЕМИ СТРАЖЕЙ", 34, 149, 1, GOLD);
        }
    } else if i == 6 {
        c.r(28, 92, 328, 58, INK);
        c.wrap(
            sparkshaft::endless::story_at(h.profile.plot_depth()),
            34,
            101,
            49,
            4,
            PAPER,
        );
    } else if i == 7 {
        c.t(
            &format!(
                "ENTER АРХИВ ОРУЖИЯ / ДЕЛА {}/{}",
                h.profile.completed.count_ones(),
                CONTRACTS.len()
            ),
            34,
            135,
            1,
            ICE,
        );
    } else if i == 8 {
        c.icon(crate::ui_icons::Icon::Spell(1), 34, 128);
        c.t("ENTER ГРИМУАР", 45, 129, 1, ICE);
        c.t("G УРОКИ РУТЫ", 209, 129, 1, GOLD);
        let school = h
            .hero
            .school
            .and_then(|id| sparkshaft::hero_progress::SCHOOL_NAMES.get(usize::from(id)))
            .copied()
            .unwrap_or("НЕ ВЫБРАНА");
        c.fit(
            &format!("УРОВЕНЬ {} / ШКОЛА: {}", h.hero.level(), school),
            34,
            146,
            53,
            MUTE,
        );
    }
    if i == 0 && h.descent.unlocked {
        c.fit(
            &format!("3 БЕСКОНЕЧНЫЙ СПУСК / РЕКОРД {}", h.descent.best),
            34,
            149,
            53,
            ICE,
        );
    }
    if let Some(msg) = h.message {
        c.fit(msg, 34, 161, 53, GOLD);
    }
    c.fit("F СЛЕДУЮЩАЯ РЕПЛИКА       ESC НАЗАД", 34, 173, 53, PAPER);
}

fn trials(c: &mut Canvas<'_>, h: &Town) {
    use sparkshaft::bestiary_boss::BOSSES;
    c.dim();
    c.plate(17, 35, 350, 160, GOLD);
    c.center("ЗАЛ СЕМИ СТРАЖЕЙ", 192, 45, 2, GOLD);
    for (i, b) in BOSSES.iter().enumerate() {
        let y = 68 + i as i32 * 12;
        if i == h.trial_selected {
            c.r(30, y - 2, 323, 11, 0x4e3b3e);
        }
        c.t(
            &format!("{} {}", i + 1, b.name),
            35,
            y,
            1,
            if i == h.trial_selected { GOLD } else { PAPER },
        );
    }
    let b = &BOSSES[h.trial_selected];
    c.wrap(b.desc, 35, 154, 49, 2, ICE);
    c.center(
        "1-7 ИЛИ СТРЕЛКИ · ENTER ВОЙТИ · ESC НАЗАД",
        192,
        180,
        1,
        PAPER,
    );
}

fn contracts(c: &mut Canvas<'_>, h: &Town) {
    c.dim();
    c.plate(16, 35, 352, 157, GOLD);
    c.t("ДОСКА КОНТРАКТОВ", 28, 45, 2, GOLD);
    c.icon(crate::ui_icons::Icon::Contract, 310, 49);
    c.t(
        &format!("{}/{}", h.profile.completed.count_ones(), CONTRACTS.len()),
        320,
        49,
        1,
        ICE,
    );
    let wins = h.profile.completed.count_ones() as usize;
    for (i, v) in CONTRACTS.iter().enumerate() {
        let row = 68 + i as i32 * 13;
        let active = i == h.selected;
        let done = h.profile.completed & (1 << i) != 0;
        let locked = wins < v.unlock;
        c.r(
            27,
            row - 2,
            329,
            12,
            if active {
                0x4e3b3e
            } else if i % 2 == 0 {
                0x2d2736
            } else {
                0x292434
            },
        );
        c.r(27, row - 2, 2, 12, if active { GOLD } else { 0x6a4c4a });
        c.fit(
            &format!("{}  {}", i + 1, v.name),
            33,
            row,
            34,
            if locked { MUTE } else { PAPER },
        );
        let status = if done {
            "СДАН".into()
        } else if locked {
            format!("НУЖНО {}", v.unlock)
        } else {
            format!("+{}", v.reward)
        };
        c.fit(
            &status,
            297,
            row,
            9,
            if done {
                ICE
            } else if locked {
                MUTE
            } else {
                GOLD
            },
        );
    }
    if let Some(v) = CONTRACTS.get(h.selected) {
        c.fit(v.desc, 30, 145, 53, ICE);
    }
    use sparkshaft::supercraft::RELIC_NAMES;
    match h.selected {
        0..=3 => {
            let claimed = h.master.contract_relics_claimed(h.selected);
            let receipt = if claimed { "УЖЕ ПОЛУЧЕНО" } else { "ПЕРВАЯ ПОБЕДА" };
            c.fit(&format!("{receipt}: {}", RELIC_NAMES[h.selected]), 30, 157, 53, GOLD);
        }
        5 => {
            let claimed = h.master.contract_relics_claimed(5);
            let receipt = if claimed { "УЖЕ ПОЛУЧЕНЫ" } else { "ПЕРВАЯ ПОБЕДА" };
            c.fit(&format!("{receipt}: {}, {}", RELIC_NAMES[0], RELIC_NAMES[1]), 30, 156, 53, GOLD);
            c.fit(&format!("{}, {}", RELIC_NAMES[2], RELIC_NAMES[3]), 30, 165, 53, GOLD);
        }
        _ => c.fit("РЕЛИКВИЙ СВЕРХКРАФТА НЕТ", 30, 157, 53, MUTE),
    }
    if let Some(msg) = h.message {
        c.fit(msg, 30, 173, 54, GOLD);
    }
    c.t("СТРЕЛКИ ВЫБОР / ENTER ВОЙТИ / ESC НАЗАД", 30, 182, 1, PAPER);
}

fn arsenal(c: &mut Canvas<'_>, h: &Town) {
    use sparkshaft::delve::WEAPON_NAMES;
    use sparkshaft::gun_catalog::GUNS;

    c.dim();
    let idx = h.arsenal_selected.min(GUNS.len().saturating_sub(1));
    let Some(p) = GUNS.get(idx) else {
        return;
    };
    c.plate(15, 35, 354, 157, ICE);
    c.t("АРХИВ ОРУЖИЯ", 29, 45, 2, ICE);
    c.t(&format!("{:02}/{}", idx + 1, GUNS.len()), 305, 48, 1, GOLD);
    c.r(29, 63, 324, 1, RUST);

    c.r(29, 73, 112, 84, 0x243239);
    c.border(29, 73, 112, 84, 0x556b65);
    for x in (35..140).step_by(9) {
        c.r(x, 75, 1, 80, 0x2d3e42);
    }
    for y in (81..156).step_by(9) {
        c.r(31, y, 108, 1, 0x2d3e42);
    }
    c.r(34, 112, 101, 1, 0x4a5354);
    crate::gun_texture::draw(c.0, idx, (53., 112.), (1., 0.), 2.3, h.tick, 0);
    c.center(
        if p.unlock == 0 {
            "СТАРТОВАЯ"
        } else {
            "КРАФТ"
        },
        85,
        146,
        1,
        ICE,
    );
    for x in [32, 136] {
        rivet(c, x, 76);
    }

    c.fit(p.name, 151, 73, 33, GOLD);
    c.wrap(p.desc, 151, 84, 33, 3, PAPER);
    c.fit(
        &format!(
            "РАМА: {}",
            WEAPON_NAMES.get(p.chassis).copied().unwrap_or("?")
        ),
        151,
        114,
        33,
        ICE,
    );
    let wave = p
        .pattern
        .iter()
        .map(|r| u32::from(r.delay))
        .max()
        .unwrap_or(0);
    c.fit(
        &format!(
            "СНАРЯДОВ {} / ЗАЛП {} МС",
            p.pattern.len(),
            wave * 1000 / 60
        ),
        151,
        125,
        33,
        MUTE,
    );
    c.fit(
        &format!(
            "ПАУЗА {} МС / РУБЕЖ {}",
            p.cooldown as u32 * 1000 / 60,
            p.unlock
        ),
        151,
        136,
        35,
        MUTE,
    );
    c.t("СХЕМА ЗАЛПА", 151, 151, 1, MUTE);
    c.r(228, 149, 122, 13, 0x2d353d);
    c.r(233, 155, 110, 1, 0x526061);
    for ray in p.pattern {
        use sparkshaft::gun_catalog::Motion::*;
        let color = match ray.motion {
            Normal => PAPER,
            Swerve => 0xe7a9ce,
            Seek => 0x9ac4b2,
            Return => 0xafadec,
            Stall => 0xcaa88b,
            Pierce => GOLD,
            Reflect => ICE,
            Burst => RED,
            Ghost => 0x839ace,
            Switchback => 0xe4bded,
            Dogleg => 0xa5d1b0,
            Ratchet => 0xf1cc78,
            TimedPulse => 0xf18b80,
            FaultPulse => 0xe4ad81,
            Fracture => 0xc2ebf5,
            Skim => 0x87c9c2,
            Glider => 0xaca6e9,
            Brace => 0x81d9da,
            Signal => 0xeeb176,
            Guide => 0x90d0a7,
            Intercept => 0x83bfed,
            Seam => 0xed94bc,
            Lantern => 0xeae3ab,
            Relay => 0xbb98ed,
            Jam => 0xe59585,
            Counterweight => 0xe3a17a,
            Sidecar => 0x98cebc,
            Stay => 0xf4d795,
            Traverse => 0xa4c8ed,
            Glance => 0xb6ddcb,
            Trip => 0xf2a4b7,
            Arc => 0xc5b3ee,
            Dock => 0x86dee5,
            Exposure => 0xeec79b,
            Trolley => 0xd78e77,
            Shadow => 0xb694db,
            Beacon => 0xf4e5ad,
            Leash => 0x93cfd1,
            Braced => 0xb1d6b0,
            Crosswind => 0xbddbe9,
            Wye => 0xdfa1b1,
            Overtone => 0xdbacdf,
            Countervoice => 0xadcae7,
            VentCall => 0x8ccdb9,
            Beat => 0xf1cf91,
            Dampen => 0xb4aecb,
            Conductor => 0xe59285,
            Disarm => 0xe2b784,
            Unison => 0xa9d5da,
            Released | United => MUTE,
            Insulate => 0xa9d2c0,
            Retort => 0xe99588,
            Shunt => 0x77c8e5,
            RecoveryMark => 0xdfb2eb,
            ScreenBearer => 0xb4e3b2,
            FanLane => 0x8acbc8,
            SkipLead => 0xd6ac91,
            ReleaseShot => 0xd4c0ea,
            Hub => 0xe5d4ab,
            GuardOffer => 0xedbbd5,
            PairNode => 0xbce8e2,
            FuseLoan => 0xfae1a3,
            BreachKey => 0xffd7a8,
            Curtain => 0xe0f0ae,
            Lure => 0xbedde3,
            SideNotch => 0xffbc9f,
            Mover => 0xe7d6b4,
            FuseWire => 0xfbb0a4,
            Pilot => 0xb6ebf2,
            RecoveryTrade => 0xefd1d7,
            RecoilStep => 0xc0edb7,
            LungeHarness => 0xf4bf95,
            CarryBack => 0xd9edaf,
            CurtainSalvage => 0xeff3ba,
            TetherAnchor => 0xd4edba,
            Listen => 0xf4b1ce,
            LifeRelay => 0xe7f9b5,
            EarlyDraw => 0xeed8a2,
            SpellDebt => 0xaef2f6,
            LeadLine => 0xe4d6f6,
            DriftFire => 0xffc798,
            BarrelCone => 0xffaa80,
            SplayGap => 0xefc4de,
            WarningShift => 0xffda95,
            LureUpdate => 0xbaede9,
            DashPad => 0xe4ccff,
            ParryLoad => 0xe0f8c2,
            RewindBolt | Rewound => 0xccecfb,
            TurnCock => 0xffbaaa,
            ConvertBolt | Converted => 0xdcc1f3,
            VentLift => 0xbcf6e9,
            RollingCart => 0xf5d19f,
            BootTrace => 0xe7d0f5,
            SiblingLeft | SiblingRight => 0xf6b3a5,
            BorrowLining => 0xe1f3b8,
            ParallelRail => 0xc8e2f2,
            BackDrive => 0xfcc994,
            EnemyPincers => 0xd1c5ef,
            SignalBrace => 0xe8aa72,
            SignalRetreat => 0xc3a9e4,
            SignalGate | SignalNet => 0xa4e3d4,
            SignalFeint => 0xf1a080,
            SignalReappear => 0xa9dbe9,
            SignalCross => 0xe8be84,
            SignalLesson => 0xd2edbd,
            ThreadPort | ThreadStar => 0xbcebd1,
            ThreadSpool => 0xdbb585,
            ThreadShear => 0xe5b6c7,
            ThreadSquare => 0xc9c1f0,
            ThreadReel | ThreadRetracted => 0xc4ade3,
            ThreadWingL | ThreadWingR => 0xacdeda,
            ThreadAnchor | ThreadHeld => 0xefd083,
            ThreadComb => 0x8cdeda,
            ClearanceNotch => 0xd2cdf2,
            ClearanceTangent | ClearanceArcLeft | ClearanceArcRight => 0xb4e7ce,
            ClearancePress => 0xddab91,
            ClearanceShell => 0xa5c5de,
            ClearanceStroke => 0xf9d69e,
            ClearanceTail => 0xf4b3a7,

            ScissorPort | ScissorStar => 0xd8f5bc,
            RibbonArc => 0xe5c4f7,
            AxisPair => 0xf5dda4,
            MirrorSeam => 0xc3e1f8,
            TriangleNail => 0xf6b4ae,
            MarkedDetour => 0xc1eddf,
            CatchFlight => 0xe5d8f7,
            SteamSample => 0xffcb9d,
            BroadPlate => 0xd2e3f5,
            GrowingKernel => 0xf3edb3,
            CornerKey | CornerTaggedX | CornerTaggedY => 0xf6bfd6,
            WarningVeer => 0xffcd99,
            DecoyLamp => 0xd3eafb,
            GuardMemory => 0xdeefb8,
            CartJunction => 0xf8baae,
            ReversalRelay => 0xdfcff5,
            FreezeFrame => 0xcbebf7,
            OppositeSeal | OrbitSpent => 0xefcfef,
            ThawShard => 0xc4f5fa,
            DashBrake => 0xf2ddae,
            ValveBraid => 0xf7b5a5,
            RecipePunch => 0xdeedbc,
            SchoolLens => 0xdfd2f1,
            FatigueRails => 0xffd09e,
            CoalCarrier | LiveCoal => 0xffb58e,
            SweepReply => 0xd6e8f2,
            FlankEcho => 0xe9caeb,
            PerimeterArmed | PerimeterRunning => 0xf6dcb0,
            ChokeGate => 0xbef0d9,
            ThreatHunter | ThreatStamped => 0xe2d3f3,
            RearBoss => 0xfbbc9d,
            ReloadTurn => 0xc8dfff,
            DistrictLens => 0xe3d6f5,
            LineRake => 0xffc4a1,
            DeadZone => 0xccedf7,
            HollowFrame | FrameLeft | FrameRight => 0xd9efbe,
            HollowRing => 0xf3c4e3,
            BodyRebound => 0xf3d7aa,
            CornerGuide => 0xcde4f4,
            CenterTurn => 0xe4d4ff,
            CycleTriplet => 0xbcf1dd,
            StrideSwitch => 0xffe0aa,
            FigureEightExit => 0xf9bfde,
            TrailingWake => 0xb4dbf4,
            ImpactFan => 0xf1bba2,
            CrossCurrent => 0xe5eab8,
            SpeedSwap => 0xd1c8f3,
            SightOnly | SpeedTagged => 0xadebf1,
            CopperCross => 0xf7cdae,
            TriageLens => 0xb8e7cb,
            RoofPin => 0xf6d99d,
            FoldJoint => 0xd8cdf7,
            LandingGate => 0xaae5ee,
            PagingWheel => 0xebc8eb,
            SplitVein => 0xf4bbad,
            SlipstreamCut => 0xc9efab,
            PairedStaple => 0xf3deb8,
            LethalSplice => 0xffb8ab,
            TunnelRibs => 0xbcf3d7,
            CoverDuplex => 0xb4dbf7,
            SnapRail => 0xddd0ff,
            CounterWeight => 0xe5edb0,
            TellTrap => 0xffd09e,
            RecoveryLatch => 0xbaeaf0,
            AuxTwoCount => 0xffba89,
            AuxExposeSiphon => 0xe8a8f1,
            AuxEdgeBrush => 0xb4edf8,
            AuxShiftSeats => 0x80dfc9,
            AuxStillBore => 0xffd179,
            AuxFalseReload | AuxWaitLatched | AuxWaitReleased => 0xdfcca5,
            AuxCrossedRails | AuxChargedRail => 0x9bcbee,
            AuxLastEcho => 0xe9a0ae,
            AuxBrickStitch | AuxBrickPinned | AuxBrickSkim => 0xffbd8c,
            AuxShortBelt => 0xa2eabc,
            AuxRubbleBrake => 0xffc978,
            AuxQuietStamp => 0xd6abd9,
            AuxThinGlass | AuxThinSpent => 0xa6e4f8,
            AuxTwinLead | AuxTwinCatch | AuxTwinned => 0xc4d1ff,
            AuxCrown | AuxCrownSpent => 0xdbeead,
            AuxSpentCapsule => 0xffac93,
            ConduitFlare => 0xffa974,
            ConduitIce | ConduitLatched => 0xa1e3f8,
            ConduitCounter | ConduitReleased => 0xffd085,
            ConduitCrook => 0xd6a3e6,
            AuxSlotLatch | AuxSlotZero | AuxSlotOne => 0xffb861,
            AuxOrbitSwap | AuxSwapped => 0xbbadef,
            AuxBorrowSpare | AuxBorrowed => 0xb6edb9,
            AuxTapSplit | AuxSplitOut => 0xff9eb6,
            AuxManualNock | AuxManualArmed => 0xa9e9f1,
            AuxQueuedShift | AuxQueueMoved => 0xe5ce9c,
            AuxRelayPickup | AuxPickupPark | AuxPickupOut => 0xa3e4ca,
            AuxReceiptPath | AuxReceiptOut => 0xb6c2ff,
            StormLamp => 0xf3dd98,
            StormDrip => 0x8bc8ca,
            StormRail => 0xc5a6ef,
            StormSteam => 0xd6af88,
            StormOrbit => 0xa9aad9,
            StormSpan => 0xb7d090,
            StormWait => 0xe5bd83,
            StormGate => 0xb2dbda,
            ConNextWard | ConNextScreen => 0xecc687,
            ConNextBlink => 0x91dfff,
            ConNextPush => 0xf5bc91,
            ConNextPull => 0x89dbdb,
            ConNextMend => 0xffaba5,
            ConNextHaste => 0xf9d381,
            ConNextDrain => 0xc6bcf8,
            ConNextEcho | ConNextReleased => 0xaddcea,
            TechRackDecoy => 0xffc591,
            TechRackCover => 0xa3e4bc,
            TechRackBackflow => 0xd1b1f2,
            TechRackBrake | TechRackCrossed => 0xe9d8a5,
            TechRackClamp => 0x91dce3,
            TechRackMine => 0xedaf82,
            TechRackFront => 0xf3d497,
            TechRackMech | TechRackSpent => 0xb5c3d0,
            TriggerBuffer => 0xe2c787,
            TriggerRecall => 0xc9b6ed,
            TriggerSafety => 0xa3e4ca,
            TriggerRelay => 0xf1b8a4,
            PrimerAlternate => 0xe1c589,
            PrimerCrossL | PrimerCrossR => 0xacdfdb,
            PrimerLoop => 0xc9b8ee,
            PrimerBeam => 0xf1b196,
            ApprenticeSweep => 0xf2c9a0,
            ApprenticeSaw => 0xadcfb3,
            ApprenticeTwinL | ApprenticeTwinR | ApprenticeShiftL | ApprenticeShiftR => 0xa4d9e5,
            ApprenticeGraze | ApprenticeTurn => 0xcdafe7,
            ApprenticeRotor => 0xe6b6a4,
            ApprenticeLoft => 0xeed6a0,
            AuxSoloYoke | AuxSoloBranch => 0xeec687,
            AuxDonorCoil | AuxDonorLeft | AuxDonorRight => 0xf6c2a5,
            AuxBladeBend | AuxBladeAfter => 0xaceddc,
            AuxGearTempo | AuxTempoZero | AuxTempoOne | AuxTempoDone => 0xa9caf7,
            AuxQuietCoil => 0xd1ed9d,
            AuxMuzzleTether | AuxMuzzleOut => 0xf1bfcb,
            AuxShuttleLeft | AuxShuttleRight => 0xa4e7ef,
            AuxFadingGuide | AuxGuideFollow => 0xcaa8ed,
            AuxElliptic => 0x74d7cb,
            AuxPulseRow => 0xffb68f,
            AuxAccelerant => 0xf2c06f,
            AuxExpanding => 0x99dbeb,
            AuxBodySkip => 0xb5bdf7,
            AuxQuarterWing | AuxWingDone => 0xa6edae,
            AuxBodyBank | AuxBodyBankSpent => 0xddadd9,
            AuxSenseNail | AuxSensorWait => 0xdbc49e,
            RescueBeacon => 0x8bcea7,
            RescueInterlock => 0xe1ac70,
            RescueSurvey | RescueSurveyExtended => 0xc5a3e8,
            TreadSled => 0xa9e5e6,
            TreadTripod => 0xefc080,
            TreadChase => 0xc4e2ac,
            TreadFeint => 0xd6b8e4,
            TreadCrossbar => 0xe1a195,
            TreadRepose => 0xa9e5e7,
            RescueSpacing => 0xf0b58b,
            AuxOpenSpiral => 0xa1dfca,
            AuxWaveNorth | AuxWaveSouth => 0xb4cbff,
            AuxCubicPath => 0xe1b4e9,
            AuxFlankArc | AuxFlankWrap | AuxFlankBite => 0xd6ce83,
            AuxImpactRecoil => 0xffae8b,
            AuxCounterAim => 0xa8d9e6,
            AuxShearTips => 0xade0ae,
            AuxFinitePierce | AuxFiniteSpent => 0xe9ba8d,
            AuxEngineCock => 0xf0ab80,
            AuxEngineDrop => 0xbdc4f5,
            AuxEnginePull => 0xebaa92,
            AuxEngineReturn | AuxEngineBackRay => 0xf3ca81,
            AuxEngineTrace | AuxEngineTraceAlt | AuxEnginePin | AuxEnginePinAlt | AuxEngineGuide => 0x9de7bb,
            AuxEngineSide => 0x9dd9ed,
        };
        let x = 237 + i32::from(ray.delay).min(24) * 4;
        let y = 154 + (ray.angle * 5.0).round().clamp(-4., 4.) as i32;
        c.r(x, y, 3, 2, color);
    }
    c.r(29, 165, 324, 1, RUST);
    c.t("СТРЕЛКИ ЛИСТАТЬ / ESC НАЗАД", 30, 176, 1, PAPER);
    c.t("РЕЛИКВИИ ОТДЕЛЬНО", 247, 176, 1, MUTE);
}

fn master_store(c: &mut Canvas<'_>, h: &Town) {
    use sparkshaft::supercraft::{MASTERWORKS, RELIC_NAMES};

    c.dim();
    c.plate(15, 35, 354, 157, GOLD);
    c.t("ЧЕРТЕЖИ ГРИГА", 29, 45, 2, GOLD);
    c.icon(crate::ui_icons::Icon::Coin, 261, 50);
    c.t(&format!("ЖЕТОНЫ {}", h.profile.tokens), 271, 50, 1, ICE);
    c.r(28, 64, 328, 1, RUST);

    let selected = h.master_selected.min(MASTERWORKS.len().saturating_sub(1));
    for (i, p) in MASTERWORKS.iter().enumerate() {
        let y = 68 + i as i32 * 14;
        let active = i == selected;
        let bought = h.master.recipes & (1 << i) != 0;
        let affordable = h.profile.tokens >= p.price;
        c.r(29, y, 326, 12, if active { 0x544040 } else { 0x2d2736 });
        c.r(29, y, 2, 12, if active { GOLD } else { 0x6a4c4a });
        crate::inventory_icons::draw(
            c.0,
            crate::ui_icons::Icon::Blueprint,
            crate::inventory_icons::Frame {
                x: 35,
                y: y + 1,
                w: 13,
                h: 10,
            },
            !bought,
        );
        c.fit(
            &format!("{} {}", i + 1, p.name),
            51,
            y + 2,
            37,
            if active { PAPER } else { MUTE },
        );
        let price = if bought {
            "КУПЛЕН".into()
        } else {
            format!("{}", p.price)
        };
        c.fit(
            &price,
            299,
            y + 2,
            9,
            if bought {
                ICE
            } else if affordable {
                GOLD
            } else {
                RED
            },
        );
    }

    if let Some(p) = MASTERWORKS.get(selected) {
        c.wrap(p.desc, 31, 113, 53, 2, PAPER);
        c.wrap(
            &format!("РУБЕЖ {} / {}", p.depth, p.need),
            31,
            132,
            53,
            2,
            ICE,
        );
    }

    c.t("ДЛЯ КРАФТА НУЖНА 1 РЕЛИКВИЯ КАЖДОГО ВИДА", 31, 143, 1, GOLD);
    for (i, n) in RELIC_NAMES.iter().enumerate() {
        let x = 31 + (i % 2) as i32 * 163;
        let y = 151 + (i / 2) as i32 * 9;
        c.icon(crate::ui_icons::Icon::Relic(i + 3), x, y);
        c.fit(
            &format!("{} Х{}", n, h.master.relics[i]),
            x + 10,
            y,
            25,
            MUTE,
        );
    }
    if let Some(msg) = h.message {
        c.fit(msg, 31, 170, 53, GOLD);
    } else {
        c.fit(
            "КУПЛЕННЫЙ ЧЕРТЁЖ ИСПОЛЬЗУЕТСЯ НА ВЕРСТАКЕ",
            31,
            170,
            53,
            MUTE,
        );
    }
    c.t(
        "1-3 / СТРЕЛКИ / ENTER КУПИТЬ / ESC НАЗАД",
        31,
        181,
        1,
        PAPER,
    );
}

fn artifact_bag(c: &mut Canvas<'_>, h: &Town, controls: Option<&crate::controls::Controls>) {
    use crate::controls::{Action, quick_key};
    let upgrade = quick_key(controls, Action::ArtifactUpgrade);
    let tab = quick_key(controls, Action::ArtifactTab);
    use crate::ui_icons::Icon;
    use sparkshaft::artifacts::ARTIFACTS;

    c.dim();
    c.plate(13, 30, 358, 174, ICE);
    const ROMAN: [&str; 6] = ["-", "I", "II", "III", "IV", "V"];
    c.t("АРТЕФАКТЫ ГЕРОЯ", 28, 40, 2, ICE);
    c.fit(
        &format!(
            "НАЙДЕНО {}/{}",
            h.artifacts.owned.count_ones(),
            ARTIFACTS.len()
        ),
        268,
        46,
        15,
        GOLD,
    );
    c.r(28, 57, 326, 1, RUST);

    use crate::slot_grid::{self, SlotVisual};
    use crate::town_runtime::{ARTIFACT_STORE, ARTIFACT_WORN};
    let selected = h.artifact_selected.min(ARTIFACTS.len().saturating_sub(1));
    for (i, _) in ARTIFACTS.iter().enumerate() {
        let r = ARTIFACT_STORE.rect(i).unwrap();
        let owned = h.artifacts.owns(i);
        slot_grid::draw(
            c.0,
            ARTIFACT_STORE,
            i,
            SlotVisual {
                occupied: owned,
                selected: !h.artifact_hot && selected == i,
                hovered: false,
                dragging: false,
            },
        );
        crate::inventory_icons::draw(
            c.0,
            Icon::Artifact(i),
            crate::inventory_icons::Frame {
                x: r.x + 2,
                y: r.y + 1,
                w: r.w - 4,
                h: 18,
            },
            !owned,
        );
        c.t(
            ROMAN[usize::from(h.artifacts.rank(i).min(5))],
            r.x + 5,
            r.y + 20,
            1,
            ICE,
        );
    }
    for (i, active) in h.artifacts.worn.iter().enumerate() {
        let r = ARTIFACT_WORN.rect(i).unwrap();
        slot_grid::draw(
            c.0,
            ARTIFACT_WORN,
            i,
            SlotVisual {
                occupied: active.is_some(),
                selected: h.artifact_hot && h.artifact_slot == i,
                hovered: false,
                dragging: false,
            },
        );
        if let Some(id) = *active {
            crate::inventory_icons::draw(
                c.0,
                Icon::Artifact(id),
                crate::inventory_icons::Frame {
                    x: r.x + 2,
                    y: r.y + 2,
                    w: r.w - 4,
                    h: r.h - 4,
                },
                false,
            );
        }
    }
    c.t("НАДЕТО / ENTER: СНЯТЬ", 113, 117, 1, ICE);

    c.r(28, 139, 326, 1, RUST);
    let rank = h.artifacts.rank(selected).min(5) as usize;
    if let Some(p) = ARTIFACTS.get(selected) {
        c.fit(p.name, 28, 143, 30, GOLD);
        let tag = if rank == 5 && h.artifacts.active(selected) {
            "РАНГ V: УНИК. ВКЛ.".into()
        } else if rank == 5 {
            "РАНГ V: УНИК. ОТКРЫТ".into()
        } else if rank == 0 {
            "НЕ НАЙДЕН".into()
        } else {
            format!("РАНГ {} / V", ROMAN[rank])
        };
        c.fit(&tag, 225, 143, 21, if rank == 5 { GOLD } else { ICE });
        let basics = match selected {
            0 | 3 => "I-IV: +1 HP НА II/IV, ВОССТ. +0.03 ЗА РАНГ",
            1 => "I-IV: ВОССТАНОВЛЕНИЕ +0.10 ЗА РАНГ",
            2 => "I-IV: СКОРОСТЬ ХОДА +0.10 ЗА РАНГ",
            4 => "I-IV: ВОССТАНОВЛЕНИЕ +0.12 ЗА РАНГ",
            _ => "I-IV: СКОРОСТЬ ХОДА +0.12 ЗА РАНГ",
        };
        c.fit(basics, 28, 152, 54, MUTE);
        c.wrap(
            &format!("V: {}", p.desc),
            28,
            161,
            53,
            2,
            if rank == 5 { PAPER } else { MUTE },
        );
    }
    if let Some(msg) = h.message {
        c.fit(msg, 28, 180, 54, GOLD);
    } else if !h.artifacts.owns(selected) {
        let source = match selected {
            1 => "НАГРАДА ЗА КОНТРАКТ 1",
            2 => "НАГРАДА ЗА КОНТРАКТ 2",
            3 => "НАГРАДА ЗА КОНТРАКТ 3",
            4 => "КОНТРАКТ 4 ИЛИ РУБЕЖ 24",
            5 => "НАГРАДА ЗА РУБЕЖ 48",
            _ => "СТАРТОВЫЙ АРТЕФАКТ",
        };
        c.fit(source, 28, 180, 54, GOLD);
    } else if let Some(price) = h.artifacts.price(selected) {
        c.icon(Icon::Coin, 28, 180);
        let can = h.artifacts.can_upgrade(
            selected,
            h.profile.plot_depth(),
            h.profile.completed.count_ones(),
        );
        let next = if !can {
            let (depth, contracts) = h.artifacts.requirement(selected).unwrap_or_default();
            format!("{upgrade}: {} Ж / РУБЕЖ {} ИЛИ ДЕЛА {}", price, depth, contracts)
        } else {
            format!(
                "{upgrade} УЛУЧШИТЬ: {} ЖЕТОНОВ / У ТЕБЯ {}",
                price, h.profile.tokens
            )
        };
        c.fit(
            &next,
            39,
            180,
            51,
            if can && h.profile.tokens >= price {
                GOLD
            } else {
                RED
            },
        );
    } else {
        c.t("УНИКАЛЬНЫЙ ЭФФЕКТ АКТИВЕН, ЕСЛИ НАДЕТ", 28, 180, 1, GOLD);
    }
    c.t(
        &format!("{tab} ГРУППА / ENTER ПЕРЕНОС / {upgrade} РАНГ / ESC НАЗАД"),
        28,
        192,
        1,
        PAPER,
    );
}

fn academy_board(c: &mut Canvas<'_>, h: &Town) {
    use sparkshaft::academy::LESSONS;
    let purple = COLORS[8];
    let level = h.hero.level();
    let equipped = h.hero.slots.iter().any(Option::is_some);
    let mastery = h.academy.mastery();
    let selected = h.academy_selected.min(LESSONS.len() - 1);
    c.dim();
    c.plate(15, 33, 354, 164, purple);
    c.center("УРОКИ РУТЫ", 192, 41, 2, purple);
    c.center(
        &format!("УРОВЕНЬ {}  /  МАСТЕРСТВО {}/3", level, mastery),
        192,
        60,
        1,
        PAPER,
    );
    for (i, lesson) in LESSONS.iter().enumerate() {
        let y = 76 + i as i32 * 17;
        let done = h.academy.completed & (1 << i) != 0;
        let status = if done {
            "ПРОЙДЕН"
        } else if level < lesson.level {
            "ПОЗЖЕ"
        } else if i > usize::from(mastery) {
            "ПО ПОРЯДКУ"
        } else if h.hero.school.is_none() {
            "НУЖНА ШКОЛА"
        } else if !equipped {
            "НУЖНЫ ЧАРЫ"
        } else {
            "ГОТОВ"
        };
        let row = if i == selected { 0x4a3655 } else { 0x302737 };
        c.r(28, y - 3, 328, 14, row);
        c.r(28, y - 3, 1, 14, if i == selected { purple } else { RUST });
        c.icon(crate::ui_icons::Icon::Spell(i + 1), 33, y);
        c.fit(&format!("{} {}", i + 1, lesson.name), 44, y, 22, PAPER);
        c.t(&format!("УР. {}", lesson.level), 181, y, 1, MUTE);
        c.fit(status, 225, y, 12, if done { ICE } else { GOLD });
        if !done {
            c.t(&format!("{} XP", lesson.reward), 312, y, 1, PAPER);
        } else {
            c.t("ПОВТОР", 312, y, 1, ICE);
        }
    }
    c.r(28, 126, 328, 1, RUST);
    c.wrap(LESSONS[selected].desc, 30, 134, 54, 2, PAPER);
    let note = if let Some(message) = h.message {
        message
    } else if h.hero.school.is_none() {
        "ВЫБЕРИ ШКОЛУ В ГРИМУАРЕ НА УРОВНЕ 5."
    } else if !equipped {
        "ПОМЕСТИ ХОТЯ БЫ ОДНИ ЧАРЫ В БОЕВОЙ СЛОТ."
    } else if (selected as u8) < mastery {
        "ПОВТОР БЕЗ ОПЫТА И БЕЗ НОВОГО РАНГА."
    } else if !h.academy.can_start(selected, level) {
        "НУЖНЫ УРОВЕНЬ И ПРЕДЫДУЩИЙ УРОК."
    } else {
        "ОПЫТ И СТУПЕНЬ МАСТЕРСТВА ЗА ПЕРВУЮ ПОБЕДУ."
    };
    c.wrap(note, 30, 158, 53, 2, GOLD);
    c.t(
        "1-3 / СТРЕЛКИ  ВЫБОР    ENTER  В БОЙ    ESC  НАЗАД",
        30,
        182,
        1,
        ICE,
    );
}

fn whistle(c: &mut Canvas<'_>, h: &Town) {
    c.dim();
    c.plate(15, 30, 354, 162, GOLD);
    c.center("ЧЕЙ СВИСТОК?", 192, 42, 2, GOLD);
    let story = match h.dialog {
        Some(2) => "ГРИГ: НА МЕДИ ДВЕ НАСЕЧКИ. Я ТАК МЕТИЛ СНАРЯЖЕНИЕ ВТОРОЙ СМЕНЫ.",
        Some(4) => "ВЕРА: В ЖУРНАЛЕ ВТОРОЙ СМЕНЫ ОДНА ПОДПИСЬ. СОНЯ.",
        _ if h.whistle_solved => {
            "ФОМА: ТОЧНО, СОНИН. ОНА СВИСТЕЛА ДВАЖДЫ, ЧТОБЫ НАВЕРХУ ЗНАЛИ: ВСЕ ВЕРНУЛИСЬ."
        }
        _ if h.whistle_clues == 3 => "ФОМА: ТЕПЕРЬ У ТЕБЯ ОБЕ УЛИКИ. КТО ПОТЕРЯЛ СВИСТОК?",
        _ => "ФОМА: В ШЛЮЗЕ НАШЁЛ СВИСТОК. СПРОСИ ГРИГА И ВЕРУ: ПОДОЙДИ, НАЖМИ F, ЗАТЕМ 4.",
    };
    c.wrap(story, 29, 66, 53, 3, PAPER);
    if h.dialog == Some(0) && h.whistle_clues == 3 && !h.whistle_solved {
        c.t("1 ГРИГ      2 СОНЯ      3 ЛАДА", 29, 117, 1, ICE);
        if let Some(msg) = h.message {
            c.t(msg, 29, 138, 1, RED);
        }
    } else {
        c.t(
            &format!("УЛИКИ: {}/2", h.whistle_clues.count_ones()),
            29,
            117,
            1,
            ICE,
        );
    }
    c.t("ESC НАЗАД", 29, 172, 1, GOLD);
}

/// Keep the physical town visible without drawing a second conversation
/// window under the narrative overlay. The caller applies its story dimmer.
pub fn story_backdrop(out: &mut [u8], h: &Town) {
    story_backdrop_bound(out, h, None);
}
pub(super) fn story_backdrop_bound(out: &mut [u8], h: &Town, controls: Option<&crate::controls::Controls>) {
    if out.len() >= (W * H * 4) as usize {
        station_screen(&mut Canvas(out), h, controls);
    }
}

pub fn paint(out: &mut [u8], h: &Town) {
    paint_bound(out, h, None);
}
pub(super) fn paint_bound(out: &mut [u8], h: &Town, controls: Option<&crate::controls::Controls>) {
    if out.len() < (W * H * 4) as usize {
        return;
    }
    if h.magic_menu {
        crate::grimoire_paint::paint_bound(out, h, controls);
        return;
    }
    let mut c = Canvas(out);
    station_screen(&mut c, h, controls);
    if h.academy_menu {
        academy_board(&mut c, h);
    } else if h.artifact_menu {
        artifact_bag(&mut c, h, controls);
    } else if h.trial_menu {
        trials(&mut c, h);
    } else if h.master_shop {
        master_store(&mut c, h);
    } else if h.arsenal_menu {
        arsenal(&mut c, h);
    } else if h.contract_menu {
        contracts(&mut c, h);
    } else if h.whistle_page {
        whistle(&mut c, h);
    } else if let Some(i) = h.dialog {
        conversation(&mut c, h, i);
        if i == 0 || h.whistle_started && matches!(i, 2 | 4) {
            c.r(4, 194, 184, 18, INK);
            c.t("4   ЧЕЙ СВИСТОК?", 10, 199, 1, GOLD);
        }
    } else if let Some(msg) = h.message {
        c.r(0, 193, W, 23, INK);
        c.border(2, 194, W - 4, 20, RUST);
        c.center(msg, 192, 202, 1, GOLD);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn public_town_hints_paint_actual_talk_inventory_and_movement_bindings() {
        use bevy::input::keyboard::KeyCode;
        use crate::controls::{Action, Controls};
        let mut h = Town::default();
        let mut defaults = vec![0; W as usize * H as usize * 4];
        let mut changed = defaults.clone();
        let mut controls = Controls::default();
        controls.set(Action::TownTalk, Some(KeyCode::KeyJ), None).unwrap();
        controls.set(Action::Bag, Some(KeyCode::KeyZ), None).unwrap();
        controls.set(Action::TownMoveLeft, Some(KeyCode::KeyC), None).unwrap();
        for focus in [None, Some(0)] {
            h.near = focus;
            paint(&mut defaults, &h);
            paint_bound(&mut changed, &h, Some(&controls));
            let line = W as usize * 4;
            assert_ne!(&defaults[193 * line..], &changed[193 * line..]);
            assert_ne!(&defaults[..28 * line], &changed[..28 * line]);
            assert_eq!(&defaults[28 * line..193 * line], &changed[28 * line..193 * line]);
        }
    }

    #[test]
    fn raster_has_nine_distinct_npcs_and_updates_the_board() {
        let mut h = Town::default();
        let mut raster = vec![0; (W * H * 4) as usize];
        let mut seen = BTreeSet::new();
        for i in 0..NPCS.len() {
            h.dialog = Some(i);
            h.near = Some(i);
            h.line = 1;
            paint(&mut raster, &h);
            assert!(raster.chunks_exact(4).all(|p| p[3] == 255));
            assert!(seen.insert(raster.clone()));
        }
        h.contract_menu = true;
        h.selected = 2;
        paint(&mut raster, &h);
        let locked = raster.clone();
        h.profile.completed = 0b111;
        paint(&mut raster, &h);
        assert_ne!(raster, locked);
    }
    #[test]
    fn academy_board_distinguishes_chosen_lesson_and_readiness() {
        let mut h = Town::default();
        h.dialog = Some(8);
        h.academy_menu = true;
        let mut raster = vec![0; (W * H * 4) as usize];
        let mut seen = BTreeSet::new();
        for index in 0..3 {
            h.academy_selected = index;
            paint(&mut raster, &h);
            assert!(seen.insert(raster.clone()));
        }
        let locked = raster.clone();
        h.hero.xp = sparkshaft::hero_progress::Progress::threshold(25);
        h.hero.tasks = 0xff;
        assert!(h.hero.choose_school(0));
        assert!(h.hero.learn(0) && h.hero.equip(0, 0));
        h.academy.completed = 3;
        paint(&mut raster, &h);
        assert_ne!(raster, locked);
    }
    #[test]
    fn archive_blueprints_visually_distinguish_each_configuration() {
        use sparkshaft::gun_catalog::GUNS;
        let mut h = Town::default();
        h.arsenal_menu = true;
        h.tick = 20;
        let mut raster = vec![0; (W * H * 4) as usize];
        let mut seen = BTreeSet::new();
        for index in 0..GUNS.len() {
            h.arsenal_selected = index;
            paint(&mut raster, &h);
            // Compare only the blueprint's texture, not the name, captions, or index.
            let model = (80usize..142)
                .flat_map(|y| &raster[(y * W as usize + 32) * 4..(y * W as usize + 138) * 4])
                .copied()
                .collect::<Vec<_>>();
            assert!(seen.insert(model), "identical blueprint at preset {index}");
        }
        assert_eq!(seen.len(), sparkshaft::gun_catalog::GUNS.len());
    }
    #[test]
    fn recipe_shop_raster_distinguishes_all_three_and_purchase_status() {
        let mut h = Town::default();
        h.dialog = Some(2);
        h.master_shop = true;
        let mut raster = vec![0; (W * H * 4) as usize];
        let mut seen = BTreeSet::new();
        for index in 0..3 {
            h.master_selected = index;
            paint(&mut raster, &h);
            assert!(seen.insert(raster.clone()));
        }
        let unpaid = raster.clone();
        h.master.recipes |= 1 << 2;
        paint(&mut raster, &h);
        assert_ne!(unpaid, raster);
    }
    #[test]
    fn hero_inventory_raster_distinguishes_locked_owned_and_equipped() {
        let mut h = Town::default();
        h.artifact_menu = true;
        h.artifacts.owned = 0;
        h.artifacts.worn = [None; 2];
        let mut raster = vec![0; (W * H * 4) as usize];
        paint(&mut raster, &h);
        let locked = raster.clone();
        h.artifacts.owned |= 1;
        paint(&mut raster, &h);
        assert_ne!(raster, locked);
        let owned = raster.clone();
        h.artifacts.worn[0] = Some(0);
        h.artifact_slot = 1;
        paint(&mut raster, &h);
        assert_ne!(raster, owned);
        let worn = raster.clone();
        h.artifacts.tiers[0] = 5;
        paint(&mut raster, &h);
        assert_ne!(raster, worn);
    }
}
