// SPDX-License-Identifier: GPL-3.0-only
//! Native conductor silhouettes; no reuse of existing weapons or FX textures.
use super::{EDGE, INK, Q, Stamp};
fn grip(s: &mut Stamp,hue:u32) {
    s.plate(-4,-1,10,7,hue,EDGE);
    s.line(3,3,-2,9,3,INK);
    s.line(2,3,-2,8,1,hue);
    s.micro(2*Q,4*Q,3,7,0x817681);
}
fn rivet(s:&mut Stamp,x:i32,y:i32,hue:u32) {
    s.micro(x*Q-2,y*Q-2,5,5,INK);
    s.micro(x*Q-1,y*Q-1,3,3,hue);
}
pub(super) fn stamp(s: &mut Stamp,i:usize) -> bool {
    match i {
        0 => {
            grip(s,0x947358);
            s.plate(6,-4,13,8,0x985246,0xe8a66d);
            s.disc(13,0,5,INK);
            s.disc(13,0,4,0x9d5442);
            s.disc(13,0,2,0xffcb85);
            s.line(17,-2,27,-8,2,0x985246);
            s.line(17,2,27,8,2,0x985246);
            s.line(19,-2,28,-7,1,0xffb26c);
            s.line(19,2,28,7,1,0xffb26c);
            s.plate(26,-9,4,19,0x78444b,0xf39362);
            s.micro(27*Q,-5*Q,3,40,0xfbc27f);
            rivet(s,10,0,0xffae6d);
        }
        1 => {
            grip(s,0x547785);
            s.plate(6,-5,11,11,0x417787,0xb8e9eb);
            s.line(10,-1,22,1,2,0x426474);
            for (y,ey) in [(-7,-3),(6,3)] {
                s.line(15,y,28,y,2,0x77bac4);
                s.line(27,y,30,ey,2,0x74c2ce);
                s.line(16,y-1,27,y-1,1,0xc7f6f3);
            }
            s.line(16,-5,22,-1,1,0x5793aa);
            s.line(16,5,22,1,1,0x5793aa);
            s.plate(10,-8,4,16,0x507b9c,0x8dcddd);
            rivet(s,12,2,0xcfeced);
            rivet(s,19,7,0xcfeced);
        }
        2 => {
            grip(s,0x71664e);
            s.plate(6,-4,18,7,0x826c51,0xecce96);
            s.line(7,3,15,8,2,0xa6694d);
            s.line(14,8,24,3,2,0xa6694d);
            s.line(12,-7,18,-9,3,0x84544a);
            s.line(17,-9,23,-5,3,0x84544a);
            s.plate(21,-7,6,15,0x9b724d,0xf2c781);
            s.plate(25,-4,4,9,0x634b4b,0xf5b58b);
            s.box_at(23,-5,2,11,INK);
            s.micro(23*Q+1,-4*Q,4,7*Q,0xf4c06c);
            rivet(s,18,-3,0xffa17a);
            rivet(s,18,2,0xffa17a);
        }
        3 => {
            grip(s,0x6e5877);
            s.plate(5,-4,16,8,0x64516e,0xd9a5cf);
            s.disc(12,-7,5,INK);
            s.disc(12,-7,4,0x9881b3);
            s.disc(12,-7,2,0x593f79);
            s.disc(18,6,4,INK);
            s.disc(18,6,3,0xa991bf);
            s.disc(18,6,1,0xf0c7e0);
            s.line(16,-7,25,-4,1,0xca86c8);
            s.line(19,1,25,-4,2,0x976da2);
            s.line(24,-4,30,-2,2,0xa479af);
            s.line(30,-2,28,4,2,0xce94cf);
            s.line(28,4,24,3,2,0xce94cf);
            s.line(24,3,25,0,1,0xefb2db);
            rivet(s,19,0,0xeecbfd);
        }
        _=>return false,
    }
    true
}

#[cfg(test)]
mod tests {
    use super::super::aux_miniature;
    use sparkshaft::ranged_spell_conduit as conduit;
    #[test]
    fn conduits_have_distinct_nonempty_inventory_and_muted_icon_glyphs() {
        let mini:std::collections::BTreeSet<_>=(0..conduit::COUNT).map(|i| {
            let rows=aux_miniature(conduit::FIRST+i).unwrap();
            assert!(rows.iter().any(|&r|r!=0));
            rows
        }).collect();
        assert_eq!(mini.len(),conduit::COUNT);
    }
}
