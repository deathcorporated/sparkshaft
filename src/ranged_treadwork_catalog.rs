// SPDX-License-Identifier: GPL-3.0-only
use crate::gun_catalog::{GunSpec, Motion, Motion::*, Ray};
pub const COUNT: usize = 6;
macro_rules! model {
    ($name:literal,$desc:literal,$unlock:literal,$chassis:literal,$cooldown:literal,$motion:expr,$speed:literal) => {
        GunSpec {
            name: $name,
            desc: $desc,
            unlock: $unlock,
            chassis: $chassis,
            cooldown: $cooldown,
            pattern: &[Ray {
                angle: 0.,
                delay: 0,
                motion: $motion,
                speed: $speed,
            }],
        }
    };
}
pub const CATALOG: [GunSpec; COUNT] = [
    model!(
        "ПОПЕРЕЧНЫЕ САЛАЗКИ",
        "Первые шаги поперёк прицела смещают летящую каретку. Далее она сама идёт параллельно исходной линии.",
        5,
        0,
        25,
        TreadSled,
        0.98
    ),
    model!(
        "ОПОРНАЯ НОГА",
        "Замри на шесть тактов, затем отступи: шпонка резко ускорится. Другое движение отпустит её без разгона.",
        9,
        2,
        27,
        TreadTripod,
        1.01
    ),
    model!(
        "ОБГОННАЯ МУФТА",
        "Иди вслед за зарядом в той же полосе, чтобы поддерживать его скорость. При остановке или сходе с полосы ускорение пропадает.",
        14,
        1,
        23,
        TreadChase,
        1.02
    ),
    model!(
        "ЛОЖНЫЙ ШАГ",
        "Шагни боком и в обратную сторону: уже выпущенный дротик довернётся на второй шаг.",
        19,
        0,
        28,
        TreadFeint,
        0.90
    ),
    model!(
        "ПЕРЕХОДНАЯ СКОБА",
        "Перейди линию выстрела с одной стороны на другую: при попадании зажмёт малую цель, если та ещё не атаковала.",
        25,
        2,
        29,
        TreadCrossbar,
        0.97
    ),
    model!(
        "ВЫДЕРЖКА",
        "После короткой стойки сделай шаг назад. Попадание по уже восстанавливающемуся малому врагу один раз вернёт 6 выносливости.",
        33,
        1,
        31,
        TreadRepose,
        0.94
    ),
];
pub(super) const fn first(c: &[GunSpec]) -> usize {
    let mut i = 0;
    while i < c.len() {
        if !c[i].pattern.is_empty() && matches!(c[i].pattern[0].motion, Motion::TreadSled) {
            return i;
        }
        i += 1;
    }
    panic!("Treadwork header missing")
}
