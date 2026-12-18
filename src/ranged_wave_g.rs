// SPDX-License-Identifier: GPL-3.0-only
//! Tools trading a real arena opportunity for a bounded alternate action.
//! All state is local to one room: no resources, damage bonuses or duplicate
//! roots are manufactured by routing, and every branch respects cover.
use super::arena_props::{BARREL, VALVE};
use super::{Motion, Run, Shot, dist2, guardian, inside_cover, line_clear, move_body, unit};
type Pos = (f32, f32);
pub const FIRST: usize = 78;
pub const LAST: usize = 85;
pub fn milestone_model(depth: usize) -> Option<u16> {
    match depth {
        22 => Some(81),
        35 => Some(83),
        _ => None,
    }
}
pub(super) fn controlled(m: Motion) -> bool {
    matches!(
        m,
        Motion::Hub
            | Motion::GuardOffer
            | Motion::PairNode
            | Motion::FuseLoan
            | Motion::BreachKey
            | Motion::Curtain
            | Motion::Lure
            | Motion::SideNotch
    )
}
#[derive(Clone, Copy, Debug)]
pub struct Marker {
    pub at: Pos,
    pub dir: Pos,
    pub ttl: u8,
}
#[derive(Default)]
pub(super) struct Kit {
    held: bool,
    hub: Option<Pos>,
    pair_seen: Option<u64>,
    breach: Option<(usize, u8)>,
    offer: Option<(usize, u8)>,
    curtain: Option<Marker>,
    lure: Option<(usize, Marker)>,
}
fn gap(a: Pos, b: Pos, at: Pos) -> Option<f32> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let sq = dist2(dx, dy);
    let t = if sq > 0.001 {
        (((at.0 - a.0) * dx + (at.1 - a.1) * dy) / sq).clamp(0., 1.)
    } else {
        0.
    };
    (dist2(a.0 + dx * t - at.0, a.1 + dy * t - at.1) <= 7. * 7.).then_some(t)
}
fn armor(e: &super::Enemy) -> bool {
    e.windup > 0 && crate::bestiary::mob(e.kind).is_some_and(|m| m.trick == 2)
}

impl Run {
    pub fn positional_curtain(&self) -> Option<Marker> {
        self.ranged_g.curtain
    }
    pub fn positional_lure(&self) -> Option<(usize, Marker)> {
        self.ranged_g.lure
    }
    pub fn positional_hub(&self) -> Option<Pos> {
        self.ranged_g.hub
    }
    pub fn positional_offer(&self) -> Option<usize> {
        self.ranged_g.offer.map(|m| m.0)
    }
    pub fn positional_breach(&self) -> Option<usize> {
        self.ranged_g.breach.map(|m| m.0)
    }
    pub(super) fn wave_g_tick(&mut self) {
        let k = &mut self.ranged_g;
        k.curtain = k.curtain.and_then(|mut m| {
            m.ttl -= 1;
            (m.ttl > 0).then_some(m)
        });
        k.lure = k.lure.and_then(|(n, mut m)| {
            m.ttl -= 1;
            (m.ttl > 0
                && self
                    .enemies
                    .get(n)
                    .is_some_and(|e| e.hp > 0 && e.windup == 0))
            .then_some((n, m))
        });
        k.offer = k.offer.and_then(|(n, t)| {
            (t > 1 && self.hero_guard_ready && self.enemies.get(n).is_some_and(|e| e.hp > 0))
                .then_some((n, t - 1))
        });
        k.breach = k.breach.and_then(|(n, t)| {
            (t > 1 && self.enemies.get(n).is_some_and(|e| e.hp > 0 && armor(e)))
                .then_some((n, t - 1))
        });
    }
    pub(super) fn wave_g_cancel_fire(&mut self, held: bool) {
        self.ranged_g.hub = None;
        self.ranged_g.held = held;
    }
    pub(super) fn wave_g_fire(&mut self, gun: usize, held: bool, melee: bool) -> Option<Pos> {
        let k = &mut self.ranged_g;
        let pressed = held && !k.held;
        k.held = held;
        if gun != 78 || melee {
            k.hub = None;
            return None;
        }
        if self.dodge != 0 {
            if pressed && self.shot_cd == 0 && k.hub.is_none() {
                k.hub = Some(self.aim);
            }
            return None;
        }
        k.hub.take().filter(|_| self.shot_cd == 0)
    }
    pub(super) fn wave_g_pair_origin(&mut self, gun: usize, echo: bool, aim: Pos) -> Option<Pos> {
        if gun != 80 || echo {
            return None;
        }
        let rec = self.recent_weapon_pair(54)?;
        if self.ranged_g.pair_seen == Some(rec.tick) {
            return None;
        }
        let n = usize::try_from(rec.proc.target).ok()?;
        let e = self.enemies.get(n)?;
        let at = (e.x, e.y);
        if e.hp <= 0
            || !line_clear(&self.layout.cover, (self.px, self.py), at)
            || inside_cover(&self.layout.cover, at.0, at.1, 0.)
        {
            return None;
        }
        let reach = e.radius() + 3.;
        let from = (at.0 + aim.0 * reach, at.1 + aim.1 * reach);
        if !line_clear(&self.layout.cover, at, from)
            || !line_clear(&self.layout.cover, (self.px, self.py), from)
            || !(super::X.0..=super::X.1).contains(&from.0)
            || !(super::Y.0..=super::Y.1).contains(&from.1)
        {
            return None;
        }
        self.ranged_g.pair_seen = Some(rec.tick);
        self.effect(at.0, at.1, 8., 13, 6);
        Some(from)
    }
    pub(super) fn wave_g_prop(&mut self, p: &Shot, next: Pos) -> bool {
        if p.hostile || p.motion != Motion::FuseLoan {
            return false;
        }
        let from = self
            .props
            .iter()
            .enumerate()
            .filter_map(|(n, v)| {
                (matches!(v.kind, BARREL | VALVE)
                    && !v.spent
                    && v.fuse > 0
                    && line_clear(&self.layout.cover, (p.x, p.y), (v.x, v.y)))
                .then(|| gap((p.x, p.y), next, (v.x, v.y)))
                .flatten()
                .map(|t| (n, t))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((n, _)) = from else {
            return false;
        };
        let a = self.props[n];
        let Some((m, _)) = self
            .props
            .iter()
            .enumerate()
            .filter_map(|(m, b)| {
                let sq = dist2(a.x - b.x, a.y - b.y);
                (n != m
                    && b.kind == a.kind
                    && !b.spent
                    && b.fuse == 0
                    && sq <= 78. * 78.
                    && line_clear(&self.layout.cover, (a.x, a.y), (b.x, b.y)))
                .then_some((m, sq))
            })
            .min_by(|x, y| x.1.total_cmp(&y.1))
        else {
            return true;
        };
        self.props[n].fuse = 0;
        self.props[m].fuse = a.fuse;
        self.effect(a.x, a.y, 8., 13, 2);
        let b = self.props[m];
        self.effect(b.x, b.y, 8., 13, 4);
        true
    }
    pub(super) fn wave_g_body(&mut self, p: &Shot, n: usize) -> bool {
        if !matches!(
            p.motion,
            Motion::GuardOffer | Motion::BreachKey | Motion::Lure
        ) {
            return false;
        }
        let e = &self.enemies[n];
        let at = (e.x, e.y);
        if guardian(e.kind) || !line_clear(&self.layout.cover, (p.x, p.y), at) {
            return true;
        }
        match p.motion {
            Motion::GuardOffer if self.hero_guard_ready => {
                self.ranged_g.offer = Some((n, 49));
            }
            Motion::BreachKey if armor(e) => self.ranged_g.breach = Some((n, 65)),
            Motion::Lure
                if e.windup == 0
                    && e.recovery == 0
                    && line_clear(&self.layout.cover, p.origin, at) =>
            {
                self.ranged_g.lure = Some((
                    n,
                    Marker {
                        at: p.origin,
                        dir: p.heading,
                        ttl: 42,
                    },
                ));
            }
            _ => {}
        }
        self.effect(at.0, at.1, 5., 9, 2);
        true
    }
    pub(super) fn wave_g_guard(&mut self, p: &Shot, next: Pos) -> bool {
        if !p.hostile || !self.hero_guard_ready {
            return false;
        }
        let Some((n, _)) = self.ranged_g.offer else {
            return false;
        };
        let Some(e) = self.enemies.get(n).filter(|e| e.hp > 0) else {
            return false;
        };
        let at = (e.x, e.y);
        if gap((p.x, p.y), next, at).is_none() || !line_clear(&self.layout.cover, (p.x, p.y), at) {
            return false;
        }
        self.ranged_g.offer = None;
        self.hero_guard_ready = false;
        self.effect(at.0, at.1, 9., 14, 6);
        true
    }
    pub(super) fn wave_g_breach(&mut self, p: &Shot, n: usize) -> bool {
        if p.subshot
            || p.hostile
            || p.ghost
            || controlled(p.motion)
            || self.tick % 2 != 0
            || !self.ranged_g.breach.is_some_and(|(i, _)| i == n)
            || !armor(&self.enemies[n])
            || !line_clear(&self.layout.cover, p.origin, (p.x, p.y))
        {
            return false;
        }
        self.ranged_g.breach = None;
        true
    }
    pub(super) fn wave_g_plant(&mut self, p: &Shot) -> bool {
        if p.hostile || p.motion != Motion::Curtain || p.elapsed != 9 {
            return false;
        }
        self.ranged_g.curtain = Some(Marker {
            at: (p.x, p.y),
            dir: p.heading,
            ttl: 60,
        });
        true
    }
    pub(super) fn wave_g_curtain(&mut self, p: &Shot, next: Pos) -> bool {
        // The screen is one-way, not team-selective. Approaching its front
        // eats one shot, including the player's own if fired from that side.
        let Some(c) = self.ranged_g.curtain else {
            return false;
        };
        if p.motion == Motion::Curtain {
            return false;
        }
        let side = |(x, y): Pos| (x - c.at.0) * c.dir.0 + (y - c.at.1) * c.dir.1;
        let before = side((p.x, p.y));
        let after = side(next);
        if !(before >= 0. && after < 0.) {
            return false;
        }
        let t = before / (before - after);
        let contact = (p.x + (next.0 - p.x) * t, p.y + (next.1 - p.y) * t);
        if dist2(contact.0 - c.at.0, contact.1 - c.at.1) > 11. * 11.
            || !line_clear(&self.layout.cover, (p.x, p.y), contact)
            || !line_clear(&self.layout.cover, c.at, contact)
        {
            return false;
        }
        self.ranged_g.curtain = None;
        self.effect(contact.0, contact.1, 7., 11, 2);
        true
    }
    pub(super) fn wave_g_notch(&mut self, p: &mut Shot, cx: bool, cy: bool, corner: bool) -> bool {
        if p.motion != Motion::SideNotch || corner || cx == cy {
            return false;
        }
        let lane = if cx {
            self.py - p.origin.1
        } else {
            self.px - p.origin.0
        };
        if lane.abs() < 12. {
            return false;
        }
        let d = if cx {
            (0., lane.signum())
        } else {
            (lane.signum(), 0.)
        };
        if inside_cover(
            &self.layout.cover,
            p.x + d.0 * p.speed,
            p.y + d.1 * p.speed,
            0.,
        ) || !line_clear(&self.layout.cover, (self.px, self.py), (p.x, p.y))
        {
            return false;
        }
        (p.vx, p.vy) = (d.0 * p.speed, d.1 * p.speed);
        p.heading = d;
        p.motion = Motion::Normal;
        p.bounce = 0;
        p.pair = None;
        p.subshot = true;
        p.age = p.age.min(20);
        self.effect(p.x, p.y, 6., 11, 2);
        true
    }
    pub(super) fn wave_g_lure_step(&mut self, n: usize) -> bool {
        let Some((i, m)) = self.ranged_g.lure else {
            return false;
        };
        if n != i {
            return false;
        }
        let e = &mut self.enemies[n];
        let delta = (m.at.0 - e.x, m.at.1 - e.y);
        if e.hp <= 0
            || e.windup != 0
            || e.recovery != 0
            || e.lunge != 0
            || dist2(delta.0, delta.1) <= 9. * 9.
            || !line_clear(&self.layout.cover, (e.x, e.y), m.at)
        {
            self.ranged_g.lure = None;
            return false;
        }
        let (dx, dy) = unit(delta.0, delta.1);
        let r = e.radius();
        move_body(
            &self.layout.cover,
            &mut e.x,
            &mut e.y,
            dx * 1.15,
            dy * 1.15,
            r,
        );
        true
    }
}
