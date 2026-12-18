// SPDX-License-Identifier: GPL-3.0-only
//! Six first-sector silhouettes authored in the native stamp grid.
use super::{EDGE,INK,Q,Stamp};
fn grip(s:&mut Stamp,h:u32){
 s.plate(-4,-2,9,6,0x534e59,EDGE);s.plate(4,-4,8,8,h,0xb09790);
 s.line(6,3,2,10,3,0x3b3946);s.line(5,5,3,9,1,0x8e7682);
}
fn pin(s:&mut Stamp,x:i32,y:i32,c:u32){
 s.micro(x*Q-2,y*Q-2,5,5,INK);s.micro(x*Q-1,y*Q-1,3,3,c);
}
pub(super) fn stamp(s:&mut Stamp,i:usize)->bool{
 match i{
  // Asymmetric clear arc guide from the front hinge.
  0=>{
   grip(s,0x8d715b);
   s.plate(10,-3,11,6,0x94715e,0xe1baa0);
   s.disc(20,0,5,INK);s.disc(20,0,4,0xa98367);s.disc(20,0,2,0xf2c599);
   s.line(20,-4,25,-9,2,0x977762);s.line(25,-9,30,-5,2,0xc19d83);
   s.line(30,-5,30,5,2,0xe4b49d);s.line(30,5,26,8,2,0xb78c76);
   s.line(25,-8,29,-5,1,0xf2d1a7);pin(s,17,2,0xfdcf9e);
  }
  // Distinct notched green tooth comb and narrow central needle.
  1=>{
   grip(s,0x647759);
   s.plate(10,-3,12,6,0x657b61,0xa2c3a2);
   s.line(10,0,30,0,2,0x466957);
   for x in [12,16,20,24,28] {
      s.line(x,-2,x+2,-7,2,0x89a986);s.line(x+2,-7,x+3,-2,1,0xa8c4a2);
   }
   s.line(27,1,31,1,1,0xd4e7b6);pin(s,9,0,0xc4d8a7);
  }
  // Bisecting guide retains separated runners rather than a cross muzzle.
  2=>{
   grip(s,0x567484);
   s.plate(10,-7,19,4,0x537c89,0xb5dfde);
   s.plate(10,4,19,5,0x426c7b,0xa3c8d3);
   s.line(13,-4,22,4,2,0x517581);
   s.line(16,-3,22,3,1,0xa1bfcb);
   s.plate(22,-7,3,7,0x6c797c,0xced7c5);
   s.plate(22,1,3,7,0x6b737d,0xaabbc6);
   pin(s,25,-4,0xd9f1df);pin(s,25,6,0xb0d9e4);
  }
  // Slanted pad and split return spring framing a single hook.
  3=>{
   grip(s,0x6d5e82);
   s.line(9,0,23,-7,3,0x685c8e);
   s.plate(20,-9,7,4,0x917fa7,0xdac3e4);
   s.line(23,-6,29,0,2,0xb699c6);s.line(29,0,27,6,2,0xcbabd5);
   s.line(27,6,19,7,2,0xa687be);s.line(19,7,17,4,1,0xf0c6eb);
   s.micro(22*Q,-7*Q,9,5,0xe4bff0);pin(s,13,-1,0xcdb2e0);
  }
  // Two mounting weights set on a spoked revolving flat member.
  4=>{
   grip(s,0x93705d);
   s.plate(10,-3,15,6,0x987663,0xd7ae9a);
   s.disc(23,0,7,INK);s.disc(23,0,6,0x896878);s.disc(23,0,3,0xa7828a);
   s.line(17,6,28,-6,3,0xa87a78);
   s.plate(15,5,5,4,0x604e62,0xe3b5a8);s.plate(26,-9,5,4,0x654f62,0xe8b4a1);
   pin(s,23,0,0xf6c6a7);
  }
  // Tapered upturned muzzle, wood carrier and ivory elevation brace.
  5=>{
   grip(s,0x967b57);
   s.line(10,0,25,-6,4,0x8d755d);s.line(12,-1,25,-7,1,0xe6c89d);
   s.line(18,4,27,-4,2,0xa58867);
   s.plate(25,-10,5,5,0x625d68,0xebd5a8);
   s.plate(15,-2,5,9,0x786b61,0xc9b68f);
   s.line(21,1,25,-3,1,0xfbdeaf);pin(s,18,4,0xe7c18f);pin(s,25,-6,0xfcda99);
  }
  _=>return false
 }
 true
}
#[cfg(test)]
mod tests{
 use super::super::{aux_miniature,shape};
 use sparkshaft::ranged_apprentice::{COUNT,FIRST};
 #[test]
 fn apprentice_has_six_distinct_native_and_compact_shapes(){
  let mut contours=std::collections::BTreeSet::new();
  for id in FIRST..FIRST+COUNT{
     assert!(contours.insert(shape(id,0,0).0.map(|c|c!=0)));
     assert!(aux_miniature(id).unwrap().iter().any(|&r|r!=0));
  }
  assert_eq!(contours.len(),COUNT);
 }
}
