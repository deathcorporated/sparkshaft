// SPDX-License-Identifier: GPL-3.0-only
//! A small relief vocabulary for the native HUD. Color is supplementary;
//! every item is recognizable as a 7×7 monochrome pixel stamp.

#[path = "item_portraits.rs"]
mod item_portraits;
#[path = "spell_portraits.rs"]
mod spell_portraits;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Icon {
    Spell(usize),
    SpellId(u16),
    Gun(usize),
    Relic(usize),
    Artifact(usize),
    Coin,
    Medkit,
    Blueprint,
    UpgradeKit,
    Supplies,
    Contract,
    Stamina,
}

type Glyph = [u8; 7];
const fn glyph(rows: [&[u8; 7]; 7]) -> Glyph {
    let mut result = [0; 7];
    let mut y = 0;
    while y < 7 {
        let mut x = 0;
        while x < 7 {
            if rows[y][x] == b'#' {
                result[y] |= 1 << (6 - x);
            }
            x += 1;
        }
        y += 1;
    }
    result
}
macro_rules! art {
    ($a:literal,$b:literal,$c:literal,$d:literal,$e:literal,$f:literal,$g:literal) => {
        glyph([$a, $b, $c, $d, $e, $f, $g])
    };
}

const SPELLS: [Glyph; 5] = [
    // Deflection: open parabolic wave.
    art!(
        b"...##..", b".....#.", b".#....#", b"###...#", b".#....#", b".....#.", b"...##.."
    ),
    // Beacon: tower with left-and-right signals.
    art!(
        b"...#...", b".#...#.", b"..###..", b"...#...", b"..###..", b"..###..", b".#####."
    ),
    // Prism: triangle — split into three rays.
    art!(
        b"..#....", b".#.#...", b".#..##.", b"#...#..", b".#..##.", b".#.#...", b"..#...."
    ),
    // Binding: two hooks pulling inward.
    art!(
        b"#.....#", b"##...##", b".#...#.", b".##.##.", b"...#...", b"..#.#..", b".#...#."
    ),
    // Restart: segmented loop with square arrowhead.
    art!(
        b".####..", b"#....#.", b"#...###", b"#......", b"#.....#", b".#....#", b"..####."
    ),
];
const RELICS: [Glyph; 7] = [
    // Blue splinter, old spring, copper seed, guardian core.
    art!(
        b"....##.", b"...##..", b"..###..", b".####..", b".###...", b".##....", b"#......"
    ),
    art!(
        b".####..", b".#...#.", b"..###..", b".#...#.", b"..###..", b".#...#.", b"..####."
    ),
    art!(
        b"....#..", b"...#...", b"..###..", b".##.##.", b".#####.", b"..###..", b"...#..."
    ),
    art!(
        b"#.###.#", b".##.##.", b"###.###", b"#..#..#", b"###.###", b".##.##.", b"#.###.#"
    ),
    // Ordinary run relics: ring, stamp, dual-arced spark.
    art!(
        b"...#...", b"..#.#..", b".#...#.", b"#.....#", b".#...#.", b"..#.#..", b"...#..."
    ),
    art!(
        b"..###..", b".#####.", b".##.##.", b".#####.", b"..###..", b"..#.#..", b".#...#."
    ),
    art!(
        b".#...#.", b"#...#..", b"..#....", b"######.", b"...#..#", b"..#....", b".#...#."
    ),
];
const ARTIFACTS: [Glyph; 6] = [
    // Bubble shield, sweep brush, lamp, thermos, flywheel, two shells.
    art!(
        b"..###..", b".#...#.", b"#..#..#", b"#.###.#", b"#..#..#", b".#...#.", b"..###.."
    ),
    art!(
        b".....##", b"....##.", b"...##..", b"..##...", b".###...", b"#####..", b"#.#.#.."
    ),
    art!(
        b"..##...", b"..##.#.", b"..##..#", b".####.#", b".####..", b".#..#..", b"######."
    ),
    art!(
        b"..###..", b"..###..", b".#####.", b".##..#.", b".#####.", b".#..##.", b".#####."
    ),
    art!(
        b"#..#..#", b".#####.", b".#...#.", b"##.#.##", b".#...#.", b".#####.", b"#..#..#"
    ),
    art!(
        b"..#..#.", b".##.##.", b".#..#..", b".#..#..", b".##.##.", b".##.##.", b".##.##."
    ),
];
const GUNS: [Glyph; 182] = [
    // 0–2: impulse, fan, drill.
    art!(
        b"..##...", b".###...", b".######", b"#####..", b".##....", b".#.....", b"##....."
    ),
    art!(
        b"....###", b"..##...", b"#######", b"..##...", b".##.###", b".#.....", b"##....."
    ),
    art!(
        b"...#...", b"..###..", b".######", b"###.#..", b"..###..", b".##....", b"#......"
    ),
    // 3–8: eel, string, clip, seeker, barricade, hook.
    art!(
        b"...##..", b"...#.##", b"..#.#..", b".###...", b"##.....", b".##....", b"......."
    ),
    art!(
        b"....#..", b"..###..", b"###.###", b"###.###", b"..###..", b"##..#..", b"......."
    ),
    art!(
        b"....###", b"....#..", b"#####..", b"#...#..", b"#...###", b".##....", b"......."
    ),
    art!(
        b"...#...", b"..###..", b".##.##.", b"###.###", b"..###..", b".#.#...", b"......."
    ),
    art!(
        b".######", b".#....#", b"###.#.#", b"###.#.#", b".######", b".#.....", b"##....."
    ),
    art!(
        b".....##", b"....##.", b"....#..", b".#####.", b"###....", b"##.....", b".#....."
    ),
    // 9–14: drop, gap, surf, pendulum, rail sleeper, fork.
    art!(
        b".....#.", b"....###", b".######", b"###.###", b"##..###", b".....#.", b"......."
    ),
    art!(
        b"..#####", b".#....#", b"###...#", b".#....#", b"..#####", b".##....", b"......."
    ),
    art!(
        b".....#.", b"....###", b"..###.#", b"###.#..", b"##.###.", b".#..#..", b"......."
    ),
    art!(
        b"...##..", b"..####.", b"###..##", b"###..##", b".######", b".#.#.#.", b"......."
    ),
    art!(
        b"..#.#..", b".######", b"###.#..", b"#######", b".#..##.", b"##..#..", b"......."
    ),
    art!(
        b"......#", b".....#.", b".#####.", b"####...", b".##.##.", b"##...#.", b"......#"
    ),
    // 15–20: bunch, slit, nest, tooth, curtain, orbit.
    art!(
        b"...#.#.", b"..#####", b"###.#.#", b"###.#.#", b".######", b".#.....", b"...#.#."
    ),
    art!(
        b".....#.", b"....###", b".###.#.", b"#####.#", b"##.....", b".......", b"......."
    ),
    art!(
        b"...#...", b"..#.#..", b"###.###", b".#.#.#.", b".##.##.", b"..###..", b"......."
    ),
    art!(
        b"......#", b"....##.", b"#####..", b".##.##.", b"##...#.", b"......#", b"......."
    ),
    art!(
        b"....#.#", b"....#.#", b".######", b"#####.#", b"##..#.#", b"....#.#", b"......."
    ),
    art!(
        b"....#..", b"...###.", b"..##.##", b"###.#.#", b".##.###", b".#.###.", b"....#.."
    ),
    // 21–26: vault, ladder, scout, crossflow, intercept, four-beat.
    art!(
        b"...##..", b"..#..##", b".##.#..", b"###..##", b".##.###", b".#.....", b"......."
    ),
    art!(
        b"....###", b"...###.", b"..###..", b"#####..", b".#..#..", b"##.....", b"......."
    ),
    art!(
        b"...#...", b"...##..", b"..##.##", b"###..##", b".#####.", b".#.....", b"..#...."
    ),
    art!(
        b".......", b".#...#.", b"###.###", b".#####.", b"###.###", b".#...#.", b"......."
    ),
    art!(
        b"....##.", b".#..###", b"####.#.", b"###..#.", b".######", b".#..###", b"....##."
    ),
    art!(
        b"..####.", b"..#..##", b"####.##", b"##.#.##", b".#.####", b"##...#.", b"......."
    ),
    // 27–29: chorus, eclipse, furnace.
    art!(
        b"..#####", b".##.#.#", b"###.#.#", b"###.#.#", b".######", b"..#.#.#", b"..#####"
    ),
    art!(
        b"....##.", b"...#..#", b"..#...#", b"###...#", b"..#...#", b".#.#..#", b"....##."
    ),
    art!(
        b"..#.#.#", b"..#####", b"###.#.#", b"#######", b".##.#.#", b"##..###", b"..#.#.#"
    ),
    // 30–37: reverser, elbow, ratchet, candle, slab, split crest, guide, sail.
    art!(
        b".#####.", b".#..##.", b"###..##", b"###..##", b".#..##.", b".#####.", b"......."
    ),
    art!(
        b"....###", b"...####", b"...##..", b"######.", b"###.#..", b".##.#..", b"......."
    ),
    art!(
        b"...#.#.", b"..#####", b".###.##", b"#######", b"###..##", b".......", b"......."
    ),
    art!(
        b"....#..", b"...###.", b"...#.#.", b"##.#.##", b"#######", b".####..", b"......."
    ),
    art!(
        b".....##", b"....###", b"...####", b"#######", b"...####", b"....###", b".....##"
    ),
    art!(
        b"......#", b"....###", b"..###..", b"####...", b"..###..", b"....###", b"......#"
    ),
    art!(
        b"...##..", b"...#...", b"..#####", b"######.", b"###...#", b".######", b"......."
    ),
    art!(
        b".....##", b"...####", b"..###..", b"#####..", b"..###..", b"...####", b".....##"
    ),
    art!(
        b"....#..", b".#####.", b"##...##", b"..#.#..", b".#..#..", b"..#####", b"......."
    ),
    art!(
        b"...#...", b"..####.", b".######", b".#.#.##", b"##.#.#.", b"..###..", b"......."
    ),
    art!(
        b"...###.", b"...##..", b"...##..", b"#####..", b"##.###.", b".....##", b".....##"
    ),
    art!(
        b"..##..#", b".####.#", b".##.##.", b"####...", b"....##.", b"...####", b"...##.."
    ),
    art!(
        b".....##", b"....##.", b"...#.#.", b"#####..", b"##..###", b".#####.", b"......."
    ),
    art!(
        b"..###..", b"..#.#..", b"..#.##.", b".####..", b"##..###", b"#######", b"......."
    ),
    art!(
        b"..####.", b".#.#.#.", b".#####.", b"####...", b"..#.###", b"...###.", b"......."
    ),
    art!(
        b"...#.#.", b"...####", b"..##.##", b"###.###", b".##.###", b"...####", b"......."
    ),
    art!(
        b"###....", b"#.###..", b"######.", b"##.#.##", b"######.", b"##.....", b"###...."
    ),
    art!(
        b".....##", b"....###", b"..##.#.", b".####..", b"##...##", b"......#", b"......."
    ),
    art!(
        b"..###..", b"..#.#..", b"...#...", b"####.##", b"...#...", b"..#.#..", b"..###.."
    ),
    art!(
        b"....###", b"..###..", b".##....", b"#######", b".##....", b"..###..", b"....###"
    ),
    art!(
        b".....##", b"...####", b"..###..", b"####.##", b"##.##..", b"....#..", b"...###."
    ),
    art!(
        b"..#.#..", b".#####.", b"##.#.#.", b"##.#.##", b".#####.", b"..#.#..", b"......#"
    ),
    art!(
        b"...###.", b"..###.#", b".###...", b"###....", b".###...", b"..###.#", b"...###."
    ),
    art!(
        b"...#...", b"...###.", b"...#.##", b"#####..", b".#.#.##", b"...#.#.", b"..####."
    ),
    art!(
        b"..###..", b"..##...", b"..#.#..", b"####.##", b"..#.#..", b"..##...", b"..###.."
    ),
    art!(
        b".....#.", b".....#.", b"..####.", b"##...##", b".##..#.", b"...###.", b"...###."
    ),
    art!(
        b"....###", b"..####.", b".###...", b"###.###", b"##....#", b".....##", b"......."
    ),
    art!(
        b"...#...", b"..##...", b".####..", b"##.#.##", b".###.#.", b"..###..", b"..#...."
    ),
    art!(
        b"...#...", b"..###..", b".#.###.", b"####.##", b"##.####", b".....#.", b"......."
    ),
    art!(
        b"..##...", b".######", b".##....", b"####...", b".##....", b".######", b"..##..."
    ),
    art!(
        b".....##", b"....#..", b"..##...", b"####.##", b".##.#..", b".....#.", b".....##"
    ),
    art!(
        b"....###", b"...###.", b"...#...", b"#####..", b"...#...", b"...####", b"....##."
    ),
    art!(
        b".....##", b"...###.", b"..##...", b"####...", b"..###..", b"....##.", b".....##"
    ),
    art!(
        b"...###.", b"..##.##", b"..#.#..", b"#####..", b"..###..", b"...###.", b".....#."
    ),
    art!(
        b"...###.", b"...#...", b"..##...", b"######.", b"###..##", b"##.##..", b"......."
    ),
    art!(
        b"..#.#..", b".#####.", b"...#.#.", b"#######", b"##.#..#", b"..#.#..", b"......."
    ),
    art!(
        b"..#####", b"..#..##", b"####.##", b"####.##", b"##...##", b"..#####", b"......."
    ),
    art!(
        b".....##", b"....##.", b"...###.", b"######.", b"#.##...", b"##..###", b".....##"
    ),
    art!(
        b"...####", b"..###..", b"..##...", b"#######", b"..##...", b"..###..", b"...####"
    ),
    art!(
        b"......#", b"..##.#.", b".###.#.", b"######.", b".###.#.", b"..##.#.", b"......#"
    ),
    art!(
        b"..#####", b"..#...#", b"####.##", b"####.##", b"..#...#", b"..#####", b"..##..."
    ),
    art!(
        b".###...", b"..###..", b"..#.##.", b"######.", b"##.###.", b"..##..#", b"...####"
    ),
    art!(
        b"...####", b"..#..##", b".###...", b"#######", b"##.#..#", b"..##.##", b"...###."
    ),
    art!(
        b"..###..", b".#..##.", b"..##.##", b"#######", b".#..###", b"..##...", b"....#.."
    ),
    art!(
        b"....###", b"..##..#", b"..#....", b"###....", b"..#....", b"..##..#", b"....###"
    ),
    art!(
        b".....##", b"...#.#.", b"..##.#.", b"######.", b"##.#...", b"...#.##", b"....###"
    ),
    art!(
        b".......", b"...####", b"..#.###", b"####...", b"..#####", b"...####", b"......."
    ),
    art!(
        b"..#.#.#", b"..#####", b".#.#.#.", b"#######", b"##..#..", b"...#.#.", b"......."
    ),
    art!(
        b"...#...", b"..###..", b".#.#.#.", b"#######", b".#.#.#.", b"..###..", b"...#..."
    ),
    art!(
        b".....##", b"...##..", b"..##...", b"#####..", b"..##...", b"...##..", b".....##"
    ),
    art!(
        b".#.#.#.", b".#.#.#.", b".#####.", b"#######", b"#######", b".#####.", b"......."
    ),
    art!(
        b"....###", b"...#..#", b"..#....", b"###....", b"..#....", b"...#..#", b"....###"
    ),
    art!(
        b".....##", b"....##.", b"...###.", b"######.", b"##.###.", b"...##..", b"..##..."
    ),
    art!(
        b"....#.#", b"....#.#", b"..###.#", b"#######", b"..###.#", b"....#.#", b"....#.#"
    ),
    art!(
        b"..##...", b"..##...", b"####...", b"..###..", b"....#.#", b"....###", b".....#."
    ),
    art!(
        b"....###", b"....#..", b"...###.", b"#####..", b"##.###.", b"....#..", b"....###"
    ),
    art!(
        b"..####.", b"...##..", b"..####.", b"#######", b".#####.", b"...##..", b"..####."
    ),
    art!(
        b".#...#.", b"..#.#..", b"...#...", b"#######", b"...#...", b"#.#.#..", b"...#.#."
    ),
    art!(
        b"....##.", b"...##..", b"..#...#", b"######.", b"...#...", b"....##.", b".....##"
    ),
    art!(
        b"..##...", b"..##.#.", b".#..##.", b"#######", b"..##..#", b".#..##.", b"....##."
    ),
    art!(
        b".#.....", b".##....", b".###.#.", b"#######", b".###.#.", b".##....", b".#....."
    ),
    art!(
        b"....###", b"...#...", b"..#.###", b"####...", b".##.#..", b"....#..", b".....##"
    ),
    art!(
        b"..###..", b"..#.#..", b"..###..", b"#####..", b".####..", b"....#..", b"....##."
    ),
    art!(
        b"...#...", b"...####", b"..#####", b"####...", b"..#####", b"...####", b"...#..."
    ),
    art!(
        b".....#.", b"...###.", b"..#.#..", b"#######", b".##.#..", b"....###", b".....#."
    ),
    art!(
        b".....##", b"...##.#", b"..#...#", b"#####.#", b"..#...#", b"...##.#", b".....##"
    ),
    art!(
        b".##....", b"..#..##", b"...###.", b"#######", b".###...", b"##..#..", b"....##."
    ),
    art!(
        b"...###.", b".####..", b"..####.", b"#######", b"..##...", b"...###.", b"......."
    ),
    art!(
        b"....#..", b"...#.#.", b"..#...#", b"#####.#", b"..#...#", b"...#.#.", b"....#.."
    ),
    art!(
        b"....#.#", b"....###", b"..##...", b"#######", b"..###..", b".....##", b"......#"
    ),
    art!(
        b"...##..", b"..####.", b"..#..##", b"######.", b"..###..", b"....#..", b"...##.."
    ),
    art!(
        b".....##", b"...####", b"..##...", b"#####.#", b"..##...", b"...####", b".....##"
    ),
    art!(
        b"....###", b"...####", b"..#....", b"#####..", b"..#....", b"...####", b"....###"
    ),
    art!(
        b"....###", b"...###.", b"..#####", b"#######", b"...#...", b"...#.#.", b"...###."
    ),
    art!(
        b".###...", b"...#...", b"...####", b"####.#.", b"..#..#.", b"..####.", b"......."
    ),
    art!(
        b"...###.", b"..##...", b"..#.###", b"#####.#", b"...####", b"..##...", b"...###."
    ),
    art!(
        b".....#.", b"....###", b"..###.#", b"#####..", b"...###.", b".....##", b"....###"
    ),
    art!(
        b"..#....", b".#..##.", b"#######", b"...#..#", b"...#..#", b"....##.", b".....#."
    ),
    art!(
        b".....##", b"...####", b"..##..#", b"####...", b"...##..", b"...#...", b"...#..."
    ),
    art!(
        b"..#.#..", b"..###..", b"...####", b"######.", b"...####", b"..###..", b"..#.#.."
    ),
    art!(
        b"...#...", b"..###..", b"...#...", b"#######", b"..#.#..", b"..###..", b"....#.."
    ),
    art!(
        b"...####", b"..#####", b"..#...#", b"#######", b"..#####", b"...###.", b"...#..."
    ),
    art!(
        b"....###", b"...###.", b"..###..", b"####...", b"..##...", b"...#...", b"...###."
    ),
    art!(
        b"...####", b"..###..", b"..##...", b"#####..", b"..###..", b"...##..", b"...####"
    ),
    art!(
        b"..###..", b"..#.#..", b"..###.#", b"#######", b"..#.#..", b"..###..", b"...#..."
    ),
    art!(
        b"....###", b"...####", b"..##...", b"####...", b"..##...", b"...####", b"....###"
    ),
    art!(
        b"..#....", b".###...", b"..#####", b"#######", b"..##...", b"..###..", b"..#...."
    ),
    art!(
        b".....##", b"...##.#", b"..#.#..", b"####...", b"..#.#..", b"...##.#", b".....##"
    ),
    art!(
        b".....##", b"...##..", b"..#....", b"#######", b"..#....", b"...##..", b".....##"
    ),
    art!(
        b"...##..", b"..####.", b"..#...#", b"####..#", b"...#..#", b"....###", b".....#."
    ),
    art!(
        b"...####", b"...#...", b"...#...", b"#######", b"...#...", b"...#...", b"...#..."
    ),
    art!(
        b"...#.#.", b"...###.", b"..##...", b"######.", b"..##...", b"...###.", b"...#.#."
    ),
    art!(
        b"....#..", b"...###.", b"...#.#.", b"#######", b"..#...#", b"..#####", b"......."
    ),
    art!(
        b"....###", b"...#..#", b"..#.#.#", b"######.", b"..#.#.#", b"...#..#", b"....###"
    ),
    art!(
        b"...###.", b"..#..##", b"..#....", b"#######", b"...#...", b"....##.", b"....###"
    ),
    art!(
        b"..##...", b"...#...", b"..###..", b"#######", b"...#.#.", b"....#..", b"...###."
    ),
    art!(
        b"....#..", b"...###.", b"...###.", b"#######", b"...###.", b"...###.", b"....#.."
    ),
    art!(
        b"...#...", b"..###..", b"..####.", b"######.", b"..####.", b"..###..", b"...#..."
    ),
    art!(
        b"....###", b"....#..", b"...##..", b"#######", b"..##...", b"..#....", b"###...."
    ),
    art!(
        b"....###", b"..###..", b"..#....", b"######.", b"..###..", b"...##..", b".....#."
    ),
    art!(
        b"..###..", b"..#.#..", b"..###..", b"#####..", b"...###.", b"...#.#.", b"...###."
    ),
    art!(
        b"...###.", b"..#####", b"..#.#.#", b"#######", b"..#...#", b"..##.##", b"...###."
    ),
    art!(
        b"....###", b"...###.", b"...#...", b"######.", b"..##.#.", b"...###.", b"....#.."
    ),
    art!(
        b"....###", b"...##.#", b"..#...#", b"#######", b"..#...#", b"...##.#", b"....###"
    ),
    art!(
        b"...#.#.", b".#.#.#.", b"...#.#.", b"#######", b"...#.#.", b".#.#.#.", b"...#.#."
    ),
    art!(
        b"...###.", b".##...#", b"..#...#", b"###.#.#", b"..#...#", b".##...#", b"...###."
    ),
    art!(
        b"....###", b"...##..", b"..###..", b"#######", b"..#####", b"...#.#.", b"....#.."
    ),
    art!(
        b"....#..", b"....##.", b"..#####", b"#######", b"..##.##", b".######", b"......."
    ),
    art!(
        b"...##..", b"...##.#", b"..#..#.", b"#######", b"...#..#", b"...##..", b"...##.."
    ),
    art!(
        b"...###.", b"..#...#", b"..#####", b"#######", b"..#...#", b"..#####", b"....#.."
    ),
    art!(
        b"....#..", b".#..##.", b"..#.#.#", b"#######", b"...#.#.", b".#####.", b"....#.."
    ),
    art!(
        b"....###", b"..#####", b"..#....", b"#####..", b"..#####", b"...####", b"....#.."
    ),
    art!(
        b"....###", b"...#.#.", b"..###..", b"######.", b"..###..", b"...#.#.", b"....###"
    ),
    art!(
        b"..#####", b"..#.#.#", b"..#.#.#", b"#######", b"..#.#.#", b"..#.#.#", b"..#####"
    ),
    art!(
        b"...###.", b".###...", b"..###..", b"#######", b"..###..", b"...###.", b"....###"
    ),
    art!(
        b"...####", b"...#..#", b"...#...", b"#######", b"...#...", b"...####", b"......#"
    ),
    art!(
        b"..#.#.#", b"..#####", b"..#.#.#", b"#######", b"..#.#.#", b"..#####", b"..#.#.#"
    ),
    art!(
        b".....##", b"....###", b"...#.#.", b"#####.#", b"...#.#.", b"....###", b".....##"
    ),
    art!(
        b"..##..#", b"....###", b"..###..", b"######.", b"..###..", b"....###", b"..##..#"
    ),
    art!(
        b"...###.", b"..#.#..", b"..##.#.", b"#######", b"..#...#", b"...###.", b"....#.."
    ),
    art!(
        b"..#.#..", b".#####.", b"..#.#..", b"#######", b"..#.#..", b".#####.", b"..#.#.."
    ),
    art!(
        b"....###", b"...##..", b"...####", b"#####..", b"...####", b"...##..", b"....###"
    ),
    art!(
        b"...####", b"..#...#", b"..#.###", b"####..#", b"..#.###", b"..#...#", b"...####"
    ),
    art!(
        b"....###", b"...#...", b"..#....", b"####...", b"..#....", b"...#...", b"....###"
    ),
    art!(
        b"...###.", b"..#...#", b"..#...#", b"###...#", b"..#...#", b"..#...#", b"...###."
    ),
    art!(
        b"....###", b"...#..#", b"..#...#", b"#######", b"..#....", b"...#..#", b"....##."
    ),
    art!(
        b"....###", b"...##.#", b"...#...", b"#####..", b"....###", b"....#..", b"....###"
    ),
    art!(
        b"...###.", b"..#..##", b"..#.#.#", b"#######", b"...#.#.", b"....##.", b".....#."
    ),
    art!(b"..##...", b"..###..", b".####..", b"#######", b"##..###", b"...##..", b"...#..."),
    art!(b"...#.##", b"...#.##", b"...##..", b"#######", b"..##...", b".#.#...", b"##.#..."),
    art!(b".##.##.", b"#..#..#", b".#.#.#.", b"#######", b".#.#.#.", b"#..#..#", b".##.##."),
    art!(b".......", b"...####", b"######.", b"##...##", b"..####.", b".....#.", b"......."),
    art!(b".....#.", b"....#..", b"..###..", b"#######", b"..###..", b"....#..", b".....#."),
    art!(b"...#..#", b"...#.#.", b"..###..", b"#######", b"..###..", b"...#.#.", b"...#..#"),
    art!(b"....###", b"..##...", b"..###..", b"#######", b"...###.", b".....#.", b"..####."),
    art!(b"....#..", b"....#..", b"..#####", b"####..#", b"..#####", b"....#..", b"....#.."),
    art!(b"....###", b"...#...", b"..###..", b"#######", b"..###..", b"...#...", b"....###"),
    art!(b"..##...", b"..##.#.", b".####..", b"##.####", b"..###..", b"...#...", b"......."),
    art!(b".....##", b"....###", b"..###..", b"#######", b"..###..", b"....###", b".....#."),
    art!(b"...###.", b"...#...", b"...#...", b"####...", b"...#...", b"...####", b"......."),
    art!(b"....###", b"....#.#", b"..#####", b"#######", b"....#.#", b"....###", b"......."),
    art!(b"..###..", b"..#.#..", b"..###..", b"#######", b"...#.#.", b"...###.", b"......."),
    art!(b".....##", b"....##.", b"...##..", b"####...", b"...##..", b"....##.", b".....##"),
    art!(b"....###", b"...###.", b"..###..", b"#####..", b"##...#.", b"....#..", b"...#..."),
    art!(b".....##", b"....##.", b"..###..", b"##.##..", b"..###..", b"....##.", b".....##"),
    art!(b"..#...#", b"..###..", b"..#.#..", b"#######", b"..#.#..", b"..###..", b"..#...#"),
    art!(b".....##", b"...##..", b"..##.#.", b"#######", b"..##.#.", b"...##..", b".....##"),
    art!(b"....###", b"...#...", b"..###..", b"####...", b"..###..", b"...#...", b"....###"),
    art!(b"...##..", b"...#...", b"..###..", b"######.", b"....#..", b"....#..", b"....###"),
    art!(b".....##", b"....##.", b"..###..", b"#######", b"...##..", b"..#....", b".##...."),
    art!(b"....#..", b"...###.", b"..#..#.", b"#######", b"...#.#.", b"...###.", b"...#..."),
    art!(b"...#.#.", b"...###.", b"...#.#.", b"#######", b"...##..", b"...##..", b"......."),
];
const COIN: Glyph = art!(
    b"..###..", b".#...#.", b"#..#..#", b"#.###.#", b"#.#...#", b".#...#.", b"..###.."
);
const MEDKIT: Glyph = art!(
    b"..###..", b".#...#.", b"#######", b"###.###", b"##...##", b"###.###", b"#######"
);
const BLUEPRINT: Glyph = art!(
    b"#####..", b"#...##.", b"#.#.###", b"#.#...#", b"#.###.#", b"#.....#", b"#######"
);
const CONTRACT: Glyph = art!(
    b"..###..", b"##...##", b"#..##.#", b"#.#...#", b"#..##.#", b"#....##", b"####.#."
);
const STAMINA: Glyph = art!(
    b"....##.", b"...##..", b"..##...", b".#####.", b"...##..", b"..##...", b".##...."
);

fn spec(icon: Icon) -> Option<(Glyph, [u8; 3])> {
    let paint = match icon {
        Icon::SpellId(_) => return None,
        Icon::Spell(i) => (*SPELLS.get(i)?, [120, 214, 248]),
        Icon::Gun(i) => (GUNS.get(i).copied().or_else(||crate::gun_texture::aux_miniature(i))?, [244, 202, 132]),
        Icon::Relic(i) => (
            *RELICS.get(i)?,
            [
                [134, 225, 249],
                [148, 221, 206],
                [241, 174, 108],
                [221, 150, 249],
                [132, 226, 240],
                [227, 161, 243],
                [255, 213, 122],
            ][i],
        ),
        Icon::Artifact(i) => (*ARTIFACTS.get(i)?, [168, 237, 191]),
        Icon::Coin => (COIN, [253, 207, 123]),
        Icon::Medkit => (MEDKIT, [247, 145, 147]),
        Icon::UpgradeKit | Icon::Supplies => return None,
        Icon::Blueprint => (BLUEPRINT, [138, 197, 250]),
        Icon::Contract => (CONTRACT, [246, 200, 150]),
        Icon::Stamina => (STAMINA, [243, 229, 131]),
    };
    Some(paint)
}

pub const SIZE: i32 = 7;

fn mix(val: u8, against: u8, num: u16, den: u16) -> u8 {
    ((u16::from(val) * num + u16::from(against) * (den - num)) / den) as u8
}

/// Draw a transparent 7×7 icon at top-left (x,y), with integer pixel enlargement.
/// Invalid indices and undersized framebuffers are a no-op; drawing clips at each edge.
pub fn draw(out: &mut [u8], icon: Icon, x: i32, y: i32, scale: i32, muted: bool) {
    if out.len() < 384 * 216 * 4 || !(1..=4).contains(&scale) {
        return;
    }
    if !(-SIZE * scale..384).contains(&x) || !(-SIZE * scale..216).contains(&y) {
        return;
    }
    if let Some(item) = match icon {
        Icon::Blueprint if scale >= 3 => Some(item_portraits::Item::Blueprint),
        Icon::UpgradeKit => Some(item_portraits::Item::UpgradeKit),
        Icon::Supplies => Some(item_portraits::Item::Supplies),
        _ => None,
    } {
        item_portraits::draw(out, item, x, y, scale, muted);
        return;
    }
    if let Icon::Gun(id) = icon
        && id < sparkshaft::gun_catalog::GUNS.len()
        && out.len() >= 1536 * 864 * 4
    {
        crate::gun_texture::native_badge(out, id, x * 4, y * 4, SIZE * scale * 4, muted);
        return;
    }
    if let Icon::Gun(id) = icon
        && id < sparkshaft::gun_catalog::GUNS.len()
        && scale == 4
        && !muted
    {
        crate::gun_texture::draw(
            out,
            id,
            (x as f32 + 4.5, y as f32 + 13.5),
            (1., 0.),
            0.74,
            0,
            0,
        );
        return;
    }
    match icon {
        Icon::SpellId(id) => {
            spell_portraits::draw(out, usize::from(id), false, x, y, scale, muted);
            return;
        }
        Icon::Relic(id) => {
            spell_portraits::draw(out, id, true, x, y, scale, muted);
            return;
        }
        _ => {}
    }
    let Some((rows, hue)) = spec(icon) else {
        return;
    };
    if out.len() >= 1536 * 864 * 4 {
        native(out, rows, hue, x * 4, y * 4, scale, muted);
        return;
    }
    for sy in 0..SIZE {
        let row = rows[sy as usize];
        for sx in 0..SIZE {
            let bit = 1 << (6 - sx);
            if row & bit == 0 {
                continue;
            }
            let top = sy == 0 || rows[sy as usize - 1] & bit == 0;
            let col = if muted {
                std::array::from_fn(|i| mix(hue[i], [105, 117, 131][i], 1, 7))
            } else if top {
                hue.map(|n| mix(n, 255, 4, 5))
            } else {
                hue.map(|n| mix(n, 40, 4, 5))
            };
            for py in (y + sy * scale).max(0)..(y + (sy + 1) * scale).min(216) {
                for px in (x + sx * scale).max(0)..(x + (sx + 1) * scale).min(384) {
                    let k = ((py * 384 + px) * 4) as usize;
                    out[k..k + 4].copy_from_slice(&[col[0], col[1], col[2], 255]);
                }
            }
        }
    }
}

fn native(out: &mut [u8], rows: Glyph, hue: [u8; 3], x: i32, y: i32, scale: i32, muted: bool) {
    let occupied = |u: i32, v: i32| {
        (0..7).contains(&u) && (0..7).contains(&v) && rows[v as usize] & (1 << (6 - u)) != 0
    };
    let tint = if muted {
        std::array::from_fn(|i| mix(hue[i], [105, 117, 131][i], 1, 7))
    } else {
        hue
    };
    for sy in 0..7 {
        for sx in 0..7 {
            if !occupied(sx, sy) {
                continue;
            }
            let top = !occupied(sx, sy - 1);
            let bottom = !occupied(sx, sy + 1);
            let left = !occupied(sx - 1, sy);
            let right = !occupied(sx + 1, sy);
            let cell = 4 * scale;
            for dy in 0..cell {
                for dx in 0..cell {
                    let fx = cell - 1 - dx;
                    let fy = cell - 1 - dy;
                    if (top && left && dx + dy < scale)
                        || (top && right && fx + dy < scale)
                        || (bottom && left && dx + fy < scale)
                        || (bottom && right && fx + fy < scale)
                    {
                        continue;
                    }
                    let (px, py) = (x + sx * cell + dx, y + sy * cell + dy);
                    if !(0..1536).contains(&px) || !(0..864).contains(&py) {
                        continue;
                    }
                    let col = if (top && dy == 0) || (left && dx == 0) {
                        tint.map(|n| mix(n, 245, 2, 3))
                    } else if (bottom && fy == 0) || (right && fx == 0) {
                        std::array::from_fn(|i| mix(tint[i], [28, 38, 56][i], 2, 3))
                    } else if (top || left) && dy == scale && dx > scale && fx > scale {
                        tint.map(|n| mix(n, 236, 5, 6))
                    } else {
                        tint
                    };
                    let at = ((py * 1536 + px) * 4) as usize;
                    out[at..at + 4].copy_from_slice(&[col[0], col[1], col[2], 255]);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn icons_have_distinct_monochrome_glyphs() {
        let all: Vec<_> = (0..5)
            .map(Icon::Spell)
            .chain((0..sparkshaft::gun_catalog::GUNS.len()).map(Icon::Gun))
            .chain((0..7).map(Icon::Relic))
            .chain((0..6).map(Icon::Artifact))
            .chain([
                Icon::Coin,
                Icon::Medkit,
                Icon::Blueprint,
                Icon::Contract,
                Icon::Stamina,
            ])
            .collect();
        let mut used = std::collections::BTreeMap::new();
        for icon in all {
            let (g, _) = spec(icon).unwrap();
            let old = used.insert(g, icon);
            assert!(old.is_none(), "shape collision: {old:?} and {icon:?}");
            assert!(g.iter().map(|r| r.count_ones()).sum::<u32>() >= 12);
        }
        assert_eq!(used.len(), 23 + sparkshaft::gun_catalog::GUNS.len());
    }

    #[test]
    fn native_badges_use_relieved_subpixels_without_growing_footprint() {
        let mut out = vec![0; 1536 * 864 * 4];
        draw(&mut out, Icon::Artifact(3), 9, 3, 1, false);
        let mut max = (0, 0);
        let mut hues = std::collections::BTreeSet::new();
        for (i, p) in out.chunks_exact(4).enumerate().filter(|(_, p)| p[3] != 0) {
            let at = (i % 1536, i / 1536);
            assert!(at.0 >= 36 && at.1 >= 12);
            max = (max.0.max(at.0), max.1.max(at.1));
            hues.insert([p[0], p[1], p[2]]);
        }
        assert!(max.0 < 64 && max.1 < 40);
        assert!(hues.len() >= 3);
    }

    #[test]
    fn clips_and_retains_shape_while_muted() {
        let mut lit = vec![0; 384 * 216 * 4];
        let mut muted = lit.clone();
        draw(&mut lit, Icon::Gun(28), -2, 209, 2, false);
        draw(&mut muted, Icon::Gun(28), -2, 209, 2, true);
        assert_ne!(lit, muted);
        assert!(
            lit.chunks_exact(4)
                .zip(muted.chunks_exact(4))
                .all(|(a, b)| a[3] == b[3])
        );
        assert!(lit.chunks_exact(4).any(|p| p[3] == 255));
        let old = lit.clone();
        draw(&mut lit, Icon::Spell(140), 0, 0, 1, false);
        draw(&mut lit[..8], Icon::Coin, i32::MIN, i32::MAX, 1, false);
        assert_eq!(lit, old);
    }
}

#[cfg(test)]
mod color_tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn all_full_color_spell_and_relic_plates_are_visually_distinct() {
        for (d, scale) in [(1, 1), (4, 1), (4, 4)] {
            let w = 384 * d;
            let size = 7 * scale * d;
            let mut out = vec![0; w * 216 * d * 4];
            let mut silhouettes = BTreeSet::new();
            let mut full = BTreeSet::new();
            for icon in (0..150).map(Icon::SpellId).chain((0..7).map(Icon::Relic)) {
                out.fill(0);
                draw(&mut out, icon, 0, 0, scale as i32, false);
                let mut pixels = Vec::new();
                for y in 0..size {
                    pixels.extend_from_slice(&out[y * w * 4..(y * w + size) * 4]);
                }
                let colors: BTreeSet<_> = pixels
                    .chunks_exact(4)
                    .filter(|p| p[3] != 0)
                    .map(|p| [p[0], p[1], p[2]])
                    .collect();
                assert!(colors.len() >= 3, "{icon:?} at {d}x/{scale}");
                if matches!(icon, Icon::SpellId(_)) {
                    assert!(
                        silhouettes
                            .insert(pixels.chunks_exact(4).map(|p| p[3]).collect::<Vec<_>>())
                    );
                }
                assert!(full.insert(pixels), "{icon:?} at {d}x/{scale}");
            }
            assert_eq!(full.len(), 157);
        }
    }

    #[test]
    fn smallest_native_weapon_badges_use_all_catalog_art_even_when_muted() {
        const FW: usize = 1536;
        const CARD: usize = 28;
        let mut lit = vec![0; FW * 864 * 4];
        let mut muted = lit.clone();
        let strip = |out: &[u8]| {
            (0..CARD).flat_map(|y| out[y * FW * 4..(y * FW + CARD) * 4].iter().copied())
               .collect::<Vec<_>>()
        };
        let mut seen = BTreeSet::new();
        for id in 0..sparkshaft::gun_catalog::GUNS.len() {
            lit.fill(0);
            muted.fill(0);
            draw(&mut lit, Icon::Gun(id), 0, 0, 1, false);
            draw(&mut muted, Icon::Gun(id), 0, 0, 1, true);
            let rgb = strip(&lit);
            let dim = strip(&muted);
            let p = rgb.chunks_exact(4).filter(|p| p[3] != 0).count();
            let colors = rgb.chunks_exact(4).filter(|p| p[3] != 0)
                .map(|p| [p[0], p[1], p[2]]).collect::<BTreeSet<_>>();
            assert!(p >= 70 && colors.len() >= 6, "native icon {id} ({p} pixels)");
            assert!(seen.insert(rgb.clone()), "duplicate compact drawing {id}");
            assert_ne!(rgb, dim, "muted color {id}");
            assert_eq!(rgb.iter().skip(3).step_by(4).collect::<Vec<_>>(),
                       dim.iter().skip(3).step_by(4).collect::<Vec<_>>());
            assert_eq!(lit.chunks_exact(4).filter(|p| p[3] != 0).count(), p);
        }
    }

    #[test]
    fn loot_plates_are_separate_and_guns_fit_their_full_card() {
        let w = 1536usize;
        let mut out = vec![0; w * 864 * 4];
        let mut seen = BTreeSet::new();
        for icon in [Icon::Blueprint, Icon::UpgradeKit, Icon::Supplies]
            .into_iter()
            .chain((0..sparkshaft::gun_catalog::GUNS.len()).map(Icon::Gun))
        {
            out.fill(0);
            draw(&mut out, icon, 10, 10, 4, false);
            let mut painted = Vec::new();
            for (i, p) in out.chunks_exact(4).enumerate().filter(|(_, p)| p[3] != 0) {
                let (x, y) = (i % w, i / w);
                assert!(
                    (40..152).contains(&x) && (40..152).contains(&y),
                    "{icon:?} overflow at {x},{y}"
                );
                painted.push((i, p[0], p[1], p[2]));
            }
            assert!(painted.len() > 400, "{icon:?}");
            assert!(seen.insert(painted));
        }
    }
}
