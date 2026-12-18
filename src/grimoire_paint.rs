// SPDX-License-Identifier: GPL-3.0-only
//! The field grimoire: hero milestones, schools, learned pages and hotkeys.
use crate::{
    font,
    slot_grid::{self, SlotVisual},
    town_runtime::{SPELL_HOTBAR, SPELL_STORE, Town},
    ui_icons::{self, Icon},
};
use sparkshaft::{
    hero_progress::Progress,
    magic_catalog::{SCHOOLS, spell},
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
}

const SCHOOL_TONES: [C; 5] = [0xbaa1d8, 0xefa064, 0x89d7dd, 0xdf9195, 0xadd7a5];
const SCHOOL_HINTS: [&str; 5] = [
    "Проклятия и тени.",
    "Пламя и взрывные волны.",
    "Мороз, щиты и контроль.",
    "Волны, ярость и натиск.",
    "Уклонение и хитрые рывки.",
];
use crate::controls::{Action as Bind, Controls, quick_key, SPELL_ACTIONS};

fn book(c: &mut Canvas<'_>, h: &Town, title: &str, tone: C) {
    c.dim();
    c.r(13, 30, 360, 184, INK);
    c.r(10, 26, 364, 184, DARK);
    font::brushed_face(c.0, 10, 26, 364, 184, DARK);
    c.border(10, 26, 364, 184, tone);
    c.r(13, 29, 358, 1, 0x584352);
    for x in [15, 365] {
        for y in [33, 205] {
            c.r(x, y, 4, 3, 0x7f6268);
            c.p(x + 1, y + 1, GOLD);
            font::bolt(c.0, x + 1, y + 1);
        }
    }
    c.t(title, 24, 37, 2, tone);
    c.fit(&format!("УР. {} / 30", h.hero.level()), 282, 41, 14, GOLD);
    c.r(24, 57, 338, 1, RUST);
}

fn progress(c: &mut Canvas<'_>, h: &Town) {
    let v = &h.hero;
    let lv = v.level();
    let next = lv.saturating_add(1).min(30);
    let this_xp = Progress::threshold(lv);
    let next_xp = Progress::threshold(next);
    let have_xp = v.xp.saturating_sub(this_xp);
    let cap = next_xp.saturating_sub(this_xp);
    let fill = if cap == 0 {
        304
    } else {
        (have_xp.min(cap) * 304 / cap) as i32
    };
    book(c, h, "ПУТЬ ГЕРОЯ", GOLD);
    ui_icons::draw(c.0, Icon::Blueprint, 32, 67, 2, false);
    c.t("УРОВЕНЬ ОТКРЫВАЕТ ШКОЛЫ И РАНГИ ЧАР", 54, 70, 1, PAPER);
    c.r(38, 89, 308, 13, 0x423243);
    c.r(40, 91, fill, 9, GOLD);
    c.border(38, 89, 308, 13, 0x826664);
    c.fit(
        &format!("ОПЫТ {} / {} К УРОВНЮ {}", v.xp, next_xp, next),
        40,
        110,
        51,
        ICE,
    );
    if let Some(task) = v.task_needed() {
        let gate = (lv / 5 + 1) * 5;
        c.fit(&format!("ЗАДАНИЕ К РУБЕЖУ {}", gate), 40, 131, 51, GOLD);
        c.wrap(task, 40, 142, 51, 2, PAPER);
    } else {
        c.t("ЗАДАНИЕ РУБЕЖА ВЫПОЛНЕНО", 40, 134, 1, ICE);
    }
    c.fit(
        "НА 5-М УРОВНЕ МОЖНО ВЫБРАТЬ ОДНУ ИЗ ПЯТИ ШКОЛ.",
        40,
        168,
        51,
        MUTE,
    );
    c.fit(
        h.message
            .unwrap_or("КОНТРАКТЫ И ШАХТА ДАЮТ ОПЫТ. ESC НАЗАД."),
        40,
        187,
        51,
        PAPER,
    );
}

fn schools(c: &mut Canvas<'_>, h: &Town) {
    book(c, h, "ВЫБОР ШКОЛЫ", ICE);
    let focus = h.magic_selected.min(SCHOOL_TONES.len() - 1);
    for (i, tone) in SCHOOL_TONES.into_iter().enumerate() {
        let y = 66 + i as i32 * 19;
        let active = i == focus;
        c.r(26, y, 332, 16, if active { 0x44404f } else { 0x2d2736 });
        c.r(26, y, 2, 16, if active { tone } else { 0x684d58 });
        let id = (i * 30) as u16;
        ui_icons::draw(c.0, Icon::SpellId(id), 35, y + 4, 1, false);
        c.fit(
            &format!("{} {}", i + 1, SCHOOLS[i]),
            50,
            y + 5,
            23,
            if active { PAPER } else { tone },
        );
        c.fit(
            SCHOOL_HINTS[i],
            194,
            y + 5,
            26,
            if active { ICE } else { MUTE },
        );
    }
    c.fit(
        h.message.unwrap_or("ШКОЛА ОДНА. ВЫБОР СОХРАНЯЕТСЯ."),
        28,
        166,
        55,
        GOLD,
    );
    c.t(
        "1-5 / СТРЕЛКИ ВЫБОР / ENTER ПРИНЯТЬ / ESC НАЗАД",
        28,
        187,
        1,
        PAPER,
    );
}

fn grimoire(c: &mut Canvas<'_>, h: &Town, school: usize, controls: Option<&Controls>) {
    let key = |action| quick_key(controls, action);
    let combat_keys = SPELL_ACTIONS.map(key).join(" ");
    let tab = key(Bind::TownMagicTab);
    let clear = key(Bind::TownMagicClear);
    let scrap = key(Bind::TownMagicScrap);
    let school = school.min(SCHOOL_TONES.len() - 1);
    let tone = SCHOOL_TONES[school];
    let level = h.hero.level();
    let selected = h.magic_selected.min(29);
    let page = selected / 5;
    let id = (school * 30 + selected) as u16;
    book(c, h, SCHOOLS[school], tone);
    c.r(16, 10, 352, 11, DARK);
    c.fit(
        &format!("В БОЮ: {combat_keys} / {} НАСТРОЙКИ", key(Bind::Settings)),
        22,
        12,
        56,
        ICE,
    );
    c.fit(
        &format!("ЧАРЫ {}-{} / 30", page * 5 + 1, page * 5 + 5),
        25,
        63,
        28,
        tone,
    );
    c.t("←→ СТР.", 150, 63, 1, MUTE);
    c.r(205, 61, 1, 114, 0x594352);
    c.fit(
        &format!("СУМКА {}/10", h.hero.bag.iter().flatten().count()),
        220,
        63,
        23,
        ICE,
    );
    for (slot, cell) in h.hero.bag.iter().enumerate() {
        let r = SPELL_STORE.rect(slot).unwrap();
        slot_grid::draw(
            c.0,
            SPELL_STORE,
            slot,
            SlotVisual {
                occupied: cell.is_some(),
                selected: h.magic_focus == Some(slot),
                hovered: false,
                dragging: false,
            },
        );
        if let Some(id) = *cell {
            crate::inventory_icons::draw(
                c.0,
                Icon::SpellId(id),
                crate::inventory_icons::Frame {
                    x: r.x + 1,
                    y: r.y + 1,
                    w: r.w - 2,
                    h: r.h - 2,
                },
                false,
            );
        }
    }

    for i in 0..5 {
        let index = page * 5 + i;
        let sid = (school * 30 + index) as u16;
        let Some(s) = spell(sid) else {
            continue;
        };
        let y = 75 + i as i32 * 18;
        let is_selected = selected == index;
        let eligible = s.tier <= h.hero.tier();
        let known = h.hero.knows(sid);
        let gone = h.hero.is_scrapped(sid);
        let col = if eligible && !gone { tone } else { MUTE };
        c.r(
            25,
            y,
            173,
            16,
            if is_selected { 0x44404f } else { 0x2d2736 },
        );
        c.r(25, y, 2, 16, if is_selected { tone } else { 0x684d58 });
        ui_icons::draw(c.0, Icon::SpellId(sid), 33, y + 4, 1, !eligible || gone);
        c.fit(
            s.name,
            46,
            y + 5,
            20,
            if is_selected && eligible && !gone {
                PAPER
            } else {
                col
            },
        );
        c.t(
            if gone {
                "X"
            } else if known {
                "+"
            } else if !eligible {
                "-"
            } else {
                "?"
            },
            183,
            y + 5,
            1,
            col,
        );
    }
    c.fit(
        &format!(
            "ОПЫТ {} / {}",
            h.hero.xp,
            Progress::threshold(level.saturating_add(1).min(30))
        ),
        25,
        166,
        29,
        MUTE,
    );

    if let Some(s) = spell(id) {
        let unlock = [5u8, 15, 25]
            .get((s.tier as usize).saturating_sub(1))
            .copied()
            .unwrap_or(30);
        let label = if h.hero.is_scrapped(id) {
            "РАЗОБРАНО".to_owned()
        } else if h.hero.knows(id) {
            "В СУМКЕ".to_owned()
        } else if h.hero.can_learn(id) {
            "МОЖНО ИЗУЧИТЬ".to_owned()
        } else if level < unlock {
            format!("НУЖЕН УРОВЕНЬ {}", unlock)
        } else {
            "СУМКА ПОЛНА".to_owned()
        };
        // The spell grid's lower row ends at y=112. Keep the name and
        // three nine-pixel description lines beneath it and above the hotbar.
        c.fit(s.name, 220, 114, 23, GOLD);
        c.wrap(s.desc, 220, 123, 23, 3, PAPER);
        c.fit(
            &format!("РАНГ {} / ВЫНОСЛ. {}", s.tier, s.cost),
            220,
            150,
            23,
            ICE,
        );
        c.fit(
            &format!(
                "ПАУЗА {:.1} С / ЗОНА {}",
                s.cooldown as f32 / 60.,
                s.radius as u32
            ),
            220,
            160,
            23,
            MUTE,
        );
        c.fit(&label, 220, 169, 23, tone);
    }

    for (slot, cell) in h.hero.slots.iter().enumerate() {
        let r = SPELL_HOTBAR.rect(slot).unwrap();
        let focus =
            h.magic_focus == Some(slot + 10) || h.magic_focus.is_none() && slot == h.magic_slot;
        slot_grid::draw(
            c.0,
            SPELL_HOTBAR,
            slot,
            SlotVisual {
                occupied: cell.is_some(),
                selected: focus,
                hovered: false,
                dragging: false,
            },
        );
        if let Some(id) = *cell {
            crate::inventory_icons::draw(
                c.0,
                Icon::SpellId(id),
                crate::inventory_icons::Frame {
                    x: r.x + 1,
                    y: r.y + 1,
                    w: r.w - 2,
                    h: r.h - 2,
                },
                false,
            );
        }
        let shown = key(SPELL_ACTIONS[slot]);
        c.t(shown, r.x + 15, 181, 1, if focus { GOLD } else { PAPER });
        if let Some(s) = cell.and_then(spell) {
            let extra = shown.chars().count().saturating_sub(1);
            c.fit(s.name, r.x + 23 + (6 * extra) as i32, 181, 7 - extra,
                if focus { PAPER } else { MUTE });
        }
    }
    let footer = if h.magic_focus.is_some() {
        format!("{tab} КНИГА / ENTER ПЕРЕНОС / {scrap} РАЗБОР / {clear} СНЯТЬ")
    } else {
        format!("{tab} СУМКА / ENTER УЧИТЬ / {scrap} ДВАЖДЫ РАЗБОР / {clear} СНЯТЬ")
    };
    c.fit(
        &footer,
        25,
        193,
        56,
        PAPER,
    );
    let status = if h.magic_pending.is_some() {
        format!("НЕОБРАТИМО. ДЛЯ РАЗБОРА НАЖМИ {scrap} ЕЩЁ РАЗ.")
    } else if let Some(msg) = h.message {
        msg.to_owned()
    } else if let Some(task) = h.hero.task_needed() {
        format!("РУБЕЖ {}: {}", (level / 5 + 1) * 5, task)
    } else {
        format!("ESC НАЗАД / {combat_keys} В БОЮ")
    };
    c.fit(
        &status,
        25,
        202,
        56,
        if h.message.is_some() { GOLD } else { MUTE },
    );
}

pub fn paint(out: &mut [u8], h: &Town) {
    paint_bound(out, h, None);
}

pub fn paint_bound(out: &mut [u8], h: &Town, controls: Option<&Controls>) {
    if out.len() < (W * H * 4) as usize {
        return;
    }
    let mut c = Canvas(out);
    if h.hero.level() < 5 {
        progress(&mut c, h);
    } else if let Some(school) = h.hero.school {
        grimoire(&mut c, h, school as usize, controls);
    } else {
        schools(&mut c, h);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn pixel_book_has_milestones_school_picker_and_six_unique_pages() {
        let mut h = Town::default();
        let mut pixels = vec![0; (W * H * 4) as usize];
        let mut frames = BTreeSet::new();
        let mut record = |h: &Town| {
            paint(&mut pixels, h);
            assert!(frames.insert(pixels.clone()));
        };
        record(&h);
        h.hero.xp = Progress::threshold(5);
        h.hero.tasks = 1;
        record(&h);
        assert!(h.hero.choose_school(0));
        assert!(h.hero.learn(0));
        assert!(h.hero.equip(0, 0));
        for page in 0..6 {
            h.magic_selected = page * 5;
            record(&h);
        }
        assert_eq!(frames.len(), 8);
    }
}
