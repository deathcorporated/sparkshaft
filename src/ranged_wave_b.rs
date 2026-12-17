// SPDX-License-Identifier: GPL-3.0-only
//! Bounded tactical arena tools. Conditions are simulated in the normal fight
//! loop; these fictional gadgets cannot remove walls or duplicate resources.

use super::{Input, Motion, Run, STAMINA, Shot, dist2, guardian, hit_bit, line_clear, unit};

pub const BRACE: usize = 38;
pub const SIGNAL: usize = 39;
pub const GUIDE: usize = 40;
pub const INTERCEPT: usize = 41;
pub const SEAM: usize = 42;
pub const LANTERN: usize = 43;
pub const RELAY: usize = 44;
pub const JAM: usize = 45;

pub(super) fn controlled(m: Motion) -> bool {
    matches!(
        m,
        Motion::Brace
            | Motion::Signal
            | Motion::Guide
            | Motion::Intercept
            | Motion::Seam
            | Motion::Lantern
            | Motion::Relay
            | Motion::Jam
    )
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FieldKind {
    Brace,
    Signal,
    Lantern,
}
#[derive(Clone, Copy, Debug)]
pub struct Field {
    pub kind: FieldKind,
    pub at: (f32, f32),
    pub ttl: u16,
}
#[derive(Default)]
pub(super) struct Kit {
    brace: Option<Field>,
    trap: Option<Field>,
    lantern: Option<Field>,
    lantern_used: bool,
    seam: Option<(usize, u16)>,
    held: bool,
    fresh_press: bool,
    aim: Option<(f32, f32)>,
    guiding: bool,
}
impl Kit {
    fn age(slot: &mut Option<Field>) {
        if let Some(old) = slot {
            old.ttl = old.ttl.saturating_sub(1);
            if old.ttl == 0 {
                *slot = None;
            }
        }
    }
}

impl Run {
    /// Used by the renderer without allowing it to modify tactical state.
    pub fn ranged_fields(&self) -> impl Iterator<Item = Field> + use<> {
        [
            self.ranged_b.brace,
            self.ranged_b.trap,
            self.ranged_b.lantern,
        ]
        .into_iter()
        .flatten()
    }
    pub fn ranged_seam_target(&self) -> Option<usize> {
        self.ranged_b.seam.map(|(id, _)| id)
    }

    pub(super) fn wave_b_tick(&mut self, i: Input, melee: bool) {
        let kit = &mut self.ranged_b;
        kit.fresh_press = i.fire && !kit.held;
        kit.held = i.fire;
        kit.guiding = !melee && i.fire;
        let aim = unit(f32::from(i.ax), f32::from(i.ay));
        kit.aim = (aim != (0., 0.)).then_some(aim);
        Kit::age(&mut kit.trap);
        Kit::age(&mut kit.brace);
        Kit::age(&mut kit.lantern);
        kit.seam = kit.seam.and_then(|(n, t)| (t > 1).then_some((n, t - 1)));
        if let Some(field) = kit.lantern
            && self.stamina < STAMINA
            && dist2(self.px - field.at.0, self.py - field.at.1) < 15. * 15.
            && line_clear(&self.layout.cover, (self.px, self.py), field.at)
        {
            kit.lantern = None;
            self.stamina = (self.stamina + 18.).min(STAMINA);
            self.effect(field.at.0, field.at.1, 9., 14, 2);
        }
    }
    pub(super) fn wave_b_can_fire(&self, gun: usize) -> bool {
        gun != SIGNAL || self.ranged_b.fresh_press
    }
    pub(super) fn wave_b_signal(&mut self, gun: usize) -> bool {
        if gun != SIGNAL {
            return false;
        }
        let Some(trap) = self.ranged_b.trap.take() else {
            return false;
        };
        self.area(trap.at.0, trap.at.1, 22., 3, None);
        true
    }
    pub(super) fn wave_b_guide(&self, p: &mut Shot) {
        if p.hostile || p.motion != Motion::Guide {
            return;
        }
        if !self.ranged_b.guiding || p.elapsed > 16 || self.active_gun_id() != GUIDE {
            p.motion = Motion::Normal;
            return;
        }
        if let Some(a) = self.ranged_b.aim {
            let h = p.heading;
            // The input bends at a bounded rate, never instantly flips a ray.
            let cross = h.0 * a.1 - h.1 * a.0;
            let dot = h.0 * a.0 + h.1 * a.1;
            let angle = cross.atan2(dot).clamp(-0.24, 0.24);
            p.heading = super::rotate(h, angle);
            (p.vx, p.vy) = (p.heading.0 * p.speed, p.heading.1 * p.speed);
        }
    }
    pub(super) fn wave_b_plant(&mut self, p: &Shot) -> bool {
        if p.hostile || p.elapsed != 8 {
            return false;
        }
        let at = (p.x, p.y);
        match p.motion {
            Motion::Signal => {
                self.ranged_b.trap = Some(Field {
                    kind: FieldKind::Signal,
                    at,
                    ttl: 135,
                });
                true
            }
            Motion::Lantern => {
                if !self.ranged_b.lantern_used {
                    self.ranged_b.lantern_used = true;
                    self.ranged_b.lantern = Some(Field {
                        kind: FieldKind::Lantern,
                        at,
                        ttl: 180,
                    });
                }
                true
            }
            _ => false,
        }
    }
    pub(super) fn wave_b_cover(&mut self, p: &Shot) -> bool {
        if p.motion != Motion::Brace {
            return false;
        }
        let at = (p.x, p.y);
        self.ranged_b.brace = Some(Field {
            kind: FieldKind::Brace,
            at,
            ttl: 120,
        });
        self.effect(at.0, at.1, 8., 12, 2);
        true
    }
    pub(super) fn wave_b_block(&mut self, p: &Shot) -> bool {
        let Some(f) = self.ranged_b.brace else {
            return false;
        };
        if dist2(p.x - f.at.0, p.y - f.at.1) > 12. * 12.
            || !line_clear(&self.layout.cover, f.at, (p.x, p.y))
        {
            return false;
        }
        self.ranged_b.brace = None;
        self.effect(p.x, p.y, 9., 14, 2);
        true
    }
    pub(super) fn wave_b_intercepts(&mut self, shots: &mut [Shot]) {
        for i in 0..shots.len() {
            let a = &shots[i];
            if a.hostile || a.motion != Motion::Intercept || a.age == 0 {
                continue;
            }
            let p = (a.x, a.y);
            let q = (a.x + a.vx, a.y + a.vy);
            let hit = shots.iter().position(|b| {
                if !b.hostile || b.age == 0 {
                    return false;
                }
                let rel = (p.0 - b.x, p.1 - b.y);
                let dv = (a.vx - b.vx, a.vy - b.vy);
                let t = if dist2(dv.0, dv.1) > 0.01 {
                    (-(rel.0 * dv.0 + rel.1 * dv.1) / dist2(dv.0, dv.1)).clamp(0., 1.)
                } else {
                    0.
                };
                let at = (p.0 + a.vx * t, p.1 + a.vy * t);
                let other = (b.x + b.vx * t, b.y + b.vy * t);
                dist2(at.0 - other.0, at.1 - other.1) < 4. * 4.
                    && line_clear(&self.layout.cover, p, q)
                    && line_clear(&self.layout.cover, (b.x, b.y), other)
                    && line_clear(&self.layout.cover, at, other)
            });
            if let Some(j) = hit {
                shots[i].age = 0;
                shots[j].age = 0;
                self.effect(p.0, p.1, 7., 11, 2);
            }
        }
    }
    pub(super) fn wave_b_hit(&mut self, p: &mut Shot, n: usize) -> bool {
        let e = &mut self.enemies[n];
        if e.hp > 0 {
            match p.motion {
                Motion::Seam if line_clear(&self.layout.cover, (self.px, self.py), (e.x, e.y)) => {
                    self.ranged_b.seam = Some((n, 100))
                }
                Motion::Jam
                    if !guardian(e.kind)
                        && e.windup > 0
                        && line_clear(&self.layout.cover, (self.px, self.py), (e.x, e.y)) =>
                {
                    e.windup = 0;
                    e.recovery = e.recovery.max(10);
                }
                _ => {}
            }
        }
        if p.motion != Motion::Relay {
            return false;
        }
        let here = (p.x, p.y);
        let next = self
            .enemies
            .iter()
            .enumerate()
            .filter(|(i, e)| {
                *i != n
                    && e.hp > 0
                    && e.marked > 0
                    && p.hit_mask & hit_bit(*i) == 0
                    && dist2(e.x - p.x, e.y - p.y) < 88. * 88.
                    && line_clear(&self.layout.cover, here, (e.x, e.y))
            })
            .min_by(|(_, a), (_, b)| {
                dist2(a.x - p.x, a.y - p.y).total_cmp(&dist2(b.x - p.x, b.y - p.y))
            });
        let Some((_, target)) = next else {
            return false;
        };
        let aim = unit(target.x - p.x, target.y - p.y);
        if aim == (0., 0.) {
            return false;
        }
        p.heading = aim;
        (p.vx, p.vy) = (aim.0 * p.speed, aim.1 * p.speed);
        p.hit_mask |= hit_bit(n);
        p.motion = Motion::Normal;
        p.subshot = true;
        p.pair = None;
        p.pierce = 0;
        p.bounce = 0;
        p.age = p.age.min(22);
        self.effect(p.x, p.y, 7., 10, 2);
        true
    }
    pub(super) fn wave_b_consume_seam(&mut self, n: usize) {
        let Some((target, _)) = self.ranged_b.seam else {
            return;
        };
        if target != n {
            return;
        }
        self.ranged_b.seam = None;
        let e = &self.enemies[n];
        if e.hp > 0 && line_clear(&self.layout.cover, (self.px, self.py), (e.x, e.y)) {
            self.damage_raw(n, 2);
        }
    }
}
