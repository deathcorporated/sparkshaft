// SPDX-License-Identifier: GPL-3.0-only
//! Original machine silhouettes for the expanded mine population.
use sparkshaft::{bestiary, bestiary_boss};

use crate::hi_actors::{Ink, OUTLINE};
const DARK: u32 = OUTLINE;
const GOLD: u32 = 0xffc478;
const ICE: u32 = 0xa2e5df;
const LIGHT: u32 = 0xffe6bc;
const STEEL: u32 = 0x4d6376;

fn mix(a: u32, b: u32, n: u32, d: u32) -> u32 {
    let c = |shift: u32| ((((a >> shift) & 255) * (d - n) + ((b >> shift) & 255) * n) / d) << shift;
    c(16) | c(8) | c(0)
}
struct Sprite<'a> {
    ink: Ink<'a>,
    color: u32,
    lamp: u32,
}
impl Sprite<'_> {
    fn p(&mut self, x: i32, y: i32, c: u32) {
        self.ink.oval(x * 4 + 1, y * 4 + 1, 2, 2, c);
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        self.ink.r(x * 4, y * 4, w * 4, h * 4, c);
    }
    fn line(&mut self, x: i32, y: i32, tx: i32, ty: i32, c: u32) {
        self.ink
            .line((x * 4 + 1, y * 4 + 1), (tx * 4 + 1, ty * 4 + 1), 3, c);
    }
    fn bevel(&mut self, x: i32, y: i32, w: i32, h: i32, metal: u32) {
        let (x, y, w, h) = (x * 4, y * 4, w * 4, h * 4);
        let edge = 5.min(h / 3).min(w / 3);
        self.ink.poly(
            &[
                (x, y + edge),
                (x + edge, y),
                (x + w - edge, y),
                (x + w, y + edge),
                (x + w, y + h - edge),
                (x + w - edge, y + h),
                (x + edge, y + h),
                (x, y + h - edge),
            ],
            DARK,
        );
        let rim = mix(metal, LIGHT, 3, 7);
        let mid = mix(metal, STEEL, 1, 3);
        let dark = mix(metal, DARK, 2, 3);
        self.ink.poly(
            &[
                (x + 2, y + edge + 1),
                (x + edge + 1, y + 2),
                (x + w - edge - 1, y + 2),
                (x + w - 2, y + edge + 1),
                (x + w - 2, y + h - edge),
                (x + w - edge, y + h - 2),
                (x + edge, y + h - 2),
                (x + 2, y + h - edge),
            ],
            mid,
        );
        self.ink.poly(
            &[
                (x + 2, y + edge + 1),
                (x + edge + 1, y + 2),
                (x + w - edge - 1, y + 2),
                (x + w - 3, y + edge),
                (x + edge, y + edge + 1),
                (x + 2, y + h - edge),
            ],
            rim,
        );
        self.ink.poly(
            &[
                (x + w - 3, y + edge),
                (x + w - 2, y + h - edge),
                (x + w - edge, y + h - 2),
                (x + edge, y + h - 2),
                (x + 3, y + h - edge),
                (x + w - edge - 3, y + h - edge - 3),
            ],
            dark,
        );
        if w >= 24 && h >= 16 {
            for dx in [edge + 3, w - edge - 3] {
                self.ink.oval(x + dx, y + h - 7, 2, 2, DARK);
                self.ink.p(x + dx - 1, y + h - 8, rim);
            }
            self.ink.line(
                (x + edge + 2, y + edge + 1),
                (x + w - edge - 5, y + edge + 1),
                1,
                mix(rim, LIGHT, 2, 5),
            );
        }
    }
    fn plate(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.bevel(x, y, w, h, self.color);
    }
    fn ball(&mut self, x: i32, y: i32, r: i32) {
        let (x, y, r) = (x * 4 + 1, y * 4 + 1, r * 4);
        self.ink.oval(x, y, r, r, DARK);
        self.ink
            .oval(x, y, r - 2, r - 2, mix(self.color, DARK, 1, 2));
        self.ink.oval(x - 2, y - 3, r - 4, r - 5, self.color);
        self.ink
            .oval(x - 4, y - 5, r / 2, r / 3, mix(self.color, LIGHT, 2, 5));
        self.ink
            .line((x - r / 4, y - r / 2), (x + 1, y - r / 2 - 1), 1, LIGHT);
    }
    fn eye(&mut self, x: i32, y: i32, w: i32) {
        let (x, y, w) = (x * 4, y * 4, w * 4);
        self.ink.poly(
            &[
                (x - 3, y + 3),
                (x + 1, y - 4),
                (x + w + 2, y - 4),
                (x + w + 4, y + 1),
                (x + w, y + 9),
                (x, y + 9),
            ],
            DARK,
        );
        self.ink.poly(
            &[
                (x + 1, y + 4),
                (x + 4, y),
                (x + w, y),
                (x + w - 2, y + 5),
                (x + 2, y + 6),
            ],
            self.lamp,
        );
        self.ink.line((x + 5, y + 1), (x + w - 4, y + 1), 1, LIGHT);
        for k in (x + 8..x + w).step_by(9) {
            self.ink.line((k, y), (k - 2, y + 7), 1, 0x77514b);
        }
    }
    fn iron(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.bevel(x, y, w, h, STEEL);
    }
    fn star(&mut self, x: i32, y: i32, c: u32) {
        let (x, y) = (x * 4, y * 4);
        self.ink.poly(
            &[
                (x, y - 8),
                (x + 2, y - 2),
                (x + 8, y),
                (x + 2, y + 2),
                (x, y + 8),
                (x - 2, y + 2),
                (x - 8, y),
                (x - 2, y - 2),
            ],
            c,
        );
        self.ink.oval(x, y, 2, 2, LIGHT);
    }
    fn ticks(&mut self, r: i32, c: u32) {
        for k in [-1, 1] {
            self.rect(k * r - 1, -1, 3, 2, c);
            self.rect(-1, k * r - 1, 2, 3, c);
        }
    }
}
fn mob_body(s: &mut Sprite<'_>, brain: u8, tick: u32) {
    let hips = (tick / 7 % 2) as i32;
    match brain {
        0 => {
            // Grappling tongs: narrow visor and two lowered jaws.
            for k in [-1, 1] {
                s.iron(k * 7 - 2, 0, 4, 8);
                s.rect(k * 8 - 1, 5, 3, 3, s.color);
            }
            s.plate(-6, -5, 13, 11);
            s.eye(-3, -2, 7);
            s.iron(-4, 6, 3, 3 + hips);
            s.iron(2, 6, 3, 4 - hips);
        }
        1 => {
            // Instrument on a square planted base.
            s.iron(-8, 3, 17, 5);
            s.plate(-6, -7, 13, 12);
            s.ball(0, -2, 4);
            s.eye(-1, -3, 3);
            s.rect(-9, 0, 3, 3, STEEL);
            s.rect(7, 0, 3, 3, STEEL);
        }
        2 => {
            // Chisel ahead of narrow tracks.
            s.iron(-6, 1, 5, 8);
            s.iron(2, 1, 5, 8);
            s.ink.poly(
                &[
                    (-24, -15),
                    (-14, -24),
                    (-8, -28),
                    (0, -42),
                    (11, -27),
                    (22, -19),
                    (23, -11),
                    (-24, -10),
                ],
                DARK,
            );
            s.ink.poly(
                &[
                    (-19, -16),
                    (-12, -22),
                    (-6, -27),
                    (0, -38),
                    (9, -26),
                    (19, -18),
                    (19, -14),
                    (-19, -14),
                ],
                s.color,
            );
            s.ink.poly(
                &[(-15, -19), (-6, -27), (0, -38), (5, -28), (-1, -18)],
                mix(s.color, LIGHT, 3, 7),
            );
            s.ink.line((-11, -16), (13, -17), 2, STEEL);
            s.plate(-4, -3, 9, 10);
            s.eye(-1, -1, 3);
        }
        3 => {
            // Tall shutters protect a furnace grille.
            s.iron(-9, -7, 5, 16);
            s.iron(5, -7, 5, 16);
            s.plate(-5, -6, 11, 14);
            s.eye(-3, -3, 7);
            for k in [-2, 0, 2] {
                s.rect(k, 2, 1, 4, STEEL);
            }
        }
        4 => {
            // Compact orb with moment wheels.
            s.ball(0, 0, 7);
            s.eye(-2, -1, 5);
            let d = if hips == 0 { 2 } else { -2 };
            s.ball(-8, d, 3);
            s.ball(8, -d, 3);
        }
        5 => {
            // Six-footed slag crab.
            for d in [-5, 0, 5] {
                for k in [-1, 1] {
                    s.line(k * 3, d, k * (9 - (d != 0) as i32), d + 2, DARK);
                    s.p(k * 8, d + 2, STEEL);
                }
            }
            s.plate(-6, -5, 13, 10);
            s.eye(-4, -3, 9);
            s.plate(-4, 2, 9, 8);
        }
        6 => {
            // Beveled side wings suggest flanking lanes.
            s.ink.poly(
                &[
                    (-48, -14),
                    (-26, -6),
                    (-16, -22),
                    (18, -22),
                    (30, -9),
                    (48, -18),
                    (44, 9),
                    (33, 23),
                    (15, 19),
                    (-17, 20),
                    (-34, 24),
                    (-46, 12),
                ],
                DARK,
            );
            s.ink.poly(
                &[
                    (-44, -8),
                    (-25, -3),
                    (-13, -19),
                    (16, -19),
                    (27, -6),
                    (44, -13),
                    (41, 8),
                    (32, 20),
                    (15, 16),
                    (-17, 17),
                    (-33, 21),
                    (-43, 11),
                ],
                s.color,
            );
            s.ink.poly(
                &[
                    (-42, -7),
                    (-24, -2),
                    (-13, -18),
                    (-8, -13),
                    (-22, 12),
                    (-33, 16),
                ],
                mix(s.color, LIGHT, 2, 5),
            );
            s.ink.line((18, -16), (36, 12), 2, mix(s.color, DARK, 1, 2));
            s.plate(-4, -5, 9, 12);
            s.eye(-2, -1, 5);
            s.rect(-10, 2, 3, 3, STEEL);
            s.rect(8, 2, 3, 3, STEEL);
        }
        7 => {
            // Bent pipe over a boiler pedestal.
            s.iron(-8, 4, 17, 6);
            s.ball(0, 1, 7);
            s.plate(-3, -9, 7, 9);
            s.plate(-4, -9, 9, 3);
            s.eye(-3, 1, 7);
            s.p(4, -8, LIGHT);
            s.p(-4, -8, LIGHT);
        }
        8 => {
            // Thread shuttle: long diagonal tail.
            s.line(-9, 5, 8, -5, DARK);
            s.line(-8, 6, 9, -4, s.color);
            s.ball(0, 0, 5);
            s.eye(-2, 0, 5);
            s.plate(-9, 3, 5, 4);
            s.plate(5, -6, 5, 4);
        }
        _ => {
            // Ground hatch lifts before the ambush.
            s.plate(-9, 1, 19, 7);
            s.iron(-6, -1, 13, 3);
            s.plate(-4, -5 - hips, 9, 9 + hips);
            s.eye(-2, -2 - hips, 5);
            s.p(-6, 6, GOLD);
            s.p(6, 6, GOLD);
        }
    }
}
fn trick(s: &mut Sprite<'_>, id: u8, armed: bool, tick: u32) {
    // All five equipment families have a silhouette, not merely a different paint color.
    let rim = if armed {
        GOLD
    } else {
        mix(s.color, LIGHT, 2, 5)
    };
    let swing = if armed { 7 } else { 0 };
    match id {
        0 => {
            // offset pneumatic chimney, open mouth when charged
            s.ink.line((-22, -31), (-12, -10), 7, DARK);
            s.ink.line((-23, -29), (-13, -12), 3, STEEL);
            s.ink.poly(
                &[
                    (-27, -27),
                    (-25, -43 - swing),
                    (-30, -45 - swing),
                    (-27, -51 - swing),
                    (-15, -52 - swing),
                    (-11, -48 - swing),
                    (-13, -43 - swing),
                    (-18, -41 - swing),
                    (-16, -28),
                ],
                DARK,
            );
            s.ink.line((-23, -30), (-21, -45 - swing), 4, rim);
            s.ink.r(-26, -49 - swing, 11, 3, STEEL);
            s.ink.p(-24, -48 - swing, LIGHT);
        }
        1 => {
            // fins on opposite running shoes
            for sign in [-1, 1] {
                s.ink.line((sign * 11, 14), (sign * 23, 33), 8, DARK);
                s.ink.line((sign * 12, 15), (sign * 23, 32), 3, STEEL);
                s.ink.poly(
                    &[
                        (sign * 19, 28),
                        (sign * 31, 24),
                        (sign * (46 + swing), 38),
                        (sign * 43, 45),
                        (sign * 26, 44),
                    ],
                    DARK,
                );
                s.ink.poly(
                    &[
                        (sign * 23, 29),
                        (sign * 32, 28),
                        (sign * (43 + swing), 38),
                        (sign * 38, 41),
                        (sign * 27, 40),
                    ],
                    STEEL,
                );
                s.ink
                    .line((sign * 34, 32), (sign * (40 + swing), 38), 2, rim);
            }
        }
        2 => {
            // horizontal receiver on a visible folded linkage
            for k in [-1, 1] {
                s.ink.line((k * 18, -37), (k * 12, -20), 5, DARK);
                s.ink.line((k * 17, -36), (k * 11, -20), 2, STEEL);
            }
            s.ink.poly(
                &[
                    (-25, -39),
                    (-21, -45),
                    (12, -47),
                    (16, -52 - swing),
                    (24, -52 - swing),
                    (26, -39),
                    (15, -34),
                    (-23, -35),
                ],
                DARK,
            );
            s.ink.poly(
                &[
                    (-21, -40),
                    (13, -44),
                    (18, -49 - swing),
                    (23, -49 - swing),
                    (23, -40),
                    (13, -37),
                    (-20, -37),
                ],
                rim,
            );
            for j in [0, 5, 10, 15] {
                s.ink.line((-13 + j, -40), (j - 14, -36), 1, DARK);
            }
        }
        3 => {
            // two floating heat bulbs
            for (sign, lift) in [(-1, 0), (1, 3)] {
                let x = sign * (28 + swing);
                let y = -41 - lift - (armed && tick / 4 % 2 == 1) as i32 * 3;
                s.ink.oval(x, y, 8, 9, DARK);
                s.ink.oval(x - 1, y - 1, 5, 6, rim);
                s.ink.oval(x - 2, y - 3, 2, 2, LIGHT);
                s.ink.line((x, y + 7), (sign * 16, -14), 3, STEEL);
            }
        }
        _ => {
            // sprawled antennae
            for sign in [-1, 1] {
                let end = sign * (45 + swing);
                s.ink.line((sign * 14, -13), (sign * 34, -36), 4, DARK);
                s.ink.line((sign * 34, -36), (end, -50), 4, DARK);
                s.ink.line((sign * 25, -27), (end, -50), 2, rim);
                s.ink.oval(end, -50, 3, 3, LIGHT);
            }
        }
    }
}
fn boss_body(s: &mut Sprite<'_>, id: u8, phase: bool, tick: u32) {
    let step = ((tick / 7) % 3) as i32;
    match id {
        0 => {
            // Tall capped columns.
            s.plate(-14, -7, 29, 17);
            s.plate(-10, -13, 21, 19);
            for k in [-1, 1] {
                s.plate(k * 12 - 3, -13, 6, 20);
                s.rect(k * 12 - 2, -15, 4, 2, s.lamp);
            }
            s.eye(-6, -6, 13);
            s.plate(-3, -17, 7, 5);
        }
        1 => {
            // Asymmetric flywheel rivets.
            s.iron(-14, 4, 29, 8);
            s.ball(-8, 1, 9);
            s.ball(8, -1, 10);
            s.eye(-5, -4, 11);
            s.plate(-5, -11, 11, 7);
            s.star(-8 + step, 3, s.lamp);
            s.star(8 - step, 3, s.lamp);
        }
        2 => {
            // Lateral pennants framing a mask.
            s.plate(-9, -12, 19, 22);
            s.ball(0, -6, 8);
            s.eye(-4, -7, 9);
            for k in [-1, 1] {
                s.line(k * 5, -1, k * 15, 11, DARK);
                s.line(k * 5, 0, k * 14, 11, s.color);
                s.plate(k * 9 - 3, 3, 6, 7);
                s.rect(k * 13 - 2, 10, 5, 3, s.color);
            }
            s.rect(-4, -16, 9, 3, s.lamp);
        }
        3 => {
            // Wide box carriage and turning wheels.
            for k in [-1, 1] {
                s.ball(k * 11, 7, 6);
                s.star(k * 11, 7, s.lamp);
            }
            s.plate(-15, -7, 31, 15);
            s.plate(-10, -12, 21, 11);
            s.eye(-7, -3, 15);
            s.plate(-12, -15, 5, 7);
            s.plate(8, -15, 5, 7);
        }
        4 => {
            // Twin tuning forks and a central core.
            s.plate(-11, -5, 23, 16);
            s.ball(0, -2, 7);
            s.eye(-4, -2, 9);
            for k in [-1, 1] {
                s.plate(k * 12 - 3, -12, 7, 14);
                s.rect(k * 12, -12, 2, 9, DARK);
                s.p(k * 13, -11 + step, s.lamp);
            }
        }
        5 => {
            // Broken crystal crown.
            for k in [-1, 1] {
                s.line(k * 2, -8, k * 12, -15, s.color);
                s.line(k * 11, -15, k * 15, -4, LIGHT);
                s.line(k * 15, -4, k * 8, 9, s.color);
                s.plate(k * 9 - 3, -6, 7, 13);
            }
            s.ball(0, 1, 10);
            s.eye(-6, -4, 13);
            s.plate(-2, -17, 5, 8);
        }
        _ => {
            // Moving portcullis and heavy jambs.
            s.plate(-16, -13, 7, 25);
            s.plate(10, -13, 7, 25);
            s.plate(-12, -14, 25, 8);
            s.plate(-8, -7, 17, 18);
            s.eye(-5, -5, 11);
            for x in [-6, -2, 2, 6] {
                s.rect(x, 0, 2, 7 + step, STEEL);
            }
            s.rect(-4, -17, 9, 4, s.lamp);
        }
    }
    match id {
        0 => {
            // The riveting ram's glowing exhaust slots.
            for k in [-1, 1] {
                for j in 0..4 {
                    let x = k * 47 - 6;
                    let y = -29 + j * 8;
                    s.ink.r(x, y, 13, 4, DARK);
                    s.ink.r(x + 1, y + 1, 9, 1, GOLD);
                }
            }
        }
        1 => {
            // Twin exposed flywheels with turning spokes.
            let step = (tick / 3 % 8) as usize;
            const S: [(i32, i32); 8] = [
                (21, 0),
                (15, 15),
                (0, 21),
                (-15, 15),
                (-21, 0),
                (-15, -15),
                (0, -21),
                (15, -15),
            ];
            for (x, y, flip) in [(-32, 4, 0), (32, -4, 4)] {
                s.ink.oval(x, y, 22, 22, DARK);
                s.ink.oval(x, y, 18, 18, mix(s.color, DARK, 1, 2));
                for j in [0, 2, 4, 6] {
                    let (dx, dy) = S[(step + j + flip) % 8];
                    s.ink
                        .line((x, y), (x + dx * 4 / 5, y + dy * 4 / 5), 4, s.color);
                }
                s.ink.oval(x, y, 7, 7, STEEL);
                s.ink.oval(x, y, 3, 3, s.lamp);
            }
        }
        2 => {
            // Ash frills descend into filigreed skirt plates.
            for k in [-1, 1] {
                s.ink.poly(
                    &[
                        (k * 21, -18),
                        (k * 36, -24),
                        (k * 51, 27),
                        (k * 62, 37),
                        (k * 52, 46),
                        (k * 28, 37),
                        (k * 27, 19),
                    ],
                    DARK,
                );
                s.ink.poly(
                    &[
                        (k * 24, -17),
                        (k * 34, -21),
                        (k * 49, 28),
                        (k * 58, 37),
                        (k * 51, 43),
                        (k * 30, 34),
                        (k * 29, 18),
                    ],
                    s.color,
                );
                s.ink.line((k * 32, -17), (k * 47, 31), 2, 0xcfad9f);
                s.ink.line((k * 46, 31), (k * 53, 37), 2, 0xcfad9f);
            }
            s.ink.poly(
                &[
                    (-17, -31),
                    (0, -38),
                    (17, -31),
                    (15, -10),
                    (0, -2),
                    (-15, -10),
                ],
                0xc5aea1,
            );
            s.ink
                .poly(&[(-12, -27), (-2, -24), (-6, -18), (-11, -20)], DARK);
            s.ink
                .poly(&[(12, -27), (2, -24), (6, -18), (11, -20)], DARK);
        }
        3 => {
            // Recessed windows and roof struts on the ore carriage.
            for k in [-1, 1] {
                s.ink.line((k * 5, -43), (k * 27, -43), 3, GOLD);
                s.ink.line((k * 27, -43), (k * 36, -18), 3, GOLD);
                s.ink.poly(
                    &[(k * 8, -37), (k * 26, -37), (k * 33, -22), (k * 8, -22)],
                    DARK,
                );
                s.ink.line((k * 11, -35), (k * 28, -26), 2, 0x9ca7a5);
            }
        }
        4 => {
            // Tuning reeds move in opposition.
            for k in [-1, 1] {
                let d = if k == 1 { step } else { 2 - step } * 3;
                s.ink.line((k * 47, -11), (k * 47, -38 - d), 4, DARK);
                s.ink.line((k * 49, -13), (k * 49, -36 - d), 2, s.lamp);
                s.ink.line((k * 51, -9), (k * 56, -29 + d), 2, STEEL);
            }
        }
        5 => {
            // Glass planes with transmitted edge and diagonal specular veins.
            for sign in [-1, 1] {
                s.ink.poly(
                    &[
                        (sign * 17, 4),
                        (sign * 32, -49),
                        (sign * 53, -61),
                        (sign * 62, -31),
                        (sign * 46, 20),
                    ],
                    DARK,
                );
                s.ink.poly(
                    &[
                        (sign * 21, 2),
                        (sign * 35, -47),
                        (sign * 51, -58),
                        (sign * 59, -31),
                        (sign * 44, 17),
                    ],
                    0x7288b6,
                );
                s.ink.poly(
                    &[
                        (sign * 35, -46),
                        (sign * 51, -58),
                        (sign * 44, -29),
                        (sign * 23, 1),
                    ],
                    0xa5c7d7,
                );
                s.ink.line((sign * 44, -29), (sign * 47, -20), 2, ICE);
                s.ink.line((sign * 47, -20), (sign * 37, -2), 1, LIGHT);
            }
        }
        _ => {
            // The gate's lowering teeth and riveted crossbeam.
            for x in [-22, -8, 6, 20] {
                let y = 25 + step * 3;
                s.ink.poly(
                    &[
                        (x - 4, 2),
                        (x + 4, 2),
                        (x + 4, y - 8),
                        (x, y),
                        (x - 4, y - 6),
                    ],
                    DARK,
                );
                s.ink.line((x - 2, 8), (x - 2, y - 8), 2, GOLD);
            }
            s.ink.line((-48, -29), (48, -29), 3, GOLD);
            s.ink.line((-47, -26), (47, -26), 1, 0x9b694c);
        }
    }
    if phase {
        let gap = step + 1;
        s.star(-17, -8 - gap, ICE);
        s.star(17, 7 + gap, ICE);
        s.rect(-5, 10, 11, 2, ICE);
        s.p(0, 11, LIGHT);
    }
}

/// Draw catalog and legacy arena foes. Unknown kinds are a no-op.
#[allow(clippy::too_many_arguments)]
pub fn draw(
    out: &mut [u8],
    kind: u8,
    x: i32,
    y: i32,
    tick: u32,
    phase: bool,
    windup: u16,
    recovery: u16,
    marked: bool,
) {
    if out.len() < 384 * 216 * 4 || !(-25..410).contains(&x) || !(-25..242).contains(&y) {
        return;
    }
    let b = bestiary_boss::boss(kind);
    let m = bestiary::mob(kind);
    let hue = if let Some(spec) = b {
        spec.hue
    } else if let Some(spec) = m {
        spec.hue
    } else {
        match kind {
            0 => 0xc36d5d,
            1 => 0x6a9bc3,
            2 => 0xb082a9,
            3 => 0x92a582,
            4 => 0xb45971,
            _ => return,
        }
    };
    let hue = mix(hue, STEEL, 1, 4);
    let size = if b.is_some() || kind == 4 { 20 } else { 12 };
    let armed = windup != 0;
    let color = if phase { mix(hue, 0xc17fe9, 2, 5) } else { hue };
    let color = if armed && windup <= 9 {
        mix(color, 0xff655c, 2, 5)
    } else {
        color
    };
    let lamp = if armed {
        if windup <= 9 { 0xffb679 } else { GOLD }
    } else if recovery > 0 {
        0x9eb7be
    } else if phase {
        ICE
    } else {
        LIGHT
    };
    let bob = if recovery > 0 {
        2
    } else if armed {
        -1
    } else {
        ((tick / 9 + u32::from(kind)) % 3 == 1) as i32
    };
    let mut s = Sprite {
        ink: Ink::new(out, x, y + bob),
        color,
        lamp,
    };
    s.ink.oval(0, 29 - bob * 4, size * 3, 8, 0x1b2533);
    if b.is_some() && (armed || recovery > 0) {
        let pose = if armed { 10 } else { -5 };
        for sign in [-1, 1] {
            s.ink.poly(
                &[
                    (sign * 46, -19),
                    (sign * (66 + pose), -28),
                    (sign * (68 + pose), 8),
                    (sign * (60 + pose), 21),
                    (sign * 42, 9),
                ],
                DARK,
            );
            s.ink
                .line((sign * 47, -14), (sign * (65 + pose), -24), 3, lamp);
            s.ink
                .line((sign * (65 + pose), -23), (sign * (65 + pose), 7), 3, STEEL);
        }
    }
    if armed {
        let c = if windup <= 9 { 0xff8a66 } else { 0xcfa77a };
        s.line(-size, 5, -size, 8, c);
        s.line(size, 5, size, 8, c);
        s.line(-size, 8, -size + 3, 8, c);
        s.line(size - 3, 8, size, 8, c);
    } else if recovery > 0 {
        let t = ((tick / 5) % 3) as i32;
        s.p(-size + 1, -4 - t, 0x80999d);
        s.p(size - 1, -5 - t, 0x80999d);
    }
    if let Some(spec) = m {
        mob_body(&mut s, spec.brain, tick);
        trick(&mut s, spec.trick, armed, tick);
    } else if b.is_some() {
        boss_body(&mut s, kind - bestiary_boss::FIRST_KIND, phase, tick);
    } else if kind == 4 {
        boss_body(&mut s, 0, phase, tick);
    } else {
        mob_body(&mut s, kind, tick);
    }
    if marked {
        s.ticks(size + 2, ICE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    fn record(kind: u8, phase: bool, windup: u16, recovery: u16, mark: bool) -> Vec<u8> {
        let mut a = vec![0; 1536 * 864 * 4];
        draw(&mut a, kind, 190, 103, 0, phase, windup, recovery, mark);
        a.chunks_exact(1536 * 4)
            .skip(310)
            .take(200)
            .flat_map(|row| row[650 * 4..870 * 4].iter().copied())
            .collect()
    }
    fn alpha(a: Vec<u8>) -> Vec<bool> {
        a.chunks_exact(4).map(|p| p[3] != 0).collect()
    }
    #[test]
    fn ten_brains_five_tricks_and_seven_bosses_have_unique_silhouettes() {
        let mut mobs = BTreeSet::new();
        for kind in bestiary::FIRST_MOB..=bestiary::LAST_MOB {
            assert!(
                mobs.insert(alpha(record(kind, false, 0, 0, false))),
                "{kind}"
            );
        }
        assert_eq!(mobs.len(), 50);
        let mut bosses = BTreeSet::new();
        for kind in bestiary_boss::FIRST_KIND..=bestiary_boss::FIRST_KIND + 6 {
            assert!(
                bosses.insert(alpha(record(kind, false, 0, 0, false))),
                "{kind}"
            );
            assert_ne!(
                record(kind, false, 0, 0, false),
                record(kind, true, 0, 0, false)
            );
        }
    }
    #[test]
    fn tell_recovery_and_mark_are_distinct() {
        for kind in bestiary::FIRST_MOB..=bestiary_boss::FIRST_KIND + 6 {
            let set: BTreeSet<_> = [
                record(kind, false, 30, 0, false),
                record(kind, false, 3, 0, false),
                record(kind, false, 0, 30, false),
                record(kind, false, 0, 0, true),
                record(kind, false, 0, 0, false),
            ]
            .into_iter()
            .collect();
            assert_eq!(set.len(), 5);
        }
    }
}
