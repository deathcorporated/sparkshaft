// SPDX-License-Identifier: GPL-3.0-only
//! Original actor ink. All contour vertices and interior marks use a quarter of a logical pixel.

pub const OUTLINE: u32 = 0x141f2b;
const SHADE: u32 = 0x26374a;
const COAT: u32 = 0x384f63;
const SEAM: u32 = 0x69808c;
const COPPER: u32 = 0xbe794d;
const BRASS: u32 = 0xe9aa67;
const LIGHT: u32 = 0xffe6aa;
const CYAN: u32 = 0x99e2dd;
pub struct Ink<'a> {
    out: &'a mut [u8],
    ox: i32,
    oy: i32,
    w: i32,
    h: i32,
    step: i32,
}
impl<'a> Ink<'a> {
    pub fn new(out: &'a mut [u8], x: i32, y: i32) -> Self {
        let scale = if out.len() >= 1536 * 864 * 4 { 4 } else { 1 };
        Self {
            out,
            ox: x * 4,
            oy: y * 4,
            w: 384 * scale,
            h: 216 * scale,
            step: 4 / scale,
        }
    }
    pub fn p(&mut self, x: i32, y: i32, color: u32) {
        let (x, y) = (self.ox + x, self.oy + y);
        if x.rem_euclid(self.step) != self.step / 2 || y.rem_euclid(self.step) != self.step / 2 {
            return;
        }
        let (x, y) = (x.div_euclid(self.step), y.div_euclid(self.step));
        if (0..self.w).contains(&x) && (0..self.h).contains(&y) {
            let at = ((y * self.w + x) * 4) as usize;
            if let Some(px) = self.out.get_mut(at..at + 4) {
                px.copy_from_slice(&[(color >> 16) as u8, (color >> 8) as u8, color as u8, 255]);
            }
        }
    }
    pub fn r(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        for j in y..y + h {
            for i in x..x + w {
                self.p(i, j, color);
            }
        }
    }
    pub fn line(&mut self, a: (i32, i32), b: (i32, i32), thick: i32, color: u32) {
        let d = (b.0 - a.0).abs().max((b.1 - a.1).abs()).max(1);
        for n in 0..=d {
            self.r(
                a.0 + (b.0 - a.0) * n / d - thick / 2,
                a.1 + (b.1 - a.1) * n / d - thick / 2,
                thick,
                thick,
                color,
            );
        }
    }
    pub fn oval(&mut self, x: i32, y: i32, rx: i32, ry: i32, color: u32) {
        if rx < 1 || ry < 1 {
            return;
        }
        for j in -ry..=ry {
            for i in -rx..=rx {
                if i * i * ry * ry + j * j * rx * rx <= rx * rx * ry * ry {
                    self.p(x + i, y + j, color);
                }
            }
        }
    }
    pub fn poly(&mut self, pts: &[(i32, i32)], color: u32) {
        let Some(y0) = pts.iter().map(|p| p.1).min() else {
            return;
        };
        let y1 = pts.iter().map(|p| p.1).max().unwrap_or(y0);
        let mut cuts = [0; 16];
        for y in y0..y1 {
            let mut n = 0;
            for k in 0..pts.len() {
                let (x0, ya) = pts[k];
                let (x1, yb) = pts[(k + 1) % pts.len()];
                if ya.min(yb) <= y && y < ya.max(yb) {
                    cuts[n] = x0 + (2 * (y - ya) + 1) * (x1 - x0) / (2 * (yb - ya));
                    n += 1;
                }
            }
            cuts[..n].sort_unstable();
            for p in cuts[..n].chunks_exact(2) {
                self.r(p[0], y, p[1] - p[0] + 1, 1, color);
            }
        }
    }
}

fn lantern(s: &mut Ink<'_>, x: i32, y: i32, glow: u32) {
    s.oval(x, y - 10, 5, 5, OUTLINE);
    s.oval(x, y - 10, 3, 3, BRASS);
    s.poly(
        &[
            (x - 5, y - 12),
            (x + 5, y - 12),
            (x + 8, y - 7),
            (x + 8, y + 7),
            (x + 5, y + 10),
            (x - 6, y + 10),
            (x - 8, y + 6),
            (x - 8, y - 7),
        ],
        OUTLINE,
    );
    s.poly(
        &[
            (x - 5, y - 7),
            (x + 4, y - 8),
            (x + 6, y - 5),
            (x + 6, y + 6),
            (x + 1, y + 8),
            (x - 5, y + 6),
        ],
        COPPER,
    );
    s.r(x - 3, y - 5, 7, 10, glow);
    s.r(x - 2, y - 2, 2, 6, LIGHT);
    s.line((x - 6, y - 5), (x - 6, y + 6), 1, BRASS);
    s.line((x + 5, y - 4), (x + 5, y + 6), 1, OUTLINE);
}
#[allow(clippy::too_many_arguments)]
pub fn hero(
    out: &mut [u8],
    x: i32,
    y: i32,
    aim: (f32, f32),
    tick: u32,
    dash: bool,
    inv: bool,
    town: bool,
) {
    let mut s = Ink::new(out, x, y);
    let face = if aim.0 < -0.15 { -1 } else { 1 };
    let body = if town { -15 } else { 0 };
    let phase = [0, 3, 6, 3, 0, -3, -6, -3][(tick / 3 % 8) as usize];
    let lean = if dash { face * 6 } else { 0 };
    let light = if inv && tick % 8 < 4 { CYAN } else { BRASS };
    s.oval(1, if town { 11 } else { 28 }, 29, 6, 0x151c29);
    for (dx, step) in [(-12, phase), (11, -phase)] {
        let step = if dash { step - 4 } else { step };
        s.poly(
            &[
                (dx - 7, body + 6),
                (dx + 7, body + 7),
                (dx + 8, body + 26 + step),
                (dx + 3, body + 32 + step),
                (dx - 10, body + 31 + step),
                (dx - 10, body + 25 + step),
            ],
            OUTLINE,
        );
        s.poly(
            &[
                (dx - 5, body + 9),
                (dx + 4, body + 10),
                (dx + 4, body + 25 + step),
                (dx - 6, body + 26 + step),
            ],
            SHADE,
        );
        s.line(
            (dx - 7, body + 26 + step),
            (dx + 4, body + 25 + step),
            2,
            SEAM,
        );
        s.r(dx - 6, body + 29 + step, 11, 1, COPPER);
    }
    s.poly(
        &[
            (-16 + lean, body - 25),
            (12 + lean, body - 25),
            (21, body - 14),
            (22, body + 13),
            (15, body + 22),
            (-1, body + 18),
            (-21, body + 22),
            (-25, body + 13),
            (-23, body - 12),
        ],
        OUTLINE,
    );
    s.poly(
        &[
            (-15 + lean, body - 23),
            (10 + lean, body - 22),
            (18, body - 14),
            (19, body + 13),
            (12, body + 19),
            (-1, body + 15),
            (-18, body + 18),
            (-22, body + 13),
            (-20, body - 10),
        ],
        COAT,
    );
    s.poly(
        &[
            (8 + lean, body - 22),
            (19, body - 14),
            (19, body + 13),
            (12, body + 18),
            (5, body + 15),
            (5, body - 8),
        ],
        SHADE,
    );
    s.poly(
        &[
            (-16 + lean, body - 20),
            (-7 + lean, body - 14),
            (-6, body + 11),
            (-13, body + 16),
            (-18, body + 15),
            (-18, body - 6),
        ],
        0x48677a,
    );
    s.line((-7 + lean, body - 17), (-1, body + 15), 2, SEAM);
    s.line((-18, body + 6), (17, body + 3), 5, 0x755548);
    s.r(-6, body + 2, 10, 6, BRASS);
    s.r(-4, body + 4, 6, 3, OUTLINE);
    s.poly(
        &[
            (-12 + lean, body - 44),
            (8 + lean, body - 46),
            (17 + lean, body - 39),
            (18 + lean, body - 25),
            (11 + lean, body - 19),
            (-12 + lean, body - 21),
            (-16 + lean, body - 27),
        ],
        OUTLINE,
    );
    s.poly(
        &[
            (-11 + lean, body - 40),
            (9 + lean, body - 42),
            (14 + lean, body - 36),
            (14 + lean, body - 29),
            (-13 + lean, body - 29),
            (-13 + lean, body - 34),
        ],
        0x765540,
    );
    s.line((-11 + lean, body - 39), (8 + lean, body - 41), 2, BRASS);
    s.line((-14 + lean, body - 30), (15 + lean, body - 32), 3, COPPER);
    s.poly(
        &[
            (-9 + lean, body - 29),
            (13 + lean, body - 29),
            (10 + lean, body - 23),
            (-9 + lean, body - 23),
        ],
        0x26394a,
    );
    s.line((-4 + lean, body - 28), (9 + lean, body - 28), 2, CYAN);
    lantern(&mut s, -22 * face, body + 4, light);
    if !town {
        let ax = (aim.0 * 25.) as i32;
        let ay = (aim.1 * 25.) as i32;
        if ax != 0 || ay != 0 {
            let hand = (ax * 3 / 4 + ay / 3, ay * 3 / 4 - ax / 3);
            s.line((ax / 3, ay / 3 - 4), hand, 9, OUTLINE);
            s.line((ax / 3, ay / 3 - 5), hand, 5, SEAM);
            s.oval(hand.0, hand.1, 4, 4, 0x765540);
            s.p(hand.0 - 1, hand.1 - 1, BRASS);
        }
        if dash {
            for (j, col) in [0x6ab4bc, CYAN, LIGHT].into_iter().enumerate() {
                let j = j as i32;
                let px = -ax * (j + 3) / 3;
                let py = -ay * (j + 3) / 3;
                s.line((px, py + 13), (px - ax / 2, py + 18), 3 - j, col);
            }
        }
    }
}

pub fn npc(out: &mut [u8], id: usize, x: i32, y: i32, tick: u32) {
    let (main, edge, skin, spread) = [
        (0x4b6579, 0x829fa7, 0xd3a27c, 23),
        (0x5a6348, 0x9ca16c, 0xedbe90, 19),
        (0x694e40, 0xb5805f, 0xae795f, 24),
        (0x4b7370, 0x97aaa1, 0xc1896a, 24),
        (0x664556, 0xa96d76, 0xe0aa80, 22),
        (0x575576, 0x8c86ab, 0xb98265, 25),
        (0x435f83, 0x769cb1, 0xdfa984, 18),
        (0x685645, 0xaa946d, 0xc18d71, 17),
        (0x5b476e, 0xa880a8, 0xc09476, 28),
    ][id.min(8)];
    let boot = if id == 8 { 4 } else { 0 };
    let breath = [0, 1, 2, 1][((tick / 12) as usize + id) % 4];
    let mut s = Ink::new(out, x, y);
    s.oval(0, 11, 30, 7, 0x202534);
    for foot in [-12, 9] {
        s.poly(
            &[
                (foot - 5, -2),
                (foot + 5, -2),
                (foot + 8, 12),
                (foot - 8, 12),
                (foot - 8, 6),
            ],
            OUTLINE,
        );
        s.line((foot - 4, 9), (foot + 5, 9), 2, 0x585160);
    }
    s.poly(
        &[
            (-13, -39 + breath),
            (12, -39 + breath),
            (20, -31),
            (spread, 3 + boot),
            (16, 9 + boot),
            (-18, 8 + boot),
            (-spread, 4 + boot),
            (-20, -31),
        ],
        OUTLINE,
    );
    s.poly(
        &[
            (-12, -37 + breath),
            (11, -37 + breath),
            (18, -29),
            (spread - 2, 2 + boot),
            (15, 7 + boot),
            (-16, 6 + boot),
            (-spread + 2, 3 + boot),
            (-18, -29),
        ],
        main,
    );
    s.poly(
        &[
            (-13, -37 + breath),
            (-6, -32),
            (-6, 4 + boot),
            (-16, 5 + boot),
            (-spread + 4, 0),
            (-17, -26),
        ],
        edge,
    );
    s.poly(
        &[
            (12, -36 + breath),
            (18, -29),
            (spread - 2, 3 + boot),
            (14, 7 + boot),
            (8, -12),
        ],
        SHADE,
    );
    s.line((-4, -30), (3, 4 + boot), 2, OUTLINE);
    s.line((-17, -8), (15, -7), 2, COPPER);
    for y in [-27, -19, -11] {
        s.r(2, y + breath, 3, 2, BRASS);
    }
    let h = -52 + breath;
    s.poly(
        &[
            (-13, h - 8),
            (-7, h - 14),
            (7, h - 14),
            (13, h - 8),
            (15, h + 7),
            (8, h + 15),
            (-7, h + 14),
            (-12, h + 8),
        ],
        OUTLINE,
    );
    s.poly(
        &[
            (-10, h - 8),
            (-6, h - 11),
            (6, h - 11),
            (11, h - 6),
            (12, h + 6),
            (6, h + 12),
            (-6, h + 11),
            (-10, h + 5),
        ],
        skin,
    );
    s.poly(
        &[
            (-9, h - 7),
            (-5, h - 10),
            (1, h - 8),
            (-1, h + 1),
            (-7, h + 5),
            (-9, h + 3),
        ],
        0xe1b18a,
    );
    s.line((-6, h), (4, h), 1, 0xa66c57);
    s.r(-7, h + 1, 3, 2, OUTLINE);
    s.r(4, h + 1, 3, 2, OUTLINE);
    s.r(-2, h + 8, 5, 1, 0x86544a);
    match id {
        0 => {
            // Lockkeeper: peak cap and the gate keys.
            s.poly(
                &[
                    (-16, h - 9),
                    (-11, h - 19),
                    (-3, h - 22),
                    (13, h - 17),
                    (16, h - 7),
                    (3, h - 6),
                    (-16, h - 4),
                ],
                OUTLINE,
            );
            s.poly(
                &[
                    (-13, h - 10),
                    (-9, h - 17),
                    (-2, h - 19),
                    (12, h - 15),
                    (13, h - 10),
                    (-8, h - 7),
                ],
                edge,
            );
            s.line((-13, h - 7), (13, h - 9), 2, BRASS);
            s.oval(20, -19, 8, 7, COPPER);
            s.oval(20, -19, 5, 4, OUTLINE);
            for k in [17, 21, 25] {
                s.line((k, -15), (k + 1, -2), 2, BRASS);
            }
        }
        1 => {
            // Shopkeeper: wrapped scarf and medicine satchel.
            s.poly(
                &[
                    (-15, h - 5),
                    (-15, h - 15),
                    (-9, h - 22),
                    (5, h - 23),
                    (15, h - 16),
                    (15, h + 14),
                    (9, h + 14),
                    (7, h - 12),
                    (-7, h - 12),
                    (-11, h - 6),
                    (-9, h + 14),
                    (-16, h + 21),
                ],
                edge,
            );
            s.line((-13, h - 13), (6, h - 19), 2, 0xc5ac78);
            s.poly(
                &[(11, -18), (32, -20), (35, -4), (32, 1), (14, 3), (10, -3)],
                OUTLINE,
            );
            s.poly(
                &[(12, -16), (30, -18), (33, -5), (30, -2), (13, 0)],
                0x94744f,
            );
            s.r(19, -12, 9, 3, LIGHT);
            s.r(22, -15, 3, 9, LIGHT);
        }
        2 => {
            // Mechanic: double goggles and open-ended wrench.
            s.poly(
                &[
                    (-16, h - 10),
                    (-10, h - 19),
                    (9, h - 18),
                    (17, h - 5),
                    (13, h - 1),
                    (-16, h - 2),
                ],
                main,
            );
            s.r(-13, h - 5, 26, 8, OUTLINE);
            for k in [-7, 6] {
                s.oval(k, h - 2, 6, 6, COPPER);
                s.oval(k, h - 2, 3, 3, CYAN);
            }
            let y = h + 13 + breath;
            s.poly(
                &[
                    (23, y - 13),
                    (27, y - 16),
                    (29, y - 8),
                    (34, y - 7),
                    (37, y - 15),
                    (40, y - 10),
                    (38, y - 4),
                    (34, y),
                    (30, y + 26),
                    (24, y + 28),
                    (22, y + 23),
                    (28, y - 1),
                    (24, y - 5),
                ],
                OUTLINE,
            );
            s.line((30, y), (26, y + 23), 3, 0xba9e80);
            s.line((25, y - 11), (27, y - 5), 2, BRASS);
            s.line((37, y - 10), (34, y - 4), 2, BRASS);
        }
        3 => {
            // Cook: cloth toque, bright apron, steam over a tin cup.
            s.poly(
                &[
                    (-14, h - 8),
                    (-14, h - 18),
                    (-10, h - 25),
                    (-3, h - 23),
                    (2, h - 26),
                    (12, h - 25),
                    (16, h - 18),
                    (11, h - 8),
                ],
                OUTLINE,
            );
            s.poly(
                &[
                    (-12, h - 10),
                    (-12, h - 18),
                    (-9, h - 23),
                    (-3, h - 21),
                    (2, h - 24),
                    (10, h - 23),
                    (13, h - 18),
                    (10, h - 10),
                ],
                0xc9c5ad,
            );
            s.line((-10, h - 13), (10, h - 15), 2, 0x908582);
            s.poly(&[(-11, -22), (10, -22), (16, 5), (-14, 6)], 0x9eaaa2);
            s.r(-7, -12, 10, 5, 0xc0c0a3);
            s.oval(29, -14, 8, 8, OUTLINE);
            s.r(21, -18, 11, 13, BRASS);
            s.r(23, -17, 7, 3, 0x593b35);
            s.line((27, -21), (24, -28 - breath), 1, 0xb7bdaf);
            s.line((25, -29 - breath), (28, -34 - breath), 1, 0x8b9b9e);
        }
        4 => {
            // Dispatcher: bobbed hair and ruled clipboard.
            s.poly(
                &[
                    (-16, h + 11),
                    (-15, h - 12),
                    (-9, h - 19),
                    (5, h - 20),
                    (14, h - 15),
                    (17, h - 4),
                    (16, h + 12),
                    (11, h + 14),
                    (10, h - 8),
                    (-3, h - 6),
                    (-10, h + 1),
                    (-10, h + 13),
                ],
                0x58363d,
            );
            s.line((-13, h - 10), (0, h - 17), 2, edge);
            s.poly(&[(13, -24), (35, -21), (32, 0), (9, -3)], OUTLINE);
            s.poly(&[(15, -22), (33, -19), (30, -2), (11, -4)], 0xc4a47b);
            s.r(20, -23, 8, 3, COPPER);
            for j in [0, 4, 8] {
                s.line((16, -15 + j), (29, -13 + j), 1, 0x715a50);
            }
        }
        5 => {
            // Quartermaster: broad padded vest and ticket punch.
            s.poly(
                &[
                    (-14, h - 6),
                    (-13, h - 15),
                    (-10, h - 17),
                    (9, h - 16),
                    (15, h - 9),
                    (14, h - 4),
                    (3, h - 4),
                    (3, h - 8),
                ],
                OUTLINE,
            );
            s.line((-12, h - 12), (9, h - 13), 2, edge);
            s.poly(
                &[(-24, -26), (-13, -34), (-12, -1), (-22, 3), (-26, -6)],
                0x92829b,
            );
            s.poly(&[(17, -14), (34, -16), (39, -9), (32, 1), (17, 0)], OUTLINE);
            s.poly(
                &[(19, -12), (33, -14), (36, -9), (31, -1), (20, -2)],
                0x918387,
            );
            s.r(24, -11, 11, 3, OUTLINE);
            s.r(22, -5, 9, 2, BRASS);
        }
        6 => {
            // Cartographer: visor brim, pencil and rolled survey.
            s.poly(
                &[
                    (-17, h - 8),
                    (-9, h - 18),
                    (10, h - 18),
                    (16, h - 11),
                    (18, h - 4),
                    (-17, h - 5),
                ],
                edge,
            );
            s.line((-17, h - 5), (15, h - 6), 3, OUTLINE);
            s.line((10, h + 1), (16, h - 10), 2, BRASS);
            s.poly(
                &[(21, -30), (31, -27), (30, 1), (24, 7), (15, 5), (16, -23)],
                OUTLINE,
            );
            s.poly(
                &[(21, -28), (29, -25), (27, 1), (23, 5), (17, 3), (18, -22)],
                0xc9a66c,
            );
            s.oval(24, -25, 4, 3, BRASS);
            s.oval(24, -25, 2, 1, OUTLINE);
        }
        7 => {
            // Archivist: swept silver hair and a book with brass corners.
            s.poly(
                &[
                    (-15, h + 2),
                    (-15, h - 9),
                    (-10, h - 18),
                    (11, h - 17),
                    (16, h - 11),
                    (16, h + 4),
                    (9, h + 7),
                    (10, h - 7),
                    (-6, h - 8),
                    (-9, h + 5),
                ],
                0xb8a897,
            );
            s.line((-12, h - 13), (4, h - 16), 2, 0xf0d4b8);
            for x in [-6, 6] {
                s.oval(x, h + 1, 5, 4, OUTLINE);
                s.oval(x, h + 1, 3, 2, edge);
            }
            s.line((-3, h + 1), (3, h + 1), 1, COPPER);
            s.poly(&[(13, -18), (32, -22), (37, -4), (18, 1)], OUTLINE);
            s.poly(&[(14, -17), (30, -20), (34, -6), (17, -2)], 0x775044);
            s.line((17, -14), (20, -3), 1, BRASS);
            s.r(26, -16, 5, 4, COPPER);
        }
        _ => {
            // Rune mage: pointed crown and cracked focus suspended on a fork.
            s.poly(
                &[
                    (-27, h - 8),
                    (-12, h - 16),
                    (-9, h - 28),
                    (-2, h - 36),
                    (12, h - 40),
                    (9, h - 30),
                    (12, h - 18),
                    (23, h - 13),
                    (28, h - 7),
                    (6, h - 5),
                    (-19, h - 3),
                ],
                OUTLINE,
            );
            s.poly(
                &[
                    (-22, h - 8),
                    (-11, h - 13),
                    (-7, h - 26),
                    (-1, h - 34),
                    (9, h - 37),
                    (6, h - 27),
                    (10, h - 17),
                    (22, h - 9),
                    (6, h - 7),
                    (-17, h - 5),
                ],
                main,
            );
            s.line((-8, h - 15), (10, h - 17), 3, BRASS);
            s.line((-18, h - 8), (19, h - 10), 2, edge);
            s.line((34, 8), (33, -58), 7, OUTLINE);
            s.line((34, 7), (33, -56), 4, COPPER);
            for (p, q) in [((33, -58), (28, -70)), ((33, -58), (39, -69))] {
                s.line(p, q, 3, BRASS);
            }
            let y = -70 - breath;
            s.poly(
                &[
                    (34, y - 8),
                    (40, y - 3),
                    (39, y + 3),
                    (34, y + 7),
                    (29, y + 2),
                    (30, y - 4),
                ],
                0x40777f,
            );
            s.poly(&[(34, y - 6), (37, y - 2), (34, y + 4), (31, y + 1)], CYAN);
            s.p(34, y - 2, LIGHT);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn native_sample(draw: impl FnOnce(&mut [u8])) -> Vec<u8> {
        let mut frame = vec![0; 1536 * 864 * 4];
        draw(&mut frame);
        frame
            .chunks_exact(1536 * 4)
            .skip(320)
            .take(136)
            .flat_map(|row| row[680 * 4..850 * 4].iter().copied())
            .collect()
    }
    #[test]
    fn nine_professions_have_distinct_masks_and_subpixel_edges() {
        let mut silhouettes = BTreeSet::new();
        for id in 0..9 {
            let raster = native_sample(|out| npc(out, id, 192, 103, 0));
            let mask = raster
                .chunks_exact(4)
                .map(|p| p[3] != 0)
                .collect::<Vec<_>>();
            assert!(silhouettes.insert(mask), "duplicate NPC silhouette at {id}");
            assert!(raster.chunks_exact(170 * 4).any(|row| {
                row.chunks_exact(4 * 4)
                    .any(|four| four.chunks_exact(4).any(|p| p != &four[..4]))
            }));
        }
    }
    #[test]
    fn hero_changes_silhouette_for_dash_and_aim_direction() {
        let draw = |aim, dash| {
            native_sample(|out| hero(out, 192, 103, aim, 6, dash, false, false))
                .chunks_exact(4)
                .map(|p| p[3] != 0)
                .collect::<Vec<_>>()
        };
        let silhouettes = BTreeSet::from([
            draw((1., 0.), false),
            draw((-1., 0.), false),
            draw((1., 0.), true),
        ]);
        assert_eq!(silhouettes.len(), 3);
    }
}
