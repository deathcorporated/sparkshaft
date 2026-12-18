// SPDX-License-Identifier: GPL-3.0-only
//! Hand-authored launch rhythm and path tools. Creative alternate firing
//! patterns use real shot/position state and ordinary cover and enemy rules.
use super::ranged_wave_g::line_clear;
use super::{Motion, Run, Shot, Stats, unit};
type Pos = (f32, f32);
pub const FIRST: usize = 158;
pub const LAST: usize = 165;
pub fn milestone_model(depth: usize) -> Option<u16> {
    match depth {
        31 => Some(159),
        32 => Some(161),
        _ => None,
    }
}
pub(super) fn controlled(m: Motion) -> bool {
    matches!(
        m,
        Motion::CycleTriplet
            | Motion::FollowMuzzle
            | Motion::EllipseRail
            | Motion::TrailingWake
            | Motion::ImpactFan
            | Motion::CrossCurrent
            | Motion::SpeedSwap
            | Motion::SightOnly
    )
}
#[derive(Clone, Copy)]
struct Follow {
    old: Pos,
    dir: Pos,
    stats: Stats,
    frame: usize,
    ttl: u8,
}
#[derive(Default)]
pub(super) struct Kit {
    cycle: u8,
    follow: Option<Follow>,
    manual: Pos,
    foe_before: Vec<Pos>,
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
fn sq(a: Pos, b: Pos) -> f32 {
    let p = delta(a, b);
    dot(p, p)
}
fn inside((x, y): Pos) -> bool {
    (super::X.0..=super::X.1).contains(&x) && (super::Y.0..=super::Y.1).contains(&y)
}
fn nearest(a: Pos, b: Pos, p: Pos) -> Pos {
    let v = delta(b, a);
    let len = dot(v, v);
    let t = if len > 0.001 {
        (dot(delta(p, a), v) / len).clamp(0., 1.)
    } else {
        0.
    };
    plus(a, mult(v, t))
}
fn tail(p: &Shot) -> (Pos, Pos) {
    let at = (p.x, p.y);
    (
        delta(at, mult(p.heading, 19.)),
        delta(at, mult(p.heading, 5.)),
    )
}
impl Run {
    pub fn cadence_next(&self) -> Option<u8> {
        (self.active_gun_id() == 158).then_some(self.ranged_q.cycle + 1)
    }
    pub fn cadence_follow(&self) -> Option<(Pos, u8)> {
        self.ranged_q.follow.map(|f| (f.old, f.ttl))
    }
    pub fn cadence_tails(&self) -> impl Iterator<Item = (Pos, Pos)> + '_ {
        self.shots.iter().filter_map(|p| {
            if p.motion != Motion::TrailingWake || p.elapsed < 5 {
                return None;
            }
            let (a, b) = tail(p);
            line_clear(&self.layout.cover, a, b).then_some((a, b))
        })
    }
    pub fn cadence_sight(&self) -> impl Iterator<Item = (Pos, bool)> + '_ {
        self.shots.iter().filter_map(|p| {
            (p.motion == Motion::SightOnly).then(|| ((p.x, p.y), self.wave_q_sight(p)))
        })
    }
    pub(super) fn wave_q_cycle(
        &mut self,
        gun: usize,
        echo: bool,
    ) -> Option<&'static [(f32, u8, Motion)]> {
        if gun != 158 || echo {
            return None;
        }
        let n = self.ranged_q.cycle;
        self.ranged_q.cycle = (n + 1) % 3;
        Some(match n {
            0 => &[(0., 0, Motion::Pierce)],
            1 => &[(-0.29, 0, Motion::Reflect), (0.29, 0, Motion::Reflect)],
            _ => &[(0., 0, Motion::TimedPulse), (0., 7, Motion::Normal)],
        })
    }
    pub(super) fn wave_q_place_follow(
        &mut self,
        gun: usize,
        echo: bool,
        old: Pos,
        dir: Pos,
        s: Stats,
        frame: usize,
    ) {
        if gun == 159 && !echo {
            self.ranged_q.follow = Some(Follow {
                old,
                dir,
                stats: s,
                frame,
                ttl: 9,
            });
        }
    }
    pub(super) fn wave_q_follow(&mut self, manual: Pos) {
        self.ranged_q.manual = manual;
        let Some(mut f) = self.ranged_q.follow.take() else {
            return;
        };
        if self.active_gun_id() != 159 || self.active_melee_tool().is_some() {
            return;
        }
        f.ttl -= 1;
        if f.ttl > 0 {
            self.ranged_q.follow = Some(f);
            return;
        }
        let at = (self.px, self.py);
        if sq(f.old, at) < 7. * 7.
            || !line_clear(&self.layout.cover, f.old, at)
            || !line_clear(&self.layout.cover, at, plus(at, mult(f.dir, 6.)))
        {
            return;
        }
        let n = self.shots.len();
        self.friendly(at.0, at.1, f.dir, f.stats, true, false, f.frame);
        if let Some(p) = self.shots.get_mut(n) {
            p.ghost = false;
            p.age = p.age.min(42);
        }
        self.effect(at.0, at.1, 7., 12, 6);
    }
    pub(super) fn wave_q_ellipse(&self, p: &mut Shot) -> bool {
        if p.motion != Motion::EllipseRail {
            return true;
        }
        if p.elapsed >= 43 {
            p.motion = Motion::Normal;
            (p.vx, p.vy) = mult(p.heading, p.speed);
            return true;
        }
        let phase = f32::from(p.elapsed) * 0.1496;
        let (s, c) = phase.sin_cos();
        let f = p.heading;
        let side = (-f.1, f.0);
        let at = plus(p.origin, plus(mult(f, 19. * (1. - c)), mult(side, 12. * s)));
        if !inside(at) || !line_clear(&self.layout.cover, (p.x, p.y), at) {
            return false;
        }
        (p.vx, p.vy) = delta(at, (p.x, p.y));
        true
    }
    pub(super) fn wave_q_wake(&mut self, p: &mut Shot) {
        if p.motion != Motion::TrailingWake || p.elapsed < 5 {
            return;
        }
        let (a, b) = tail(p);
        if !inside(a) || !line_clear(&self.layout.cover, a, (p.x, p.y)) {
            return;
        }
        let slots = self
            .enemies
            .iter()
            .enumerate()
            .filter_map(|(n, e)| {
                let at = (e.x, e.y);
                let q = nearest(a, b, at);
                (e.hp > 0
                    && p.hit_mask & super::hit_bit(n) == 0
                    && sq(q, at) <= (e.radius() + 1.).powi(2)
                    && line_clear(&self.layout.cover, q, at))
                .then_some((n, q))
            })
            .collect::<Vec<_>>();
        let saved = (p.x, p.y);
        for (n, at) in slots {
            (p.x, p.y) = at;
            self.impact(p, n, p.stats.unwrap_or_default());
            p.hit_mask |= super::hit_bit(n);
        }
        (p.x, p.y) = saved;
    }
    pub(super) fn wave_q_impact_fan(&mut self, p: &Shot, n: usize) -> bool {
        if p.motion != Motion::ImpactFan {
            return false;
        }
        let at = (p.x, p.y);
        let dir = self.ranged_q.manual;
        let dir = if dir == (0., 0.) { p.heading } else { dir };
        for a in [-0.33, 0., 0.33] {
            let d = super::rotate(dir, a);
            if line_clear(&self.layout.cover, at, plus(at, mult(d, 6.))) {
                let idx = self.shots.len();
                self.friendly(at.0, at.1, d, Stats::default(), true, false, p.frame);
                if let Some(q) = self.shots.get_mut(idx) {
                    q.hit_mask |= super::hit_bit(n);
                    q.age = q.age.min(32);
                }
            }
        }
        self.effect(at.0, at.1, 9., 14, 6);
        true
    }
    pub(super) fn wave_q_foe_snapshot(&mut self) {
        self.ranged_q.foe_before.clear();
        if self
            .shots
            .iter()
            .any(|s| s.motion == Motion::CrossCurrent && s.age != 0)
        {
            self.ranged_q
                .foe_before
                .extend(self.enemies.iter().map(|e| (e.x, e.y)));
        }
    }
    pub(super) fn wave_q_cross(&mut self, p: &mut Shot) {
        if p.motion != Motion::CrossCurrent {
            return;
        }
        let from = (p.x, p.y);
        let next = plus(from, (p.vx, p.vy));
        let side = (-p.heading.1, p.heading.0);
        let Some((_, target)) = self
            .enemies
            .iter()
            .zip(&self.ranged_q.foe_before)
            .filter_map(|(e, &old)| {
                let at = (e.x, e.y);
                let l = dot(delta(old, from), side);
                let r = dot(delta(at, next), side);
                let d = sq(at, from);
                let ahead = plus(at, mult(delta(at, old), 8.));
                (e.hp > 0
                    && l * r < 0.
                    && (l - r).abs() > 0.2
                    && d <= 29. * 29.
                    && sq(at, nearest(from, next, at)) > (e.radius() + 1.).powi(2)
                    && dot(delta(at, from), p.heading) > 3.
                    && inside(ahead)
                    && line_clear(&self.layout.cover, from, at)
                    && line_clear(&self.layout.cover, from, ahead))
                .then_some((d, ahead))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
        else {
            return;
        };
        let v = delta(target, from);
        let d = unit(v.0, v.1);
        if dot(d, p.heading) > 0.992 {
            return;
        }
        p.heading = d;
        (p.vx, p.vy) = mult(d, p.speed);
        p.motion = Motion::Normal;
        p.age = p.age.min(31);
        self.effect(from.0, from.1, 7., 12, 6);
    }
    pub(super) fn wave_q_swap_speed(&mut self, shots: &mut [Shot]) {
        for i in 0..shots.len() {
            let q = &shots[i];
            if q.hostile || q.motion != Motion::SpeedSwap || q.age == 0 {
                continue;
            }
            let p = (q.x, q.y);
            let Some(j) = shots.iter().enumerate().position(|(j, r)| {
                j != i
                    && !r.hostile
                    && r.age > 0
                    && !r.subshot
                    && r.motion == Motion::Normal
                    && r.frame != q.frame
                    && (r.speed - q.speed).abs() > 0.4
                    && sq(p, (r.x, r.y)) <= 12. * 12.
                    && line_clear(&self.layout.cover, p, (r.x, r.y))
            }) else {
                continue;
            };
            let (a, b) = (shots[i].speed, shots[j].speed);
            shots[i].speed = b;
            let (x, y) = mult(shots[i].heading, b);
            shots[i].vx = x;
            shots[i].vy = y;
            shots[i].motion = Motion::Normal;
            shots[j].speed = a;
            let (x, y) = mult(shots[j].heading, a);
            shots[j].vx = x;
            shots[j].vy = y;
            shots[j].motion = Motion::SpeedTagged;
            self.effect(p.0, p.1, 7., 13, 6);
        }
    }
    pub(super) fn wave_q_sight(&self, p: &Shot) -> bool {
        p.motion != Motion::SightOnly
            || line_clear(&self.layout.cover, (self.px, self.py), (p.x, p.y))
    }
}
