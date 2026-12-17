// SPDX-License-Identifier: GPL-3.0-only

//! The expanded population of the mine. This file is data only: each entry
//! combines one movement/attack brain with one independent combat event.
//! A trick must change player decisions; color and health are not mechanics.

#[derive(Clone, Copy, Debug)]
pub struct MobSpec {
    pub name: &'static str,
    /// 0 Close, 1 Aim, 2 Lunge, 3 Ward, 4 Orbit, 5 Retreat,
    /// 6 Flank, 7 Mortar, 8 Weave, 9 Ambush.
    pub brain: u8,
    /// 0 Feint, 1 Backstep, 2 Brace, 3 Echo, 4 Fork.
    pub trick: u8,
    pub hp: i16,
    /// sRGB packed as 0xRRGGBB.
    pub hue: u32,
    /// Walking speed in pixels per fixed tick.
    pub speed: f32,
    /// Tell and recovery in 60 Hz simulation ticks.
    pub windup: u16,
    pub recovery: u16,
    /// Distance required to start a tell, in pixels.
    pub range: f32,
}

pub const FIRST_MOB: u8 = 5;
pub const LAST_MOB: u8 = 54;

/// Movement/attack descriptions in brain-ID order, usable in a bestiary UI.
pub const BRAINS: [&str; 10] = [
    "Сближается и бьёт в упор",
    "Держит дистанцию и целится",
    "Обозначает путь и бросается по прямой",
    "Медленно теснит и бьёт веером",
    "Обходит по дуге, выпускает кольцо",
    "Отступает и стреляет парой",
    "Заходит сбоку, выпускает веер",
    "Издалека посылает залп в точку",
    "Меняет сторону и сводит два заряда",
    "Замирает, затем резко сокращает дистанцию",
];

pub const TRICKS: [&str; 5] = [
    "Под конец замаха меняет прицел",
    "В окно восстановления отступает",
    "Укрепляется во время замаха",
    "Повторяет атаку с задержкой",
    "После основного удара выпускает боковую пару",
];

macro_rules! mob {
    ($name:literal,$brain:literal,$trick:literal,$hp:literal,$hue:literal,$speed:literal,$windup:literal,$recovery:literal,$range:literal) => {
        MobSpec {
            name: $name,
            brain: $brain,
            trick: $trick,
            hp: $hp,
            hue: $hue,
            speed: $speed,
            windup: $windup,
            recovery: $recovery,
            range: $range,
        }
    };
}

pub const MOBS: [MobSpec; 50] = [
    mob!("Заклёпщик", 0, 0, 3, 0xe29d70, 1.35, 27, 34, 32.0),
    mob!("Клешник", 0, 1, 3, 0xcb8d66, 1.39, 23, 36, 33.0),
    mob!("Тиски", 0, 2, 4, 0xe4b374, 1.20, 29, 44, 31.0),
    mob!("Звонарь", 0, 3, 4, 0xeac292, 1.26, 30, 39, 34.0),
    mob!("Расщеп", 0, 4, 4, 0xc98256, 1.30, 28, 40, 32.0),
    mob!("Оптик", 1, 0, 4, 0x8dd3ca, 0.87, 34, 38, 151.0),
    mob!("Гильзовик", 1, 1, 3, 0x70b0aa, 0.95, 29, 40, 131.0),
    mob!("Заслонщик", 1, 2, 5, 0x71a497, 0.77, 34, 45, 139.0),
    mob!("Повторщик", 1, 3, 4, 0x9ee0d1, 0.82, 36, 44, 147.0),
    mob!("Трёхзрачок", 1, 4, 4, 0x77c4bd, 0.81, 31, 42, 134.0),
    mob!("Ложный бур", 2, 0, 4, 0xf0af6e, 1.18, 30, 49, 102.0),
    mob!("Откатник", 2, 1, 5, 0xf39258, 1.18, 27, 44, 96.0),
    mob!("Ходовой клин", 2, 2, 6, 0xc68a50, 1.02, 36, 54, 104.0),
    mob!("Двойной зуб", 2, 3, 5, 0xf3bd7a, 1.04, 31, 56, 93.0),
    mob!("Стружник", 2, 4, 5, 0xdd9756, 1.10, 34, 47, 105.0),
    mob!("Створник", 3, 0, 6, 0xb9a788, 0.74, 35, 43, 91.0),
    mob!("Отливщик", 3, 1, 6, 0xa88b76, 0.78, 34, 47, 88.0),
    mob!("Глухой щит", 3, 2, 8, 0xc5ac89, 0.65, 38, 54, 96.0),
    mob!("Камертон", 3, 3, 7, 0xb39486, 0.71, 38, 48, 107.0),
    mob!("Чугунный веер", 3, 4, 7, 0xd3a575, 0.73, 37, 48, 98.0),
    mob!("Лунник", 4, 0, 4, 0xc2aaf0, 1.05, 29, 42, 110.0),
    mob!("Спутник", 4, 1, 5, 0xa38dda, 1.12, 26, 38, 98.0),
    mob!("Кольцевик", 4, 2, 6, 0x8d79c4, 0.95, 36, 49, 108.0),
    mob!("Многозвон", 4, 3, 5, 0xd8b6e2, 1.03, 34, 51, 116.0),
    mob!("Коронник", 4, 4, 5, 0xb583d3, 1.02, 31, 44, 115.0),
    mob!("Шлаковый краб", 5, 0, 4, 0x91ce88, 1.15, 30, 37, 115.0),
    mob!("Попятник", 5, 1, 4, 0x8ab676, 1.25, 28, 43, 104.0),
    mob!("Щитохвост", 5, 2, 6, 0x7d9969, 1.14, 36, 50, 118.0),
    mob!("Створчатый", 5, 3, 5, 0xb6da9a, 1.06, 33, 45, 110.0),
    mob!("Раскоряка", 5, 4, 4, 0x9fc983, 1.16, 31, 45, 118.0),
    mob!("Сторож обвода", 6, 0, 5, 0xf08d8d, 1.30, 32, 41, 97.0),
    mob!("Угловик", 6, 1, 4, 0xde7b88, 1.36, 28, 43, 92.0),
    mob!("Малый обвод", 6, 2, 6, 0xb96d78, 1.08, 36, 52, 101.0),
    mob!("Дублировщик", 6, 3, 5, 0xf2a4ad, 1.22, 35, 49, 104.0),
    mob!("Три борта", 6, 4, 6, 0xcd7188, 1.20, 32, 47, 99.0),
    mob!("Стволец", 7, 0, 5, 0xe5cc80, 0.48, 43, 50, 158.0),
    mob!("Беглый котёл", 7, 1, 5, 0xd1ae68, 0.63, 38, 54, 144.0),
    mob!("Угольная печь", 7, 2, 8, 0xb9975a, 0.42, 50, 62, 151.0),
    mob!("Медный гром", 7, 3, 7, 0xeed98b, 0.45, 46, 61, 163.0),
    mob!("Горошница", 7, 4, 6, 0xdbbc70, 0.46, 43, 55, 157.0),
    mob!("Петельник", 8, 0, 4, 0x83aee4, 1.33, 26, 37, 109.0),
    mob!("Змейка", 8, 1, 4, 0x6e9ad5, 1.43, 24, 39, 100.0),
    mob!("Маятниковый", 8, 2, 6, 0x6686bc, 1.16, 34, 49, 112.0),
    mob!("Нитевод", 8, 3, 5, 0xa7c8f0, 1.27, 30, 46, 111.0),
    mob!("Челнок", 8, 4, 5, 0x6690cf, 1.28, 30, 43, 101.0),
    mob!("Тихий уголь", 9, 0, 5, 0xd2a1bc, 1.41, 33, 53, 68.0),
    mob!("Меловой прыг", 9, 1, 4, 0xbc8eaa, 1.55, 28, 49, 66.0),
    mob!("Спящий домкрат", 9, 2, 7, 0xa47795, 1.23, 38, 57, 73.0),
    mob!("Сдвоенный люк", 9, 3, 6, 0xe2afca, 1.36, 35, 59, 76.0),
    mob!("Трещинник", 9, 4, 6, 0xc77fae, 1.35, 33, 52, 71.0),
];

pub fn mob(kind: u8) -> Option<&'static MobSpec> {
    MOBS.get(usize::from(kind.checked_sub(FIRST_MOB)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn fifty_distinct_combat_signatures_and_names() {
        let combat: BTreeSet<_> = MOBS.iter().map(|m| (m.brain, m.trick)).collect();
        let names: BTreeSet<_> = MOBS.iter().map(|m| m.name).collect();
        assert_eq!(combat.len(), 50);
        assert_eq!(names.len(), 50);
        for (i, spec) in MOBS.iter().enumerate() {
            assert_eq!(spec.brain as usize, i / TRICKS.len());
            assert_eq!(spec.trick as usize, i % TRICKS.len());
            assert!((3..=8).contains(&spec.hp));
            assert!((0.3..=1.6).contains(&spec.speed));
            assert!((22..=50).contains(&spec.windup));
            assert!((34..=62).contains(&spec.recovery));
            assert!((30.0..=170.0).contains(&spec.range));
            assert!(spec.hue <= 0xffffff);
        }
    }

    #[test]
    fn catalog_ids_do_not_capture_legacy_or_boss_ids() {
        for kind in 0..=u8::MAX {
            assert_eq!(mob(kind).is_some(), (FIRST_MOB..=LAST_MOB).contains(&kind));
        }
    }
}
