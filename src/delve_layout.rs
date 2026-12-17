// SPDX-License-Identifier: GPL-3.0-only

//! A hand-shaped catalogue of tactical floor plans, sequenced over four strata.
//! Paths use ordinary 2D movement only. The gate and camp positions stay stable.

pub const ROOM_COUNT: usize = 48;
pub const ZONE_LEN: usize = 12;
pub const ENTRY: (i32, i32) = (192, 180);
pub const EXIT: (i32, i32) = (192, 65);
pub const ROUTE_NAMES: [&str; 3] = ["ШТОЛЬНЯ", "ПЕРЕГРУЗКА", "ТАЙНИК"];
pub const ZONE_NAMES: [&str; 4] = [
    "МЕДНЫЙ ШОВ",
    "ЗОЛЬНЫЙ КАРМАН",
    "ЧЁРНЫЙ СОЛЕВАР",
    "СЕРДЦЕ ШАХТЫ",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
impl Rect {
    fn mirror(self) -> Self {
        Self {
            x: 384 - self.x - self.w,
            ..self
        }
    }
}

#[derive(Clone, Debug)]
pub struct Layout {
    pub zone: usize,
    pub title: &'static str,
    pub cover: Vec<Rect>,
    /// (x, y, kind); 0 Rush, 1 Gunner, 2 Lunge, 3 Ward, 4 Warden.
    pub spawn: Vec<(i32, i32, u8)>,
    pub boss: bool,
    pub rest: bool,
}

const fn r(x: i32, y: i32, w: i32, h: i32) -> Rect {
    Rect { x, y, w, h }
}

type Spot = (i32, i32);
struct Plan(&'static str, &'static [Rect], &'static [Spot]);

// Enemies can enter either side of the silhouette, never inside cover.
// Entrance, gate and both wing lanes remain clear in every template.
const PLANS: [Plan; 18] = [
    Plan(
        "ВХОДНОЙ СВОД",
        &[r(89, 107, 39, 20), r(256, 107, 39, 20)],
        &[(192, 100), (66, 131), (318, 131), (180, 145)],
    ),
    Plan(
        "МЕДНЫЕ ВОРОТА",
        &[r(105, 92, 40, 39), r(239, 92, 40, 39)],
        &[(192, 83), (68, 128), (316, 128), (192, 143)],
    ),
    Plan(
        "ПРОТИВОТОК",
        &[r(96, 123, 80, 16), r(218, 91, 77, 18)],
        &[(128, 93), (254, 133), (72, 152), (320, 86), (197, 98)],
    ),
    Plan(
        "ОПОРА ПОДЪЁМНИКА",
        &[r(160, 105, 66, 37)],
        &[(101, 118), (278, 118), (192, 83), (269, 88), (115, 150)],
    ),
    Plan(
        "ХОЛОДНЫЙ ГОРН",
        &[r(110, 93, 24, 51), r(251, 93, 24, 51), r(168, 111, 48, 16)],
        &[(193, 84), (75, 120), (308, 120), (155, 146), (230, 147)],
    ),
    Plan(
        "ЗУБЧАТЫЙ ЛАЗ",
        &[r(84, 99, 45, 17), r(158, 133, 34, 17), r(249, 95, 48, 20)],
        &[(183, 91), (66, 139), (316, 130), (214, 149), (150, 115)],
    ),
    Plan(
        "ЛАСТОЧКИН ХВОСТ",
        &[r(78, 91, 82, 16), r(224, 138, 82, 16)],
        &[(121, 127), (263, 103), (188, 92), (65, 143), (322, 158)],
    ),
    Plan(
        "ЖЕЛОБ",
        &[r(138, 90, 16, 62), r(230, 90, 16, 62)],
        &[(190, 96), (94, 103), (285, 103), (72, 142), (309, 142)],
    ),
    Plan(
        "РЕШЁТКА",
        &[
            r(107, 90, 20, 20),
            r(234, 93, 21, 21),
            r(128, 137, 20, 20),
            r(252, 138, 20, 20),
        ],
        &[(188, 89), (91, 129), (287, 123), (198, 139), (315, 148)],
    ),
    Plan(
        "СЛЕПОЙ УСТУП",
        &[r(83, 91, 76, 19), r(83, 110, 21, 39), r(244, 117, 58, 18)],
        &[(174, 89), (126, 128), (288, 92), (219, 143), (321, 153)],
    ),
    Plan(
        "СОЛЯНЫЕ БАШНИ",
        &[r(111, 89, 18, 60), r(255, 92, 18, 60), r(168, 130, 48, 15)],
        &[(191, 89), (140, 111), (242, 111), (71, 142), (306, 147)],
    ),
    Plan(
        "НАСОСНАЯ",
        &[r(121, 108, 36, 24), r(227, 108, 36, 24), r(173, 93, 38, 17)],
        &[(191, 125), (85, 109), (300, 112), (162, 151), (225, 148)],
    ),
    Plan(
        "МАЛЫЕ ЗАТВОРЫ",
        &[r(76, 104, 57, 14), r(155, 104, 62, 14), r(240, 104, 63, 14)],
        &[(189, 84), (85, 141), (299, 142), (142, 136), (225, 138)],
    ),
    Plan(
        "ЧЁРНЫЙ КАНАЛ",
        &[r(102, 90, 26, 42), r(255, 112, 26, 43), r(153, 113, 69, 19)],
        &[(176, 90), (188, 150), (240, 103), (83, 148), (306, 141)],
    ),
    Plan(
        "РАЗБИТАЯ ЧАША",
        &[r(107, 94, 19, 51), r(258, 94, 20, 51), r(147, 84, 88, 14)],
        &[(192, 125), (84, 109), (302, 110), (149, 143), (231, 143)],
    ),
    Plan(
        "КРИВЫЕ КОЛОННЫ",
        &[r(91, 92, 26, 25), r(175, 111, 27, 24), r(259, 133, 27, 24)],
        &[(140, 94), (220, 96), (314, 106), (144, 143), (226, 151)],
    ),
    Plan(
        "ВЕСЫ",
        &[r(102, 131, 56, 22), r(229, 82, 56, 22), r(168, 107, 48, 22)],
        &[(146, 97), (237, 133), (73, 113), (313, 122), (193, 150)],
    ),
    Plan(
        "КОСТЯНОЙ ЧЕРТЁЖ",
        &[
            r(102, 93, 47, 17),
            r(235, 93, 47, 17),
            r(181, 111, 22, 43),
            r(266, 136, 35, 18),
        ],
        &[(191, 83), (145, 127), (234, 127), (83, 148), (316, 149)],
    ),
];

// Each row corresponds to a stratum; camps at 5 and guardians at 11 are fixed.
const SEQUENCE: [[usize; ZONE_LEN]; 4] = [
    [0, 1, 2, 3, 5, 0, 4, 6, 8, 7, 9, 0],
    [6, 9, 10, 11, 12, 0, 4, 5, 14, 8, 13, 0],
    [12, 15, 11, 3, 14, 0, 16, 9, 10, 17, 7, 0],
    [17, 11, 15, 13, 16, 0, 8, 4, 14, 2, 12, 0],
];

const CAMP: [&str; 4] = [
    "МЕДНАЯ ЖАРОВНЯ",
    "ТИХАЯ ПЕЧЬ",
    "СОЛЯНОЙ ОГОНЬ",
    "ПОСЛЕДНИЙ ОГОНЬ",
];
const BOSS: [&str; 4] = [
    "МЕДНЫЙ СМОТРИТЕЛЬ",
    "ЗОЛЬНЫЙ СМОТРИТЕЛЬ",
    "СОЛЯНОЙ СМОТРИТЕЛЬ",
    "ХОЗЯИН СЕРДЦА",
];

pub fn room(ix: usize, route: u8) -> Layout {
    let ix = ix.min(ROOM_COUNT - 1);
    let zone = ix / ZONE_LEN;
    let slot = ix % ZONE_LEN;
    if slot == 5 {
        return Layout {
            zone,
            title: CAMP[zone],
            cover: vec![r(101, 99, 28, 19), r(255, 99, 28, 19)],
            spawn: vec![],
            boss: false,
            rest: true,
        };
    }
    if slot == ZONE_LEN - 1 {
        let cover = match zone {
            0 => vec![r(104, 112, 34, 26), r(246, 112, 34, 26)],
            1 => vec![r(105, 91, 22, 55), r(257, 91, 22, 55)],
            2 => vec![r(117, 88, 38, 20), r(229, 142, 38, 20)],
            _ => vec![
                r(107, 106, 28, 34),
                r(249, 106, 28, 34),
                r(172, 129, 40, 16),
            ],
        };
        return Layout {
            zone,
            title: BOSS[zone],
            cover,
            spawn: vec![(192, 91, 4)],
            boss: true,
            rest: false,
        };
    }

    let route = route.min(2);
    // The first room teaches an uncomplicated opening. Later gunner/lunger/
    // ward groups mix, but early density and the fast pursuit stay readable.
    let index = SEQUENCE[zone][slot];
    let Plan(title, cover, spots) = PLANS[index];
    let mirror = route == 2 || (zone >= 2 && slot % 3 == 2);
    let mut cover: Vec<_> = cover
        .iter()
        .copied()
        .map(|rect| if mirror { rect.mirror() } else { rect })
        .collect();
    if route == 2 {
        // Cache sentries force the player off the middle firing lane but leave
        // open chase lanes on both sides. Small wing crates don't seal cover.
        if slot % 2 == 0 {
            cover.push(r(44, 104, 16, 13));
        } else {
            cover.push(r(324, 104, 16, 13));
        }
    }

    let formation: &[u8] = match (zone, slot) {
        (0, 0) => &[0, 0],
        (0, 1) => &[1, 0],
        (0, 2) => &[2, 0],
        (0, 3 | 4) => &[0, 1, 2],
        (0, 6 | 7) => &[3, 0, 1],
        (0, _) => &[2, 0, 1],
        (1, 0 | 1 | 2) => &[1, 2, 0],
        (1, 3 | 4) => &[3, 1, 2],
        (1, _) => &[2, 3, 0, 1],
        (2, 0..=4) => &[3, 1, 2, 0],
        (2, _) => &[2, 1, 3, 0],
        (3, 0..=4) => &[3, 2, 1, 0],
        _ => &[2, 3, 1, 2, 0],
    };
    let mut spawn: Vec<_> = spots
        .iter()
        .zip(formation)
        .map(|(&(x, y), &kind)| (if mirror { 384 - x } else { x }, y, kind))
        .collect();
    if route == 1 || route == 2 {
        // A separate wing entry is useful even in dense formations. Unlike a
        // damage multiplier it changes positioning and target priorities.
        let candidate = if slot % 2 == 0 { (47, 77) } else { (337, 77) };
        let kind = if route == 2 {
            1
        } else if zone >= 1 {
            3
        } else {
            2
        };
        spawn.push((candidate.0, candidate.1, kind));
    }
    Layout {
        zone,
        title,
        cover,
        spawn,
        boss: false,
        rest: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeSet, VecDeque};

    fn walkable(x: i32, y: i32, cover: &[Rect]) -> bool {
        (24..=360).contains(&x)
            && (65..=195).contains(&y)
            && cover
                .iter()
                .all(|r| x < r.x - 8 || x > r.x + r.w + 8 || y < r.y - 8 || y > r.y + r.h + 8)
    }

    #[test]
    fn all_variants_have_door_and_combat_lanes_with_eight_pixel_clearance() {
        for ix in 0..ROOM_COUNT {
            for route in 0..3 {
                let l = room(ix, route);
                let mut seen = vec![false; 384 * 216];
                let idx = |x: i32, y: i32| (y * 384 + x) as usize;
                let mut q = VecDeque::from([ENTRY]);
                seen[idx(ENTRY.0, ENTRY.1)] = true;
                while let Some((x, y)) = q.pop_front() {
                    for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                        if walkable(nx, ny, &l.cover) && !seen[idx(nx, ny)] {
                            seen[idx(nx, ny)] = true;
                            q.push_back((nx, ny));
                        }
                    }
                }
                assert!(
                    seen[idx(EXIT.0, EXIT.1)],
                    "blocked exit room {ix} route {route}"
                );
                for (x, y, _) in l.spawn {
                    assert!(
                        seen[idx(x, y)],
                        "blocked spawn ({x},{y}) room {ix} route {route}"
                    );
                }
                assert!(
                    l.cover
                        .iter()
                        .all(|r| r.x >= 40 && r.y >= 75 && r.x + r.w <= 344 && r.y + r.h <= 163)
                );
            }
        }
    }

    #[test]
    fn tactics_change_across_authored_plans_strata_and_routes() {
        let mut names = BTreeSet::new();
        for ix in 0..ROOM_COUNT {
            let main = room(ix, 0);
            let danger = room(ix, 1);
            let cache = room(ix, 2);
            assert_eq!(main.zone, ix / ZONE_LEN);
            if main.boss || main.rest {
                assert_eq!(main.cover, cache.cover);
                assert_eq!(main.spawn, danger.spawn);
                assert_eq!(main.boss, ix % ZONE_LEN == ZONE_LEN - 1);
                assert_eq!(main.rest, ix % ZONE_LEN == 5);
            } else {
                names.insert(main.title);
                assert_eq!(danger.spawn.len(), main.spawn.len() + 1);
                assert_eq!(cache.spawn.len(), main.spawn.len() + 1);
                assert_ne!(cache.cover, main.cover);
            }
        }
        assert_eq!(names.len(), PLANS.len());
        assert_eq!(room(0, 0).spawn.len(), 2);
    }
}
