// SPDX-License-Identifier: GPL-3.0-only
//! Engraved enamel spell seals; the catalogue ID controls their physical motifs.
use sparkshaft::magic_catalog::{Effect, spell};

type Rgb = [u8; 3];
const EMPTY: Rgb = [0; 3];
const I: usize = 7;

// Tint and secondary accents are independent from each silhouette.
const SCHOOL: [(Rgb, Rgb, Rgb); 5] = [
    ([181, 151, 248], [113, 249, 159], [70, 48, 116]),
    ([255, 146, 69], [255, 227, 111], [138, 55, 53]),
    ([123, 217, 255], [210, 250, 255], [43, 94, 164]),
    ([255, 105, 131], [255, 179, 93], [134, 37, 77]),
    ([110, 242, 195], [160, 212, 255], [37, 115, 111]),
];
const SIDE: [[u8; 5]; 5] = [
    [2, 1, 3, 2, 1],
    [1, 3, 1, 2, 1],
    [3, 0, 3, 0, 3],
    [1, 2, 3, 1, 2],
    [0, 2, 3, 2, 0],
];
const TRACK: [(usize, usize); 10] = [
    (1, 2),
    (1, 3),
    (1, 4),
    (1, 5),
    (2, 3),
    (2, 4),
    (2, 5),
    (3, 4),
    (3, 5),
    (4, 5),
];
const CROWNS: [(usize, usize); 15] = [
    (0, 1),
    (0, 2),
    (0, 3),
    (0, 4),
    (0, 5),
    (0, 6),
    (1, 2),
    (1, 3),
    (1, 4),
    (1, 5),
    (1, 6),
    (2, 3),
    (2, 4),
    (2, 5),
    (2, 6),
];

fn press(effect: Effect) -> [u8; 5] {
    use Effect::*;
    match effect {
        None => [4, 14, 31, 14, 4],
        Burst => [21, 14, 31, 14, 21],
        Burn => [4, 6, 13, 31, 14],
        Chill => [21, 14, 4, 14, 21],
        Freeze => [14, 27, 17, 27, 14],
        Drain => [17, 21, 21, 14, 4],
        Mark => [4, 10, 17, 10, 4],
        Ward => [31, 17, 21, 14, 4],
        Push => [4, 6, 31, 6, 4],
        Pull => [4, 12, 31, 12, 4],
        Blink => [17, 2, 4, 8, 17],
        Dash => [16, 8, 27, 10, 4],
        Echo => [21, 10, 4, 10, 21],
        Frenzy => [7, 28, 14, 7, 28],
        Reflect => [17, 19, 21, 25, 17],
        Cleanse => [4, 14, 21, 4, 4],
        Mend => [4, 4, 31, 4, 4],
        Haste => [20, 10, 5, 10, 20],
    }
}

type Stamp = [[Rgb; I]; I];
fn spell_stamp(id: u16) -> Option<Stamp> {
    let model = spell(id)?;
    let index = usize::from(id);
    let school = index / 30;
    let tier = usize::from(model.tier - 1);
    let (main, gem, sh) = SCHOOL[school];
    let mut stamp = [[EMPTY; I]; I];
    let (a, b) = CROWNS[school * 3 + tier];
    stamp[0][a] = main;
    stamp[0][b] = gem;
    let (a, b) = TRACK[index % 10];
    stamp[6][a] = gem;
    stamp[6][b] = main;
    let foreground = press(model.primary);
    let counter = press(model.secondary);
    for y in 0..5 {
        let edges = SIDE[school][y];
        if edges & 1 != 0 {
            stamp[y + 1][0] = if y % 2 == 0 { main } else { sh };
        }
        if edges & 2 != 0 {
            stamp[y + 1][6] = if y % 2 == 0 { sh } else { main };
        }
        for x in 0..5 {
            let bit = 1 << (4 - x);
            let fg = foreground[y] & bit != 0;
            let bg = model.secondary != Effect::None && counter[y] & bit != 0;
            stamp[y + 1][x + 1] = match (fg, bg) {
                (true, true) => gem,
                (true, false) => main,
                (false, true) => sh,
                (false, false) => EMPTY,
            };
        }
    }
    Some(stamp)
}

// `1` is the forged silhouette, `2` the enamel inlay, `3` the live crystal.
const RELICS: [([&str; 7], Rgb, Rgb, Rgb); 7] = [
    (
        [
            "....13.", "...133.", "..123..", ".1221..", "1221...", "131....", "11.....",
        ],
        [54, 133, 173],
        [111, 229, 248],
        [224, 254, 255],
    ),
    (
        [
            "..111..", ".13331.", "..22.1.", ".1221..", ".1.22..", ".13331.", "..111..",
        ],
        [92, 139, 145],
        [111, 225, 199],
        [225, 254, 180],
    ),
    (
        [
            "...3...", "..13...", "..212..", ".12221.", ".12321.", "..111..", "...1...",
        ],
        [150, 76, 45],
        [241, 151, 78],
        [255, 227, 129],
    ),
    (
        [
            "1.111.1", ".12221.", "1223221", "1233321", "1223221", ".12221.", "1.111.1",
        ],
        [92, 66, 143],
        [184, 127, 244],
        [249, 208, 255],
    ),
    (
        [
            "..131..", ".12.21.", "12...21", "3.....3", "12...21", ".12.21.", "..111..",
        ],
        [68, 91, 144],
        [111, 221, 242],
        [226, 254, 255],
    ),
    (
        [
            "..131..", ".12221.", "1231321", "1233321", ".11111.", "..1.1..", ".1...1.",
        ],
        [109, 70, 95],
        [232, 123, 169],
        [255, 214, 178],
    ),
    (
        [
            ".31...1", "...3.2.", "...23..", "1223221", "..32...", ".2.3...", "1...13.",
        ],
        [98, 60, 101],
        [253, 169, 85],
        [255, 239, 154],
    ),
];

fn relic_stamp(index: usize) -> Option<Stamp> {
    let (rows, frame, inlay, crystal) = *RELICS.get(index)?;
    let mut out = [[EMPTY; I]; I];
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.bytes().take(I).enumerate() {
            out[y][x] = match ch {
                b'1' => frame,
                b'2' => inlay,
                b'3' => crystal,
                _ => EMPTY,
            };
        }
    }
    Some(out)
}

fn mix(a: Rgb, b: Rgb, wa: u16) -> Rgb {
    std::array::from_fn(|i| ((u16::from(a[i]) * wa + u16::from(b[i]) * (8 - wa)) / 8) as u8)
}

pub(super) fn draw(
    out: &mut [u8],
    id: usize,
    relic: bool,
    x: i32,
    y: i32,
    scale: i32,
    muted: bool,
) {
    let Some(stamp) = (if relic {
        relic_stamp(id)
    } else {
        u16::try_from(id).ok().and_then(spell_stamp)
    }) else {
        return;
    };
    let native = out.len() >= 1536 * 864 * 4;
    let density = if native { 4 } else { 1 };
    let (w, h) = (384 * density, 216 * density);
    let cell = scale * density;
    for (sy, row) in stamp.iter().enumerate() {
        for (sx, base) in row.iter().copied().enumerate() {
            if base == EMPTY {
                continue;
            }
            let tint = if muted {
                mix(base, [105, 116, 140], 3)
            } else {
                base
            };
            let top = sy == 0 || stamp[sy - 1][sx] == EMPTY;
            let side = sx == 0 || stamp[sy][sx - 1] == EMPTY;
            let floor = sy == I - 1 || stamp[sy + 1][sx] == EMPTY;
            let right = sx == I - 1 || stamp[sy][sx + 1] == EMPTY;
            for dy in 0..cell {
                for dx in 0..cell {
                    let fx = cell - 1 - dx;
                    let fy = cell - 1 - dy;
                    if native
                        && ((top && side && dy + dx < scale) || (right && floor && fy + fx < scale))
                    {
                        continue;
                    }
                    let (px, py) = (
                        x * density + sx as i32 * cell + dx,
                        y * density + sy as i32 * cell + dy,
                    );
                    if !(0..w).contains(&px) || !(0..h).contains(&py) {
                        continue;
                    }
                    let color = if native && (top && dy == 0 || side && dx == 0) {
                        mix(tint, [255, 237, 197], 5)
                    } else if native && (floor && fy == 0 || right && fx == 0) {
                        mix(tint, [26, 28, 48], 5)
                    } else if native
                        && scale >= 3
                        && top
                        && dy == scale + 1
                        && dx >= scale
                        && fx >= scale
                    {
                        // Thin enamel lip, plus a recessed metallic shoulder at card zoom.
                        mix(tint, [224, 232, 241], 6)
                    } else if native
                        && scale >= 3
                        && floor
                        && fy < scale
                        && dx > scale
                        && fx > scale
                    {
                        mix(tint, [33, 39, 67], 6)
                    } else if native && scale >= 3 && top && side && dy == dx && dx <= scale + 2 {
                        mix(tint, [240, 216, 182], 4)
                    } else {
                        tint
                    };
                    let ix = ((py * w + px) * 4) as usize;
                    out[ix..ix + 4].copy_from_slice(&[color[0], color[1], color[2], 255]);
                }
            }
        }
    }
    if native && scale >= 3 && !relic {
        let model = spell(id as u16).expect("stamp already validated");
        portrait(
            out,
            (x * density, y * density),
            scale * density * 7,
            id,
            model,
            muted,
        );
    }
}

struct Engraver<'a> {
    out: &'a mut [u8],
    x: i32,
    y: i32,
    size: i32,
}
impl Engraver<'_> {
    fn pixel(&mut self, x: i32, y: i32, c: Rgb) {
        if !(0..self.size).contains(&x) || !(0..self.size).contains(&y) {
            return;
        }
        let (x, y) = (self.x + x, self.y + y);
        if !(0..1536).contains(&x) || !(0..864).contains(&y) {
            return;
        }
        let ix = ((y * 1536 + x) * 4) as usize;
        self.out[ix..ix + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
    }
    fn poly(&mut self, verts: &[(i32, i32)], color: Rgb) {
        let size = self.size;
        let v: Vec<_> = verts
            .iter()
            .map(|(x, y)| (x * size / 112, y * size / 112))
            .collect();
        let ymin = v.iter().map(|p| p.1).min().unwrap_or(0);
        let ymax = v.iter().map(|p| p.1).max().unwrap_or(0);
        for y in ymin..ymax {
            let mut xs = Vec::new();
            for ((ax, ay), (bx, by)) in v.iter().zip(v.iter().cycle().skip(1)) {
                if (*ay <= y && *by > y) || (*by <= y && *ay > y) {
                    xs.push(ax + (y - ay) * (bx - ax) / (by - ay));
                }
            }
            xs.sort_unstable();
            for p in xs.chunks_exact(2) {
                for x in p[0]..=p[1] {
                    self.pixel(x, y, color);
                }
            }
        }
    }
    fn path(&mut self, points: &[(i32, i32)], thick: i32, c: Rgb) {
        let r = (thick * self.size / 112).max(1);
        for v in points.windows(2) {
            let ((x, y), (u, v)) = (v[0], v[1]);
            let (x, y, u, v) = (
                x * self.size / 112,
                y * self.size / 112,
                u * self.size / 112,
                v * self.size / 112,
            );
            let d = (u - x).abs().max((v - y).abs()).max(1);
            for k in 0..=d {
                let (a, b) = (x + (u - x) * k / d, y + (v - y) * k / d);
                for i in -r..=r {
                    for j in -r..=r {
                        if i * i + j * j <= r * r {
                            self.pixel(a + i, b + j, c);
                        }
                    }
                }
            }
        }
    }
}

fn portrait(
    out: &mut [u8],
    at: (i32, i32),
    size: i32,
    id: usize,
    model: &sparkshaft::magic_catalog::Spell,
    muted: bool,
) {
    let (main, gem, sh) = SCHOOL[id / 30];
    let (main, gem, sh) = if muted {
        (
            mix(main, [127, 127, 143], 3),
            mix(gem, [127, 127, 143], 3),
            mix(sh, [127, 127, 143], 3),
        )
    } else {
        (main, gem, sh)
    };
    let ink = [20, 25, 40];
    let mut e = Engraver {
        out,
        x: at.0,
        y: at.1,
        size,
    };
    // Keep crown/chassis and lower double punch as the individual ID engraving.
    let shell = [
        (39, 19),
        (73, 19),
        (91, 34),
        (92, 71),
        (76, 92),
        (34, 92),
        (18, 73),
        (18, 34),
    ];
    e.poly(&shell, mix(main, ink, 3));
    e.poly(
        &[
            (42, 24),
            (69, 24),
            (85, 36),
            (85, 70),
            (73, 86),
            (37, 86),
            (24, 71),
            (24, 36),
        ],
        ink,
    );
    e.path(&[(20, 34), (39, 19), (73, 19), (91, 34)], 1, main);
    e.path(&[(20, 74), (34, 92), (76, 92), (90, 72)], 1, sh);

    let form: &[(i32, i32)] = match model.primary {
        Effect::None => &[(56, 29), (73, 52), (56, 77), (39, 52)],
        Effect::Burst => &[
            (40, 33),
            (71, 33),
            (81, 46),
            (76, 65),
            (65, 66),
            (64, 78),
            (49, 78),
            (47, 66),
            (36, 64),
            (31, 48),
        ],
        Effect::Burn => &[
            (57, 29),
            (68, 45),
            (66, 53),
            (74, 45),
            (79, 57),
            (77, 68),
            (69, 77),
            (46, 78),
            (36, 69),
            (34, 58),
            (43, 43),
            (48, 51),
            (51, 39),
        ],
        Effect::Freeze => &[(46, 33), (68, 33), (81, 52), (69, 74), (48, 76), (33, 58)],
        Effect::Drain => &[
            (56, 30),
            (64, 44),
            (72, 54),
            (74, 64),
            (69, 75),
            (56, 80),
            (43, 75),
            (37, 64),
            (36, 54),
            (48, 42),
        ],
        Effect::Mark => &[
            (30, 54),
            (42, 42),
            (56, 39),
            (72, 43),
            (82, 54),
            (70, 66),
            (55, 69),
            (43, 65),
        ],
        Effect::Ward => &[
            (32, 39),
            (45, 39),
            (56, 31),
            (67, 38),
            (80, 39),
            (76, 61),
            (67, 72),
            (56, 79),
            (45, 73),
            (35, 61),
        ],
        Effect::Blink => &[
            (54, 30),
            (77, 30),
            (64, 47),
            (77, 47),
            (45, 79),
            (51, 58),
            (37, 58),
        ],
        Effect::Dash => &[
            (31, 43),
            (56, 43),
            (56, 34),
            (80, 54),
            (55, 73),
            (55, 64),
            (31, 64),
            (42, 54),
        ],
        Effect::Frenzy => &[
            (34, 75),
            (36, 56),
            (48, 35),
            (65, 31),
            (57, 47),
            (72, 38),
            (80, 41),
            (64, 56),
            (77, 55),
            (69, 69),
            (56, 78),
        ],
        Effect::Reflect => &[
            (47, 32),
            (66, 32),
            (77, 44),
            (77, 64),
            (66, 76),
            (47, 76),
            (36, 64),
            (36, 44),
        ],
        Effect::Mend => &[
            (48, 34),
            (64, 34),
            (64, 46),
            (76, 46),
            (76, 62),
            (64, 62),
            (64, 74),
            (48, 74),
            (48, 62),
            (36, 62),
            (36, 46),
            (48, 46),
        ],
        _ => &[],
    };
    if !form.is_empty() {
        e.poly(form, main);
        e.path(form, 1, gem);
    }
    let jewel = |e: &mut Engraver<'_>, x, y, r, c| {
        e.poly(&[(x, y - r), (x + r, y), (x, y + r), (x - r, y)], c)
    };
    match model.primary {
        Effect::Burst => {
            jewel(&mut e, 45, 52, 7, ink);
            jewel(&mut e, 67, 52, 7, ink);
            e.path(&[(51, 72), (59, 72)], 1, ink);
        }
        Effect::Burn => {
            e.poly(&[(56, 53), (65, 66), (62, 73), (52, 73), (48, 68)], gem);
        }
        Effect::Chill => {
            for (to, a, b) in [
                ((56, 32), (51, 37), (61, 37)),
                ((56, 76), (50, 70), (62, 70)),
                ((34, 42), (43, 41), (41, 51)),
                ((78, 42), (70, 40), (71, 51)),
                ((34, 66), (42, 67), (40, 57)),
                ((78, 66), (71, 68), (72, 57)),
            ] {
                e.path(&[(56, 54), to], 2, main);
                e.path(&[a, to, b], 1, gem);
            }
            jewel(&mut e, 56, 54, 5, gem);
        }
        Effect::Freeze => {
            e.poly(&[(46, 37), (60, 44), (56, 67), (38, 57)], gem);
            e.path(&[(60, 44), (75, 52), (69, 65), (56, 67)], 1, sh);
        }
        Effect::Drain => {
            e.path(&[(55, 44), (48, 54), (47, 63), (52, 69)], 2, gem);
            jewel(&mut e, 56, 64, 5, sh);
        }
        Effect::Mark => {
            jewel(&mut e, 56, 54, 12, ink);
            jewel(&mut e, 56, 54, 6, gem);
        }
        Effect::Ward => {
            e.path(
                &[
                    (56, 40),
                    (48, 45),
                    (42, 45),
                    (46, 61),
                    (56, 69),
                    (66, 61),
                    (70, 45),
                    (64, 45),
                    (56, 40),
                ],
                2,
                gem,
            );
        }
        Effect::Push | Effect::Pull => {
            let inward = model.primary == Effect::Pull;
            e.path(&[(40, 42), (55, 55), (40, 68)], 3, main);
            e.path(&[(55, 42), (70, 55), (55, 68)], 3, gem);
            if inward {
                e.path(&[(74, 36), (78, 36), (78, 74), (74, 74)], 2, main);
            } else {
                e.path(&[(33, 39), (30, 55), (33, 71)], 2, sh);
                e.path(&[(64, 42), (79, 55), (64, 68)], 1, main);
            }
        }
        Effect::Echo => {
            e.path(
                &[
                    (42, 42),
                    (53, 34),
                    (68, 36),
                    (78, 48),
                    (78, 61),
                    (66, 73),
                    (52, 75),
                    (39, 65),
                    (34, 54),
                ],
                2,
                main,
            );
            e.path(
                &[
                    (64, 44),
                    (55, 44),
                    (47, 50),
                    (47, 59),
                    (53, 64),
                    (63, 63),
                    (67, 56),
                    (63, 52),
                    (56, 52),
                ],
                2,
                gem,
            );
        }
        Effect::Reflect => {
            e.path(&[(46, 62), (62, 43), (66, 43), (50, 63)], 1, gem);
            e.path(&[(56, 64), (66, 53)], 1, ink);
        }
        Effect::Cleanse => {
            jewel(&mut e, 56, 53, 18, main);
            jewel(&mut e, 56, 53, 8, gem);
            for (x, y, r) in [(36, 40, 5), (75, 40, 5), (38, 70, 4), (73, 70, 4)] {
                jewel(&mut e, x, y, r, gem);
            }
        }
        Effect::Haste => {
            e.path(&[(39, 40), (56, 53), (39, 67)], 3, main);
            e.path(&[(51, 39), (69, 53), (51, 68)], 3, gem);
            e.path(&[(32, 46), (42, 46)], 1, sh);
            e.path(&[(31, 58), (40, 58)], 1, gem);
            e.path(&[(64, 36), (81, 53), (64, 71)], 1, main);
        }
        _ => {}
    }

    // Secondary effect stamped in a separate small silver slot; tiers are physical bars.
    if model.secondary != Effect::None {
        e.poly(
            &[
                (76, 68),
                (92, 68),
                (98, 74),
                (98, 89),
                (92, 95),
                (76, 95),
                (71, 89),
                (71, 74),
            ],
            sh,
        );
        e.poly(
            &[
                (77, 70),
                (91, 70),
                (95, 75),
                (95, 89),
                (90, 92),
                (77, 92),
                (73, 88),
                (73, 75),
            ],
            ink,
        );
        for (y, r) in press(model.secondary).into_iter().enumerate() {
            for x in 0..5 {
                if r & (16 >> x) != 0 {
                    let (x, y) = (76 + x * 3, 74 + y as i32 * 3);
                    e.path(&[(x, y), (x + 1, y)], 1, gem);
                }
            }
        }
    }
    for i in 0..i32::from(model.tier) {
        let x = 22 + 6 * i;
        e.path(&[(x, 89), (x + 3, 84)], 1, gem);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn primary_symbol_is_a_distinct_native_silhouette_without_catalogue_engraving() {
        use Effect::*;
        let effects = [
            None, Burst, Burn, Chill, Freeze, Drain, Mark, Ward, Push, Pull, Blink, Dash, Echo,
            Frenzy, Reflect, Cleanse, Mend, Haste,
        ];
        let mut motifs = BTreeSet::new();
        let mut model = *spell(0).expect("first spell");
        model.secondary = None;
        for primary in effects {
            model.primary = primary;
            let mut out = vec![0; 1536 * 864 * 4];
            portrait(&mut out, (0, 0), 112, 0, &model, false);
            let mut central = Vec::new();
            for y in 29..81 {
                for x in 29..83 {
                    let i = (y * 1536 + x) * 4;
                    central.push(out[i..i + 3] != [20, 25, 40]);
                }
            }
            assert!(
                central.iter().filter(|&&b| b).count() > 70,
                "tiny {primary:?}"
            );
            assert!(motifs.insert(central), "duplicate {primary:?}");
        }
        let mut a = vec![0; 1536 * 864 * 4];
        let mut b = a.clone();
        let mut c = a.clone();
        model.primary = Ward;
        portrait(&mut a, (0, 0), 112, 0, &model, false);
        model.secondary = Drain;
        portrait(&mut b, (0, 0), 112, 0, &model, false);
        model.tier = 3;
        portrait(&mut c, (0, 0), 112, 0, &model, false);
        assert!(a != b && b != c && a != c);
    }
}
