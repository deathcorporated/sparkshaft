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
            139 => !self
                .shots
                .iter()
                .any(|p| !p.hostile && p.age > 0 && p.donor_impression.is_some()),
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
    pub(super) fn wave_n_prepare_recipe(
        &mut self,
        gun: usize,
        donors: u8,
        models: [crate::gun_catalog::GunId; 3],
        first_shot: usize,
    ) -> u8 {
        if gun != 139 || donors & 0b111 == 0 {
            return donors;
        }
        let donor = (donors & 0b111).trailing_zeros() as usize;
        let Some(shot) = self.shots.get_mut(first_shot..).and_then(|tail| {
            tail.iter_mut().find(|p| {
                !p.hostile && p.motion == Motion::RecipePunch && !p.subshot
            })
        }) else {
            return donors;
        };
        shot.donor_impression = Some((donor, models[donor]));
        donors & !(1 << donor)
    }
    pub(super) fn wave_n_recipe_hit(&mut self, p: &mut Shot, n: usize) {
        if p.motion != Motion::RecipePunch
            || p.subshot
            || !line_clear(&self.layout.cover, p.origin, (p.x, p.y))
        {
            return;
        }
        let Some((frame, model)) = p.donor_impression.take() else {
            return;
        };
        self.donor_ray(
            (p.x, p.y),
            p.heading,
            p.stats.unwrap_or_default(),
            frame,
            model,
            Some(n),
        );
        self.effect(p.x, p.y, 8., 14, 6);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::delve::{Enemy, Hazard, Input, Mode, Prop, Rect};
    fn target(x: f32, y: f32) -> Enemy {
        Enemy {
            x,
            y,
            kind: 0,
            hp: 80,
            max_hp: 80,
            windup: 500,
            recovery: 0,
            cooldown: 0,
            lunge: 0,
            marked: 0,
            attack_dir: (0., 0.),
        }
    }
    fn duel(id: u16) -> Run {
        let mut r = Run::new();
        r.mode = Mode::Fight;
        r.gun_ids[0] = id;
        r.layout.cover.clear();
        r.props.clear();
        r.enemies = vec![target(330., 161.)];
        r.auto_aim = false;
        (r.px, r.py) = (170., 100.);
        r
    }
    fn fire(r: &mut Run) {
        r.step(Input {
            ax: 1,
            fire: true,
            ..Default::default()
        });
    }
    fn ticks(r: &mut Run, n: usize) {
        for _ in 0..n {
            r.step(Input::default());
        }
    }
    #[test]
    fn freeze_releases_the_same_travelled_projectile_and_cancels_on_ownership_loss() {
        let mut r = duel(134);
        for _ in 0..14 {
            fire(&mut r);
        }
        assert_eq!(r.attack_count, 1);
        let p = r.commitment_freeze().unwrap();
        assert!(p.0 > 192.);
        for _ in 0..6 {
            fire(&mut r);
        }
        assert_eq!(r.commitment_freeze(), Some(p));
        ticks(&mut r, 1);
        assert!(r.commitment_freeze().is_none());
        assert_eq!(r.shots.len(), 1);
        assert!(r.shots[0].x > p.0 + 3. && r.shots[0].motion == Motion::Normal);
        let mut r = duel(134);
        for _ in 0..12 {
            fire(&mut r);
        }
        r.cancel_counterplay_charge(false);
        ticks(&mut r, 1);
        assert!(r.shots.is_empty());
    }
    #[test]
    fn opposite_sides_on_same_body_can_redirect_one_own_round_once() {
        let mut r = duel(135);
        r.enemies[0] = target(216., 100.);
        fire(&mut r);
        ticks(&mut r, 11);
        assert!(r.commitment_orbit().is_none());
        r.px = 252.;
        r.shot_cd = 0;
        r.step(Input {
            ax: -1,
            fire: true,
            ..Default::default()
        });
        ticks(&mut r, 10);
        assert_eq!(r.commitment_orbit(), Some(0));
        r.friendly(183., 104., (1., 0.), r.build.stats(), false, false, 0);
        ticks(&mut r, 4);
        assert!(r.commitment_orbit().is_none());
        assert!(
            r.shots
                .iter()
                .any(|p| p.motion == Motion::OrbitSpent && p.vy.abs() > 2.)
        );
        assert_eq!(r.enemies[0].hp, 78);
    }
    #[test]
    fn frost_trades_real_grimoire_freeze_for_one_anchored_intercept() {
        use crate::magic_catalog::{Effect, spell};
        let id = (60..90u16)
            .find(|&id| {
                spell(id).is_some_and(|s| [s.primary, s.secondary].contains(&Effect::Freeze))
            })
            .unwrap();
        let mut r = duel(136);
        r.enemies[0] = target(200., 100.);
        r.auto_aim = true;
        r.set_spellbook([Some(id), None, None, None, None]);
        r.step(Input {
            ax: 1,
            spell: Some(0),
            ..Default::default()
        });
        assert!(r.spell_cooldown[0] > 0);
        fire(&mut r);
        ticks(&mut r, 6);
        let f = r
            .commitment_frost()
            .expect("a genuine live freeze was traded");
        r.friendly(
            f.at.0 + 13.,
            f.at.1,
            (-1., 0.),
            r.build.stats(),
            false,
            false,
            0,
        );
        r.shots.last_mut().unwrap().hostile = true;
        ticks(&mut r, 2);
        assert!(r.commitment_frost().is_none());
        assert!(!r.shots.iter().any(|q| q.hostile));
        let mut r = duel(136);
        r.enemies[0] = target(200., 100.);
        fire(&mut r);
        ticks(&mut r, 6);
        assert!(r.commitment_frost().is_none());
        assert_eq!(r.enemies[0].hp, 80);
    }
    #[test]
    fn brake_ends_only_a_paid_dodge_crossing_its_physical_marker() {
        let mut r = duel(137);
        fire(&mut r);
        ticks(&mut r, 10);
        let m = r.commitment_brake().unwrap();
        r.step(Input {
            dx: 1,
            dodge: true,
            ..Default::default()
        });
        assert!(r.dodge > 0);
        ticks(&mut r, 8);
        assert!(r.px > m.at.0 - 10.);
        assert_eq!(r.dodge, 0);
        assert_eq!(r.stamina, 65.);
        assert!(r.commitment_brake().is_none());
        let mut r = duel(137);
        fire(&mut r);
        ticks(&mut r, 10);
        for _ in 0..24 {
            r.step(Input {
                dx: 1,
                ..Default::default()
            });
        }
        assert!(
            r.commitment_brake().is_some(),
            "walking doesn't consume a dodge brake"
        );
    }
    #[test]
    fn fixture_link_moves_only_a_live_warning_at_actual_valve_release() {
        let mk = || {
            let mut r = duel(138);
            r.difficulty = 4;
            r.props = vec![Prop {
                x: 205.,
                y: 100.,
                kind: VALVE,
                fuse: 0,
                spent: false,
            }];
            r.hazards.push(Hazard {
                kind: super::super::arena_difficulty::RUBBLE,
                x: 234.,
                y: 120.,
                radius: 20.,
                warn: 60,
                active: 10,
            });
            r
        };
        let mut r = mk();
        fire(&mut r);
        ticks(&mut r, 8);
        assert_eq!(r.commitment_valve(), Some(((205., 100.), (234., 120.))));
        assert_eq!((r.hazards[0].x, r.hazards[0].y), (234., 120.));
        let f = r.props[0].fuse;
        let w = r.hazards[0].warn;
        ticks(&mut r, usize::from(f));
        assert!(r.props[0].spent);
        assert_eq!((r.hazards[0].x, r.hazards[0].y), (205., 100.));
        assert_eq!(r.hazards[0].warn, w - f);
        assert!(r.commitment_valve().is_none());
        let mut r = mk();
        r.hazards[0].warn = 0;
        r.hazards[0].active = 50;
        fire(&mut r);
        ticks(&mut r, 17);
        assert!(r.props[0].spent);
        assert_eq!((r.hazards[0].x, r.hazards[0].y), (234., 120.));
    }
    #[test]
    fn recipe_moves_one_existing_fusion_donor_to_landed_point_not_two_volleys() {
        let mut r = duel(139);
        r.fusion.slots[0].as_mut().unwrap().patterns = 0b11;
        r.enemies[0] = target(203., 100.);
        fire(&mut r);
        assert_eq!(r.shots.len(), 1);
        assert_eq!(r.shots[0].motion, Motion::RecipePunch);
        ticks(&mut r, 8);
        let donors = r.shots.iter().filter(|q| q.subshot).collect::<Vec<_>>();
        assert_eq!(donors.len(), 2);
        assert!(
            donors
                .iter()
                .all(|q| q.origin.0 > 188. && q.hit_mask & super::super::hit_bit(0) != 0)
        );
        assert_eq!(r.enemies[0].hp, 79);
        assert_eq!(r.fusion.slots[0].unwrap().patterns, 0b11);
        let mut r = duel(139);
        r.fusion.slots[0].as_mut().unwrap().patterns = 0b11;
        r.layout.cover.push(Rect {
            x: 188,
            y: 87,
            w: 8,
            h: 25,
        });
        fire(&mut r);
        ticks(&mut r, 12);
        assert!(r.shots.is_empty());
    }
    #[test]
    fn exact_mounted_imprint_survives_a_later_change_to_the_physical_inventory() {
        let mut r = duel(139);
        let mut hybrid = r.fusion.slots[0].unwrap();
        hybrid.patterns = 0b011;
        r.fusion.slots[0] = Some(hybrid);
        r.gun_ids[1] = 1; // the chassis-wide default says stock Fan
        r.equipped_gun_models[0] = Some([139, 5, 2]); // this hand owns Skoba
        r.enemies[0] = target(203., 100.);
        fire(&mut r);
        assert_eq!(r.shots.len(), 1);
        assert_eq!(r.shots[0].donor_impression, Some((1, 5)));
        assert_eq!(r.shot_cd, crate::gun_catalog::GUNS[139].cooldown + 3);

        // The hand's next attachment must not retroactively alter the
        // already floating impression, even on the very same chassis.
        r.equipped_gun_models[0] = Some([139, 7, 2]);
        ticks(&mut r, 7);
        let mut emitted = r.shots.iter().filter(|p| !p.hostile && p.subshot);
        let skoba = emitted.next().expect("real donor after a successful hit");
        assert_eq!(skoba.motion, Motion::Reflect);
        assert!(skoba.vy < 0. && !skoba.ghost && skoba.hit_mask & 1 != 0);
        assert!(emitted.next().is_none(), "not both the old and current model");
        assert_eq!(r.fusion.slots[0].unwrap().patterns, 0b011);
        assert_eq!(r.equipped_models(0).unwrap()[1], 7);
    }

    #[test]
    fn school_lens_accepts_only_actual_book_cast_and_applies_each_school_once() {
        let expected = [2, 3, 1, 2, 1];
        for (id, total) in expected.into_iter().enumerate() {
            let mut r = duel(140);
            r.set_spellbook([Some((id * 30) as u16), None, None, None, None]);
            r.step(Input {
                ax: 1,
                spell: Some(1),
                ..Default::default()
            });
            assert!(r.commitment_school().is_none());
            r.step(Input {
                ax: 1,
                spell: Some(0),
                ..Default::default()
            });
            assert_eq!(r.commitment_school(), Some(id as u8));
            r.shots.clear(); // not counting any projectiles emitted by the verified spell itself
            fire(&mut r);
            assert!(r.commitment_school().is_none());
            assert_eq!(r.shots.len() + r.queued_rays.len(), total, "school {id}");
        }
    }
    #[test]
    fn fatigue_uses_real_remaining_stamina_and_distinct_timed_origins() {
        let mut r = duel(141);
        r.stamina = 26.;
        r.stamina_delay = 100;
        fire(&mut r);
        assert_eq!(r.shots[0].origin.1, 91.);
        assert_eq!(r.queued_rays.len(), 1);
        ticks(&mut r, 8);
        assert_eq!(r.shots.len(), 2);
        assert_eq!(r.shots[1].origin.1, 109.);
        assert_eq!(r.shots[0].heading, r.shots[1].heading);
        let mut r = duel(141);
        fire(&mut r);
        assert_eq!(r.shots.len(), 1);
        assert_eq!(r.shots[0].origin.1, 100.);
        assert!(r.queued_rays.is_empty());
    }
}
