// SPDX-License-Identifier: GPL-3.0-only
//! Four deliberate single-round mechanisms, separate from equipment or spell mechanics.
use crate::gun_catalog::{GunSpec,Motion,Ray};
pub const COUNT:usize=4;
pub const FIRST:usize={
 let mut i=0;
 loop {
  assert!(i<crate::gun_catalog::GUNS.len(),"trigger guardrails missing");
  if let Some(ray)=crate::gun_catalog::GUNS[i].pattern.first()
   && matches!(ray.motion,Motion::TriggerBuffer){break i;}
  i+=1;
 }
};
pub fn relative(id:usize)->Option<usize>{id.checked_sub(FIRST).filter(|&i|i<COUNT)}
pub const fn physical(m:Motion)->bool{
 matches!(m,Motion::TriggerBuffer|Motion::TriggerRecall|Motion::TriggerSafety|Motion::TriggerRelay)
}
macro_rules! g{
 ($name:literal,$desc:literal,$d:literal,$f:literal,$cd:literal,$m:ident,$s:literal)=>{
 GunSpec{name:$name,desc:$desc,unlock:$d,chassis:$f,cooldown:$cd,
 pattern:&[Ray{angle:0.,delay:0,motion:Motion::$m,speed:$s}]}
 }
}
pub const CATALOG:[GunSpec;COUNT]=[
 g!("КАПСЮЛЬ ЗАПАСА","Короткий тап в конце перезарядки помнит один выстрел. Долгое удержание его отменяет.",37,0,29,TriggerBuffer,1.01),
 g!("ОТЗЫВ","Удержание гасит свой непопавший выстрел на лету в обмен на более короткую перезарядку.",39,1,40,TriggerRecall,0.90),
 g!("БЕЗОПАСНАЯ СКОБА","Удержание гасит пулю у бочки, не поджигая её. Короткий тап стреляет обычно.",41,2,33,TriggerSafety,1.04),
 g!("ПЛОМБА ПЕРЕВОДА","Удержи настоящее попадание, отпусти и перейди к другой руке без нового выстрела.",44,0,33,TriggerRelay,0.96),
];
