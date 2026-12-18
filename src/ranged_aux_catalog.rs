// SPDX-License-Identifier: GPL-3.0-only
//! An append-only authored catalog block, numbered by relative offset. Append
//! after the main waves, not between existing records.
use crate::gun_catalog::{GunSpec, Motion, Ray};
pub const COUNT: usize = 16;
const BAND: usize = 8;
/// Real catalog markers allow another wave between the two auxiliary bands.
/// Therefore existing IDs never change when this second band ships later.
pub const FIRST: usize = first_of(false);
pub const FIRST_NEXT: usize = first_of(true);
const fn first_of(second: bool) -> usize {
    let mut i = 0;
    loop {
        assert!(
            i < crate::gun_catalog::GUNS.len(),
            "auxiliary registration missing"
        );
        if let Some(ray) = crate::gun_catalog::GUNS[i].pattern.first() {
            if (second && matches!(ray.motion, Motion::AuxBrickStitch))
                || (!second && matches!(ray.motion, Motion::AuxTwoCount))
            {
                return i;
            }
        }
        i += 1;
    }
}
pub fn relative(id: usize) -> Option<usize> {
    if let Some(n) = id.checked_sub(FIRST).filter(|&n| n < BAND) {
        return Some(n);
    }
    id.checked_sub(FIRST_NEXT)
        .filter(|&n| n < BAND)
        .map(|n| n + BAND)
}
pub const fn id(n: usize) -> Option<usize> {
    if n < BAND {
        Some(FIRST + n)
    } else if n < COUNT {
        Some(FIRST_NEXT + n - BAND)
    } else {
        None
    }
}
pub const fn browser_tag(m: Motion) -> Option<u8> {
    use Motion::*;
    Some(match m {
        AuxTwoCount | AuxLastEcho => 32,
        AuxExposeSiphon | AuxCrossedRails | AuxChargedRail | AuxEdgeBrush => 16,
        AuxShiftSeats => 2,
        AuxStillBore | AuxFalseReload | AuxWaitLatched | AuxWaitReleased => 8,
        AuxBrickStitch | AuxBrickPinned | AuxBrickSkim | AuxRubbleBrake | AuxThinGlass
        | AuxThinSpent => 4,
        AuxShortBelt | AuxQuietStamp | AuxCrown | AuxCrownSpent | AuxSpentCapsule => 16,
        AuxTwinLead | AuxTwinCatch | AuxTwinned => 8,
        _ => return None,
    })
}
macro_rules! gun {
    ($name:literal,$desc:literal,$depth:literal,$frame:literal,$cd:literal,$motion:ident,$speed:literal) => {
        GunSpec {
            name: $name,
            desc: $desc,
            unlock: $depth,
            chassis: $frame,
            cooldown: $cd,
            pattern: &[Ray {
                angle: 0.,
                delay: 0,
                motion: Motion::$motion,
                speed: $speed,
            }],
        }
    };
}
pub const AUX: [GunSpec; COUNT] = [
    gun!(
        "ДВА СЧЁТА",
        "Метка первому врагу; усиленный удар только по второму на той же линии.",
        16,
        0,
        28,
        AuxTwoCount,
        1.04
    ),
    gun!(
        "МЕРА ПРОСВЕТА",
        "Тратит открытую чарами защиту ради одного сильного попадания.",
        19,
        2,
        34,
        AuxExposeSiphon,
        0.98
    ),
    gun!(
        "КАСАТЕЛЬНАЯ",
        "Близкий чистый промах замедляет одну цель. Пуля летит дальше.",
        22,
        1,
        31,
        AuxEdgeBrush,
        1.01
    ),
    gun!(
        "ПЕРЕМЕНА МЕСТ",
        "Меняет местами двух обычных врагов, если обе позиции открыты.",
        26,
        0,
        36,
        AuxShiftSeats,
        0.90
    ),
    gun!(
        "ДАЛЬНИЙ ПОМОЛ",
        "После 24 кадров открытого полёта усиливает первый удар.",
        29,
        2,
        38,
        AuxStillBore,
        1.01
    ),
    gun!(
        "ОЖИДАНИЕ ЗАЛПА",
        "Замирает перед готовым замахом до его окончания, затем бьёт.",
        33,
        0,
        34,
        AuxFalseReload,
        0.95
    ),
    gun!(
        "ПЕРЕПЛЁТ",
        "Пересекай другую свою пулю под углом: та получает +1 урона.",
        37,
        1,
        37,
        AuxCrossedRails,
        1.04
    ),
    gun!(
        "ПОСЛЕДНИЙ ОТЗВУК",
        "Добивание даёт один короткий обратный осколок.",
        42,
        2,
        33,
        AuxLastEcho,
        0.94
    ),
    gun!(
        "КИРПИЧНАЯ НИТЬ",
        "Повторный выстрел в шов на той же плите идёт вдоль её края.",
        16,
        0,
        24,
        AuxBrickStitch,
        1.01
    ),
    gun!(
        "КОРОТКИЙ РЕМЕНЬ",
        "Попадание укорачивает рывок обычного врага до двух кадров.",
        19,
        1,
        29,
        AuxShortBelt,
        1.01
    ),
    gun!(
        "ОТБОЙНИК ОБВАЛА",
        "Укорачивает уже начавшийся обвал. Не убирает предупреждение.",
        22,
        2,
        31,
        AuxRubbleBrake,
        0.98
    ),
    gun!(
        "ТИХОЕ КЛЕЙМО",
        "Метка вместо урона, если враг долго восстанавливается.",
        26,
        0,
        29,
        AuxQuietStamp,
        1.00
    ),
    gun!(
        "ТОНКОЕ СТЕКЛО",
        "Проходит одну тонкую стену и теряет часть скорости.",
        30,
        2,
        32,
        AuxThinGlass,
        0.98
    ),
    GunSpec {
        name: "ДВОЙНОЙ ПОДХВАТ",
        desc: "Быстрая вторая игла догоняет первую и собирает один усиленный заряд.",
        unlock: 34,
        chassis: 1,
        cooldown: 37,
        pattern: &[
            Ray {
                angle: 0.,
                delay: 0,
                motion: Motion::AuxTwinLead,
                speed: 0.72,
            },
            Ray {
                angle: 0.,
                delay: 6,
                motion: Motion::AuxTwinCatch,
                speed: 1.27,
            },
        ],
    },
    gun!(
        "КОРОНА ОТДАЧИ",
        "После потери ХП один уже выпущенный заряд отворачивает от тебя.",
        38,
        0,
        29,
        AuxCrown,
        0.93
    ),
    gun!(
        "ФИТИЛЬНАЯ КОРОБКА",
        "Отработанный бак перенаправляет один осколок под прямым углом.",
        42,
        2,
        34,
        AuxSpentCapsule,
        0.97
    ),
];
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn relative_art_and_stable_uint16_catalog_resolve_the_same_block() {
        for n in 0..COUNT {
            let key = id(n).unwrap();
            assert_eq!(relative(key), Some(n));
            assert_eq!(crate::gun_catalog::GUNS[key].name, AUX[n].name);
            assert_eq!(
                crate::gun_catalog::parse_id(&key.to_string(), crate::gun_catalog::GUNS.len()),
                Some(key as u16)
            );
        }
        assert_eq!(relative(FIRST - 1), None);
        assert_eq!(relative(usize::MAX), None);
        assert_eq!(id(COUNT), None);
    }
}
