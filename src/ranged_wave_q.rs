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
            | Motion::StrideSwitch
            | Motion::FigureEightExit
            | Motion::TrailingWake
            | Motion::ImpactFan
            | Motion::CrossCurrent
            | Motion::SpeedSwap
            | Motion::SightOnly
    )
}
#[derive(Default)]
pub(super) struct Kit {
    cycle: u8,
    heel: Option<(Pos, Pos)>,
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
    pub fn cadence_stride_guides(&self) -> impl Iterator<Item = (Pos, Pos)> + '_ {
        self.shots.iter().filter_map(|p| {
            let at = (p.x, p.y);
            (self.active_gun_id() == 159
                && !self.mech.mounted()
                && self.active_melee_tool().is_none()
                && p.motion == Motion::StrideSwitch
                && (4..=22).contains(&p.elapsed)
                && !p.bounced
                && line_clear(&self.layout.cover, p.origin, at))
            .then_some((p.origin, at))
        })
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
    pub(super) fn wave_q_record_movement(&mut self, manual: Pos, before: Pos) {
        self.ranged_q.manual = manual;
        let after = (self.px, self.py);
        self.ranged_q.heel = (sq(before, after) >= 0.45 * 0.45).then_some((before, after));
    }
    pub(super) fn wave_q_stride(&mut self, p: &mut Shot) {
        if p.motion != Motion::StrideSwitch {
            return;
        }
        if p.bounced
            || p.elapsed > 22
            || self.active_gun_id() != 159
            || self.mech.mounted()
            || self.active_melee_tool().is_some()
        {
            p.motion = Motion::Normal;
            return;
        }
        if p.elapsed < 4 {
            return;
        }
        let Some((before, after)) = self.ranged_q.heel else {
            return;
        };
        let tangent = (-p.heading.1, p.heading.0);
        let a = dot(delta(before, p.origin), tangent);
        let b = dot(delta(after, p.origin), tangent);
        // Leaving the launch line is not a crossing. A true outside-to-line
        // step or opposite-side step must intersect the following finite wake.
        if a.abs() <= 0.35 || (a.signum() == b.signum() && b.abs() > 0.01) {
            return;
        }
        let movement = delta(after, before);
        let cross = plus(before, mult(movement, (a / (a - b)).clamp(0., 1.)));
        let at = (p.x, p.y);
        let path = dot(delta(cross, p.origin), p.heading);
        let passed = dot(delta(at, p.origin), p.heading);
        let dir = unit(movement.0, movement.1);
        if path < -0.25
            || path > passed - 2.
            || dot(dir, p.heading).abs() >= 0.72
            || !line_clear(&self.layout.cover, cross, at)
            || !line_clear(&self.layout.cover, at, plus(at, mult(dir, p.speed)))
        {
            return;
        }
        self.ranged_q.heel = None;
        p.heading = dir;
        (p.vx, p.vy) = mult(dir, p.speed);
        p.motion = Motion::Normal;
        self.effect(at.0, at.1, 5., 8, 6);
    }
    pub(super) fn wave_q_figure_eight(&self, p: &mut Shot) -> bool {
        if p.motion != Motion::FigureEightExit {
            return true;
        }
        // Move from the muzzle to a real central crossing, go once around
        // each lobe, then depart along the original aim. Both loops and their
        // intersection are actual positions (including narrow cover sweeps).
        const SPINE: f32 = 20.;
        const STEM_TICKS: u16 = 4;
        const LOOP_TICKS: u16 = 48;
        if p.elapsed > STEM_TICKS + LOOP_TICKS {
            p.motion = Motion::Normal;
            (p.vx, p.vy) = mult(p.heading, p.speed);
            return true;
        }
        let forward = p.heading;
        let side = (-forward.1, forward.0);
        let on_path = if p.elapsed <= STEM_TICKS {
            mult(
                forward,
                SPINE * f32::from(p.elapsed) / f32::from(STEM_TICKS),
            )
        } else {
            let angle =
                std::f32::consts::TAU * f32::from(p.elapsed - STEM_TICKS) / f32::from(LOOP_TICKS);
            plus(
                mult(forward, SPINE + 16. * angle.sin()),
                mult(side, 10. * (2. * angle).sin()),
            )
        };
        let at = plus(p.origin, on_path);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::delve::{Enemy, Input, Mode, Rect};
    fn foe(x: f32, y: f32) -> Enemy {
        Enemy {
            x,
            y,
            kind: 0,
            hp: 80,
            max_hp: 80,
            windup: 500,
            recovery: 0,
            lunge: 0,
            cooldown: 0,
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
        r.enemies = vec![foe(330., 168.)];
        r.auto_aim = false;
        (r.px, r.py) = (170., 100.);
        r
    }
    fn fire(r: &mut Run) {
        r.step(Input {
            fire: true,
            ax: 1,
            ..Default::default()
        });
    }
    fn ticks(r: &mut Run, n: usize) {
        for _ in 0..n {
            r.step(Input::default());
        }
    }
    #[test]
    fn triplet_cycles_distinct_real_shapes_between_three_real_attacks() {
        let mut r = duel(158);
        assert_eq!(r.cadence_next(), Some(1));
        fire(&mut r);
        assert!(r.shots.iter().any(|p| p.motion == Motion::Pierce));
        assert_eq!(r.cadence_next(), Some(2));
        r.shot_cd = 0;
        fire(&mut r);
        assert_eq!(
            r.shots
                .iter()
                .filter(|p| p.motion == Motion::Reflect)
                .count(),
            2
        );
        assert_eq!(r.cadence_next(), Some(3));
        r.shot_cd = 0;
        fire(&mut r);
        assert!(r.shots.iter().any(|p| p.motion == Motion::TimedPulse));
        assert_eq!(r.queued_rays.len(), 1);
        assert_eq!(r.cadence_next(), Some(1));
        assert_eq!(r.attack_count, 3);
    }
    #[test]
    fn stride_switch_turns_one_existing_round_only_after_real_finite_wake_crossing() {
        let walk = |r: &mut Run, dy, n| {
            for _ in 0..n {
                r.step(Input {
                    dy,
                    ..Default::default()
                });
            }
        };
        let mut r = duel(159);
        fire(&mut r);
        walk(&mut r, 1, 5);
        assert_eq!(r.shots.len(), 1);
        assert!(r.shots[0].vx > 2. && r.shots[0].vy.abs() < 0.01);
        assert!(r.cadence_stride_guides().next().is_some());
        walk(&mut r, -1, 4);
        assert!(r.shots[0].vx > 2.);
        walk(&mut r, -1, 2);
        assert_eq!(r.attack_count, 1);
        assert_eq!(r.shots.len(), 1);
        assert_eq!(r.shots[0].origin, (170., 100.));
        assert!(r.shots[0].vx.abs() < 0.01 && r.shots[0].vy < -2.);
        assert!(r.cadence_stride_guides().next().is_none());
        walk(&mut r, 1, 4);
        assert_eq!(r.shots.len(), 1);
        assert!(
            r.shots[0].vy < -2.,
            "the same round never steers a second time"
        );
    }
    #[test]
    fn stride_switch_does_not_turn_through_solid_cover_or_outside_its_wake() {
        let walk = |r: &mut Run, dx, dy, n| {
            for _ in 0..n {
                r.step(Input {
                    dx,
                    dy,
                    ..Default::default()
                });
            }
        };
        let mut r = duel(159);
        r.layout.cover.push(crate::delve_layout::Rect {
            x: 209,
            y: 94,
            w: 63,
            h: 3,
        });
        fire(&mut r);
        walk(&mut r, 0, 1, 5);
        walk(&mut r, 0, -1, 6);
        assert_eq!(r.shots.len(), 1);
        assert!(r.shots[0].vx > 2. && r.shots[0].vy.abs() < 0.01);
        let mut r = duel(159);
        fire(&mut r);
        walk(&mut r, -1, 1, 5);
        walk(&mut r, 0, -1, 6);
        assert_eq!(r.shots.len(), 1);
        assert!(r.shots[0].vx > 2. && r.shots[0].vy.abs() < 0.01);
    }
    #[test]
    fn stride_switch_mount_and_room_exit_permanently_retire_the_bound_wake() {
        let mut r = duel(159);
        fire(&mut r);
        for _ in 0..5 {
            r.step(Input {
                dy: 1,
                ..Default::default()
            });
        }
        assert!(r.cadence_stride_guides().next().is_some());
        assert!(r.restore_mech_checkpoint("m,7"));
        r.step(Input::default());
        assert_eq!(r.shots[0].motion, Motion::Normal);
        assert!(r.cadence_stride_guides().next().is_none());
        let mut r = duel(159);
        fire(&mut r);
        ticks(&mut r, 4);
        assert!(r.cadence_stride_guides().next().is_some());
        r.enter(1, 0);
        assert!(r.cadence_stride_guides().next().is_none());
        assert!(r.shots.is_empty());
    }
    #[test]
    fn figure_eight_physically_crosses_its_center_twice_then_exits_forward() {
        let mut r = duel(160);
        fire(&mut r);
        ticks(&mut r, 3);
        let center = (r.shots[0].x, r.shots[0].y);
        assert_eq!(center, (190., 100.));
        ticks(&mut r, 6);
        assert!(r.shots[0].x > center.0 + 10. && r.shots[0].y > center.1 + 9.);
        ticks(&mut r, 12);
        assert!(r.shots[0].x > center.0 + 10. && r.shots[0].y < center.1 - 9.);
        ticks(&mut r, 6);
        assert!((r.shots[0].x - center.0).abs() < 0.02);
        assert!((r.shots[0].y - center.1).abs() < 0.02);
        ticks(&mut r, 6);
        assert!(r.shots[0].x < center.0 - 10. && r.shots[0].y > center.1 + 9.);
        ticks(&mut r, 12);
        assert!(r.shots[0].x < center.0 - 10. && r.shots[0].y < center.1 - 9.);
        ticks(&mut r, 6);
        assert!((r.shots[0].x - center.0).abs() < 0.02);
        assert!((r.shots[0].y - center.1).abs() < 0.02);
        ticks(&mut r, 1);
        assert_eq!(r.shots.len(), 1);
        assert_eq!(r.shots[0].motion, Motion::Normal);
        assert!(r.shots[0].x > center.0 && r.shots[0].vx > 0. && r.shots[0].vy == 0.);
    }
    #[test]
    fn figure_eight_sweeps_a_one_pixel_wall_in_the_alternate_lobe() {
        let mut r = duel(160);
        r.layout.cover.push(crate::delve_layout::Rect {
            x: 179,
            y: 107,
            w: 1,
            h: 6,
        });
        fire(&mut r);
        ticks(&mut r, 27);
        assert_eq!(r.shots.len(), 1, "the forward lobe leaves the wall alone");
        ticks(&mut r, 9);
        assert!(
            r.shots.is_empty(),
            "late lobe must stop on a one-pixel plate"
        );
    }
    #[test]
    fn live_tail_hits_where_its_harmless_front_just_passed() {
        let mut r = duel(161);
        r.enemies[0] = foe(183., 100.);
        fire(&mut r);
        ticks(&mut r, 3);
        assert!(r.shots[0].x > r.enemies[0].x);
        assert_eq!(r.enemies[0].hp, 80);
        ticks(&mut r, 7);
        assert_eq!(r.enemies[0].hp, 79);
        assert!(r.cadence_tails().next().is_some());
    }
    #[test]
    fn impact_fan_uses_current_manual_aim_and_excludes_contact_body() {
        let mut r = duel(162);
        r.enemies[0] = foe(204., 100.);
        fire(&mut r);
        for _ in 0..9 {
            r.step(Input {
                ay: -1,
                ..Default::default()
            });
        }
        assert_eq!(r.enemies[0].hp, 80);
        assert_eq!(r.shots.len(), 3);
        assert!(
            r.shots
                .iter()
                .all(|p| p.vy < 0. && p.subshot && p.origin.0 > 188.)
        );
    }
    #[test]
    fn cross_current_uses_real_body_crossing_outside_the_direct_contact() {
        let mut r = duel(163);
        r.enemies[0] = foe(208., 88.);
        r.enemies[0].kind = 2;
        r.enemies[0].windup = 0;
        r.enemies[0].lunge = 6;
        r.enemies[0].attack_dir = (0., 1.);
        fire(&mut r);
        ticks(&mut r, 4);
        assert!(
            r.shots
                .iter()
                .any(|p| p.motion == Motion::Normal && p.vy > 1.)
        );
        let mut r = duel(163);
        r.enemies[0] = foe(208., 88.);
        fire(&mut r);
        ticks(&mut r, 4);
        assert!(
            r.shots
                .iter()
                .any(|p| p.motion == Motion::CrossCurrent && p.vy == 0.)
        );
    }
    #[test]
    fn speed_exchange_uses_two_real_frames_and_keeps_directions_and_count() {
        let mut r = duel(0);
        r.gun_ids[1] = 164;
        fire(&mut r);
        ticks(&mut r, 13);
        r.step(Input {
            weapon_shift: 1,
            ..Default::default()
        });
        assert_eq!(r.active_gun_id(), 164);
        r.px = r.shots[0].x - 6.;
        fire(&mut r);
        assert_eq!(r.shots.len(), 2);
        let p = r
            .shots
            .iter()
            .find(|p| p.motion == Motion::SpeedTagged)
            .unwrap();
        let q = r.shots.iter().find(|p| p.frame == 1).unwrap();
        assert!(p.vx < 4. && q.vx > 5. && p.vy == 0. && q.vy == 0.);
        assert_eq!(r.attack_count, 2);
    }
    #[test]
    fn sightline_uses_actual_hero_position_for_contact_not_ghost_collision() {
        let mk = || {
            let mut r = duel(165);
            r.enemies[0] = foe(240., 100.);
            r.layout.cover = vec![Rect {
                x: 199,
                y: 110,
                w: 35,
                h: 7,
            }];
            r
        };
        let mut r = mk();
        fire(&mut r);
        r.step(Input {
            dy: 1,
            dodge: true,
            ..Default::default()
        });
        ticks(&mut r, 15);
        assert_eq!(r.enemies[0].hp, 80);
        let mut r = mk();
        fire(&mut r);
        ticks(&mut r, 15);
        assert_eq!(r.enemies[0].hp, 79);
    }
}
