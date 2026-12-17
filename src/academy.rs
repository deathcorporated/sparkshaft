// SPDX-License-Identifier: GPL-3.0-only

//! Sequential, optional sparring rooms taught by the Copper Town mage.
use crate::delve_layout::{Layout, Rect};

#[derive(Clone, Copy, Debug)]
pub struct Lesson {
    pub name: &'static str,
    pub desc: &'static str,
    pub level: u8,
    pub reward: u64,
}

pub const LESSONS: [Lesson; 3] = [
    Lesson {
        name: "ПЕРВАЯ ПЕЧАТЬ",
        desc: "Сними дозор, прикрываясь колоннами. Награда: заклинания тратят меньше выносливости.",
        level: 5,
        reward: 125,
    },
    Lesson {
        name: "ДВА КРУГА",
        desc: "Раздели силы на узком переходе. Награда: заклинания действуют шире.",
        level: 15,
        reward: 275,
    },
    Lesson {
        name: "ПЕЧАТЬ МАСТЕРА",
        desc: "Победи стража и его дозор. Награда: быстрее возвращается готовность заклинаний.",
        level: 25,
        reward: 500,
    },
];

const fn r(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect { x, y, w, h }
}

type Spawn = (i32, i32, u8);
type Arena = (usize, bool, &'static [Rect], &'static [Spawn]);

const ROOMS: [Arena; 3] = [
    (
        0,
        false,
        &[r(111, 101, 19, 40), r(249, 112, 16, 29)],
        &[(78, 111, 0), (198, 84, 1), (306, 97, 0)],
    ),
    (
        2,
        false,
        &[r(56, 106, 90, 14), r(238, 128, 88, 14), r(175, 91, 23, 24)],
        &[
            (77, 80, 2),
            (143, 148, 3),
            (227, 83, 1),
            (308, 93, 2),
            (294, 160, 1),
        ],
    ),
    (
        3,
        true,
        &[r(92, 94, 24, 57), r(268, 94, 24, 57), r(158, 123, 66, 17)],
        &[(192, 86, 4), (138, 94, 3), (244, 94, 1)],
    ),
];

pub fn arena(idx: usize) -> Option<Layout> {
    let lesson = LESSONS.get(idx)?;
    let &(zone, boss, cover, spawn) = ROOMS.get(idx)?;
    Some(Layout {
        zone,
        title: lesson.name,
        cover: cover.to_vec(),
        spawn: spawn.to_vec(),
        boss,
        rest: false,
    })
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MageProgress {
    /// Completed lessons as a contiguous bit prefix (0, 1, 3, 7).
    pub completed: u8,
}

impl MageProgress {
    pub fn mastery(&self) -> u8 {
        (self.completed & 7).trailing_ones() as u8
    }

    /// Previously completed lessons remain available to replay but pay no prize.
    pub fn can_start(&self, idx: usize, level: u8) -> bool {
        LESSONS
            .get(idx)
            .is_some_and(|lesson| level >= lesson.level && idx <= self.mastery() as usize)
    }

    /// Call only after a victory; invalid, skipped, and duplicate wins do not pay.
    pub fn claim(&mut self, idx: usize) -> bool {
        if idx >= LESSONS.len() || idx != self.mastery() as usize {
            return false;
        }
        self.completed |= 1 << idx;
        true
    }

    pub fn encode(&self) -> String {
        format!("mage1:{}", self.completed)
    }

    pub fn decode(token: &str) -> Option<Self> {
        let completed = match token {
            "mage1:0" => 0,
            "mage1:1" => 1,
            "mage1:3" => 3,
            "mage1:7" => 7,
            _ => return None,
        };
        Some(Self { completed })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::delve_layout::{ENTRY, EXIT};
    use std::collections::VecDeque;

    #[test]
    fn lessons_require_level_and_prior_win_and_only_pay_once() {
        let mut p = MageProgress::default();
        for (i, lesson) in LESSONS.iter().enumerate() {
            assert_eq!(p.mastery() as usize, i);
            assert!(!p.can_start(i, lesson.level - 1));
            assert!(p.can_start(i, lesson.level));
            assert!(!p.can_start(i + 1, 30) && !p.claim(i + 1));
            assert!(p.claim(i));
            assert!(!p.claim(i));
            assert!(p.can_start(i, lesson.level));
            assert_eq!(MageProgress::decode(&p.encode()), Some(p.clone()));
        }
        assert!(!p.claim(3));
        for invalid in [
            "mage1:2", "mage1:5", "mage1:8", "mage1:01", "mage1:1 ", "mage2:0", "",
        ] {
            assert!(MageProgress::decode(invalid).is_none());
        }
    }

    #[test]
    fn entry_exit_and_enemies_stay_reachable() {
        for i in 0..LESSONS.len() {
            let map = arena(i).unwrap();
            let walk = |(x, y): (i32, i32)| {
                (24..=360).contains(&x)
                    && (65..=195).contains(&y)
                    && !map.cover.iter().any(|r| {
                        (r.x - 8..=r.x + r.w + 8).contains(&x)
                            && (r.y - 8..=r.y + r.h + 8).contains(&y)
                    })
            };
            let key = |(x, y): (i32, i32)| (y * 384 + x) as usize;
            let mut seen = [false; 384 * 216];
            let mut queue = VecDeque::from([ENTRY]);
            assert!(walk(ENTRY));
            seen[key(ENTRY)] = true;
            while let Some((x, y)) = queue.pop_front() {
                for p in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                    if walk(p) && !seen[key(p)] {
                        seen[key(p)] = true;
                        queue.push_back(p);
                    }
                }
            }
            assert!(seen[key(EXIT)], "lesson {i} exit");
            for &(x, y, _) in &map.spawn {
                assert!(seen[key((x, y))], "lesson {i}: ({x}, {y})");
            }
        }
        assert!(arena(3).is_none());
    }
}
