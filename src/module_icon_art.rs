// SPDX-License-Identifier: GPL-3.0-only
//! Hand-authored enamel stamps, in Effect::ALL order.
const ART: [(&str, u32); 10] = [
    (
        "...###.../..#***#../.#*...*#./#*.....*./#*...*.../...**#.../..*#####./....###..",
        0xe9a76d,
    ),
    (
        ".......#./......#*./.....#**./....#**../...#**.../..#**..../.#**...../#**......",
        0x8bd9d8,
    ),
    (
        "#*.....*#/.#*...*#./..#*.*#../...#*#.../....*..../....*..../....*..../...###...",
        0xcde483,
    ),
    (
        "..####.../.*#..##../.*#..#*../..####*#./...*#..#./...##..*./....####./.........",
        0x89b9f4,
    ),
    (
        "..*#.#*../.*#...#*./*#..*..#*/#..*#*..#/#...*...#/*#.....#*/.*#...#*./..*#.#*..",
        0xef91b2,
    ),
    (
        "..*****../..*#.#*../..*****../........./....#####/....#...#/....#####/.........",
        0xbba9ed,
    ),
    (
        "....*..../.###*###./.#..*..#./**..*..**/.#.....#./.###*###./....*..../.........",
        0xf8cf71,
    ),
    (
        "....*..../...**...#/...*#..#*/..*#..#*./......*../.*......./***#...../.##......",
        0xaacdce,
    ),
    (
        ".....##../....#*.../...#*..../..#****#./..####*../.....*.../....*..../...*.....",
        0xff8f75,
    ),
    (
        "#**...**#/#*#...#*#/#*#...#*#/#*#...#*#/#*#...#*#/#*#...#*#/#*#...#*#/#**...**#",
        0x86e5c3,
    ),
];
const NUMBERS: [u16; 7] = [
    0b111_101_101_101_111,
    0b010_110_010_010_111,
    0b111_001_111_100_111,
    0b111_001_111_001_111,
    0b101_101_111_001_001,
    0b111_100_111_001_111,
    0b111_100_111_101_111,
];

pub fn draw(out: &mut [u8], family: usize, x: i32, y: i32, rank: u8, usable: bool) {
    let (art, tint) = ART[family];
    let rank = rank.min(6);
    let mut native = if crate::hi_canvas::is_native(out) {
        Some(crate::hi_canvas::Canvas::new(out))
    } else {
        None
    };
    let energized = usable || rank > 0;
    for (i, row) in art.split('/').enumerate() {
        for (j, cell) in row.bytes().enumerate() {
            let color = match (cell, energized) {
                (b'*', true) => tint,
                (b'#', true) => 0xb78763,
                (b'*', false) => 0x9e8b79,
                (b'#', false) => 0x715747,
                _ => continue,
            };
            let (u, v) = (x + 3 + j as i32 * 2, y + 2 + i as i32 * 2);
            if let Some(c) = &mut native {
                c.rect(u * 4, v * 4, 8, 8, color);
                c.rect(u * 4, v * 4 + 7, 8, 1, 0x554032);
                if cell == b'*' {
                    c.rect(
                        u * 4 + 1,
                        v * 4 + 1,
                        6,
                        1,
                        if energized { 0xf6e8c1 } else { 0xb2a18b },
                    );
                }
            } else {
                crate::font::rect(out, u, v, 2, 2, color);
            }
        }
    }
    let mut stamp = |u: i32, v: i32, w: i32, h: i32, color| {
        if let Some(c) = &mut native {
            c.rect(u * 4, v * 4, w * 4, h * 4, color);
        } else {
            crate::font::rect(out, u, v, w, h, color);
        }
    };
    for i in 0..6 {
        stamp(
            x + 2 + i * 2,
            y + 19,
            1,
            2,
            if i < rank as i32 { tint } else { 0x624f44 },
        );
    }
    for v in 0..5 {
        for u in 0..3 {
            if NUMBERS[rank as usize] & (1 << (14 - v * 3 - u)) != 0 {
                stamp(x + 17 + u, y + 17 + v, 1, 1, 0xf8dfb8);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_family_has_a_distinct_silhouette_even_without_color() {
        for scale in [1, 4] {
            let width = 384 * scale;
            let mut masks = HashSet::new();
            for i in 0..ART.len() {
                let mut pixels = vec![0; width * 216 * scale * 4];
                draw(&mut pixels, i, 1, 1, 0, false);
                let silhouette = (0..18 * scale)
                    .flat_map(|y| {
                        let pixels = &pixels;
                        (0..23 * scale)
                            .map(move |x| pixels[((y + scale) * width + x + scale) * 4 + 3] != 0)
                    })
                    .collect::<Vec<_>>();
                assert!(masks.insert(silhouette));
            }
        }
    }
}
