// SPDX-License-Identifier: GPL-3.0-only
//! Explicit counterplay. A confirmed enemy or player action opens each bounded
//! response. No new damage bonuses or permanent resources are manufactured.
use super::arena_props::{VENT, VENT_ACTIVE, VENT_HALF};
use super::{Hazard, Motion, Run, Shot, Stats, dist2, guardian, line_clear, unit};
type Pos = (f32, f32);
pub const FIRST: usize = 70;
pub const LAST: usize = 77;
const RELEASE: usize = 77;
pub fn milestone_model(depth: usize) -> Option<u16> {
    match depth {
        20 => Some(72),
        33 => Some(74),
        _ => None,
    }
}
pub(super) fn controlled(m: Motion) -> bool {
    matches!(
        m,
        Motion::Insulate
            | Motion::Retort
            | Motion::Shunt
            | Motion::RecoveryMark
            | Motion::ScreenBearer
            | Motion::FanLane
            | Motion::SkipLead
            | Motion::ReleaseShot
    )
}

#[derive(Clone, Copy, Debug)]
pub struct Screen {
    pub at: Pos,
    pub ttl: u8,
    hazard: (u8, Pos),
}
#[derive(Clone, Copy)]
struct Shunt {
    at: Pos,
    dir: Pos,
    stat: Stats,
    frame: usize,
    ttl: u8,
}
#[derive(Default)]
pub(super) struct Kit {
    screen: Option<Screen>,
    shunt: Option<Shunt>,
    bearer: Option<(usize, u8)>,
    hurt: Option<Pos>,
    held: bool,
    charge: Option<(Pos, u8)>,
    discharge: Option<Pos>,
}

fn gap(a: Pos, b: Pos, p: Pos) -> f32 {
    let d = (b.0 - a.0, b.1 - a.1);
    let sq = dist2(d.0, d.1);
    let t = if sq > 0.001 {
        (((p.0 - a.0) * d.0 + (p.1 - a.1) * d.1) / sq).clamp(0., 1.)
    } else {
        0.
    };
    dist2(a.0 + d.0 * t - p.0, a.1 + d.1 * t - p.1)
}
pub(super) fn blocks_hazard(screen: Option<Screen>, h: Hazard, p: Pos) -> bool {
    screen.is_some_and(|s| {
        s.hazard == (h.kind, (h.x, h.y)) && dist2(s.at.0 - p.0, s.at.1 - p.1) < 12. * 12.
    })
}

impl Run {
    pub fn counterplay_screen(&self) -> Option<Screen> {
        self.ranged_f.screen
    }
    pub fn counterplay_shunt(&self) -> Option<Pos> {
        self.ranged_f.shunt.map(|m| m.at)
    }
    pub fn counterplay_bearer(&self) -> Option<usize> {
        self.ranged_f.bearer.map(|(i, _)| i)
    }
    pub fn counterplay_release(&self) -> Option<(Pos, u8)> {
        self.ranged_f.charge
    }
    pub(super) fn wave_f_tick(&mut self) {
        let k = &mut self.ranged_f;
        k.screen = k.screen.and_then(|mut s| {
            s.ttl -= 1;
            (s.ttl > 0).then_some(s)
        });
        k.shunt = k.shunt.and_then(|mut s| {
            s.ttl -= 1;
            (s.ttl > 0).then_some(s)
        });
        k.bearer = k.bearer.and_then(|(i, t)| (t > 1).then_some((i, t - 1)));
        k.discharge = None;
    }
    pub(super) fn wave_f_lost_hp(&mut self) {
        self.ranged_f.hurt = Some((self.px, self.py));
    }
    pub(super) fn wave_f_redirect_retort(&mut self, shots: &mut [Shot]) {
        let Some(at) = self.ranged_f.hurt.take() else {
            return;
        };
        let Some(p) = shots
            .iter_mut()
            .filter(|p| {
                !p.hostile
                    && p.motion == Motion::Retort
                    && p.age > 0
                    && dist2(p.x - at.0, p.y - at.1) > 9. * 9.
                    && line_clear(&self.layout.cover, (p.x, p.y), at)
            })
            .max_by_key(|p| p.elapsed)
        else {
            return;
        };
        let dir = unit(at.0 - p.x, at.1 - p.y);
        p.heading = dir;
        (p.vx, p.vy) = (dir.0 * p.speed, dir.1 * p.speed);
        p.motion = Motion::Normal;
        p.pair = None;
        p.subshot = true;
        p.age = p.age.min(20);
        self.effect(p.x, p.y, 8., 13, 2);
    }
    pub(super) fn wave_f_plant(&mut self, p: &Shot) -> bool {
        if p.hostile || p.motion != Motion::Shunt || p.elapsed != 8 {
            return false;
        }
        if let Some(stat) = p.stats {
            self.ranged_f.shunt = Some(Shunt {
                at: (p.x, p.y),
                dir: p.heading,
                stat,
                frame: p.frame,
                ttl: 130,
            });
        }
        true
    }
    pub(super) fn wave_f_dash_crossover(&mut self, before: Pos) {
        let after = (self.px, self.py);
        let Some(s) = self.ranged_f.shunt else {
            return;
        };
        if self.dodge == 0
            || dist2(after.0 - before.0, after.1 - before.1) < 0.1
            || gap(before, after, s.at) > 7. * 7.
            || !line_clear(&self.layout.cover, after, s.at)
        {
            return;
        }
        self.ranged_f.shunt = None;
        let n = self.shots.len();
        self.friendly(s.at.0, s.at.1, s.dir, s.stat, true, false, s.frame);
        if let Some(p) = self.shots.get_mut(n) {
            p.ghost = false;
        }
        self.effect(s.at.0, s.at.1, 8., 13, 2);
    }
    pub(super) fn wave_f_insulate(&mut self, p: &Shot, next: Pos) -> bool {
        if p.hostile || p.motion != Motion::Insulate {
            return false;
        }
        let Some(h) = self.hazards.iter().find(|h| {
            let at = (h.x, h.y);
            h.warn == 0
                && h.active > 0
                && gap((p.x, p.y), next, at) <= h.radius.min(14.).powi(2)
                && line_clear(&self.layout.cover, (p.x, p.y), at)
        }) else {
            return false;
        };
        let at = (p.x, p.y);
        self.ranged_f.screen = Some(Screen {
            at,
            ttl: 24,
            hazard: (h.kind, (h.x, h.y)),
        });
        self.effect(at.0, at.1, 9., 12, 2);
        true
    }
    pub(super) fn wave_f_body_hit(&mut self, p: &Shot, n: usize) -> bool {
        if p.hostile || !matches!(p.motion, Motion::RecoveryMark | Motion::ScreenBearer) {
            return false;
        }
        let e = &self.enemies[n];
        let pos = (e.x, e.y);
        if guardian(e.kind) || !line_clear(&self.layout.cover, (self.px, self.py), pos) {
            return true;
        }
        if p.motion == Motion::RecoveryMark && e.recovery > 0 && e.marked < 65 {
            self.enemies[n].recovery = 0;
            self.enemies[n].marked = self.enemies[n].marked.max(65);
            if let Some(root) = p.pair {
                self.ranged_pair_hit(root, n, true);
            }
            self.effect(pos.0, pos.1, 10., 12, 2);
        } else if p.motion == Motion::ScreenBearer {
            self.ranged_f.bearer = Some((n, 82));
            self.effect(pos.0, pos.1, 8., 12, 2);
        }
        true
    }
    pub(super) fn wave_f_blocks_hostile(&mut self, p: &Shot) -> bool {
        let Some((id, _)) = self.ranged_f.bearer else {
            return false;
        };
        let Some(e) = self.enemies.get(id) else {
            return false;
        };
        if e.hp <= 0 {
            self.ranged_f.bearer = None;
            return false;
        }
        if dist2(p.x - e.x, p.y - e.y) > 10. * 10.
            || !line_clear(&self.layout.cover, (e.x, e.y), (p.x, p.y))
        {
            return false;
        }
        self.ranged_f.bearer = None;
        self.effect(p.x, p.y, 8., 14, 2);
        true
    }
    pub(super) fn wave_f_fan_lane(&mut self, p: &mut Shot, next: Pos) -> bool {
        if p.hostile || p.motion != Motion::FanLane || p.vx.abs() < 0.01 {
            return false;
        }
        let Some(vent) = self
            .props
            .iter()
            .filter_map(|v| {
                let t = (v.x - p.x) / (next.0 - p.x);
                let y = p.y + t * (next.1 - p.y);
                (v.kind == VENT
                    && !v.spent
                    && (1..=VENT_ACTIVE).contains(&v.fuse)
                    && (0. ..=1.).contains(&t)
                    && (y - v.y).abs() <= VENT_HALF
                    && line_clear(&self.layout.cover, (p.x, p.y), (v.x, y)))
                .then_some((t, y))
            })
            .min_by(|(a, _), (b, _)| a.total_cmp(b))
        else {
            return false;
        };
        let (t, y) = vent;
        let x = p.x + (next.0 - p.x) * t;
        let sign = if p.vy < 0. { -1. } else { 1. };
        (p.x, p.y) = (x, y);
        p.vx = 0.;
        p.vy = sign * p.speed;
        p.heading = (0., sign);
        p.motion = Motion::Normal;
        p.pair = None;
        p.subshot = true;
        p.age = p.age.min(21);
        self.effect(x, y, 7., 12, 2);
        true
    }
    /// Called by the runtime when a modal or focus change takes input
    /// ownership. A key already held on return is not a fresh trigger.
    pub fn cancel_counterplay_charge(&mut self, held: bool) {
        self.guardrail_clear(held);
        self.wave_g_cancel_fire(held);
        self.wave_i_cancel_fire(held);
        self.wave_j_cancel_pending();
        self.wave_n_cancel_held(held);
        self.ranged_f.held = held;
        self.ranged_f.charge = None;
        self.ranged_f.discharge = None;
    }
    pub(super) fn wave_f_fire(&mut self, gun: usize, held: bool, melee: bool) -> bool {
        let k = &mut self.ranged_f;
        if gun != RELEASE || melee {
            k.held = held;
            k.charge = None;
            return held;
        }
        if held {
            if !k.held && self.shot_cd == 0 && self.dodge == 0 {
                k.charge = Some((self.aim, 1));
            } else if let Some((dir, t)) = k.charge {
                k.charge = (t < 18 && self.dodge == 0).then_some((dir, t + 1));
            }
            k.held = true;
            return false;
        }
        k.held = false;
        if let Some((dir, t)) = k.charge.take()
            && (8..=18).contains(&t)
            && self.shot_cd == 0
            && self.dodge == 0
        {
            k.discharge = Some(dir);
            return true;
        }
        false
    }
    pub(super) fn wave_f_release_aim(&mut self, gun: usize) -> Option<Pos> {
        if gun == RELEASE {
            self.ranged_f.discharge.take()
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        delve::{Enemy, Input, Mode, Prop},
        delve_build::Build,
        gun_catalog::GUNS,
    };

    fn enemy(x: f32, y: f32) -> Enemy {
        Enemy {
            x,
            y,
            kind: 0,
            hp: 50,
            max_hp: 50,
            windup: 800,
            recovery: 0,
            attack_dir: (0., 0.),
            marked: 0,
            cooldown: 0,
            lunge: 0,
        }
    }
    fn duel(id: usize) -> Run {
        let mut r = Run::new();
        r.mode = Mode::Fight;
        r.px = 170.;
        r.py = 100.;
        r.layout.cover.clear();
        r.props.clear();
        r.enemies = vec![enemy(334., 168.)];
        r.gun_ids[0] = id as u16;
        r.auto_aim = false;
        r
    }
    fn fire(r: &mut Run) {
        r.step(Input {
            fire: true,
            ax: 1,
            ..Input::default()
        });
    }
    fn step(r: &mut Run, n: usize) {
        for _ in 0..n {
            r.step(Input::default());
        }
    }
    fn bullet(r: &mut Run, x: f32, y: f32) {
        r.friendly(x, y, (-1., 0.), r.build.stats(), false, false, 0);
        r.shots.last_mut().unwrap().hostile = true;
    }

    #[test]
    fn insulation_only_stops_the_matching_active_hazard_in_a_small_region() {
        let mut r = duel(70);
        r.difficulty = 4;
        r.hazards.push(Hazard {
            kind: 0,
            x: 211.,
            y: 100.,
            radius: 18.,
            warn: 0,
            active: 110,
        });
        fire(&mut r);
        step(&mut r, 9);
        let s = r.counterplay_screen().unwrap();
        assert_eq!(s.hazard, (0, (211., 100.)));
        (r.px, r.py) = (s.at.0 + 8., s.at.1);
        let hp = r.hp;
        step(&mut r, 1);
        assert_eq!(r.hp, hp);
        assert!(r.hazards[0].active > 0);
        step(&mut r, 25);
        assert!(r.counterplay_screen().is_none());
        assert!(r.hp < hp);
        let mut r = duel(70);
        r.difficulty = 4;
        r.hazards.push(Hazard {
            kind: 0,
            x: 211.,
            y: 100.,
            radius: 18.,
            warn: 100,
            active: 110,
        });
        fire(&mut r);
        step(&mut r, 9);
        assert!(r.counterplay_screen().is_none()); // warning is not an active hazard
    }

    #[test]
    fn retort_turns_one_existing_round_only_after_real_hp_loss() {
        let mut r = duel(71);
        fire(&mut r);
        step(&mut r, 6);
        assert!(
            r.shots
                .iter()
                .any(|p| p.motion == Motion::Retort && p.vx > 0.)
        );
        bullet(&mut r, 176., 100.);
        step(&mut r, 3);
        assert!(r.hp < crate::delve::HP);
        assert!(
            r.shots
                .iter()
                .any(|p| !p.hostile && p.motion == Motion::Normal && p.vx < 0.)
        );

        let mut r = duel(71);
        r.invuln = 100;
        fire(&mut r);
        step(&mut r, 6);
        bullet(&mut r, 176., 100.);
        step(&mut r, 3);
        assert_eq!(r.hp, crate::delve::HP);
        assert!(
            r.shots
                .iter()
                .any(|p| p.motion == Motion::Retort && p.vx > 0.)
        );
    }

    #[test]
    fn a_real_dash_crosses_the_shunt_and_spends_one_stored_round() {
        let mut r = duel(72);
        fire(&mut r);
        step(&mut r, 8);
        let at = r.counterplay_shunt().unwrap();
        assert!(r.shots.is_empty());
        (r.px, r.py) = (at.0 - 10., at.1);
        r.step(Input {
            dx: 1,
            ..Default::default()
        }); // a normal walk is not a trigger
        assert!(r.counterplay_shunt().is_some() && r.shots.is_empty());
        r.step(Input {
            dodge: true,
            dx: 1,
            ..Default::default()
        });
        step(&mut r, 1);
        assert!(r.counterplay_shunt().is_none());
        assert_eq!(r.shots.len(), 1);
        assert_eq!(r.shots[0].origin, at);
        assert!(!r.shots[0].ghost);
    }

    #[test]
    fn recovery_mark_costs_the_foes_recovery_but_does_not_add_damage() {
        let mut r = duel(73);
        r.enemies[0] = enemy(211., 100.);
        r.enemies[0].windup = 0;
        r.enemies[0].recovery = 70;
        fire(&mut r);
        step(&mut r, 8);
        assert_eq!(r.enemies[0].hp, 50);
        assert_eq!(r.enemies[0].recovery, 0);
        assert!(r.enemies[0].marked > 50);
        let mut r = duel(73);
        r.enemies[0] = enemy(211., 100.);
        fire(&mut r);
        step(&mut r, 8);
        assert_eq!(r.enemies[0].marked, 0);
    }

    #[test]
    fn unhurt_bearer_carries_one_shot_shield_at_its_current_position() {
        let mut r = duel(74);
        r.enemies[0] = enemy(210., 100.);
        fire(&mut r);
        step(&mut r, 8);
        assert_eq!(r.counterplay_bearer(), Some(0));
        assert_eq!(r.enemies[0].hp, 50);
        r.enemies[0].y = 116.;
        bullet(&mut r, 223., 116.);
        bullet(&mut r, 225., 117.);
        step(&mut r, 2);
        assert_eq!(r.counterplay_bearer(), None);
        assert_eq!(r.shots.iter().filter(|p| p.hostile).count(), 1);
    }

    #[test]
    fn fan_lane_uses_only_a_running_vent_and_keeps_the_vent_active() {
        let mut r = duel(75);
        r.props.push(Prop {
            x: 195.,
            y: 100.,
            kind: VENT,
            fuse: 70,
            spent: false,
        });
        fire(&mut r);
        step(&mut r, 7);
        let p = &r.shots[0];
        assert!((p.x - 195.).abs() < 0.01 && p.y > 104. && p.vx == 0.);
        assert!(r.props[0].fuse > 50);
        let mut r = duel(75);
        r.props.push(Prop {
            x: 195.,
            y: 100.,
            kind: VENT,
            fuse: 0,
            spent: false,
        });
        fire(&mut r);
        step(&mut r, 7);
        assert!(r.shots[0].vx > 0. && r.shots[0].y == 100.);
    }

    #[test]
    fn skip_lead_passes_the_first_body_without_damage_and_hits_the_second() {
        let mut r = duel(76);
        r.enemies = vec![enemy(204., 100.), enemy(235., 100.)];
        fire(&mut r);
        step(&mut r, 14);
        assert_eq!([r.enemies[0].hp, r.enemies[1].hp], [50, 49]);
    }

    #[test]
    fn release_gun_fires_once_only_inside_the_actual_input_window() {
        let mut r = duel(77);
        for _ in 0..4 {
            fire(&mut r);
        }
        step(&mut r, 1);
        assert!(r.shots.is_empty());
        fire(&mut r);
        for _ in 0..8 {
            r.step(Input {
                fire: true,
                ay: -1,
                ..Default::default()
            });
        }
        assert!(r.shots.is_empty() && r.counterplay_release().unwrap().1 >= 8);
        step(&mut r, 1);
        assert_eq!(r.shots.len(), 1);
        assert!(r.shots[0].vx > 0. && r.shots[0].vy.abs() < 0.0001);
        assert!(r.counterplay_release().is_none());
        let mut r = duel(77);
        for _ in 0..23 {
            fire(&mut r);
        }
        step(&mut r, 1);
        assert!(r.shots.is_empty());
    }

    #[test]
    fn every_wave_f_model_fabricates_and_both_extra_refills_have_a_real_fixed_depth() {
        for id in FIRST..=LAST {
            let d = [6, 18, 30, 42]
                .into_iter()
                .find(|&d| d >= GUNS[id].unlock)
                .unwrap();
            let mut r = Run::from_checkpoint(d - 1, 0, Build::default(), 6).unwrap();
            assert!(r.fusion.open(d, false, false));
            r.open_atelier();
            r.atelier_sel = id;
            r.atelier_step(Input {
                confirm: true,
                ..Default::default()
            });
            assert_eq!(r.active_gun_id(), id);
        }
        for (depth, id) in [(20, 72), (33, 74)] {
            let mut r = Run::new();
            r.resume_seeded(depth - 1, 0, 1, 311);
            if r.mode == Mode::Fight {
                r.enemies.clear();
                step(&mut r, 1);
            }
            if r.mode == Mode::Reward {
                r.step(Input {
                    confirm: true,
                    ..Default::default()
                });
            }
            assert_eq!(r.mode, Mode::Fork);
            r.bag_transfer(5, 0).unwrap();
            (r.px, r.py) = r.crate_spot();
            r.step(Input {
                forge: true,
                ..Default::default()
            });
            assert!(r.gun_ids.contains(&id));
        }
    }
}
