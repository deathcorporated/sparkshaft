// SPDX-License-Identifier: GPL-3.0-only
use super::Stamp;

pub(super) fn stamp(s: &mut Stamp, i: usize) -> bool {
    const STEEL: u32 = 0x4d6b79;
    const STEEL_EDGE: u32 = 0x9aaeb4;
    let (body, edge, glass) = match i {
        0 => (0x315453, 0x8bcea7, 0xdbffd5),
        1 => (0x8b5036, 0xe1ac70, 0xfde5a2),
        2 => (0x5a466e, 0xc5a3e8, 0xdce4ff),
        3 => (0x654d48, 0xf0b58b, 0xf4ead4),
        _ => return false,
    };
    match i {
        0 => {
            // Round flattened lantern, wire cage, and angled emergency grip.
            s.plate(-3, 1, 8, 5, STEEL, STEEL_EDGE);
            s.plate(4, -6, 11, 12, body, edge);
            s.spindle(9, 0, 5, body, edge);
            s.plate(7, -4, 5, 8, glass, edge);
            s.plate(16, -4, 5, 3, body, edge);
            s.plate(16, 2, 5, 3, body, edge);
            s.plate(21, -2, 8, 5, STEEL, STEEL_EDGE);
            s.box_at(23, -1, 4, 2, glass);
            for x in [27, 31, 35, 40] {
                s.micro(x, -14, 1, 26, STEEL);
                s.micro(x + 1, -14, 1, 3, STEEL_EDGE);
            }
        }
        1 => {
            // Lock plate, upper latch, asymmetrical bottom heavy gate carriage.
            s.plate(-3, -2, 9, 7, STEEL, STEEL_EDGE);
            s.plate(5, -5, 14, 11, body, edge);
            s.plate(10, -9, 8, 4, STEEL, edge);
            s.plate(16, 5, 5, 4, STEEL, STEEL_EDGE);
            s.plate(19, -3, 8, 7, STEEL, STEEL_EDGE);
            s.plate(27, -2, 4, 5, body, edge);
            for x in [9, 12, 15] {
                s.box_at(x, -2, 1, 4, glass);
            }
            for x in [29, 41, 53] {
                s.micro(x, -10, 2, 19, 0x754c3d);
            }
        }
        2 => {
            // Square survey stock above a visibly offset, ruler-like lower arm.
            s.plate(-1, -5, 8, 9, STEEL, STEEL_EDGE);
            s.plate(7, -5, 8, 7, body, edge);
            s.plate(12, -2, 17, 4, STEEL, edge);
            s.plate(10, 3, 13, 4, body, edge);
            s.plate(20, 6, 10, 2, STEEL, STEEL_EDGE);
            for x in [46, 53, 60, 67, 74] {
                s.micro(x, 12, 1, if x == 60 { 6 } else { 4 }, glass);
            }
            s.box_at(26, -1, 2, 2, glass);
        }
        _ => {
            // Two separate brass sight posts atop an open, elongated receiver.
            s.plate(-2, 1, 8, 5, STEEL, STEEL_EDGE);
            s.plate(4, -4, 10, 9, body, edge);
            s.plate(6, -9, 4, 4, STEEL, glass);
            s.plate(14, 0, 10, 3, STEEL, STEEL_EDGE);
            s.plate(22, -7, 4, 8, body, glass);
            s.plate(24, -3, 7, 5, STEEL, edge);
            s.plate(28, 3, 5, 4, body, edge);
            for x in [21, 34, 47, 60, 73] {
                s.micro(x, 12, 2, 3, glass);
            }
        }
    }
    for x in [13, 18, 23] {
        s.micro(x, 13, 1, 1, edge);
    }
    true
}
