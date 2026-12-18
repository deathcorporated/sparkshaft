// SPDX-License-Identifier: GPL-3.0-only
//! A cohesive catalogue append; does not alter prior IDs.
use crate::gun_catalog::{GunSpec, Motion, Motion::*, Ray};
const fn ray(angle: f32, delay: u8, motion: Motion, speed: f32) -> Ray {
    Ray {
        angle,
        delay,
        motion,
        speed,
    }
}

macro_rules! gun {
    ($name:literal,$desc:literal,$unlock:literal,$chassis:literal,$cooldown:literal; $($ray:expr),+ $(,)?) => {
        GunSpec {name:$name,desc:$desc,unlock:$unlock,chassis:$chassis,cooldown:$cooldown,pattern:&[$($ray),+]}
    };
}

pub const COUNT: usize = 8;
pub const CATALOG: [GunSpec; COUNT] = [
    gun!("ВСТРЕЧНЫЙ УПОР","Прямое попадание останавливает настоящий встречный рывок, не замах.",12,0,30;
        ray(0.,0,SignalBrace,1.02)),
    gun!("ОБРАТНЫЙ ЗНАК","Попав в стрелка, который действительно пятится, оставляет долгую метку.",15,1,28;
        ray(0.,0,SignalRetreat,1.02)),
    gun!("СМОТРОВОЙ СТВОР","Поймай замах обычного стрелка в лоб: запирает только его собственный следующий выстрел.",19,0,30;
        ray(0.,0,SignalGate,1.12)),
    gun!("ЛОЖНЫЙ ЩЕЛЧОК","Попади мимо оси замаха; повторный выстрел после его настоящего завершения усиливается.",23,2,24;
        ray(0.,0,SignalFeint,1.10)),
    gun!("МЕДЛЕННАЯ СЕТЬ","После попадания замедляет шаг двух видимых соседей цели; не срывает их готовые атаки.",27,1,35;
        ray(0.,0,SignalNet,0.94)),
    gun!("РАЗМОТЧИК","Один раз доворачивает к врагу, только если тот действительно вышел из-за укрытия.",32,0,29;
        ray(0.,0,SignalReappear,0.92)),
    gun!("ДВА РИТМА","Попадание в замахе помечает и ближайшего видимого врага в передышке.",37,1,31;
        ray(0.,0,SignalCross,1.03)),
    gun!("ПРОБНЫЙ СВИСТОК","Не ранит: покажет настоящую ось следующего замаха отмеченного свободного врага.",42,2,36;
        ray(0.,0,SignalLesson,1.14)),
];
pub(super) const fn first(catalog: &[GunSpec]) -> usize {
    let mut n = 0;
    while n < catalog.len() {
        if !catalog[n].pattern.is_empty()
            && matches!(catalog[n].pattern[0].motion, Motion::SignalBrace)
        {
            return n;
        }
        n += 1;
    }
    panic!("Signal band is missing its first live trajectory");
}
