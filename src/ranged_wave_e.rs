// SPDX-License-Identifier: GPL-3.0-only
//! Deliberate signal tools: one event gates each action. All routing remains
//! physical and transient, never a save resource or a recursively generated hit.
use super::arena_props::{BARREL, VALVE, VENT};
use super::{Input, MAX_SHOTS, Motion, Run, Shot, dist2, line_clear, rotate, unit};
pub const FIRST: usize = 62;
pub const LAST: usize = 69;
pub const VENT_CALL: usize = 64;
pub const BEAT: usize = 65;
const HOLD: u8 = 12;
const OPEN: u64 = 28;
const CLOSE: u64 = 42;
type Pos = (f32, f32);

pub fn milestone_model(depth: usize) -> Option<u16> {
    match depth {
        21 => Some(VENT_CALL as u16),
        28 => Some(BEAT as u16),
        _ => None,
    }
}

pub(super) fn controlled(m: Motion) -> bool {
    matches!(
        m,
        Motion::Overtone
            | Motion::Countervoice
            | Motion::VentCall
            | Motion::Beat
            | Motion::Dampen
            | Motion::Conductor
            | Motion::Disarm
            | Motion::Unison
    )
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BeatPhase {
    Before,
    Open,
}
#[derive(Clone, Copy, Debug)]
pub struct BeatMarker {
    pub pos: Pos,
    pub phase: BeatPhase,
    pub ticks: u64,
}
#[derive(Default)]
pub(super) struct Kit {
    tick: u64,
    held: bool,
    pressed: bool,
    spell: Option<(Pos, u64)>,
    recording: Option<(Pos, u64)>,
    suspended: Option<(Shot, u8)>,
    redirected: u64,
}

fn distance(a: Pos, b: Pos) -> f32 {
    dist2(a.0 - b.0, a.1 - b.1)
}
fn meeting(a: &Shot, b: &Shot) -> (f32, Pos, Pos) {
    let d = (a.x - b.x, a.y - b.y);
    let dv = (a.vx - b.vx, a.vy - b.vy);
    let sq = dist2(dv.0, dv.1);
    let t = if sq > 0.001 {
        (-(d.0 * dv.0 + d.1 * dv.1) / sq).clamp(0., 1.)
    } else {
        0.
    };
    let p = (a.x + t * a.vx, a.y + t * a.vy);
    let q = (b.x + t * b.vx, b.y + t * b.vy);
    (distance(p, q), p, q)
}
fn touches(a: &Shot, next: Pos, at: Pos) -> Option<f32> {
    let d = (next.0 - a.x, next.1 - a.y);
    let sq = dist2(d.0, d.1);
    let t = if sq > 0.001 {
        (((at.0 - a.x) * d.0 + (at.1 - a.y) * d.1) / sq).clamp(0., 1.)
    } else {
        0.
    };
    (distance((a.x + t * d.0, a.y + t * d.1), at) <= 7. * 7.).then_some(t)
}

impl Run {
    pub fn signal_beat(&self) -> Option<BeatMarker> {
        let (pos, at) = self.ranged_e.recording?;
        let age = self.ranged_e.tick.saturating_sub(at);
        if age > CLOSE {
            return None;
        }
        let (phase, ticks) = if age < OPEN {
            (BeatPhase::Before, OPEN - age)
        } else {
            (BeatPhase::Open, CLOSE - age)
        };
        Some(BeatMarker { pos, phase, ticks })
    }
    pub fn signal_suspended(&self) -> Option<(Pos, u8)> {
        self.ranged_e
            .suspended
            .as_ref()
            .map(|(p, left)| ((p.x, p.y), *left))
    }
    pub fn signal_spell_direction(&self) -> Option<Pos> {
        self.ranged_e
            .spell
            .filter(|&(_, until)| until >= self.ranged_e.tick)
            .map(|(d, _)| d)
    }
    pub(super) fn wave_e_tick(&mut self, i: Input) {
        let k = &mut self.ranged_e;
        k.tick = k.tick.saturating_add(1);
        k.pressed = i.fire && !k.held;
        k.held = i.fire;
        if k.redirected != 0 {
            for (n, e) in self.enemies.iter().take(64).enumerate() {
                if e.windup == 0 || e.hp <= 0 {
                    k.redirected &= !super::hit_bit(n);
                }
            }
        }
        if let Some((p, left)) = k.suspended.take() {
            if left <= 1 {
                self.push_shot(p);
            } else {
                self.ranged_e.suspended = Some((p, left - 1));
            }
        }
    }
    pub(super) fn wave_e_shot_limit(&self) -> usize {
        MAX_SHOTS - usize::from(self.ranged_e.suspended.is_some())
    }
    pub(super) fn wave_e_remember_spell(&mut self, dir: Pos) {
        if self.active_gun_id() == 63 && self.active_melee_tool().is_none() && dir != (0., 0.) {
            self.ranged_e.spell = Some((dir, self.ranged_e.tick.saturating_add(60)));
        }
    }
    pub(super) fn wave_e_launch(&mut self, gun: usize, echo: bool, mut aim: Pos) -> (Pos, Pos) {
        let here = (self.px, self.py);
        if echo {
            return (here, aim);
        }
        if gun == 63 {
            if let Some((dir, until)) = self.ranged_e.spell.take()
                && until >= self.ranged_e.tick
            {
                aim = dir;
            }
        } else if gun == BEAT {
            let old = self.signal_beat();
            if self.ranged_e.pressed
                && let Some(mark) = old
                && mark.phase == BeatPhase::Open
                && distance(mark.pos, here) >= 10. * 10.
                && line_clear(&self.layout.cover, here, mark.pos)
            {
                self.ranged_e.recording = None;
                self.effect(mark.pos.0, mark.pos.1, 10., 14, 2);
                return (mark.pos, aim);
            }
            self.ranged_e.recording = Some((here, self.ranged_e.tick));
        }
        (here, aim)
    }
    pub(super) fn wave_e_prop(&mut self, p: &Shot, next: Pos) -> bool {
        if p.hostile || !matches!(p.motion, Motion::VentCall | Motion::Disarm) {
            return false;
        }
        let here = (p.x, p.y);
        let Some((_, n)) = self
            .props
            .iter()
            .enumerate()
            .filter_map(|(i, f)| {
                let at = (f.x, f.y);
                let fit = if p.motion == Motion::VentCall {
                    f.kind == VENT && f.fuse == 0
                } else {
                    (f.kind == BARREL || f.kind == VALVE) && f.fuse > 0
                };
                let time = touches(p, next, at)?;
                (fit && !f.spent && line_clear(&self.layout.cover, here, at)).then_some((time, i))
            })
            .min_by(|(a, _), (b, _)| a.total_cmp(b))
        else {
            return false;
        };
        let at = (self.props[n].x, self.props[n].y);
        if p.motion == Motion::VentCall {
            if !self.ignite_vent(n) {
                return false;
            }
        } else {
            self.props[n].fuse = 0;
            self.props[n].spent = true;
        }
        self.effect(at.0, at.1, 10., 12, 2);
        true
    }
    pub(super) fn wave_e_landed(&mut self, p: &Shot, n: usize, mark_before: u16) {
        if self.enemies[n].hp <= 0 {
            return;
        }
        let e = &self.enemies[n];
        let at = (e.x, e.y);
        if !line_clear(&self.layout.cover, (self.px, self.py), at) {
            return;
        }
        match p.motion {
            Motion::Overtone if mark_before > 0 => {
                let next = self
                    .enemies
                    .iter()
                    .enumerate()
                    .filter(|(i, e)| {
                        *i != n
                            && e.hp > 0
                            && e.marked == 0
                            && distance(at, (e.x, e.y)) <= 70. * 70.
                            && line_clear(&self.layout.cover, at, (e.x, e.y))
                            && line_clear(&self.layout.cover, (self.px, self.py), (e.x, e.y))
                    })
                    .min_by(|(_, a), (_, b)| {
                        distance(at, (a.x, a.y)).total_cmp(&distance(at, (b.x, b.y)))
                    })
                    .map(|(i, _)| i);
                if let Some(target) = next {
                    self.enemies[n].marked = 0;
                    let e = &mut self.enemies[target];
                    e.marked = mark_before;
                    let pos = (e.x, e.y);
                    self.effect(pos.0, pos.1, 11., 13, 2);
                }
            }
            Motion::Conductor
                if e.kind < 4
                    && e.windup > 0
                    && self.ranged_e.redirected & super::hit_bit(n) == 0 =>
            {
                let old = e.attack_dir;
                if old != (0., 0.) {
                    let cross = old.0 * p.vy - old.1 * p.vx;
                    let dir = rotate(old, if cross >= 0. { 1.15 } else { -1.15 });
                    self.enemies[n].attack_dir = dir;
                    self.ranged_e.redirected |= super::hit_bit(n);
                    self.effect(at.0, at.1, 8., 11, 2);
                }
            }
            _ => {}
        }
    }
    pub(super) fn wave_e_collisions(&mut self, shots: &mut Vec<Shot>) {
        if self.ranged_e.suspended.is_none() {
            let capture = shots.iter().enumerate().find_map(|(i, a)| {
                if a.hostile || a.age == 0 || a.motion != Motion::Dampen {
                    return None;
                }
                let j = shots.iter().position(|b| {
                    if !b.hostile
                        || b.age <= u16::from(HOLD)
                        || b.motion == Motion::Released
                        || a.vx * b.vx + a.vy * b.vy >= 0.
                    {
                        return false;
                    }
                    let (gap, p, q) = meeting(a, b);
                    gap <= 4. * 4.
                        && line_clear(&self.layout.cover, (a.x, a.y), p)
                        && line_clear(&self.layout.cover, (b.x, b.y), q)
                        && line_clear(&self.layout.cover, p, q)
                })?;
                Some((i, j))
            });
            if let Some((i, j)) = capture {
                shots[i].age = 0;
                let mut held = shots.remove(j);
                held.age -= u16::from(HOLD);
                held.motion = Motion::Released;
                self.effect(held.x, held.y, 8., 13, 2);
                self.ranged_e.suspended = Some((held, HOLD));
            }
        }
        for i in 0..shots.len() {
            let a = &shots[i];
            if a.hostile || a.age == 0 || a.motion != Motion::Unison {
                continue;
            }
            let candidate = shots.iter().position(|b| {
                if b.hostile
                    || b.age == 0
                    || b.motion != Motion::Normal
                    || !b.subshot && b.stats.is_none()
                {
                    return false;
                }
                let cross = a.heading.0 * b.heading.1 - a.heading.1 * b.heading.0;
                if cross.abs() < 0.34 {
                    return false;
                }
                let (gap, p, q) = meeting(a, b);
                let after = (b.x + a.heading.0 * b.speed, b.y + a.heading.1 * b.speed);
                gap <= 4. * 4.
                    && line_clear(&self.layout.cover, (a.x, a.y), p)
                    && line_clear(&self.layout.cover, (b.x, b.y), q)
                    && line_clear(&self.layout.cover, p, q)
                    && line_clear(&self.layout.cover, (b.x, b.y), after)
            });
            let Some(j) = candidate else {
                continue;
            };
            let dir = unit(a.heading.0, a.heading.1);
            shots[i].age = 0;
            let b = &mut shots[j];
            (b.vx, b.vy) = (dir.0 * b.speed, dir.1 * b.speed);
            b.heading = dir;
            b.motion = Motion::United;
            b.pair = None;
            b.subshot = true;
            self.effect(b.x, b.y, 7., 11, 2);
        }
    }
}
