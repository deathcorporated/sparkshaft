// SPDX-License-Identifier: GPL-3.0-only
//! Native profile stamps for the sixth auxiliary band.
use super::*;

pub(super) fn stamp(s: &mut Stamp, n: usize) -> bool {
    let (metal, rim, lit) = match n {
        0 => (0x665643, 0xad9867, 0xf4d993),
        1 => (0x3c5e69, 0x7ba4ad, 0xadf5e7),
        2 => (0x694f4a, 0xba8873, 0xf5bab2),
        3 => (0x546043, 0x8da366, 0xd0f196),
        4 => (0x684836, 0xbc8b65, 0xffcf97),
        5 => (0x5c5671, 0x9c91b4, 0xd2c6ff),
        6 => (0x49605d, 0x78ae9e, 0xb0f7bb),
        7 => (0x625347, 0xa98c73, 0xe6c4a4),
        _ => return false,
    };
    s.plate(-4, 1, 8, 5, metal, rim);
    s.line(4, 2, 1, 8, 4, STEEL);
    s.box_at(-1, 6, 3, 1, rim);
    match n {
        0 => {
            s.plate(1, -3, 17, 6, metal, rim);
            s.plate(14, -2, 14, 4, STEEL, EDGE);
            s.spindle(22, 0, 9, metal, rim);
            s.spindle(22, 0, 5, STEEL, lit);
            s.line(14, 3, 26, -5, 1, lit);
            s.box_at(23, 2, 2, 3, metal);
        }
        1 => {
            s.plate(1, -4, 14, 8, metal, rim);
            s.line(12, -1, 18, -6, 3, STEEL);
            s.line(12, 1, 18, 6, 3, STEEL);
            s.plate(17, -7, 13, 4, metal, rim);
            s.plate(17, 4, 13, 4, metal, rim);
            s.line(20, -5, 29, -5, 1, lit);
            s.line(20, 6, 29, 6, 1, lit);
        }
        2 => {
            s.plate(1, -3, 16, 7, metal, rim);
            s.line(13, 1, 20, -6, 5, metal);
            s.line(20, -6, 25, 1, 4, rim);
            s.plate(25, 0, 6, 4, STEEL, lit);
            s.line(6, 0, 19, -5, 1, lit);
        }
        3 => {
            s.plate(0, -2, 24, 5, metal, rim);
            s.line(12, -1, 16, -8, 2, rim);
            s.line(16, -8, 27, -5, 3, metal);
            s.line(27, -5, 30, -2, 2, lit);
            s.line(15, 2, 18, 6, 3, metal);
            s.line(18, 6, 26, 4, 2, rim);
        }
        4 => {
            s.plate(2, -5, 15, 10, metal, rim);
            s.plate(17, -3, 14, 7, STEEL, EDGE);
            for x in [5, 8, 11, 14] {
                s.line(x, 4, x + 2, -5, 1, lit);
            }
            s.plate(23, -5, 3, 11, metal, rim);
            s.box_at(28, -1, 3, 2, lit);
        }
        5 => {
            s.plate(0, -3, 18, 7, metal, rim);
            s.plate(18, -2, 13, 4, STEEL, EDGE);
            s.line(17, -8, 7, -4, 3, rim);
            s.line(17, -8, 21, -4, 2, metal);
            s.line(9, -4, 15, -7, 1, lit);
            s.plate(9, 1, 6, 4, metal, lit);
        }
        6 => {
            s.plate(0, -3, 23, 7, metal, rim);
            s.line(21, 0, 31, -9, 3, STEEL);
            s.line(21, 1, 31, 8, 2, STEEL);
            s.box_at(27, -8, 5, 2, lit);
            s.box_at(26, 6, 6, 2, lit);
            s.spindle(19, 1, 3, metal, lit);
        }
        7 => {
            s.plate(1, -4, 25, 8, metal, rim);
            s.plate(13, -5, 8, 10, STEEL, EDGE);
            s.plate(21, -2, 10, 4, metal, lit);
            s.spindle(26, -1, 3, STEEL, lit);
            s.line(3, -1, 18, -1, 1, lit);
            s.box_at(7, 4, 7, 2, rim);
        }
        _ => unreachable!(),
    }
    // Face-plate materials must remain distinct on the smallest native badge.
    // A contrasting weave and three thick rivets keep them above sample width.
    s.plate(3, -2, 8, 5, STEEL, rim);
    let clasp_x = 4 + (n % 3) as i32;
    s.box_at(clasp_x, -1, 2, 2, rim);
    s.box_at(clasp_x + 2, 0, 2, 2, lit);
    s.box_at(clasp_x + 4, 0, 1, 2, BOLT);
    s.micro(4 * Q, -7, 16, 1, rim);
    s.micro(5 * Q, 6, 14, 1, lit);
    true
}
