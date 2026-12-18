// SPDX-License-Identifier: GPL-3.0-only
//! Native side portraits assembled from eight different silhouettes.
use super::{EDGE,INK,Q,Stamp};
fn rec(s:&mut Stamp,c:u32){
 s.plate(-4,-2,9,7,0x4f4b51,EDGE);
 s.plate(4,-3,8,8,c,0xbb9b83);
 s.line(6,4,2,10,3,0x373646);
 s.line(5,5,2,10,1,0x7f6975);
}
fn pin(s:&mut Stamp,x:i32,y:i32,c:u32){
 s.micro(x*Q-2,y*Q-2,5,5,INK); s.micro(x*Q-1,y*Q-1,3,3,c);
}
pub(super) fn stamp(s:&mut Stamp,i:usize)->bool{
 match i {
  // Tapered antenna fork, braided lower wire.
  0=>{
   rec(s,0x967659);
   s.plate(11,-2,12,6,0x766a58,0xc4ad7e);
   s.line(19,-1,28,-9,2,0xa47e56);s.line(19,1,28,8,2,0xa47e56);
   s.line(26,-9,29,-10,1,0xf7c57f);s.line(26,8,29,10,1,0xf7c57f);
   s.line(11,4,16,9,1,0xb28b5c);s.line(16,9,23,4,1,0xccaa71);
   for x in [13,16,19]{pin(s,x,0,0xf1c98e);}
  }
  // Aligned brass stapler face with visible offset shoe and mending coils.
  1=>{
   rec(s,0x477563);
   s.plate(10,-6,16,5,0x4d8b76,0xb2d6b0);
   s.plate(13,2,13,4,0x4a7770,0x90baaa);
   s.line(25,-4,29,1,3,0x7d8a66);s.line(25,4,29,1,2,0x96a981);
   s.line(20,-1,17,7,2,0xaa9265);s.plate(16,6,7,3,0x7b7157,0xd1c19b);
   for x in [13,17,21]{pin(s,x,-3,0xb8e1bc);}
  }
  // Double-channel sluice loops, offset above and below the main body.
  2=>{
   rec(s,0x635478);
   s.plate(10,-3,10,7,0x635673,0xbea2c7);
   s.line(11,-4,14,-9,2,0x9a80b6);s.line(14,-9,22,-9,2,0xa48ec9);
   s.line(22,-9,26,-4,2,0xa48ec9);s.line(26,-4,22,0,1,0xd9b5e8);
   s.line(15,2,19,7,2,0x786591);s.line(19,7,28,6,2,0x8a75a9);
   s.line(28,6,30,1,2,0xaa93bd);s.plate(26,-2,4,4,0x655d78,0xd0a8d5);
   pin(s,18,-4,0xe2bbe7);pin(s,23,6,0xbcb4e0);
  }
  // Bluff central shield with an external angled piston.
  3=>{
   rec(s,0x898058);
   s.plate(11,-3,10,7,0x6a6954,0xd1c690);
   s.line(15,-2,25,-8,3,0x796c4f);s.line(15,2,25,7,3,0x8b7857);
   s.plate(23,-10,5,20,0x9d8759,0xf0dc9e);
   s.plate(27,-4,4,8,0x58565b,0xb9b7a0);
   s.micro(24*Q, -8*Q,4,16*Q,0xd8bc82);
   pin(s,18,3,0xf1d99e);
  }
  // Unstable rake with one downturned prong and one fixed upper jaw.
  4=>{
   rec(s,0x4b7886);
   s.plate(10,-5,11,6,0x56869a,0x9acfdf);
   s.line(17,-3,28,-5,2,0x6699a6);s.line(28,-5,28,0,2,0x9fc3ce);
   s.line(14,1,23,7,3,0x485f78);
   s.line(23,7,29,5,2,0x8bb7ce);s.line(29,5,30,2,1,0xb2e4e6);
   s.line(14,1,23,7,1,0x77a5c0);pin(s,19,0,0xc1e8e9);
  }
  // Wide gear cap followed by a thin probe and sleeve.
  5=>{
   rec(s,0x876051);
   s.disc(16,0,8,INK);s.disc(16,0,7,0xa27356);s.disc(16,0,5,0x5c5364);
   for (x,y) in [(11,-4),(21,-4),(11,4),(21,4)]{s.line(16,0,x,y,1,0xf5b485);}
   s.disc(16,0,2,0xeea16b);
   s.plate(22,-2,5,4,0x6e5652,0xb2877c);
   s.line(26,0,31,-4,1,0xf6c38f);s.line(28,-1,31,-1,1,0xcd8c72);
  }
  // Ladder radiator topped by a flag, one protruding conductor at front.
  6=>{
   rec(s,0x988257);
   s.plate(11,-4,17,8,0x7b694d,0xdfc692);
   for x in [12,16,20,24]{s.line(x,-7,x,6,1,0xb79e63);}
   s.plate(14,-10,9,4,0x81785a,0xe6d194);
   s.micro(15*Q,-9*Q,6*Q,6,0xf5cf86);
   s.line(26,-1,31,-3,2,0xcea86a);s.line(15,6,21,9,2,0x9e754c);
   pin(s,27,1,0xffd895);
  }
  // Layered plate stack and triangular cut-off, mechanical beam not rifle rail.
  7=>{
   rec(s,0x696e87);
   s.plate(10,-6,7,12,0x686c7d,0xaeb9cd);
   s.plate(15,-8,8,15,0x777d8c,0xc8d2df);
   s.plate(22,-5,6,10,0x575d71,0xa3b9cc);
   s.line(27,-5,31,-2,2,0x8695ad);s.line(27,4,31,-2,2,0x8b9aad);
   s.line(17,-5,21,-7,1,0xe2d3bf);s.line(16,4,23,2,1,0x9aa8c0);
   for x in [13,18,23]{pin(s,x,1,0xd2cbbd);}
  }
  _=>return false
 }
 true
}

#[cfg(test)]
mod tests{
 use super::super::{aux_miniature,shape};
 use sparkshaft::ranged_tech_rack as rack;
 #[test]
 fn native_rack_has_eight_distinct_contours_and_hud_glyphs(){
  let mut shapes=std::collections::BTreeSet::new();
  for i in 0..rack::COUNT{
   let id=rack::FIRST+i;
   assert!(shapes.insert(shape(id,0,0).0.iter().map(|&p|p!=0).collect::<Vec<_>>()));
   assert!(aux_miniature(id).unwrap().iter().any(|&r|r!=0));
  }
  assert_eq!(shapes.len(),rack::COUNT);
 }
}
