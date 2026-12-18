// SPDX-License-Identifier: GPL-3.0-only
//! Readable geometric tools. All rays retain ordinary terrain collisions;
//! constructed profiles differ by geometry or actual arena state, not HP.
use super::ranged_wave_g::line_clear;
use super::{Enemy, Motion, Run, Shot, blocked, unit};
type Pos = (f32, f32);
pub const FIRST: usize = 150;
pub const LAST: usize = 157;
pub fn milestone_model(depth: usize) -> Option<u16> {
    match depth {
        30 => Some(153),
        37 => Some(155),
        _ => None,
    }
}
pub(super) fn controlled(m: Motion) -> bool {
    matches!(
        m,
        Motion::DistrictLens
            | Motion::LineRake
            | Motion::DeadZone
            | Motion::HollowFrame
            | Motion::HollowRing
            | Motion::BodyRebound
            | Motion::CornerGuide
            | Motion::CenterTurn
    )
}
#[derive(Clone, Copy, Debug)]
pub struct Stroke {
    pub a: Pos,
    pub b: Pos,
    pub ttl: u8,
}
#[derive(Clone, Copy)]
struct Ring {
    at: Pos,
    tick: u8,
    hit: u64,
}
#[derive(Clone, Copy)]
struct Corner {
    origin: Pos,
    via: Pos,
    goal: Pos,
    ttl: u8,
}
#[derive(Default)]
pub(super) struct Kit {
    stroke: Option<Stroke>,
    ring: Option<Ring>,
    corner: Option<Corner>,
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
fn d2(a: Pos, b: Pos) -> f32 {
    let d = delta(a, b);
    dot(d, d)
}
fn inside((x, y): Pos) -> bool {
    (super::X.0..=super::X.1).contains(&x) && (super::Y.0..=super::Y.1).contains(&y)
}
fn nearest(a: Pos, b: Pos, p: Pos) -> Pos {
    let d = delta(b, a);
    let q = dot(d, d);
    let t = if q > 0.001 {
        (dot(delta(p, a), d) / q).clamp(0., 1.)
    } else {
        0.
    };
    plus(a, mult(d, t))
}
fn frame_aspects(p: &Shot) -> Option<(bool, bool, f32)> {
    let width = (9. + f32::from(p.elapsed) * 0.16).min(14.);
    match p.motion {
        Motion::HollowFrame => Some((true, true, width)),
        Motion::FrameLeft => Some((true, false, width)),
        Motion::FrameRight => Some((false, true, width)),
        _ => None,
    }
}
pub(super) fn frame_body(cover: &[super::Rect], p: &Shot, e: &Enemy) -> Option<bool> {
    let (l, r, width) = frame_aspects(p)?;
    let o = (p.x, p.y);
    let q = (e.x, e.y);
    let f = p.heading;
    let side = (-f.1, f.0);
    let probe = |d| {
        let side_point = plus(o, mult(side, d));
        let rel = delta(q, side_point);
        let length = (dot(rel, f).abs() - 2.8).max(0.);
        let depth = (dot(rel, side).abs() - 0.7).max(0.);
        length * length + depth * depth <= e.radius().powi(2)
            && line_clear(cover, o, side_point)
            && line_clear(cover, side_point, q)
    };
    Some((l && probe(-width)) || (r && probe(width)))
}
pub(super) fn frame_clip(cover: &[super::Rect], p: &mut Shot, next: Pos) -> bool {
    let Some((l, r, width)) = frame_aspects(p) else {
        return false;
    };
    let n = (-p.heading.1, p.heading.0);
    let from = (p.x, p.y);
    let survives = |d| {
        let old = plus(from, mult(n, d));
        let to = plus(next, mult(n, d));
        inside(to) && line_clear(cover, next, to) && line_clear(cover, old, to)
    };
    let (l, r) = (l && survives(-width), r && survives(width));
    match (l, r) {
        (true, true) => false,
        (true, false) => {
            p.motion = Motion::FrameLeft;
            false
        }
        (false, true) => {
            p.motion = Motion::FrameRight;
            false
        }
        (false, false) => true,
    }
}

impl Run {
    pub fn work_stroke(&self) -> Option<Stroke> {
        self.ranged_p.stroke
    }
    pub fn work_ring(&self) -> Option<(Pos, u8)> {
        self.ranged_p.ring.map(|r| (r.at, 8 + r.tick * 2))
    }
    pub fn work_corner(&self) -> Option<(Pos, Pos)> {
        self.ranged_p.corner.map(|c| (c.via, c.goal))
    }
    pub fn work_frames(&self) -> impl Iterator<Item = (Pos, Pos, bool, bool, f32)> + '_ {
        self.shots
            .iter()
            .filter_map(|p| frame_aspects(p).map(|(l, r, x)| ((p.x, p.y), p.heading, l, r, x)))
    }
    pub(super) fn wave_p_tick(&mut self) {
        let k = &mut self.ranged_p;
        k.stroke = k.stroke.and_then(|mut s| {
            s.ttl -= 1;
            (s.ttl > 0).then_some(s)
        });
        k.corner = k.corner.and_then(|mut c| {
            c.ttl -= 1;
            (c.ttl > 0).then_some(c)
        });
    }
    pub(super) fn wave_p_can_fire(&self, gun: usize) -> bool {
        if gun == 156 {
            !self
                .shots
                .iter()
                .any(|p| p.motion == Motion::CornerGuide && !p.hostile && p.age > 0)
        } else {
            true
        }
    }
    pub(super) fn wave_p_sector(
        &self,
        gun: usize,
        echo: bool,
    ) -> Option<&'static [(f32, u8, Motion)]> {
        if gun != 150 || echo {
            return None;
        }
        Some(match self.layout.zone {
            0 => &[(0., 0, Motion::Normal), (0., 6, Motion::Normal)],
            1 => &[
                (-0.27, 0, Motion::Normal),
                (0., 0, Motion::Normal),
                (0.27, 0, Motion::Normal),
            ],
            2 => &[(-0.19, 0, Motion::Swerve), (0.19, 4, Motion::Stall)],
            _ => &[(0., 0, Motion::Return)],
        })
    }
    pub(super) fn wave_p_rake(&mut self, p: &mut Shot) -> Option<bool> {
        if p.motion != Motion::LineRake {
            return None;
        }
        if p.elapsed > 11 {
            return Some(false);
        }
        if p.elapsed % 2 == 0 {
            return Some(true);
        }
        let old = (p.x, p.y);
        let mut end = old;
        let mut stopped = false;
        for _ in 0..5 {
            let to = plus(end, mult(p.heading, 3.));
            if !inside(to) || !line_clear(&self.layout.cover, end, to) {
                stopped = true;
                break;
            }
            end = to;
        }
        if end == old {
            return Some(false);
        }
        self.ranged_p.stroke = Some(Stroke {
            a: old,
            b: end,
            ttl: 5,
        });
        let targets = self
            .enemies
            .iter()
            .enumerate()
            .filter_map(|(n, e)| {
                let at = (e.x, e.y);
                let q = nearest(old, end, at);
                (e.hp > 0
                    && p.hit_mask & super::hit_bit(n) == 0
                    && d2(at, q) <= (e.radius() + 1.4).powi(2)
                    && line_clear(&self.layout.cover, q, at))
                .then_some((n, q))
            })
            .collect::<Vec<_>>();
        for (n, at) in targets {
            (p.x, p.y) = at;
            self.impact(p, n, p.stats.unwrap_or_default());
            p.hit_mask |= super::hit_bit(n);
        }
        (p.x, p.y) = end;
        Some(!stopped)
    }
    pub(super) fn wave_p_dead_zone(&self, p: &Shot) -> bool {
        p.motion == Motion::DeadZone && d2(p.origin, (p.x, p.y)) < 31. * 31.
    }
    pub(super) fn wave_p_ring_plant(&mut self, p: &Shot) -> bool {
        if p.motion != Motion::HollowRing || p.hostile || p.elapsed != 9 {
            return false;
        }
        self.ranged_p.ring = Some(Ring {
            at: (p.x, p.y),
            tick: 0,
            hit: 0,
        });
        true
    }
    pub(super) fn wave_p_ring_step(&mut self) {
        let Some(mut ring) = self.ranged_p.ring.take() else {
            return;
        };
        if ring.tick >= 12 {
            return;
        }
        ring.tick += 1;
        let r = f32::from(8 + ring.tick * 2);
        for n in 0..self.enemies.len() {
            let e = &self.enemies[n];
            let pos = (e.x, e.y);
            let dd = d2(pos, ring.at);
            let bit = super::hit_bit(n);
            if e.hp > 0
                && ring.hit & bit == 0
                && dd >= (r - 2.).powi(2)
                && dd <= (r + 2.).powi(2)
                && line_clear(&self.layout.cover, ring.at, pos)
            {
                self.damage(n, 1);
                ring.hit |= bit;
            }
        }
        self.ranged_p.ring = Some(ring);
    }
    pub(super) fn wave_p_rebound(&mut self, p: &mut Shot, n: usize) -> bool {
        if p.motion != Motion::BodyRebound {
            return false;
        }
        let at = (p.x, p.y);
        let d = mult(p.heading, -1.);
        if !line_clear(&self.layout.cover, at, plus(at, mult(d, p.speed))) {
            return false;
        }
        p.heading = d;
        (p.vx, p.vy) = mult(d, p.speed);
        p.motion = Motion::Normal;
        p.hit_mask |= super::hit_bit(n);
        p.bounce = 0;
        p.pair = None;
        p.subshot = true;
        p.age = p.age.min(37);
        self.effect(at.0, at.1, 8., 11, 2);
        true
    }
    pub(super) fn wave_p_corner_aim(&mut self, gun: usize, echo: bool, at: Pos, aim: Pos) -> Pos {
        if gun != 156 || echo {
            return aim;
        }
        self.ranged_p.corner = None;
        let Some(e) = self
            .aim_target
            .and_then(|n| self.enemies.get(n))
            .filter(|e| e.hp > 0)
        else {
            return aim;
        };
        let goal = (e.x, e.y);
        let distance = d2(at, goal).sqrt();
        if !(32. ..=137.).contains(&distance) || !line_clear(&self.layout.cover, at, goal) {
            return aim;
        }
        let mut best = None;
        for r in &self.layout.cover {
            for (x, y) in [
                (r.x - 5, r.y - 5),
                (r.x + r.w + 5, r.y - 5),
                (r.x - 5, r.y + r.h + 5),
                (r.x + r.w + 5, r.y + r.h + 5),
            ] {
                let v = (x as f32, y as f32);
                let leg = d2(at, v);
                let end = d2(goal, v);
                let sum = leg.sqrt() + end.sqrt();
                let dv = delta(v, at);
                let d = unit(dv.0, dv.1);
                if !inside(v)
                    || leg < 16. * 16.
                    || end < 13. * 13.
                    || sum > distance * 1.46
                    || dot(d, aim) > 0.978
                    || dot(d, aim) < 0.58
                    || best.is_some_and(|(old, _, _)| sum >= old)
                    || blocked(&self.layout.cover, v.0, v.1, 2.)
                    || !line_clear(&self.layout.cover, at, v)
                    || !line_clear(&self.layout.cover, v, goal)
                {
                    continue;
                }
                best = Some((sum, v, d));
            }
        }
        if let Some((_, via, d)) = best {
            self.ranged_p.corner = Some(Corner {
                origin: at,
                via,
                goal,
                ttl: 62,
            });
            d
        } else {
            aim
        }
    }
    pub(super) fn wave_p_corner_step(&mut self, p: &mut Shot) {
        if p.motion != Motion::CornerGuide {
            return;
        }
        let Some(c) = self.ranged_p.corner.filter(|c| c.origin == p.origin) else {
            return;
        };
        let at = (p.x, p.y);
        let next = plus(at, (p.vx, p.vy));
        if d2(nearest(at, next, c.via), c.via) > 2.8 * 2.8
            || !line_clear(&self.layout.cover, at, c.via)
            || !line_clear(&self.layout.cover, c.via, c.goal)
        {
            return;
        }
        (p.x, p.y) = c.via;
        let d = delta(c.goal, c.via);
        let d = unit(d.0, d.1);
        p.heading = d;
        (p.vx, p.vy) = mult(d, p.speed);
        p.motion = Motion::Normal;
        self.ranged_p.corner = None;
        self.effect(c.via.0, c.via.1, 8., 14, 6);
    }
    pub(super) fn wave_p_center(&mut self, p: &mut Shot) {
        if p.motion != Motion::CenterTurn {
            return;
        }
        let center = (192., 108.);
        let at = (p.x, p.y);
        let next = plus(at, (p.vx, p.vy));
        if d2(at, center) <= 25. * 25.
            || d2(next, center) > 25. * 25.
            || !line_clear(&self.layout.cover, at, center)
        {
            return;
        }
        let n = delta(next, center);
        let d = unit(-n.1, n.0);
        let a = if dot(d, p.heading) >= 0. {
            d
        } else {
            mult(d, -1.)
        };
        let v = mult(a, p.speed);
        if !inside(plus(at, v)) || !line_clear(&self.layout.cover, at, plus(at, v)) {
            return;
        }
        p.heading = a;
        (p.vx, p.vy) = v;
        p.motion = Motion::Normal;
        p.age = p.age.min(48);
        self.effect(at.0, at.1, 10., 14, 6);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::delve::{Input, Mode, Rect};
    fn foe(x: f32, y: f32) -> Enemy {
        Enemy {
            x,
            y,
            kind: 0,
            hp: 80,
            max_hp: 80,
            windup: 800,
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
        r.enemies = vec![foe(329., 163.)];
        r.auto_aim = false;
        (r.px, r.py) = (170., 100.);
        r
    }
    fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect { x, y, w, h }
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
    fn district_lens_emits_four_distinct_patterns_in_real_district_layouts() {
        let mut signatures = std::collections::HashSet::new();
        for (z, room) in [0, 12, 24, 36].into_iter().enumerate() {
            let mut r = duel(150);
            assert!((1..1000).any(|s| {
                r.resume_seeded(room, 0, 1, s);
                r.mode == Mode::Fight
            }));
            r.gun_ids[0] = 150;
            r.layout.cover.clear();
            r.props.clear();
            r.enemies = vec![foe(326., 151.)];
            (r.px, r.py) = (170., 100.);
            assert_eq!(r.layout.zone, z);
            fire(&mut r);
            let mut pattern = r
                .shots
                .iter()
                .filter(|s| !s.hostile)
                .map(|q| (0, q.motion, q.heading.0.to_bits(), q.heading.1.to_bits()))
                .collect::<Vec<_>>();
            pattern.extend(
                r.queued_rays
                    .iter()
                    .map(|q| (q.frames, q.motion, q.dir.0.to_bits(), q.dir.1.to_bits())),
            );
            assert!(signatures.insert(pattern));
        }
        assert_eq!(signatures.len(), 4);
    }
    #[test]
    fn line_rake_sweeps_true_segments_once_per_body_and_stops_at_thin_cover() {
        let mut r = duel(151);
        r.enemies = vec![foe(188., 100.), foe(221., 100.)];
        fire(&mut r);
        assert!(r.work_stroke().is_some());
        ticks(&mut r, 12);
        assert_eq!((r.enemies[0].hp, r.enemies[1].hp), (79, 79));
        let mut r = duel(151);
        r.enemies[0] = foe(219., 100.);
        r.layout.cover.push(rect(197, 89, 1, 22));
        fire(&mut r);
        ticks(&mut r, 12);
        assert_eq!(r.enemies[0].hp, 80);
    }
    #[test]
    fn dead_zone_ignores_all_close_bodies_not_only_the_first_one() {
        let mut r = duel(152);
        r.enemies = vec![foe(183., 100.), foe(191., 101.), foe(225., 100.)];
        fire(&mut r);
        ticks(&mut r, 14);
        assert_eq!(
            r.enemies.iter().map(|e| e.hp).collect::<Vec<_>>(),
            [80, 80, 79]
        );
    }
    #[test]
    fn hollow_frame_keeps_the_center_empty_and_loses_only_the_wall_side() {
        let mut r = duel(153);
        r.enemies = vec![foe(188., 100.), foe(218., 111.)];
        r.layout.cover.push(rect(188, 87, 8, 8));
        fire(&mut r);
        ticks(&mut r, 5);
        assert!(r.shots.iter().any(|s| s.motion == Motion::FrameRight));
        ticks(&mut r, 10);
        assert_eq!((r.enemies[0].hp, r.enemies[1].hp), (80, 79));
    }
    #[test]
    fn growing_ring_only_hits_its_front_once_and_leaves_its_real_center_empty() {
        let mut r = duel(154);
        r.enemies.push(foe(326., 160.));
        fire(&mut r);
        ticks(&mut r, 8);
        let (at, _) = r.work_ring().unwrap();
        (r.enemies[0].x, r.enemies[0].y) = at;
        (r.enemies[1].x, r.enemies[1].y) = plus(at, (22., 0.));
        ticks(&mut r, 13);
        assert!(r.work_ring().is_none());
        assert_eq!((r.enemies[0].hp, r.enemies[1].hp), (80, 79));
    }
    #[test]
    fn post_hit_rebound_returns_to_a_second_body_without_hitting_first_twice() {
        let mut r = duel(155);
        r.enemies = vec![foe(192., 100.), foe(146., 100.)];
        fire(&mut r);
        ticks(&mut r, 15);
        assert_eq!((r.enemies[0].hp, r.enemies[1].hp), (79, 79));
        let mut r = duel(155);
        fire(&mut r);
        ticks(&mut r, 15);
        assert!(
            r.shots
                .iter()
                .any(|p| p.motion == Motion::BodyRebound && p.vx > 0.)
        );
    }
    #[test]
    fn visible_corner_use_actual_autoaim_then_turn_once_without_teleporting() {
        let mut r = duel(156);
        (r.px, r.py) = (150., 100.);
        r.enemies[0] = foe(235., 100.);
        r.layout.cover.push(rect(171, 115, 16, 12));
        r.auto_aim = true;
        r.aim_manual = (1., 0.);
        r.step(Input {
            fire: true,
            ..Default::default()
        });
        assert_eq!(r.aim_target, Some(0));
        let (via, goal) = r.work_corner().unwrap();
        assert_eq!(goal, (235., 100.));
        assert!(via.1 > 100.);
        ticks(&mut r, 7);
        assert!(r.work_corner().is_none());
        assert!(
            r.shots
                .iter()
                .any(|p| p.motion == Motion::Normal && p.vy < 0.)
        );
        let mut r = duel(156);
        (r.px, r.py) = (150., 100.);
        r.enemies[0] = foe(235., 100.);
        r.layout.cover.push(rect(171, 115, 16, 12));
        r.auto_aim = true;
        fire(&mut r);
        assert!(r.work_corner().is_none(), "manual aiming must stay direct");
    }
    #[test]
    fn center_turn_occurs_only_during_open_physical_center_approach() {
        let mut r = duel(157);
        (r.px, r.py) = (154., 95.);
        fire(&mut r);
        ticks(&mut r, 8);
        assert!(
            r.shots
                .iter()
                .any(|p| p.motion == Motion::Normal && p.vy.abs() > 2.)
        );
        let mut r = duel(157);
        (r.px, r.py) = (154., 95.);
        r.layout.cover.push(rect(180, 98, 11, 20));
        fire(&mut r);
        ticks(&mut r, 8);
        assert!(
            r.shots
                .iter()
                .any(|p| p.motion == Motion::CenterTurn && p.vy == 0.)
        );
    }
}
