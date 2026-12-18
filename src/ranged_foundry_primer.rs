// SPDX-License-Identifier: GPL-3.0-only
//! Early, self-contained geometry. New IDs remain append-only.
use crate::gun_catalog::{GunSpec,Motion,Ray};
pub const COUNT:usize=4;
pub const FIRST:usize={
 let mut i=0;
 loop {
  assert!(i<crate::gun_catalog::GUNS.len(),"foundry primer missing");
  if let Some(r)=crate::gun_catalog::GUNS[i].pattern.first()
   && matches!(r.motion,Motion::PrimerAlternate){break i;}
  i+=1;
 }
};
pub fn relative(id:usize)->Option<usize>{id.checked_sub(FIRST).filter(|&i|i<COUNT)}
pub const fn physical(m:Motion)->bool {
 matches!(m,Motion::PrimerAlternate|Motion::PrimerCrossL|Motion::PrimerCrossR|Motion::PrimerLoop|Motion::PrimerBeam)
}
macro_rules! g {($name:literal,$desc:literal,$depth:literal,$frame:literal,$cd:literal;$(($angle:expr,$motion:ident,$speed:literal)),+) => {
 GunSpec{name:$name,desc:$desc,unlock:$depth,chassis:$frame,cooldown:$cd,
 pattern:&[$(Ray{angle:$angle,delay:0,motion:Motion::$motion,speed:$speed}),+]}
};}
pub const CATALOG:[GunSpec;COUNT]=[
 g!("РИТМ ДУЛ","Одна прямая пуля; соседние выстрелы выходят из разных дул.",3,0,21;(0.,PrimerAlternate,0.98)),
 g!("КРЕСТОВИНА","Два разнесённых дула стреляют навстречу. Две пули пересекаются и летят дальше.",4,1,27;(0.19,PrimerCrossL,0.94),(-0.19,PrimerCrossR,0.94)),
 g!("ЗАДНЯЯ ДУГА","Одна пуля начинает назад, огибает тебя слева и выходит вперёд.",5,2,27;(0.,PrimerLoop,0.98)),
 g!("МЕРНАЯ БАЛКА","Одна короткая поперечная планка. Край укрытия срезает её; при первом попадании широкая часть гаснет.",6,2,33;(0.,PrimerBeam,0.83)),
];
