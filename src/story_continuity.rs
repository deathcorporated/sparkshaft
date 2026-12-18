// SPDX-License-Identifier: GPL-3.0-only
//! In-town reactions read existing receipts. Nothing here can award or write.
use sparkshaft::story_act::{Recipient, Roster, Witness};
use sparkshaft::story_expeditions::Progress;

pub(super) struct Reply {
    pub title: &'static str,
    pub lines: [&'static str; 4],
}

pub(super) fn reply(at: Recipient, state: Roster, progress: Progress) -> Option<Reply> {
    let Roster::Warned(witness, target) = state else {
        return None;
    };
    let title = match (at, progress.outpost_done, progress.echo_done) {
        (Recipient::Foma, true, _) => "ФОМА / ПОСЛЕ СМЕНЫ",
        (Recipient::Sonya, true, _) => "СОНЯ / ПОСЛЕ СМЕНЫ",
        (Recipient::Foma, false, true) => "ФОМА / СВЯЗЬ ВЕРНУЛАСЬ",
        (Recipient::Sonya, false, true) => "СОНЯ / СВЯЗЬ ВЕРНУЛАСЬ",
        (Recipient::Foma, false, false) => "ФОМА / ЛОЖНЫЙ ОТКЛИК",
        (Recipient::Sonya, false, false) => "СОНЯ / ЛОЖНЫЙ ОТКЛИК",
    };
    let (voice, action, detail) = if progress.outpost_done {
        let voice = match (at, target) {
            (Recipient::Sonya, Recipient::Sonya) => "Я ОСТАВИЛА СВЕТ НАД СХЕМОЙ. ВДРУГ НУЖНА.",
            (Recipient::Foma, Recipient::Sonya) => "СОНЯ ВЕРНУЛАСЬ ПЕРВОЙ. Я ПЕРЕСЧИТАЛ ВСЕХ.",
            (Recipient::Foma, Recipient::Foma) => "Я ДОЖДАЛСЯ ВСЕХ. ТЕПЕРЬ МОЖНО СПАТЬ.",
            (Recipient::Sonya, Recipient::Foma) => "ФОМА НЕ ПОГАСИЛ ЛАМПУ, ПОКА ЖДАЛ ТЕБЯ.",
        };
        (
            voice,
            "У СРЕДНЕГО РЫЧАГА МОЖНО ПЕРЕКЛЮЧИТЬ СВЕТ.",
            "ПОД НИМ ВИДНЫ СХЕМА ИЛИ ВЕРСТАК.",
        )
    } else if progress.echo_done {
        let voice = match (at, target) {
            (Recipient::Sonya, Recipient::Sonya) => "ТЕПЕРЬ ЛИНИЯ ОТВЕЧАЕТ ТОЛЬКО ОДИН РАЗ.",
            (Recipient::Foma, Recipient::Sonya) => "СОНЯ ВЕРНУЛА СВЯЗЬ. СЛЫШУ ОДИН УДАР.",
            (Recipient::Foma, Recipient::Foma) => "ОДИН УДАР. ТЕПЕРЬ ВЕРЮ, ЧТО ОН НАШ.",
            (Recipient::Sonya, Recipient::Foma) => "ФОМА ПЕРЕДАЛ: ЛИШНЕГО ОТКЛИКА НЕТ.",
        };
        (
            voice,
            "ФОРПОСТ: ТОТ ЖЕ ЗНАК У ВХОДА В ШАХТУ.",
            "ИЩИ ПОСЛЕ БОЯ В ОДНОЙ ИЗ ПЕРВЫХ КОМНАТ.",
        )
    } else {
        let voice = match (at, target) {
            (Recipient::Sonya, Recipient::Sonya) => "Я СМЕНИЛА УКАЗАТЕЛЬ. ВРАГУ ДВЕРЬ НЕ ПОКАЖУ.",
            (Recipient::Foma, Recipient::Sonya) => "СОНЯ ВЗЯЛА СХЕМУ. Я ПРИГОТОВЛЮ ФОНАРИ.",
            (Recipient::Foma, Recipient::Foma) => "Я ВПИСАЛ ФАМИЛИЮ ОБРАТНО. СМЕНУ ВСТРЕЧУ.",
            (Recipient::Sonya, Recipient::Foma) => "СХЕМА У ФОМЫ. НЕ ЗНАЮ, КАК ОН РЕШИТ.",
        };
        let detail = match witness {
            Witness::Lamp => "ЖДИ ДВОЙНОГО ОТКЛИКА, КАК У ТОЙ ЛАМПЫ.",
            Witness::Print => "ПОСТ ИЗНУТРИ НЕ БЫЛ ПУСТ. ПРОВЕРЬ СВЯЗЬ.",
        };
        (voice, "ПОСЛЕ БОЯ ИЩИ ЗНАК У ВХОДА В ШАХТУ.", detail)
    };
    Some(Reply {
        title,
        lines: [voice, action, detail, "ESC: К СМЕНЕ"],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replies_fit_the_card_and_do_not_name_a_later_landmark_early() {
        for witness in [Witness::Lamp, Witness::Print] {
            for target in [Recipient::Foma, Recipient::Sonya] {
                let roster = Roster::Warned(witness, target);
                for at in [Recipient::Foma, Recipient::Sonya] {
                    for (echo_done, outpost_done, clue) in [
                        (false, false, "ЗНАК"),
                        (true, false, "ФОРПОСТ"),
                        (true, true, "РЫЧАГ"),
                    ] {
                        let reply = reply(
                            at,
                            roster,
                            Progress {
                                echo_done,
                                outpost_done,
                            },
                        )
                        .unwrap();
                        assert!(reply.lines[1].contains(clue));
                        assert!(reply.title.chars().count() < 47);
                        assert!(reply.lines.iter().all(|l| l.chars().count() <= 47));
                        assert!(reply.title.starts_with(match at {
                            Recipient::Foma => "ФОМА",
                            Recipient::Sonya => "СОНЯ",
                        }));
                        if !outpost_done {
                            assert!(reply.lines.iter().all(|line| !line.contains("РЫЧАГ")));
                        }
                    }
                }
            }
        }
        assert!(reply(Recipient::Foma, Roster::Unheard, Progress::default()).is_none());
    }
}
