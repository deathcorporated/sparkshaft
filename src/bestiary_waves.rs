// SPDX-License-Identifier: GPL-3.0-only

//! Converts some existing campaign spawns into expanded-bestiary spawns.
//! No coordinates, walls, spawn counts, boss rooms, or camp rooms change.

use crate::{
    bestiary::{FIRST_MOB, MOBS},
    delve_layout::{Layout, ROOM_COUNT, ZONE_LEN},
};

const FIRST_NEW_ROOM: usize = 3;

fn is_regular(room: usize) -> bool {
    room % ZONE_LEN != 5 && room % ZONE_LEN != ZONE_LEN - 1
}

/// Advance in pairs of brains, so each new behavior appears in alternating
/// waves rather than repeating the same silhouette five rooms in succession.
fn kind(index: usize) -> u8 {
    let n = index % MOBS.len();
    let brain = (n / 10) * 2 + n % 2;
    let trick = (n % 10) / 2;
    FIRST_MOB + (brain * 5 + trick) as u8
}

pub fn spice(layout: &mut Layout, room: usize, route: u8) {
    if !(FIRST_NEW_ROOM..ROOM_COUNT).contains(&room) || layout.boss || layout.rest {
        return;
    }
    let depth = (FIRST_NEW_ROOM..room).filter(|&n| is_regular(n)).count();
    let route = route.min(2) as usize;
    let late = depth >= 19;
    let first = depth + depth.saturating_sub(19);
    let offset = [0, 7, 3][route];
    // One newcomer beside legacy enemies in the original early rooms. Later
    // normal rooms and the alternate fronts can combine two newcomers.
    let mut budget = if late || (route != 0 && depth >= 7) {
        2
    } else {
        1
    };
    let len = layout.spawn.len();
    if len == 0 {
        return;
    }
    let begin = (room + route) % len;
    for n in 0..len {
        let i = (begin + n) % len;
        let old = &mut layout.spawn[i].2;
        if *old >= FIRST_MOB - 1 {
            continue;
        }
        let next = if budget == 2 {
            first
        } else if late {
            first + 1
        } else {
            // Alternates introduce some attacks ahead of the normal route.
            first + usize::from(n != 0 && route != 0) * 4
        };
        *old = kind(next + offset);
        budget -= 1;
        if budget == 0 {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{bestiary::mob, delve_layout::room};

    #[test]
    fn all_fifty_mobs_appear_in_real_campaign_layouts() {
        let mut all = [false; 50];
        let mut normal = all;
        for i in 0..ROOM_COUNT {
            for route in 0..3 {
                let base = room(i, route);
                let mut varied = base.clone();
                spice(&mut varied, i, route);
                assert_eq!(base.cover, varied.cover);
                assert_eq!(base.spawn.len(), varied.spawn.len());

                let mut additions = 0;
                for (&(x, y, old), &(new_x, new_y, new)) in base.spawn.iter().zip(&varied.spawn) {
                    assert_eq!((x, y), (new_x, new_y));
                    if old != new {
                        assert!(old < 4, "legacy boss spawn replaced at {i}/{route}");
                        assert!(mob(new).is_some());
                        all[usize::from(new - FIRST_MOB)] = true;
                        if route == 0 {
                            normal[usize::from(new - FIRST_MOB)] = true;
                        }
                        additions += 1;
                    }
                }
                if i < FIRST_NEW_ROOM || base.boss || base.rest {
                    assert_eq!(base.spawn, varied.spawn);
                } else {
                    assert!((1..=2).contains(&additions), "room {i} route {route}");
                    assert!(varied.spawn.iter().any(|&(_, _, id)| id < 4));
                    if i < 12 && route == 0 {
                        assert_eq!(additions, 1, "keep early rooms accessible");
                    }
                }
            }
        }
        assert!(all.into_iter().all(|seen| seen));
        assert!(normal.into_iter().all(|seen| seen));
    }
}
