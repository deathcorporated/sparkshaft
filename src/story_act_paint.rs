// SPDX-License-Identifier: GPL-3.0-only

use crate::font;
use sparkshaft::story_act::{Act, Choice, STATION};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Foma,
    Signal,
}

const BRASS: u32 = 0xe6be80;
const PAPER: u32 = 0xf0e2c7;
const MUTE: u32 = 0xacc9cb;

fn rect(out: &mut [u8], x: i32, y: i32, w: i32, h: i32, c: u32) {
    font::rect(out, x, y, w, h, c);
}

fn card(out: &mut [u8], y: i32, title: &str, lines: &[&str]) {
    let h = 17 + lines.len() as i32 * 10;
    rect(out, 41, y + 3, 306, h, 0x101620);
    rect(out, 39, y, 306, h, 0x263039);
    font::seam(out, 39, y, 306, h, BRASS, 0x59381f);
    font::bolt(out, 43, y + 5);
    font::bolt(out, 339, y + 5);
    font::label(out, title, 52, y + 5, 1, BRASS);
    for (i, line) in lines.iter().enumerate() {
        let c = if i + 1 == lines.len() { MUTE } else { PAPER };
        font::label(out, line, 52, y + 17 + i as i32 * 10, 1, c);
    }
}

pub fn paint(out: &mut [u8], page: Page, act: Act, save_error: bool) {
    let (title, lines): (&str, &[&str]) = if save_error {
        (
            "НЕ УДАЛОСЬ ЗАПИСАТЬ ИСТОРИЮ",
            &[
                "СОСТОЯНИЕ НЕ ИЗМЕНИЛОСЬ.",
                "ПОВТОРИТЕ ВЫБОР ИЛИ НАЖМИТЕ ESC.",
            ],
        )
    } else if page == Page::Signal {
        (
            "СИГНАЛЬНЫЙ ПОСТ",
            &[
                "[КОРОТКИЙ УДАР. ПАУЗА. ВТОРОЙ УДАР.]",
                "МЕМБРАНА РАБОТАЕТ. ТЫ СНИМАЕШЬ ЕЁ.",
                "ОТНЕСИ МЕМБРАНУ ФОМЕ В ГОРОД.",
                "ENTER / ESC: ПРОДОЛЖИТЬ",
            ],
        )
    } else {
        match act {
            Act::Unheard => (
                "ФОМА / ПРОПУЩЕННЫЙ ВТОРОЙ СВИСТОК",
                &[
                    "ПЕРВЫЙ СВИСТОК: СМЕНА ВЫШЛА.",
                    "ВТОРОЙ: ВСЕ ВЕРНУЛИСЬ. ЕГО НЕ БЫЛО.",
                    "В ПЕРВЫХ КОМНАТАХ ЕСТЬ СТАРЫЙ ПОСТ.",
                    "ENTER: ПРОВЕРИТЬ    ESC: НЕ СЕЙЧАС",
                ],
            ),
            Act::Searching => (
                "ФОМА / МЕДНАЯ МЕМБРАНА",
                &[
                    "ПОСЛЕ БОЯ ИЩИ МЕДНЫЙ ЗНАК У ВХОДА.",
                    "ПОДОЙДИ И НАЖМИ F.",
                    "ESC: ЗАКРЫТЬ",
                ],
            ),
            Act::HasMembrane => (
                "ФОМА / ВТОРОЙ СИГНАЛ",
                &[
                    "МЕМБРАНА ПОМНИТ ОБА УДАРА.",
                    "ТЕПЕРЬ ПОСЛЕДНЕЕ СЛОВО ЗА ТОБОЙ.",
                    "1: ДАТЬ СИГНАЛ    2: ОСТАВИТЬ В АРХИВЕ",
                    "ESC: РЕШИТЬ ПОЗЖЕ",
                ],
            ),
            Act::Resolved(Choice::SoundIt) => (
                "ФОМА / ВТОРОЙ СВИСТОК",
                &[
                    "[ВТОРОЙ СИГНАЛ РАЗНОСИТСЯ ПО ГОРОДУ.]",
                    "ФОМА: ВОТ ТЕПЕРЬ СМЕНА ЗАКРЫТА.",
                    "ESC: ЗАКРЫТЬ",
                ],
            ),
            Act::Resolved(Choice::KeepIt) => (
                "ФОМА / СМЕННЫЙ ЖУРНАЛ",
                &[
                    "ФОМА КЛАДЁТ МЕМБРАНУ МЕЖДУ СТРАНИЦ.",
                    "ФОМА: МЫ НЕ ЗАБЫЛИ. И ЭТОГО ХВАТИТ.",
                    "ESC: ЗАКРЫТЬ",
                ],
            ),
        }
    };
    card(out, 82, title, lines);
}

pub fn marker(out: &mut [u8], near: bool, reward_open: bool) {
    let (x, y) = STATION;
    rect(out, x - 8, y - 14, 17, 11, 0x121b24);
    rect(out, x - 6, y - 13, 13, 8, 0x8e633e);
    rect(out, x - 4, y - 12, 9, 6, BRASS);
    rect(out, x - 2, y - 11, 5, 4, 0x342725);
    rect(out, x, y - 10, 1, 2, PAPER);
    let label = if near {
        "F: ПРОСЛУШАТЬ МЕМБРАНУ"
    } else if reward_open {
        "МЕДНЫЙ ПОСТ У ВХОДА: ПОСЛЕ ВЫБОРА"
    } else {
        "МЕДНЫЙ ПОСТ: У ВХОДА В КОМНАТУ"
    };
    card(out, 113, "ВТОРОЙ СВИСТОК", &[label]);
}

pub fn prompt(out: &mut [u8]) {
    rect(out, 65, 169, 253, 12, 0x24313b);
    font::seam(out, 65, 169, 253, 12, BRASS, 0x59381f);
    font::label(out, "F: ПРОПУЩЕННЫЙ ВТОРОЙ СВИСТОК", 76, 171, 1, PAPER);
}
