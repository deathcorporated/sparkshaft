// SPDX-License-Identifier: GPL-3.0-only
//! Workshop instruments which deliberately trade movement, time or an existing
//! arena fixture. Hooks act on actual projectiles, prop releases and contacts;
//! no separate damage tick or permanent resource is manufactured.
use super::{Motion, PLAYER_R, Run, STAMINA, Shot, Stats, blocked, dist2, guardian, move_body};
use super::{
    arena_props::{BARREL, VALVE},
    ranged_wave_g::line_clear,
};
type Pos = (f32, f32);
pub const FIRST: usize = 86;
pub const LAST: usize = 93;
const PILOT: usize = 88;
const RELOAD: usize = 92;
pub fn milestone_model(depth: usize) -> Option<u16> {
    match depth {
        17 => Some(86),
        36 => Some(92),
        _ => None,
    }
}
pub(super) fn controlled(m: Motion) -> bool {
    matches!(
        m,
        Motion::Mover
            | Motion::FuseWire
            | Motion::Pilot
            | Motion::RecoveryTrade
            | Motion::RecoilStep
            | Motion::LungeHarness
            | Motion::CarryBack
            | Motion::CurtainSalvage
    )
}
#[derive(Clone, Copy)]
struct Wire {
    at: Pos,
    heading: Pos,
    kind: u8,
    stat: Stats,
    frame: usize,
    ttl: u8,
}
#[derive(Default)]
pub(super) struct Kit {
    wire: Option<Wire>,
    pilot: Pos,
    key: Option<(Pos, u8)>,
}

fn contact(a: Pos, b: Pos, p: Pos) -> Option<f32> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let sq = dist2(dx, dy);
    let t = if sq > 0.001 {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / sq).clamp(0., 1.)
    } else {
        0.
    };
    (dist2(p.0 - a.0 - dx * t, p.1 - a.1 - dy * t) <= 7. * 7.).then_some(t)
}
fn distance_to_lane(a: Pos, b: Pos, p: Pos) -> f32 {
    let d = (b.0 - a.0, b.1 - a.1);
    let sq = dist2(d.0, d.1);
    let frac = if sq > 0.001 {
        (((p.0 - a.0) * d.0 + (p.1 - a.1) * d.1) / sq).clamp(0., 1.)
    } else {
        0.
    };
    dist2(p.0 - a.0 - d.0 * frac, p.1 - a.1 - d.1 * frac)
}
fn place_ok(cover: &[super::Rect], a: Pos, b: Pos, radius: f32) -> bool {
    line_clear(cover, a, b)
        && (0..=6).all(|i| {
            let f = i as f32 / 6.;
            let at = (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
            !blocked(cover, at.0, at.1, radius)
        })
}
impl Run {
    pub fn workshop_wire(&self) -> Option<Pos> {
        self.ranged_h.wire.map(|w| w.at)
    }
    pub fn workshop_key(&self) -> Option<Pos> {
        self.ranged_h.key.map(|(p, _)| p)
    }
    pub fn workshop_pilot(&self) -> Option<Pos> {
        (self.active_gun_id() == PILOT && self.active_melee_tool().is_none())
            .then(|| {
                self.shots
                    .iter()
                    .find(|p| p.motion == Motion::Pilot && !p.hostile && p.age > 0)
            })
            .flatten()
            .map(|p| (p.x, p.y))
    }
    pub(super) fn wave_h_tick(&mut self, manual: Pos) {
        let pointing = if self.active_gun_id() == PILOT && self.active_melee_tool().is_none() {
            manual
        } else {
            (0., 0.)
        };
        let k = &mut self.ranged_h;
        k.pilot = pointing;
        k.wire = k.wire.and_then(|mut w| {
            w.ttl -= 1;
            (w.ttl > 0).then_some(w)
        });
        k.key = k.key.and_then(|(p, t)| (t > 1).then_some((p, t - 1)));
    }
    pub(super) fn wave_h_can_fire(&self, gun: usize) -> bool {
        gun != PILOT
            || self
                .shots
                .iter()
                .all(|p| p.motion != Motion::Pilot || p.hostile || p.age == 0)
    }
    pub(super) fn wave_h_steer(&self, p: &mut Shot) {
        let d = self.ranged_h.pilot;
        if p.hostile || p.motion != Motion::Pilot || d == (0., 0.) {
            return;
        }
        let old = p.heading;
        let a = (old.0 * d.1 - old.1 * d.0)
            .atan2(old.0 * d.0 + old.1 * d.1)
            .clamp(-0.23, 0.23);
        let v = super::rotate(old, a);
        p.heading = v;
        (p.vx, p.vy) = (v.0 * p.speed, v.1 * p.speed);
    }
    pub(super) fn wave_h_fixture(&mut self, p: &Shot, next: Pos) -> bool {
        if p.hostile || !matches!(p.motion, Motion::Mover | Motion::FuseWire) {
            return false;
        }
        let from = (p.x, p.y);
        let Some((n, _)) = self
            .props
            .iter()
            .enumerate()
            .filter_map(|(n, q)| {
                (!q.spent
                    && matches!(q.kind, BARREL | VALVE)
                    && line_clear(&self.layout.cover, from, (q.x, q.y)))
                .then(|| contact(from, next, (q.x, q.y)))
                .flatten()
                .map(|t| (n, t))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
        else {
            return false;
        };
        let q = self.props[n];
        let at = (q.x, q.y);
        if p.motion == Motion::FuseWire {
            if q.fuse > 0
                && let Some(stat) = p.stats
            {
                self.ranged_h.wire = Some(Wire {
                    at,
                    heading: p.heading,
                    kind: q.kind,
                    stat,
                    frame: p.frame,
                    ttl: 74,
                });
                self.effect(at.0, at.1, 8., 13, 6);
            }
            return true;
        }
        if q.fuse == 0 && q.kind == BARREL {
            let to = (at.0 + p.heading.0 * 18., at.1 + p.heading.1 * 18.);
            let avoids = |b: Pos, limit: f32| distance_to_lane(at, to, b) > limit * limit;
            if ((super::X.0 + 8.)..=(super::X.1 - 8.)).contains(&to.0)
                && ((super::Y.0 + 8.)..=(super::Y.1 - 8.)).contains(&to.1)
                && place_ok(&self.layout.cover, at, to, 9.)
                && avoids((self.px, self.py), 16.)
                && self
                    .enemies
                    .iter()
                    .all(|e| e.hp <= 0 || avoids((e.x, e.y), e.radius() + 8.))
                && self
                    .props
                    .iter()
                    .enumerate()
                    .all(|(i, h)| i == n || h.spent || avoids((h.x, h.y), 18.))
                && [crate::delve_layout::ENTRY, crate::delve_layout::EXIT]
                    .iter()
                    .all(|&(x, y)| avoids((x as f32, y as f32), 16.))
            {
                (self.props[n].x, self.props[n].y) = to;
                self.effect(to.0, to.1, 7., 12, 6);
            }
        }
        true
    }
    pub(super) fn wave_h_release_fixture(&mut self, at: Pos, kind: u8) {
        let Some(w) = self.ranged_h.wire.filter(|w| w.at == at && w.kind == kind) else {
            return;
        };
        self.ranged_h.wire = None;
        let from = (at.0 + w.heading.0 * 8., at.1 + w.heading.1 * 8.);
        if !line_clear(&self.layout.cover, at, from)
            || !line_clear(&self.layout.cover, (self.px, self.py), at)
            || !(super::X.0..=super::X.1).contains(&from.0)
            || !(super::Y.0..=super::Y.1).contains(&from.1)
        {
            return;
        }
        let here = self.shots.len();
        self.friendly(from.0, from.1, w.heading, w.stat, true, false, w.frame);
        if let Some(p) = self.shots.get_mut(here) {
            p.ghost = false;
            p.age = p.age.min(27);
        }
        self.effect(from.0, from.1, 12., 14, 6);
    }
    pub(super) fn wave_h_body(&mut self, p: &mut Shot, n: usize) -> Option<bool> {
        // Some(true) means rerouted and retained; Some(false) means consumed.
        let a = &self.enemies[n];
        let at = (a.x, a.y);
        if p.motion == Motion::LungeHarness && a.lunge > 0 && !guardian(a.kind) {
            let d = a.attack_dir;
            let to = (p.x + d.0 * p.speed, p.y + d.1 * p.speed);
            if d != (0., 0.) && line_clear(&self.layout.cover, (p.x, p.y), to) {
                p.hit_mask |= super::hit_bit(n);
                p.motion = Motion::Normal;
                p.heading = d;
                (p.vx, p.vy) = (d.0 * p.speed, d.1 * p.speed);
                p.age = p.age.min(24);
                p.pair = None;
                p.subshot = true;
                self.effect(at.0, at.1, 7., 12, 6);
                return Some(true);
            }
        }
        if p.motion != Motion::RecoveryTrade {
            return None;
        }
        if guardian(a.kind) || a.recovery == 0 || a.windup > 0 || a.lunge > 0 {
            return Some(false);
        }
        let recovery = a.recovery;
        if let Some((target, _)) = self
            .enemies
            .iter()
            .enumerate()
            .filter_map(|(i, e)| {
                let dist = dist2(at.0 - e.x, at.1 - e.y);
                (i != n
                    && e.hp > 0
                    && !guardian(e.kind)
                    && e.recovery == 0
                    && e.windup == 0
                    && e.lunge == 0
                    && dist <= 47. * 47.
                    && line_clear(&self.layout.cover, at, (e.x, e.y)))
                .then_some((i, dist))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
        {
            self.enemies[n].recovery = 0;
            let e = &mut self.enemies[target];
            e.recovery = recovery;
            let to = (e.x, e.y);
            self.effect(to.0, to.1, 9., 14, 2);
        }
        Some(false)
    }
    pub(super) fn wave_h_recoil(&mut self, p: &Shot) -> bool {
        if p.motion != Motion::RecoilStep {
            return false;
        }
        if self.dodge == 0 && line_clear(&self.layout.cover, (self.px, self.py), (p.x, p.y)) {
            let before = (self.px, self.py);
            move_body(
                &self.layout.cover,
                &mut self.px,
                &mut self.py,
                -p.heading.0 * 12.,
                -p.heading.1 * 12.,
                PLAYER_R,
            );
            if before != (self.px, self.py) {
                self.effect(before.0, before.1, 8., 11, 4);
            }
        }
        true
    }
    pub(super) fn wave_h_plant(&mut self, p: &Shot) -> bool {
        if p.hostile || p.motion != Motion::CarryBack || p.elapsed != 10 {
            return false;
        }
        self.ranged_h.key = Some(((p.x, p.y), 65));
        true
    }
    pub(super) fn wave_h_retrieve(&mut self) {
        let Some((at, _)) = self.ranged_h.key else {
            return;
        };
        if self.shot_cd == 0
            || self.active_gun_id() != RELOAD
            || self.dodge != 0
            || self.active_melee_tool().is_some()
            || dist2(self.px - at.0, self.py - at.1) > 8. * 8.
            || !line_clear(&self.layout.cover, (self.px, self.py), at)
        {
            return;
        }
        self.ranged_h.key = None;
        self.shot_cd = self.shot_cd.saturating_sub(27);
        self.effect(at.0, at.1, 9., 12, 6);
    }
    pub(super) fn wave_h_salvage(&mut self, p: &Shot, next: Pos) -> bool {
        if p.hostile || p.motion != Motion::CurtainSalvage || self.stamina > STAMINA - 11. {
            return false;
        }
        let Some(m) = self.positional_curtain() else {
            return false;
        };
        if contact((p.x, p.y), next, m.at).is_none()
            || !line_clear(&self.layout.cover, (p.x, p.y), m.at)
            || !line_clear(&self.layout.cover, (self.px, self.py), m.at)
        {
            return false;
        }
        self.consume_positional_curtain();
        self.stamina = (self.stamina + 11.).min(STAMINA);
        self.effect(m.at.0, m.at.1, 9., 14, 6);
        true
    }
}
