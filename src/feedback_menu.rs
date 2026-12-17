// SPDX-License-Identifier: GPL-3.0-only
//! Brass-framed, keyboard-first title and expedition controls.
use crate::font;
use sparkshaft::difficulty_progress::DifficultyProgress;

const W: usize = 384;
const H: usize = 216;
const INK: u32 = 0x111a26;
const DARK: u32 = 0x202c3b;
const STEEL: u32 = 0x324252;
const BRASS: u32 = 0xc98950;
const GOLD: u32 = 0xefb46d;
const PAPER: u32 = 0xf2deb7;
const ICE: u32 = 0x88d7cf;
const MUTE: u32 = 0xb6b8bf;

struct Canvas<'a>(&'a mut [u8]);
impl Canvas<'_> {
    fn rect(&mut self, x: usize, y: usize, w: usize, h: usize, rgb: u32) {
        font::rect(self.0, x as i32, y as i32, w as i32, h as i32, rgb);
    }

    fn label(&mut self, x: usize, y: usize, txt: &str, scale: usize, color: u32) {
        font::label(self.0, txt, x as i32, y as i32, scale as i32, color);
    }

    fn plate(&mut self, x: usize, y: usize, w: usize, h: usize) {
        self.rect(x + 3, y + 3, w, h, INK);
        self.rect(x, y, w, h, BRASS);
        self.rect(x + 2, y + 2, w - 4, h - 4, INK);
        self.rect(x + 4, y + 4, w - 8, h - 8, DARK);
        font::brushed_face(
            self.0,
            x as i32 + 4,
            y as i32 + 4,
            w as i32 - 8,
            h as i32 - 8,
            DARK,
        );
        self.rect(x + 4, y + 4, w - 8, 1, GOLD);
        font::seam(
            self.0, x as i32, y as i32, w as i32, h as i32, GOLD, 0x593b35,
        );
        for dx in [6, w - 9] {
            for dy in [6, h - 9] {
                self.rect(x + dx, y + dy, 3, 3, BRASS);
                self.rect(x + dx + 1, y + dy, 1, 1, GOLD);
                font::bolt(self.0, (x + dx + 1) as i32, (y + dy + 1) as i32);
            }
        }
    }
}

pub fn title(out: &mut [u8], selected: usize, resumable: bool) {
    if out.len() < W * H * 4 {
        return;
    }
    let mut c = Canvas(out);
    c.plate(95, 78, 194, 131);
    c.label(109, 88, "ПУЛЬТ СМОТРИТЕЛЯ", 1, GOLD);
    c.label(246, 88, "01", 1, MUTE);
    c.rect(108, 100, 168, 1, BRASS);
    let primary = if resumable {
        "ПРОДОЛЖИТЬ"
    } else {
        "ПОСЁЛОК"
    };
    for (i, caption) in [primary, "НОВАЯ ИГРА", "НАСТРОЙКИ", "ВЫЙТИ"]
        .into_iter()
        .enumerate()
    {
        let y = 104 + i * 19;
        if selected == i {
            c.rect(107, y, 170, 17, STEEL);
            c.rect(107, y, 2, 17, ICE);
            font::seam(c.0, 107, y as i32, 170, 17, 0x8bc4c8, 0x223342);
        }
        c.label(
            120,
            y + 2,
            caption,
            2,
            if selected == i { ICE } else { PAPER },
        );
    }
    c.label(109, 184, "↑↓: ВЫБОР    ENTER: ОТКРЫТЬ", 1, MUTE);
    c.label(109, 196, "K: СПРАВОЧНИК ОРУЖИЯ", 1, ICE);
}

pub fn difficulty(
    out: &mut [u8],
    selected: u8,
    will_replace: bool,
    confirm: bool,
    full: bool,
    failed: bool,
    progress: &DifficultyProgress,
) {
    if out.len() < W * H * 4 {
        return;
    }
    let mut c = Canvas(out);
    let selected = selected.clamp(1, 9);
    c.plate(21, 21, 342, 177);
    c.label(35, 33, "СЛОЖНОСТЬ ШАХТЫ", 2, GOLD);
    c.rect(35, 53, 314, 1, BRASS);

    for n in 1..=9 {
        let x = 35 + usize::from(n - 1) * 35;
        let active = n == selected;
        let locked = !progress.unlocked(n);
        let cleared = progress.cleared(n);
        c.rect(x, 60, 33, 24, if active { ICE } else { BRASS });
        c.rect(x + 1, 61, 31, 22, if active { STEEL } else { INK });
        c.label(
            x + 3,
            65,
            &(char::from(b'0' + n)).to_string(),
            2,
            if locked {
                MUTE
            } else if active {
                ICE
            } else {
                PAPER
            },
        );
        if locked {
            c.rect(x + 20, 70, 8, 6, MUTE);
            c.rect(x + 22, 67, 4, 4, MUTE);
            c.rect(x + 23, 68, 2, 2, INK);
            c.rect(x + 23, 72, 2, 2, INK);
        } else if cleared {
            c.rect(x + 20, 68, 7, 6, GOLD);
            c.rect(x + 22, 75, 3, 2, GOLD);
            c.rect(x + 21, 77, 5, 1, GOLD);
        }
    }
    c.label(
        35,
        86,
        "ФИНАЛ НА ПРЕДЫДУЩЕЙ СЛОЖНОСТИ СНИМАЕТ ЗАМОК",
        1,
        PAPER,
    );

    let hazards = [
        (1, "1-3: БОЛЬШЕ ВРАГОВ, ЗДОРОВЬЯ И УРОНА"),
        (4, "4-6: ПАДАЮЩИЕ ОБЛОМКИ"),
        (7, "7+: СТРУИ ПАРА"),
        (8, "8+: ЭЛЕКТРИЧЕСКИЕ ПОЛОСЫ"),
        (9, "9: ГРАВИТАЦИОННОЕ ПРИТЯЖЕНИЕ"),
    ];
    for (index, (threshold, caption)) in hazards.into_iter().enumerate() {
        let y = 97 + index * 11;
        let active = selected >= threshold;
        c.rect(37, y + 2, 3, 3, if active { ICE } else { STEEL });
        c.label(46, y, caption, 1, if active { PAPER } else { MUTE });
    }
    c.rect(35, 154, 314, 1, BRASS);

    if failed {
        c.label(35, 162, "НЕ УДАЛОСЬ НАЧАТЬ НОВУЮ ИГРУ", 1, GOLD);
        c.label(
            35,
            174,
            "ПРОГРЕСС НЕ ИЗМЕНЁН. ПРОВЕРЬ МЕСТО И ДОСТУП",
            1,
            PAPER,
        );
        c.label(35, 185, "ENTER: ПОВТОРИТЬ   ESC: НАЗАД", 1, ICE);
    } else if full && confirm {
        c.label(
            35,
            162,
            "НАЧАТЬ С НУЛЯ? ВЕСЬ ИГРОВОЙ ПРОГРЕСС СБРОСИТСЯ",
            1,
            GOLD,
        );
        c.label(
            35,
            174,
            "ГЕРОЙ, ПОСЁЛОК И КЛАССИКА. НАСТРОЙКИ ОСТАНУТСЯ.",
            1,
            PAPER,
        );
        c.label(35, 185, "ENTER: СБРОСИТЬ ПРОГРЕСС   ESC: ОТМЕНА", 1, ICE);
    } else if full {
        c.label(35, 163, "НОВАЯ ИГРА: ВСЁ С НУЛЯ", 1, GOLD);
        c.label(35, 185, "←→: ВЫБОР   ENTER: ДАЛЕЕ   ESC: НАЗАД", 1, ICE);
    } else if confirm && will_replace {
        c.label(35, 163, "ЗАМЕНИТЬ ТЕКУЩУЮ ВЫЛАЗКУ?", 1, GOLD);
        c.label(35, 174, "ПОСЁЛОК И ПРОГРЕСС ГЕРОЯ СОХРАНЯТСЯ", 1, PAPER);
        c.label(35, 185, "ENTER: ПОДТВЕРДИТЬ   ESC: НАЗАД", 1, ICE);
    } else {
        if will_replace {
            c.label(35, 163, "УЖЕ ЕСТЬ АКТИВНАЯ ВЫЛАЗКА", 1, GOLD);
        } else {
            c.label(35, 163, "ОПАСНОСТИ СУММИРУЮТСЯ", 1, MUTE);
        }
        c.label(35, 185, "←→: ВЫБОР   ENTER: СПУСК   ESC: НАЗАД", 1, ICE);
    }
}

/// One signed entry in the town loadout manifest. Entry zero is always the
/// base kit. The runtime enforces eligibility and owns actual equipment.
pub struct ToolRow {
    pub title: &'static str,
    pub detail: &'static str,
    pub unlocked: bool,
}

pub fn tools_hint(out: &mut [u8]) {
    if out.len() < W * H * 4 {
        return;
    }
    let mut c = Canvas(out);
    c.rect(247, 191, 128, 10, INK);
    c.label(249, 192, "G: ИНСТРУМЕНТЫ", 1, ICE);
}

pub fn tools(out: &mut [u8], selected: usize, equipped: usize, rows: &[ToolRow]) {
    if out.len() < W * H * 4 {
        return;
    }
    let mut c = Canvas(out);
    c.plate(17, 19, 350, 178);
    c.label(28, 31, "ДОПУСКИ И СНАРЯЖЕНИЕ", 2, GOLD);
    c.label(
        28,
        51,
        "ОДИН ИНСТРУМЕНТ НА ВЫЛАЗКУ. G В БОЮ: АКТИВАЦИЯ",
        1,
        PAPER,
    );
    for (i, row) in rows.iter().take(10).enumerate() {
        let x = 28 + 171 * (i / 5);
        let y = 64 + 15 * (i % 5);
        if selected == i {
            c.rect(x - 2, y - 3, 164, 13, STEEL);
        }
        let name: String = row.title.chars().take(21).collect();
        let mark = if i == equipped {
            "+"
        } else if row.unlocked {
            " "
        } else {
            "X"
        };
        c.label(x, y, mark, 1, GOLD);
        c.label(x + 13, y, &name, 1, if row.unlocked { PAPER } else { MUTE });
    }
    if let Some(row) = rows.get(selected) {
        for (line, text) in wrap_detail(row.detail, 51).into_iter().take(3).enumerate() {
            c.label(
                28,
                143 + line * 9,
                &text,
                1,
                if row.unlocked { ICE } else { PAPER },
            );
        }
    }
    c.label(
        28,
        181,
        "СТРЕЛКИ: ВЫБОР   ENTER: НАДЕТЬ   G / ESC: НАЗАД",
        1,
        GOLD,
    );
}

fn wrap_detail(text: &str, limit: usize) -> Vec<String> {
    let mut result = vec![String::new()];
    for word in text.split_whitespace() {
        let row = result.last_mut().unwrap();
        let n = word.chars().count();
        if n > limit {
            continue;
        }
        if row.is_empty() {
            row.push_str(word);
        } else if row.chars().count() + 1 + n <= limit {
            row.push(' ');
            row.push_str(word);
        } else {
            result.push(word.to_owned());
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlays_preserve_backdrop_and_respond_to_menu_state() {
        let backdrop = vec![19; W * H * 4];
        let mut town = backdrop.clone();
        let mut resume = backdrop.clone();
        title(&mut town, 0, false);
        title(&mut resume, 0, true);
        assert_ne!(town, resume);
        assert_eq!(&town[..4], &backdrop[..4]);

        let mut novice = backdrop.clone();
        let mut expert = backdrop.clone();
        let mut warning = backdrop.clone();
        difficulty(
            &mut novice,
            1,
            false,
            false,
            false,
            false,
            &DifficultyProgress::default(),
        );
        difficulty(
            &mut expert,
            9,
            false,
            false,
            false,
            false,
            &DifficultyProgress::default(),
        );
        difficulty(
            &mut warning,
            9,
            true,
            true,
            false,
            false,
            &DifficultyProgress::default(),
        );
        assert_ne!(novice, expert);
        assert_ne!(expert, warning);
        assert_eq!(&warning[..4], &backdrop[..4]);
    }
}

pub fn bag(out: &mut [u8], r: &sparkshaft::delve::Run, selected: usize, notice: Option<&str>) {
    if out.len() < W * H * 4 {
        return;
    }
    let mut c = Canvas(out);
    c.plate(13, 17, 358, 181);
    c.label(29, 28, "ИНВЕНТАРЬ ДОБЫЧИ", 2, GOLD);
    c.label(29, 53, "ОРУЖИЕ: ENTER СМЕНИТЬ", 1, ICE);
    for (i, item) in r.spare_guns.iter().enumerate() {
        let y = 66 + i * 16;
        if selected == i {
            c.rect(25, y - 2, 166, 13, STEEL);
        }
        let name = item.map_or("—", |id| sparkshaft::gun_catalog::GUNS[id as usize].name);
        c.label(31, y, name, 1, if selected == i { ICE } else { PAPER });
    }
    c.rect(194, 52, 1, 103, BRASS);
    c.rect(29, 158, 326, 1, BRASS);
    c.label(204, 53, &format!("МУФТЫ: {}", r.upgrade_kits), 1, GOLD);
    for (i, fx) in sparkshaft::delve_build::Effect::ALL.iter().enumerate() {
        let y = 66 + i * 9;
        if selected == i + 4 {
            c.rect(201, y - 1, 151, 9, STEEL);
        }
        c.label(
            207,
            y,
            fx.title(),
            1,
            if selected == i + 4 { ICE } else { PAPER },
        );
    }
    c.label(
        30,
        169,
        notice.unwrap_or("Муфта: до +3 открытых по глубине рангов"),
        1,
        PAPER,
    );
    c.label(
        30,
        183,
        "СТРЕЛКИ · ENTER ПРИМЕНИТЬ · I / ESC НАЗАД",
        1,
        MUTE,
    );
}
