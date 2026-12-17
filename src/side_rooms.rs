// SPDX-License-Identifier: GPL-3.0-only

//! Optional rainbow-door encounters, with independently authored cover and spawn plans.

use crate::delve_layout::{Layout, Rect};

pub struct Event {
    pub name: &'static str,
    pub hint: &'static str,
    pub peaceful: bool,
    /// 0: chest, 1: healing, 2: module kit, 3: salvage.
    pub bonus: u8,
}

const fn event(name: &'static str, hint: &'static str, peaceful: bool, bonus: u8) -> Event {
    Event {
        name,
        hint,
        peaceful,
        bonus,
    }
}

pub const EVENTS: [Event; 12] = [
    event(
        "ФОНТАН КОНДЕНСАТА",
        "Тёплый пар. Здесь можно перевести дух.",
        true,
        1,
    ),
    event(
        "АРХИВ ГЕОДЕЗИСТОВ",
        "Кейс забыли среди старых карт.",
        true,
        0,
    ),
    event("КАМЕРА НАСТРОЙКИ", "Запасная оснастка для модуля.", true, 2),
    event(
        "РАЗБОРНЫЙ ДВОР",
        "Разберите бросовый металл на детали.",
        true,
        3,
    ),
    event(
        "КЛЕЩИ",
        "Рывки слева и справа. Не стойте между ними.",
        false,
        0,
    ),
    event(
        "ЛИТЕЙНЫЕ БАЛКИ",
        "Стрелки держат проходы между балками.",
        false,
        3,
    ),
    event(
        "УЗКОЕ ГОРЛО",
        "Страж держит середину, обходите по краям.",
        false,
        2,
    ),
    event(
        "ОБРАТНАЯ ТЯГА",
        "Быстрые враги заходят с дальнего фланга.",
        false,
        1,
    ),
    event(
        "ЛОМАНЫЙ КОНТУР",
        "Стрелки с двух сторон, а укрытия разбросаны.",
        false,
        0,
    ),
    event(
        "ДВОЙНОЙ КАРМАН",
        "Два стража прикрывают соседние проходы.",
        false,
        2,
    ),
    event(
        "ПЕЧЬ ПОД ДАВЛЕНИЕМ",
        "Держите дистанцию: здесь почти нет укрытий.",
        false,
        3,
    ),
    event(
        "СЛЕПОЙ УГОЛ",
        "Из-за перегородок выскакивают рывковые враги.",
        false,
        0,
    ),
];

const fn r(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect { x, y, w, h }
}

type Spawn = (i32, i32, u8);
type Template = (&'static [Rect], &'static [Spawn]);

const TEMPLATES: [Template; 12] = [
    (&[r(158, 109, 68, 32)], &[]),
    (&[r(87, 84, 29, 57), r(268, 84, 29, 57)], &[]),
    (&[r(65, 102, 72, 22), r(246, 139, 65, 20)], &[]),
    (
        &[r(71, 134, 30, 26), r(107, 134, 29, 26), r(280, 91, 47, 21)],
        &[],
    ),
    (
        &[r(136, 108, 27, 38), r(221, 108, 27, 38)],
        &[(62, 102, 2), (322, 102, 2), (192, 91, 0), (319, 153, 0)],
    ),
    (
        &[r(74, 108, 100, 14), r(211, 133, 100, 14)],
        &[(79, 83, 1), (307, 87, 1), (193, 128, 0), (264, 163, 1)],
    ),
    (
        &[r(111, 106, 34, 52), r(239, 106, 34, 52)],
        &[(192, 111, 3), (192, 88, 1), (58, 123, 0), (326, 123, 0)],
    ),
    (
        &[r(88, 89, 49, 18), r(239, 126, 48, 37)],
        &[(305, 83, 2), (337, 109, 0), (66, 131, 2), (165, 105, 1)],
    ),
    (
        &[r(100, 111, 28, 29), r(159, 87, 22, 28), r(268, 104, 35, 38)],
        &[
            (60, 85, 1),
            (326, 87, 1),
            (191, 131, 0),
            (238, 92, 1),
            (331, 154, 0),
        ],
    ),
    (
        &[r(95, 116, 75, 18), r(214, 116, 75, 18)],
        &[
            (129, 90, 3),
            (255, 90, 3),
            (194, 115, 2),
            (65, 153, 0),
            (319, 153, 0),
        ],
    ),
    (
        &[r(167, 107, 50, 19)],
        &[
            (90, 93, 2),
            (122, 85, 0),
            (254, 85, 0),
            (294, 93, 2),
            (192, 145, 3),
        ],
    ),
    (
        &[
            r(80, 107, 67, 16),
            r(131, 124, 16, 30),
            r(237, 96, 16, 29),
            r(237, 126, 67, 16),
        ],
        &[
            (62, 88, 1),
            (103, 148, 2),
            (177, 108, 2),
            (283, 100, 2),
            (326, 156, 0),
        ],
    ),
];

pub fn layout(id: usize, zone: usize) -> Option<Layout> {
    let event = EVENTS.get(id)?;
    let (cover, spawn) = TEMPLATES.get(id)?;
    Some(Layout {
        zone,
        title: event.name,
        cover: cover.to_vec(),
        spawn: spawn.to_vec(),
        boss: false,
        rest: event.peaceful,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::delve_layout::{ENTRY, EXIT};
    use std::collections::{HashSet, VecDeque};

    #[test]
    fn all_events_have_distinct_cover_and_safe_routes() {
        let mut distinct = HashSet::new();
        for (id, event) in EVENTS.iter().enumerate() {
            let room = layout(id, 3).unwrap();
            assert!(event.bonus <= 3 && !event.hint.is_empty());
            assert_eq!(room.title, event.name);
            assert_eq!(room.zone, 3);
            assert_eq!(room.spawn.is_empty(), event.peaceful);
            assert!(
                distinct.insert(
                    room.cover
                        .iter()
                        .map(|r| (r.x, r.y, r.w, r.h))
                        .collect::<Vec<_>>()
                )
            );
            let walkable = |(x, y): (i32, i32)| {
                (24..=360).contains(&x)
                    && (65..=195).contains(&y)
                    && !room.cover.iter().any(|r| {
                        (r.x - 8..=r.x + r.w + 8).contains(&x)
                            && (r.y - 8..=r.y + r.h + 8).contains(&y)
                    })
            };
            assert!(walkable(ENTRY));
            let mut queue = VecDeque::from([ENTRY]);
            let mut visited = HashSet::from([ENTRY]);
            while let Some((x, y)) = queue.pop_front() {
                for point in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                    if walkable(point) && visited.insert(point) {
                        queue.push_back(point);
                    }
                }
            }
            assert!(visited.contains(&EXIT), "exit inaccessible: {}", event.name);
            for &(x, y, kind) in &room.spawn {
                assert!(
                    kind <= 3 && visited.contains(&(x, y)),
                    "spawn inaccessible: {} ({x}, {y})",
                    event.name
                );
            }
        }
        assert!(layout(EVENTS.len(), 0).is_none());
    }
}
