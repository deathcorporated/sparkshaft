// SPDX-License-Identifier: GPL-3.0-only

use crate::font;
use sparkshaft::story_act::{Act, Choice, Device, Relay, STATION};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Foma,
    Signal,
    RelayFoma,
    RelayDevice(Device),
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

pub fn prompt(out: &mut [u8], second: bool) {
    rect(out, 65, 169, 253, 12, 0x24313b);
    font::seam(out, 65, 169, 253, 12, BRASS, 0x59381f);
    font::label(
        out,
        if second {
            "F: НУЛЕВАЯ ЖИЛА"
        } else {
            "F: ПРОПУЩЕННЫЙ ВТОРОЙ СВИСТОК"
        },
        76,
        171,
        1,
        PAPER,
    );
}

pub fn relay_page(out: &mut [u8], page: Page, act: Act, relay: Relay, save_error: bool) {
    if save_error {
        paint(out, page, act, true);
        return;
    }
    let (title, lines): (&str, &[&str]) = match (page, relay) {
        (Page::RelayFoma, Relay::Dormant) => (
            "ФОМА / НУЛЕВАЯ ЖИЛА",
            &[
                if act.ending() == Some(Choice::SoundIt) {
                    "ГОРОД ДАЛ СИГНАЛ. ИЗ ШАХТЫ ОТВЕТИЛИ."
                } else {
                    "МЕМБРАНА В АРХИВЕ ОТВЕТИЛА САМА."
                },
                "СТАРАЯ ЛИНИЯ ПРИНЯЛА ЭТО ЗА ПРОВЕРКУ.",
                "ВОЗБУДИТЕЛЬ И ЗАЗЕМЛИТЕЛЬ У ВХОДА.",
                "ENTER: ПРОВЕРИТЬ    ESC: НЕ СЕЙЧАС",
            ],
        ),
        (Page::RelayFoma, Relay::Seeking | Relay::Returning) => (
            "ФОМА / СМЕННАЯ СХЕМА",
            &[
                "В ПЕРВЫХ КОМНАТАХ: F У МЕДНОГО КАТУШЕЧНИКА.",
                "ПОТОМ F У ГОЛУБОЙ ПЛИТЫ НА ДРУГОМ КОНЦЕ.",
                "ЕСЛИ ВЕРНЁШЬСЯ ПОЗЖЕ, ЛИНИЯ БУДЕТ ЖДАТЬ.",
                "ESC: К СМЕНЕ",
            ],
        ),
        (Page::RelayFoma, Relay::Grounded | Relay::Reported) => (
            "ФОМА / ОБРАТЧИК",
            &[
                "ОБРАТЧИК ПОСЫЛАЕТ СВОЙ ИМПУЛЬС НАЗАД.",
                "НЕ БЕЙ В ОТВЕТ. ОТВЕДИ ИМПУЛЬС В ЗЕМЛЮ.",
                if relay == Relay::Grounded {
                    "ENTER: ВПИСАТЬ ПРАВИЛО В ЖУРНАЛ"
                } else {
                    "ФОМА УБИРАЕТ СХЕМУ ПОД СТЕКЛО."
                },
                "ESC: К СМЕНЕ",
            ],
        ),
        (Page::RelayDevice(Device::Exciter), _) => (
            "ВОЗБУДИТЕЛЬ",
            &[
                "[МЕДНОЕ КОЛЬЦО ДЁРГАЕТСЯ. ГУЛ ВОЗВРАЩАЕТСЯ.]",
                "ЛИНИЯ ОТБРОСИЛА ИМПУЛЬС ОБРАТНО.",
                "ИДИ К ГОЛУБОЙ ПЛИТЕ. F: ЗАЗЕМЛИТЬ.",
                "ENTER / ESC: ПРОДОЛЖИТЬ",
            ],
        ),
        (Page::RelayDevice(Device::Ground), Relay::Grounded) => (
            "ЗАЗЕМЛИТЕЛЬ",
            &[
                "[ГОЛУБАЯ ПЛИТА ЗАГОРАЕТСЯ. ГУЛ СТИХАЕТ.]",
                "СХЕМА ОТМЕЧЕНА: ОБРАТЧИК.",
                "РАССКАЖИ ФОМЕ, ЧТО СДЕЛАЛА ПЛИТА.",
                "ENTER / ESC: ПРОДОЛЖИТЬ",
            ],
        ),
        (Page::RelayDevice(Device::Ground), _) => (
            "ЗАЗЕМЛИТЕЛЬ / НЕТ ТОКА",
            &[
                "[СТРЕЛКА НЕ ДВИГАЕТСЯ.]",
                "СНАЧАЛА ПОДАЙ ИМПУЛЬС У МЕДНОЙ КАТУШКИ.",
                "ENTER / ESC: ПРОДОЛЖИТЬ",
            ],
        ),
        _ => return,
    };
    card(out, 81, title, lines)
}

pub fn relay_marker(out: &mut [u8], choice: Choice, relay: Relay, near: Option<Device>) {
    let active = relay == Relay::Returning;
    let (left_x, y) = Relay::spot(Choice::SoundIt, Device::Exciter);
    rect(
        out,
        left_x,
        y - 7,
        87,
        2,
        if active { 0xe8a451 } else { 0x64432f },
    );
    for device in [Device::Exciter, Device::Ground] {
        let (x, y) = Relay::spot(choice, device);
        match device {
            Device::Exciter => {
                rect(out, x - 11, y - 18, 23, 15, 0x17212b);
                for u in [-7, -3, 1, 5] {
                    rect(
                        out,
                        x + u,
                        y - 17,
                        2,
                        11,
                        if active { BRASS } else { 0x9d7753 },
                    );
                }
                rect(out, x - 11, y - 6, 23, 3, 0x574a3d);
            }
            Device::Ground => {
                rect(out, x - 13, y - 13, 27, 10, 0x122936);
                for u in [-8, -2, 4] {
                    rect(out, x + u, y - 11, 2, 6, 0x8ed6df);
                }
                rect(out, x - 13, y - 4, 27, 2, 0x60a1aa);
            }
        }
    }
    let prompt = match near {
        Some(Device::Exciter) => "F: ПОДАТЬ ИМПУЛЬС",
        Some(Device::Ground) => "F: ЗАЗЕМЛИТЬ",
        None if active => "ОБРАТНЫЙ ИМПУЛЬС: К ГОЛУБОЙ ПЛИТЕ",
        None => "ПРОВЕРКА ЛИНИИ: К МЕДНОЙ КАТУШКЕ",
    };
    card(out, 113, "НУЛЕВАЯ ЖИЛА", &[prompt]);
}
