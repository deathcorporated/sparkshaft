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
        42 => Some(148),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        artifacts::Inventory,
        delve::{Enemy, Input, Mode, Rect},
    };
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
        r.enemies = vec![target(330., 163.)];
        r.auto_aim = false;
        (r.px, r.py) = (170., 100.);
        r
    }
    fn artifact(i: usize) -> Inventory {
        let mut tiers = [0; 6];
        tiers[i] = 5;
        Inventory {
            owned: 1 << i,
            worn: [Some(i), None],
            tiers,
        }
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
    fn wall(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect { x, y, w, h }
    }
    fn bullet(r: &mut Run, x: f32, y: f32, d: Pos) {
        r.friendly(x, y, d, r.build.stats(), false, false, 0);
        r.shots.last_mut().unwrap().hostile = true;
    }
    #[test]
    fn coal_carries_the_remaining_real_grimoire_burn_between_actual_bodies() {
        use crate::magic_catalog::{Effect, spell};
        let id = (30..60u16)
            .find(|&id| spell(id).is_some_and(|s| [s.primary, s.secondary].contains(&Effect::Burn)))
            .unwrap();
        let mut r = duel(142);
        r.enemies = vec![target(201., 100.), target(251., 150.)];
        r.auto_aim = true;
        r.set_spellbook([Some(id), None, None, None, None]);
        r.step(Input {
            ax: 1,
            spell: Some(0),
            ..Default::default()
        });
        assert!(r.spell_cooldown[0] > 0);
        r.enemies[1].y = 100.;
        fire(&mut r);
        ticks(&mut r, 8);
        assert!(r.shots.iter().any(|q| q.motion == Motion::LiveCoal));
        assert_eq!(r.magic.reserve_coal(0), None);
        ticks(&mut r, 11);
        assert!(r.magic.reserve_coal(1).is_some());
        assert!(r.shots.iter().all(|q| q.motion != Motion::LiveCoal));
    }
    #[test]
    fn sweep_reply_only_exists_after_real_equipped_artifact_clears_one_hostile() {
        let mut r = duel(143);
        r.equip_hero(artifact(1));
        bullet(&mut r, 192., 110., (-1., 0.));
        r.step(Input {
            dx: 1,
            dodge: true,
            ..Default::default()
        });
        assert!(r.threshold_sweep().is_some());
        assert!(r.shots.is_empty());
        ticks(&mut r, 14);
        let foot = r.dodge_footprints[1].unwrap();
        fire(&mut r);
        assert!(r.threshold_sweep().is_none());
        assert_eq!(r.shots.len(), 2);
        assert!(r.shots.iter().all(|p| p.origin == foot && p.vx == 0.));
        assert!(r.shots[0].vy * r.shots[1].vy < 0.);
        let mut r = duel(143);
        r.equip_hero(artifact(1));
        r.step(Input {
            dx: 1,
            dodge: true,
            ..Default::default()
        });
        ticks(&mut r, 14);
        assert!(r.threshold_sweep().is_none());
        fire(&mut r);
        assert_eq!(r.shots.len(), 1);
    }
    #[test]
    fn genuine_switch_signature_relocates_its_one_echo_after_actual_steps() {
        let mut r = duel(0);
        r.gun_ids[1] = 144;
        r.equip_hero(artifact(5));
        r.step(Input {
            weapon_shift: 1,
            ..Default::default()
        });
        assert_eq!(r.threshold_flank(), Some((170., 100.)));
        for _ in 0..10 {
            r.step(Input {
                dy: 1,
                ..Default::default()
            });
        }
        fire(&mut r);
        assert_eq!(r.shots.len(), 2);
        assert!(
            r.shots
                .iter()
                .any(|p| p.subshot && p.origin == (170., 100.))
        );
        assert!(r.shots.iter().any(|p| !p.subshot && p.origin.1 > 110.));
        assert!(r.threshold_flank().is_none());
    }
    #[test]
    fn perimeter_moves_on_actual_outer_edge_then_turns_at_second_real_rim() {
        let mut r = duel(145);
        (r.px, r.py) = (325., 108.);
        r.step(Input {
            ax: 1,
            ay: -1,
            fire: true,
            ..Default::default()
        });
        let armed = (0..25).any(|_| {
            ticks(&mut r, 1);
            r.shots.iter().any(|p| p.motion == Motion::PerimeterRunning)
        });
        assert!(armed);
        let seen = (0..30).any(|_| {
            ticks(&mut r, 1);
            r.shots
                .iter()
                .any(|p| p.motion == Motion::Normal && p.vx < 0. && p.vy > 0.)
        });
        assert!(seen);
        let mut r = duel(145);
        r.layout.cover.push(wall(190, 86, 5, 31));
        fire(&mut r);
        ticks(&mut r, 16);
        assert!(
            r.shots.is_empty(),
            "ordinary cover is not an outer navigation edge"
        );
    }
    #[test]
    fn choke_requires_real_two_walls_and_cancels_one_crossing_step() {
        let mut r = duel(146);
        r.enemies[0] = target(225., 100.);
        r.enemies[0].windup = 0;
        r.enemies[0].cooldown = 160;
        r.layout.cover = vec![wall(204, 86, 35, 6), wall(204, 109, 35, 6)];
        fire(&mut r);
        ticks(&mut r, 8);
        assert!(r.threshold_gate().is_some());
        let seen = (0..25).any(|_| {
            let old = r.enemies[0].x;
            ticks(&mut r, 1);
            r.threshold_gate().is_none() && (old - r.enemies[0].x).abs() < 0.01
        });
        assert!(
            seen,
            "one actual crossing step is returned to the previous position"
        );
        assert_eq!(r.enemies[0].hp, 80);
        let mut r = duel(146);
        r.layout.cover.push(wall(204, 86, 35, 6));
        fire(&mut r);
        ticks(&mut r, 10);
        assert!(r.threshold_gate().is_none());
    }
    #[test]
    fn marked_hostile_bolt_pays_only_at_its_real_cover_collision_and_pickup() {
        let mut r = duel(147);
        r.layout.cover.push(wall(174, 116, 25, 5));
        r.stamina = 30.;
        r.stamina_delay = 100;
        fire(&mut r);
        bullet(&mut r, 211., 79., (-0.6, 0.8));
        let seen = (0..16).any(|_| {
            ticks(&mut r, 1);
            r.shots.iter().any(|p| p.motion == Motion::ThreatStamped)
        });
        assert!(seen);
        assert!(r.threshold_prize().is_none());
        ticks(&mut r, 8);
        let at = r.threshold_prize().unwrap().at;
        (r.px, r.py) = at;
        ticks(&mut r, 1);
        assert!(r.threshold_prize().is_none());
        assert_eq!(r.stamina, 40.);
        ticks(&mut r, 1);
        assert_eq!(r.stamina, 40.);
    }
    #[test]
    fn rear_low_phase_actual_boss_tell_routes_side_spokes_without_harming_boss() {
        let base = || {
            let mut r = duel(148);
            r.enemies[0] = target(205., 100.);
            r.enemies[0].kind = 4;
            r.enemies[0].attack_dir = (1., 0.);
            r
        };
        let mut r = base();
        r.enemies[0].hp = 30;
        fire(&mut r);
        ticks(&mut r, 8);
        assert_eq!(r.enemies[0].hp, 30);
        assert_eq!(
            r.shots
                .iter()
                .filter(|p| p.subshot && p.origin.0 > 205.)
                .count(),
            2
        );
        let mut r = base();
        fire(&mut r);
        ticks(&mut r, 8);
        assert_eq!(r.enemies[0].hp, 79);
        assert!(r.shots.iter().all(|p| !p.subshot));
    }
    #[test]
    fn completed_real_cooldown_turns_an_existing_round_without_new_fire() {
        let mut r = duel(149);
        fire(&mut r);
        ticks(&mut r, 34);
        assert_eq!(r.shot_cd, 1);
        assert!(
            r.shots
                .iter()
                .any(|p| p.motion == Motion::ReloadTurn && p.vx > 0.)
        );
        r.step(Input {
            ay: -1,
            ..Default::default()
        });
        assert_eq!(r.shot_cd, 0);
        assert_eq!(r.attack_count, 1);
        assert!(
            r.shots
                .iter()
                .any(|p| p.motion == Motion::Normal && p.vy < 0.)
        );
        let mut r = duel(149);
        fire(&mut r);
        ticks(&mut r, 35);
        assert!(
            r.shots
                .iter()
                .any(|p| p.motion == Motion::ReloadTurn && p.vx > 0.)
        );
    }
}
