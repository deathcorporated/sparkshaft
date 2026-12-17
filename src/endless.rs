// SPDX-License-Identifier: GPL-3.0-only

//! Story milestones and a deterministic, unbounded post-finale route.

use crate::{
    bestiary::{FIRST_MOB, MOBS},
    bestiary_boss::{BOSSES, arena},
    bestiary_waves::spice,
    delve_layout::{Layout, ZONE_LEN, room},
};

pub const STORY: [&str; 5] = [
    "Фонарь. Медный посёлок теряет свет, а вслед за ним забывает, кто дежурит. Фома просит проверить шахтный фонарь.",
    "Записка. В первом отсеке находишь приказ «Не гасить, пока все не вернутся». Смена так и не получила отбой.",
    "Голоса. Под землёй фонарь записывал голоса поющих шахтёров. Теперь он проигрывает их и думает, что смена ещё внизу.",
    "Решение. Посёлок посылает ответ: все давно дома. Остаётся вручную перевести старый фонарь из вахты в ночной режим.",
    "Отбой. Свет и память вернулись. Теперь шахта открывает новые отсеки по твоему сигналу: продолжать спуск можно сколько захочешь.",
];

/// Campaign chambers already cleared, not the number of the next room.
pub fn story_at(depth: usize) -> &'static str {
    STORY[(depth / ZONE_LEN).min(STORY.len() - 1)]
}

pub const BOSS_INTERVAL: usize = 6;
const REGULAR: [usize; 10] = [0, 1, 2, 3, 4, 6, 7, 8, 9, 10];

/// One-based floor. Zero is treated as the first floor. Bosses are independent
/// of the selected route. Other floors remix the existing walkable rooms and
/// change their enemy formations. Scaling comes from enemy combinations, not
/// unbounded HP or spawn counts.
pub fn floor(depth: usize, route: u8) -> Layout {
    let n = depth.max(1);
    let route = route.min(2);
    if n.is_multiple_of(BOSS_INTERVAL) {
        let index = (n / BOSS_INTERVAL - 1) % BOSSES.len();
        return arena(index).expect("each listed boss has a layout");
    }

    let stretch = (n - 1) / BOSS_INTERVAL;
    let zone = (stretch % 4 + n % 4) % 4;
    let slot = (stretch % 10 * 3 + n % 10 * 7) % REGULAR.len();
    let ix = zone * ZONE_LEN + REGULAR[slot];
    let mut result = room(ix, route);
    spice(&mut result, ix, route);

    // Advance the original wave's replacement indices on a separate period
    // from geometry and bosses. Keep the original legal spawn positions.
    let odd = (stretch % MOBS.len() * 9 + n % MOBS.len() * 3) % MOBS.len();
    for (i, (_, _, k)) in result.spawn.iter_mut().enumerate() {
        let introduce = *k >= FIRST_MOB || i == 0 || (route == 1 && i.is_multiple_of(2));
        if introduce {
            *k = FIRST_MOB + ((odd + i * 11 + usize::from(route) * 13) % MOBS.len()) as u8;
        }
    }
    result
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EndlessProfile {
    pub unlocked: bool,
    pub best: usize,
}

impl EndlessProfile {
    pub fn unlock(&mut self) -> bool {
        let was = self.unlocked;
        self.unlocked = true;
        !was
    }

    /// Records a fully cleared floor, not the floor currently in progress.
    pub fn record(&mut self, cleared: usize) -> bool {
        if !self.unlocked || cleared <= self.best {
            return false;
        }
        self.best = cleared;
        true
    }

    pub fn encode(&self) -> String {
        format!("endless-v1:{}:{}", u8::from(self.unlocked), self.best)
    }

    pub fn decode(token: &str) -> Option<Self> {
        let mut parts = token.trim().split(':');
        if parts.next()? != "endless-v1" {
            return None;
        }
        let unlocked = match parts.next()? {
            "0" => false,
            "1" => true,
            _ => return None,
        };
        let best = parts.next()?.parse().ok()?;
        if parts.next().is_some() || !unlocked && best != 0 {
            return None;
        }
        Some(Self { unlocked, best })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{bestiary::mob, bestiary_boss::FIRST_KIND};

    #[test]
    fn boss_sequence_repeats_and_large_depth_is_safe() {
        for i in 0..21 {
            for r in 0..3 {
                let b = floor((i + 1) * BOSS_INTERVAL, r);
                assert!(b.boss && !b.rest);
                assert!(
                    b.spawn
                        .iter()
                        .any(|&(_, _, k)| k == FIRST_KIND + (i % BOSSES.len()) as u8)
                );
            }
        }
        for n in usize::MAX - 6..=usize::MAX {
            let b = floor(n, 255);
            assert!(!b.rest && !b.spawn.is_empty());
            assert!(b.zone < 4);
        }
    }

    #[test]
    fn nonboss_floors_retain_safe_spots_and_use_all_new_mobs() {
        let mut seen = [false; MOBS.len()];
        for n in 1_usize..=450 {
            if n.is_multiple_of(BOSS_INTERVAL) {
                continue;
            }
            let stages = [floor(n, 0), floor(n, 1), floor(n, 2)];
            for l in stages {
                assert!(!l.rest && !l.boss && !l.spawn.is_empty());
                for (x, y, k) in l.spawn {
                    assert!((20..364).contains(&x) && (57..203).contains(&y));
                    assert!(!l.cover.iter().any(|r| (r.x..r.x + r.w).contains(&x)
                        && (r.y..r.y + r.h).contains(&y)));
                    if mob(k).is_some() {
                        seen[usize::from(k - FIRST_MOB)] = true;
                    }
                }
            }
        }
        assert!(seen.into_iter().all(|b| b));
    }

    #[test]
    fn profile_cannot_record_before_unlock_or_lose_its_best() {
        let mut p = EndlessProfile::default();
        assert!(!p.record(9));
        assert!(p.unlock());
        assert!(!p.unlock());
        assert!(p.record(12));
        assert!(!p.record(12) && !p.record(11));
        assert_eq!(EndlessProfile::decode(&p.encode()), Some(p));
        assert!(EndlessProfile::decode("endless-v1:0:1").is_none());
        assert!(EndlessProfile::decode("endless-v1:1:2:extra").is_none());
        assert_eq!(story_at(0), STORY[0]);
        assert_eq!(story_at(48), STORY[4]);
    }
}
