// SPDX-License-Identifier: GPL-3.0-only
//! An append-only authored catalog block, numbered by relative offset. Append
//! after the main waves, not between existing records.
use crate::gun_catalog::{GunSpec, Motion, Ray};
pub const COUNT: usize = 8;
pub const FIRST: usize = {
    let mut i = 0;
    // The physical catalog is authoritative. Finding our unique positional
    // marker keeps this block stable if another append-only block follows it.
    loop {
        assert!(i < crate::gun_catalog::GUNS.len(), "auxiliary registration missing");
        let g = &crate::gun_catalog::GUNS[i];
        if let Some(ray) = g.pattern.first() {
            if matches!(ray.motion, Motion::AuxTwoCount) {
                break i;
            }
        }
        i += 1;
    }
};
pub fn relative(id: usize) -> Option<usize> {
    id.checked_sub(FIRST).filter(|&n| n < COUNT)
}
pub const fn id(n: usize) -> Option<usize> {
    if n < COUNT { Some(FIRST + n) } else { None }
}
pub const fn browser_tag(m: Motion) -> Option<u8> {
    use Motion::*;
    Some(match m {
        AuxTwoCount | AuxLastEcho => 32,
        AuxExposeSiphon | AuxCrossedRails | AuxChargedRail | AuxEdgeBrush => 16,
        AuxShiftSeats => 2,
        AuxStillBore | AuxFalseReload | AuxWaitLatched | AuxWaitReleased => 8,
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
