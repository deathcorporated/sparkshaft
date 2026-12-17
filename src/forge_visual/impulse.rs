// SPDX-License-Identifier: GPL-3.0-only
//! Импульс: a single chunky amber capacitor, upgraded along ten distinct rails.

use super::Rig;

const EDGE: u32 = 0x191726;
const SHELL: u32 = 0x854d4c;
const FACET: u32 = 0xc98d68;
const GOLD: u32 = 0xffcb7a;
const WHITE: u32 = 0xffeee0;
const ICE: u32 = 0x78ded2;

fn row(r: &mut Rig<'_>, x: i32, y: i32, rank: u8, color: u32) {
    // All six ranks light distinct, adjacent whole pixels; no flashing parity.
    r.rect(x, y, i32::from(rank.min(6)), 1, color);
}

pub(super) fn draw(
    r: &mut Rig<'_>,
    ranks: &[u8; 10],
    part: Option<u8>,
    relic: Option<u8>,
    tick: u32,
) {
    // The rounded capacitor row, pale ceramic ferrule, and offset hand loop
    // are the silhouette landmarks; these remain visible with a loaded build.
    r.rect(1, -3, 5, 6, EDGE);
    r.rect(4, -4, 13, 9, EDGE);
    r.rect(7, -5, 7, 1, EDGE);
    r.rect(16, -3, 5, 7, EDGE);
    r.rect(20, -2, 3, 5, EDGE);
    r.rect(5, 4, 5, 3, EDGE);
    r.rect(5, -3, 11, 7, SHELL);
    r.rect(7, -4, 7, 1, FACET);
    r.rect(2, -2, 3, 3, SHELL);
    r.rect(6, 4, 3, 2, SHELL);
    r.rect(17, -2, 3, 5, FACET);
    r.rect(20, -1, 2, 3, 0x514254);
    r.rect(6, -2, 8, 3, 0xae652f);
    r.rect(7, -2, 6, 1, GOLD);
    r.rect(8, -1, 4, 1, if tick / 18 % 4 == 0 { WHITE } else { GOLD });
    r.rect(17, -1, 2, 2, WHITE);

    if ranks[0] > 0 {
        // Bounce: the upper brass reflecting shoe expands toward the muzzle.
        r.rect(14, -7, 9, 2, 0x654453);
        r.rect(15, -6, 7, 1, 0xce7f56);
        row(r, 16, -8, ranks[0], GOLD);
    }
    if ranks[1] > 0 {
        // Pierce: centered white needle extends ahead of the ceramic ferrule.
        r.rect(21, -2, 4, 3, EDGE);
        r.rect(22, -1, 2, 1, WHITE);
        row(r, 19, 1, ranks[1], WHITE);
    }
    if ranks[2] > 0 {
        // Split: twin stub prongs leave the center needle unobscured.
        r.rect(20, -4, 4, 1, 0xd989d8);
        r.rect(18, 3, 7, 1, 0x814984);
        row(r, 18, 4, ranks[2], 0xf0afdf);
    }
    if ranks[3] > 0 {
        // Chain: suspended violet braid along the upper receiver.
        r.rect(7, -6, 8, 1, 0x6d568b);
        row(r, 8, -7, ranks[3], 0xc7a8ff);
    }
    if ranks[4] > 0 {
        // Pulse: a turquoise winding under the visible amber cell.
        r.rect(10, 2, 7, 2, 0x2d6871);
        row(r, 11, 3, ranks[4], ICE);
    }
    if ranks[5] > 0 {
        // Echo: doubled rear plates, offset from each other.
        r.rect(0, -3, 2, 4, 0x967ea7);
        r.rect(1, -1, 5, 1, 0xaf82ca);
        row(r, 0, -2, ranks[5], 0xd8bbed);
    }
    if ranks[6] > 0 {
        // Mark: a red sight sits below the reflecting shoe, not on it.
        r.rect(17, -4, 2, 1, 0xd05068);
        row(r, 15, -5, ranks[6], 0xff7789);
    }
    if ranks[7] > 0 {
        // Shard: small detachable plates hanging below the cell.
        r.rect(10, 5, 6, 2, 0x3e6175);
        r.rect(11, 8, 2, 1, 0x7bb8d0);
        r.rect(14, 8, 1, 1, 0x7bb8d0);
        row(r, 10, 7, ranks[7], 0xa2e1ff);
    }
    if ranks[8] > 0 {
        // Overload: a bank of orange heat fins visible behind the amber cell.
        r.rect(1, -4, 6, 1, 0x9a4f48);
        row(r, 1, -5, ranks[8], 0xff855b);
    }
    if ranks[9] > 0 {
        // Phase: an under-barrel purple cage that ends short of the needle.
        r.rect(17, 5, 1, 2, 0xbe97e8);
        r.rect(23, 5, 1, 2, 0xbe97e8);
        r.rect(17, 7, 7, 1, 0x795b93);
        row(r, 18, 6, ranks[9], 0xe7beff);
    }

    // Crafted parts occupy the rear hardpoint, leaving all rank pixels intact.
    match part {
        Some(0) => {
            r.rect(1, 5, 3, 3, SHELL);
            r.rect(2, 6, 1, 2, GOLD);
        }
        Some(1) => {
            r.rect(0, 3, 4, 2, 0x326c72);
            r.rect(1, 3, 2, 1, ICE);
        }
        Some(2) => {
            r.rect(1, 5, 3, 2, 0x72475f);
            r.rect(0, 6, 1, 1, 0xf388d1);
            r.rect(3, 7, 1, 1, 0xf388d1);
        }
        _ => {}
    }
    // Relic seal goes in the otherwise empty socket on the handle.
    match relic {
        Some(0) => {
            r.rect(5, 6, 4, 2, 0x745a41);
            r.rect(6, 6, 2, 1, GOLD);
        }
        Some(1) => {
            r.rect(5, 6, 4, 2, 0x803c59);
            r.rect(6, 6, 1, 2, 0xfd768b);
        }
        Some(2) => {
            r.rect(5, 6, 4, 2, 0x4d4469);
            r.rect(6, 7, 2, 1, 0xb9a7ff);
        }
        _ => {}
    }
}
