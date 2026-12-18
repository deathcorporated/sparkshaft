// SPDX-License-Identifier: GPL-3.0-only
use super::*;

pub(super) fn spec(i: usize) -> Spec {
    let hues = [
        (0x6e5947, 0xaeb78c, 0xf7e3a1),
        (0x3e777d, 0x9fc1b7, 0xdcf0de),
        (0x565077, 0xac9fc5, 0xe3ccf6),
        (0x794739, 0xc28668, 0xffda9e),
        (0x51566b, 0xaaa5c3, 0xdbcafa),
        (0x657a59, 0xb0bc7f, 0xe8e5b5),
        (0x896038, 0xd3a476, 0xffd19b),
        (0x4e687d, 0x91b6bf, 0xc6edea),
    ];
    let (a, b, c) = hues[i];
    Spec(Form::Storm(i), a, b, c)
}
pub(super) fn carve(s: &mut Stamp, i: usize, base: u32, hi: u32, glow: u32) {
    match i {
        0 => {
            s.plate(5, -5, 13, 9, base, hi);
            s.disc(19, -2, 8, INK);
            s.disc(19, -2, 6, base);
            s.disc(19, -2, 4, glow);
            s.line(15, -6, 23, 2, 2, STEEL);
            s.line(15, 2, 23, -6, 2, STEEL);
            s.plate(26, -5, 3, 8, STEEL, EDGE);
        }
        1 => {
            s.plate(5, -3, 20, 5, base, hi);
            s.plate(11, 1, 5, 8, STEEL, EDGE);
            s.disc(13, 9, 4, hi);
            s.disc(13, 9, 2, glow);
            s.line(19, -2, 24, -6, 3, STEEL);
            s.plate(23, -7, 6, 3, hi, glow);
        }
        2 => {
            s.plate(5, -6, 23, 11, base, hi);
            for k in [8, 14, 21] {
                s.plate(k, -8, 3, 14, STEEL, EDGE);
                s.box_at(k, -2, 2, 2, glow);
            }
            s.plate(25, -2, 5, 4, hi, glow);
        }
        3 => {
            s.plate(4, -5, 18, 10, base, hi);
            s.line(12, -3, 20, -9, 3, STEEL);
            s.line(12, 3, 19, 6, 3, hi);
            s.plate(19, -10, 7, 4, STEEL, EDGE);
            for i in 0..3 {
                s.line(22 + i * 2, -3 + i, 29, -6 + i, 1, glow);
            }
        }
        4 => {
            s.plate(3, -3, 17, 7, base, hi);
            s.spindle(19, 0, 8, base, glow);
            s.line(18, -6, 26, -8, 3, STEEL);
            s.line(17, 6, 25, 8, 2, STEEL);
            s.box_at(26, 0, 3, 3, hi);
        }
        5 => {
            s.plate(3, -4, 14, 8, base, hi);
            s.line(12, -3, 25, -7, 2, STEEL);
            s.line(12, 3, 25, 7, 2, STEEL);
            for y in [-8, 6] {
                s.plate(20, y, 9, 3, hi, glow);
            }
        }
        6 => {
            s.plate(6, -7, 16, 13, base, hi);
            s.spindle(12, -6, 4, STEEL, glow);
            s.line(12, -6, 13, -9, 1, glow);
            s.plate(21, -2, 8, 5, STEEL, EDGE);
            s.plate(17, 5, 5, 4, base, hi);
        }
        7 => {
            s.plate(4, -5, 17, 10, base, hi);
            s.line(17, -6, 26, -8, 4, STEEL);
            s.line(26, -8, 28, -2, 3, hi);
            s.line(28, -1, 26, 5, 3, STEEL);
            s.line(26, 5, 19, 7, 3, hi);
            s.box_at(18, 5, 3, 4, glow);
        }
        _ => unreachable!(),
    }
}
