// SPDX-License-Identifier: GPL-3.0-only
//! Instruments that convert actual movement, compatible equipment or terrain
//! reactions into a new path. No permanent changes to relics, cover or hazards.
use super::{Input, Motion, PLAYER_R, Run, Shot, Stats, blocked, guardian, move_body, unit};
use super::{
    arena_props::{VENT, VENT_ACTIVE, VENT_HALF},
    ranged_wave_g::line_clear,
};
type Pos = (f32, f32);
pub const FIRST: usize = 110;
pub const LAST: usize = 117;
pub fn milestone_model(depth: usize) -> Option<u16> {
    match depth {
        15 => Some(110),
        44 => Some(116),
        _ => None,
    }
}
pub(super) fn controlled(m: Motion) -> bool {
    matches!(
        m,
        Motion::VentLift
            | Motion::RollingCart
            | Motion::BootTrace
            | Motion::SiblingLeft
            | Motion::SiblingRight
            | Motion::BorrowLining
            | Motion::ParallelRail
            | Motion::BackDrive
            | Motion::EnemyPincers
    )
}
#[derive(Clone, Copy, Debug)]
pub struct Cue {
    pub at: Pos,
    pub dir: Pos,
    pub ttl: u8,
}
#[derive(Clone, Copy)]
struct Trace {
    origin: Pos,
    dir: Pos,
    path: [Pos; 4],
    next: usize,
}
#[derive(Clone, Copy)]
struct Intersection {
    source: Pos,
    direction: Pos,
    contact: Pos,
    ttl: u8,
}
#[derive(Default)]
pub(super) struct Kit {
    vent: Option<(usize, Cue)>,
    cart: Option<Cue>,
    traces: Option<Trace>,
    sibling_block: Option<(Pos, Motion, u8)>,
    lining: Option<(u8, u8)>,
    still: u8,
    moved: Pos,
    intersection: Option<Intersection>,
}
fn plus(a: Pos, b: Pos) -> Pos {
    (a.0 + b.0, a.1 + b.1)
}
fn delta(a: Pos, b: Pos) -> Pos {
    (a.0 - b.0, a.1 - b.1)
}
fn mul(a: Pos, t: f32) -> Pos {
    (a.0 * t, a.1 * t)
}
fn dot(a: Pos, b: Pos) -> f32 {
    a.0 * b.0 + a.1 * b.1
}
fn within(at: Pos, margin: f32) -> bool {
    ((super::X.0 + margin)..=(super::X.1 - margin)).contains(&at.0)
        && ((super::Y.0 + margin)..=(super::Y.1 - margin)).contains(&at.1)
}
fn near(a: Pos, b: Pos, r: f32) -> bool {
    let d = delta(a, b);
    dot(d, d) <= r * r
}
fn crosses(a: Pos, b: Pos, at: Pos, r: f32) -> bool {
    let v = delta(b, a);
    let sq = dot(v, v);
    let t = if sq > 0.001 {
        (dot(delta(at, a), v) / sq).clamp(0., 1.)
    } else {
        0.
    };
    near(plus(a, mul(v, t)), at, r)
}
impl Run {
    pub fn kinetic_lift(&self) -> Option<Cue> {
        self.ranged_k.vent.map(|m| m.1)
    }
    pub fn kinetic_cart(&self) -> Option<Cue> {
        self.ranged_k.cart
    }
    pub(super) fn retarget_kinetic_cart(&mut self, d: Pos) -> bool {
        let Some(c) = self.ranged_k.cart.as_mut() else {
            return false;
        };
        let to = plus(c.at, mul(d, 2.1));
        if !within(to, 8.)
            || blocked(&self.layout.cover, to.0, to.1, 6.)
            || !line_clear(&self.layout.cover, c.at, to)
        {
            return false;
        }
        c.dir = d;
        true
    }
    pub fn kinetic_lining(&self) -> Option<u8> {
        self.ranged_k.lining.map(|m| m.0)
    }
    pub fn kinetic_steady(&self) -> bool {
        self.active_gun_id() == 115 && self.ranged_k.still >= 16
    }
    pub fn kinetic_crossed(&self) -> Option<Pos> {
        self.ranged_k.intersection.map(|m| m.contact)
    }
    pub(super) fn wave_k_tick(&mut self) {
        let cross_live = self.ranged_k.intersection.is_none()
            || self
                .shots
                .iter()
                .any(|p| p.age > 0 && p.motion == Motion::EnemyPincers);
        let k = &mut self.ranged_k;
        if !cross_live {
            k.intersection = None;
        }
        k.vent = k.vent.and_then(|(n, mut m)| {
            m.ttl -= 1;
            (m.ttl > 0
                && self
                    .props
                    .get(n)
                    .is_some_and(|p| !p.spent && p.fuse > 0 && p.fuse <= VENT_ACTIVE))
            .then_some((n, m))
        });
        k.sibling_block = k
            .sibling_block
            .and_then(|(pos, m, t)| (t > 1).then_some((pos, m, t - 1)));
        k.lining = k.lining.and_then(|(b, t)| (t > 1).then_some((b, t - 1)));
        k.intersection = k.intersection.and_then(|mut m| {
            m.ttl -= 1;
            (m.ttl > 0).then_some(m)
        });
    }
    pub(super) fn wave_k_move(&mut self, before: Pos) {
        let k = &mut self.ranged_k;
        k.moved = delta((self.px, self.py), before);
        k.still = if self.dodge == 0 && dot(k.moved, k.moved) < 0.001 {
            k.still.saturating_add(1)
        } else {
            0
        };
    }
    pub(super) fn wave_k_vent(&mut self, p: &Shot, next: Pos) -> bool {
        if p.hostile || p.motion != Motion::VentLift {
            return false;
        }
        let from = (p.x, p.y);
        let Some((n, &v)) = self.props.iter().enumerate().find(|(_, v)| {
            v.kind == VENT
                && !v.spent
                && (1..=VENT_ACTIVE).contains(&v.fuse)
                && crosses(from, next, (v.x, v.y), 8.)
                && line_clear(&self.layout.cover, from, (v.x, v.y))
        }) else {
            return false;
        };
        self.ranged_k.vent = Some((
            n,
            Cue {
                at: (v.x, v.y),
                dir: (0., 1.),
                ttl: 72,
            },
        ));
        true
    }
    pub(super) fn wave_k_ride(&mut self, i: Input) -> bool {
        if self.active_gun_id() != 110 || self.active_melee_tool().is_some() {
            return false;
        }
        let Some((n, m)) = self.ranged_k.vent else {
            return false;
        };
        if self.nearest_vent() != Some(n) {
            return false;
        }
        let current = self.props[n];
        if (current.x, current.y) != m.at
            || current.spent
            || current.fuse == 0
            || current.fuse > VENT_ACTIVE
        {
            return false;
        }
        if i.dy == 0 || self.dodge > 0 {
            return true;
        }
        let old = (self.px, self.py);
        let toward = current.y + i.dy.signum() as f32 * (VENT_HALF - 3.);
        let d = unit(current.x - self.px, toward - self.py);
        let v = mul(d, 19.);
        let dest = plus(old, v);
        if !within(dest, PLAYER_R) || !line_clear(&self.layout.cover, old, dest) {
            return true;
        }
        move_body(
            &self.layout.cover,
            &mut self.px,
            &mut self.py,
            v.0,
            v.1,
            PLAYER_R,
        );
        if old != (self.px, self.py) {
            self.props[n].fuse = 0;
            self.props[n].spent = true;
            self.ranged_k.vent = None;
            self.effect(old.0, old.1, 13., 15, 6);
        }
        true
    }
    pub(super) fn wave_k_plant_cart(&mut self, p: &Shot) -> bool {
        if p.hostile || p.motion != Motion::RollingCart || p.elapsed != 7 {
            return false;
        }
        let at = (p.x, p.y);
        if within(at, 9.) && !blocked(&self.layout.cover, at.0, at.1, 6.) {
            self.ranged_k.cart = Some(Cue {
                at,
                dir: p.heading,
                ttl: 34,
            });
        }
        true
    }
    pub(super) fn wave_k_cart_move(&mut self) {
        let Some(mut c) = self.ranged_k.cart.take() else {
            return;
        };
        let old = c.at;
        c.ttl -= 1;
        let v = mul(c.dir, 2.1);
        let at = plus(old, v);
        if c.ttl == 0
            || !within(at, 8.)
            || blocked(&self.layout.cover, at.0, at.1, 6.)
            || !line_clear(&self.layout.cover, old, at)
        {
            return;
        }
        c.at = at;
        self.ranged_k.cart = Some(c);
        for e in &mut self.enemies {
            if e.hp <= 0
                || guardian(e.kind)
                || !near((e.x, e.y), at, 12.)
                || !line_clear(&self.layout.cover, (e.x, e.y), at)
            {
                continue;
            }
            let r = e.radius();
            move_body(&self.layout.cover, &mut e.x, &mut e.y, v.0, v.1, r);
        }
        if self.dodge == 0
            && near((self.px, self.py), at, 12.)
            && line_clear(&self.layout.cover, (self.px, self.py), at)
        {
            move_body(
                &self.layout.cover,
                &mut self.px,
                &mut self.py,
                v.0,
                v.1,
                PLAYER_R,
            );
        }
    }
    pub(super) fn wave_k_can_fire(&self, gun: usize) -> bool {
        let m = match gun {
            112 => Motion::BootTrace,
            113 => Motion::SiblingLeft,
            116 => Motion::BackDrive,
            117 => Motion::EnemyPincers,
            _ => return true,
        };
        !self.shots.iter().any(|p| {
            !p.hostile
                && p.age > 0
                && (p.motion == m || (gun == 113 && p.motion == Motion::SiblingRight))
        })
    }
    pub(super) fn wave_k_start_trace(&mut self, gun: usize, echo: bool, at: Pos, dir: Pos) {
        if gun == 117 && !echo {
            self.ranged_k.intersection = None;
        }
        if gun == 112 && !echo {
            let path = self.trail;
            self.ranged_k.traces = Some(Trace {
                origin: at,
                dir,
                path,
                next: 0,
            });
        }
    }
    pub(super) fn wave_k_trace(&mut self, p: &mut Shot) {
        if p.motion != Motion::BootTrace {
            return;
        }
        let Some(t) = self
            .ranged_k
            .traces
            .as_mut()
            .filter(|t| t.origin == p.origin)
        else {
            return;
        };
        let at = (p.x, p.y);
        while t.next < t.path.len() && near(at, t.path[t.next], 1.4) {
            t.next += 1;
        }
        if let Some(next) = t.path.get(t.next).copied() {
            let d = delta(next, at);
            let v = mul(unit(d.0, d.1), p.speed.min(dot(d, d).sqrt()));
            if within(next, 0.) && line_clear(&self.layout.cover, at, next) {
                (p.vx, p.vy) = v;
                return;
            }
        }
        p.heading = t.dir;
        (p.vx, p.vy) = mul(t.dir, p.speed);
        p.motion = Motion::Normal;
        p.bounce = 0;
        self.ranged_k.traces = None;
    }
    pub(super) fn wave_k_wall_sibling(&mut self, p: &Shot) -> bool {
        if !matches!(p.motion, Motion::SiblingLeft | Motion::SiblingRight) {
            return false;
        }
        if self.ranged_k.sibling_block.is_none() {
            self.ranged_k.sibling_block = Some((p.origin, p.motion, 3));
        }
        true
    }
    pub(super) fn wave_k_sibling(&mut self, p: &mut Shot) {
        let Some((at, other, _)) = self.ranged_k.sibling_block else {
            return;
        };
        if p.origin != at
            || p.motion == other
            || !matches!(p.motion, Motion::SiblingLeft | Motion::SiblingRight)
        {
            return;
        }
        let sign = if other == Motion::SiblingLeft {
            1.
        } else {
            -1.
        };
        let d = super::rotate(p.heading, sign * 0.39);
        let v = mul(d, p.speed);
        let from = (p.x, p.y);
        if !within(plus(from, v), 0.) || !line_clear(&self.layout.cover, from, plus(from, v)) {
            return;
        }
        p.heading = d;
        (p.vx, p.vy) = v;
        p.motion = Motion::Normal;
        p.bounce = 0;
        p.age = p.age.min(32);
        self.ranged_k.sibling_block = None;
        self.effect(from.0, from.1, 8., 13, 6);
    }
    pub(super) fn wave_k_draw(&mut self, donor: Option<super::FusedGun>) {
        self.ranged_k.lining = None;
        if self.active_gun_id() != 114 {
            return;
        }
        let Some(donor) = donor else {
            return;
        };
        let own = self.active_gun().map_or(0, |g| g.relics);
        let available = donor.relics & !own & 3;
        if available != 0 {
            self.ranged_k.lining = Some((1 << available.trailing_zeros(), 90));
        }
    }
    pub(super) fn wave_k_borrowed_stats(&mut self, gun: usize, echo: bool, mut s: Stats) -> Stats {
        if gun != 114 || echo {
            return s;
        }
        let Some((b, _)) = self.ranged_k.lining.take() else {
            return s;
        };
        if b == 1 {
            s.bounce = s.bounce.max(1);
            s.pulse = true;
        }
        if b == 2 {
            s.mark = true;
            s.chain = true;
        }
        s
    }
    pub(super) fn wave_k_parallel(
        &mut self,
        gun: usize,
        echo: bool,
        at: Pos,
        dir: Pos,
    ) -> Option<[Option<Pos>; 2]> {
        if gun != 115 || echo || self.ranged_k.still < 16 {
            return None;
        }
        let origin = [-11., 11.].map(|n| {
            let q = plus(at, mul((-dir.1, dir.0), n));
            (within(q, 0.) && line_clear(&self.layout.cover, at, q)).then_some(q)
        });
        if origin.iter().all(Option::is_none) {
            return None;
        }
        self.ranged_k.still = 0;
        Some(origin)
    }
    pub(super) fn wave_k_back_drive(&self, p: &mut Shot) -> Option<bool> {
        if p.motion != Motion::BackDrive {
            return None;
        }
        if self.active_gun_id() != 116 || self.active_melee_tool().is_some() {
            return Some(false);
        }
        let step = self.ranged_k.moved;
        if self.dodge > 0 || dot(step, p.heading) > -0.4 {
            p.vx = 0.;
            p.vy = 0.;
            return Some(true);
        }
        (p.vx, p.vy) = mul(p.heading, p.speed);
        None
    }
    pub(super) fn wave_k_cross(&mut self, shots: &mut [Shot]) {
        for i in 0..shots.len() {
            let a = &shots[i];
            if a.hostile || a.motion != Motion::EnemyPincers || a.age == 0 {
                continue;
            }
            let p = (a.x, a.y);
            let dir = a.heading;
            let Some((source, direction, at)) = shots.iter().find_map(|b| {
                if !b.hostile || b.age == 0 || b.motion != Motion::Normal {
                    return None;
                }
                if self.ranged_k.intersection.is_some_and(|c| {
                    near(c.source, b.origin, 2.) && dot(c.direction, b.heading) > 0.99
                }) {
                    return None;
                }
                let q = (b.x, b.y);
                let rel = delta(p, q);
                let dv = delta((a.vx, a.vy), (b.vx, b.vy));
                let sq = dot(dv, dv);
                let t = if sq > 0.001 {
                    (-dot(rel, dv) / sq).clamp(0., 1.)
                } else {
                    0.
                };
                let x = plus(p, mul((a.vx, a.vy), t));
                let y = plus(q, mul((b.vx, b.vy), t));
                (within(x, 0.)
                    && within(y, 0.)
                    && near(x, y, 4.)
                    && line_clear(&self.layout.cover, p, x)
                    && line_clear(&self.layout.cover, q, y)
                    && line_clear(&self.layout.cover, x, y))
                .then_some((b.origin, b.heading, x))
            }) else {
                continue;
            };
            if self.ranged_k.intersection.take().is_some() {
                shots[i].age = 0;
                for side in [-0.73, 0.73] {
                    let d = super::rotate(dir, side);
                    self.friendly(at.0, at.1, d, Stats::default(), true, false, 0);
                }
                self.effect(at.0, at.1, 10., 14, 6);
            } else {
                self.ranged_k.intersection = Some(Intersection {
                    source,
                    direction,
                    contact: at,
                    ttl: 25,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::delve::{Enemy, Mode, Prop, Rect};
    fn foe(x: f32, y: f32) -> Enemy {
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
        r.enemies = vec![foe(330., 160.)];
        r.auto_aim = false;
        (r.px, r.py) = (170., 100.);
        r.trail = [(170., 100.); 4];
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
    fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect { x, y, w, h }
    }
    fn bullet(r: &mut Run, x: f32, y: f32, d: Pos) {
        r.friendly(x, y, d, r.build.stats(), false, false, 0);
        r.shots.last_mut().unwrap().hostile = true;
    }
    #[test]
    fn vent_lift_needs_real_running_vent_intent_and_spends_that_fixture() {
        let mut r = duel(110);
        r.props = vec![Prop {
            x: 204.,
            y: 100.,
            kind: VENT,
            fuse: 95,
            spent: false,
        }];
        fire(&mut r);
        ticks(&mut r, 7);
        assert!(r.kinetic_lift().is_some());
        for _ in 0..10 {
            r.step(Input {
                dx: 1,
                ..Default::default()
            });
        }
        r.step(Input {
            forge: true,
            ..Default::default()
        });
        assert!(!r.props[0].spent);
        assert!(r.kinetic_lift().is_some());
        r.step(Input {
            forge: true,
            dy: 1,
            ..Default::default()
        });
        assert!(r.py > 116.);
        assert!(r.props[0].spent);
        assert!(r.kinetic_lift().is_none());
        assert_eq!(r.dodge, 0);
        assert_eq!(r.invuln, 0);
    }
    #[test]
    fn cart_pushes_a_real_enemy_along_floor_until_solid_cover() {
        let mut r = duel(111);
        r.layout.cover.push(rect(256, 88, 6, 24));
        r.enemies[0] = foe(225., 100.);
        fire(&mut r);
        ticks(&mut r, 12);
        assert!(r.kinetic_cart().is_some());
        ticks(&mut r, 20);
        assert!(r.kinetic_cart().is_none());
        assert!(r.enemies[0].x > 228. && r.enemies[0].x < 250.);
        assert_eq!(r.enemies[0].hp, 80);
    }
    #[test]
    fn trace_replays_completed_footsteps_before_releasing_original_aim() {
        let mut r = duel(112);
        for _ in 0..4 {
            r.step(Input {
                dx: 1,
                ..Default::default()
            });
        }
        r.step(Input {
            dy: -1,
            ax: 1,
            fire: true,
            ..Default::default()
        });
        let head = r.shots[0].origin;
        assert!(r.shots[0].y > head.1 + 0.8 && r.shots[0].motion == Motion::BootTrace);
        ticks(&mut r, 2);
        assert!(r.shots[0].x < head.0 - 1.);
        ticks(&mut r, 5);
        assert!(r.shots[0].motion == Motion::Normal && r.shots[0].vx > 0.);
        let mut stand = duel(112);
        fire(&mut stand);
        assert!(stand.shots[0].motion == Motion::Normal && stand.shots[0].vx > 0.);
    }
    #[test]
    fn first_sibling_wall_contact_turns_surviving_ray_without_new_ammo() {
        let mut r = duel(113);
        r.layout.cover.push(rect(199, 83, 7, 12));
        fire(&mut r);
        ticks(&mut r, 12);
        assert_eq!(r.shots.len(), 1);
        assert_eq!(r.shots[0].motion, Motion::Normal);
        assert!(r.shots[0].heading.1 > 0.5);
        let mut r = duel(113);
        fire(&mut r);
        ticks(&mut r, 12);
        assert_eq!(r.shots.len(), 2);
        assert!(r.shots.iter().all(|p| p.heading.1.abs() < 0.4));
    }
    #[test]
    fn first_borrowed_ray_uses_actual_previous_relic_and_leaves_both_loadouts_unchanged() {
        let mut r = duel(4);
        r.gun_ids[1] = 114;
        r.fusion.slots[0].as_mut().unwrap().relics = 2;
        r.step(Input {
            weapon_shift: 1,
            ..Default::default()
        });
        assert_eq!(r.active_gun_id(), 114);
        assert_eq!(r.kinetic_lining(), Some(2));
        fire(&mut r);
        assert!(r.shots[0].stats.is_some_and(|s| s.mark && s.chain));
        assert!(r.kinetic_lining().is_none());
        assert_eq!(r.fusion.slots[0].unwrap().relics, 2);
        assert_eq!(r.fusion.slots[1].unwrap().relics, 0);
        r.shot_cd = 0;
        fire(&mut r);
        assert!(r.shots[1].stats.is_some_and(|s| !s.mark && !s.chain));
    }
    #[test]
    fn steady_parallel_rays_have_real_separate_origins_and_obey_cover() {
        let mut r = duel(115);
        ticks(&mut r, 17);
        assert!(r.kinetic_steady());
        fire(&mut r);
        assert_eq!(r.shots.len(), 2);
        assert_eq!(r.shots[0].heading, r.shots[1].heading);
        assert_eq!((r.shots[0].origin.1, r.shots[1].origin.1), (89., 111.));
        let mut r = duel(115);
        r.layout.cover.push(rect(167, 88, 7, 6));
        ticks(&mut r, 17);
        fire(&mut r);
        assert_eq!(r.shots.len(), 1);
        assert_eq!(r.shots[0].origin.1, 111.);
        let mut r = duel(115);
        ticks(&mut r, 17);
        r.step(Input {
            dy: 1,
            ax: 1,
            fire: true,
            ..Default::default()
        });
        assert_eq!(r.shots.len(), 1);
        assert_eq!(r.shots[0].origin.1, r.py);
    }
    #[test]
    fn backdrive_advances_only_during_actual_opposite_motion() {
        let mut r = duel(116);
        fire(&mut r);
        ticks(&mut r, 5);
        let x = r.shots[0].x;
        assert_eq!(x, 170.);
        r.step(Input {
            dx: 1,
            ..Default::default()
        });
        assert_eq!(r.shots[0].x, x);
        r.step(Input {
            dx: -1,
            ..Default::default()
        });
        let moved = r.shots[0].x;
        assert!(moved > x + 3.);
        ticks(&mut r, 2);
        assert_eq!(r.shots[0].x, moved);
    }
    #[test]
    fn two_distinct_incoming_trajectories_unlock_exactly_two_fixed_spokes() {
        let mut r = duel(117);
        fire(&mut r);
        bullet(&mut r, 208., 100., (-1., 0.));
        ticks(&mut r, 4);
        assert!(r.kinetic_crossed().is_some());
        assert!(r.shots.iter().any(|p| p.motion == Motion::EnemyPincers));
        bullet(&mut r, 224., 101., (-1., 0.));
        ticks(&mut r, 5);
        let real = r.shots.iter().filter(|p| !p.hostile).collect::<Vec<_>>();
        assert_eq!(real.len(), 2);
        assert!(
            real.iter()
                .all(|p| p.motion == Motion::Normal && p.subshot && p.pair.is_none())
        );
        assert!(real[0].vy * real[1].vy < 0.);
        assert!(r.kinetic_crossed().is_none());
    }
}
