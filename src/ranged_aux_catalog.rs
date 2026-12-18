// SPDX-License-Identifier: GPL-3.0-only
//! An append-only authored catalog block, numbered by relative offset. Append
//! after the main waves, not between existing records.
use crate::gun_catalog::{GunSpec, Motion, Ray};
pub const COUNT: usize = 54;
const BAND: usize = 8;
/// Real catalog markers allow another wave between the two auxiliary bands.
/// Therefore existing IDs never change when this second band ships later.
pub const FIRST: usize = first_of(0);
pub const FIRST_NEXT: usize = first_of(1);
pub const FIRST_THIRD: usize = first_of(2);
pub const FIRST_FOURTH: usize = first_of(3);
pub const FIRST_FIFTH: usize = first_of(4);
pub const FIRST_SIXTH: usize = first_of(5);
pub const FIRST_SEVENTH: usize = first_of(6);
const fn first_of(band: usize) -> usize {
    let mut i = 0;
    loop {
        assert!(
            i < crate::gun_catalog::GUNS.len(),
            "auxiliary registration missing"
        );
        if let Some(ray) = crate::gun_catalog::GUNS[i].pattern.first() {
            if (band == 1 && matches!(ray.motion, Motion::AuxBrickStitch))
                || (band == 0 && matches!(ray.motion, Motion::AuxTwoCount))
                || (band == 2 && matches!(ray.motion, Motion::AuxSlotLatch))
                || (band == 3 && matches!(ray.motion, Motion::AuxSoloYoke))
                || (band == 4 && matches!(ray.motion, Motion::AuxElliptic))
                || (band == 6 && matches!(ray.motion, Motion::AuxEngineCock))
                || (band == 5 && matches!(ray.motion, Motion::AuxOpenSpiral))
            {
                return i;
            }
        }
        i += 1;
    }
}
pub fn relative(id: usize) -> Option<usize> {
    [
        FIRST,
        FIRST_NEXT,
        FIRST_THIRD,
        FIRST_FOURTH,
        FIRST_FIFTH,
        FIRST_SIXTH,
        FIRST_SEVENTH,
    ]
    .into_iter()
    .enumerate()
    .find_map(|(i, b)| {
        id.checked_sub(b)
            .filter(|&n| n < BAND)
            .map(|n| n + i * BAND)
            .filter(|&n| n < COUNT)
    })
}
pub const fn id(n: usize) -> Option<usize> {
    if n < COUNT {
        Some(
            [
                FIRST,
                FIRST_NEXT,
                FIRST_THIRD,
                FIRST_FOURTH,
                FIRST_FIFTH,
                FIRST_SIXTH,
                FIRST_SEVENTH,
            ][n / BAND]
                + n % BAND,
        )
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
        AuxSlotLatch | AuxSlotZero | AuxSlotOne | AuxQueuedShift | AuxQueueMoved
        | AuxRelayPickup | AuxPickupPark | AuxPickupOut => 8,
        AuxOrbitSwap | AuxSwapped | AuxBorrowSpare | AuxBorrowed | AuxReceiptPath
        | AuxReceiptOut => 16,
        AuxTapSplit | AuxSplitOut => 1,
        AuxManualNock | AuxManualArmed => 32,
        AuxSoloYoke | AuxSoloBranch | AuxShuttleLeft | AuxShuttleRight => 1,
        AuxDonorCoil | AuxDonorLeft | AuxDonorRight | AuxBladeBend | AuxBladeAfter
        | AuxFadingGuide | AuxGuideFollow => 2,
        AuxGearTempo | AuxTempoZero | AuxTempoOne | AuxTempoDone | AuxQuietCoil
        | AuxMuzzleTether | AuxMuzzleOut => 8,
        AuxElliptic | AuxBodyBank | AuxBodyBankSpent => 2,
        AuxPulseRow | AuxAccelerant | AuxSenseNail | AuxSensorWait => 8,
        AuxExpanding | AuxBodySkip => 32,
        AuxQuarterWing | AuxWingDone => 1,
        AuxOpenSpiral | AuxWaveNorth | AuxWaveSouth | AuxCubicPath | AuxFlankArc | AuxFlankWrap
        | AuxFlankBite | AuxShearTips => 2,
        AuxImpactRecoil | AuxCounterAim => 8,
        AuxFinitePierce | AuxFiniteSpent => 32,
        AuxEngineCock => 8,
        AuxEngineDrop | AuxEnginePull | AuxEngineSide => 2,
        AuxEngineReturn | AuxEngineBackRay => 1,
        AuxEngineTrace | AuxEngineTraceAlt | AuxEnginePin | AuxEnginePinAlt | AuxEngineGuide => 16,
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
    gun!(
        "МУФТА СЛОТА",
        "Смена руки ставит её заряд на паузу. Возврат в ту же руку продолжает полёт.",
        16,
        0,
        33,
        AuxSlotLatch,
        1.00
    ),
    gun!(
        "ПЕРЕКРЁСТНАЯ ОСЬ",
        "Две свои пули разных моделей меняются курсами на пересечении.",
        19,
        1,
        33,
        AuxOrbitSwap,
        0.99
    ),
    gun!(
        "РЕЗЕРВНЫЙ КАЛИБР",
        "Первый запасной ствол меняет дугу или пробой. Запаска не тратится.",
        22,
        0,
        33,
        AuxBorrowSpare,
        0.97
    ),
    gun!(
        "РАЗЪЁМ ДВОЙНОГО ТАПА",
        "Отпусти и нажми огонь ещё раз: 8 сил за две слабые ветви одной летящей пули.",
        25,
        1,
        39,
        AuxTapSplit,
        0.99
    ),
    gun!(
        "РУЧНОЙ ВЗВОД",
        "Ручной прицел после выстрела взводит заряд. Без него пуля проходит врагов.",
        28,
        2,
        32,
        AuxManualNock,
        1.02
    ),
    GunSpec {
        name: "ПЕРЕХОДНАЯ ИГЛА",
        desc: "Реальный выстрел другой руки переносит место отложенной иглы без смены её срока.",
        unlock: 33,
        chassis: 0,
        cooldown: 9,
        pattern: &[
            Ray {
                angle: 0.,
                delay: 0,
                motion: Motion::Normal,
                speed: 1.,
            },
            Ray {
                angle: 0.,
                delay: 23,
                motion: Motion::AuxQueuedShift,
                speed: 0.94,
            },
        ],
    },
    gun!(
        "КАРМАННЫЙ ШТЫРЬ",
        "Штырь паркуется. Пройди через него, чтобы пустить по своему прицелу.",
        37,
        1,
        35,
        AuxRelayPickup,
        0.92
    ),
    gun!(
        "МУФТА КВИТАНЦИИ",
        "Новая успешная пара перенаправит один уже летящий заряд к видимой цели.",
        43,
        2,
        34,
        AuxReceiptPath,
        0.95
    ),
    gun!(
        "ОДИНОЧНАЯ ЦАПФА",
        "Свободная вторая рука даёт две слабые ветви вместо одного прямого заряда.",
        17,
        2,
        32,
        AuxSoloYoke,
        1.00
    ),
    gun!(
        "ДОНОРНАЯ КАТУШКА",
        "Первый спаянный донор задаёт сторону дуги. Без донора летит прямо.",
        20,
        0,
        31,
        AuxDonorCoil,
        0.99
    ),
    gun!(
        "КЛИНОВОЙ ОТВОД",
        "Действующий ближний взмах отклоняет один собственный заряд рядом.",
        24,
        1,
        38,
        AuxBladeBend,
        1.01
    ),
    gun!(
        "ТАКТ ВТОРОЙ РУКИ",
        "Настоящий выстрел другой руки однократно ускоряет прежний заряд.",
        27,
        0,
        28,
        AuxGearTempo,
        0.95
    ),
    gun!(
        "ХОДОВАЯ КАТУШКА",
        "Снаряд ускоряется в движении героя и медленнее летит на месте.",
        30,
        2,
        34,
        AuxQuietCoil,
        0.96
    ),
    gun!(
        "ЗАЖИМ У ДУЛА",
        "Удерживай заряд у дула. Отпусти, чтобы отправить его по новому прицелу.",
        34,
        0,
        37,
        AuxMuzzleTether,
        0.91
    ),
    GunSpec {
        name: "ДВА ЧЕЛНОКА",
        desc: "Две ветви одного залпа должны попасть по разным целям: вернут 7 сил.",
        unlock: 38,
        chassis: 1,
        cooldown: 36,
        pattern: &[
            Ray {
                angle: -0.25,
                delay: 0,
                motion: Motion::AuxShuttleLeft,
                speed: 1.00,
            },
            Ray {
                angle: 0.25,
                delay: 0,
                motion: Motion::AuxShuttleRight,
                speed: 1.00,
            },
        ],
    },
    gun!(
        "ЗАТУХАЮЩАЯ ЛИНЕЙКА",
        "Проба, исчезнувшая в воздухе, задаёт точку одному следующему заряду.",
        42,
        0,
        32,
        AuxFadingGuide,
        0.96
    ),
    gun!(
        "ЭЛЛИПС",
        "Рисует замкнутую петлю перед собой и гаснет у исходной точки.",
        12,
        0,
        48,
        AuxElliptic,
        1.00
    ),
    gun!(
        "РЯД ИМПУЛЬСОВ",
        "Три близких импульса по полосе полёта, без урона за укрытием.",
        16,
        1,
        39,
        AuxPulseRow,
        1.00
    ),
    gun!(
        "РАЗГОННИК",
        "Непрерывно разгоняется по прямой, не добавляя урона.",
        19,
        2,
        27,
        AuxAccelerant,
        0.94
    ),
    gun!(
        "КАПЛЯ ШИРИНЫ",
        "Сечение снаряда расширяется. Краем задевает с меньшим уроном.",
        23,
        2,
        31,
        AuxExpanding,
        0.98
    ),
    gun!(
        "ПЕРЕСКОК",
        "Середина полёта проходит сквозь врагов, но не сквозь стены.",
        27,
        2,
        33,
        AuxBodySkip,
        1.02
    ),
    gun!(
        "БОКОВОЙ ЛУЧ",
        "На одиннадцатом кадре выпускает один боковой луч под прямым углом.",
        31,
        1,
        35,
        AuxQuarterWing,
        0.96
    ),
    gun!(
        "КОСОЙ ОТСКОК",
        "Попадание по касательной даёт один отскок от тела, а не стены.",
        35,
        0,
        36,
        AuxBodyBank,
        1.01
    ),
    gun!(
        "ЧУТКИЙ ШТИФТ",
        "Если не попал сразу, замирает и ждёт первого врага в открытом круге.",
        42,
        2,
        41,
        AuxSenseNail,
        0.94
    ),
    gun!(
        "РАСТУЩАЯ СПИРАЛЬ",
        "Раскрывается вокруг точки запуска и гаснет на внешнем витке.",
        14,
        0,
        37,
        AuxOpenSpiral,
        0.97
    ),
    GunSpec {
        name: "ДВЕ ВОЛНЫ",
        desc: "Две раздельные иглы синхронно изгибаются по сторонам прицела.",
        unlock: 17,
        chassis: 1,
        cooldown: 32,
        pattern: &[
            Ray {
                angle: 0.,
                delay: 0,
                motion: Motion::AuxWaveNorth,
                speed: 0.99,
            },
            Ray {
                angle: 0.,
                delay: 0,
                motion: Motion::AuxWaveSouth,
                speed: 0.99,
            },
        ],
    },
    gun!(
        "КРИВАЯ ПРАВИЛА",
        "Один раз загибается влево и вправо и возвращается к оси прицела.",
        21,
        0,
        30,
        AuxCubicPath,
        0.99
    ),
    gun!(
        "ВИТОК ЗА СПИНУ",
        "Огибает первую видимую обычную цель и бьёт с тыла. Стены остаются.",
        25,
        2,
        39,
        AuxFlankArc,
        0.95
    ),
    gun!(
        "УДАРНЫЙ ОТКАТ",
        "Попал по живой цели: герой безопасно отступает по линии выстрела.",
        29,
        2,
        35,
        AuxImpactRecoil,
        0.99
    ),
    gun!(
        "ОБРАТНЫЙ ТОРМОЗ",
        "Прицел в обратную сторону замедляет уже летящую пулю, не меняя курс.",
        33,
        0,
        32,
        AuxCounterAim,
        1.00
    ),
    gun!(
        "ВРАЩАЮЩИЕСЯ КРОМКИ",
        "Бьют две видимые вращающиеся кромки, а не пустая середина.",
        37,
        1,
        34,
        AuxShearTips,
        1.00
    ),
    gun!(
        "МЯГКИЙ ПРОБОЙ",
        "Проходит через одно тело. Второй удар получается медленнее и слабее.",
        42,
        2,
        34,
        AuxFinitePierce,
        0.96
    ),
    gun!(
        "ЗАВОДНАЯ РЕЙКА",
        "Заряжается коротким ходом назад, затем бьёт прямо по исходному прицелу.",
        7,
        0,
        28,
        AuxEngineCock,
        1.10
    ),
    gun!(
        "ОТВЕС",
        "Заряд всегда изгибает путь вниз по комнате, даже при стрельбе вверх.",
        11,
        0,
        26,
        AuxEngineDrop,
        1.02
    ),
    gun!(
        "МЕДНАЯ ТЯГА",
        "Попадание подтягивает живого обычного врага к точке выстрела. Стены удерживают.",
        17,
        2,
        33,
        AuxEnginePull,
        0.96
    ),
    gun!(
        "СЛЕДОМ",
        "После попадания из точки впереди летит короткая обратная искра. Первую цель не бьёт.",
        23,
        1,
        34,
        AuxEngineReturn,
        1.03
    ),
    gun!(
        "КОПИР",
        "Оставь штифт. Пройди через него новой пулей того же слота: она примет курс штифта.",
        30,
        0,
        30,
        AuxEngineTrace,
        0.96
    ),
    gun!(
        "БОКОВОЙ УПОР",
        "Выстрел смещает героя вправо от прицела; ход стоит 14 выносливости и не защищает.",
        37,
        2,
        34,
        AuxEngineSide,
        1.01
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
