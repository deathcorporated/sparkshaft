// SPDX-License-Identifier: GPL-3.0-only
//! Native reliefs for the fifth band. Each contour encodes the trajectory.
use super::*;
pub(super) fn stamp(s: &mut Stamp, n: usize) -> bool {
    let (base, frame, glow) = match n {
        0 => (0x3d6364, 0x7cb0a9, 0xbceed8),
        1 => (0x6d4b45, 0xb98973, 0xffc29c),
        2 => (0x674e3a, 0xbb9b62, 0xfacf7d),
        3 => (0x435f76, 0x87b2c0, 0xbce7e8),
        4 => (0x4d5676, 0x939fc7, 0xbdd3f6),
        5 => (0x48644c, 0x8bb17f, 0xcde5ad),
        6 => (0x635470, 0xaf91ba, 0xe2b8ec),
        7 => (0x655d4e, 0xbab093, 0xf4deab),
        _ => return false,
    };
    s.plate(-4, 2, 7, 5, base, frame);
    s.plate(-3, 5, 3, 3, STEEL, EDGE);
    match n {
        0 => {
            s.plate(1, -4, 12, 8, base, frame);
            s.plate(9, -2, 19, 5, STEEL, EDGE);
            s.spindle(15, -2, 7, base, frame);
            s.spindle(23, 2, 5, STEEL, glow);
            s.line(8, -5, 25, 5, 1, glow);
            s.box_at(13, -4, 4, 1, glow);
        }
        1 => {
            s.plate(3, -3, 26, 5, base, frame);
            s.plate(7, 2, 14, 3, STEEL, EDGE);
            for x in [10, 17, 24] {
                s.spindle(x, -4, 4, base, frame);
                s.box_at(x - 1, -5, 3, 2, glow);
            }
            s.box_at(20, 2, 9, 1, glow);
        }
        2 => {
            s.plate(1, -4, 17, 8, base, frame);
            s.plate(13, -2, 18, 5, STEEL, EDGE);
            for (x, y) in [(13, -3), (18, -5), (23, -7)] {
                s.line(x - 4, 5, x + 2, y, 3, base);
                s.box_at(x, y, 3, 1, glow);
            }
            s.box_at(27, -2, 4, 1, frame);
        }
        3 => {
            s.plate(2, -3, 15, 7, base, frame);
            s.plate(12, -3, 14, 6, STEEL, EDGE);
            s.line(15, -1, 29, -8, 4, frame);
            s.line(17, 1, 29, 8, 3, base);
            s.plate(27, -7, 4, 15, base, frame);
            s.box_at(28, -4, 2, 8, glow);
        }
        4 => {
            s.plate(1, -4, 15, 8, base, frame);
            s.plate(18, -2, 12, 4, STEEL, EDGE);
            s.line(12, -1, 20, -7, 4, frame);
            s.line(20, -7, 28, -7, 3, base);
            s.plate(25, -8, 4, 4, STEEL, frame);
            s.box_at(25, -6, 5, 1, glow);
            s.box_at(15, 1, 7, 1, glow);
        }
        5 => {
            s.plate(1, -4, 18, 7, base, frame);
            s.plate(18, -2, 13, 4, STEEL, EDGE);
            s.plate(17, -8, 6, 9, base, frame);
            s.plate(14, -9, 5, 3, STEEL, glow);
            s.box_at(18, -7, 2, 4, glow);
            s.box_at(27, -1, 4, 1, glow);
        }
        6 => {
            s.plate(1, -5, 16, 10, base, frame);
            s.spindle(15, 0, 6, STEEL, frame);
            s.line(19, 4, 28, -7, 5, base);
            s.plate(25, -8, 6, 5, STEEL, EDGE);
            s.line(21, 2, 29, -6, 1, glow);
            s.box_at(11, -2, 3, 4, frame);
        }
        7 => {
            s.plate(1, -2, 22, 5, base, frame);
            s.plate(8, -5, 8, 6, STEEL, EDGE);
            s.plate(18, -7, 7, 15, base, frame);
            s.line(23, -6, 29, -3, 2, frame);
            s.line(24, 7, 29, 3, 2, frame);
            s.box_at(26, -1, 4, 3, glow);
            s.box_at(13, -4, 3, 1, glow);
        }
        _ => unreachable!(),
    }
    s.micro(3 * Q, -7, 19, 1, frame);
    s.micro(5 * Q, 7, 14, 1, glow);
    true
}
