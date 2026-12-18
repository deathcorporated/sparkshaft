// SPDX-License-Identifier: GPL-3.0-only
//! Fourth-band original brass fittings, bolts and colored relief geometry.
use super::*;
pub(super) fn stamp(s: &mut Stamp, i: usize) -> bool {
    let (base, frame, g) = match i {
        0 => (0x664f42, 0x9f9280, 0xffd48a),
        1 => (0x60414b, 0xb08b78, 0xffc9a8),
        2 => (0x335750, 0x7db0a8, 0xc0f6d3),
        3 => (0x465a75, 0x8bacc8, 0xbbd9fd),
        4 => (0x576346, 0xa9b285, 0xe4f4a4),
        5 => (0x5d4757, 0xb28daa, 0xf6bedf),
        6 => (0x3a596d, 0x789dac, 0xb6eef4),
        7 => (0x575176, 0xa499c9, 0xe1d3ff),
        _ => return false,
    };
    s.plate(-3, 0, 9, 5, base, frame);
    s.plate(-3, 4, 4, 4, STEEL, EDGE);
    match i {
        0 => {
            s.plate(3, -4, 13, 8, base, frame);
            s.spindle(11, 0, 5, STEEL, g);
            s.line(14, 0, 26, -8, 4, frame);
            s.line(14, 0, 28, 6, 4, base);
            s.plate(24, -9, 5, 3, STEEL, EDGE);
            s.plate(26, 5, 4, 4, STEEL, g);
            s.box_at(21, -4, 4, 1, g);
            s.box_at(25, 4, 3, 1, g);
        }
        1 => {
            s.plate(1, -3, 16, 7, base, frame);
            s.plate(19, -3, 9, 6, STEEL, EDGE);
            s.spindle(10, -4, 6, base, frame);
            s.spindle(17, 4, 4, base, g);
            s.line(5, -3, 22, 0, 1, g);
            s.box_at(25, -1, 4, 2, g);
        }
        2 => {
            s.plate(2, -2, 18, 6, base, frame);
            s.plate(7, 2, 11, 4, STEEL, EDGE);
            s.line(14, -3, 30, -8, 5, frame);
            s.line(17, 3, 29, 6, 3, base);
            s.line(18, -3, 30, -7, 1, g);
            s.box_at(28, 5, 3, 2, g);
            s.spindle(15, 1, 3, base, g);
        }
        3 => {
            s.plate(5, -3, 19, 7, base, frame);
            s.plate(10, -7, 8, 4, STEEL, EDGE);
            s.spindle(20, -2, 7, base, frame);
            s.line(13, 1, 24, -7, 3, frame);
            s.plate(26, -1, 5, 3, STEEL, g);
            s.box_at(16, -7, 2, 2, g);
        }
        4 => {
            s.plate(3, -6, 19, 12, base, frame);
            s.plate(21, -2, 8, 6, STEEL, EDGE);
            for x in [8, 12, 16, 20] {
                s.line(x, -7, x - 3, 6, 2, frame);
                s.box_at(x, -6, 1, 2, g);
            }
            s.micro(17 * Q, -6, 13, 2, g);
        }
        5 => {
            s.plate(1, -4, 19, 8, base, frame);
            s.line(14, -5, 25, -8, 5, STEEL);
            s.line(14, 5, 25, 8, 5, base);
            s.plate(25, -8, 4, 3, frame, g);
            s.plate(25, 6, 4, 3, frame, g);
            s.spindle(14, -2, 4, base, g);
        }
        6 => {
            s.plate(2, -2, 18, 5, base, frame);
            s.plate(6, -7, 23, 4, STEEL, EDGE);
            s.plate(10, 4, 20, 4, base, frame);
            s.plate(14, -8, 6, 5, base, frame);
            s.plate(21, 3, 6, 5, STEEL, g);
            s.line(9, -7, 26, 7, 1, g);
            s.box_at(25, -6, 4, 1, g);
        }
        7 => {
            s.plate(2, -4, 18, 7, base, frame);
            s.line(9, -5, 28, -7, 3, frame);
            s.spindle(14, -4, 4, STEEL, g);
            s.plate(15, 2, 15, 2, STEEL, EDGE);
            s.line(23, -8, 28, -5, 2, base);
            s.box_at(28, -7, 3, 2, g);
            s.box_at(21, -6, 2, 1, g);
        }
        _ => unreachable!(),
    }
    s.micro(3 * Q, -5, 17, 1, frame);
    s.micro(5 * Q, 4, 13, 1, g);
    true
}
