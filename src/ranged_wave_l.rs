// SPDX-License-Identifier: GPL-3.0-only
//! Spatial geometry: real branch contacts, reflected paths and two-stage
//! trajectories. Constructs have bounded life and never bypass solid cover.
use super::{Motion, Run, Shot, Stats, guardian, unit};
use super::{arena_difficulty::STEAM, ranged_wave_g::line_clear};
type Pos = (f32, f32);
pub const FIRST: usize = 118;
pub const LAST: usize = 125;
pub fn milestone_model(depth: usize) -> Option<u16> {
    match depth {
        16 => Some(118),
        45 => Some(124),
        _ => None,
    }
}
pub(super) fn controlled(m: Motion) -> bool {
    matches!(
        m,
        Motion::ScissorPort
            | Motion::ScissorStar
            | Motion::RibbonArc
            | Motion::AxisPair
            | Motion::MirrorSeam
            | Motion::TriangleNail
            | Motion::MarkedDetour
            | Motion::CatchFlight
            | Motion::SteamSample
    )
}
#[derive(Clone, Copy, Debug)]
pub struct Triangle {
    pub points: [Pos; 3],
    pub ttl: u8,
}
#[derive(Clone, Copy)]
struct Join {
    at: Pos,
    dir: Pos,
    ttl: u8,
}
#[derive(Default)]
pub(super) struct Kit {
    join: Option<Join>,
    nails: [Option<(usize, Pos)>; 3],
    nail_life: u8,
    triangle: Option<Triangle>,
    manual: Pos,
    sampled: Option<Pos>,
}
fn plus(a: Pos, b: Pos) -> Pos {
    (a.0 + b.0, a.1 + b.1)
}
fn delta(a: Pos, b: Pos) -> Pos {
    (a.0 - b.0, a.1 - b.1)
}
fn mul(a: Pos, t: f32) -> Pos {
    (a.0 * t, a.1 * t)
}
fn dot(a: Pos, b: Pos) -> f32 {
    a.0 * b.0 + a.1 * b.1
}
fn wedge(a: Pos, b: Pos) -> f32 {
    a.0 * b.1 - a.1 * b.0
}
fn inside((x, y): Pos) -> bool {
    (super::X.0..=super::X.1).contains(&x) && (super::Y.0..=super::Y.1).contains(&y)
}
fn nearest(a: Pos, b: Pos, p: Pos) -> Pos {
    let q = delta(b, a);
    let len = dot(q, q);
    let frac = if len > 0.001 {
        (dot(delta(p, a), q) / len).clamp(0., 1.)
    } else {
        0.
    };
    plus(a, mul(q, frac))
}
fn near(a: Pos, b: Pos, r: f32) -> bool {
    let d = delta(a, b);
    dot(d, d) <= r * r
}
fn within_triangle(t: [Pos; 3], p: Pos) -> bool {
    let d = [
        wedge(delta(t[1], t[0]), delta(p, t[0])),
        wedge(delta(t[2], t[1]), delta(p, t[1])),
        wedge(delta(t[0], t[2]), delta(p, t[2])),
    ];
    d.into_iter().all(|x| x >= 0.) || d.into_iter().all(|x| x <= 0.)
}

impl Run {
    pub fn spatial_triangle(&self) -> Option<Triangle> {
        self.ranged_l.triangle
    }
    pub fn triangle_nails(&self) -> impl Iterator<Item = Pos> + '_ {
        self.ranged_l.nails.iter().flatten().map(|&(_, p)| p)
    }
    pub fn scissor_join(&self) -> Option<Pos> {
        self.ranged_l.join.map(|j| j.at)
    }
    pub fn steam_sample(&self) -> Option<Pos> {
        self.ranged_l.sampled
    }
    pub(super) fn wave_l_tick(&mut self, manual: Pos) {
        let k = &mut self.ranged_l;
        k.manual = manual;
        k.join = k.join.and_then(|mut j| {
            j.ttl -= 1;
            (j.ttl > 0).then_some(j)
        });
        k.triangle = k.triangle.and_then(|mut t| {
            t.ttl -= 1;
            (t.ttl > 0).then_some(t)
        });
        k.nail_life = k.nail_life.saturating_sub(1);
        if k.nail_life == 0 {
            k.nails = [None; 3];
        }
        k.sampled = k.sampled.filter(|&p| {
            self.hazards
                .iter()
                .any(|h| h.kind == STEAM && (h.x, h.y) == p && h.active > 0)
        });
    }
    pub(super) fn wave_l_can_fire(&self, gun: usize) -> bool {
        gun != 118
            || !self.shots.iter().any(|p| {
                !p.hostile
                    && p.age > 0
                    && matches!(p.motion, Motion::ScissorPort | Motion::ScissorStar)
            })
    }
    pub(super) fn wave_l_scissors(
        &mut self,
        gun: usize,
        echo: bool,
        at: Pos,
        aim: Pos,
    ) -> Option<[(Pos, Pos, Motion); 2]> {
        if gun != 118 || echo {
            return None;
        }
        let join = plus(at, mul(aim, 35.));
        if !inside(join) || !line_clear(&self.layout.cover, at, join) {
            return None;
        }
        let side = (-aim.1, aim.0);
        let pair = [(-11., Motion::ScissorPort), (11., Motion::ScissorStar)].map(|(d, m)| {
            let origin = plus(at, mul(side, d));
            let v = delta(join, origin);
            (origin, unit(v.0, v.1), m)
        });
        if pair
            .iter()
            .any(|(p, _, _)| !inside(*p) || !line_clear(&self.layout.cover, at, *p))
        {
            return None;
        }
        self.ranged_l.join = Some(Join {
            at: join,
            dir: aim,
            ttl: 22,
        });
        Some(pair)
    }
    pub(super) fn wave_l_join(&mut self, shots: &mut [Shot]) {
        let Some(j) = self.ranged_l.join else {
            return;
        };
        let reaches = |p: &Shot, m: Motion| {
            !p.hostile
                && p.age > 0
                && p.motion == m
                && near(
                    nearest((p.x, p.y), plus((p.x, p.y), (p.vx, p.vy)), j.at),
                    j.at,
                    2.,
                )
                && line_clear(&self.layout.cover, (p.x, p.y), j.at)
        };
        let a = shots.iter().position(|p| reaches(p, Motion::ScissorPort));
        let b = shots.iter().position(|p| reaches(p, Motion::ScissorStar));
        if let (Some(a), Some(b)) = (a, b) {
            let stat = shots[a].stats.unwrap_or_default();
            let pair = shots[a].pair;
            shots[a].age = 0;
            shots[b].age = 0;
            self.ranged_l.join = None;
            let i = self.shots.len();
            self.friendly(j.at.0, j.at.1, j.dir, stat, false, false, 0);
            if let Some(p) = self.shots.get_mut(i) {
                p.pair = pair;
                p.ghost = false;
                p.age = p.age.min(47);
            }
            self.effect(j.at.0, j.at.1, 8., 13, 6);
        } else if a.is_some() || b.is_some() {
            // A missing half must never magically make a complete ray.
            if let Some(a) = a {
                shots[a].age = 0;
            }
            if let Some(b) = b {
                shots[b].age = 0;
            }
            self.ranged_l.join = None;
        }
    }
    pub(super) fn wave_l_ribbon(&self, p: &mut Shot) -> bool {
        if p.motion != Motion::RibbonArc {
            return true;
        }
        if p.elapsed < 6 {
            return true;
        }
        if p.elapsed > 16 {
            return false;
        }
        let radius = p.speed * 5.;
        let d = super::rotate(p.heading, f32::from(p.elapsed - 5) * 0.1215);
        let to = plus(p.origin, mul(d, radius));
        if !inside(to) || !line_clear(&self.layout.cover, (p.x, p.y), to) {
            return false;
        }
        (p.vx, p.vy) = delta(to, (p.x, p.y));
        true
    }
    pub(super) fn wave_l_axes(&self, gun: usize, echo: bool, aim: Pos) -> Option<[Pos; 2]> {
        (gun == 120 && !echo && aim.0.abs() > 0.55 && aim.1.abs() > 0.55)
            .then(|| [(aim.0.signum(), 0.), (0., aim.1.signum())])
    }
    pub(super) fn wave_l_mirror(&mut self, p: &Shot) -> bool {
        if p.motion != Motion::MirrorSeam {
            return false;
        }
        let axis = super::rotate(p.heading, 0.38);
        let hit = (p.x, p.y);
        let v = delta(hit, p.origin);
        let m = plus(p.origin, delta(mul(axis, 2. * dot(v, axis)), v));
        let d = super::rotate(axis, 0.38);
        if !near(hit, m, 9.)
            && inside(m)
            && line_clear(&self.layout.cover, p.origin, m)
            && line_clear(&self.layout.cover, m, plus(m, mul(d, 6.)))
            && let Some(s) = p.stats
        {
            let i = self.shots.len();
            self.friendly(m.0, m.1, d, s, true, false, p.frame);
            if let Some(q) = self.shots.get_mut(i) {
                q.ghost = false;
                q.age = q.age.min(28);
            }
            self.effect(m.0, m.1, 8., 13, 6);
        }
        true
    }
    pub(super) fn wave_l_after_hit(&mut self, p: &Shot, n: usize) {
        if p.motion != Motion::TriangleNail
            || self.ranged_l.triangle.is_some()
            || self.ranged_l.nails.iter().flatten().any(|&(i, _)| i == n)
        {
            return;
        }
        let e = &self.enemies[n];
        let at = (e.x, e.y);
        if e.hp <= 0 || guardian(e.kind) || !line_clear(&self.layout.cover, p.origin, at) {
            return;
        }
        let k = &mut self.ranged_l;
        let Some(slot) = k.nails.iter_mut().find(|s| s.is_none()) else {
            return;
        };
        if k.nail_life == 0 {
            k.nail_life = 170;
        }
        *slot = Some((n, at));
        if let [Some((_, a)), Some((_, b)), Some((_, c))] = k.nails {
            k.nails = [None; 3];
            k.nail_life = 0;
            let d = wedge(delta(b, a), delta(c, a));
            if d.abs() >= 120.
                && line_clear(&self.layout.cover, a, b)
                && line_clear(&self.layout.cover, b, c)
                && line_clear(&self.layout.cover, c, a)
            {
                k.triangle = Some(Triangle {
                    points: [a, b, c],
                    ttl: 70,
                });
            }
        }
        self.effect(at.0, at.1, 6., 12, 2);
    }
    pub(super) fn wave_l_divert(&mut self, p: &mut Shot) {
        let Some(t) = self.ranged_l.triangle else {
            return;
        };
        if !p.hostile || p.motion != Motion::Normal {
            return;
        }
        let old = (p.x, p.y);
        let next = plus(old, (p.vx, p.vy));
        if !within_triangle(t.points, next) || !line_clear(&self.layout.cover, old, next) {
            return;
        }
        let [a, b, c] = t.points;
        let at = [
            nearest(a, b, next),
            nearest(b, c, next),
            nearest(c, a, next),
        ]
        .into_iter()
        .min_by(|&a, &b| {
            dot(delta(a, next), delta(a, next)).total_cmp(&dot(delta(b, next), delta(b, next)))
        })
        .unwrap();
        let center = mul(plus(plus(a, b), c), 1. / 3.);
        let (x, y) = delta(at, center);
        let dir = unit(x, y);
        let speed = p.vx.hypot(p.vy);
        if speed <= 0.001 {
            return;
        }
        let travel = mul(dir, speed);
        if !inside(plus(old, travel)) || !line_clear(&self.layout.cover, old, plus(old, travel)) {
            return;
        }
        p.heading = dir;
        (p.vx, p.vy) = travel;
        self.ranged_l.triangle = None;
        self.effect(next.0, next.1, 8., 12, 6);
    }
    pub(super) fn wave_l_marked(&mut self, p: &mut Shot, n: usize) -> bool {
        if p.motion != Motion::MarkedDetour || self.enemies[n].marked == 0 {
            return false;
        }
        let from = (p.x, p.y);
        let Some((_, to)) = self
            .enemies
            .iter()
            .enumerate()
            .filter_map(|(i, e)| {
                let pos = (e.x, e.y);
                let delta = delta(pos, from);
                let d2 = dot(delta, delta);
                (i != n
                    && e.hp > 0
                    && e.marked == 0
                    && d2 <= 59. * 59.
                    && line_clear(&self.layout.cover, from, pos))
                .then_some((d2, pos))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
        else {
            return false;
        };
        let (dx, dy) = delta(to, from);
        let d = unit(dx, dy);
        p.heading = d;
        (p.vx, p.vy) = mul(d, p.speed);
        p.motion = Motion::Normal;
        p.hit_mask |= super::hit_bit(n);
        p.age = p.age.min(29);
        p.pair = None;
        p.subshot = true;
        self.enemies[n].marked = 0;
        self.effect(from.0, from.1, 8., 13, 2);
        true
    }
    pub(super) fn wave_l_catch(&mut self, p: &mut Shot) {
        if p.motion != Motion::CatchFlight
            || self.active_gun_id() != 124
            || self.active_melee_tool().is_some()
            || p.elapsed < 7
            || near(p.origin, (p.x, p.y), 12.)
        {
            return;
        }
        let d = self.ranged_l.manual;
        let at = (p.x, p.y);
        let hero = (self.px, self.py);
        if d == (0., 0.)
            || dot(d, p.heading) > 0.85
            || !near(at, hero, 8.)
            || !line_clear(&self.layout.cover, at, hero)
            || !line_clear(&self.layout.cover, at, plus(at, mul(d, p.speed)))
        {
            return;
        }
        p.heading = d;
        (p.vx, p.vy) = mul(d, 5.2);
        p.speed = 5.2;
        p.age = p.age.min(30);
        p.motion = Motion::Normal;
        self.effect(at.0, at.1, 8., 12, 6);
    }
    pub(super) fn wave_l_steam(&mut self, p: &Shot, next: Pos) -> bool {
        if p.hostile || p.motion != Motion::SteamSample {
            return false;
        }
        let from = (p.x, p.y);
        let Some((n, h)) = self.hazards.iter().enumerate().find(|(_, h)| {
            let at = (h.x, h.y);
            h.kind == STEAM
                && h.warn == 0
                && h.active >= 13
                && near(nearest(from, next, at), at, 10.)
                && line_clear(&self.layout.cover, from, at)
        }) else {
            return false;
        };
        let at = (h.x, h.y);
        if self.ranged_l.sampled == Some(at) {
            return true;
        }
        self.hazards[n].active -= 12;
        self.ranged_l.sampled = Some(at);
        for d in [-0.86, 0.86] {
            let dir = super::rotate(p.heading, d);
            let m = plus(from, mul(dir, 5.));
            if !inside(m) || !line_clear(&self.layout.cover, from, m) {
                continue;
            }
            let i = self.shots.len();
            self.friendly(m.0, m.1, dir, Stats::default(), true, false, 0);
            if let Some(q) = self.shots.get_mut(i) {
                q.age = q.age.min(23);
            }
        }
        self.effect(from.0, from.1, 10., 14, 6);
        true
    }
}
