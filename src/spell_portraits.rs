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
}
