// SPDX-License-Identifier: GPL-3.0-only
//! Веер: terraced nozzle block with exposed splitters and a fluted ceramic shell.

use super::Rig;

pub(super) fn draw(
    r: &mut Rig<'_>,
    ranks: &[u8; 10],
    part: Option<u8>,
    relic: Option<u8>,
    tick: u32,
) {
    const INK: u32 = 0x171628;
    const SHELL: u32 = 0x57415f;
    const FACE: u32 = 0xa86885;
    const HIGH: u32 = 0xf2a99c;
    const BRASS: u32 = 0xe9a957;
    const COLD: u32 = 0x86ebd2;
    const LIGHT: u32 = 0xffe6bf;
    let [
        bounce,
        pierce,
        split,
        chain,
        pulse,
        echo,
        mark,
        shard,
        overload,
        phase,
    ] = ranks.map(|level| i32::from(level.min(6)));

    // Base shell, thumb ring, and two stepped wings around the central bore.
    r.rect(0, -2, 4, 5, INK);
    r.rect(1, -1, 3, 3, FACE);
    r.rect(3, -4, 13, 9, INK);
    r.rect(4, -3, 12, 7, SHELL);
    r.rect(4, -3, 12, 1, HIGH);
    r.rect(5, 2, 11, 1, FACE);
    r.rect(6, -2, 2, 4, INK);
    r.rect(7, -1, 1, 2, BRASS);
    for y in [-5, 3] {
        r.rect(13, y, 4, 3, INK);
        r.rect(15, y, 5, 2, SHELL);
        r.rect(18, y - 1, 3, 3, INK);
        r.rect(19, y, 1, 1, HIGH);
    }
    r.rect(14, -2, 8, 5, INK);
    r.rect(14, -1, 7, 3, FACE);
    r.rect(21, 0, 1, 1, LIGHT);

    // Independent footprints: each family adds an identifiable shape; later
    // families do not paint over the smaller families' tell-tale features.
    if bounce > 0 {
        r.rect(14, -7, 4, 2, INK);
        r.rect(17, -8, 2, 3, INK);
        r.rect(15, -7, 2, 1, BRASS);
        r.rect(18, -8, 1, 2, BRASS);
    }
    if pierce > 0 {
        r.rect(22, -1, 2, 3, INK);
        r.rect(22, 0, 2, 1, LIGHT);
    }
    if split > 0 {
        for y in [-5, 3] {
            r.rect(21, y, 2, 1, FACE);
            r.rect(22, y - 1, 1, 2, HIGH);
        }
    }
    if chain > 0 {
        r.rect(8, -6, 4, 2, INK);
        r.rect(8, -5, 1, 1, COLD);
        r.rect(10, -6, 1, 1, COLD);
        r.rect(11, -5, 1, 1, COLD);
    }
    if pulse > 0 {
        r.rect(9, -2, 4, 4, INK);
        r.rect(10, -2, 2, 4, BRASS);
        r.rect(9, -1, 4, 2, COLD);
        r.rect(10, -1, 2, 2, LIGHT);
    }
    if echo > 0 {
        r.rect(3, 5, 4, 2, INK);
        r.rect(4, 5, 1, 1, FACE);
        r.rect(6, 6, 1, 1, HIGH);
    }
    if mark > 0 {
        r.rect(12, -6, 2, 2, INK);
        r.rect(13, -7, 1, 2, LIGHT);
    }
    if shard > 0 {
        r.rect(13, 6, 5, 2, INK);
        r.rect(14, 6, 1, 1, 0xd4a9ff);
        r.rect(15, 7, 1, 1, 0x9c76d0);
        r.rect(17, 6, 1, 1, LIGHT);
    }
    if overload > 0 {
        r.rect(19, 5, 5, 3, INK);
        r.rect(20, 6, 3, 1, 0xe7774e);
        r.rect(21, 7, 1, 1, if tick / 8 % 2 == 0 { BRASS } else { HIGH });
    }
    if phase > 0 {
        r.rect(0, -4, 2, 1, 0xcc9ced);
        r.rect(0, 3, 2, 1, 0xcc9ced);
        r.rect(-1, -3, 1, 6, 0x8562ae);
    }

    // Mounted gear lives behind the nozzle bank, outside the upgrade features.
    match part {
        Some(0) => {
            r.rect(3, -8, 4, 2, INK);
            r.rect(4, -8, 2, 1, BRASS);
            r.rect(6, -7, 1, 1, LIGHT);
        }
        Some(1) => {
            r.rect(3, -8, 4, 2, INK);
            r.rect(3, -8, 1, 1, COLD);
            r.rect(5, -7, 2, 1, COLD);
        }
        Some(2) => {
            r.rect(3, -8, 4, 2, INK);
            r.rect(4, -8, 1, 2, 0xf48871);
            r.rect(6, -8, 1, 2, BRASS);
        }
        _ => {}
    }
    match relic {
        Some(0) => {
            r.rect(8, 5, 5, 3, INK);
            r.rect(9, 5, 3, 1, COLD);
            r.rect(10, 7, 1, 1, COLD);
        }
        Some(1) => {
            r.rect(8, 5, 5, 3, INK);
            r.rect(9, 6, 3, 1, 0xcf98ee);
            r.rect(10, 5, 1, 1, LIGHT);
        }
        Some(2) => {
            r.rect(8, 5, 5, 3, INK);
            r.rect(9, 5, 1, 2, BRASS);
            r.rect(11, 6, 1, 2, 0xef865c);
        }
        _ => {}
    }
}
