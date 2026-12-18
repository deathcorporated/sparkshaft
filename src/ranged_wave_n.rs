// SPDX-License-Identifier: GPL-3.0-only
//! Commitment tools trade actual flight time, control or a source resource.
//! Each stored opportunity belongs to one room and is consumed once.
use super::{Motion, Run, Shot, guardian, unit};
use super::{arena_props::VALVE, ranged_wave_g::line_clear};
type Pos = (f32, f32);
pub const FIRST: usize = 134;
pub const LAST: usize = 141;
pub fn milestone_model(depth: usize) -> Option<u16> {
    match depth {
        26 => Some(136),
        46 => Some(141),
        _ => None,
    }
}
pub(super) fn controlled(m: Motion) -> bool {
    matches!(
        m,
        Motion::FreezeFrame
            | Motion::OppositeSeal
            | Motion::ThawShard
            | Motion::DashBrake
            | Motion::ValveBraid
            | Motion::RecipePunch
            | Motion::SchoolLens
            | Motion::FatigueRails
    )
}
#[derive(Clone, Copy, Debug)]
pub struct Cue {
    pub at: Pos,
    pub dir: Pos,
    pub ttl: u8,
}
#[derive(Clone, Copy)]
struct ValveLink {
    valve: Pos,
    hazard: Pos,
    kind: u8,
    ttl: u8,
}
#[derive(Default)]
pub(super) struct Kit {
    held: bool,
    opposing: Option<(usize, Pos, u8)>,
    orbit: Option<(usize, u8)>,
    frost: Option<Cue>,
    brake: Option<Cue>,
    valve: Option<ValveLink>,
    recipe: Option<u8>,
    school: Option<(u8, u8)>,
}
fn plus(a: Pos, b: Pos) -> Pos {
    (a.0 + b.0, a.1 + b.1)
}
fn delta(a: Pos, b: Pos) -> Pos {
    (a.0 - b.0, a.1 - b.1)
}
fn mult(a: Pos, t: f32) -> Pos {
    (a.0 * t, a.1 * t)
}
fn dot(a: Pos, b: Pos) -> f32 {
    a.0 * b.0 + a.1 * b.1
}
fn near(a: Pos, b: Pos, r: f32) -> bool {
    let d = delta(a, b);
    dot(d, d) <= r * r
}
fn inside((x, y): Pos) -> bool {
    (super::X.0..=super::X.1).contains(&x) && (super::Y.0..=super::Y.1).contains(&y)
}
fn segment(a: Pos, b: Pos, p: Pos, r: f32) -> bool {
    let v = delta(b, a);
    let q = dot(v, v);
    let t = if q > 0.001 {
        (dot(delta(p, a), v) / q).clamp(0., 1.)
    } else {
        0.
    };
    near(plus(a, mult(v, t)), p, r)
}
fn aged(c: Option<Cue>) -> Option<Cue> {
    c.and_then(|mut p| {
        p.ttl -= 1;
        (p.ttl > 0).then_some(p)
    })
}
impl Run {
    pub fn commitment_frost(&self) -> Option<Cue> {
        self.ranged_n.frost
    }
    pub fn commitment_brake(&self) -> Option<Cue> {
        self.ranged_n.brake
    }
    pub fn commitment_orbit(&self) -> Option<usize> {
        self.ranged_n.orbit.map(|m| m.0)
    }
    pub fn commitment_school(&self) -> Option<u8> {
        self.ranged_n.school.map(|m| m.0)
    }
    pub fn commitment_freeze(&self) -> Option<Pos> {
        self.shots
            .iter()
            .find(|p| p.motion == Motion::FreezeFrame && p.elapsed >= 9 && p.vx == 0. && p.vy == 0.)
            .map(|p| (p.x, p.y))
    }
    pub fn commitment_valve(&self) -> Option<(Pos, Pos)> {
        self.ranged_n.valve.map(|w| (w.valve, w.hazard))
    }
    pub(super) fn wave_n_tick(&mut self, held: bool) {
        let k = &mut self.ranged_n;
        k.held = held;
        k.orbit = k.orbit.and_then(|(n, t)| {
            (t > 1 && self.enemies.get(n).is_some_and(|e| e.hp > 0)).then_some((n, t - 1))
        });
        k.opposing = k.opposing.and_then(|(n, d, t)| {
            (t > 1 && self.enemies.get(n).is_some_and(|e| e.hp > 0)).then_some((n, d, t - 1))
        });
        k.school = k.school.and_then(|(n, t)| (t > 1).then_some((n, t - 1)));
        k.frost = aged(k.frost);
        k.brake = aged(k.brake);
        k.valve = k.valve.and_then(|mut c| {
            c.ttl -= 1;
            (c.ttl > 0).then_some(c)
        });
    }
    pub(super) fn wave_n_cancel_held(&mut self, held: bool) {
        self.ranged_n.held = held;
        self.shots.retain(|s| s.motion != Motion::FreezeFrame);
    }
    pub(super) fn wave_n_can_fire(&self, gun: usize) -> bool {
        match gun {
            134 => !self
                .shots
                .iter()
                .any(|p| !p.hostile && p.age > 0 && p.motion == Motion::FreezeFrame),
            139 if self.ranged_n.recipe.is_some() => !self
                .shots
                .iter()
                .any(|p| !p.hostile && p.age > 0 && p.motion == Motion::RecipePunch),
            _ => true,
        }
    }
    // Some(true) means park an existing ray, Some(false) discards it.
    pub(super) fn wave_n_pause_ray(&self, p: &mut Shot) -> Option<bool> {
        if p.motion != Motion::FreezeFrame {
            return None;
        }
        if self.active_gun_id() != 134 || self.active_melee_tool().is_some() {
            return Some(false);
        }
        if p.elapsed >= 9 && self.ranged_n.held {
            p.vx = 0.;
            p.vy = 0.;
            return Some(p.elapsed <= 42);
        }
        if !self.ranged_n.held {
            (p.vx, p.vy) = mult(p.heading, p.speed);
            p.motion = Motion::Normal;
        }
        None
    }
    pub(super) fn wave_n_opposite(&mut self, p: &Shot, n: usize) {
        if p.motion != Motion::OppositeSeal
            || p.subshot
            || self.enemies[n].hp <= 0
            || guardian(self.enemies[n].kind)
        {
            return;
        }
        let at = (self.enemies[n].x, self.enemies[n].y);
        if !line_clear(&self.layout.cover, p.origin, at) {
            return;
        }
        let d = delta(p.origin, at);
        let d = unit(d.0, d.1);
        if d == (0., 0.) {
            return;
        }
        if self
            .ranged_n
            .opposing
            .is_some_and(|(prior, dir, _)| prior == n && dot(d, dir) < -0.55)
        {
            self.ranged_n.orbit = Some((n, 75));
            self.ranged_n.opposing = None;
            self.effect(at.0, at.1, 15., 14, 6);
        } else {
            self.ranged_n.opposing = Some((n, d, 78));
        }
    }
    pub(super) fn wave_n_orbit(&mut self, p: &mut Shot) {
        if p.hostile || p.motion != Motion::Normal || p.subshot {
            return;
        }
        let Some((n, _)) = self.ranged_n.orbit else {
            return;
        };
        let Some(e) = self.enemies.get(n).filter(|e| e.hp > 0) else {
            return;
        };
        let at = (e.x, e.y);
        let from = (p.x, p.y);
        let next = plus(from, (p.vx, p.vy));
        if near(from, at, 21.) || !near(next, at, 21.) || !line_clear(&self.layout.cover, from, at)
        {
            return;
        }
        let (x, y) = delta(from, at);
        let t = unit(-y, x);
        let t = if dot(t, p.heading) >= 0. {
            t
        } else {
            mult(t, -1.)
        };
        let v = mult(t, p.speed);
        let to = plus(from, v);
        if !inside(to) || !line_clear(&self.layout.cover, from, to) {
            return;
        }
        p.heading = t;
        (p.vx, p.vy) = v;
        p.motion = Motion::OrbitSpent;
        p.pair = None;
        p.subshot = true;
        self.ranged_n.orbit = None;
        self.effect(from.0, from.1, 7., 12, 6);
    }
    pub(super) fn wave_n_thaw(&mut self, p: &Shot, n: usize) -> bool {
        if p.motion != Motion::ThawShard {
            return false;
        }
        if guardian(self.enemies[n].kind) || self.ranged_n.frost.is_some() {
            return true;
        }
        let e = &self.enemies[n];
        let at = (e.x, e.y);
        if !line_clear(&self.layout.cover, p.origin, at) {
            return true;
        }
        if let Some(t) = self.magic.reserve_ice(n) {
            self.ranged_n.frost = Some(Cue {
                at,
                dir: p.heading,
                ttl: t.clamp(8, 50) as u8,
            });
            self.effect(at.0, at.1, 9., 14, 2);
        }
        true
    }
    pub(super) fn wave_n_shield(&mut self, p: &Shot, next: Pos) -> bool {
        if !p.hostile {
            return false;
        }
        let Some(m) = self.ranged_n.frost else {
            return false;
        };
        let from = (p.x, p.y);
        if !segment(from, next, m.at, 10.) || !line_clear(&self.layout.cover, from, m.at) {
            return false;
        }
        self.ranged_n.frost = None;
        self.effect(m.at.0, m.at.1, 11., 13, 6);
        true
    }
    pub(super) fn wave_n_plant(&mut self, p: &Shot) -> bool {
        if p.hostile || p.motion != Motion::DashBrake || p.elapsed != 8 {
            return false;
        }
        self.ranged_n.brake = Some(Cue {
            at: (p.x, p.y),
            dir: p.heading,
            ttl: 110,
        });
        true
    }
    pub(super) fn wave_n_brake(&mut self, before: Pos) {
        if self.dodge == 0 {
            return;
        }
        let Some(b) = self.ranged_n.brake else {
            return;
        };
        let at = (self.px, self.py);
        if near(before, at, 0.3)
            || !segment(before, at, b.at, 9.)
            || !line_clear(&self.layout.cover, at, b.at)
        {
            return;
        }
        self.dodge = 0;
        self.ranged_n.brake = None;
        self.effect(at.0, at.1, 10., 12, 6);
    }
    pub(super) fn wave_n_fixture(&mut self, p: &Shot, next: Pos) -> bool {
        if p.hostile || p.motion != Motion::ValveBraid {
            return false;
        }
        let from = (p.x, p.y);
        let Some((i, v)) = self.props.iter().enumerate().find(|(_, v)| {
            v.kind == VALVE
                && !v.spent
                && segment(from, next, (v.x, v.y), 9.)
                && line_clear(&self.layout.cover, from, (v.x, v.y))
        }) else {
            return false;
        };
        let at = (v.x, v.y);
        let fuse = v.fuse;
        let Some(h) = self
            .hazards
            .iter()
            .filter(|h| {
                h.warn > 0
                    && matches!(
                        h.kind,
                        super::arena_difficulty::RUBBLE | super::arena_difficulty::STEAM
                    )
                    && near((h.x, h.y), at, 64.)
                    && line_clear(&self.layout.cover, at, (h.x, h.y))
            })
            .min_by(|a, b| {
                let x = delta((a.x, a.y), at);
                let y = delta((b.x, b.y), at);
                dot(x, x).total_cmp(&dot(y, y))
            })
            .copied()
        else {
            return fuse > 0;
        };
        if fuse == 0 {
            self.ignite_valve(i);
        }
        let ticks = self.props[i].fuse;
        if ticks == 0 {
            return false;
        }
        self.ranged_n.valve = Some(ValveLink {
            valve: at,
            hazard: (h.x, h.y),
            kind: h.kind,
            ttl: ticks.min(64) as u8 + 3,
        });
        true
    }
    pub(super) fn wave_n_valve_release(&mut self, at: Pos, kind: u8) {
        if kind != VALVE {
            return;
        }
        let Some(c) = self.ranged_n.valve.filter(|c| c.valve == at) else {
            return;
        };
        self.ranged_n.valve = None;
        if let Some(h) = self
            .hazards
            .iter_mut()
            .find(|h| h.kind == c.kind && (h.x, h.y) == c.hazard && h.warn > 0)
        {
            (h.x, h.y) = at;
            self.effect(at.0, at.1, 11., 14, 6);
        }
    }
    pub(super) fn wave_n_prepare_recipe(&mut self, gun: usize, donors: u8) -> u8 {
        if gun != 139 {
            return donors;
        }
        let known = donors & 0b111;
        if known == 0 {
            self.ranged_n.recipe = None;
            return donors;
        }
        let slot = known.trailing_zeros() as u8;
        self.ranged_n.recipe = Some(slot);
        donors & !(1 << slot)
    }
    pub(super) fn wave_n_recipe_hit(&mut self, p: &Shot, n: usize) {
        if p.motion != Motion::RecipePunch
            || p.subshot
            || !line_clear(&self.layout.cover, p.origin, (p.x, p.y))
        {
            return;
        }
        let Some(frame) = self.ranged_n.recipe.take() else {
            return;
        };
        let at = (p.x, p.y);
        let angles: &[_] = if frame == 1 { &[-0.32, 0.32] } else { &[0.] };
        for &a in angles {
            let d = super::rotate(p.heading, a);
            if !line_clear(&self.layout.cover, at, plus(at, mult(d, 5.))) {
                continue;
            }
            let idx = self.shots.len();
            self.friendly(
                at.0,
                at.1,
                d,
                p.stats.unwrap_or_default(),
                true,
                false,
                usize::from(frame),
            );
            if let Some(q) = self.shots.get_mut(idx) {
                q.hit_mask |= super::hit_bit(n);
                q.ghost = false;
                q.age = q.age.min(31);
            }
        }
        self.effect(at.0, at.1, 8., 14, 6);
    }
    pub(super) fn wave_n_school_cast(&mut self, slot: usize) {
        if self.active_gun_id() != 140 {
            return;
        }
        let Some(id) = self.spellbook.and_then(|b| b[slot]) else {
            return;
        };
        let Some(spec) = crate::magic_catalog::spell(id) else {
            return;
        };
        self.ranged_n.school = Some((spec.icon, 74));
    }
    pub(super) fn wave_n_school_shot(
        &mut self,
        gun: usize,
        echo: bool,
    ) -> Option<&'static [(f32, u8, Motion)]> {
        if gun != 140 || echo {
            return None;
        }
        let (school, _) = self.ranged_n.school.take()?;
        Some(match school {
            0 => &[
                (0., 0, Motion::Normal),
                (std::f32::consts::PI, 7, Motion::Normal),
            ],
            1 => &[
                (-0.31, 0, Motion::Normal),
                (0., 0, Motion::Normal),
                (0.31, 0, Motion::Normal),
            ],
            2 => &[(0., 0, Motion::Pierce)],
            3 => &[(-0.30, 0, Motion::Normal), (0.30, 5, Motion::Normal)],
            _ => &[(0., 0, Motion::Dogleg)],
        })
    }
    pub(super) fn wave_n_fatigue(
        &self,
        gun: usize,
        echo: bool,
        at: Pos,
        aim: Pos,
    ) -> Option<[Option<Pos>; 2]> {
        if gun != 141 || echo || self.stamina >= 35. {
            return None;
        }
        let side = (-aim.1, aim.0);
        let ports = [-9., 9.].map(|d| {
            let to = plus(at, mult(side, d));
            (inside(to) && line_clear(&self.layout.cover, at, to)).then_some(to)
        });
        ports.iter().any(Option::is_some).then_some(ports)
    }
}
