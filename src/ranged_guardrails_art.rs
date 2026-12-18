// SPDX-License-Identifier: GPL-3.0-only
//! Four original receiver shapes. Icons take these native stamps directly.
use super::{EDGE,INK,Q,Stamp};
fn grip(s:&mut Stamp,h:u32){
 s.plate(-4,-1,9,6,0x565260,EDGE);
 s.plate(4,-4,7,8,h,0xada0ab);
 s.line(6,3,2,10,2,0x414453);
 s.line(6,4,3,9,1,0x8c7789);
}
fn pin(s:&mut Stamp,x:i32,y:i32,c:u32){
 s.micro(x*Q-2,y*Q-2,5,5,INK);s.micro(x*Q-1,y*Q-1,3,3,c);
}
pub(super) fn stamp(s:&mut Stamp,i:usize)->bool{
 match i {
  // Isolated stacked chamber sits behind a short, ordinary muzzle.
  0=>{
   grip(s,0x937a55);
   s.plate(10,-4,12,8,0x8a7458,0xd9bc85);
   s.plate(12,-11,7,8,0x7b6a61,0xdca975);
   s.plate(21,-2,9,4,0x6a6259,0xe8c38b);
   s.plate(22,-4,3,8,0x867352,0xf4ce89);
   s.line(13,-8,17,-10,1,0xffcc84);
   s.line(12,2,19,2,1,0xe2b676);
   s.micro(14*Q,-7*Q,8,3,0xead7ab);pin(s,18,1,0xf6d28e);
  }
  // A low return hook connects to the offset retrieval wheel.
  1=>{
   grip(s,0x625874);
   s.line(9,0,19,-3,3,0x786591);
   s.disc(21,-5,6,INK);s.disc(21,-5,5,0x8580a5);s.disc(21,-5,3,0x514a70);
   s.line(20,-6,23,-8,1,0xd7bfed);
   s.line(23,0,29,5,2,0xaf96c3);s.line(29,5,25,9,2,0xa582b1);
   s.line(25,9,20,7,2,0xa582b1);s.line(20,7,22,4,1,0xdfbce8);
   s.plate(11,-2,5,4,0x71678b,0xc1a7cf);pin(s,21,-5,0xe3d2fa);
  }
  // Large closed protective stirrup, bolt opening and shorter front keeper.
  2=>{
   grip(s,0x4c796f);
   s.plate(10,-2,11,6,0x638880,0xbbdfc2);
   s.line(13,-2,19,-8,2,0x9bbd9b);s.line(19,-8,25,-7,2,0x9bbd9b);
   s.line(25,-7,28,-2,2,0xafc798);s.line(28,-2,28,5,2,0x92b39b);
   s.line(28,5,25,9,2,0x86ae96);s.line(25,9,15,7,2,0x86ae96);
   s.line(15,7,12,4,2,0x8dc39a);s.plate(24,-1,7,3,0x48645f,0xa8d5bc);
   pin(s,21,-7,0xddf3d1);pin(s,25,7,0xb9dcc6);
  }
  // Opposed pawls on a twin-faced transfer jaw.
  3=>{
   grip(s,0x936659);
   s.plate(10,-3,12,7,0x8c6458,0xdaab8c);
   s.line(15,-2,19,-8,2,0x9c7c65);s.line(19,-8,27,-5,2,0xbd8778);
   s.line(15,2,19,8,2,0x875f67);s.line(19,8,27,5,2,0xb68077);
   s.plate(25,-5,4,11,0x615363,0xdeb299);
   s.box_at(26,-2,1,4,INK);
   s.micro(17*Q,-5*Q,4,8,0xf5caa2);s.micro(17*Q,4*Q,4,5,0xc7999d);
   pin(s,13,0,0xe7b0a1);pin(s,23,4,0xe5c7a8);
  }
  _=>return false
 }
 true
}
#[cfg(test)]
mod tests{
 use super::super::{aux_miniature,shape};
 use sparkshaft::ranged_guardrails::{FIRST,COUNT};
 #[test]
 fn trigger_guardrail_art_distinguishes_whole_silhouettes_and_tiny_badges(){
  let mut shapes=std::collections::BTreeSet::new();
  for i in 0..COUNT{
   assert!(shapes.insert(shape(FIRST+i,0,0).0.map(|p|p!=0)));
   assert!(aux_miniature(FIRST+i).unwrap().iter().any(|&r|r!=0));
  }
  assert_eq!(shapes.len(),COUNT);
 }
}
