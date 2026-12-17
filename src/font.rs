//! Original 5×7 bitmap alphabet; the scene and type occupy the same raster.
pub fn glyph(c: char) -> [u8; 7] {
    match c {
        'А' | 'A' => [14, 17, 17, 31, 17, 17, 17],
        'Б' => [31, 16, 16, 30, 17, 17, 30],
        'В' | 'B' => [30, 17, 17, 30, 17, 17, 30],
        'Г' => [31, 16, 16, 16, 16, 16, 16],
        'Д' => [6, 10, 10, 10, 10, 31, 17],
        'Е' | 'E' => [31, 16, 16, 30, 16, 16, 31],
        'Ё' => [10, 0, 31, 16, 30, 16, 31],
        'Ж' => [21, 21, 10, 31, 10, 21, 21],
        'З' => [14, 17, 1, 6, 1, 17, 14],
        'И' => [17, 19, 21, 21, 25, 17, 17],
        'Й' => [10, 4, 17, 19, 21, 25, 17],
        'К' | 'K' => [17, 18, 20, 24, 20, 18, 17],
        'Л' => [7, 9, 9, 9, 9, 9, 17],
        'М' | 'M' => [17, 27, 21, 21, 17, 17, 17],
        'Н' | 'H' => [17, 17, 17, 31, 17, 17, 17],
        'О' | 'O' => [14, 17, 17, 17, 17, 17, 14],
        'П' => [31, 17, 17, 17, 17, 17, 17],
        'Р' | 'P' => [30, 17, 17, 30, 16, 16, 16],
        'С' | 'C' => [14, 17, 16, 16, 16, 17, 14],
        'Т' | 'T' => [31, 4, 4, 4, 4, 4, 4],
        'У' => [17, 17, 17, 15, 1, 1, 14],
        'Ф' => [4, 14, 21, 21, 21, 14, 4],
        'Х' | 'X' => [17, 17, 10, 4, 10, 17, 17],
        'Ц' => [18, 18, 18, 18, 18, 31, 1],
        'Ч' => [17, 17, 17, 15, 1, 1, 1],
        'Ш' => [21, 21, 21, 21, 21, 21, 31],
        'Щ' => [21, 21, 21, 21, 21, 31, 1],
        'Ъ' => [24, 8, 8, 14, 9, 9, 14],
        'Ы' => [17, 17, 17, 29, 21, 21, 29],
        'Ь' => [16, 16, 16, 30, 17, 17, 30],
        'Э' => [14, 17, 1, 7, 1, 17, 14],
        'Ю' => [18, 21, 21, 29, 21, 21, 18],
        'Я' => [15, 17, 17, 15, 5, 9, 17],
        '0' => [14, 17, 19, 21, 25, 17, 14],
        '1' => [4, 12, 4, 4, 4, 4, 14],
        '2' => [14, 17, 1, 2, 4, 8, 31],
        '3' => [30, 1, 1, 14, 1, 1, 30],
        '4' => [2, 6, 10, 18, 31, 2, 2],
        '5' => [31, 16, 16, 30, 1, 17, 14],
        '6' => [14, 17, 16, 30, 17, 17, 14],
        '7' => [31, 1, 2, 4, 8, 8, 8],
        '8' => [14, 17, 17, 14, 17, 17, 14],
        '9' => [14, 17, 17, 15, 1, 17, 14],
        'D' => [30, 17, 17, 17, 17, 17, 30],
        'F' => [31, 16, 16, 30, 16, 16, 16],
        'G' => [14, 17, 16, 23, 17, 17, 15],
        'I' => [14, 4, 4, 4, 4, 4, 14],
        'J' => [7, 2, 2, 2, 18, 18, 12],
        'L' => [16, 16, 16, 16, 16, 16, 31],
        'N' => [17, 25, 21, 19, 17, 17, 17],
        'Q' => [14, 17, 17, 17, 21, 18, 13],
        'R' => [30, 17, 17, 30, 20, 18, 17],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'U' => [17, 17, 17, 17, 17, 17, 14],
        'V' => [17, 17, 17, 17, 17, 10, 4],
        'W' => [17, 17, 17, 21, 21, 21, 10],
        'Y' => [17, 17, 10, 4, 4, 4, 4],
        'Z' => [31, 1, 2, 4, 8, 16, 31],
        ':' => [0, 4, 4, 0, 4, 4, 0],
        '.' => [0, 0, 0, 0, 0, 4, 4],
        ',' => [0, 0, 0, 0, 0, 4, 8],
        '+' => [0, 4, 4, 31, 4, 4, 0],
        '-' | '—' | '–' => [0, 0, 0, 31, 0, 0, 0],
        '/' => [1, 1, 2, 4, 8, 16, 16],
        '→' | '>' => [0, 4, 2, 31, 2, 4, 0],
        '←' => [0, 4, 8, 31, 8, 4, 0],
        '↑' => [4, 14, 21, 4, 4, 4, 0],
        '↓' => [0, 4, 4, 4, 21, 14, 4],
        '!' => [4, 4, 4, 4, 4, 0, 4],
        '?' => [14, 17, 1, 2, 4, 0, 4],
        ' ' => [0; 7],
        _ => [0, 0, 0, 0, 0, 0, 4],
    }
}

// Native UI uses stroke paths (base-36 x/y pairs) and independent quarter-pixel
// marks; this is never sampled from the 5×7 compatibility bitmap.
pub(crate) const UI_W: i32 = 384;
pub(crate) const UI_H: i32 = 216;
pub(crate) fn density(out: &[u8]) -> i32 {
    if out.len() >= (UI_W * UI_H * 4 * 16) as usize {
        4
    } else {
        1
    }
}
pub(crate) fn raster_rect(out: &mut [u8], d: i32, x: i32, y: i32, w: i32, h: i32, rgb: u32) {
    let stride = UI_W * d;
    let x0 = x.max(0).min(stride);
    let x1 = (x + w).max(0).min(stride);
    if x0 >= x1 || h <= 0 {
        return;
    }
    let rgba = [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, 255];
    for y in y.max(0)..(y + h).min(UI_H * d) {
        let start = ((y * stride + x0) * 4) as usize;
        let end = ((y * stride + x1) * 4) as usize;
        for p in out[start..end].chunks_exact_mut(4) {
            p.copy_from_slice(&rgba);
        }
    }
}
pub(crate) fn rect(out: &mut [u8], x: i32, y: i32, w: i32, h: i32, rgb: u32) {
    let d = density(out);
    raster_rect(out, d, x * d, y * d, w * d, h * d, rgb);
}
fn engraving(c: char) -> &'static str {
    match c {
        'А' | 'A' => "2p8ac2e2jp 6fif",
        'Б' => "j2222pfpjljgff2f",
        'В' | 'B' => "2p22f2j5j9fc2c fcjgjlfp2p",
        'Г' => "2p22j2",
        'Д' => "1p1jhjjp 4j69a2g2gj",
        'Е' | 'E' => "j2222pjp 2cgc",
        'Ё' => "72 d2 j6262pjp 2ege",
        'Ж' => "a2ap 22ac2p j2acjp",
        'З' => "3472f2j6jafc8c fcjgjlfp6p2l",
        'И' => "222pj2jp",
        'Й' => "262pj6jp 6274d4e2",
        'К' | 'K' => "222p j22cjp",
        'Л' => "1p4n8292g2gp",
        'М' | 'M' => "2p22afj2jp",
        'Н' | 'H' => "222p j2jp 2cjc",
        'О' | 'O' => "6272f2j6jlfp6p2l2662",
        'П' => "2p22j2jp",
        'Р' | 'P' => "2p22f2j6jafc2c",
        'С' | 'C' => "j6f262262l6pfpjl",
        'Т' | 'T' => "22j2 a2ap",
        'У' => "222b6fef j2jlfp6p3m",
        'Ф' => "a2ap 673a3g6jfjigiah7f767",
        'Х' | 'X' => "22jp j22p",
        'Ц' => "222mjmjp h2hm",
        'Ч' => "222a6eje j2jp",
        'Ш' => "222pjpj2 a2ap",
        'Щ' => "222mjmh2 2mjmjp a2am",
        'Ъ' => "12525pjpjlgf5f",
        'Ы' => "222papdmdiah2h j2jp",
        'Ь' => "222pfpjljifc2c",
        'Э' => "2662f2j6jlfp6p2l 7cjc",
        'Ю' => "222p 2c8c b2g2j6jlgpbp8l86b2",
        'Я' => "jpj262262a6cjc 9c2p",
        '0' => "6272f2j6jlfp6p2l2662 2lj6",
        '1' => "28a2ap 4pjp",
        '2' => "2662f2j6ja2m2pjp",
        '3' => "2662f2j6jafc8c fcjgjlfp6p2l",
        '4' => "e22hjh e2ep",
        '5' => "j2222bfbjf jfjlfp6p2l",
        '6' => "i5f262262l6pfpjljf fb2b",
        '7' => "22j2j58p",
        '8' => "62f2j5j9fc6c292562 6c2g2l6pfpjljgfc",
        '9' => "jlj6f262262c6gfgjg jlfp4p",
        'D' => "2p2262g2j6jlgp2p",
        'F' => "2p22j2 2cgc",
        'G' => "j662262l6pfpjljc9c",
        'I' => "42g2 a2ap 4pgp",
        'J' => "72j2jlfp6p2l2h",
        'L' => "222pjp",
        'N' => "2p22jp j2jp",
        'Q' => "62f2j6jlfp6p2l2662 bbjq",
        'R' => "2p22f2j6jafc2c 9cjp",
        'S' => "j662262a6cjg jgjlfp6p2l",
        'U' => "222l6pfpjlj2",
        'V' => "22apj2",
        'W' => "226pajfpj2",
        'Y' => "22acj2 acap",
        'Z' => "22j2j42m2pjp",
        ':' => "a8 ak",
        '.' => "ap",
        ',' => "an8q",
        '+' => "2cjc a4ak",
        '-' | '—' | '–' => "2cjc",
        '/' => "2pj2",
        '%' => "2pj2 4264866242 gkhiji jkjmgm gk",
        '→' | '>' => "2cjc e7jc ehjc",
        '←' => "2cjc 772c7h",
        '↑' => "a2ap a24a a2ga",
        '↓' => "a2ap 4hapgh",
        '!' => "a2ai ap",
        '?' => "2662f2j6jaag ap",
        '(' => "e2a56a6jaoeq",
        ')' => "62a5eaejao6q",
        '[' => "e2222peq",
        ']' => "62j2jp6q",
        '·' | '*' => "ac",
        '«' => "b52cbj j5bcjj",
        '»' => "25bc2j b5jcbj",
        ' ' => "",
        _ => "ap",
    }
}

pub(crate) fn native_line(
    out: &mut [u8],
    d: i32,
    a: (i32, i32),
    b: (i32, i32),
    width: i32,
    rgb: u32,
) {
    let (mut x, mut y) = a;
    let (dx, dy) = ((b.0 - x).abs(), -(b.1 - y).abs());
    let mut err = dx + dy;
    loop {
        raster_rect(out, d, x - width / 2, y - width / 2, width, width, rgb);
        if (x, y) == b {
            break;
        }
        let e = 2 * err;
        if e >= dy {
            err += dy;
            x += (b.0 - x).signum();
        }
        if e <= dx {
            err += dx;
            y += (b.1 - y).signum();
        }
    }
}
pub(crate) fn label(out: &mut [u8], s: &str, x: i32, y: i32, scale: i32, rgb: u32) {
    let d = density(out);
    for (i, c) in s.chars().flat_map(char::to_uppercase).enumerate() {
        let x = x + i as i32 * 6 * scale;
        if d == 1 {
            let bitmap = match c {
                '%' => [25, 26, 4, 4, 11, 19, 0],
                '·' => [0, 0, 0, 4, 0, 0, 0],
                _ => glyph(c),
            };
            for (dy, bits) in bitmap.into_iter().enumerate() {
                for dx in 0..5 {
                    if bits & (1 << (4 - dx)) != 0 {
                        rect(
                            out,
                            x + dx * scale,
                            y + dy as i32 * scale,
                            scale,
                            scale,
                            rgb,
                        );
                    }
                }
            }
        } else {
            for path in engraving(c).split_ascii_whitespace() {
                let mut last = None;
                for p in path.as_bytes().chunks_exact(2) {
                    let coord = |v: u8| {
                        i32::from(if v.is_ascii_digit() {
                            v - b'0'
                        } else {
                            v - b'a' + 10
                        })
                    };
                    let pos = (x * d + coord(p[0]) * scale, y * d + coord(p[1]) * scale);
                    native_line(out, d, last.unwrap_or(pos), pos, 3 * scale, rgb);
                    last = Some(pos);
                }
            }
        }
    }
}
pub(crate) fn seam(out: &mut [u8], x: i32, y: i32, w: i32, h: i32, highlight: u32, shadow: u32) {
    if density(out) == 1 || w < 4 || h < 4 {
        return;
    }
    let (x, y, w, h) = (x * 4, y * 4, w * 4, h * 4);
    raster_rect(out, 4, x + 5, y + 1, w - 10, 1, highlight);
    raster_rect(out, 4, x + 1, y + 5, 1, h - 10, highlight);
    raster_rect(out, 4, x + 5, y + h - 2, w - 10, 1, shadow);
    raster_rect(out, 4, x + w - 2, y + 5, 1, h - 10, shadow);
}
pub(crate) fn bolt(out: &mut [u8], x: i32, y: i32) {
    if density(out) == 1 {
        return;
    }
    let (x, y) = (x * 4, y * 4);
    for v in -7i32..=7 {
        for u in -7i32..=7 {
            let r = u * u + v * v;
            let col = match r {
                43..=49 => 0x141923,
                28..=42 if u + v < 0 => 0xe9a869,
                28..=42 => 0x775044,
                0..=27 if (u + v).abs() <= 1 => 0x382c32,
                0..=27 => 0x9d694a,
                _ => continue,
            };
            raster_rect(out, 4, x + u, y + v, 1, 1, col);
        }
    }
}
pub(crate) fn brushed_face(out: &mut [u8], x: i32, y: i32, w: i32, h: i32, ink: u32) {
    if density(out) == 1 || w < 8 || h < 8 {
        return;
    }
    let tone = if ink == 0x202c3b { 0x243140 } else { ink };
    for row in (y * 4 + 8..(y + h) * 4 - 8).step_by(9) {
        let mut mark = x * 4 + 12 + (row * 113).rem_euclid(23);
        while mark < (x + w) * 4 - 25 {
            let length = 11 + (mark * 31 + row * 5).rem_euclid(13);
            raster_rect(out, 4, mark, row, length, 1, tone);
            mark += 48 + (mark * 11).rem_euclid(19);
        }
    }
}
#[cfg(test)]
mod native_tests {
    use super::*;
    #[test]
    fn all_cyrillic_symbols_have_distinct_native_engraving() {
        let mut alphabet = std::collections::BTreeSet::new();
        for c in ('А'..='Я').chain(['Ё']) {
            let path = engraving(c);
            for run in path.split_ascii_whitespace() {
                assert_eq!(run.len() % 2, 0, "{c}: {run}");
            }
            assert!(alphabet.insert(path), "duplicated glyph: {c}");
        }
    }
    #[test]
    fn native_label_contains_independent_pixels_and_clips_at_both_sides() {
        let mut out = vec![0; (UI_W * UI_H * 4 * 16) as usize];
        label(&mut out, "ЁЖ ИЩЕТ ЦЕХ", -2, 31, 1, 0xffc97e);
        label(&mut out, "99", 380, 211, 2, 0x88d7cf);
        let stride = (UI_W * 4 * 4) as usize;
        assert!(
            out.chunks_exact(stride)
                .skip(31 * 4)
                .take(28)
                .any(|row| row.chunks_exact(16).any(|p| p[3] != p[7] || p[7] != p[11]))
        );
    }
}
