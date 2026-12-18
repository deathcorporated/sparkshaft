// SPDX-License-Identifier: GPL-3.0-only

use crate::font;
#[path = "story_continuity.rs"]
mod story_continuity;
use sparkshaft::story_act::{
    Act, Choice, Device, Recipient, Relay, Roster, STATION, WATCH_TICKS, Witness,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Foma,
    Signal,
    RelayFoma,
    RelayDevice(Device),
    RosterTown(Recipient),
    RosterEvidence(Witness),
    BattleOffer(sparkshaft::story_expeditions::Case),
}

const BRASS: u32 = 0xe6be80;
const PAPER: u32 = 0xf0e2c7;
const MUTE: u32 = 0xacc9cb;

// The five checks use zero-based room < 4 and exclude special/side rooms.
// I/II work both before and after the room reward; III/IV/V only at a fork.
const ROUTE: &str = "ОБЫЧНАЯ ВЫЛАЗКА: КОМНАТЫ 1–4.";
const SIDE: &str = "НЕ ТАЙНИК, ВЕРСТАК ИЛИ БОКОВОЕ СОБЫТИЕ.";
const FORK: &str = "КОГДА ДВЕРИ ОТКРОЮТСЯ, ВЕРНИСЬ КО ВХОДУ.";
const WALK: &str = "ЧТОБЫ ПОДОЙТИ, СНАЧАЛА ВЫБЕРИ НАГРАДУ.";
const AGAIN: &str = "ПРОПУСТИЛ? В СЛЕДУЮЩЕЙ ОБЫЧНОЙ ВЫЛАЗКЕ.";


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
                    "ПРИНЕСИ МЕМБРАНУ. УЗНАЕМ, БЫЛ ЛИ ОТБОЙ.",
                    "ПОСТ У ВХОДА ПОСЛЕ БОЯ.",
                    ROUTE,
                    SIDE,
                    "ENTER: ПРОВЕРИТЬ    ESC: НЕ СЕЙЧАС",
                ],
            ),
            Act::Searching => (
                "ФОМА / МЕДНАЯ МЕМБРАНА",
                &[
                    "ПОСЛЕ БОЯ ИЩИ МЕДНЫЙ ЗНАК У ВХОДА.",
                    "СНИМИ МЕМБРАНУ И ПРИНЕСИ СЮДА.",
                    ROUTE,
                    SIDE,
                    WALK,
                    AGAIN,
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

pub fn marker(out: &mut [u8], near: bool, reward_open: bool, key: &str) {
    let (x, y) = STATION;
    rect(out, x - 8, y - 14, 17, 11, 0x121b24);
    rect(out, x - 6, y - 13, 13, 8, 0x8e633e);
    rect(out, x - 4, y - 12, 9, 6, BRASS);
    rect(out, x - 2, y - 11, 5, 4, 0x342725);
    rect(out, x, y - 10, 1, 2, PAPER);
    let action = format!("{key}: ПРОСЛУШАТЬ МЕМБРАНУ");
    let label = if near {
        action.as_str()
    } else if reward_open {
        "ВЫБЕРИ НАГРАДУ, ПОТОМ К ПОСТУ У ВХОДА"
    } else {
        "МЕДНЫЙ ПОСТ: У ВХОДА В КОМНАТУ"
    };
    card(out, 113, "ВТОРОЙ СВИСТОК", &[label]);
}

pub fn prompt(out: &mut [u8], second: bool, key: &str) {
    rect(out, 65, 169, 253, 12, 0x24313b);
    font::seam(out, 65, 169, 253, 12, BRASS, 0x59381f);
    let title = if second {
        "НУЛЕВАЯ ЖИЛА"
    } else {
        "ПРОПУЩЕННЫЙ ВТОРОЙ СВИСТОК"
    };
    font::label(out, &format!("{key}: {title}"), 76, 171, 1, PAPER);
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
                "ОБА ПРИБОРА У ВХОДА, ПОСЛЕ БОЯ.",
                ROUTE,
                SIDE,
                "ENTER: ПРОВЕРИТЬ    ESC: НЕ СЕЙЧАС",
            ],
        ),
        (Page::RelayFoma, Relay::Seeking | Relay::Returning) => (
            "ФОМА / СМЕННАЯ СХЕМА",
            &[
                if relay == Relay::Seeking {
                    "ПОСЛЕ БОЯ У ВХОДА ПОДАЙ ИМПУЛЬС."
                } else {
                    "ИМПУЛЬС УЖЕ ПОДАН. ИЩИ ПЛИТУ У ВХОДА."
                },
                if relay == Relay::Seeking {
                    "СНАЧАЛА КАТУШКА, ПОТОМ ПЛИТА."
                } else {
                    "ЗАЗЕМЛИ ЛИНИЮ: КАТУШКУ НЕ ПОВТОРЯЙ."
                },
                ROUTE,
                SIDE,
                WALK,
                AGAIN,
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
                "ИДИ К ГОЛУБОЙ ПЛИТЕ. ЗАЗЕМЛИ ЛИНИЮ.",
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

pub fn relay_marker(out: &mut [u8], choice: Choice, relay: Relay, near: Option<Device>, key: &str) {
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
    let excite = format!("{key}: ПОДАТЬ ИМПУЛЬС");
    let ground = format!("{key}: ЗАЗЕМЛИТЬ");
    let prompt = match near {
        Some(Device::Exciter) => excite.as_str(),
        Some(Device::Ground) => ground.as_str(),
        None if active => "ОБРАТНЫЙ ИМПУЛЬС: К ГОЛУБОЙ ПЛИТЕ",
        None => "ПРОВЕРКА ЛИНИИ: К МЕДНОЙ КАТУШКЕ",
    };
    card(out, 113, "НУЛЕВАЯ ЖИЛА", &[prompt]);
}

pub fn roster_prompt(out: &mut [u8], key: &str) {
    rect(out, 65, 169, 253, 12, 0x24313b);
    font::seam(out, 65, 169, 253, 12, BRASS, 0x59381f);
    font::label(out, &format!("{key}: ПОСЛЕДНИЙ НАРЯД"), 76, 171, 1, PAPER);
}

pub fn roster_markers(out: &mut [u8], near: Option<Witness>, ticks: u8) {
    for mark in Witness::ALL {
        let (x, y) = mark.spot();
        rect(out, x - 12, y - 8, 25, 17, 0x1c2931);
        match mark {
            Witness::Print => {
                for u in [-8, 2] {
                    rect(out, x + u, y - 5, 5, 9, 0xa58155);
                    rect(out, x + u + 1, y - 3, 3, 2, 0xd7b07d);
                }
            }
            Witness::Lamp => {
                for u in [-7, -1, 5] {
                    rect(out, x + u, y - 5, 3, 8, 0x73cbd4);
                }
                rect(out, x - 7, y + 2, 15, 2, 0x4e829c);
            }
        }
        if near == Some(mark) {
            font::seam(out, x - 13, y - 9, 27, 19, BRASS, 0x59381f);
        }
    }
    let hint = match near {
        Some(Witness::Print) => "СЛЕД ЖЕТОНА: ОСТАНОВИСЬ НА МЕТКЕ",
        Some(Witness::Lamp) => "ДЕЖУРНАЯ ЛАМПА: ОСТАНОВИСЬ НА МЕТКЕ",
        None => "СЛЕВА СЛЕД, СПРАВА ЛАМПА. ВЫБЕРИ ОДНО.",
    };
    card(out, 113, "ПОСЛЕДНИЙ НАРЯД", &[hint]);
    if near.is_some() {
        rect(out, 53, 141, 89, 3, 0x282426);
        rect(
            out,
            53,
            141,
            i32::from(ticks) * 89 / i32::from(WATCH_TICKS),
            3,
            BRASS,
        );
    }
}

pub fn roster_page(
    out: &mut [u8], page: Page, roster: Roster, save_error: bool,
    progress: sparkshaft::story_expeditions::Progress,
) {
    if save_error {
        paint(out, page, Act::Unheard, true);
        return;
    }
    if let Page::RosterTown(at) = page
        && let Some(reply) = story_continuity::reply(at, roster, progress)
    {
        if progress.outpost_done {
            card(out, 83, reply.title, &reply.lines);
        } else {
            let [voice, action, detail, close] = reply.lines;
            card(out, 83, reply.title, &[voice, action, detail, ROUTE, SIDE, FORK, AGAIN, close]);
        }
        return;
    }
    let (name, body): (&str, &[&str]) = match (page, roster) {
        (Page::RosterEvidence(Witness::Print), _) => (
            "СЛЕД ПОД ПОСТОМ",
            &[
                "СЛЕД СМЕННОГО ЖЕТОНА В СЫРОЙ КРАСКЕ.",
                "ОН ПРИЖАТ ИЗНУТРИ. КТО-ТО БЫЛ У ДВЕРИ.",
                "ПОКАЖИ УЛИКУ СОНЕ. ENTER / ESC: ЗАКРЫТЬ",
            ],
        ),
        (Page::RosterEvidence(Witness::Lamp), _) => (
            "ДЕЖУРНАЯ ЛАМПА",
            &[
                "[ЛАМПА ВОЗВРАЩАЕТ ВТОРОЙ СИГНАЛ БЕЗ ЛЮДЕЙ.]",
                "ПОДТВЕРЖДЕНИЕ МОГЛА ПОСЛАТЬ САМА ЛИНИЯ.",
                "ПОКАЖИ УЛИКУ СОНЕ. ENTER / ESC: ЗАКРЫТЬ",
            ],
        ),
        (Page::RosterTown(_), Roster::Unheard) => (
            "СОНЯ / ПОСЛЕДНИЙ НАРЯД",
            &[
                "ФОМА ЗАЧЕРКНУЛ ФАМИЛИЮ ДЕЖУРНОГО.",
                "ОН ГОВОРИТ: ПОСТ БЫЛ ПУСТ.",
                "НА МОЕЙ КАРТЕ ПОСТ ОТМЕЧЕН РАБОЧИМ.",
                ROUTE,
                FORK,
                "ENTER: ВЗГЛЯНУТЬ    ESC: НЕ СЕЙЧАС",
            ],
        ),
        (Page::RosterTown(_), Roster::Observing) => (
            "СОНЯ / КАРТА ПОСТА",
            &[
                "У ВХОДА ВСТАНЬ НА МЕТКУ И ПОДОЖДИ.",
                "СЛЕВА СЛЕД, СПРАВА ЛАМПА. ВЫБЕРИ ОДНО.",
                ROUTE,
                SIDE,
                FORK,
                AGAIN,
                "ESC: ЗАКРЫТЬ",
            ],
        ),
        (Page::RosterTown(_), Roster::Witnessed(mark)) => (
            "СОНЯ / УЛИКА",
            &[
                if mark == Witness::Print {
                    "СЛЕД ВНУТРИ. ЗНАЧИТ, ОН НЕ СБЕЖАЛ."
                } else {
                    "ЛАМПА ОТВЕЧАЛА И БЕЗ ДЕЖУРНОГО."
                },
                "КОГО ПРЕДУПРЕДИТЬ ОБ ОБРАТЧИКЕ?",
                "1: СОНЮ    2: ФОМУ    ESC: РЕШИТЬ ПОЗЖЕ",
            ],
        ),
        (Page::RosterTown(at), Roster::Decided(_, target)) if at == target => (
            if target == Recipient::Sonya {
                "СОНЯ / ПРЕДУПРЕЖДЕНИЕ"
            } else {
                "ФОМА / ПРЕДУПРЕЖДЕНИЕ"
            },
            &[
                "ПЕРЕДАТЬ СХЕМУ ОБРАТНОГО ИМПУЛЬСА?",
                "ENTER: ПЕРЕДАТЬ    ESC: ПОЗЖЕ",
            ],
        ),
        (Page::RosterTown(_), Roster::Decided(_, target)) => (
            "ПОСЛЕДНИЙ НАРЯД",
            &[
                if target == Recipient::Sonya {
                    "ПРЕДУПРЕДИ СОНЮ В РАЗГОВОРЕ."
                } else {
                    "ПРЕДУПРЕДИ ФОМУ В РАЗГОВОРЕ."
                },
                "ESC: ПРОДОЛЖИТЬ",
            ],
        ),
        _ => return,
    };
    card(out, 83, name, body);
}

pub fn battle_portal(
    out: &mut [u8],
    case: sparkshaft::story_expeditions::Case,
    near: bool,
    key: &str,
) {
    let (x, y) = sparkshaft::story_expeditions::PORTAL;
    rect(out, x - 10, y - 19, 21, 14, 0x233944);
    font::seam(out, x - 10, y - 19, 21, 14, BRASS, 0x342627);
    for u in [-6, -1, 4] {
        rect(out, x + u, y - 14, 2, 5, 0x9fe4df);
    }
    let action = format!("{key}: ОСМОТРЕТЬ СЮЖЕТНЫЙ ЛЮК");
    card(
        out,
        113,
        case.title(),
        &[if near {
            action.as_str()
        } else {
            "СЮЖЕТНЫЙ ЛЮК У ВХОДА / МОЖНО ПРОЙТИ МИМО"
        }],
    );
}

pub fn battle_offer(out: &mut [u8], case: sparkshaft::story_expeditions::Case) {
    use sparkshaft::story_expeditions::Episode;
    let body: &[&str] = match (case.episode, case.recipient) {
        (Episode::Echo, Recipient::Sonya) => &[
            "СОНЯ ПОВЕСИЛА СИНЮЮ МЕТКУ У ЛОЖНОЙ ЛИНИИ.",
            "ВНУТРИ ТРИ СТАРЫХ АВТОМАТА. УБЕРИ ДОЗОР.",
            "ПОСЛЕ БОЯ ПРОВЕРЬ ПРОВОД В ПОДСВЕТКЕ.",
            "ENTER: ВОЙТИ    ESC: НЕ СЕЙЧАС",
        ],
        (Episode::Echo, Recipient::Foma) => &[
            "ФОМА ОСТАВИЛ ЗАПИСКУ НА ЛОЖНОЙ ЛИНИИ.",
            "ВНУТРИ ТРИ СТАРЫХ АВТОМАТА. УБЕРИ ДОЗОР.",
            "ПОСЛЕ БОЯ ПРОВЕРЬ ПРОВОД В ПОДСВЕТКЕ.",
            "ENTER: ВОЙТИ    ESC: НЕ СЕЙЧАС",
        ],
        (Episode::Outpost, _) => &[
            "ОБРАТЧИК СТОИТ У ВОРОТ.",
            "ПОКА КАБЕЛЬ ПОД ТОКОМ, ЕГО ЩИТ НЕ ПАДАЕТ.",
            "ПЛИТА С ЧЕТЫРЬМЯ ПОЛОСАМИ СНИМАЕТ ЩИТ.",
            "ENTER: ВОЙТИ    ESC: НЕ СЕЙЧАС",
        ],
    };
    card(out, 105, case.title(), body);
}

fn shield_hint(case: sparkshaft::story_expeditions::Case) -> &'static str {
    if case.scene_spot().0 > sparkshaft::story_expeditions::PORTAL.0 {
        "ЩИТ ВКЛЮЧЁН. ПЛИТА С 4 ПОЛОСАМИ СПРАВА."
    } else {
        "ЩИТ ВКЛЮЧЁН. ПЛИТА С 4 ПОЛОСАМИ СЛЕВА."
    }
}

pub fn battle(
    out: &mut [u8],
    fight: &sparkshaft::story_expeditions::Battle,
    run: &sparkshaft::delve::Run,
    error: bool,
    fire: &str,
    mouse: bool,
) {
    use sparkshaft::story_expeditions::{Episode, Phase};
    let (x, y) = fight.case.scene_spot();
    let portal = fight.case.episode == Episode::Outpost;
    let terminal = error || matches!(fight.phase, Phase::Won | Phase::Lost);
    if terminal {
        for rgba in out.chunks_exact_mut(4) {
            for channel in &mut rgba[..3] {
                *channel = (u16::from(*channel) * 5 / 9) as u8;
            }
        }
    }
    let power = match fight.phase {
        Phase::Grounded | Phase::Won => 0x82bfab,
        Phase::Shielded => 0x79dbe2,
        _ => BRASS,
    };
    rect(out, x - 14, y - 7, 29, 15, 0x152932);
    font::seam(out, x - 14, y - 7, 29, 15, power, 0x4b4339);
    if portal {
        for u in [-9, -3, 3, 9] {
            rect(out, x + u, y - 4, 2, 10, power);
        }
    } else {
        rect(out, x - 35, y - 2, 70, 2, 0x704f38);
        if fight.phase == Phase::Won {
            rect(out, x - 5, y - 4, 10, 6, 0x152932);
            rect(out, x - 8, y - 6, 3, 7, power);
        } else {
            rect(out, x - 8, y - 3, 16, 4, power);
        }
    }
    if let Some(guard) = run.enemies.first().filter(|e| portal && e.hp > 0) {
        let (gx, gy) = (guard.x as i32, guard.y as i32);
        if fight.phase == Phase::Shielded {
            // Square brackets and a diagonal plate make the shield legible
            // independently of colour. No flashing or effect intensity change.
            for side in [-1, 1] {
                let edge = gx + side * 15;
                rect(out, edge, gy - 8, 2, 16, power);
                rect(
                    out,
                    if side < 0 { edge } else { edge - 3 },
                    gy - 8,
                    5,
                    2,
                    power,
                );
                rect(
                    out,
                    if side < 0 { edge } else { edge - 3 },
                    gy + 6,
                    5,
                    2,
                    power,
                );
            }
            rect(out, gx - 3, gy - 15, 7, 4, 0x3c585a);
        }
        font::label(out, "ОБРАТЧИК", gx.saturating_sub(23), gy + 13, 1, PAPER);
    }
    let button = if mouse {
        format!("{fire}/ЛКМ")
    } else {
        fire.to_owned()
    };
    let sweep = format!("УБЕРИ ДОЗОР. ОГОНЬ: {button}.");
    let ground = format!("[КАБЕЛЬ ГАСНЕТ.] ЩИТ СНЯТ. ОГОНЬ: {button}.");
    let line: &[&str] = if error {
        &[
            "ЗАПИСЬ НЕ УДАЛАСЬ. ENTER: ПОВТОРИТЬ.",
            "ESC: ВЕРНУТЬСЯ БЕЗ ЗАЧЁТА",
        ]
    } else {
        match (fight.case.episode, fight.phase) {
            (_, Phase::Lost) => &[
                "ПОСТ НЕ ЗАЧИЩЕН. БОЕВАЯ СМЕНА ЦЕЛА.",
                "ENTER / ESC: ВЕРНУТЬСЯ",
            ],
            (Episode::Echo, Phase::Sweep) => &[sweep.as_str()],
            (Episode::Echo, Phase::Inspect) => &["БОЙ СТИХ. ПОДОЙДИ К ПОДСВЕЧЕННОМУ ПРОВОДУ."],
            (Episode::Echo, Phase::Won) if fight.case.witness == Witness::Print => &[
                "[ЗА ЖЕТОНОМ: МЕДНЫЙ МОСТИК МЕЖДУ ЖИЛАМИ.]",
                "НЕ ЧЕЛОВЕК ОТВЕЧАЛ. МОСТИК ПОВТОРЯЛ СИГНАЛ.",
                "ENTER / ESC: ВЕРНУТЬСЯ К СМЕНЕ",
            ],
            (Episode::Echo, Phase::Won) => &[
                "[ЛАМПА ГАСНЕТ, КОГДА ТЫ СНИМАЕШЬ ПЕРЕМЫЧКУ.]",
                "ОТВЕТ ПОСЫЛАЛ ЗАМКНУТЫЙ ОБХОД, НЕ ДЕЖУРНЫЙ.",
                "ENTER / ESC: ВЕРНУТЬСЯ К СМЕНЕ",
            ],
            (Episode::Outpost, Phase::Shielded) => &[shield_hint(fight.case)],
            (Episode::Outpost, Phase::Grounded) => &[ground.as_str()],
            (Episode::Outpost, Phase::Won) if fight.case.recipient == Recipient::Sonya => &[
                "СОНЯ СТАВИТ НА КАРТЕ ЗНАК: ПРОХОД СВОБОДЕН.",
                "ИМЯ ДЕЖУРНОГО ВОЗВРАЩЕНО В НАРЯД.",
                "ENTER / ESC: ВЕРНУТЬСЯ К СМЕНЕ",
            ],
            (Episode::Outpost, Phase::Won) => &[
                "ФОМА ПРИНОСИТ ДЕЖУРНОМУ ЗАПАСНУЮ ЛАМПУ.",
                "ПОСТ СНОВА ОТВЕЧАЕТ СВОИМ ГОЛОСОМ.",
                "ENTER / ESC: ВЕРНУТЬСЯ К СМЕНЕ",
            ],
            _ => &[],
        }
    };
    if terminal {
        card(out, 108, fight.case.title(), line);
    } else if let Some(text) = line.first() {
        // The normal HUD ends at y45. Keep one short line in the ceiling
        // band before the interactive rail, instead of masking the HUD or
        // guard silhouette with a duplicated chapter title.
        let w = (text.chars().count() as i32 * 6 + 18).clamp(90, 318);
        let left = (384 - w) / 2;
        rect(out, left, 46, w, 11, 0x202b36);
        font::seam(out, left, 46, w, 11, BRASS, 0x59381f);
        font::label(out, text, left + 9, 48, 1, PAPER);
    }
}

#[cfg(test)]
mod route_cues_tests {
    use super::*;
    use sparkshaft::story_expeditions::{Case, Episode};

    #[test]
    fn shield_text_uses_actual_recipients_side_and_noncolor_cue() {
        for (recipient, expected_right) in [(Recipient::Foma, false), (Recipient::Sonya, true)] {
            let case = Case { recipient, episode: Episode::Outpost, witness: Witness::Lamp };
            let cue = shield_hint(case);
            assert_eq!(case.scene_spot().0 > 192, expected_right);
            assert!(cue.contains(if expected_right { "СПРАВА" } else { "СЛЕВА" }));
            assert!(cue.contains("4 ПОЛОСАМИ"));
            assert!(cue.chars().count() * 6 + 18 <= 318);
        }
    }
}

#[cfg(test)]
mod missed_route_cards_tests {
    use super::*;
    use sparkshaft::story_expeditions::Progress;

    fn fits(out: &[u8], scale: usize) {
        let width = 384 * scale;
        let ink = |rgba: &[u8]| matches!(rgba, [0xf0, 0xe2, 0xc7, 255] | [0xac, 0xc9, 0xcb, 255]);
        let mut strokes = 0;
        for (i, rgba) in out.chunks_exact(4).enumerate() {
            if ink(rgba) {
                let x = i % width;
                let y = i / width;
                assert!((52 * scale..339 * scale).contains(&x), "text escaped card at x={x} density={scale}");
                assert!((96 * scale..180 * scale).contains(&y), "text escaped card at y={y} density={scale}");
                strokes += 1;
            }
        }
        assert!(strokes > 200, "the test must inspect actual glyphs");
    }

    #[test]
    fn missed_route_cards_fit_legacy_and_native_raster() {
        for scale in [1, 4] {
            let mut out = vec![0; 384 * 216 * scale * scale * 4];
            let mut test = |paint: &dyn Fn(&mut [u8])| {
                out.fill(0);
                paint(&mut out);
                fits(&out, scale);
            };
            for act in [Act::Unheard, Act::Searching] {
                test(&|out| paint(out, Page::Foma, act, false));
            }
            for relay in [Relay::Dormant, Relay::Seeking, Relay::Returning] {
                test(&|out| relay_page(out, Page::RelayFoma, Act::Resolved(Choice::KeepIt), relay, false));
            }
            for state in [Roster::Unheard, Roster::Observing] {
                test(&|out| roster_page(out, Page::RosterTown(Recipient::Sonya), state, false, Progress::default()));
            }
            for echo_done in [false, true] {
                for recipient in [Recipient::Foma, Recipient::Sonya] {
                    test(&|out| roster_page(
                        out,
                        Page::RosterTown(recipient),
                        Roster::Warned(Witness::Print, recipient),
                        false,
                        Progress { echo_done, outpost_done: false },
                    ));
                }
            }
            test(&|out| marker(out, false, true, "U"));
        }
    }
}
