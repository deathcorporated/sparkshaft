// SPDX-License-Identifier: GPL-3.0-only
//! Six straightforward models for the first two sectors, independent of
//! specialized magic, expedition equipment, character milestones and mounts.
use crate::gun_catalog::{GunSpec,Motion,Ray};
pub const COUNT:usize=6;
pub const FIRST:usize={
 let mut i=0;
 loop {
  assert!(i<crate::gun_catalog::GUNS.len(),"apprentice registration missing");
  if let Some(r)=crate::gun_catalog::GUNS[i].pattern.first()
     && matches!(r.motion,Motion::ApprenticeSweep) {break i;}
  i+=1;
 }
};
pub fn relative(id:usize)->Option<usize>{id.checked_sub(FIRST).filter(|&i|i<COUNT)}
pub const fn physical(m:Motion)->bool{
 use Motion::*;
 matches!(m,ApprenticeSweep|ApprenticeSaw|ApprenticeTwinL|ApprenticeTwinR|
   ApprenticeShiftL|ApprenticeShiftR|ApprenticeGraze|ApprenticeTurn|ApprenticeRotor|ApprenticeLoft)
}
macro_rules! g{($name:literal,$desc:literal,$d:literal,$f:literal,$c:literal;$(($m:ident,$s:literal)),+)=>{
 GunSpec{name:$name,desc:$desc,unlock:$d,chassis:$f,cooldown:$c,
 pattern:&[$(Ray{angle:0.,delay:0,motion:Motion::$m,speed:$s}),+]}
};}
pub const CATALOG:[GunSpec;COUNT]=[
 g!("КОРОТКИЙ ОБВОД","Один короткий ближний взмах дугой перед стволом. Стены его останавливают.",2,0,23;(ApprenticeSweep,1.0)),
 g!("ЗУБЧАТАЯ НИТЬ","Одна пуля пилит одну сторону линии и возвращается на неё, не пересекая.",4,1,22;(ApprenticeSaw,0.93)),
 g!("ДОГОН СЛЕПЦА","Две соседние пули. Когда одна реально гаснет, вторая один раз занимает её линию.",5,1,28;(ApprenticeTwinL,0.91),(ApprenticeTwinR,0.91)),
 g!("СХОД С КРАЯ","По видимой цели у самого края траектории пуля доворачивает внутрь только один раз.",7,0,27;(ApprenticeGraze,0.97)),
 g!("ВЕРТЛЮГ","Короткая вращающаяся перекладина летит вперёд и исчезает при первом попадании широкой частью.",8,2,34;(ApprenticeRotor,0.86)),
 g!("НАД БОЧКОЙ","На коротком высоком участке пуля перелетает бочку. Стены и клапаны всё ещё её останавливают.",9,2,26;(ApprenticeLoft,1.05)),
];
