// SPDX-License-Identifier: GPL-3.0-only
//! Original hard-edged portraits drawn on a native subsample grid.
//! All local coordinates below are at 4x density, not enlarged sprite pixels.
use crate::font;
use sparkshaft::story_act::{Act, Choice, Recipient, Relay, Roster};

pub const PANEL_W: i32 = 48;
pub const PANEL_H: i32 = 43;
const INK: u32 = 0x17202b;
const FRAME: u32 = 0x3f332e;
const BRASS: u32 = 0xdaae76;
const IVO: u32 = 0xefe1c7;
const COOL: u32 = 0x9bc7c3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expression {
    Tense,
    Working,
    Relieved,
}

pub fn foma_act(act: Act) -> Expression {
    match act {
        Act::Unheard => Expression::Tense,
        Act::Searching | Act::HasMembrane | Act::Resolved(Choice::KeepIt) => Expression::Working,
        Act::Resolved(Choice::SoundIt) => Expression::Relieved,
    }
}

pub fn foma_relay(relay: Relay) -> Expression {
    match relay {
        Relay::Dormant | Relay::Seeking => Expression::Tense,
        Relay::Returning | Relay::Grounded => Expression::Working,
        Relay::Reported => Expression::Relieved,
    }
}

pub fn speaker(roster: Roster, person: Recipient) -> Expression {
    match roster {
        Roster::Unheard | Roster::Observing => Expression::Tense,
        Roster::Witnessed(_) | Roster::Decided(_, _) => Expression::Working,
        Roster::Warned(_, reader) if reader == person => Expression::Relieved,
        Roster::Warned(..) => Expression::Working,
    }
}

struct Ink<'a> {
    out: &'a mut [u8],
    x: i32,
    y: i32,
    d: i32,
}
impl Ink<'_> {
    fn r(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        let q = |v: i32| (v * self.d).div_euclid(4);
        let x1 = q(x);
        let y1 = q(y);
        font::raster_rect(
            self.out,
            self.d,
            self.x + x1,
            self.y + y1,
            (q(x + w) - x1).max(1),
            (q(y + h) - y1).max(1),
            color,
        );
    }
    fn poly(&mut self, vertices: &[(i32, i32)], color: u32) {
        let min = vertices.iter().map(|p| p.1).min().unwrap_or(0);
        let max = vertices.iter().map(|p| p.1).max().unwrap_or(0);
        for y in min..max {
            let at = y as f32 + 0.5;
            let mut cross = [0_i32; 24];
            let mut len = 0_usize;
            for (p, q) in vertices.iter().zip(vertices.iter().cycle().skip(1)) {
                if p.1 != q.1 && at >= p.1.min(q.1) as f32 && at < p.1.max(q.1) as f32 {
                    cross[len] = (p.0 as f32
                        + (at - p.1 as f32) * (q.0 - p.0) as f32 / (q.1 - p.1) as f32)
                        .round() as i32;
                    len += 1;
                }
            }
            cross[..len].sort_unstable();
            for pair in cross[..len].chunks_exact(2) {
                if pair[1] > pair[0] {
                    self.r(pair[0], y, pair[1] - pair[0], 1, color);
                }
            }
        }
    }
    fn line(&mut self, (x0, y0): (i32, i32), (x1, y1): (i32, i32), w: i32, color: u32) {
        let n = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
        for i in 0..=n {
            self.r(
                x0 + (x1 - x0) * i / n - w / 2,
                y0 + (y1 - y0) * i / n - w / 2,
                w,
                w,
                color,
            );
        }
    }
    fn dots(&mut self, points: &[(i32, i32)], color: u32) {
        for &(x, y) in points {
            self.r(x, y, 2, 2, color);
        }
    }
}

fn backing(p: &mut Ink<'_>, person: Recipient) {
    p.r(0, 0, 180, 144, 0x243140);
    p.poly(
        &[(0, 40), (56, 0), (126, 0), (71, 144), (0, 144)],
        if person == Recipient::Foma {
            0x39383f
        } else {
            0x2d4550
        },
    );
    p.poly(&[(113, 0), (171, 0), (148, 144), (82, 144)], 0x273440);
    for y in [12, 35, 60, 85, 110, 134] {
        p.r(4, y, 168, 1, 0x465059);
        p.r(1, y + 1, 36, 1, 0x33404c);
    }
    for (x, y) in [(7, 8), (171, 8), (7, 134), (172, 134)] {
        p.r(x, y, 4, 3, 0x63767b);
        p.r(x, y + 3, 4, 1, 0x111921);
    }
    for x in [15, 25, 35, 150, 160, 169] {
        p.r(x, 15, 2, 4, 0x5c7379);
        p.r(x, 18, 2, 1, 0x18202a);
    }
}

fn foma(p: &mut Ink<'_>, expression: Expression) {
    // Broad coat shoulders flank a wool collar and a canvas cap.
    p.poly(
        &[
            (8, 144),
            (12, 128),
            (31, 115),
            (65, 105),
            (111, 105),
            (141, 110),
            (161, 122),
            (175, 144),
        ],
        0x141b25,
    );
    p.poly(
        &[
            (15, 144),
            (20, 128),
            (47, 120),
            (68, 106),
            (105, 108),
            (139, 117),
            (161, 130),
            (168, 144),
        ],
        0x584337,
    );
    p.poly(
        &[
            (15, 144),
            (27, 128),
            (52, 120),
            (72, 113),
            (63, 136),
            (52, 144),
        ],
        0x785744,
    );
    p.poly(
        &[(101, 107), (129, 114), (155, 129), (164, 144), (125, 144)],
        0x3c393c,
    );
    p.poly(
        &[
            (37, 130),
            (48, 112),
            (59, 105),
            (81, 123),
            (72, 144),
            (52, 139),
        ],
        0x272d36,
    );
    p.poly(
        &[(111, 104), (133, 117), (143, 132), (126, 142), (103, 126)],
        0x2b313b,
    );
    p.line((40, 132), (55, 117), 2, 0xa57452);
    p.line((116, 108), (134, 124), 2, 0x64717b);
    p.line((121, 138), (141, 131), 2, 0xa27b59);
    p.line((19, 134), (33, 130), 2, 0xb08359);
    for i in 0..5 {
        p.r(27 + i * 5, 137 - i, 2, 2, 0x9a6d4d);
    }
    p.r(136, 132, 7, 5, 0x9c7658);
    p.r(138, 133, 2, 2, 0xd3a772);

    // Ears, cheek planes and sculpted nose; charcoal beard with grey cuts.
    p.poly(
        &[
            (44, 53),
            (54, 31),
            (94, 24),
            (127, 39),
            (137, 59),
            (134, 93),
            (120, 114),
            (102, 130),
            (76, 126),
            (54, 109),
            (47, 85),
            (39, 75),
            (39, 63),
        ],
        0x26202a,
    );
    p.poly(
        &[
            (46, 59),
            (55, 48),
            (63, 58),
            (60, 79),
            (49, 84),
            (40, 75),
            (40, 64),
        ],
        0x9b6552,
    );
    p.poly(&[(45, 66), (53, 61), (53, 73), (48, 77)], 0xd58d6c);
    p.poly(
        &[
            (53, 48),
            (81, 35),
            (118, 39),
            (132, 50),
            (131, 74),
            (122, 96),
            (108, 111),
            (82, 112),
            (65, 101),
            (54, 88),
            (52, 70),
        ],
        0xc28666,
    );
    p.poly(
        &[
            (53, 48),
            (77, 39),
            (100, 40),
            (105, 52),
            (91, 65),
            (89, 84),
            (81, 90),
            (76, 106),
            (62, 98),
            (57, 77),
        ],
        0xe1aa80,
    );
    p.poly(
        &[
            (106, 44),
            (125, 48),
            (130, 59),
            (128, 80),
            (119, 96),
            (107, 110),
            (96, 106),
            (103, 85),
            (99, 74),
        ],
        0x9d6358,
    );
    p.poly(
        &[(65, 81), (73, 75), (86, 77), (84, 91), (70, 94), (63, 90)],
        0xb97561,
    );
    p.poly(
        &[
            (92, 57),
            (101, 58),
            (103, 71),
            (111, 78),
            (105, 84),
            (94, 83),
            (90, 79),
        ],
        0xe7ab82,
    );
    p.poly(
        &[
            (104, 72),
            (111, 78),
            (109, 83),
            (97, 85),
            (92, 83),
            (100, 79),
        ],
        0x995c4d,
    );
    p.r(95, 81, 5, 2, 0x543b39);
    p.poly(
        &[
            (54, 81),
            (63, 92),
            (73, 94),
            (79, 87),
            (94, 88),
            (101, 92),
            (111, 89),
            (125, 81),
            (129, 86),
            (124, 105),
            (114, 117),
            (101, 126),
            (82, 126),
            (64, 115),
            (55, 102),
        ],
        0x35323b,
    );
    p.poly(
        &[
            (65, 98),
            (75, 96),
            (83, 100),
            (99, 101),
            (114, 94),
            (112, 110),
            (99, 121),
            (84, 121),
            (71, 113),
        ],
        0x5c5251,
    );
    p.poly(
        &[
            (72, 92),
            (81, 84),
            (94, 85),
            (101, 90),
            (109, 87),
            (119, 90),
            (115, 98),
            (105, 101),
            (95, 97),
            (84, 100),
            (77, 99),
        ],
        0x453e43,
    );
    for (x, y, c) in [
        (68, 105, 0x958177),
        (77, 110, 0xb09b85),
        (86, 108, 0x968577),
        (98, 113, 0xaf9982),
        (109, 105, 0x957f72),
        (115, 102, 0x84726c),
    ] {
        p.line((x, y), (x + 3, y + 6), 2, c);
        p.r(x - 3, y + 1, 2, 2, 0x766861);
    }
    p.dots(
        &[(61, 76), (63, 79), (73, 50), (81, 47), (64, 90), (117, 76)],
        0xd59d77,
    );
    p.line((61, 74), (71, 76), 2, 0x8e5d53);
    p.line((117, 75), (124, 72), 2, 0x85564e);

    let (brow, eye, mouth) = match expression {
        Expression::Tense => (
            [(64, 57), (82, 61), (108, 60), (123, 55)],
            8,
            [(88, 103), (99, 101), (108, 104)],
        ),
        Expression::Working => (
            [(64, 58), (82, 57), (107, 57), (124, 56)],
            6,
            [(88, 102), (100, 103), (108, 102)],
        ),
        Expression::Relieved => (
            [(65, 59), (82, 56), (106, 56), (123, 58)],
            4,
            [(86, 100), (98, 106), (109, 99)],
        ),
    };
    p.line(brow[0], brow[1], 3, 0x55403e);
    p.line(brow[2], brow[3], 3, 0x56434a);
    for (x, y) in [(68, 64), (109, 63)] {
        p.poly(
            &[
                (x, y + 3),
                (x + 4, y),
                (x + 13, y + 1),
                (x + 17, y + 3),
                (x + 13, y + eye),
                (x + 4, y + eye),
            ],
            0x624b48,
        );
        p.r(x + 3, y + 2, 11, (eye - 2).max(2), 0xcabda6);
        p.r(x + 8, y + 1, 5, eye.max(4) - 1, 0x312c35);
        p.r(x + 8, y + 2, 2, 2, 0xadbabc);
    }
    p.line(mouth[0], mouth[1], 3, 0x28252f);
    p.line(mouth[1], mouth[2], 3, 0x28252f);
    if expression == Expression::Relieved {
        p.r(95, 105, 9, 2, 0xb88b70);
    }

    // Cap forms an unmistakable asymmetric silhouette; black rim is raised.
    p.poly(
        &[
            (43, 44),
            (51, 25),
            (66, 14),
            (87, 8),
            (108, 9),
            (129, 19),
            (142, 39),
            (142, 50),
            (126, 58),
            (96, 52),
            (68, 49),
            (42, 54),
        ],
        0x222531,
    );
    p.poly(
        &[
            (47, 43),
            (57, 26),
            (74, 17),
            (90, 13),
            (106, 13),
            (126, 22),
            (136, 35),
            (133, 44),
            (107, 43),
            (81, 43),
            (60, 47),
        ],
        0x555458,
    );
    p.poly(
        &[
            (48, 42),
            (57, 27),
            (74, 18),
            (93, 13),
            (104, 14),
            (99, 24),
            (74, 28),
            (63, 41),
        ],
        0x79716c,
    );
    p.poly(
        &[
            (112, 16),
            (129, 24),
            (139, 39),
            (129, 47),
            (101, 44),
            (105, 32),
        ],
        0x42484f,
    );
    p.poly(
        &[
            (46, 45),
            (66, 40),
            (93, 43),
            (113, 43),
            (143, 48),
            (139, 54),
            (124, 57),
            (103, 54),
            (74, 49),
            (52, 53),
            (42, 51),
        ],
        0x2c303a,
    );
    p.line((50, 45), (66, 42), 2, 0x92908a);
    p.line((72, 42), (99, 44), 2, 0x858480);
    p.line((107, 46), (134, 50), 2, 0x57595c);
    // Lamp badge with beveled rim and two drawn pins.
    p.poly(
        &[(74, 24), (89, 20), (97, 24), (95, 33), (82, 36), (74, 33)],
        0x422f2b,
    );
    p.poly(
        &[(76, 24), (88, 22), (94, 24), (92, 31), (82, 33), (77, 31)],
        0xba8554,
    );
    p.r(81, 24, 7, 2, 0xf2bd78);
    p.r(83, 27, 5, 4, 0x65443e);
    p.r(85, 26, 2, 3, 0xffd69a);
    p.dots(&[(75, 25), (90, 26)], 0xe5ac65);
    p.line((81, 17), (90, 15), 1, 0x9e8a77);
    p.line((120, 26), (128, 32), 1, 0x6d6f70);
}

fn sonya(p: &mut Ink<'_>, expression: Expression) {
    // Angular jacket and knotted scarf deliberately contrast the foreman's shoulders.
    p.poly(
        &[
            (16, 144),
            (30, 124),
            (60, 114),
            (76, 101),
            (114, 102),
            (136, 118),
            (159, 126),
            (172, 144),
        ],
        0x151f2d,
    );
    p.poly(
        &[
            (21, 144),
            (38, 127),
            (65, 119),
            (88, 104),
            (119, 110),
            (140, 122),
            (161, 134),
            (164, 144),
        ],
        0x413b46,
    );
    p.poly(
        &[
            (25, 144),
            (34, 131),
            (62, 122),
            (79, 113),
            (74, 132),
            (59, 144),
        ],
        0x73534d,
    );
    p.poly(
        &[(108, 118), (130, 117), (147, 129), (161, 142), (134, 144)],
        0x51515d,
    );
    p.line((31, 139), (47, 130), 2, 0xb67e62);
    p.line((117, 127), (134, 132), 2, 0x81717b);
    p.line((138, 131), (148, 140), 1, 0x9b8490);
    for i in 0..5 {
        p.r(35 + i * 5, 139 - i, 2, 2, 0x9c695b);
    }
    p.r(142, 136, 9, 5, 0x9d7657);
    p.r(143, 137, 6, 2, 0xd6ac7d);

    // The part tilts in the opposite direction to the cheek highlights.
    p.poly(
        &[
            (36, 77),
            (33, 53),
            (42, 30),
            (62, 14),
            (86, 7),
            (113, 10),
            (131, 24),
            (141, 42),
            (143, 65),
            (135, 94),
            (129, 116),
            (116, 126),
            (95, 112),
            (65, 113),
            (47, 99),
            (38, 89),
        ],
        0x1b2533,
    );
    p.poly(
        &[
            (44, 71),
            (37, 53),
            (44, 35),
            (65, 18),
            (85, 12),
            (107, 15),
            (117, 21),
            (101, 25),
            (82, 25),
            (67, 38),
            (59, 59),
            (54, 90),
            (48, 102),
            (39, 90),
        ],
        0x374957,
    );
    p.poly(
        &[
            (92, 110),
            (107, 112),
            (122, 102),
            (131, 80),
            (141, 55),
            (141, 68),
            (134, 98),
            (129, 121),
            (117, 127),
            (103, 119),
        ],
        0x384555,
    );
    p.poly(
        &[
            (58, 48),
            (78, 33),
            (102, 28),
            (121, 35),
            (130, 48),
            (130, 68),
            (119, 92),
            (105, 107),
            (88, 111),
            (74, 104),
            (64, 92),
            (61, 75),
            (49, 77),
            (46, 64),
            (50, 56),
        ],
        0x5a454a,
    );
    p.poly(
        &[
            (60, 51),
            (81, 33),
            (102, 31),
            (120, 40),
            (127, 54),
            (123, 73),
            (113, 93),
            (103, 104),
            (91, 107),
            (77, 101),
            (67, 88),
            (60, 73),
        ],
        0xc68772,
    );
    p.poly(
        &[
            (60, 56),
            (79, 42),
            (99, 36),
            (106, 40),
            (104, 56),
            (92, 68),
            (90, 82),
            (96, 86),
            (88, 102),
            (76, 96),
            (67, 80),
        ],
        0xe3aa84,
    );
    p.poly(
        &[
            (106, 43),
            (118, 43),
            (127, 55),
            (123, 73),
            (114, 90),
            (103, 103),
            (92, 102),
            (99, 87),
            (105, 77),
            (100, 66),
        ],
        0xa76f66,
    );
    p.poly(
        &[
            (61, 65),
            (57, 57),
            (51, 57),
            (47, 62),
            (48, 72),
            (57, 77),
            (64, 76),
        ],
        0xb3746b,
    );
    p.poly(
        &[(55, 60), (59, 64), (54, 66), (54, 71), (51, 69), (50, 63)],
        0xe5a386,
    );
    p.poly(
        &[
            (94, 56),
            (100, 62),
            (101, 72),
            (106, 77),
            (101, 80),
            (93, 78),
            (92, 75),
        ],
        0xeeb38f,
    );
    p.r(97, 77, 5, 2, 0x7d504e);
    p.poly(
        &[(68, 77), (78, 72), (87, 76), (84, 86), (73, 86)],
        0xbb7868,
    );
    p.poly(
        &[(109, 72), (118, 70), (120, 76), (115, 84), (108, 83)],
        0xb37669,
    );
    p.dots(
        &[
            (72, 74),
            (76, 76),
            (81, 73),
            (72, 79),
            (78, 80),
            (115, 74),
            (117, 77),
        ],
        0xa26560,
    );
    p.line((81, 101), (92, 105), 2, 0xf1ba95);

    let (brow, eye, lip) = match expression {
        Expression::Tense => (
            [(69, 53), (85, 57), (107, 57), (121, 52)],
            8,
            [(87, 91), (101, 90), (108, 92)],
        ),
        Expression::Working => (
            [(70, 55), (86, 54), (106, 54), (120, 55)],
            6,
            [(88, 91), (99, 93), (107, 91)],
        ),
        Expression::Relieved => (
            [(68, 57), (86, 54), (107, 54), (120, 58)],
            4,
            [(86, 88), (99, 95), (109, 87)],
        ),
    };
    p.line(brow[0], brow[1], 3, 0x46353c);
    p.line(brow[2], brow[3], 3, 0x483a43);
    for (x, y) in [(72, 61), (106, 60)] {
        p.poly(
            &[
                (x, y + 2),
                (x + 5, y),
                (x + 13, y + 1),
                (x + 16, y + 3),
                (x + 12, y + eye),
                (x + 4, y + eye),
            ],
            0x594453,
        );
        p.r(x + 4, y + 2, 9, (eye - 1).max(2), 0xe1ccad);
        p.r(x + 8, y + 1, 4, eye, 0x2c414b);
        p.r(x + 8, y + 2, 1, 2, 0xc0ebe1);
    }
    p.line(lip[0], lip[1], 2, 0x6a444a);
    p.line(lip[1], lip[2], 2, 0x6a444a);
    p.r(94, 94, 8, 2, 0xd5947e);
    if expression == Expression::Relieved {
        p.r(94, 92, 9, 1, 0xecc2a8);
    }

    // Edge-lit hair and narrow cartographer loupe. The pupil remains readable.
    p.poly(
        &[
            (38, 58),
            (40, 38),
            (52, 23),
            (74, 13),
            (96, 11),
            (116, 17),
            (124, 24),
            (114, 31),
            (104, 29),
            (87, 32),
            (74, 44),
            (61, 59),
            (52, 68),
            (49, 89),
            (46, 92),
            (47, 67),
        ],
        0x263542,
    );
    p.poly(
        &[
            (43, 50),
            (49, 32),
            (64, 23),
            (80, 16),
            (97, 14),
            (111, 20),
            (91, 24),
            (77, 27),
            (67, 39),
            (53, 49),
            (49, 62),
        ],
        0x4f6873,
    );
    p.line((47, 44), (62, 29), 2, 0x78949a);
    p.line((64, 29), (83, 22), 1, 0x98b1ad);
    p.line((45, 62), (57, 51), 2, 0x5d8388);
    p.line((126, 31), (135, 46), 2, 0x6b8793);
    p.line((134, 75), (126, 94), 2, 0x526d7d);
    p.line((55, 59), (67, 60), 2, 0x72594d);
    p.poly(
        &[
            (67, 59),
            (71, 56),
            (84, 55),
            (91, 58),
            (93, 66),
            (88, 73),
            (75, 75),
            (68, 70),
        ],
        0xbe9264,
    );
    // Lens cutout reconstructed with a clear tinge, open enough for the variable eyes.
    p.poly(
        &[
            (70, 60),
            (74, 58),
            (84, 57),
            (90, 61),
            (90, 66),
            (86, 70),
            (76, 72),
            (71, 68),
        ],
        0x927f72,
    );
    p.r(73, 62, 12, eye.max(4) - 1, 0xacae9a);
    p.r(78, 61, 4, eye.max(4), 0x293d45);
    p.r(78, 62, 1, 2, 0xc6f5dd);
    p.line((73, 59), (83, 57), 1, 0xe4c191);
    p.line((90, 61), (95, 60), 2, 0xc99265);
    p.line((94, 59), (105, 58), 1, 0x896852);
    p.dots(&[(49, 69), (48, 75), (140, 128)], 0xd1a96e);

    // Teal scarf ties off under the chin; map pin and repair stitches.
    p.poly(
        &[
            (63, 102),
            (73, 98),
            (91, 107),
            (109, 103),
            (124, 95),
            (128, 104),
            (119, 119),
            (108, 124),
            (101, 142),
            (75, 144),
            (69, 128),
            (64, 117),
        ],
        0x233d48,
    );
    p.poly(
        &[
            (64, 104),
            (75, 103),
            (87, 110),
            (103, 109),
            (121, 101),
            (121, 108),
            (112, 116),
            (97, 121),
            (78, 118),
            (69, 111),
        ],
        0x4a837f,
    );
    p.poly(
        &[
            (77, 119),
            (89, 123),
            (100, 122),
            (95, 143),
            (79, 143),
            (73, 130),
        ],
        0x395e66,
    );
    p.poly(
        &[(82, 122), (88, 126), (89, 141), (82, 142), (79, 130)],
        0x589390,
    );
    p.line((70, 106), (83, 113), 2, 0x88af9f);
    p.line((100, 113), (117, 105), 2, 0x75a398);
    p.line((76, 128), (79, 138), 2, 0x586f77);
    for i in 0..6 {
        p.r(97 + i * 3, 119 - i / 2, 1, 2, 0x75908b);
    }
    p.poly(
        &[(87, 113), (92, 111), (97, 115), (93, 120), (88, 117)],
        0xa67b53,
    );
    p.r(91, 113, 3, 2, 0xe9b178);
}

pub fn draw(out: &mut [u8], x: i32, y: i32, person: Recipient, expression: Expression) {
    font::rect(out, x, y, PANEL_W, PANEL_H, FRAME);
    font::rect(out, x + 1, y + 1, PANEL_W - 2, PANEL_H - 2, INK);
    font::seam(out, x, y, PANEL_W, PANEL_H, BRASS, 0x5b4538);
    let d = font::density(out);
    let mut p = Ink {
        out,
        x: (x + 1) * d,
        y: (y + 1) * d,
        d,
    };
    backing(&mut p, person);
    match person {
        Recipient::Foma => foma(&mut p, expression),
        Recipient::Sonya => sonya(&mut p, expression),
    }
    font::rect(out, x + 1, y + 37, PANEL_W - 2, 5, INK);
    // Compact 4/5-letter visible name below the bezel. The plate never owns focus.
    let name = if person == Recipient::Foma {
        "ФОМА"
    } else {
        "СОНЯ"
    };
    let col = if person == Recipient::Foma { IVO } else { COOL };
    font::label(out, name, x + 10, y + 35, 1, col);
    font::bolt(out, x + 4, y + 39);
    font::bolt(out, x + 43, y + 39);
}

#[cfg(test)]
mod tests {
    use super::*;
    use sparkshaft::story_act::Witness;

    fn art(person: Recipient, expression: Expression, x: i32, y: i32) -> Vec<u8> {
        let mut native = vec![0; 1536 * 864 * 4];
        draw(&mut native, x, y, person, expression);
        native
    }

    #[test]
    fn expressions_come_from_only_the_named_speaker_and_known_story_states() {
        assert_eq!(foma_act(Act::Unheard), Expression::Tense);
        assert_eq!(foma_act(Act::HasMembrane), Expression::Working);
        assert_eq!(
            foma_act(Act::Resolved(Choice::SoundIt)),
            Expression::Relieved
        );
        assert_eq!(foma_relay(Relay::Grounded), Expression::Working);
        let done = Roster::Warned(Witness::Lamp, Recipient::Sonya);
        assert_eq!(speaker(done, Recipient::Sonya), Expression::Relieved);
        assert_eq!(speaker(done, Recipient::Foma), Expression::Working);
        for who in [Recipient::Foma, Recipient::Sonya] {
            let poses = [Expression::Tense, Expression::Working, Expression::Relieved]
                .map(|e| art(who, e, 39, 32));
            for i in 0..3 {
                for j in i + 1..3 {
                    let changed = poses[i]
                        .chunks_exact(4)
                        .zip(poses[j].chunks_exact(4))
                        .filter(|(p, q)| p != q)
                        .count();
                    assert!(
                        changed >= 150 && changed < 2100,
                        "expressions change only the face: {changed}"
                    );
                }
            }
        }
        let a = art(Recipient::Foma, Expression::Working, 39, 32);
        let b = art(Recipient::Sonya, Expression::Working, 39, 32);
        assert!(
            a.chunks_exact(4)
                .zip(b.chunks_exact(4))
                .filter(|(p, q)| p != q)
                .count()
                > 12_000
        );
    }

    #[test]
    fn art_keeps_exact_width_height_and_gaps_at_two_and_three_times_resolution() {
        for (x, y, right_limit, bottom_limit) in [(39, 32, 345, 82), (24, 69, 80, 163)] {
            let native = art(Recipient::Sonya, Expression::Working, x, y);
            for (w, h) in [(768_usize, 432_usize), (1152, 648)] {
                let d = w / 384;
                let mut actual = (w, h, 0, 0);
                for py in 0..h {
                    let sy = ((2 * py + 1) * 864) / (2 * h);
                    for px in 0..w {
                        let sx = ((2 * px + 1) * 1536) / (2 * w);
                        if native[(sy * 1536 + sx) * 4 + 3] != 0 {
                            actual = (
                                actual.0.min(px),
                                actual.1.min(py),
                                actual.2.max(px),
                                actual.3.max(py),
                            );
                        }
                    }
                }
                let expected = (
                    x as usize * d,
                    y as usize * d,
                    (x + PANEL_W) as usize * d - 1,
                    (y + PANEL_H) as usize * d - 1,
                );
                assert_eq!(actual, expected, "native nearest at {w}x{h}");
                assert!(actual.2 < right_limit * d && actual.3 < bottom_limit * d);
            }
            // Native 4x drawing is finer than the 384 canvas: hundreds of
            // occupied logical cells contain multiple authored color samples.
            let mut detailed = 0;
            for dy in (y * 4 + 8)..((y + PANEL_H - 2) * 4) {
                if dy % 4 != 0 {
                    continue;
                }
                for dx in ((x + 2) * 4)..((x + PANEL_W - 2) * 4) {
                    if dx % 4 != 0 {
                        continue;
                    }
                    let first = ((dy * 1536 + dx) * 4) as usize;
                    if (0..4).any(|v| {
                        (0..4).any(|u| {
                            let other = (((dy + v) * 1536 + dx + u) * 4) as usize;
                            native[first..first + 4] != native[other..other + 4]
                        })
                    }) {
                        detailed += 1;
                    }
                }
            }
            assert!(
                detailed > 350,
                "expected authored subpixels; got {detailed}"
            );
        }
    }
}
