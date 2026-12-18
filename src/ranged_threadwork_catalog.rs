// SPDX-License-Identifier: GPL-3.0-only
//! Separate tail catalogue and a dynamically located first characteristic ray.
use crate::gun_catalog::{GunSpec, Motion, Motion::*, Ray};
pub const COUNT: usize = 8;
const fn ray(motion: Motion, speed: f32) -> Ray {
    Ray {
        angle: 0.,
        delay: 0,
        motion,
        speed,
    }
}
macro_rules! model {
   ($name:literal,$desc:literal,$unlock:literal,$chassis:literal,$cooldown:literal; $($ray:expr),+ $(,)?) => {
       GunSpec {name:$name,desc:$desc,unlock:$unlock,chassis:$chassis,cooldown:$cooldown,pattern:&[$($ray),+]}
   };
}
pub const CATALOG: [GunSpec; COUNT] = [
    model!("ДВОЙНОЙ ШОВ","Две иглы разводятся в стороны. Их открытый шов задевает одну цель между иглами.",11,1,29;
        ray(ThreadPort,0.91),ray(ThreadStar,0.91)),
    model!("ПОДВИЖНАЯ ШПУЛЯ","Заряд держит исходный курс, но смещается вбок вместе с твоим фактическим шагом.",15,0,27;
        ray(ThreadSpool,0.95)),
    model!("НОЖНИЦЫ ПЕРЕХОДА","Пересеки в рывке собственную натянутую нить: вместо её головки летят два коротких поперечных заряда.",20,1,36;
        ray(ThreadShear,0.86)),
    model!("ГРАНЁНОЕ ЛЕКАЛО","Заряд прокладывает резкие ступени вверх, вниз и снова вбок. Каждая стенка настоящая.",24,0,28;
        ray(ThreadSquare,0.92)),
    model!("ОБРАТНЫЙ ЧЕЛНОК","Смени оружие: собственный живой заряд тянется обратно к тебе и гаснет рядом.",28,2,32;
        ray(ThreadReel,0.83)),
    model!("БОКОВОЙ ФАРТУК","Две иглы выходят по обе стороны от тебя, затем идут вперёд двумя раздельными дорожками.",33,1,35;
        ray(ThreadWingL,0.87),ray(ThreadWingR,0.87)),
    model!("СТЯЖНОЙ КРЮК","Цепляется за первую настоящую стенку. Отойди под прямой видимостью, чтобы выдернуть заряд к себе.",38,2,34;
        ray(ThreadAnchor,0.96)),
    model!("ПОПЕРЕЧНАЯ ГРЕБЁНКА","После разгона поочерёдно растит поперечные зубья слева и справа. Укрытие затеняет зубья.",43,0,32;
        ray(ThreadComb,0.89)),
];
pub(super) const fn first(catalog: &[GunSpec]) -> usize {
    let mut i = 0;
    while i < catalog.len() {
        if !catalog[i].pattern.is_empty() && matches!(catalog[i].pattern[0].motion, ThreadPort) {
            return i;
        }
        i += 1;
    }
    panic!("Threadwork band is missing the first live needle");
}
