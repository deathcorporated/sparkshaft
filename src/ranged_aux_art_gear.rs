// SPDX-License-Identifier: GPL-3.0-only
//! Native original texturing for eight clockwork auxiliary gear profiles.
use super::*;

pub(super) fn stamp(s: &mut Stamp, n: usize) -> bool {
    let (dark, trim, lamp) = match n {
        0 => (0x735543, 0xd4a16d, 0xf0e6a8),
        1 => (0x4b536d, 0xa899ca, 0xe7cffa),
        2 => (0x365f59, 0x8bbfac, 0xd4efc3),
        3 => (0x654b59, 0xca8d9a, 0xf6baa2),
        4 => (0x415c74, 0x88bbc9, 0xc9eef9),
        5 => (0x695847, 0xcbb288, 0xfce2ad),
        6 => (0x425c65, 0x6ba7b7, 0xc0e4ef),
        7 => (0x555776, 0x929bc9, 0xc8dafa),
        _ => return false,
    };
    // Nominal hand grip, then a different functional silhouette and detail.
    s.plate(-4, 1, 7, 5, dark, trim);
    s.plate(-2, 5, 3, 4, STEEL, EDGE);
    match n {
        0 => {
            s.spindle(9, -1, 7, dark, trim);
            s.plate(15, -4, 7, 9, STEEL, EDGE);
            s.plate(21, -7, 6, 5, dark, trim);
            s.plate(21, 3, 8, 4, dark, trim);
            for x in [8, 14, 20] {
                s.box_at(x, -2, 1, 3, lamp);
            }
            s.line(7, 4, 26, 0, 1, lamp);
        }
        1 => {
            s.plate(1, -3, 18, 7, dark, trim);
            s.line(13, -6, 28, 7, 5, STEEL);
            s.line(13, 7, 28, -7, 4, trim);
            s.line(15, -6, 29, 6, 1, lamp);
            s.spindle(21, 0, 3, dark, lamp);
            s.plate(28, -1, 3, 3, dark, trim);
        }
        2 => {
            s.plate(2, -5, 15, 8, dark, trim);
            s.plate(7, 2, 13, 5, STEEL, EDGE);
            s.plate(16, -7, 6, 5, dark, trim);
            s.plate(22, -4, 6, 5, dark, trim);
            s.box_at(12, 5, 3, 3, lamp);
            s.box_at(23, -4, 3, 1, lamp);
            s.line(15, 4, 27, 1, 1, trim);
        }
        3 => {
            s.plate(4, -4, 17, 8, dark, trim);
            s.plate(15, -8, 6, 5, STEEL, EDGE);
            s.plate(19, 4, 6, 5, STEEL, EDGE);
            s.line(17, -4, 30, -7, 3, trim);
            s.line(20, 1, 29, 5, 3, dark);
            s.box_at(19, -7, 2, 2, lamp);
            s.box_at(25, 4, 4, 1, lamp);
        }
        4 => {
            s.plate(3, -3, 21, 6, dark, trim);
            s.plate(15, -7, 12, 4, STEEL, EDGE);
            s.spindle(20, -5, 4, dark, lamp);
            s.box_at(19, -9, 2, 1, lamp);
            s.plate(25, -2, 6, 4, STEEL, EDGE);
            s.line(6, 4, 21, 0, 2, trim);
        }
        5 => {
            s.plate(1, -4, 14, 7, dark, trim);
            s.plate(15, -3, 13, 5, dark, trim);
            s.line(8, -7, 25, -7, 2, STEEL);
            s.line(8, 5, 29, 2, 3, STEEL);
            for x in [9, 13, 17, 21, 25] {
                s.box_at(x, -8, 2, 2, trim);
            }
            s.box_at(19, 3, 8, 1, lamp);
        }
        6 => {
            s.plate(2, -3, 17, 7, dark, trim);
            s.plate(18, -8, 5, 12, dark, trim);
            s.plate(24, -6, 3, 13, STEEL, EDGE);
            s.line(17, 5, 24, 8, 3, trim);
            s.line(24, 8, 30, 4, 3, trim);
            s.box_at(23, 6, 3, 1, lamp);
            s.box_at(24, -6, 3, 2, lamp);
        }
        7 => {
            s.plate(1, -2, 16, 6, dark, trim);
            s.spindle(14, -3, 6, dark, trim);
            s.plate(18, -6, 9, 10, STEEL, EDGE);
            s.line(20, 2, 29, -9, 4, dark);
            s.line(23, 4, 31, 1, 3, trim);
            s.box_at(13, -4, 3, 2, lamp);
            s.box_at(26, -7, 2, 1, lamp);
        }
        _ => unreachable!(),
    }
    s.micro(4 * Q, -6, 24, 1, trim);
    s.micro(6 * Q, 3, 17, 2, lamp);
    true
}
