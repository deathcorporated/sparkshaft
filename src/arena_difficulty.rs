// SPDX-License-Identifier: GPL-3.0-only

use super::*;

pub const RUBBLE: u8 = 0;
pub const STEAM: u8 = 1;
pub const ELECTRIC: u8 = 2;
pub const PULL: u8 = 3;

const ENEMY_HP: [i32; 9] = [100, 125, 150, 165, 180, 195, 205, 215, 225];
const EXTRA_FOES: [usize; 9] = [0, 1, 2, 2, 2, 3, 3, 3, 3];
const HIT: [u8; 9] = [1, 2, 3, 3, 3, 3, 3, 3, 3];

fn tier(level: u8) -> usize {
    (level.clamp(1, 9) - 1) as usize
}

/// Existing authored encounters never lose a spawn; escorts are selected from open floor only.
pub fn scale_layout(layout: &mut Layout, level: u8, depth: usize) {
    if layout.rest || layout.spawn.is_empty() {
        return;
    }
    const SLOTS: [(i32, i32); 20] = [
        (72, 81),
        (312, 81),
        (53, 117),
        (331, 117),
        (80, 153),
        (304, 153),
        (120, 83),
        (264, 83),
        (146, 104),
        (238, 104),
        (142, 152),
        (242, 152),
        (42, 87),
        (342, 87),
        (42, 158),
        (342, 158),
        (191, 119),
        (191, 86),
        (96, 142),
        (288, 142),
    ];
    let entry = crate::delve_layout::ENTRY;
    let exit = crate::delve_layout::EXIT;
    let sq = |ax: i32, ay: i32, bx: i32, by: i32| (ax - bx).pow(2) + (ay - by).pow(2);
    let mut budget = EXTRA_FOES[tier(level)].min(if layout.boss { 2 } else { 3 });
    for i in 0..SLOTS.len() {
        if budget == 0 || layout.spawn.len() >= 16 {
            break;
        }
        let (x, y) = SLOTS[(i + depth % SLOTS.len() * 7) % SLOTS.len()];
        if blocked(&layout.cover, x as f32, y as f32, 9.)
            || sq(x, y, entry.0, entry.1) < 52 * 52
            || sq(x, y, exit.0, exit.1) < 22 * 22
            || layout
                .spawn
                .iter()
                .any(|&(ex, ey, _)| sq(x, y, ex, ey) < 24 * 24)
        {
            continue;
        }
        // Match the mine's roster, but never clone a guardian.
        let mut kinds = layout
            .spawn
            .iter()
            .map(|&(_, _, k)| k)
            .filter(|&k| !guardian(k));
        let kind = kinds.nth(i % 3).unwrap_or(if layout.boss { 1 } else { 0 });
        layout.spawn.push((x, y, kind));
        budget -= 1;
    }
}

pub fn scale_hp(base: i16, level: u8, depth: usize) -> i16 {
    if base <= 0 {
        return base;
    }
    let pressure = depth.min(144) as i32 / 12;
    let percent = ENEMY_HP[tier(level)] + pressure * 5;
    ((i32::from(base) * percent + 99) / 100).min(i32::from(i16::MAX)) as i16
}

pub fn hit_damage(level: u8) -> u8 {
    HIT[tier(level)]
}

#[derive(Clone, Copy, Debug)]
pub struct Hazard {
    pub kind: u8,
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub warn: u16,
    pub active: u16,
}

impl Hazard {
    fn contains(self, x: f32, y: f32) -> bool {
        if self.kind == ELECTRIC {
            (x - self.x).abs() <= self.radius
        } else {
            dist2(x - self.x, y - self.y) <= self.radius * self.radius
        }
    }
}

fn cadence(level: u8, kind: u8) -> (u32, u32, f32, u16, u16) {
    match kind {
        RUBBLE => match level {
            4 => (245, 180, 17., 48, 8),
            5 => (210, 156, 20., 44, 9),
            _ => (176, 128, 22., 40, 10),
        },
        STEAM => (241, 223, 19., 43, 74),
        ELECTRIC => (292, 81, 11., 52, 50),
        _ => (318, 278, 38., 52, 81),
    }
}

impl Run {
    pub(super) fn hazards_tick(&mut self) {
        let level = self.difficulty.clamp(1, 9);
        if level < 4 || self.mode != Mode::Fight || self.layout.rest || self.enemies.is_empty() {
            self.hazards.clear();
            return;
        }

        // At most one instance per kind. Only activate a hazard following its whole warning;
        // the immediately drawn warning and its effect use exactly the same footprint.
        let mut hit = false;
        let insulation = self.counterplay_screen();
        let gap = self.workshop_i_gap();
        for hazard in &mut self.hazards {
            if hazard.warn > 0 {
                hazard.warn -= 1;
                if hazard.warn > 0 {
                    continue;
                }
            } else {
                hazard.active = hazard.active.saturating_sub(1);
            }
            if hazard.active == 0
                || !hazard.contains(self.px, self.py)
                || super::masterwork_i::is_gap(gap, *hazard, (self.px, self.py))
                || super::ranged_wave_f::blocks_hazard(insulation, *hazard, (self.px, self.py))
            {
                continue;
            }
            if hazard.kind == PULL {
                if self.dodge == 0
                    && line_clear(&self.layout.cover, (self.px, self.py), (hazard.x, hazard.y))
                {
                    // A soft push never teleports, disables movement, or beats a dodge.
                    let (dx, dy) = (hazard.x - self.px, hazard.y - self.py);
                    let strength = 0.62 / dx.hypot(dy).max(5.);
                    let push = self
                        .workshop_j
                        .gravity((self.px, self.py), (dx * strength, dy * strength));
                    move_body(
                        &self.layout.cover,
                        &mut self.px,
                        &mut self.py,
                        push.0,
                        push.1,
                        PLAYER_R,
                    );
                }
            } else {
                hit = true;
            }
        }
        if hit {
            self.hurt();
        }
        self.hazards.retain(|h| h.warn > 0 || h.active > 0);

        for (kind, min) in [(RUBBLE, 4), (STEAM, 7), (ELECTRIC, 8), (PULL, 9)] {
            if level < min || self.hazards.iter().any(|h| h.kind == kind) {
                continue;
            }
            let (period, phase, radius, warn, active) = cadence(level, kind);
            if self.tick % period != phase {
                continue;
            }
            let epoch = (self.tick / period).wrapping_add(self.room as u32);
            let dir = if epoch % 2 == 0 { 1. } else { -1. };
            let (mut x, mut y) = match kind {
                RUBBLE => (self.px, self.py),
                STEAM => (self.px + dir * 22., self.py - 13.),
                ELECTRIC => (self.px, 130.),
                _ => (self.px + dir * 16., self.py - 20.),
            };
            x = x.clamp(X.0 + radius + 1., X.1 - radius - 1.);
            y = y.clamp(Y.0 + radius + 1., Y.1 - radius - 1.);
            if kind != ELECTRIC && blocked(&self.layout.cover, x, y, 4.) {
                // Pick the first small offset on open floor; never put the vent/core inside a wall.
                let Some((nx, ny)) = [
                    (13., 0.),
                    (-13., 0.),
                    (0., 13.),
                    (0., -13.),
                    (24., 0.),
                    (-24., 0.),
                ]
                .into_iter()
                .map(|(dx, dy)| (x + dx, y + dy))
                .find(|&(tx, ty)| !blocked(&self.layout.cover, tx, ty, 4.)) else {
                    continue;
                };
                (x, y) = (nx, ny);
            }
            self.hazards.push(Hazard {
                kind,
                x,
                y,
                radius,
                warn,
                active,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawn_scaling_preserves_the_authored_room_and_avoids_cover() {
        for depth in 0..ROOM_COUNT {
            for route in 0..3 {
                let authored = room(depth, route);
                let mut initial = authored.clone();
                scale_layout(&mut initial, 1, depth);
                assert_eq!(initial.spawn, authored.spawn);
                let mut hard = initial.clone();
                scale_layout(&mut hard, 9, depth);
                assert!(hard.spawn.starts_with(&authored.spawn));
                for &(x, y, kind) in &hard.spawn[authored.spawn.len()..] {
                    assert!(!blocked(&authored.cover, x as f32, y as f32, 9.));
                    assert!(!guardian(kind));
                }
                assert!(hard.spawn.len() <= authored.spawn.len() + 3);
            }
        }
    }

    #[test]
    fn falling_rubble_respects_warning_and_dodge() {
        let mut r = Run::from_bestiary_test(room(0, 0));
        r.difficulty = 4;
        r.px = 192.;
        r.py = 180.;
        let (_, phase, _, warn, _) = cadence(4, RUBBLE);
        r.tick = phase;
        r.hazards_tick();
        assert_eq!(r.hazards.len(), 1);
        assert_eq!(r.hazards[0].warn, warn);
        let hp = r.hp;
        for _ in 1..warn {
            r.tick += 1;
            r.hazards_tick();
            assert_eq!(r.hp, hp);
        }
        r.dodge = 1;
        r.tick += 1;
        r.hazards_tick();
        assert_eq!(r.hp, hp);
        r.dodge = 0;
        r.tick += 1;
        r.hazards_tick();
        assert!(r.hp < hp);
    }

    #[test]
    fn hazards_unlock_cumulatively() {
        for level in 4..=9 {
            for (kind, min) in [(RUBBLE, 4), (STEAM, 7), (ELECTRIC, 8), (PULL, 9)] {
                let mut r = Run::from_bestiary_test(room(0, 0));
                r.difficulty = level;
                let (_, phase, _, _, _) = cadence(level, kind);
                r.tick = phase;
                r.hazards_tick();
                assert_eq!(r.hazards.iter().any(|h| h.kind == kind), level >= min);
            }
        }
    }

    #[test]
    fn controlled_difficulty_and_telegraphed_hazard_bounds() {
        assert_eq!(scale_hp(12, 1, 0), 12);
        assert!(scale_hp(12, 3, 0) > scale_hp(12, 2, 0));
        assert!(scale_hp(12, 1, 120) > scale_hp(12, 1, 0));
        assert_eq!(scale_hp(i16::MAX, 255, usize::MAX), i16::MAX);
        assert_eq!(hit_damage(0), 1);
        assert_eq!(hit_damage(255), 3);
        for (kind, level) in [(RUBBLE, 4), (STEAM, 7), (ELECTRIC, 8), (PULL, 9)] {
            let (period, _, _, warn, active) = cadence(level, kind);
            assert!(warn >= 30 && u32::from(warn + active) < period);
        }
    }
}
