// SPDX-License-Identifier: GPL-3.0-only
//! Expedition-tech sidearms, append-only and identified by their own motion.
use crate::gun_catalog::{GunSpec, Motion, Ray};
pub const COUNT: usize = 8;
pub const FIRST:usize={
    let mut i=0;
    loop {
        assert!(i<crate::gun_catalog::GUNS.len(),"expedition-tech rack missing");
        if let Some(ray)=crate::gun_catalog::GUNS[i].pattern.first()
            && matches!(ray.motion,Motion::TechRackDecoy) {break i;}
        i+=1;
    }
};
pub fn relative(id:usize)->Option<usize>{id.checked_sub(FIRST).filter(|&i|i<COUNT)}
pub const fn native_motion(m:Motion)->bool{
    use Motion::*;
    matches!(m,TechRackDecoy|TechRackCover|TechRackBackflow|TechRackBrake|TechRackClamp|
        TechRackMine|TechRackFront|TechRackMech|TechRackSpent|TechRackCrossed)
}
macro_rules! r {
    ($name:literal,$desc:literal,$d:literal,$f:literal,$cd:literal,$m:ident,$s:literal) => {
        GunSpec {name:$name,desc:$desc,unlock:$d,chassis:$f,cooldown:$cd,
        pattern:&[Ray{angle:0.,delay:0,motion:Motion::$m,speed:$s}]}
    }
}
pub const CATALOG:[GunSpec;COUNT]=[
    r!("ПРОВОД ОБМАНКИ","Попадание сдвигает поставленный маяк вперёд, если путь открыт.",38,0,27,TechRackDecoy,0.92),
    r!("СТЁЖКА ЩИТА","Одна своя пуля возвращает переносному щиту один уже израсходованный заряд.",39,2,34,TechRackCover,1.02),
    r!("ЭНЕРГОШЛЮЗ","Обратный поток отдаёт пойманную энергию уже летящему выстрелу для бокового поворота.",40,0,36,TechRackBackflow,0.83),
    r!("ПЕРЕКРЁСТНЫЙ СТОПОР","Встреча с пулей, реально замедленной тормозом, обменивает их курсами. Обе летят дальше.",41,1,33,TechRackBrake,0.95),
    r!("СКОБА СНОСА","Стяжка двигает свою пулю ровно на фактический сдвиг ближайшего живого врага.",42,2,30,TechRackClamp,0.89),
    r!("ДАЛЬНИЙ ЗАПАЛ","Пуля запускает настоящую мину по видимой живой цели у внешней кромки.",43,2,36,TechRackMine,0.97),
    r!("ПРОВОД ФРОНТА","Громовой фронт перебрасывает один снаряд к реально задетой обычной цели.",44,1,35,TechRackFront,0.89),
    r!("ЗАКЛЁПКА МЕХА","Реальная волна меха отдаёт одну пластину, но не последнюю, за сквозной снаряд.",45,0,37,TechRackMech,0.90),
];
