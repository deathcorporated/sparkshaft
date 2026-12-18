// SPDX-License-Identifier: GPL-3.0-only
//! Four original grounded shop sprites. Compact art uses the same contours.
use super::{EDGE,INK,Q,Stamp};
fn grip(s:&mut Stamp,c:u32){
 s.plate(-4,-2,9,6,0x4e4b53,EDGE);s.plate(4,-3,8,7,c,0xa09186);
 s.line(6,3,2,9,3,0x44404c);s.line(6,4,3,8,1,0x8c7b83);
}
fn pin(s:&mut Stamp,x:i32,y:i32,c:u32){
 s.micro(x*Q-2,y*Q-2,5,5,INK);s.micro(x*Q-1,y*Q-1,3,3,c);
}
pub(super) fn stamp(s:&mut Stamp,i:usize)->bool{
 match i {
  // Two straight runners with a visible indexing pawl.
  0=>{
   grip(s,0x92805d);
   s.plate(11,-6,15,4,0x857156,0xe4c997);
   s.plate(11,2,15,4,0x6e644d,0xc6aa81);
   s.plate(22,-6,7,3,0x5c514e,0xebc984);
   s.plate(22,3,7,3,0x5c514e,0xdac597);
   s.line(16,-2,19,2,2,0xa68764);
   s.line(16,-2,19,2,1,0xffdaa0);
   pin(s,18,0,0xeecb86);
  }
  // Opposed feed arms intersect through a cross-shaped slide.
  1=>{
   grip(s,0x527d78);
   s.line(10,-4,25,7,3,0x709886);s.line(10,4,25,-7,3,0x60888a);
   s.line(10,-4,25,7,1,0xc1e2c5);s.line(10,4,25,-7,1,0xb6dfdf);
   s.plate(23,-8,6,4,0x44696c,0x95cdd0);
   s.plate(23,4,6,4,0x44696c,0x8fcdcf);
   s.disc(17,0,4,0x364b56);s.disc(17,0,3,0xc0cfa5);
   pin(s,17,0,0xe0eed4);
  }
  // Re-entering pipe leaves the stock backwards, then curls forward.
  2=>{
   grip(s,0x6b5d84);
   s.line(8,-1,1,-8,3,0x8d7ca8);s.line(1,-8,5,-12,3,0xa695c9);
   s.line(5,-12,19,-11,3,0xa290c1);s.line(19,-11,24,-7,3,0x8f7fae);
   s.line(24,-7,24,2,3,0x7f73a2);s.line(24,2,15,7,2,0x8f7ca6);
   s.line(15,7,23,8,2,0xc0a9d2);s.plate(22,7,7,3,0x5d5871,0xab9dc9);
   pin(s,6,-10,0xe9d3f4);pin(s,23,-7,0xd0bee7);
  }
  // Very flat sliding slab mounted perpendicular to the muzzle.
  3=>{
   grip(s,0x936858);
   s.plate(11,-3,13,6,0x8e655a,0xcf9e83);
   s.line(16,-1,23,-8,2,0xa07167);s.line(16,1,23,8,2,0x926360);
   s.plate(23,-11,6,22,0x9f7260,0xe7a88c);
   s.micro(26*Q,-8*Q,5,16*Q,0xe9bf9f);
   s.line(24,-8,26,-10,1,0xf7c7a5);s.line(24,8,26,10,1,0xf7c7a5);
   pin(s,19,0,0xebaa96);
  }
  _=>return false
 }
 true
}
#[cfg(test)]
mod tests{
 use super::super::{aux_miniature,shape};
 use sparkshaft::ranged_foundry_primer::{FIRST,COUNT};
 #[test]
 fn foundry_primer_art_is_native_and_compact_with_distinct_shape() {
   let mut shapes=std::collections::BTreeSet::new();
   for i in 0..COUNT{
     assert!(shapes.insert(shape(FIRST+i,0,0).0.map(|p|p!=0)));
     assert!(aux_miniature(FIRST+i).unwrap().iter().any(|&r|r!=0));
   }
   assert_eq!(shapes.len(),COUNT);
 }
}
