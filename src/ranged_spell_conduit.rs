// SPDX-License-Identifier: GPL-3.0-only
//! Catalog and flight transforms for spell-powered conduits. The grimoire
//! calls these only after the real stamina/cooldown transaction succeeds.
use crate::gun_catalog::{GunSpec, Motion, Ray};
pub const COUNT: usize = 4;
pub const FIRST: usize = {
    let mut i = 0;
    loop {
        assert!(i < crate::gun_catalog::GUNS.len(), "spell conduit registration missing");
        if let Some(ray) = crate::gun_catalog::GUNS[i].pattern.first() {
            if matches!(ray.motion, Motion::ConduitFlare) { break i; }
        }
        i += 1;
    }
};
pub fn relative(id: usize) -> Option<usize> { id.checked_sub(FIRST).filter(|&i| i < COUNT) }
pub const fn motion(m: Motion) -> bool {
    matches!(m, Motion::ConduitFlare | Motion::ConduitIce | Motion::ConduitLatched
               | Motion::ConduitCounter | Motion::ConduitCrook | Motion::ConduitReleased)
}
macro_rules! gun {
    ($name:literal,$desc:literal,$depth:literal,$frame:literal,$cd:literal,$motion:ident,$speed:literal) => {
        GunSpec { name:$name, desc:$desc, unlock:$depth, chassis:$frame, cooldown:$cd,
            pattern:&[Ray { angle:0., delay:0, motion:Motion::$motion, speed:$speed }] }
    }
}
pub const CATALOG: [GunSpec; COUNT] = [
    gun!("ФОКУС ГОРНА","Огонь после выстрела поворачивает пулю к центру оплаченных чар.",43,0,32,ConduitFlare,0.82),
    gun!("ЗАЖИМ ИНЕЯ","Оплаченный холод держит пулю возле цели. Выстрел продолжается после оттепели.",44,2,36,ConduitIce,0.84),
    gun!("ОТБОЙ ЯРОСТИ","Чары ярости превращают близкую встречу двух пуль в ответный удар.",45,1,34,ConduitCounter,0.94),
    gun!("КРЮК ПЕЧАТИ","Оплаченная метка на живой цели гаснет: ближайший крюк уходит обратным курсом.",46,2,35,ConduitCrook,0.88),
];
