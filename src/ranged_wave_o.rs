// SPDX-License-Identifier: GPL-3.0-only
//! Directional arena tools tied to actual artifact events, collisions and
//! travelled paths. None alters persistent gear, hitpoints or difficulty.
use super::ranged_wave_g::line_clear;
use super::{Motion, Run, STAMINA, Shot, Stats, guardian, unit};
type Pos = (f32, f32);
pub const FIRST: usize = 142;
pub const LAST: usize = 149;
pub fn milestone_model(depth: usize) -> Option<u16> {
    match depth {
        27 => Some(143),
        43 => Some(148),
        _ => None,
    }
}
pub(super) fn controlled(m: Motion) -> bool {
    matches!(
        m,
        Motion::CoalCarrier
            | Motion::SweepReply
            | Motion::FlankEcho
            | Motion::PerimeterArmed
            | Motion::ChokeGate
            | Motion::ThreatHunter
            | Motion::RearBoss
            | Motion::ReloadTurn
    )
}
#[derive(Clone, Copy, Debug)]
pub struct Cue {
    pub at: Pos,
    pub dir: Pos,
    pub ttl: u8,
}
#[derive(Default)]
pub(super) struct Kit {
    swept: Option<u8>,
    echo_start: Option<Pos>,
    gate: Option<Cue>,
    pickup: Option<Cue>,
    turn: Option<Pos>,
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
fn aged(c: Option<Cue>) -> Option<Cue> {
    c.and_then(|mut p| {
        p.ttl -= 1;
        (p.ttl > 0).then_some(p)
    })
}

impl Run {
    pub fn threshold_gate(&self) -> Option<Cue> {
        self.ranged_o.gate
    }
    pub fn threshold_prize(&self) -> Option<Cue> {
        self.ranged_o.pickup
    }
    pub fn threshold_sweep(&self) -> Option<u8> {
        self.ranged_o.swept
    }
    pub fn threshold_flank(&self) -> Option<Pos> {
        self.ranged_o.echo_start
    }
    pub(super) fn wave_o_tick(&mut self) {
        let k = &mut self.ranged_o;
        k.gate = aged(k.gate);
        k.pickup = aged(k.pickup);
        k.swept = k.swept.and_then(|t| (t > 1).then_some(t - 1));
        k.turn = None;
    }
    pub(super) fn wave_o_coal(&mut self, p: &mut Shot, n: usize) -> Option<bool> {
        if p.motion == Motion::LiveCoal {
            self.magic.reapply_coal(n, p.age, self.enemies[n].kind);
            self.effect(p.x, p.y, 8., 12, 4);
            return Some(false);
        }
        if p.motion != Motion::CoalCarrier || guardian(self.enemies[n].kind) {
            return None;
        }
        if let Some(t) = self.magic.reserve_coal(n) {
            p.motion = Motion::LiveCoal;
            p.age = p.age.min(t).min(54);
            p.hit_mask |= super::hit_bit(n);
            p.bounce = 0;
            p.pierce = 0;
            p.pair = None;
            p.subshot = true;
            self.effect(p.x, p.y, 8., 12, 4);
            return Some(true);
        }
        None
    }
    pub(super) fn wave_o_sweep_charge(&mut self) {
        if self.active_gun_id() == 143 && self.ranged_o.swept.is_none() {
            self.ranged_o.swept = Some(64);
        }
    }
    pub(super) fn wave_o_sweep_ports(&mut self, gun: usize, echo: bool) -> Option<(Pos, [Pos; 2])> {
        if gun != 143 || echo {
            return None;
        }
        self.ranged_o.swept?;
        let at = self.dodge_footprints[1]?;
        let dir = self.dodge_dir;
        let side = (-dir.1, dir.0);
        if side == (0., 0.) || !line_clear(&self.layout.cover, (self.px, self.py), at) {
            return None;
        }
        self.ranged_o.swept = None;
        Some((at, [side, mult(side, -1.)]))
    }
    pub(super) fn wave_o_arm_echo(&mut self) {
        let collected = self.active_gun_id() == 144;
        self.ranged_o.echo_start = collected.then_some((self.px, self.py));
    }
    pub(super) fn wave_o_shift_echo(&mut self, s: Stats) -> bool {
        let Some(origin) = self.ranged_o.echo_start.take() else {
            return false;
        };
        if self.active_gun_id() != 144 {
            return false;
        }
        let hero = (self.px, self.py);
        if near(hero, origin, 8.) || !line_clear(&self.layout.cover, hero, origin) {
            return false;
        }
        let travel = delta(hero, origin);
        let t = unit(-travel.1, travel.0);
        let d = if dot(t, self.aim) >= 0. {
            t
        } else {
            mult(t, -1.)
        };
        if !line_clear(&self.layout.cover, origin, plus(origin, mult(d, 6.))) {
            return false;
        }
        let n = self.shots.len();
        self.friendly(origin.0, origin.1, d, s, true, false, self.weapon);
        if let Some(p) = self.shots.get_mut(n) {
            p.ghost = false;
            p.age = p.age.min(37);
        }
        self.effect(origin.0, origin.1, 9., 14, 6);
        true
    }
    pub(super) fn wave_o_outer(&mut self, p: &mut Shot, x_wall: bool, y_wall: bool) -> bool {
        if p.hostile || (!x_wall && !y_wall) {
            return false;
        }
        if p.motion == Motion::PerimeterArmed && x_wall != y_wall {
            let x = if x_wall {
                if p.vx < 0. {
                    super::X.0 + 1.
                } else {
                    super::X.1 - 1.
                }
            } else {
                p.x
            };
            let y = if y_wall {
                if p.vy < 0. {
                    super::Y.0 + 1.
                } else {
                    super::Y.1 - 1.
                }
            } else {
                p.y
            };
            let d = if x_wall {
                (
                    0.,
                    if p.vy.abs() > 0.1 {
                        p.vy.signum()
                    } else if p.y < 108. {
                        1.
                    } else {
                        -1.
                    },
                )
            } else {
                (
                    if p.vx.abs() > 0.1 {
                        p.vx.signum()
                    } else if p.x < 192. {
                        1.
                    } else {
                        -1.
                    },
                    0.,
                )
            };
            let at = (x, y);
            if !line_clear(&self.layout.cover, (p.x, p.y), at)
                || !line_clear(&self.layout.cover, at, plus(at, mult(d, 5.)))
            {
                return false;
            }
            (p.x, p.y) = at;
            p.heading = d;
            (p.vx, p.vy) = mult(d, p.speed);
            p.motion = Motion::PerimeterRunning;
            p.bounce = 0;
            self.effect(at.0, at.1, 7., 12, 6);
            true
        } else if p.motion == Motion::PerimeterRunning {
            let at = (p.x, p.y);
            let d = unit(192. - p.x, 108. - p.y);
            if !line_clear(&self.layout.cover, at, plus(at, mult(d, 6.))) {
                return false;
            }
            p.heading = d;
            (p.vx, p.vy) = mult(d, p.speed);
            p.motion = Motion::Normal;
            p.age = p.age.min(45);
            p.pair = None;
            self.effect(at.0, at.1, 8., 12, 6);
            true
        } else {
            false
        }
    }
    pub(super) fn wave_o_choke(&mut self, p: &Shot, next: Pos) -> bool {
        if p.hostile || p.motion != Motion::ChokeGate || self.ranged_o.gate.is_some() {
            return false;
        }
        let from = (p.x, p.y);
        let side = mult((-p.heading.1, p.heading.0), 13.);
        if inside(plus(next, side))
            && inside(delta(next, side))
            && line_clear(&self.layout.cover, from, next)
            && !line_clear(&self.layout.cover, next, plus(next, side))
            && !line_clear(&self.layout.cover, next, delta(next, side))
        {
            self.ranged_o.gate = Some(Cue {
                at: next,
                dir: p.heading,
                ttl: 100,
            });
            return true;
        }
        false
    }
    pub(super) fn wave_o_before_foes(&self) -> Vec<Pos> {
        if self.ranged_o.gate.is_none() {
            Vec::new()
        } else {
            self.enemies.iter().map(|e| (e.x, e.y)).collect()
        }
    }
    pub(super) fn wave_o_gate(&mut self, old: Vec<Pos>) {
        let Some(c) = self.ranged_o.gate else {
            return;
        };
        let Some((n, &before)) = old.iter().enumerate().find(|&(n, &before)| {
            let e = &self.enemies[n];
            let at = (e.x, e.y);
            let l1 = dot(delta(before, c.at), c.dir);
            let l2 = dot(delta(at, c.at), c.dir);
            let side = (-c.dir.1, c.dir.0);
            e.hp > 0
                && !guardian(e.kind)
                && l1 * l2 <= 0.
                && (l1 - l2).abs() > 0.08
                && dot(delta(at, c.at), side).abs() <= 11.
                && line_clear(&self.layout.cover, before, at)
                && line_clear(&self.layout.cover, c.at, at)
        }) else {
            return;
        };
        (self.enemies[n].x, self.enemies[n].y) = before;
        self.ranged_o.gate = None;
        self.effect(c.at.0, c.at.1, 11., 13, 6);
    }
    pub(super) fn wave_o_mark_threat(&mut self, shots: &mut [Shot]) {
        if self.ranged_o.pickup.is_some()
            || shots
                .iter()
                .any(|s| s.hostile && s.motion == Motion::ThreatStamped)
        {
            return;
        }
        for i in 0..shots.len() {
            let a = &shots[i];
            if a.hostile || a.age == 0 || a.motion != Motion::ThreatHunter {
                continue;
            }
            let Some(j) = shots.iter().position(|b| {
                if !b.hostile || b.age == 0 || b.motion != Motion::Normal {
                    return false;
                }
                let (p, q) = ((a.x, a.y), (b.x, b.y));
                let v = delta((a.vx, a.vy), (b.vx, b.vy));
                let sq = dot(v, v);
                let t = if sq > 0.001 {
                    (-dot(delta(p, q), v) / sq).clamp(0., 1.)
                } else {
                    0.
                };
                let (x, y) = (
                    plus(p, mult((a.vx, a.vy), t)),
                    plus(q, mult((b.vx, b.vy), t)),
                );
                inside(x)
                    && inside(y)
                    && near(x, y, 4.)
                    && line_clear(&self.layout.cover, p, x)
                    && line_clear(&self.layout.cover, q, y)
                    && line_clear(&self.layout.cover, x, y)
            }) else {
                continue;
            };
            shots[j].motion = Motion::ThreatStamped;
            shots[i].age = 0;
            break;
        }
    }
    pub(super) fn wave_o_threat_cover(&mut self, p: &Shot) -> bool {
        if !p.hostile || p.motion != Motion::ThreatStamped || p.bounce != 0 {
            return false;
        }
        let at = (p.x, p.y);
        self.ranged_o.pickup = Some(Cue {
            at,
            dir: p.heading,
            ttl: 100,
        });
        self.effect(at.0, at.1, 8., 13, 6);
        true
    }
    pub(super) fn wave_o_pickup(&mut self) {
        let Some(c) = self.ranged_o.pickup else {
            return;
        };
        let hero = (self.px, self.py);
        if self.dodge == 0
            && self.stamina <= STAMINA - 10.
            && near(hero, c.at, 11.)
            && line_clear(&self.layout.cover, hero, c.at)
        {
            self.stamina += 10.;
            self.ranged_o.pickup = None;
            self.effect(c.at.0, c.at.1, 8., 14, 6);
        }
    }
    pub(super) fn wave_o_boss_body(&mut self, p: &Shot, n: usize) -> bool {
        if p.motion != Motion::RearBoss {
            return false;
        }
        let e = &self.enemies[n];
        let d = e.attack_dir;
        let at = (e.x, e.y);
        if !guardian(e.kind)
            || e.windup == 0
            || e.hp.saturating_mul(2) > e.max_hp
            || d == (0., 0.)
            || dot(d, p.heading) < 0.68
            || dot(delta(p.origin, at), d) > -9.
        {
            return false;
        }
        let origin = plus(at, mult(d, e.radius() + 3.));
        if !inside(origin) || !line_clear(&self.layout.cover, p.origin, origin) {
            return false;
        }
        let side = (-d.1, d.0);
        for angle in [-1., 1.] {
            let v = mult(side, angle);
            if line_clear(&self.layout.cover, origin, plus(origin, mult(v, 7.))) {
                let i = self.shots.len();
                self.friendly(origin.0, origin.1, v, Stats::default(), true, false, 0);
                if let Some(q) = self.shots.get_mut(i) {
                    q.age = q.age.min(27);
                    q.hit_mask |= super::hit_bit(n);
                }
            }
        }
        self.effect(origin.0, origin.1, 9., 15, 6);
        true
    }
    pub(super) fn wave_o_reload_edge(&mut self, before: u16, manual: Pos) {
        if self.active_gun_id() == 149
            && before == 1
            && self.shot_cd == 0
            && manual != (0., 0.)
            && self.active_melee_tool().is_none()
        {
            self.ranged_o.turn = Some(manual);
        }
    }
    pub(super) fn wave_o_reload_ray(&mut self, p: &mut Shot) {
        let Some(d) = self.ranged_o.turn else {
            return;
        };
        if p.motion != Motion::ReloadTurn || p.elapsed < 8 || dot(p.heading, d) > 0.90 {
            return;
        }
        let at = (p.x, p.y);
        let v = mult(d, p.speed);
        if !inside(plus(at, v)) || !line_clear(&self.layout.cover, at, plus(at, v)) {
            return;
        }
        self.ranged_o.turn = None;
        p.heading = d;
        (p.vx, p.vy) = v;
        p.motion = Motion::Normal;
        p.age = p.age.min(38);
        self.effect(at.0, at.1, 8., 13, 6);
    }
}
