// SPDX-License-Identifier: GPL-3.0-only

//! Optional guardians: two distinct pattern families separated by half health.
//! The high-level idea of recognizable boss encounters is inspired by the
//! original [Cuphead](https://cupheadgame.com/); no layouts or art are reused.

use crate::delve_layout::{Layout, Rect};

pub const FIRST_KIND: u8 = 55;

#[derive(Clone, Copy, Debug)]
pub struct BossSpec {
    pub name: &'static str,
    pub desc: &'static str,
    pub hp: i16,
    /// 0 anchor, 1 pursue, 2 strafe, 3 orbit, 4 disengage,
    /// 5 vertical patrol, 6 horizontal patrol.
    pub motion: u8,
    /// Pattern IDs documented in ATTACKS. This phase lasts above half health.
    pub phase1: u8,
    /// Pattern ID at and below half health.
    pub phase2: u8,
    pub hue: u32,
}

impl BossSpec {
    pub fn pattern(self, hp: i16) -> &'static Attack {
        &ATTACKS[if hp > self.hp / 2 {
            self.phase1
        } else {
            self.phase2
        } as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Attack {
    pub name: &'static str,
    /// Minimum readable warning at 60 ticks/second. Must precede damage.
    pub windup: u8,
    pub recovery: u8,
    pub rays: u8,
    /// Radians between rays, centered on chosen aim except for full rings.
    pub gap: f32,
    pub speed: f32,
    /// Delays between individual rays, or zero to release simultaneously.
    pub stagger: u8,
}

pub const ATTACKS: [Attack; 7] = [
    Attack {
        name: "ПРИЦЕЛЬНЫЙ ВЕЕР",
        windup: 29,
        recovery: 45,
        rays: 5,
        gap: 0.21,
        speed: 2.45,
        stagger: 0,
    },
    Attack {
        name: "БЕГУЩЕЕ КОЛЬЦО",
        windup: 38,
        recovery: 38,
        rays: 12,
        gap: std::f32::consts::TAU / 12.,
        speed: 1.95,
        stagger: 2,
    },
    Attack {
        name: "ВСТРЕЧНЫЕ КОЛЕИ",
        windup: 22,
        recovery: 44,
        rays: 2,
        gap: std::f32::consts::PI,
        speed: 3.25,
        stagger: 8,
    },
    Attack {
        name: "СМЕЩЁННЫЙ КРЕСТ",
        windup: 32,
        recovery: 32,
        rays: 4,
        gap: std::f32::consts::FRAC_PI_2,
        speed: 2.65,
        stagger: 0,
    },
    Attack {
        name: "ВЕЕРНАЯ РАЗВЁРТКА",
        windup: 36,
        recovery: 30,
        rays: 7,
        gap: 0.36,
        speed: 2.1,
        stagger: 4,
    },
    Attack {
        name: "ОБХОДНАЯ СПИРАЛЬ",
        windup: 24,
        recovery: 41,
        rays: 8,
        gap: 0.69,
        speed: 2.22,
        stagger: 3,
    },
    Attack {
        name: "ПРИТЯЖЕНИЕ",
        windup: 44,
        recovery: 48,
        rays: 10,
        gap: std::f32::consts::TAU / 10.,
        speed: 2.82,
        stagger: 0,
    },
];

pub const BOSSES: [BossSpec; 7] = [
    BossSpec {
        name: "КЛЕПАЛЬЩИК",
        desc: "Прячься от веера. На втором такте выходи между лучами креста.",
        hp: 40,
        motion: 0,
        phase1: 0,
        phase2: 3,
        hue: 0xe9a062,
    },
    BossSpec {
        name: "МАХОВОЙ КНЯЗЬ",
        desc: "Не оставайся у стены: патруль сменяет встречные колеи на кольцо.",
        hp: 43,
        motion: 6,
        phase1: 2,
        phase2: 1,
        hue: 0xe88177,
    },
    BossSpec {
        name: "ПЕПЕЛЬНАЯ ДАМА",
        desc: "Меняй угол раньше, чем раскрывается спираль вокруг её круга.",
        hp: 46,
        motion: 3,
        phase1: 3,
        phase2: 5,
        hue: 0xbe97d8,
    },
    BossSpec {
        name: "КАРЕТНИК",
        desc: "Держи боковой выход: он догоняет, а потом рассеивает залп развёрткой.",
        hp: 49,
        motion: 1,
        phase1: 4,
        phase2: 2,
        hue: 0xd2ab67,
    },
    BossSpec {
        name: "СБОРЩИК ЭХА",
        desc: "Используй простенки между кольцами. При долгом замахе отойди от центра.",
        hp: 53,
        motion: 2,
        phase1: 1,
        phase2: 6,
        hue: 0x80cec3,
    },
    BossSpec {
        name: "СТЕКЛЯННЫЙ КОРОЛЬ",
        desc: "Отход мешает гнаться. Перехвати его у угла после спирали.",
        hp: 58,
        motion: 4,
        phase1: 5,
        phase2: 0,
        hue: 0x80a7db,
    },
    BossSpec {
        name: "ЗАТВОРЩИК",
        desc: "Отступи на замахе притяжения. Потом пересекай развёртку между выстрелами.",
        hp: 64,
        motion: 5,
        phase1: 6,
        phase2: 4,
        hue: 0xd5cf8b,
    },
];

pub fn boss(kind: u8) -> Option<&'static BossSpec> {
    BOSSES.get(kind.checked_sub(FIRST_KIND)? as usize)
}

const fn r(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect { x, y, w, h }
}

type Spawn = (i32, i32, u8);
struct Plan(usize, &'static [Rect], &'static [Spawn]);

const ROOMS: [Plan; 7] = [
    // Pair of long breaks, generous lanes around the anchor.
    Plan(
        0,
        &[r(89, 106, 49, 16), r(247, 126, 50, 16)],
        &[(192, 106, 55)],
    ),
    // Rail gaps are wide enough to cross the boss's horizontal path.
    Plan(
        0,
        &[r(80, 83, 24, 53), r(138, 139, 43, 14), r(239, 140, 47, 14)],
        &[(269, 102, 56), (67, 151, 0)],
    ),
    // Offset pillars trace an oval route with an open center.
    Plan(
        1,
        &[
            r(119, 90, 18, 30),
            r(235, 87, 19, 34),
            r(108, 146, 44, 13),
            r(242, 149, 37, 15),
        ],
        &[(192, 109, 57)],
    ),
    // Pursuit across alternate high/low bends; no blocked cul-de-sacs.
    Plan(
        1,
        &[r(78, 123, 80, 16), r(227, 92, 81, 15)],
        &[(167, 86, 58), (301, 143, 2)],
    ),
    // Separate retreat alcoves are forgiving against the radial stage.
    Plan(
        2,
        &[
            r(91, 94, 21, 43),
            r(147, 132, 29, 19),
            r(214, 131, 30, 18),
            r(276, 95, 22, 38),
        ],
        &[(194, 91, 59)],
    ),
    // A diagonal system of undersized stanchions limits safe retreat.
    Plan(
        2,
        &[r(112, 93, 30, 31), r(165, 121, 24, 16), r(247, 134, 31, 23)],
        &[(279, 87, 60), (67, 145, 1)],
    ),
    // Four offset baffles, with a central aisle for vertical motion.
    Plan(
        3,
        &[
            r(85, 100, 53, 14),
            r(237, 114, 55, 14),
            r(127, 147, 26, 13),
            r(236, 154, 28, 12),
        ],
        &[(192, 105, 61), (64, 83, 2), (321, 76, 2)],
    ),
];

pub fn arena(index: usize) -> Option<Layout> {
    let b = BOSSES.get(index)?;
    let Plan(zone, cover, spawn) = &ROOMS[index];
    Some(Layout {
        zone: *zone,
        title: b.name,
        cover: cover.to_vec(),
        spawn: spawn.to_vec(),
        boss: true,
        rest: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::delve_layout::{ENTRY, EXIT};
    use std::collections::{BTreeSet, VecDeque};

    #[test]
    fn boss_ids_and_both_phases_are_distinct() {
        let mut pairs = BTreeSet::new();
        let mut motions = BTreeSet::new();
        for (i, b) in BOSSES.iter().enumerate() {
            assert_eq!(boss(FIRST_KIND + i as u8).unwrap().name, b.name);
            assert!(pairs.insert((b.phase1, b.phase2)));
            assert!(motions.insert(b.motion));
            assert_ne!(b.phase1, b.phase2);
            assert_ne!(b.pattern(b.hp), b.pattern(b.hp / 2));
            assert!(b.pattern(b.hp).windup >= 22);
            assert!(b.pattern(1).recovery >= 30);
        }
        assert!(boss(54).is_none());
        assert!(boss(62).is_none());
    }

    #[test]
    fn seven_rooms_have_clear_entry_gate_and_reachable_spawns() {
        for i in 0..BOSSES.len() {
            let map = arena(i).unwrap();
            let walk = |(x, y): (i32, i32)| {
                (24..=360).contains(&x)
                    && (65..=195).contains(&y)
                    && !map.cover.iter().any(|r| {
                        (r.x - 8..=r.x + r.w + 8).contains(&x)
                            && (r.y - 8..=r.y + r.h + 8).contains(&y)
                    })
            };
            assert!(walk(ENTRY), "entry obstructed in {i}");
            let key = |(x, y)| (y * 384 + x) as usize;
            let mut seen = [false; 384 * 216];
            let mut queue = VecDeque::from([ENTRY]);
            seen[key(ENTRY)] = true;
            while let Some((x, y)) = queue.pop_front() {
                for p in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                    if walk(p) && !seen[key(p)] {
                        seen[key(p)] = true;
                        queue.push_back(p);
                    }
                }
            }
            assert!(seen[key(EXIT)], "gate unreachable in {i}");
            let guardians: Vec<_> = map.spawn.iter().filter(|s| boss(s.2).is_some()).collect();
            assert_eq!(guardians.len(), 1);
            assert_eq!(guardians[0].2, FIRST_KIND + i as u8);
            for &(x, y, _) in &map.spawn {
                assert!(seen[key((x, y))], "spawn obstructed in {i}: ({x}, {y})");
            }
        }
        assert!(arena(BOSSES.len()).is_none());
    }
}
