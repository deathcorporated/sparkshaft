// SPDX-License-Identifier: GPL-3.0-only

//! Campaign encounter composition. Reuse reachability-tested spawn sites.

use crate::{
    bestiary::{FIRST_MOB, MOBS, mob},
    delve_layout::{Layout, ROOM_COUNT, ZONE_LEN},
};

const FIRST_NEW_ROOM: usize = 4;

fn is_regular(room: usize) -> bool {
    room % ZONE_LEN != 5 && room % ZONE_LEN != ZONE_LEN - 1
}

/// Walk the complete catalog, introducing distinct attack families before
/// returning to the same family's next variation.
fn kind(index: usize) -> u8 {
    let n = index % MOBS.len();
    let brain = [0, 1, 2, 3, 5, 6, 4, 8, 7, 9][n % 10];
    FIRST_MOB + (brain * 5 + n / 10) as u8
}

pub(super) fn charge(brain: u8) -> bool {
    matches!(brain, 2 | 9)
}

pub(super) fn crossfire(brain: u8) -> bool {
    matches!(brain, 1 | 3 | 5 | 6 | 8)
}

fn paired(brain: u8, route: usize) -> u8 {
    match brain {
        2 | 9 => 7,
        7 => [2, 9, 2][route],
        1 | 3 | 5 | 6 | 8 => {
            let partner = [6, 8, 1][route];
            if brain == partner { 5 } else { partner }
        }
        // Close enforcers and rings get a flank shooter rather than another
        // close enforcer; a second ranged catalog slot can join crossfire.
        _ => [1, 6, 8][route],
    }
}

pub fn spice(layout: &mut Layout, room: usize, route: u8) {
    if !(3..ROOM_COUNT).contains(&room) || layout.boss || layout.rest {
        return;
    }
    let route = usize::from(route.min(2));
    if room == 3 {
        // Preserve the tutorial's original introductory mob and placement.
        let len = layout.spawn.len();
        if len != 0 {
            let at = (room + route) % len;
            if layout.spawn[at].2 < FIRST_MOB - 1 {
                layout.spawn[at].2 = FIRST_MOB + [0, 8, 6][route];
            }
        }
        return;
    }
    let zone = layout.zone.min(3);
    let offset = (FIRST_NEW_ROOM..room)
        .filter(|&n| is_regular(n))
        .map(|n| if n < ZONE_LEN { 1 } else { 2 })
        .sum::<usize>()
        + [0, 13, 27][route];

    let mut sites: Vec<_> = (0..layout.spawn.len())
        .filter(|&i| layout.spawn[i].2 < FIRST_MOB - 1)
        .collect();
    if sites.is_empty() {
        return;
    }
    // Normal route keeps a readable central lead. The wings change pressure
    // direction, and the companion uses the other side when possible.
    sites.sort_by_key(|&i| {
        let x = layout.spawn[i].0;
        match route {
            1 => x,
            2 => -x,
            _ => (x - 192).abs(),
        }
    });
    let front = sites.remove(0);
    let lead = kind(offset);
    layout.spawn[front].2 = lead;

    if zone >= 1 && !sites.is_empty() {
        let mut next = kind(offset + 1);
        // Keep both catalog assignments in the normal route. On hard forks
        // bring the partner online earlier in place of the second rotation.
        if zone == 1 && route != 0 {
            let brain = mob(lead).unwrap().brain;
            next = FIRST_MOB + paired(brain, route) * 5 + (room % 5) as u8;
        }
        let rear = sites.pop().unwrap();
        layout.spawn[rear].2 = next;

        if zone >= 2 && !sites.is_empty() {
            let a = mob(lead).unwrap().brain;
            let b = mob(next).unwrap().brain;
            let anchor = [a, b]
                .into_iter()
                .find(|&n| charge(n) || n == 7)
                .or_else(|| [a, b].into_iter().find(|&n| crossfire(n)))
                .unwrap_or(a);
            let extra = sites.pop().unwrap();
            let trick = ((room + route + zone) % 5) as u8;
            layout.spawn[extra].2 = FIRST_MOB + paired(anchor, route) * 5 + trick;

            if zone == 3 && route != 0 && sites.len() >= 2 {
                let extra = sites.pop().unwrap();
                // Final alternate fronts add area denial (ring vs. mortar).
                let denial = if route == 1 { 4 } else { 7 };
                layout.spawn[extra].2 = FIRST_MOB + denial * 5 + trick;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::delve_layout::room;

    #[test]
    fn all_fifty_mobs_appear_in_real_campaign_layouts() {
        let mut all = [false; 50];
        let mut normal = all;
        let mut joined = [false; 2];
        for i in 0..ROOM_COUNT {
            for route in 0..3 {
                let base = room(i, route);
                let mut varied = base.clone();
                spice(&mut varied, i, route);
                assert_eq!(base.cover, varied.cover);
                assert_eq!(base.spawn.len(), varied.spawn.len());

                let mut brains = vec![];
                for (&(x, y, old), &(new_x, new_y, new)) in base.spawn.iter().zip(&varied.spawn) {
                    assert_eq!((x, y), (new_x, new_y));
                    if old != new {
                        assert!(old < 4, "legacy boss spawn replaced at {i}/{route}");
                        brains.push(mob(new).unwrap().brain);
                        all[usize::from(new - FIRST_MOB)] = true;
                        if route == 0 {
                            normal[usize::from(new - FIRST_MOB)] = true;
                        }
                    }
                }
                if i < 3 || base.boss || base.rest {
                    assert_eq!(base.spawn, varied.spawn);
                } else if i == 3 {
                    let mut tutorial = base.spawn.clone();
                    let at = (i + usize::from(route)) % tutorial.len();
                    tutorial[at].2 = FIRST_MOB + [0, 8, 6][usize::from(route)];
                    assert_eq!(varied.spawn, tutorial);
                } else {
                    let expected = match i / ZONE_LEN {
                        0 => 1,
                        1 => 2,
                        _ => 3,
                    };
                    assert!(
                        (expected..=expected + usize::from(i >= 36 && route != 0))
                            .contains(&brains.len()),
                        "room {i} route {route}: {brains:?}"
                    );
                    assert!(varied.spawn.iter().any(|&(_, _, id)| id < 4));
                    if i >= 24 {
                        joined[0] |= brains.contains(&7) && brains.iter().copied().any(charge);
                        joined[1] |= brains.iter().copied().filter(|&n| crossfire(n)).count() >= 2;
                    }
                }
            }
        }
        assert!(all.into_iter().all(|seen| seen));
        assert!(normal.into_iter().all(|seen| seen));
        assert_eq!(joined, [true; 2]);
    }
}
