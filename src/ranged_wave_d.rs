// SPDX-License-Identifier: GPL-3.0-only
//! Optical timing, moving targets and fixture interactions. Implemented only
//! for new experimental models; ordinary projectiles retain their collisions.

use super::arena_props::{BARREL, VALVE};
use super::{
    Motion, QueuedRay, Run, Shot, blocked, dist2, guardian, hit_bit, inside_cover, line_clear,
    rotate, unit,
};
pub const FIRST: usize = 54;
pub const LAST: usize = 61;
const BRACE: usize = 59;
type Pos = (f32, f32);
type Positions = [Pos; 64];

pub(super) fn controlled(m: Motion) -> bool {
    matches!(
        m,
        Motion::Exposure
            | Motion::Trolley
            | Motion::Shadow
            | Motion::Beacon
            | Motion::Leash
            | Motion::Braced
            | Motion::Crosswind
            | Motion::Wye
    )
}

#[derive(Clone, Copy, Debug)]
pub struct Leash {
    pub target: usize,
    pub start: Pos,
    pub ttl: u16,
    damage: i16,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum PropHit {
    None,
    Absorb,
    Reroute,
}
#[derive(Default)]
pub(super) struct Kit {
    photo_live: bool,
    moving: u64,
    leash: Option<Leash>,
    delayed: [Option<Pos>; 4],
}

fn segment_gap(a: Pos, b: Pos, target: Pos) -> (f32, f32) {
    let d = (b.0 - a.0, b.1 - a.1);
    let length = dist2(d.0, d.1);
    let t = if length > 0.001 {
        ((target.0 - a.0) * d.0 + (target.1 - a.1) * d.1) / length
    } else {
        0.
    };
    let t = t.clamp(0., 1.);
    (dist2(a.0 + t * d.0 - target.0, a.1 + t * d.1 - target.1), t)
}

impl Run {
    pub fn optical_leash(&self) -> Option<Leash> {
        self.ranged_d.leash
    }
    pub fn optical_delayed(&self) -> impl Iterator<Item = Pos> + use<> {
        self.ranged_d.delayed.into_iter().flatten()
    }
    pub fn optical_shadow_held(&self, p: &Shot) -> bool {
        self.wave_d_shadow_waits(p, (p.x + p.vx, p.y + p.vy))
    }
    pub fn optical_leash_line(&self) -> Option<(Pos, Pos)> {
        let latch = self.ranged_d.leash?;
        let e = self.enemies.get(latch.target)?;
        let at = (e.x, e.y);
        (e.hp > 0
            && line_clear(&self.layout.cover, latch.start, at)
            && line_clear(&self.layout.cover, (self.px, self.py), at))
        .then_some((latch.start, at))
    }
    pub fn optical_braced(&self) -> bool {
        inside_cover(&self.layout.cover, self.px, self.py, 13.)
    }
    pub(super) fn wave_d_tick(&mut self) {
        if self.ranged_d.photo_live {
            self.ranged_d.photo_live = self
                .shots
                .iter()
                .any(|p| !p.hostile && p.motion == Motion::Exposure);
        }
        for (k, entry) in self.ranged_d.delayed.iter_mut().enumerate() {
            if let Some(at) = *entry
                && !self
                    .hazards
                    .iter()
                    .any(|h| usize::from(h.kind) == k && h.warn > 0 && (h.x, h.y) == at)
            {
                *entry = None;
            }
        }
    }
    pub(super) fn wave_d_emitted(&mut self, m: Motion) {
        if m == Motion::Exposure {
            self.ranged_d.photo_live = true;
        }
    }
    pub(super) fn wave_d_before_motion(&self) -> Option<Positions> {
        self.ranged_d
            .photo_live
            .then(|| std::array::from_fn(|i| self.enemies.get(i).map_or((0., 0.), |e| (e.x, e.y))))
    }
    pub(super) fn wave_d_after_motion(&mut self, before: Option<Positions>) {
        self.ranged_d.moving = 0;
        if let Some(pos) = before {
            for (i, e) in self.enemies.iter().take(pos.len()).enumerate() {
                if dist2(e.x - pos[i].0, e.y - pos[i].1) > 0.35 * 0.35 {
                    self.ranged_d.moving |= hit_bit(i);
                }
            }
        }
        let Some(mut leash) = self.ranged_d.leash.take() else {
            return;
        };
        let Some(e) = self.enemies.get(leash.target) else {
            return;
        };
        let at = (e.x, e.y);
        if e.hp <= 0 || guardian(e.kind) {
            return;
        }
        leash.ttl = leash.ttl.saturating_sub(1);
        if leash.ttl == 0 {
            return;
        }
        if dist2(at.0 - leash.start.0, at.1 - leash.start.1) >= 12. * 12.
            && line_clear(&self.layout.cover, leash.start, at)
            && line_clear(&self.layout.cover, (self.px, self.py), at)
        {
            self.damage_raw(leash.target, leash.damage);
            self.effect(at.0, at.1, 8., 12, 2);
        } else {
            self.ranged_d.leash = Some(leash);
        }
    }
    pub(super) fn wave_d_can_fire(&self, gun: usize) -> bool {
        gun != BRACE || self.optical_braced()
    }
    pub(super) fn wave_d_resolve_ray(&self, ray: &mut QueuedRay) -> bool {
        if ray.echo && controlled(ray.motion) {
            ray.motion = Motion::Normal;
            return true;
        }
        if ray.motion != Motion::Braced {
            return true;
        }
        if !self.optical_braced() {
            return false;
        }
        let side = if ray.subshot { 7. } else { -7. };
        let at = (
            ray.origin.0 - ray.dir.1 * side,
            ray.origin.1 + ray.dir.0 * side,
        );
        if blocked(&self.layout.cover, at.0, at.1, 1.)
            || !line_clear(&self.layout.cover, ray.origin, at)
        {
            return false;
        }
        ray.origin = at;
        true
    }
    pub(super) fn wave_d_shadow_waits(&self, p: &Shot, next: Pos) -> bool {
        if p.hostile || p.motion != Motion::Shadow {
            return false;
        }
        let viewer = (self.px, self.py);
        !line_clear(&self.layout.cover, viewer, (p.x, p.y))
            || !line_clear(&self.layout.cover, viewer, next)
    }
    pub(super) fn wave_d_warning(&mut self, p: &Shot, next: Pos) -> bool {
        if p.hostile || p.motion != Motion::Beacon {
            return false;
        }
        let from = (p.x, p.y);
        let Some((_, hazard)) = self
            .hazards
            .iter_mut()
            .filter_map(|h| {
                let k = usize::from(h.kind);
                let at = (h.x, h.y);
                let (gap, time) = segment_gap(from, next, at);
                (h.warn > 0
                    && self.ranged_d.delayed.get(k).is_some_and(|v| v.is_none())
                    && gap <= 10. * 10.
                    && line_clear(&self.layout.cover, from, at))
                .then_some((time, h))
            })
            .min_by(|(a, _), (b, _)| a.total_cmp(b))
        else {
            return false;
        };
        hazard.warn = hazard.warn.saturating_add(28);
        let at = (hazard.x, hazard.y);
        self.ranged_d.delayed[usize::from(hazard.kind)] = Some(at);
        self.effect(at.0, at.1, 12., 13, 2);
        true
    }
    pub(super) fn wave_d_body_hit(&mut self, p: &Shot, n: usize) -> bool {
        if p.hostile {
            return false;
        }
        if p.motion == Motion::Exposure {
            return self.ranged_d.moving & hit_bit(n) == 0;
        }
        if p.motion != Motion::Leash {
            return false;
        }
        let e = &self.enemies[n];
        let at = (e.x, e.y);
        if !guardian(e.kind) && line_clear(&self.layout.cover, (self.px, self.py), at) {
            self.ranged_d.leash = Some(Leash {
                target: n,
                start: at,
                ttl: 42,
                damage: p.damage,
            });
            self.effect(at.0, at.1, 8., 11, 2);
            true
        } else {
            // Retain ordinary single-hit behavior against bosses; no latch.
            false
        }
    }
    pub(super) fn wave_d_crosswind(&mut self, shots: &mut [Shot]) {
        for i in 0..shots.len() {
            let p = &shots[i];
            if p.hostile || p.motion != Motion::Crosswind || p.age == 0 {
                continue;
            }
            let at = (p.x, p.y);
            let near = shots
                .iter()
                .filter(|b| {
                    b.hostile
                        && b.age > 0
                        && p.vx * b.vx + p.vy * b.vy < 0.
                        && dist2(b.x - p.x, b.y - p.y) <= 14. * 14.
                        && line_clear(&self.layout.cover, at, (b.x, b.y))
                })
                .min_by(|a, b| dist2(a.x - p.x, a.y - p.y).total_cmp(&dist2(b.x - p.x, b.y - p.y)));
            let Some(h) = near else {
                continue;
            };
            let rel = (h.x - p.x, h.y - p.y);
            let cross = p.heading.0 * rel.1 - p.heading.1 * rel.0;
            let dir = rotate(p.heading, if cross >= 0. { -0.63 } else { 0.63 });
            let aim = (at.0 + dir.0 * p.speed, at.1 + dir.1 * p.speed);
            if !line_clear(&self.layout.cover, at, aim) {
                continue;
            }
            let p = &mut shots[i];
            p.heading = dir;
            (p.vx, p.vy) = (dir.0 * p.speed, dir.1 * p.speed);
            p.motion = Motion::Normal;
            self.effect(at.0, at.1, 6., 10, 2);
        }
    }
    pub(super) fn wave_d_prop(&mut self, p: &mut Shot, next: Pos) -> PropHit {
        if p.hostile || !matches!(p.motion, Motion::Trolley | Motion::Wye) {
            return PropHit::None;
        }
        let from = (p.x, p.y);
        let Some((_, index)) = self
            .props
            .iter()
            .enumerate()
            .filter_map(|(i, d)| {
                let at = (d.x, d.y);
                let (gap, time) = segment_gap(from, next, at);
                (!d.spent
                    && d.fuse == 0
                    && (d.kind == BARREL || d.kind == VALVE)
                    && gap <= 7. * 7.
                    && line_clear(&self.layout.cover, from, at))
                .then_some((time, i))
            })
            .min_by(|(a, _), (b, _)| a.total_cmp(b))
        else {
            return PropHit::None;
        };
        let prop = self.props[index];
        if p.motion == Motion::Trolley && prop.kind == BARREL {
            let direction = unit(p.vx, p.vy);
            let mut pos = (prop.x, prop.y);
            for _ in 0..15 {
                let next = (pos.0 + direction.0, pos.1 + direction.1);
                if blocked(&self.layout.cover, next.0, next.1, 8.)
                    || self.props.iter().enumerate().any(|(i, other)| {
                        i != index
                            && !other.spent
                            && dist2(other.x - next.0, other.y - next.1) < 16. * 16.
                    })
                    || self.enemies.iter().any(|e| {
                        e.hp > 0 && dist2(e.x - next.0, e.y - next.1) < (e.radius() + 8.).powi(2)
                    })
                    || dist2(self.px - next.0, self.py - next.1) < (super::PLAYER_R + 8.).powi(2)
                {
                    break;
                }
                pos = next;
            }
            (self.props[index].x, self.props[index].y) = pos;
            if pos != (prop.x, prop.y) {
                self.effect(pos.0, pos.1, 7., 10, 2);
            }
            return PropHit::Absorb;
        }
        if p.motion == Motion::Wye && prop.kind == VALVE {
            let to = (prop.x, prop.y);
            let target = self
                .enemies
                .iter()
                .filter(|e| {
                    let at = (e.x, e.y);
                    let dir = unit(e.x - p.x, e.y - p.y);
                    let cross = p.heading.0 * dir.1 - p.heading.1 * dir.0;
                    e.hp > 0
                        && dist2(e.x - prop.x, e.y - prop.y) <= 80. * 80.
                        && cross.abs() > 0.25
                        && line_clear(&self.layout.cover, to, at)
                        && line_clear(&self.layout.cover, from, at)
                })
                .min_by(|a, b| {
                    dist2(a.x - prop.x, a.y - prop.y).total_cmp(&dist2(b.x - prop.x, b.y - prop.y))
                });
            if let Some(e) = target {
                let d = unit(e.x - p.x, e.y - p.y);
                p.heading = d;
                (p.vx, p.vy) = (d.0 * p.speed, d.1 * p.speed);
                p.motion = Motion::Normal;
                p.pair = None;
                p.subshot = true;
                p.age = p.age.min(22);
                self.effect(prop.x, prop.y, 8., 12, 2);
                return PropHit::Reroute;
            }
            return PropHit::Absorb;
        }
        PropHit::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        delve::{Enemy, Hazard, Input, Mode, Prop},
        delve_build::Build,
        delve_layout::Rect,
        gun_catalog::GUNS,
    };

    fn enemy(x: f32, y: f32) -> Enemy {
        Enemy {
            x,
            y,
            kind: 0,
            hp: 50,
            max_hp: 50,
            windup: 600,
            recovery: 0,
            attack_dir: (0., 0.),
            marked: 0,
            cooldown: 0,
            lunge: 0,
        }
    }
    fn duel(model: usize) -> Run {
        let mut r = Run::new();
        r.layout.cover.clear();
        r.props.clear();
        r.enemies = vec![enemy(332., 166.)];
        r.mode = Mode::Fight;
        r.px = 170.;
        r.py = 100.;
        r.auto_aim = false;
        r.gun_ids[0] = model as u16;
        r
    }
    fn fire(r: &mut Run) {
        r.step(Input {
            fire: true,
            ax: 1,
            ..Input::default()
        });
    }
    fn step(r: &mut Run, n: usize) {
        for _ in 0..n {
            r.step(Input::default());
        }
    }
    fn prop(kind: u8, x: f32, y: f32) -> Prop {
        Prop {
            x,
            y,
            kind,
            fuse: 0,
            spent: false,
        }
    }

    #[test]
    fn exposure_damages_only_a_physically_moving_body() {
        let mut r = duel(54);
        r.enemies[0] = enemy(210., 100.);
        fire(&mut r);
        step(&mut r, 11);
        assert_eq!(r.enemies[0].hp, 50);
        let mut r = duel(54);
        r.enemies[0] = enemy(210., 100.);
        r.enemies[0].windup = 0;
        fire(&mut r);
        step(&mut r, 11);
        assert!(r.enemies[0].x < 210. && r.enemies[0].hp < 50);
    }

    #[test]
    fn trolley_moves_an_unlit_barrel_without_consequences_but_cannot_cross_cover() {
        let mut r = duel(55);
        r.props.push(prop(BARREL, 205., 100.));
        fire(&mut r);
        step(&mut r, 10);
        assert!(r.props[0].x >= 218. && r.props[0].fuse == 0 && !r.props[0].spent);
        let mut r = duel(55);
        r.props.push(prop(BARREL, 205., 100.));
        r.layout.cover.push(Rect {
            x: 217,
            y: 84,
            w: 12,
            h: 32,
        });
        fire(&mut r);
        step(&mut r, 10);
        assert!(r.props[0].x <= 209. && r.props[0].fuse == 0);
    }

    #[test]
    fn shadow_waits_for_visible_flight_and_does_not_teleport() {
        let mut r = duel(56);
        r.layout.cover.push(Rect {
            x: 184,
            y: 111,
            w: 14,
            h: 22,
        });
        fire(&mut r);
        step(&mut r, 8);
        let before = r.shots[0].x;
        (r.px, r.py) = (171., 143.);
        step(&mut r, 3);
        assert_eq!(r.shots[0].x, before);
        (r.px, r.py) = (171., 100.);
        step(&mut r, 2);
        assert!(r.shots[0].x > before && r.shots[0].x < before + 12.);
    }

    #[test]
    fn beacon_delays_only_an_existing_warning_once() {
        let mut r = duel(57);
        r.difficulty = 4;
        r.hazards.push(Hazard {
            kind: 0,
            x: 204.,
            y: 100.,
            radius: 16.,
            warn: 100,
            active: 8,
        });
        fire(&mut r);
        step(&mut r, 7);
        assert_eq!(r.hazards[0].warn, 120);
        assert_eq!(r.optical_delayed().count(), 1);
        step(&mut r, 29);
        fire(&mut r);
        step(&mut r, 7);
        assert_eq!(r.hazards[0].warn, 83); // no second extension
        r.hazards[0].warn = 0;
        step(&mut r, 1);
        assert_eq!(r.optical_delayed().count(), 0);
    }

    #[test]
    fn leash_pays_only_for_actual_displacement_after_initial_contact() {
        let mut r = duel(58);
        r.enemies[0] = enemy(204., 100.);
        fire(&mut r);
        step(&mut r, 7);
        assert!(r.optical_leash().is_some());
        assert_eq!(r.enemies[0].hp, 50);
        r.enemies[0].windup = 0;
        r.px = 132.;
        step(&mut r, 24);
        assert!(r.enemies[0].x < 192.);
        assert_eq!(r.enemies[0].hp, 49);
        assert!(r.optical_leash().is_none());
        step(&mut r, 8);
        assert_eq!(r.enemies[0].hp, 49);
    }

    #[test]
    fn braced_shot_requires_terrain_and_yields_parallel_origins() {
        let mut r = duel(59);
        fire(&mut r);
        assert!(r.shots.is_empty() && r.attack_count == 0);
        r.layout.cover.push(Rect {
            x: 181,
            y: 80,
            w: 12,
            h: 19,
        });
        assert!(r.optical_braced());
        r.step(Input {
            fire: true,
            ay: -1,
            ..Input::default()
        });
        assert_eq!(r.shots.len(), 2);
        assert!(r.shots.iter().all(|p| p.vx.abs() < 0.01 && p.vy < 0.));
        let x: Vec<_> = r.shots.iter().map(|p| p.origin.0).collect();
        assert!((x[0] - x[1]).abs() > 13.);
    }

    #[test]
    fn crosswind_deflects_once_and_never_cancels_the_hostile_round() {
        let mut r = duel(60);
        r.friendly(202., 106., (-1., 0.), r.build.stats(), false, false, 0);
        r.shots.last_mut().unwrap().hostile = true;
        fire(&mut r);
        step(&mut r, 2);
        let friendly = r.shots.iter().find(|p| !p.hostile).unwrap();
        let heading = friendly.heading;
        assert!(heading.0 > 0. && heading.1 < 0.);
        assert_eq!(friendly.motion, Motion::Normal);
        assert!(r.shots.iter().any(|p| p.hostile));
        step(&mut r, 1);
        assert_eq!(
            r.shots.iter().find(|p| !p.hostile).unwrap().heading,
            heading
        );
    }

    #[test]
    fn wye_uses_an_unlit_valve_and_does_not_route_to_a_hidden_body() {
        let mut r = duel(61);
        r.enemies[0] = enemy(222., 131.);
        r.props.push(prop(VALVE, 200., 100.));
        fire(&mut r);
        step(&mut r, 19);
        assert_eq!(r.props[0].fuse, 0);
        assert_eq!(r.enemies[0].hp, 49);

        let mut r = duel(61);
        r.enemies[0] = enemy(222., 131.);
        r.props.push(prop(VALVE, 200., 100.));
        r.layout.cover.push(Rect {
            x: 203,
            y: 108,
            w: 27,
            h: 10,
        });
        fire(&mut r);
        step(&mut r, 19);
        assert_eq!(r.props[0].fuse, 0);
        assert_eq!(r.enemies[0].hp, 50);
        assert!(r.shots.is_empty());
    }

    #[test]
    fn every_optical_tool_fabricates_at_the_existing_depth_gates() {
        for id in FIRST..=LAST {
            let depth = [6, 18, 30, 42]
                .into_iter()
                .find(|&d| d >= GUNS[id].unlock)
                .unwrap();
            let mut r = Run::from_checkpoint(depth - 1, 0, Build::default(), 6).unwrap();
            assert!(r.fusion.open(depth, false, false));
            r.open_atelier();
            r.atelier_sel = id;
            r.atelier_step(Input {
                confirm: true,
                ..Input::default()
            });
            assert_eq!(r.active_gun_id(), id);
            assert_eq!(r.fusion.remaining(), 2);
        }
    }
}
