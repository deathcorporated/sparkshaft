// SPDX-License-Identifier: GPL-3.0-only
use crate::gun_catalog::{GunSpec, Motion, Motion::*, Ray};
pub const COUNT: usize = 6;
const fn ray(motion: Motion, speed: f32) -> Ray {
    Ray {
        angle: 0.,
        delay: 0,
        motion,
        speed,
    }
}
macro_rules! model {
    ($name:literal,$desc:literal,$unlock:literal,$chassis:literal,$cooldown:literal; $ray:expr) => {
        GunSpec {
            name: $name,
            desc: $desc,
            unlock: $unlock,
            chassis: $chassis,
            cooldown: $cooldown,
            pattern: &[$ray],
        }
    };
}

pub const CATALOG: [GunSpec; COUNT] = [
    model!("ИМЕННАЯ ЗАСЕЧКА","Первый настоящий удар записывает имя цели. Второй заряд пройдёт только сквозь неё и ударит следующую.",12,0,27;
        ray(ClearanceNotch,0.99)),
    model!("КАНТОВЫЙ СЛЕД","Косое попадание проводит головку по внешней четверти цели. Дальше заряд уходит по касательной.",18,1,31;
        ray(ClearanceTangent,1.00)),
    model!("СДВИГОВОЙ ПРЕСС","Толкает обычную поражённую цель поперёк выстрела, по стороне попадания. Не двигает стражей и не пролезает в стены.",24,2,30;
        ray(ClearancePress,0.96)),
    model!("ГЛУХОЙ СКОС","Не ранит стража: при видимом обычном спутнике отклоняется к нему, иначе гаснет.",30,0,28;
        ray(ClearanceShell,1.04)),
    model!("ОТЛОЖЕННЫЙ РЕЗ","Прямой удар оставляет поперечную черту. Следующий другой враг, пересёкший её ногами, получает один укол.",36,1,35;
        ray(ClearanceStroke,0.91)),
    model!("ХВОСТОВАЯ СОБАЧКА","Если обычный враг действительно вошёл в хвост летящего заряда, его головка один раз сворачивает от этой стороны.",42,2,30;
        ray(ClearanceTail,0.90)),
];

pub(super) const fn first(catalog: &[GunSpec]) -> usize {
    let mut n = 0;
    while n < catalog.len() {
        if !catalog[n].pattern.is_empty() && matches!(catalog[n].pattern[0].motion, ClearanceNotch)
        {
            return n;
        }
        n += 1;
    }
    panic!("Clearance catalogue bank missing its named contact");
}
