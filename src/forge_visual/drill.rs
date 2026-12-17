// SPDX-License-Identifier: GPL-3.0-only
//! Бур: a chunky brass mining head backed by a dark square motor.
//! Upgrades use separate layers on the housing, not a replacement sprite.
use super::Rig;

const BLACK: u32 = 0x221926;
const BRASS: u32 = 0xb7743e;
const GOLD: u32 = 0xffc777;
const SHADOW: u32 = 0x613943;
const STEEL: u32 = 0x9293a4;
const LIGHT: u32 = 0xffe6c1;

pub(super) fn draw(
    r: &mut Rig<'_>,
    ranks: &[u8; 10],
    part: Option<u8>,
    relic: Option<u8>,
    tick: u32,
) {
    // Main housing, prominent mount, metal crank and tiered spiral head.
    r.rect(1, -4, 13, 9, BLACK);
    r.rect(0, -3, 10, 7, BLACK);
    r.rect(2, -3, 11, 6, SHADOW);
    r.rect(3, -3, 10, 2, BRASS);
    r.rect(3, -2, 7, 1, GOLD);
    r.rect(4, 2, 9, 1, BRASS);
    r.rect(4, 3, 4, 4, BLACK);
    r.rect(5, 4, 2, 2, STEEL);
    r.rect(11, -5, 4, 10, BLACK);
    r.rect(12, -4, 2, 8, BRASS);
    r.rect(12, -3, 1, 6, GOLD);
    r.rect(15, -3, 4, 7, BLACK);
    r.rect(19, -2, 3, 5, BLACK);
    r.rect(22, -1, 2, 3, BLACK);
    r.rect(24, 0, 1, 1, BLACK);
    r.rect(15, -2, 4, 5, STEEL);
    r.rect(19, -1, 3, 3, STEEL);
    r.rect(22, 0, 2, 1, LIGHT);
    let flip = (tick / 5) & 1 == 0;
    for x in [15, 17, 19] {
        let y = if flip { -2 } else { 1 };
        r.rect(x, y, 1, 2, LIGHT);
        r.rect(x + 1, -y - 1, 1, 1, SHADOW);
    }
    // Independent installed parts in separated silhouette or face positions.
    if ranks[0] > 0 {
        // Ricochet: mirror collar above the coupling.
        r.rect(11, -7, 4, 2, BLACK);
        r.rect(12, -7, 2, 1, 0x7fead7);
    }
    if ranks[1] > 0 {
        // Pierce: a slender lance tip beyond the spiral.
        r.rect(24, 0, 3, 1, LIGHT);
        r.rect(23, 1, 2, 1, GOLD);
    }
    if ranks[2] > 0 {
        // Split: twin bronze outriggers.
        r.rect(16, -5, 4, 1, GOLD);
        r.rect(16, 5, 4, 1, GOLD);
        r.rect(16, -4, 1, 1, BRASS);
        r.rect(16, 4, 1, 1, BRASS);
    }
    if ranks[3] > 0 {
        // Chain: suspended violet jump coil.
        r.rect(9, -6, 2, 4, 0x825bb3);
        r.rect(10, -5, 2, 1, 0xc995fa);
    }
    if ranks[4] > 0 {
        // Pulse: capacitive cup under the coupling.
        r.rect(11, 5, 4, 3, BLACK);
        r.rect(12, 6, 2, 1, 0x57b8d7);
    }
    if ranks[5] > 0 {
        // Echo: doubled counterweight at the tail.
        r.rect(-2, -2, 3, 5, BLACK);
        r.rect(-1, -1, 1, 3, 0xa184dc);
    }
    if ranks[6] > 0 {
        // Mark: sight vane above the crank.
        r.rect(5, -6, 3, 3, BLACK);
        r.rect(6, -6, 1, 2, 0xff6d82);
    }
    if ranks[7] > 0 {
        // Shard: crystal inserts below the outriggers.
        r.rect(17, 6, 2, 1, 0x62dae1);
        r.rect(18, 7, 1, 1, LIGHT);
    }
    if ranks[8] > 0 {
        // Overload: red slotted cooling vents on the motor.
        r.rect(6, 0, 1, 2, 0xfb7653);
        r.rect(8, 0, 1, 2, 0xff9d55);
    }
    if ranks[9] > 0 {
        // Phase: three disconnected halo pixels around the tip.
        r.rect(24, -4, 1, 1, 0xbca3ff);
        r.rect(26, -2, 1, 1, 0xcfe0ff);
        r.rect(25, 3, 1, 1, 0xa887f0);
    }
    // Fabricated parts have material-identifiable, non-occluding silhouettes.
    match part {
        Some(0) => {
            r.rect(16, -7, 3, 1, 0x8befdc);
            r.rect(19, -6, 1, 1, 0x58a99f);
        }
        Some(1) => {
            r.rect(1, -6, 2, 2, 0xf07991);
            r.rect(0, -7, 1, 1, LIGHT);
        }
        Some(2) => {
            r.rect(1, 4, 2, 3, 0xcf8558);
            r.rect(1, 6, 2, 1, GOLD);
        }
        _ => {}
    }
    // Relic always sits in the same one-pixel recess, with a second badge.
    match relic {
        Some(0) => {
            r.rect(9, 5, 1, 3, 0x67d9ff);
            r.rect(8, 6, 3, 1, 0x67d9ff);
        }
        Some(1) => {
            r.rect(20, 6, 2, 2, 0xf36c94);
            r.rect(22, 7, 1, 1, LIGHT);
        }
        Some(2) => {
            r.rect(20, -7, 3, 1, 0xd3a8ff);
            r.rect(21, -6, 1, 1, 0xd3a8ff);
        }
        _ => {}
    }
}
