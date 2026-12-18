// SPDX-License-Identifier: GPL-3.0-only
//! Recessed spring, pendulum, hoist, shunt, indexed pin, and weighted shoe.
use super::*;
pub(super) fn stamp(s: &mut Stamp, n: usize) -> bool {
    let (iron, trim, lamp) = match n {
        0 => (0x635347, 0xa88b72, 0xffc39b),
        1 => (0x494d6c, 0x8791c8, 0xd6ceff),
        2 => (0x744f42, 0xb78467, 0xffba92),
        3 => (0x615841, 0xa49d69, 0xf9df9f),
        4 => (0x47604c, 0x7fb38d, 0xbef5a9),
        5 => (0x3f5a66, 0x699aaa, 0x9cf1f1),
        _ => return false,
    };
    s.plate(-4, 1, 9, 6, iron, trim);
    s.plate(1, -3, 13, 8, iron, trim);
    s.line(6, 3, 3, 8, 4, STEEL);
    match n {
        0 => {
            s.plate(11, -2, 19, 5, STEEL, EDGE);
            s.plate(17, -5, 8, 11, iron, trim);
            for j in 0..4 {
                s.line(12 + j * 3, 4, 16 + j * 3, -5, 1, lamp);
            }
            s.plate(28, -3, 4, 6, iron, lamp);
            s.box_at(3, -2, 4, 1, trim);
        }
        1 => {
            s.plate(12, -4, 19, 4, STEEL, trim);
            s.spindle(25, -2, 4, iron, lamp);
            s.line(24, 1, 28, 7, 2, trim);
            s.plate(24, 6, 7, 4, iron, lamp);
            s.line(16, 1, 14, 4, 2, trim);
            s.box_at(13, 3, 3, 2, lamp);
        }
        2 => {
            s.plate(11, -2, 19, 6, STEEL, EDGE);
            s.spindle(17, -1, 6, iron, trim);
            s.spindle(17, -1, 3, STEEL, lamp);
            s.line(19, -3, 27, -6, 1, lamp);
            s.line(22, 1, 29, 7, 4, iron);
            s.plate(27, 4, 4, 5, STEEL, trim);
        }
        3 => {
            s.plate(9, -4, 23, 8, iron, trim);
            s.line(19, 0, 25, -7, 3, STEEL);
            s.line(19, 0, 25, 7, 3, STEEL);
            s.line(25, -7, 31, -5, 1, lamp);
            s.line(25, 7, 31, 5, 1, lamp);
            s.plate(17, -1, 9, 4, STEEL, EDGE);
        }
        4 => {
            s.plate(11, -2, 19, 4, STEEL, EDGE);
            s.plate(19, -8, 5, 17, iron, trim);
            s.plate(23, -5, 4, 12, STEEL, EDGE);
            s.box_at(20, -5, 2, 8, lamp);
            s.line(27, -3, 31, 0, 2, trim);
            s.line(27, 3, 31, 0, 2, iron);
        }
        5 => {
            s.plate(9, -2, 20, 5, STEEL, EDGE);
            s.plate(13, -5, 14, 9, iron, trim);
            s.line(16, 2, 20, 8, 4, trim);
            s.plate(18, 6, 14, 3, iron, EDGE);
            s.plate(27, -4, 4, 7, STEEL, lamp);
            s.line(24, 7, 30, 7, 1, lamp);
        }
        _ => unreachable!(),
    }
    s.plate(4, -1, 7, 4, STEEL, trim);
    s.box_at(5 + (n % 3) as i32, 0, 2, 2, trim);
    s.box_at(9, 0, 2, 2, lamp);
    s.box_at(7, 1, 1, 2, BOLT);
    true
}
