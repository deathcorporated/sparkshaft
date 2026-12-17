// SPDX-License-Identifier: GPL-3.0-only
//! Cumulative circuits. Index = family * RANKS + rank - 1.
//!
//! Every reward permanently adds a chip to this expedition. A chip never
//! disables a mechanic from another family or makes a previous choice obsolete.
//! Only the next rank of a family is ever offered; floor gates prevent an early
//! streak from exhausting the progression. New families enter the pool later
//! than the opening chips, even for an expedition that takes one every room.

pub const FAMILY_COUNT: usize = 10;
pub const RANKS: usize = 6;
pub const CHIP_COUNT: usize = FAMILY_COUNT * RANKS;
const FIRST_ROOM: [usize; FAMILY_COUNT] = [1, 1, 1, 2, 2, 3, 7, 10, 14, 20];
const RANK_ROOM: [usize; RANKS] = [1, 5, 11, 19, 28, 38];
const FAMILY_SPACING: [usize; RANKS] = [0, 3, 6, 10, 14, 18];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Effect {
    Bounce,
    Pierce,
    Split,
    Chain,
    Pulse,
    Echo,
    Mark,
    Shard,
    Overload,
    Phase,
}

impl Effect {
    pub const ALL: [Self; FAMILY_COUNT] = [
        Self::Bounce,
        Self::Pierce,
        Self::Split,
        Self::Chain,
        Self::Pulse,
        Self::Echo,
        Self::Mark,
        Self::Shard,
        Self::Overload,
        Self::Phase,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Bounce => "Рикошет",
            Self::Pierce => "Пробой",
            Self::Split => "Развилка",
            Self::Chain => "Дуга",
            Self::Pulse => "Импульс",
            Self::Echo => "Эхо",
            Self::Mark => "Метка",
            Self::Shard => "Осколки",
            Self::Overload => "Перегрев",
            Self::Phase => "Фаза",
        }
    }

    /// Complementary mechanics to surface next to an invested family.
    /// Job of the offer generator only: does not grant hidden combat bonuses.
    const fn complements(self) -> [Self; 2] {
        use Effect::*;
        match self {
            Bounce => [Pulse, Split],
            Pierce => [Mark, Chain],
            Split => [Bounce, Shard],
            Chain => [Mark, Pierce],
            Pulse => [Bounce, Phase],
            Echo => [Split, Pierce],
            Mark => [Chain, Overload],
            Shard => [Overload, Split],
            Overload => [Mark, Shard],
            Phase => [Pulse, Echo],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chip {
    pub name: &'static str,
    pub desc: &'static str,
    pub tier: usize,
    pub effect: Effect,
}

macro_rules! family {
    ($fx:ident; $( $tier:literal => $name:literal : $desc:literal ),+ $(,)?) => {
        [$(Chip { name: $name, desc: $desc, tier: $tier, effect: Effect::$fx }),+]
    };
}

const FAMILIES: [[Chip; RANKS]; FAMILY_COUNT] = [
    family!(Bounce;
        1 => "Зеркало": "Отскок от стены",
        2 => "Второй угол": "Два отскока",
        3 => "Тройной угол": "Три отскока",
        4 => "Зеркальный зал": "Четыре отскока",
        5 => "Петля шахты": "Пять отскоков",
        6 => "Лабиринт": "Шесть отскоков",
    ),
    family!(Pierce;
        1 => "Игла": "Прошивает цель",
        2 => "Двойное шило": "Пробивает две цели",
        3 => "Сквозняк": "Пробивает три цели",
        4 => "Тоннель": "Пробивает четыре цели",
        5 => "Проходчик": "Пробивает пять целей",
        6 => "Разлом": "Пробивает шесть целей",
    ),
    family!(Split;
        1 => "Отросток": "Две ветки при ударе",
        2 => "Клешня": "Три ветки при ударе",
        3 => "Трезубец": "Четыре ветки",
        4 => "Крона": "Пять веток",
        5 => "Веер искр": "Шесть веток",
        6 => "Вспышка": "Семь веток",
    ),
    family!(Chain;
        1 => "Перемычка": "Дуга к соседу",
        2 => "Двойная дуга": "Дуга к двум соседям",
        3 => "Гроздь": "Дуга к трём соседям",
        4 => "Шина": "Дуга к четырём соседям",
        5 => "Грозовое поле": "Дуга к пяти соседям",
        6 => "Громовая сеть": "Дуга к шести соседям",
    ),
    family!(Pulse;
        1 => "Волна": "Кольцо на рывке",
        2 => "Кольцевик": "Кольцо шире",
        3 => "Камертон": "Кольцо шире",
        4 => "Рябь": "Кольцо шире",
        5 => "Сейсмограф": "Кольцо шире",
        6 => "Толчок пласта": "Кольцо шире",
    ),
    family!(Echo;
        1 => "Повтор": "Эхо: каждый 6-й залп",
        2 => "Дубль": "Эхо: каждый 5-й залп",
        3 => "Резонатор": "Эхо: каждый 4-й залп",
        4 => "Дуэт": "Эхо: каждый 3-й залп",
        5 => "Подголосок": "Эхо: каждый 2-й залп",
        6 => "Хор": "Эхо каждого выстрела",
    ),
    family!(Mark;
        1 => "Насечка": "Метка при попадании",
        2 => "Мел": "Метка держится дольше",
        3 => "Клеймо": "Метка держится дольше",
        4 => "Гравёр": "Метка держится дольше",
        5 => "Печать": "Метка держится дольше",
        6 => "Медное тавро": "Метка держится дольше",
    ),
    family!(Shard;
        1 => "Скол": "Три осколка при добивании",
        2 => "Щепа": "Четыре осколка",
        3 => "Грань": "Пять осколков",
        4 => "Кварц": "Шесть осколков",
        5 => "Гранёный лёд": "Семь осколков",
        6 => "Каменный град": "Восемь осколков",
    ),
    family!(Overload;
        1 => "Перегрев": "Серия заряжает взрыв",
        2 => "Топка": "Взрыв шире и чаще",
        3 => "Плавильня": "Взрыв шире и чаще",
        4 => "Котёл": "Взрыв шире и чаще",
        5 => "Красный тигель": "Взрыв шире и чаще",
        6 => "Жар ядра": "Взрыв шире и чаще",
    ),
    family!(Phase;
        1 => "Фазовый шаг": "Неуязвимость дольше",
        2 => "Двойная кромка": "Неуязвимость дольше",
        3 => "Призрак": "Неуязвимость дольше",
        4 => "Пустой ход": "Неуязвимость дольше",
        5 => "Линия тени": "Неуязвимость дольше",
        6 => "Скользящий свет": "Неуязвимость дольше",
    ),
];

pub const CHIPS: [Chip; CHIP_COUNT] = {
    let mut result = [FAMILIES[0][0]; CHIP_COUNT];
    let mut index = 0;
    while index < CHIP_COUNT {
        result[index] = FAMILIES[index / RANKS][index % RANKS];
        index += 1;
    }
    result
};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    pub bounce: u8,
    pub pierce: u8,
    pub split: bool,
    pub chain: bool,
    pub pulse: bool,
    pub echo: bool,
    pub mark: bool,
    pub shard: bool,
    pub overload: bool,
    pub phase: bool,
    pub levels: [u8; FAMILY_COUNT],
}

impl Stats {
    pub fn level(self, effect: Effect) -> u8 {
        self.levels[effect as usize]
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Build {
    pub owned: [bool; CHIP_COUNT],
    last_reward: usize,
}

impl Default for Build {
    fn default() -> Self {
        Self {
            owned: [false; CHIP_COUNT],
            last_reward: 0,
        }
    }
}

impl Build {
    pub fn stats(&self) -> Stats {
        let levels: [u8; FAMILY_COUNT] = std::array::from_fn(|family| {
            let at = family * RANKS;
            self.owned[at..at + RANKS]
                .iter()
                .take_while(|&&owns| owns)
                .count() as u8
        });
        let unlocked = |fx: Effect| levels[fx as usize] > 0;
        Stats {
            bounce: levels[Effect::Bounce as usize],
            pierce: levels[Effect::Pierce as usize],
            split: unlocked(Effect::Split),
            chain: unlocked(Effect::Chain),
            pulse: unlocked(Effect::Pulse),
            echo: unlocked(Effect::Echo),
            mark: unlocked(Effect::Mark),
            shard: unlocked(Effect::Shard),
            overload: unlocked(Effect::Overload),
            phase: unlocked(Effect::Phase),
            levels,
        }
    }

    pub fn owned_count(&self) -> usize {
        self.owned.iter().filter(|&&owned| owned).count()
    }

    /// The actual additional interaction this offered chip can combine with
    /// the current circuit. An already-equipped modifier is never removed.
    pub fn synergy_hint(&self, chip: usize) -> Option<&'static str> {
        use Effect::*;
        let effect = CHIPS.get(chip)?.effect;
        let stats = self.stats();
        let has = |other: Effect| other == effect || stats.level(other) > 0;
        if matches!(effect, Bounce | Mark | Overload) && has(Bounce) && has(Mark) && has(Overload) {
            Some("Рикошет взрывает метку")
        } else if matches!(effect, Pulse | Bounce) && has(Pulse) && has(Bounce) {
            Some("Отскок создаёт кольцо")
        } else if matches!(effect, Chain | Mark) && has(Chain) && has(Mark) {
            Some("Дуга находит метки")
        } else if matches!(effect, Pierce | Mark) && has(Pierce) && has(Mark) {
            Some("Метки на всей линии")
        } else if matches!(effect, Bounce | Split) && has(Bounce) && has(Split) {
            Some("Ветки тоже рикошетят")
        } else if matches!(effect, Bounce | Shard) && has(Bounce) && has(Shard) {
            Some("Осколки рикошетят")
        } else if matches!(effect, Phase | Pulse) && has(Phase) && has(Pulse) {
            Some("Кольцо прикрывает рывок")
        } else {
            None
        }
    }

    pub fn unlock_room(chip: usize) -> Option<usize> {
        (chip < CHIP_COUNT).then(|| {
            let family = chip / RANKS;
            let rank = chip % RANKS;
            RANK_ROOM[rank].max(FIRST_ROOM[family] + FAMILY_SPACING[rank])
        })
    }

    fn legal(&self, chip: usize, cleared: usize) -> bool {
        cleared > self.last_reward
            && Self::unlock_room(chip).is_some_and(|gate| cleared >= gate)
            && !self.owned[chip]
            && (chip % RANKS == 0 || self.owned[chip - 1])
    }

    /// Purchases at most one chip per cleared room. Route selection influences
    /// what is shown, never whether an acquired effect remains equipped.
    pub fn take(&mut self, chip: usize, cleared: usize) -> bool {
        if !self.legal(chip, cleared) {
            return false;
        }
        self.owned[chip] = true;
        self.last_reward = cleared;
        true
    }

    /// Three deterministic, distinct choices: deepen a legal family, bridge
    /// into a complementary family, and a route-colored rotating experiment.
    pub fn offers(&self, cleared: usize, route: u8) -> [Option<usize>; 3] {
        let stats = self.stats();
        let levels = stats.levels;
        let mut candidates: [Option<usize>; FAMILY_COUNT] = std::array::from_fn(|f| {
            let rank = levels[f] as usize;
            let index = f * RANKS + rank;
            (rank < RANKS && self.legal(index, cleared)).then_some(index)
        });
        let mut result = [None; 3];
        for (slot, item) in result.iter_mut().enumerate() {
            let chosen = candidates.iter().flatten().copied().max_by_key(|&index| {
                let fx = CHIPS[index].effect;
                let f = fx as usize;
                let rank = levels[f] as i32;
                let complement = fx
                    .complements()
                    .into_iter()
                    .map(|pair| stats.level(pair))
                    .max()
                    .unwrap_or(0) as i32;
                // Soft preferences only: even committed builds are offered
                // a different line when their chosen branch reaches a gate.
                let route_bonus = match route % 3 {
                    1 if matches!(fx, Effect::Pierce | Effect::Chain | Effect::Overload) => 4,
                    2 if matches!(fx, Effect::Split | Effect::Echo | Effect::Shard) => 4,
                    _ => 0,
                };
                let phase = cleared.wrapping_mul(3).wrapping_add(route as usize);
                let rotation = (f.wrapping_add(phase) % FAMILY_COUNT) as i32;
                let introduction = if rank == 0 && Self::unlock_room(index) == Some(cleared) {
                    40
                } else {
                    0
                };
                match slot {
                    0 => rank * 22 + complement * 2 + rotation,
                    1 => complement * 18 + if rank == 0 { 10 } else { 0 } + rotation,
                    _ => introduction + route_bonus * 3 + rotation * 2 - rank.min(3),
                }
            });
            if let Some(index) = chosen {
                candidates[index / RANKS] = None;
                *item = Some(index);
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn index(effect: Effect, rank: usize) -> usize {
        (effect as usize) * RANKS + rank - 1
    }

    #[test]
    fn rejects_repeat_purchase_skipped_rank_and_future_chip() {
        let mut build = Build::default();
        assert_eq!(build.offers(0, 0), [None; 3]);
        assert!(!build.take(usize::MAX, 1));
        assert!(!build.take(index(Effect::Phase, 1), 1));
        assert!(!build.take(index(Effect::Bounce, 2), 5));
        assert!(build.take(index(Effect::Bounce, 1), 1));
        assert!(!build.take(index(Effect::Split, 1), 1));
        assert!(!build.take(index(Effect::Bounce, 1), 2));
        assert!(!build.take(index(Effect::Bounce, 2), 4));
        assert!(build.take(index(Effect::Bounce, 2), 5));
        assert_eq!(build.stats().bounce, 2);
    }

    #[test]
    fn owned_mechanics_accumulate_in_either_order() {
        let a = index(Effect::Bounce, 1);
        let b = index(Effect::Pulse, 1);
        let mut first = Build::default();
        assert_eq!(first.synergy_hint(b), None);
        assert!(first.take(a, 2));
        assert_eq!(first.synergy_hint(b), Some("Отскок создаёт кольцо"));
        assert!(first.take(b, 3));
        let mut second = Build::default();
        assert!(second.take(b, 2));
        assert!(second.take(a, 3));
        assert_eq!(first.stats(), second.stats());
        assert_eq!(first.stats().bounce, 1);
        assert!(first.stats().pulse);
        assert!(first.take(index(Effect::Bounce, 2), 5));
        assert_eq!(first.stats().bounce, 2);
        assert!(first.stats().pulse);
    }

    #[test]
    fn gates_prove_three_choices_through_room_48_for_any_legal_history() {
        for room in 1..=48 {
            let mut caps = Effect::ALL.map(|fx| {
                (1..=RANKS)
                    .take_while(|&rank| Build::unlock_room(index(fx, rank)).unwrap() <= room)
                    .count()
            });
            caps.sort_unstable_by(|a, b| b.cmp(a));
            let capacity: usize = caps.iter().sum();
            // The most a run can have consumed before this reward is room-1.
            // If all remaining gated ranks fit in >2 families even under the
            // worst distribution, each of at least three has a legal frontier.
            assert!(
                capacity - (room - 1) > caps[0] + caps[1],
                "{room}: {caps:?}"
            );
        }
    }

    #[test]
    fn early_and_late_drafts_support_multiple_builds_and_never_repeat() {
        let seeds = [11u32, 63, 117, 433, 1216, 7342, 16332, 389_694];
        for seed in seeds {
            let mut roll = seed;
            let mut build = Build::default();
            for room in 1..=48 {
                roll = roll.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let first = build.offers(room, (roll % 3) as u8);
                assert!(first.iter().all(Option::is_some));
                assert_ne!(first[0], first[1]);
                assert_ne!(first[1], first[2]);
                assert_ne!(first[0], first[2]);
                for effect in [Effect::Mark, Effect::Shard, Effect::Overload, Effect::Phase] {
                    let debut = index(effect, 1);
                    if Build::unlock_room(debut) == Some(room) {
                        assert!(
                            first.contains(&Some(debut)),
                            "missing {effect:?} debut at {room}"
                        );
                    }
                }
                let previous = build.stats().levels;
                let chosen = first[((roll >> 12) % 3) as usize].unwrap();
                assert!(!build.owned[chosen]);
                assert!(build.take(chosen, room));
                let now = build.stats().levels;
                assert_eq!(
                    now.iter().map(|&x| x as usize).sum::<usize>(),
                    build.owned_count()
                );
                for f in 0..FAMILY_COUNT {
                    assert!(now[f] >= previous[f]);
                }
            }
            assert_eq!(build.owned_count(), 48);
        }
    }
}
