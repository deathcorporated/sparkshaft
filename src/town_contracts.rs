// SPDX-License-Identifier: GPL-3.0-only

//! Optional, standalone fights under the foreman's notice board.
//! These are new rooms, not routes into the main expedition.

use crate::delve_layout::{Layout, Rect};

#[derive(Clone, Copy, Debug)]
pub struct Contract {
    pub name: &'static str,
    pub desc: &'static str,
    /// Town tokens awarded only for the first successful clearance.
    pub reward: u16,
    /// Number of completed contracts required to accept.
    pub unlock: usize,
    pub hp: u8,
    /// Supplied abilities are loaned for this fight only.
    pub spell_mask: u8,
}

pub const CONTRACTS: [Contract; 6] = [
    Contract {
        name: "ТИХАЯ СМЕНА",
        desc: "Сними три турели с разных линий.",
        reward: 8,
        unlock: 0,
        hp: 6,
        spell_mask: 0,
    },
    Contract {
        name: "РЫВОК ЗА УГЛОМ",
        desc: "Переживи засаду в тесном проходе.",
        reward: 10,
        unlock: 0,
        hp: 5,
        spell_mask: 1,
    },
    Contract {
        name: "ПЕРЕКРЁСТНЫЙ ОГОНЬ",
        desc: "Две турели прикрывают дозорных.",
        reward: 14,
        unlock: 1,
        hp: 5,
        spell_mask: 3,
    },
    Contract {
        name: "ПЛОМБА НА ОТСЕКЕ",
        desc: "Останови тяжёлый дозор у труб.",
        reward: 18,
        unlock: 2,
        hp: 4,
        spell_mask: 7,
    },
    Contract {
        name: "ЗОЛЬНЫЙ ПРИКАЗ",
        desc: "Срази смотрителя в горловине.",
        reward: 26,
        unlock: 3,
        hp: 4,
        spell_mask: 11,
    },
    Contract {
        name: "ДВОЙНОЙ КАРАУЛ",
        desc: "Два смотрителя. Раздели их укрытием.",
        reward: 36,
        unlock: 4,
        hp: 4,
        spell_mask: 31,
    },
];

const fn r(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect { x, y, w, h }
}

type Spawn = (i32, i32, u8);
struct Plan(usize, bool, &'static [Rect], &'static [Spawn]);

const PLANS: [Plan; 6] = [
    // Offset two breaks in the long sightlines, no rushing pressure.
    Plan(
        0,
        false,
        &[r(89, 106, 57, 14), r(231, 125, 62, 16)],
        &[(67, 83, 1), (191, 95, 1), (311, 100, 1)],
    ),
    // Near and far threats from both sides of the raised loading platform.
    Plan(
        0,
        false,
        &[r(125, 93, 134, 17), r(92, 130, 23, 23), r(270, 130, 23, 23)],
        &[(86, 101, 2), (303, 107, 2), (130, 147, 0), (246, 147, 0)],
    ),
    // A wide upper firing line crossing narrower routes around the square columns.
    Plan(
        1,
        false,
        &[r(111, 93, 18, 53), r(255, 99, 18, 46), r(171, 120, 42, 17)],
        &[
            (65, 92, 1),
            (323, 96, 1),
            (166, 96, 3),
            (217, 96, 3),
            (194, 106, 2),
        ],
    ),
    // Broken sideways galleries rather than symmetric cover: room to kite,
    // but approaching either near-side heavy leaves a diagonally open angle.
    Plan(
        2,
        false,
        &[
            r(78, 99, 67, 16),
            r(127, 132, 30, 25),
            r(220, 102, 62, 18),
            r(270, 136, 56, 16),
        ],
        &[
            (66, 131, 3),
            (121, 82, 2),
            (198, 104, 0),
            (238, 145, 3),
            (312, 103, 1),
            (337, 127, 0),
        ],
    ),
    // Cover curves around the boss, with broad lower exits on either side.
    Plan(
        1,
        true,
        &[r(98, 89, 31, 60), r(255, 89, 31, 60), r(164, 125, 56, 16)],
        &[(192, 89, 4), (75, 135, 2), (306, 133, 1)],
    ),
    // Independent boss lanes permit fighting a warden at a time if the player
    // breaks line of sight across the stanchion, with routes either side.
    Plan(
        2,
        true,
        &[r(177, 82, 28, 73), r(86, 114, 41, 18), r(257, 114, 41, 18)],
        &[(120, 87, 4), (263, 87, 4), (65, 139, 0), (304, 151, 0)],
    ),
];

pub fn layout(ix: usize) -> Option<Layout> {
    let contract = CONTRACTS.get(ix)?;
    let Plan(zone, boss, cover, spawn) = &PLANS[ix];
    Some(Layout {
        zone: *zone,
        title: contract.name,
        cover: cover.to_vec(),
        spawn: spawn.to_vec(),
        boss: *boss,
        rest: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::delve_layout::{ENTRY, EXIT};
    use std::collections::{BTreeSet, VecDeque};

    #[test]
    fn all_spawns_and_exits_are_reachable_with_eight_pixel_clearance() {
        for ix in 0..CONTRACTS.len() {
            let room = layout(ix).expect("contract layout");
            let mut queue = VecDeque::from([ENTRY]);
            let mut reachable = vec![false; 384 * 216];
            let key = |(x, y): (i32, i32)| (y * 384 + x) as usize;
            let walkable = |(x, y): (i32, i32)| {
                (24..=360).contains(&x)
                    && (65..=195).contains(&y)
                    && !room.cover.iter().any(|r| {
                        (r.x - 8..=r.x + r.w + 8).contains(&x)
                            && (r.y - 8..=r.y + r.h + 8).contains(&y)
                    })
            };
            assert!(walkable(ENTRY));
            reachable[key(ENTRY)] = true;
            while let Some((x, y)) = queue.pop_front() {
                for point in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                    if walkable(point) && !reachable[key(point)] {
                        reachable[key(point)] = true;
                        queue.push_back(point);
                    }
                }
            }
            assert!(reachable[key(EXIT)], "exit of {ix}");
            for (x, y, kind) in room.spawn {
                assert!(
                    kind <= 4 && walkable((x, y)) && reachable[key((x, y))],
                    "{ix}: blocked ({x}, {y})"
                );
                assert!(
                    (x - ENTRY.0).abs() + (y - ENTRY.1).abs() >= 45,
                    "{ix}: spawn adjacent to entry"
                );
            }
        }
        assert!(layout(CONTRACTS.len()).is_none());
    }

    #[test]
    fn layouts_formations_and_work_rewards_remain_distinct() {
        let mut names = BTreeSet::new();
        let mut geometry = Vec::new();
        let mut formation = BTreeSet::new();
        let mut last_reward = 0;
        for (ix, c) in CONTRACTS.iter().enumerate() {
            let room = layout(ix).unwrap();
            assert!(names.insert(c.name));
            assert!(!geometry.contains(&room.cover));
            geometry.push(room.cover);
            let mut kinds: Vec<_> = room.spawn.iter().map(|(_, _, kind)| *kind).collect();
            kinds.sort_unstable();
            assert!(formation.insert(kinds));
            assert!(c.unlock <= ix);
            assert!(c.reward > last_reward);
            assert!((3..=6).contains(&c.hp));
            assert_eq!(c.spell_mask & !31, 0);
            last_reward = c.reward;
        }
    }
}
