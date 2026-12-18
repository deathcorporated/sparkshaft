// SPDX-License-Identifier: GPL-3.0-only
//! Deterministic, shootable fixtures for the arena combat sandbox.
use super::*;
use crate::delve_layout::{ENTRY, EXIT};

pub const BARREL: u8 = 0;
pub const VALVE: u8 = 1;
pub const VENT: u8 = 2;
pub const VENT_ACTIVE: u16 = 108;
pub const VENT_HALF: f32 = 27.;
const VENT_WARNING: u16 = 30;
const BARREL_RADIUS: f32 = 44.;
const VALVE_RADIUS: f32 = 54.;
const HIT_RADIUS: f32 = 7.;
const BARREL_FUSE: u16 = 24;
const VALVE_FUSE: u16 = 10;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prop {
    pub x: f32,
    pub y: f32,
    pub kind: u8,
    /// Zero while dormant; positive during the warning before release.
    pub fuse: u16,
    pub spent: bool,
}

pub(super) fn placement(layout: &Layout, depth: usize) -> Vec<Prop> {
    if depth == 0 || layout.rest {
        return Vec::new();
    }
    let seed = depth
        .wrapping_mul(17)
        .wrapping_add(layout.zone.wrapping_mul(5));
    let kinds: &[u8] = if layout.boss {
        &[VALVE]
    } else if depth > 12 && depth % 3 == 0 {
        &[BARREL, VALVE, BARREL]
    } else if depth % 2 == 0 {
        &[BARREL, VALVE]
    } else {
        &[BARREL, BARREL]
    };
    let mut kinds = kinds.to_vec();
    if !layout.boss && depth >= 4 && depth % 4 == 0 {
        kinds.push(VENT);
    }
    let mut props: Vec<Prop> = Vec::with_capacity(kinds.len());
    for (n, &kind) in kinds.iter().enumerate() {
        // A 12x5 lattice with a step coprime to 60 covers every node if
        // earlier candidates are obstructed. A later prop is always optional.
        for i in 0..60 {
            let at = (seed.wrapping_add(n * 23).wrapping_add(i * 19)) % 60;
            let x = 43. + (at % 12) as f32 * 27.;
            let y = 81. + (at / 12) as f32 * 23.;
            if (kind == VENT
                && (!(82. ..=168.).contains(&y)
                    || !line_clear(&layout.cover, (x, y - VENT_HALF), (x, y + VENT_HALF))))
                || blocked(&layout.cover, x, y, 13.)
                || [ENTRY, EXIT]
                    .iter()
                    .any(|&(ex, ey)| dist2(x - ex as f32, y - ey as f32) < 52. * 52.)
                || layout
                    .spawn
                    .iter()
                    .any(|&(ex, ey, _)| dist2(x - ex as f32, y - ey as f32) < 24. * 24.)
                || props.iter().any(|p| dist2(x - p.x, y - p.y) < 36. * 36.)
            {
                continue;
            }
            props.push(Prop {
                x,
                y,
                kind,
                fuse: 0,
                spent: false,
            });
            break;
        }
    }
    props
}

impl Run {
    pub fn nearest_vent(&self) -> Option<usize> {
        self.props
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                p.kind == VENT
                    && !p.spent
                    && dist2(p.x - self.px, p.y - self.py) <= 24. * 24.
                    && line_clear(&self.layout.cover, (self.px, self.py), (p.x, p.y))
            })
            .min_by(|(_, a), (_, b)| {
                dist2(a.x - self.px, a.y - self.py).total_cmp(&dist2(b.x - self.px, b.y - self.py))
            })
            .map(|(n, _)| n)
    }

    pub(super) fn ignite_vent(&mut self, n: usize) -> bool {
        let Some(p) = self.props.get_mut(n) else {
            return false;
        };
        if p.kind != VENT || p.spent || p.fuse != 0 {
            return false;
        }
        p.fuse = VENT_ACTIVE + VENT_WARNING;
        true
    }

    pub(super) fn ignite_valve(&mut self, n: usize) {
        if let Some(p) = self
            .props
            .get_mut(n)
            .filter(|p| p.kind == VALVE && !p.spent && p.fuse == 0)
        {
            p.fuse = VALVE_FUSE;
        }
    }
    pub(super) fn toggle_vent(&mut self) {
        if let Some(n) = self.nearest_vent() {
            let p = &mut self.props[n];
            if p.fuse == 0 {
                p.fuse = VENT_ACTIVE + VENT_WARNING;
            } else {
                p.fuse = 0;
                p.spent = true;
            }
        }
    }

    fn blocks_hostile(&self, p: &Shot, nx: f32, ny: f32) -> bool {
        p.hostile
            && self.props.iter().enumerate().any(|(i, v)| {
                if v.kind != VENT || v.spent || !(1..=VENT_ACTIVE).contains(&v.fuse) {
                    return false;
                }
                let n = self.workshop_f_vent_normal(i);
                let a = (p.x - v.x) * n.0 + (p.y - v.y) * n.1;
                let b = (nx - v.x) * n.0 + (ny - v.y) * n.1;
                if (a - b).abs() <= f32::EPSILON {
                    return false;
                }
                let t = a / (a - b);
                let x = p.x + (nx - p.x) * t - v.x;
                let y = p.y + (ny - p.y) * t - v.y;
                (0. ..=1.).contains(&t) && (x * n.1 - y * n.0).abs() <= VENT_HALF
            })
    }

    /// Returns true only for the player projectile that lights a fixture.
    /// Already-lit fixtures do not absorb any further shots.
    pub(super) fn hit_prop(&mut self, p: &Shot, nx: f32, ny: f32) -> bool {
        if p.hostile {
            return self.blocks_hostile(p, nx, ny);
        }
        let safety = self.guardrail_safety(p);
        let dx = nx - p.x;
        let dy = ny - p.y;
        let length2 = dist2(dx, dy);
        let hit = self
            .props
            .iter_mut()
            .filter(|prop| prop.kind != VENT && !prop.spent && prop.fuse == 0
                && (!p.apprentice_high() || prop.kind != BARREL))
            .filter_map(|prop| {
                let t = if length2 > f32::EPSILON {
                    (((prop.x - p.x) * dx + (prop.y - p.y) * dy) / length2).clamp(0., 1.)
                } else {
                    0.
                };
                (dist2(prop.x - (p.x + t * dx), prop.y - (p.y + t * dy)) <= HIT_RADIUS * HIT_RADIUS
                    && line_clear(&self.layout.cover, (p.x, p.y), (prop.x, prop.y)))
                .then_some((t, prop))
            })
            .min_by(|(a, _), (b, _)| a.total_cmp(b));
        if let Some((_, prop)) = hit {
            if safety && prop.kind == BARREL {
                let (x,y)=(prop.x,prop.y);
                self.effect(x,y,8.,10,5);
                return true;
            }
            prop.fuse = if prop.kind == BARREL {
                BARREL_FUSE
            } else {
                VALVE_FUSE
            };
            true
        } else {
            false
        }
    }

    pub(super) fn ignite_prop_from_tool(&mut self, index: usize) -> bool {
        let Some(prop) = self.props.get_mut(index) else {
            return false;
        };
        if prop.spent || prop.fuse != 0 {
            return false;
        }
        let fuse = match prop.kind {
            BARREL => BARREL_FUSE,
            VALVE => VALVE_FUSE,
            _ => return false,
        };
        prop.fuse = fuse;
        true
    }

    pub(super) fn props_tick(&mut self) {
        let mut releases = Vec::new();
        let brake = self.workshop_h_brake();
        for (index, prop) in self.props.iter_mut().enumerate() {
            if brake == Some(index) {
                continue;
            }
            if prop.fuse > 0 && !prop.spent {
                prop.fuse -= 1;
                if prop.fuse == 0 {
                    prop.spent = true;
                    if prop.kind != VENT {
                        releases.push((index, *prop));
                    }
                }
            }
        }
        for (index, prop) in releases {
            let at = (prop.x, prop.y);
            let shield = self.workshop_f_release(index, &prop);
            let exposed = |target| !super::masterwork_f::in_sleeve(at, target, shield);
            self.wave_h_release_fixture(at, prop.kind);
            self.wave_n_valve_release(at, prop.kind);
            let blast = prop.kind == BARREL;
            let cone = if blast {
                self.wave_i_cone_release(at)
            } else {
                None
            };
            let radius = if blast { BARREL_RADIUS } else { VALVE_RADIUS };
            self.effect(
                at.0,
                at.1,
                if cone.is_some() { 10. } else { radius },
                24,
                if blast { 8 } else { 9 },
            );
            for n in 0..self.enemies.len() {
                let enemy = &self.enemies[n];
                if enemy.hp <= 0
                    || !exposed((enemy.x, enemy.y))
                    || !in_effect(&self.layout.cover, at, (enemy.x, enemy.y), radius)
                    || !ranged_wave_i::cone_contains(&self.layout.cover, cone, (enemy.x, enemy.y))
                {
                    continue;
                }
                if blast {
                    // Good against clusters without obsoleting a boss pattern.
                    let dmg = if guardian(enemy.kind) { 3 } else { 6 };
                    self.damage(n, dmg);
                } else if !guardian(enemy.kind) {
                    let e = &mut self.enemies[n];
                    e.windup = 0;
                    e.lunge = 0;
                    e.recovery = e.recovery.max(36);
                }
            }
            if blast {
                if exposed((self.px, self.py))
                    && in_effect(&self.layout.cover, at, (self.px, self.py), radius)
                    && ranged_wave_i::cone_contains(&self.layout.cover, cone, (self.px, self.py))
                {
                    self.hurt();
                }
                // A visible delayed chain, rather than a silent instant blast.
                for barrel in &mut self.props {
                    if barrel.kind == BARREL
                        && !barrel.spent
                        && exposed((barrel.x, barrel.y))
                        && in_effect(&self.layout.cover, at, (barrel.x, barrel.y), radius)
                        && ranged_wave_i::cone_contains(
                            &self.layout.cover,
                            cone,
                            (barrel.x, barrel.y),
                        )
                    {
                        barrel.fuse = if barrel.fuse == 0 {
                            14
                        } else {
                            barrel.fuse.min(14)
                        };
                    }
                }
            } else {
                self.shots.retain(|p| {
                    !p.hostile || !in_effect(&self.layout.cover, at, (p.x, p.y), radius)
                });
            }
        }
    }
}

fn in_effect(cover: &[Rect], origin: (f32, f32), target: (f32, f32), radius: f32) -> bool {
    dist2(origin.0 - target.0, origin.1 - target.1) <= radius * radius
        && line_clear(cover, origin, target)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shot(x: f32, y: f32, hostile: bool) -> Shot {
        Shot {
            x,
            y,
            vx: 1.,
            vy: 0.,
            hostile,
            bounced: false,
            ghost: false,
            age: 30,
            bounce: 0,
            pierce: 0,
            damage: 1,
            hit_mask: 0,
            subshot: false,
            charge: false,
            frame: 0,
            motion: Motion::Normal,
            stats: None,
            origin: (x, y),
            speed: 1.,
            elapsed: 0,
            heading: (1., 0.),
            pair: None,
            wave_b_slot: None,
            tech_brake_slowed: false,
            master_e: Default::default(),
            storm: Default::default(),
            rescue_hook: false,
            donor_impression: None,
            apprentice_pair: None,
            tread: Default::default(),
            primary_trigger_owner: None,
        }
    }

    #[test]
    fn fast_player_shot_ignites_nearest_fixture_and_barrel_can_hurt() {
        let mut run = Run::new();
        run.layout.cover.clear();
        // Deliberately store the later target first.
        run.props = vec![
            Prop {
                x: 138.,
                y: 120.,
                kind: BARREL,
                fuse: 0,
                spent: false,
            },
            Prop {
                x: 100.,
                y: 120.,
                kind: BARREL,
                fuse: 0,
                spent: false,
            },
        ];
        run.px = 106.;
        run.py = 130.;
        assert!(!run.hit_prop(&shot(78., 120., true), 151., 120.));
        assert!(run.hit_prop(&shot(78., 120., false), 151., 120.));
        assert_eq!(run.props[0].fuse, 0);
        assert_eq!(run.props[1].fuse, BARREL_FUSE);
        for _ in 0..BARREL_FUSE {
            run.props_tick();
        }
        assert_eq!(run.hp, HP - 1);
        assert!(run.props[1].spent);
        assert_eq!(run.props[0].fuse, 14);
    }

    #[test]
    fn vent_is_manual_timed_hostile_only_and_can_be_stopped() {
        let mut r = Run::new();
        r.layout.cover.clear();
        r.px = 140.;
        r.py = 110.;
        r.props = vec![Prop {
            x: 150.,
            y: 110.,
            kind: VENT,
            fuse: 0,
            spent: false,
        }];
        let h = shot(100., 110., true);
        assert!(!r.hit_prop(&h, 185., 110.));
        r.toggle_vent();
        assert!(!r.hit_prop(&h, 185., 110.));
        for _ in 0..VENT_WARNING {
            r.props_tick();
        }
        assert!(r.hit_prop(&h, 185., 110.));
        assert!(!r.hit_prop(&shot(100., 70., true), 185., 70.));
        assert!(!r.hit_prop(&shot(100., 110., false), 185., 110.));
        r.toggle_vent();
        assert!(r.props[0].spent);
        assert!(!r.hit_prop(&h, 185., 110.));
    }

    #[test]
    fn placements_are_predictable_safe_and_available() {
        for depth in 0..ROOM_COUNT {
            for route in 0..=2 {
                let layout = room(depth, route);
                let a = placement(&layout, depth);
                assert_eq!(a, placement(&layout, depth));
                assert_eq!(a.is_empty(), depth == 0 || layout.rest);
                assert!(a.len() <= 4);
                for (i, prop) in a.iter().enumerate() {
                    assert!(!blocked(&layout.cover, prop.x, prop.y, 13.));
                    for (x, y) in [ENTRY, EXIT]
                        .into_iter()
                        .chain(layout.spawn.iter().map(|&(x, y, _)| (x, y)))
                    {
                        assert!(dist2(prop.x - x as f32, prop.y - y as f32) >= 24. * 24.);
                    }
                    for other in &a[..i] {
                        assert!(dist2(prop.x - other.x, prop.y - other.y) >= 36. * 36.);
                    }
                }
            }
        }
    }

    #[test]
    fn explosion_has_warning_and_respects_cover() {
        let mut run = Run::new();
        run.layout.cover = vec![Rect {
            x: 118,
            y: 80,
            w: 12,
            h: 40,
        }];
        run.px = 136.;
        run.py = 100.;
        run.props = vec![Prop {
            x: 100.,
            y: 100.,
            kind: BARREL,
            fuse: 2,
            spent: false,
        }];
        let hp = run.hp;
        run.props_tick();
        assert_eq!(run.props[0].fuse, 1);
        assert!(run.effects.is_empty());
        run.props_tick();
        assert!(run.props[0].spent);
        assert_eq!(run.hp, hp);
        assert_eq!(run.effects[0].kind, 8);
        run.props_tick();
        assert_eq!(run.effects.len(), 1);
    }

    #[test]
    fn valve_staggers_normal_enemies_but_not_hero() {
        let mut run = Run::new();
        run.layout.cover.clear();
        run.enemies = vec![Enemy {
            x: 116.,
            y: 110.,
            hp: 8,
            max_hp: 8,
            kind: 2,
            windup: 15,
            recovery: 0,
            attack_dir: (1., 0.),
            marked: 0,
            cooldown: 0,
            lunge: 3,
        }];
        run.px = 110.;
        run.py = 110.;
        run.props = vec![Prop {
            x: 100.,
            y: 110.,
            kind: VALVE,
            fuse: 1,
            spent: false,
        }];
        run.shots = vec![
            shot(114., 111., true),
            shot(114., 111., false),
            shot(190., 111., true),
        ];
        let hp = run.hp;
        run.props_tick();
        assert_eq!(run.shots.len(), 2);
        assert!(!run.shots[0].hostile);
        assert_eq!(run.shots[1].x, 190.);
        assert_eq!(run.enemies[0].windup, 0);
        assert_eq!(run.enemies[0].lunge, 0);
        assert_eq!(run.enemies[0].recovery, 36);
        assert_eq!(run.hp, hp);
        assert_eq!(run.effects[0].kind, 9);
    }
}
