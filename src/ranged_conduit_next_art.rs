// SPDX-License-Identifier: GPL-3.0-only
//! Eight hand-authored side silhouettes in the native sprite grid.
use super::{EDGE, INK, Q, Stamp};

fn receiver(s:&mut Stamp,h:u32) {
    s.plate(-4,-1,9,6,0x4d4552,EDGE);
    s.plate(4,-4,8,8,h,0xc09a87);
    s.line(6,3,2,10,2,0x4d4655);
    s.line(6,4,3,9,1,0x988281);
}
fn pin(s:&mut Stamp,x:i32,y:i32,hi:u32) {
    s.micro(x*Q-2,y*Q-2,5,5,INK);
    s.micro(x*Q-1,y*Q-1,2,2,hi);
}
pub(super) fn stamp(s:&mut Stamp,i:usize)->bool {
    match i {
        // A tall folded window shutter and paired support hinges.
        0=>{
            receiver(s,0x826f50);
            s.plate(11,-3,10,7,0x638484,0xe0cea5);
            s.line(16,-1,24,-8,2,0x986b56);
            s.line(16,2,24,9,2,0x986b56);
            s.plate(24,-11,5,22,0x8c634a,0xf0d4a0);
            for y in [-8,-4,0,4,8] { s.line(25,y,28,y-1,1,0xcfaf8a); }
            pin(s,21,5,0xf2d0a4); pin(s,21,-6,0xf2d0a4);
        }
        // Interleaved rails share a tiny diagonal seam, not a flare muzzle.
        1=>{
            receiver(s,0x586e88);
            s.line(10,-4,26,-7,3,0x6690a5);
            s.line(12,6,30,2,3,0x467587);
            s.line(10,-4,25,-7,1,0xbfdbed);
            s.line(12,6,29,2,1,0x9edbdc);
            s.plate(19,-7,5,12,0x56517b,0xb8b0e3);
            s.line(19,2,24,-6,1,0xc9bded);
            s.micro(26*Q,-6*Q,6,5,0xd9f0ff);
            pin(s,15,-4,0x9dcde2); pin(s,15,5,0x9dcde2);
        }
        // Triangular opposing heel dominates, with blunt face rather than barrel.
        2=>{
            receiver(s,0x926252);
            s.line(10,0,25,-7,3,0xab755d);
            s.line(10,0,25,8,3,0x754c48);
            for n in 0..7 { s.line(15+n,-n,15+n,n,1,0x875854); }
            s.plate(24,-9,4,19,0x8e6c51,0xffcb8e);
            s.line(16,1,25,-3,1,0xffae73);
            s.line(16,2,25,5,1,0xd38e70);
            pin(s,27,-6,0xfad294); pin(s,27,6,0xfad294);
        }
        // Piping dips into an asymmetrical bend and comes up through a nozzle.
        3=>{
            receiver(s,0x426b72);
            s.line(9,-1,15,5,3,0x58878d);
            s.line(15,5,23,8,3,0x58878d);
            s.line(23,8,28,-8,3,0x4f9a99);
            s.line(24,4,28,-7,1,0xa7e5db);
            s.line(9,-1,23,8,1,0x91d1bf);
            s.plate(25,-10,5,4,0x87664e,0xe0c988);
            pin(s,13,3,0xe0c988);pin(s,23,8,0xa0ded5);
        }
        // Concave surgical jaw and three tiny copper stitching staples.
        4=>{
            receiver(s,0x7c5659);
            s.line(9,0,19,-7,3,0x986e70);
            s.line(9,0,19,6,2,0x784c56);
            s.line(19,-7,27,-5,2,0xc78d82);
            s.line(19,6,27,3,2,0xa96e70);
            s.line(26,-5,29,-1,2,0xd8a696);
            s.line(26,3,29,1,2,0xf3bbb0);
            for x in [15,18,21] {s.micro(x*Q,0,3,9,0xd5b084);}
            pin(s,10,0,0xf3ccbb);
        }
        // Offset flywheel with belt, paired spokes and downward crank.
        5=>{
            receiver(s,0x9e764e);
            s.plate(12,-1,15,4,0x7b6656,0xe9c18a);
            s.disc(18,-4,8,INK);s.disc(18,-4,7,0x8f6748);s.disc(18,-4,5,0x59444b);
            for (x,y) in [(13,-8),(23,-8),(23,0),(13,0)] {s.line(18,-4,x,y,1,0xe2ba76);}
            s.disc(18,-4,2,0xf0d496);s.line(21,2,26,9,2,0x8b6451);
            s.plate(25,8,5,3,0x515567,0xa8adc1);pin(s,26,0,0xf2ca80);
        }
        // Tapered split syringe sleeve with a downward foot and violet chamber.
        6=>{
            receiver(s,0x675775);
            s.plate(10,-7,12,11,0x604669,0xbda5d2);
            s.plate(13,-5,8,5,0x9296bc,0xc3bbef);
            for x in [13,16,19] { s.micro(x*Q,-4*Q,2,5,0xe1caf4); }
            s.line(22,-2,31,-5,2,0xa98bbb);
            s.line(22,2,30,5,2,0x8c70a7);
            s.line(19,2,25,9,2,0x603d66);
            s.plate(24,8,4,3,0x775179,0xb48dbf);pin(s,24,-3,0xe6c3f2);
        }
        // Opposing narrow folds and a central acoustic damper.
        7=>{
            receiver(s,0x55748a);
            s.line(8,-2,19,-8,2,0x6f87a4);
            s.line(19,-8,28,-12,2,0x9fb5d9);
            s.line(8,2,19,7,2,0x507381);
            s.line(19,7,28,11,2,0x80b9c0);
            s.line(12,-1,24,-4,1,0x9eb8df);
            s.line(12,1,24,4,1,0xabd6dc);
            s.plate(16,-4,6,9,0x647688,0xcab7d5);
            s.box_at(17,-1,3,2,0x354758);pin(s,26,-10,0xd0d5fd);pin(s,26,10,0xa9ded6);
        }
        _=>return false
    }
    true
}

#[cfg(test)]
mod tests {
    use super::super::{aux_miniature,shape};
    use sparkshaft::ranged_conduit_next as range;
    #[test]
    fn next_conduits_use_distinct_native_silhouettes_and_nonempty_compact_icons() {
        let mut shapes=std::collections::BTreeSet::new();
        for i in 0..range::COUNT {
            let id=range::FIRST+i;
            let stamp=shape(id,0,0);
            let contour:Vec<_>=stamp.0.iter().map(|&p|p!=0).collect();
            assert!(shapes.insert(contour),"duplicate original silhouette");
            assert!(aux_miniature(id).unwrap().iter().any(|&r|r!=0));
        }
        assert_eq!(shapes.len(),range::COUNT);
    }
}
