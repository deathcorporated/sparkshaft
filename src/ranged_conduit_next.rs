// SPDX-License-Identifier: GPL-3.0-only
//! Append-only second spell-reactive block; the unique marker identifies its
//! first entry even when subsequent catalogs are appended.
use crate::gun_catalog::{GunSpec, Motion, Ray};

pub const COUNT: usize = 8;
pub const FIRST: usize = {
    let mut i = 0;
    loop {
        assert!(i < crate::gun_catalog::GUNS.len(), "second conduits are not registered");
        if let Some(ray) = crate::gun_catalog::GUNS[i].pattern.first()
            && matches!(ray.motion, Motion::ConNextWard)
        {
            break i;
        }
        i += 1;
    }
};
pub fn relative(id: usize) -> Option<usize> { id.checked_sub(FIRST).filter(|&i| i < COUNT) }
pub const fn physical(m: Motion) -> bool {
    use Motion::*;
    matches!(m, ConNextWard | ConNextScreen | ConNextBlink | ConNextPush | ConNextPull
        | ConNextMend | ConNextHaste | ConNextDrain | ConNextEcho | ConNextReleased)
}
macro_rules! spec {
    ($name:literal,$desc:literal,$depth:literal,$frame:literal,$cd:literal,$motion:ident,$speed:literal) => {
        GunSpec {name:$name,desc:$desc,unlock:$depth,chassis:$frame,cooldown:$cd,
            pattern:&[Ray {angle:0.,delay:0,motion:Motion::$motion,speed:$speed}]}
    }
}
// The last natural workshop can occur at depth 46. All eight are craftable
// there and in the intended late-game cache pool; the four prior IDs stay put.
pub const CATALOG: [GunSpec; COUNT] = [
    spec!("СТАВНЯ ОБЕРЕГА","Оберег держит выпущенную пулю как щит до первого вражеского попадания.",38,0,28,ConNextWard,0.83),
    spec!("ПРОХОД ЗА ШОВ","Реальный скачок переносит твою летящую пулю на такой же вектор, не через стену.",39,1,28,ConNextBlink,0.94),
    spec!("ОТДАЧА КЛИНА","Толчок тратит пулю перед тобой, чтобы коротко отвести тебя назад.",40,2,39,ConNextPush,0.90),
    spec!("ВОДЯНОЙ ПОВОРОТ","Притяжение тратит твой выстрел на поворот одной летящей вражеской пули.",41,1,33,ConNextPull,0.94),
    spec!("ШОВ ПОД КОЖЕЙ","Реальное лечение может поглотить твою пулю ради короткого окна защиты.",42,0,30,ConNextMend,0.91),
    spec!("КАМЕРА СПЕШКИ","Ускорение гасит свой выстрел и приближает следующий выстрел этим стволом.",43,0,44,ConNextHaste,0.91),
    spec!("ОТВОД ПИЯВКИ","Истощение оставляет только один живой повреждённый след: пуля отводит этого врага.",44,2,33,ConNextDrain,0.96),
    spec!("КРОМКИ ЭХА","Эхо разводит две живые пули этого ствола на два края веера.",45,1,13,ConNextEcho,0.88),
];
