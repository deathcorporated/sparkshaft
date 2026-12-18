// SPDX-License-Identifier: GPL-3.0-only
//! Counterpressure tools. All inputs use actual motion, timed warnings, or
//! confirmed contact; no damage/stamina bonuses are added to existing models.
use super::{Motion, PLAYER_R, Run, Shot, Stats, blocked, guardian, move_body, unit};
use super::{arena_difficulty::RUBBLE, ranged_wave_g::line_clear};
type Pos = (f32, f32);
pub const FIRST: usize = 102;
pub const LAST: usize = 109;
const PARRY: usize = 106;
const PIVOT: usize = 108;
pub fn milestone_model(depth: usize) -> Option<u16> {
    match depth {
        13 => Some(102),
        41 => Some(108),
        _ => None,
    }
}
pub(super) fn controlled(m: Motion) -> bool {
    matches!(
        m,
        Motion::SplayGap
            | Motion::WarningShift
            | Motion::LureUpdate
            | Motion::DashPad
            | Motion::ParryLoad
            | Motion::RewindBolt
            | Motion::TurnCock
            | Motion::ConvertBolt
    )
}
#[derive(Clone, Copy, Debug)]
pub struct Pad {
    pub at: Pos,
    pub normal: Pos,
    pub ttl: u8,
}
#[derive(Default)]
pub(super) struct Kit {
    pad: Option<Pad>,
    parry: Option<(Pos, u8)>,
    shifted: Option<Pos>,
    manual: Pos,
}
fn plus(a: Pos, b: Pos) -> Pos {
    (a.0 + b.0, a.1 + b.1)
}
fn diff(a: Pos, b: Pos) -> Pos {
    (a.0 - b.0, a.1 - b.1)
}
fn mult(a: Pos, n: f32) -> Pos {
    (a.0 * n, a.1 * n)
}
fn dot(a: Pos, b: Pos) -> f32 {
    a.0 * b.0 + a.1 * b.1
}
fn inside((x, y): Pos) -> bool {
    (super::X.0..=super::X.1).contains(&x) && (super::Y.0..=super::Y.1).contains(&y)
}
fn cross(a: Pos, b: Pos, at: Pos, r: f32) -> Option<f32> {
    let d = diff(b, a);
    let sq = dot(d, d);
    let t = if sq > 0.001 {
        (dot(diff(at, a), d) / sq).clamp(0., 1.)
    } else {
        0.
    };
    let v = diff(plus(a, mult(d, t)), at);
    (dot(v, v) <= r * r).then_some(t)
}

impl Run {
    pub fn pressure_pad(&self) -> Option<Pad> {
        self.ranged_j.pad
    }
    pub fn pressure_parry(&self) -> Option<u8> {
        self.ranged_j.parry.map(|r| r.1)
    }
    pub fn pressure_warning(&self) -> Option<Pos> {
        self.ranged_j.shifted
    }
    pub fn pressure_pivot(&self) -> Option<(Pos, Pos, u16)> {
        self.shots
            .iter()
            .find(|p| p.motion == Motion::TurnCock && !p.hostile && p.age > 0)
            .map(|p| ((p.x, p.y), p.heading, p.elapsed))
    }
    pub(super) fn wave_j_tick(&mut self, manual: Pos) {
        let k = &mut self.ranged_j;
        k.manual = manual;
        k.pad = k.pad.and_then(|mut p| {
            p.ttl -= 1;
            (p.ttl > 0).then_some(p)
        });
        k.parry = k.parry.and_then(|(d, t)| (t > 1).then_some((d, t - 1)));
        k.shifted = k.shifted.filter(|&p| {
            self.hazards
                .iter()
                .any(|h| h.kind == RUBBLE && h.warn > 0 && (h.x, h.y) == p)
        });
    }
    pub(super) fn wave_j_bank(&mut self, dir: Pos) -> bool {
        if self.active_gun_id() != PARRY || self.ranged_j.parry.is_some() {
            return false;
        }
        self.ranged_j.parry = Some((dir, 76));
        true
    }
    pub(super) fn wave_j_cancel_pending(&mut self) {
        self.shots.retain(|s| s.motion != Motion::TurnCock);
    }
    pub(super) fn wave_j_can_fire(&self, gun: usize) -> bool {
        match gun {
            PARRY => self.ranged_j.parry.is_some(),
            PIVOT => self.pressure_pivot().is_none(),
            _ => true,
        }
    }
    pub(super) fn wave_j_parry_aim(&mut self, gun: usize) -> Option<Pos> {
        if gun != PARRY {
            return None;
        }
        self.ranged_j.parry.take().map(|(d, _)| d)
    }
    pub(super) fn wave_j_cover_pad(&mut self, p: &Shot, cx: bool, cy: bool, corner: bool) -> bool {
        if p.motion != Motion::DashPad {
            return false;
        }
        if !corner && cx != cy {
            let n = if cx {
                (-p.heading.0.signum(), 0.)
            } else {
                (0., -p.heading.1.signum())
            };
            self.ranged_j.pad = Some(Pad {
                at: (p.x, p.y),
                normal: n,
                ttl: 100,
            });
        }
        true
    }
    pub(super) fn wave_j_slide(&mut self, before: Pos, step: Pos) {
        let Some(p) = self.ranged_j.pad else {
            return;
        };
        let here = (self.px, self.py);
        let d = diff(here, p.at);
        let actual = diff(here, before);
        // This is a paid dodge that really collided, not an automatic dash.
        if self.dodge == 0
            || dot(d, d) > 19. * 19.
            || dot(step, p.normal) > -1.8
            || dot(actual, p.normal) <= dot(step, p.normal) + 1.2
            || !blocked(
                &self.layout.cover,
                before.0 + step.0,
                before.1 + step.1,
                PLAYER_R,
            )
            || !line_clear(&self.layout.cover, here, p.at)
        {
            return;
        }
        let t = (-p.normal.1, p.normal.0);
        let manual = dot(t, self.ranged_j.manual);
        if manual.abs() < 0.5 {
            return;
        }
        let to = mult(t, manual.signum() * 6.);
        move_body(
            &self.layout.cover,
            &mut self.px,
            &mut self.py,
            to.0,
            to.1,
            PLAYER_R,
        );
        if here != (self.px, self.py) {
            self.ranged_j.pad = None;
            self.effect(here.0, here.1, 8., 14, 6);
        }
    }
    pub(super) fn wave_j_pivot(&mut self, p: &mut Shot) -> bool {
        if p.motion != Motion::TurnCock {
            return true;
        }
        if self.active_gun_id() != PIVOT || self.active_melee_tool().is_some() {
            return false;
        }
        if p.elapsed < 13 {
            (p.vx, p.vy) = (0., 0.);
            return true;
        }
        let d = self.ranged_j.manual;
        if d == (0., 0.)
            || dot(d, p.heading) > 0.1
            || !line_clear(
                &self.layout.cover,
                (p.x, p.y),
                plus((p.x, p.y), mult(d, p.speed)),
            )
        {
            return false;
        }
        p.heading = d;
        (p.vx, p.vy) = mult(d, p.speed);
        p.motion = Motion::Normal;
        p.age = p.age.min(36);
        self.effect(p.x, p.y, 8., 12, 2);
        true
    }
    pub(super) fn wave_j_warning(&mut self, p: &Shot, next: Pos) -> bool {
        if p.hostile || p.motion != Motion::WarningShift {
            return false;
        }
        let from = (p.x, p.y);
        let Some((n, _)) = self
            .hazards
            .iter()
            .enumerate()
            .filter_map(|(n, h)| {
                let at = (h.x, h.y);
                (h.kind == RUBBLE && h.warn > 0 && line_clear(&self.layout.cover, from, at))
                    .then(|| cross(from, next, at, 9.))
                    .flatten()
                    .map(|t| (n, t))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
        else {
            return false;
        };
        let h = self.hazards[n];
        let at = (h.x, h.y);
        if self.ranged_j.shifted == Some(at) {
            return true;
        }
        let shift = mult((-p.heading.1, p.heading.0), 15.);
        let to = plus(at, shift);
        if inside(to)
            && !blocked(&self.layout.cover, to.0, to.1, 6.)
            && line_clear(&self.layout.cover, at, to)
        {
            (self.hazards[n].x, self.hazards[n].y) = to;
            self.ranged_j.shifted = Some(to);
            self.effect(to.0, to.1, 8., 13, 3);
        }
        true
    }
    pub(super) fn wave_j_lure(&mut self, p: &Shot, next: Pos) -> bool {
        if p.hostile || p.motion != Motion::LureUpdate {
            return false;
        }
        let Some((_, m)) = self.positional_lure() else {
            return false;
        };
        let from = (p.x, p.y);
        if cross(from, next, m.at, 8.).is_none() || !line_clear(&self.layout.cover, from, m.at) {
            return false;
        }
        let to = plus(m.at, mult(p.heading, 20.));
        if inside(to) && self.retarget_positional_lure(to, p.heading) {
            self.effect(to.0, to.1, 7., 13, 2);
        }
        true
    }
    pub(super) fn wave_j_gap(&mut self, p: &Shot, next: Pos) -> bool {
        if p.hostile || p.motion != Motion::SplayGap {
            return false;
        }
        let from = (p.x, p.y);
        for (a, u) in self.enemies.iter().enumerate() {
            if u.hp <= 0 || guardian(u.kind) || u.lunge > 0 {
                continue;
            }
            for (b, v) in self.enemies.iter().enumerate().skip(a + 1) {
                if v.hp <= 0 || guardian(v.kind) || v.lunge > 0 {
                    continue;
                }
                let (left, right) = ((u.x, u.y), (v.x, v.y));
                let span = diff(left, right);
                let width = dot(span, span);
                if !(18. * 18. ..=41. * 41.).contains(&width) {
                    continue;
                }
                let m = mult(plus(left, right), 0.5);
                if cross(from, next, m, 4.).is_none()
                    || !line_clear(&self.layout.cover, from, m)
                    || !line_clear(&self.layout.cover, m, left)
                    || !line_clear(&self.layout.cover, m, right)
                {
                    continue;
                }
                let away = unit(span.0, span.1);
                let mut x = left;
                let mut y = right;
                move_body(
                    &self.layout.cover,
                    &mut x.0,
                    &mut x.1,
                    away.0 * 8.,
                    away.1 * 8.,
                    u.radius(),
                );
                move_body(
                    &self.layout.cover,
                    &mut y.0,
                    &mut y.1,
                    -away.0 * 8.,
                    -away.1 * 8.,
                    v.radius(),
                );
                if x == left || y == right {
                    continue;
                }
                (self.enemies[a].x, self.enemies[a].y) = x;
                (self.enemies[b].x, self.enemies[b].y) = y;
                self.effect(m.0, m.1, 11., 15, 2);
                return true;
            }
        }
        false
    }
    pub(super) fn wave_j_intercept(&mut self, shots: &mut [Shot]) {
        for i in 0..shots.len() {
            let a = &shots[i];
            if a.hostile
                || a.age == 0
                || !matches!(a.motion, Motion::RewindBolt | Motion::ConvertBolt)
            {
                continue;
            }
            let rewind = a.motion == Motion::RewindBolt;
            if !rewind && self.stamina < 16. {
                continue;
            }
            let Some((n, at, back)) = shots.iter().enumerate().find_map(|(n, b)| {
                if !b.hostile || b.age == 0 || b.motion != Motion::Normal {
                    return None;
                }
                let p = (a.x, a.y);
                let q = (b.x, b.y);
                let d = (b.vx, b.vy);
                let v = diff((a.vx, a.vy), d);
                let rel = diff(p, q);
                let sq = dot(v, v);
                let t = if sq > 0.00001 {
                    (-dot(rel, v) / sq).clamp(0., 1.)
                } else {
                    0.
                };
                let (x, y) = (plus(p, mult((a.vx, a.vy), t)), plus(q, mult(d, t)));
                let gap = diff(x, y);
                if dot(gap, gap) > 4. * 4.
                    || !inside(x)
                    || !inside(y)
                    || !line_clear(&self.layout.cover, p, x)
                    || !line_clear(&self.layout.cover, q, y)
                    || !line_clear(&self.layout.cover, x, y)
                {
                    return None;
                }
                let back = plus(q, mult(d, -4.));
                let along = diff(q, b.origin);
                let skew = along.0 * d.1 - along.1 * d.0;
                if rewind
                    && (b.elapsed < 4
                        || b.bounced
                        || b.ghost
                        || skew.abs() > 1.
                        || dot(along, d) < dot(d, d) * 4.
                        || !inside(back)
                        || !line_clear(&self.layout.cover, back, q))
                {
                    return None;
                }
                Some((n, x, back))
            }) else {
                continue;
            };
            let p = &mut shots[n];
            if rewind {
                (p.x, p.y) = back;
                p.motion = Motion::Rewound;
            } else {
                self.stamina -= 16.;
                self.stamina_delay = self.stamina_delay.max(22);
                p.hostile = false;
                p.motion = Motion::Converted;
                p.stats = Some(Stats::default());
                p.subshot = true;
                p.pair = None;
                p.charge = false;
                p.ghost = false;
                p.bounce = 0;
                p.pierce = 0;
                p.age = p.age.min(25);
            }
            shots[i].age = 0;
            self.effect(at.0, at.1, 10., 13, 6);
        }
    }
}
