// SPDX-License-Identifier: GPL-3.0-only
//! Spatial ranged tools. All positions remain subject to the normal solid
//! cover geometry. Temporary devices and timers are not save resources.

use super::{
    Motion, PLAYER_R, QueuedRay, Run, Shot, blocked, dist2, guardian, line_clear, move_body,
    rotate, unit,
};

pub const FIRST: usize = 46;
pub const LAST: usize = 53;
const COUNTER: usize = 46;
const CHARGE_COST: f32 = 12.;
/// A successful standard refill at this cleared depth gives a known model,
/// regardless of seed. A bench at or after the blueprint gate is the other
/// guaranteed path. The old refill and all other depths remain available.
pub const TRAINING_DEPTHS: [usize; 8] = [10, 14, 19, 25, 29, 34, 39, 43];
pub fn crate_reward(depth: usize) -> Option<u16> {
    TRAINING_DEPTHS
        .iter()
        .position(|&d| d == depth)
        .map(|i| (FIRST + i) as u16)
        .or_else(|| super::ranged_wave_e::milestone_model(depth))
        .or_else(|| super::ranged_wave_f::milestone_model(depth))
        .or_else(|| super::ranged_wave_g::milestone_model(depth))
        .or_else(|| super::ranged_wave_h::milestone_model(depth))
}

pub(super) fn controlled(m: Motion) -> bool {
    matches!(
        m,
        Motion::Counterweight
            | Motion::Sidecar
            | Motion::Stay
            | Motion::Traverse
            | Motion::Glance
            | Motion::Trip
            | Motion::Arc
            | Motion::Dock
    )
}

#[derive(Clone, Copy, Debug)]
pub struct Dock {
    pub at: (f32, f32),
    pub ttl: u16,
}
#[derive(Clone, Copy, Debug)]
pub struct Thread {
    pub a: (f32, f32),
    pub b: (f32, f32),
    pub ttl: u16,
}
#[derive(Clone, Copy, Debug)]
struct TripLine {
    center: (f32, f32),
    forward: (f32, f32),
    limits: (f32, f32),
    ttl: u16,
}
#[derive(Default)]
pub(super) struct Kit {
    movement: (f32, f32),
    dock: Option<Dock>,
    dashing_to: Option<(f32, f32)>,
    thread: Option<TripLine>,
    taught: bool,
}

pub(super) fn velocity(p: &Shot) -> Option<(f32, f32)> {
    if p.motion != Motion::Arc {
        return None;
    }
    let d = rotate(p.heading, f32::from(p.elapsed.saturating_sub(1)) * 0.205);
    Some((d.0 * p.speed, d.1 * p.speed))
}
pub(super) fn glance(p: &mut Shot, x: bool, y: bool, corner: bool) -> Option<bool> {
    if p.motion != Motion::Glance {
        return None;
    }
    if p.bounced || corner || x == y {
        return Some(false);
    }
    let speed = p.vx.hypot(p.vy);
    let into = if x { p.vx.abs() } else { p.vy.abs() };
    if speed <= 0.001 || into > speed * 0.74 {
        return Some(false);
    }
    (p.vx, p.vy) = (
        if x { -p.vx * 0.9 } else { p.vx * 0.9 },
        if y { -p.vy * 0.9 } else { p.vy * 0.9 },
    );
    p.heading = unit(p.vx, p.vy);
    p.bounced = true;
    p.age = p.age.min(24);
    Some(true)
}

impl Run {
    pub(super) fn wave_c_tick(&mut self, movement: (f32, f32)) {
        self.ranged_c.movement = movement;
        if let Some(d) = &mut self.ranged_c.dock {
            d.ttl = d.ttl.saturating_sub(1);
            if d.ttl == 0 {
                self.ranged_c.dock = None;
            }
        }
        if let Some(t) = &mut self.ranged_c.thread {
            t.ttl = t.ttl.saturating_sub(1);
            if t.ttl == 0 {
                self.ranged_c.thread = None;
            }
        }
        if self.dodge <= 1 {
            self.ranged_c.dashing_to = None;
        }
    }
    pub fn spatial_dock(&self) -> Option<Dock> {
        self.ranged_c.dock
    }
    pub fn spatial_thread(&self) -> Option<Thread> {
        let t = self.ranged_c.thread?;
        let end = |offset: f32| {
            (
                t.center.0 - t.forward.1 * offset,
                t.center.1 + t.forward.0 * offset,
            )
        };
        Some(Thread {
            a: end(t.limits.0),
            b: end(t.limits.1),
            ttl: t.ttl,
        })
    }
    pub fn spatial_refill_offer(&self) -> Option<u16> {
        if self.ranged_c.taught || !self.is_campaign() || self.layout.boss || self.run_seed == 0 {
            return None;
        }
        let id = crate_reward(self.room + 1)?;
        let empty = self.fusion.slots.iter().position(Option::is_none)?;
        let survivor = self.fusion.slots[1 - empty]?;
        let reserve = self
            .fusion
            .reserve()
            .map_or((survivor.weapon.index() + 1) % 3, |w| w.index());
        // The same chassis may still have inherited ballistic duty.
        if survivor.patterns & (1 << reserve) != 0 {
            return None;
        }
        let carried = self
            .fusion
            .slots
            .iter()
            .flatten()
            .any(|g| self.gun_ids[g.weapon.index()] == id);
        (!carried && !self.spare_guns.contains(&Some(id))).then_some(id)
    }
    pub(super) fn wave_c_refill(&mut self) -> bool {
        let id = self.spatial_refill_offer();
        let empty = self.fusion.slots.iter().position(Option::is_none);
        if !self.restock_field_gun() {
            return false;
        }
        if let Some(id) = id
            && let Some(slot) = empty.and_then(|i| self.fusion.slots[i])
        {
            self.gun_ids[slot.weapon.index()] = id;
            self.ranged_c.taught = true;
        }
        true
    }
    pub(super) fn wave_c_can_fire(&self, gun: usize) -> bool {
        gun != COUNTER || self.stamina >= CHARGE_COST
    }
    pub(super) fn wave_c_counterweight(&mut self, gun: usize) {
        if gun != COUNTER {
            return;
        }
        self.stamina = (self.stamina - CHARGE_COST).max(0.);
        self.stamina_delay = self.stamina_delay.max(24);
        let origin = (self.px, self.py);
        for _ in 0..8 {
            move_body(
                &self.layout.cover,
                &mut self.px,
                &mut self.py,
                -self.aim.0,
                -self.aim.1,
                PLAYER_R,
            );
        }
        self.effect(origin.0, origin.1, 7., 10, 0);
    }
    pub(super) fn wave_c_queue_allowed(&self, ray: &QueuedRay) -> bool {
        if ray.motion != Motion::Stay {
            return true;
        }
        self.active_gun_id() == 48
            && self.active_melee_tool().is_none()
            && dist2(self.px - ray.origin.0, self.py - ray.origin.1) <= 8. * 8.
    }
    pub(super) fn wave_c_resolve_ray(&self, ray: &mut QueuedRay) -> bool {
        if ray.echo && controlled(ray.motion) {
            if matches!(ray.motion, Motion::Stay | Motion::Traverse) {
                return false;
            }
            ray.motion = Motion::Normal;
            return true;
        }
        let origin = ray.origin;
        let at = (self.px, self.py);
        match ray.motion {
            Motion::Stay => {
                if self.active_gun_id() != 48
                    || self.active_melee_tool().is_some()
                    || dist2(at.0 - origin.0, at.1 - origin.1) > 8. * 8.
                    || !line_clear(&self.layout.cover, origin, at)
                {
                    return false;
                }
                ray.motion = Motion::Normal;
            }
            Motion::Traverse => {
                let delta = (at.0 - origin.0, at.1 - origin.1);
                let side = delta.1 * ray.dir.0 - delta.0 * ray.dir.1;
                if self.active_gun_id() != 49
                    || self.active_melee_tool().is_some()
                    || side.abs() < 14.
                    || dist2(delta.0, delta.1) > 48. * 48.
                    || !line_clear(&self.layout.cover, origin, at)
                {
                    return false;
                }
                ray.origin = at;
                ray.motion = Motion::Normal;
            }
            Motion::Sidecar => {
                let m = self.ranged_c.movement;
                let side = m.1 * ray.dir.0 - m.0 * ray.dir.1;
                if side.abs() > 0.1 {
                    ray.dir = rotate(ray.dir, 0.48 * side.signum());
                }
            }
            _ => {}
        }
        true
    }
    pub(super) fn wave_c_plant(&mut self, p: &Shot) -> bool {
        if p.hostile || p.elapsed != 8 {
            return false;
        }
        let center = (p.x, p.y);
        match p.motion {
            Motion::Dock => {
                self.ranged_c.dock = Some(Dock {
                    at: center,
                    ttl: 150,
                })
            }
            Motion::Trip => {
                let dir = p.heading;
                let endpoint = |sign: f32| {
                    (1..=20)
                        .take_while(|&n| {
                            let along = sign * n as f32;
                            !blocked(
                                &self.layout.cover,
                                center.0 - dir.1 * along,
                                center.1 + dir.0 * along,
                                0.,
                            )
                        })
                        .last()
                        .unwrap_or(0) as f32
                        * sign
                };
                self.ranged_c.thread = Some(TripLine {
                    center,
                    forward: dir,
                    limits: (endpoint(-1.), endpoint(1.)),
                    ttl: 110,
                });
            }
            _ => return false,
        }
        true
    }
    pub(super) fn wave_c_dock_direction(&mut self) -> Option<(f32, f32)> {
        let dock = self.ranged_c.dock?;
        let d = (dock.at.0 - self.px, dock.at.1 - self.py);
        if !((8. * 8.)..=(46. * 46.)).contains(&dist2(d.0, d.1))
            || !line_clear(&self.layout.cover, (self.px, self.py), dock.at)
        {
            return None;
        }
        let v = unit(d.0, d.1);
        if blocked(
            &self.layout.cover,
            self.px + v.0 * 4.65,
            self.py + v.1 * 4.65,
            PLAYER_R,
        ) {
            return None;
        }
        self.ranged_c.dock = None;
        self.ranged_c.dashing_to = Some(dock.at);
        Some(v)
    }
    pub(super) fn wave_c_dash_motion(&self, base: f32) -> ((f32, f32), f32) {
        if let Some(at) = self.ranged_c.dashing_to {
            let d = (at.0 - self.px, at.1 - self.py);
            return (unit(d.0, d.1), base.min(d.0.hypot(d.1)));
        }
        (self.dodge_dir, base)
    }
    pub(super) fn wave_c_crossing_snapshot(&self) -> Option<[(f32, f32); 64]> {
        self.ranged_c.thread?;
        Some(std::array::from_fn(|i| {
            self.enemies.get(i).map_or((0., 0.), |e| (e.x, e.y))
        }))
    }
    pub(super) fn wave_c_crosses(&mut self, before: Option<[(f32, f32); 64]>) {
        let (Some(before), Some(t)) = (before, self.ranged_c.thread) else {
            return;
        };
        let dot =
            |(x, y): (f32, f32)| (x - t.center.0) * t.forward.0 + (y - t.center.1) * t.forward.1;
        for (i, e) in self.enemies.iter_mut().take(before.len()).enumerate() {
            if e.hp <= 0 || guardian(e.kind) {
                continue;
            }
            let a = dot(before[i]);
            let b = dot((e.x, e.y));
            if (a <= 0.) == (b <= 0.) || (a - b).abs() < 0.01 {
                continue;
            }
            let f = a / (a - b);
            let at = (
                before[i].0 + (e.x - before[i].0) * f,
                before[i].1 + (e.y - before[i].1) * f,
            );
            let along = (at.1 - t.center.1) * t.forward.0 - (at.0 - t.center.0) * t.forward.1;
            if !(t.limits.0..=t.limits.1).contains(&along)
                || !line_clear(&self.layout.cover, t.center, at)
            {
                continue;
            }
            e.windup = 0;
            e.recovery = e.recovery.max(10);
            self.ranged_c.thread = None;
            self.effect(at.0, at.1, 7., 12, 4);
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        delve::{Enemy, Input, Mode},
        delve_build::Build,
        delve_layout::Rect,
        gun_catalog::GUNS,
    };
    fn duel(id: usize) -> Run {
        let mut r = Run::new();
        r.mode = Mode::Fight;
        r.px = 170.;
        r.py = 100.;
        r.auto_aim = false;
        r.layout.cover.clear();
        r.props.clear();
        r.enemies = vec![Enemy {
            x: 330.,
            y: 174.,
            kind: 0,
            hp: 70,
            max_hp: 70,
            windup: 600,
            recovery: 0,
            attack_dir: (0., 0.),
            marked: 0,
            cooldown: 0,
            lunge: 0,
        }];
        r.gun_ids[0] = id as u16;
        r
    }
    fn press(r: &mut Run) {
        r.step(Input {
            fire: true,
            ax: 1,
            ..Input::default()
        });
    }
    fn advance(r: &mut Run, n: usize) {
        for _ in 0..n {
            r.step(Input::default());
        }
    }
    fn wall(r: &mut Run, x: i32) {
        r.layout.cover.push(Rect {
            x,
            y: 73,
            w: 11,
            h: 87,
        });
    }
    fn walk(r: &mut Run, y: i8, n: usize) {
        for _ in 0..n {
            r.step(Input {
                dy: y,
                ..Input::default()
            });
        }
    }

    #[test]
    fn recoil_spends_stamina_and_moves_only_until_real_cover() {
        let mut r = duel(46);
        r.stamina = 40.;
        r.stamina_delay = 90;
        press(&mut r);
        assert_eq!(r.px, 162.);
        assert_eq!(r.stamina, 28.);
        assert!(!r.shots.is_empty());
        let mut r = duel(46);
        r.stamina = 40.;
        r.stamina_delay = 90;
        wall(&mut r, 151);
        press(&mut r);
        assert!(r.px >= 168.);
        assert_eq!(r.stamina, 28.);
        let mut r = duel(46);
        r.stamina = 11.;
        r.stamina_delay = 90;
        press(&mut r);
        assert_eq!(r.px, 170.);
        assert_eq!(r.stamina, 11.);
        assert!(r.shots.is_empty());
    }
    #[test]
    fn sidecar_bends_opposite_ways_or_fires_straight_without_motion() {
        for side in [-1, 0, 1] {
            let mut r = duel(47);
            r.step(Input {
                fire: true,
                ax: 1,
                dy: side,
                ..Input::default()
            });
            let p = &r.shots[0];
            if side == 0 {
                assert_eq!(p.vy, 0.);
            } else {
                assert!(p.vy * f32::from(side) > 2.);
            }
        }
    }
    #[test]
    fn stay_requires_staying_in_the_original_radius_for_the_full_window() {
        let mut r = duel(48);
        press(&mut r);
        advance(&mut r, 17);
        assert_eq!(
            r.shots.iter().filter(|p| p.origin == (170., 100.)).count(),
            2
        );
        let mut r = duel(48);
        press(&mut r);
        walk(&mut r, 1, 6);
        walk(&mut r, -1, 6);
        advance(&mut r, 5);
        assert!((r.py - 100.).abs() < 0.001);
        assert!(r.queued_rays.is_empty());
        assert_eq!(
            r.shots.iter().filter(|p| p.origin == (170., 100.)).count(),
            1
        );
    }
    #[test]
    fn traverse_relaunches_from_a_distinct_visible_side_lane_only() {
        let mut r = duel(49);
        press(&mut r);
        walk(&mut r, 1, 9);
        advance(&mut r, 8);
        assert!(
            r.shots
                .iter()
                .any(|p| p.origin.1 > 116. && (p.origin.1 - r.py).abs() < 0.01)
        );
        let mut r = duel(49);
        press(&mut r);
        advance(&mut r, 17);
        assert_eq!(r.shots.len(), 1);
        let mut r = duel(49);
        press(&mut r);
        walk(&mut r, 1, 9);
        r.layout.cover.push(Rect {
            x: 163,
            y: 107,
            w: 13,
            h: 3,
        });
        advance(&mut r, 8);
        assert_eq!(r.shots.len(), 1); // displacement alone never bypasses the cover check
    }
    #[test]
    fn glance_reflects_one_diagonal_contact_but_a_head_on_ray_ends() {
        let mut r = duel(50);
        wall(&mut r, 192);
        r.step(Input {
            fire: true,
            ax: 1,
            ay: 1,
            ..Input::default()
        });
        advance(&mut r, 7);
        assert!(r.shots[0].bounced && r.shots[0].vx < 0. && r.shots[0].vy > 0.);
        let mut r = duel(50);
        wall(&mut r, 192);
        press(&mut r);
        advance(&mut r, 7);
        assert!(r.shots.is_empty());
    }
    #[test]
    fn trip_catches_a_real_crossing_once_and_never_hurts() {
        let mut r = duel(51);
        r.enemies[0].x = 225.;
        r.enemies[0].y = 116.;
        r.enemies[0].windup = 0;
        press(&mut r);
        advance(&mut r, 8);
        assert!(r.spatial_thread().is_some());
        let hp = r.enemies[0].hp;
        let mut caught = false;
        for _ in 0..24 {
            advance(&mut r, 1);
            if r.spatial_thread().is_none() {
                caught = true;
                break;
            }
        }
        assert!(caught && r.enemies[0].recovery >= 10);
        assert_eq!(r.enemies[0].hp, hp);
    }
    #[test]
    fn arc_sweeps_first_out_then_back_without_homing_and_has_a_finite_life() {
        let mut r = duel(52);
        press(&mut r);
        advance(&mut r, 8);
        let early = (r.shots[0].x, r.shots[0].y);
        advance(&mut r, 8);
        assert!(r.shots[0].x < early.0 && r.shots[0].y > early.1);
        advance(&mut r, 15);
        assert!(r.shots.is_empty());
    }
    #[test]
    fn dock_uses_standard_dodge_budget_and_does_not_override_manual_direction() {
        let mut r = duel(53);
        press(&mut r);
        advance(&mut r, 8);
        let dock = r.spatial_dock().unwrap();
        r.aim_manual = (0., -1.);
        r.step(Input {
            dodge: true,
            ..Input::default()
        });
        advance(&mut r, 6);
        assert_eq!(r.stamina, 65.);
        assert!(r.spatial_dock().is_none());
        assert!((r.px - dock.at.0).abs() < 0.05 && (r.py - dock.at.1).abs() < 0.05);
        let mut r = duel(53);
        press(&mut r);
        advance(&mut r, 8);
        r.step(Input {
            dodge: true,
            dy: -1,
            ..Input::default()
        });
        assert_eq!(r.px, 170.);
        assert!(r.py < 100.);
        assert!(r.spatial_dock().is_some());
    }
    #[test]
    fn each_spatial_weapon_is_fabricated_and_found_in_a_known_refill_with_no_rng() {
        for id in FIRST..=LAST {
            let gate = GUNS[id].unlock;
            let bench = [6, 18, 30, 42].into_iter().find(|d| *d >= gate).unwrap();
            let mut craft = Run::from_checkpoint(bench - 1, 0, Build::default(), 6).unwrap();
            assert!(craft.fusion.open(bench, false, false));
            craft.open_atelier();
            craft.atelier_sel = id;
            craft.atelier_step(Input {
                confirm: true,
                ..Input::default()
            });
            assert_eq!(craft.active_gun_id(), id);
            for route in [0, 1] {
                let depth = TRAINING_DEPTHS[id - FIRST];
                let mut found =
                    Run::from_checkpoint(depth - 1, route, Build::default(), 6).unwrap();
                found.resume_seeded(depth - 1, route, 1, 311);
                if found.mode == Mode::Fight {
                    for enemy in &mut found.enemies {
                        enemy.hp = 0;
                    }
                    found.step(Input::default());
                }
                if found.mode == Mode::Reward {
                    found.step(Input {
                        confirm: true,
                        ..Input::default()
                    });
                }
                assert_eq!(
                    found.mode,
                    Mode::Fork,
                    "before field refill {id}, route {route}"
                );
                found.bag_transfer(5, 0).unwrap();
                assert_eq!(found.spatial_refill_offer(), Some(id as u16));
                (found.px, found.py) = found.crate_spot();
                found.step(Input {
                    forge: true,
                    ..Input::default()
                });
                assert_eq!(
                    found.gun_ids[2], id as u16,
                    "field refill {id}, route {route}"
                );
                assert_eq!(found.field_notice, 1);
                assert_eq!(found.spatial_refill_offer(), None);
            }
        }
    }
}
