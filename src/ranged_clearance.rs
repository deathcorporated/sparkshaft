// SPDX-License-Identifier: GPL-3.0-only
//! Exact contact silhouettes, allied projectile steering and transient marks.
//! Old protectors, magic, room geometry and save state are never changed.
use super::{Motion, Run, Shot, guardian, hit_bit, line_clear, move_body, rotate, unit};

pub const COUNT: usize = 6;
pub const FIRST: usize = crate::gun_catalog::CLEARANCE_FIRST;
pub const LAST: usize = FIRST + COUNT - 1;
pub(super) fn controlled(m: Motion) -> bool {
    matches!(
        m,
        Motion::ClearanceNotch
            | Motion::ClearanceTangent
            | Motion::ClearanceArcLeft
            | Motion::ClearanceArcRight
            | Motion::ClearancePress
            | Motion::ClearanceShell
            | Motion::ClearanceStroke
            | Motion::ClearanceTail
    )
}
type Pos = (f32, f32);
#[derive(Clone, Copy, Debug)]
struct Wake {
    target: usize,
    lo: Pos,
    hi: Pos,
    ttl: u8,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mark {
    Notch,
    Arc,
    Stroke,
    Tail,
}
#[derive(Clone, Copy, Debug)]
pub struct Cue {
    pub a: Pos,
    pub b: Pos,
    pub radius: f32,
    pub mark: Mark,
}
#[derive(Default)]
pub(super) struct Kit {
    before: Vec<Option<Pos>>,
    wake: Option<Wake>,
    notched: Option<(usize, u8)>,
    pub(super) tail_turns: u32,
}
fn dot(a: Pos, b: Pos) -> f32 {
    a.0 * b.0 + a.1 * b.1
}
fn add(a: Pos, b: Pos) -> Pos {
    (a.0 + b.0, a.1 + b.1)
}
fn sub(a: Pos, b: Pos) -> Pos {
    (a.0 - b.0, a.1 - b.1)
}
fn mul(a: Pos, z: f32) -> Pos {
    (a.0 * z, a.1 * z)
}
fn norm(a: Pos) -> Pos {
    unit(a.0, a.1)
}
fn perp(a: Pos) -> Pos {
    (-a.1, a.0)
}
fn sq(v: Pos) -> f32 {
    dot(v, v)
}
fn at(p: &Shot) -> Pos {
    (p.x, p.y)
}
fn direct(p: &Shot) -> bool {
    !p.hostile && !p.subshot && !p.bounced
}
fn segment(a: Pos, b: Pos, p: Pos) -> f32 {
    let d = sub(b, a);
    let u = (dot(sub(p, a), d) / sq(d).max(0.001)).clamp(0., 1.);
    sq(sub(p, add(a, mul(d, u))))
}
fn strip(p: &Shot) -> (Pos, Pos) {
    (
        sub(at(p), mul(p.heading, 26.)),
        sub(at(p), mul(p.heading, 11.)),
    )
}
impl Run {
    fn clearance_ordinary(&self, n: usize) -> bool {
        n < 64
            && self
                .enemies
                .get(n)
                .is_some_and(|e| e.hp > 0 && !guardian(e.kind))
            && !self.extra_guardian_slot(n)
    }
    pub fn clearance_cues(&self) -> impl Iterator<Item = Cue> + '_ {
        let shots = self
            .shots
            .iter()
            .filter(|p| direct(p) && p.age > 0)
            .filter_map(|p| match p.motion {
                Motion::ClearanceArcLeft | Motion::ClearanceArcRight => Some(Cue {
                    a: p.origin,
                    b: at(p),
                    radius: sq(sub(at(p), p.origin)).sqrt(),
                    mark: Mark::Arc,
                }),
                Motion::ClearanceTail if p.elapsed >= 5 => {
                    let (a, b) = strip(p);
                    line_clear(&self.layout.cover, a, b).then_some(Cue {
                        a,
                        b,
                        radius: 0.,
                        mark: Mark::Tail,
                    })
                }
                _ => None,
            })
            .take(10);
        shots
            .chain(self.clearance.wake.map(|w| Cue {
                a: w.lo,
                b: w.hi,
                radius: 0.,
                mark: Mark::Stroke,
            }))
            .chain(
                self.clearance
                    .notched
                    .and_then(|(n, _)| self.enemies.get(n).filter(|e| e.hp > 0))
                    .map(|e| Cue {
                        a: (e.x, e.y),
                        b: (e.x, e.y),
                        radius: 0.,
                        mark: Mark::Notch,
                    }),
            )
    }
    pub(super) fn clearance_before(&mut self) {
        self.clearance.wake = self.clearance.wake.and_then(|mut w| {
            w.ttl = w.ttl.saturating_sub(1);
            (w.ttl > 0).then_some(w)
        });
        self.clearance.notched = self
            .clearance
            .notched
            .and_then(|(n, ttl)| (ttl > 1 && self.clearance_ordinary(n)).then_some((n, ttl - 1)));
        self.clearance.before.clear();
        if self.clearance.wake.is_none()
            && !matches!(self.active_gun_id(),n if n==FIRST+4 || n==FIRST+5)
            && !self.shots.iter().any(|p| {
                p.age > 0 && matches!(p.motion, Motion::ClearanceStroke | Motion::ClearanceTail)
            })
        {
            return;
        }
        self.clearance.before.extend(
            self.enemies
                .iter()
                .take(64)
                .map(|e| (e.hp > 0).then_some((e.x, e.y))),
        );
    }
    pub(super) fn clearance_after(&mut self) {
        let Some(w) = self.clearance.wake else { return };
        let middle = mul(add(w.lo, w.hi), 0.5);
        let found = self
            .enemies
            .iter()
            .enumerate()
            .find(|&(n, e)| {
                if n == w.target || !self.clearance_ordinary(n) {
                    return false;
                }
                let Some(old) = self.clearance.before.get(n).copied().flatten() else {
                    return false;
                };
                let to = (e.x, e.y);
                let threshold = (e.radius() + 0.6).powi(2);
                sq(sub(to, old)) > 0.001
                    && segment(w.lo, w.hi, old) > threshold
                    && segment(w.lo, w.hi, to) <= threshold
                    && line_clear(&self.layout.cover, middle, to)
            })
            .map(|(n, e)| (n, (e.x, e.y)));
        if let Some((n, q)) = found {
            let hp = self.enemies[n].hp;
            self.damage_raw(n, 1);
            if self.enemies[n].hp < hp {
                self.clearance.wake = None;
                self.effect(q.0, q.1, 8., 17, 2);
            }
        }
    }
    pub(super) fn clearance_motion(&mut self, p: &mut Shot) {
        if !direct(p) {
            return;
        }
        match p.motion {
            Motion::ClearanceArcLeft | Motion::ClearanceArcRight => {
                let sign = if p.motion == Motion::ClearanceArcLeft {
                    -1.
                } else {
                    1.
                };
                let radial = rotate(p.heading, sign * 0.24 * f32::from(p.elapsed));
                let radius = p.speed;
                if p.elapsed <= 6 {
                    let next = add(p.origin, mul(radial, radius));
                    (p.vx, p.vy) = sub(next, at(p));
                } else {
                    p.motion = Motion::Normal;
                    p.heading = mul(perp(radial), sign);
                    p.speed = 5.0;
                    (p.vx, p.vy) = mul(p.heading, p.speed);
                }
            }
            Motion::ClearanceTail if p.elapsed >= 5 => {
                let (a, b) = strip(p);
                if !line_clear(&self.layout.cover, a, at(p)) {
                    return;
                }
                let touched = self.enemies.iter().enumerate().find(|&(n, e)| {
                    if !self.clearance_ordinary(n) {
                        return false;
                    }
                    let Some(old) = self.clearance.before.get(n).copied().flatten() else {
                        return false;
                    };
                    let to = (e.x, e.y);
                    let r = (e.radius() + 0.5).powi(2);
                    segment(a, b, old) > r
                        && segment(a, b, to) <= r
                        && sq(sub(to, old)) > 0.001
                        && line_clear(&self.layout.cover, b, to)
                });
                if let Some((_, e)) = touched {
                    let to = (e.x, e.y);
                    let side = if dot(perp(p.heading), sub(to, b)) >= 0. {
                        -1.
                    } else {
                        1.
                    };
                    p.heading = rotate(p.heading, side * 0.49);
                    (p.vx, p.vy) = mul(p.heading, p.speed);
                    p.motion = Motion::Normal;
                    self.clearance.tail_turns = self.clearance.tail_turns.saturating_add(1);
                    self.effect(b.0, b.1, 7., 12, 6);
                }
            }
            _ => {}
        }
    }
    /// The tagged identity, rather than whichever enemy happens to be first,
    /// is exempt. A spent ray behaves as a regular ray after passing it.
    pub(super) fn clearance_skip(&mut self, p: &mut Shot, n: usize) -> bool {
        if p.motion != Motion::ClearanceNotch
            || !direct(p)
            || !self.clearance_ordinary(n)
            || !self.clearance.notched.is_some_and(|t| t.0 == n)
        {
            return false;
        }
        self.clearance.notched = None;
        p.hit_mask |= hit_bit(n);
        p.motion = Motion::Normal;
        self.effect(p.x, p.y, 8., 14, 6);
        true
    }

    /// Not ordinary damage: an explicitly protected guardian never receives
    /// this channel at all, and only an existing live, visible escort can be
    /// the alternate destination.
    pub(super) fn clearance_shell(&mut self, p: &mut Shot, n: usize) -> Option<bool> {
        if p.motion != Motion::ClearanceShell || !direct(p) {
            return None;
        }
        let e = &self.enemies[n];
        if !guardian(e.kind) && !self.extra_guardian_slot(n) {
            return None;
        }
        let pos = at(p);
        if hit_bit(n) == 0 {
            return Some(false);
        }
        let escort = self
            .enemies
            .iter()
            .enumerate()
            .filter(|&(i, e)| {
                self.clearance_ordinary(i)
                    && sq(sub((e.x, e.y), pos)) <= 82_f32.powi(2)
                    && line_clear(&self.layout.cover, pos, (e.x, e.y))
            })
            .min_by(|(_, a), (_, b)| sq(sub((a.x, a.y), pos)).total_cmp(&sq(sub((b.x, b.y), pos))));
        let Some((_, e)) = escort else {
            return Some(false);
        };
        p.heading = norm(sub((e.x, e.y), pos));
        (p.vx, p.vy) = mul(p.heading, p.speed);
        p.hit_mask |= hit_bit(n);
        p.motion = Motion::Normal;
        self.effect(pos.0, pos.1, 7., 12, 6);
        Some(true)
    }

    pub(super) fn clearance_landed(&mut self, p: &mut Shot, n: usize) -> bool {
        if !direct(p) || !self.clearance_ordinary(n) {
            return false;
        }
        let e = &self.enemies[n];
        let center = (e.x, e.y);
        let signed = dot(perp(p.heading), sub(center, p.origin));
        let radius = e.radius();
        match p.motion {
            Motion::ClearanceNotch if p.hit_mask == 0 => {
                self.clearance.notched = Some((n, 124));
                false
            }
            Motion::ClearanceTangent
                if signed.abs() >= radius * 0.52 && signed.abs() <= radius + 1.0 =>
            {
                let radial = norm(sub(at(p), center));
                if sq(radial) < 0.1 {
                    return false;
                }
                let left = dot(perp(radial), p.heading) < 0.;
                p.motion = if left {
                    Motion::ClearanceArcLeft
                } else {
                    Motion::ClearanceArcRight
                };
                p.origin = center;
                p.heading = radial;
                p.speed = radius + 3.;
                p.elapsed = 0;
                p.age = p.age.min(28);
                p.hit_mask |= hit_bit(n);
                p.bounce = 0;
                true
            }
            Motion::ClearancePress => {
                let sign = if signed >= 0. { 1. } else { -1. };
                let (dx, dy) = mul(perp(p.heading), sign * 10.);
                let e = &mut self.enemies[n];
                move_body(&self.layout.cover, &mut e.x, &mut e.y, dx, dy, radius);
                false
            }
            Motion::ClearanceStroke if signed.abs() < radius * 0.5 => {
                let axis = perp(p.heading);
                let middle = at(p);
                let lo = sub(middle, mul(axis, 14.));
                let hi = add(middle, mul(axis, 14.));
                if line_clear(&self.layout.cover, lo, hi) {
                    self.clearance.wake = Some(Wake {
                        target: n,
                        lo,
                        hi,
                        ttl: 84,
                    });
                }
                false
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        delve::{Enemy, Input, Mode},
        delve_forge::{FusedGun, Weapon},
        delve_layout::Rect,
        gun_catalog::GUNS,
    };

    fn foe(x: f32, y: f32, kind: u8) -> Enemy {
        Enemy {
            x,
            y,
            kind,
            hp: 90,
            max_hp: 90,
            windup: 0,
            recovery: 0,
            attack_dir: (0., 0.),
            marked: 0,
            cooldown: 210,
            lunge: 0,
        }
    }
    fn room(k: usize, enemies: Vec<Enemy>) -> Run {
        let mut r = Run::default();
        r.resume_seeded(0, 0, 1, 2939);
        r.mode = Mode::Fight;
        r.auto_aim = false;
        r.layout.cover.clear();
        r.props.clear();
        (r.px, r.py) = (190., 150.);
        r.enemies = enemies;
        let w = GUNS[FIRST + k].chassis;
        let frame = [Weapon::Impulse, Weapon::Fan, Weapon::Drill][w];
        r.gun_ids[w] = (FIRST + k) as u16;
        r.weapon = w;
        r.fusion.slots = [Some(FusedGun::plain(frame)), None];
        r
    }
    fn fire(r: &mut Run) {
        r.step(Input {
            ax: 1,
            fire: true,
            ..Default::default()
        });
    }
    fn tick(r: &mut Run, n: usize) {
        for _ in 0..n {
            r.step(Input::default());
        }
    }
    fn has(r: &Run, kind: Mark) -> bool {
        r.clearance_cues().any(|x| x.mark == kind)
    }

    #[test]
    fn paid_contact_records_one_identity_not_an_automatic_first_enemy_skip() {
        let mut r = room(0, vec![foe(231., 150., 1), foe(264., 150., 1)]);
        fire(&mut r);
        tick(&mut r, 20);
        assert_eq!((r.enemies[0].hp, r.enemies[1].hp), (89, 90));
        assert!(has(&r, Mark::Notch) && r.clearance.notched.is_some_and(|t| t.0 == 0));
        tick(&mut r, 10);
        fire(&mut r);
        tick(&mut r, 20);
        assert_eq!((r.enemies[0].hp, r.enemies[1].hp), (89, 89));
        assert!(r.clearance.notched.is_none());

        // This actual walker enters the line only after the first ordinary
        // shooter has been recorded. It must take the next projectile.
        let mut r = room(0, vec![foe(242., 150., 1), foe(221., 163., 0)]);
        fire(&mut r);
        tick(&mut r, 11);
        assert_eq!(r.enemies[0].hp, 89);
        assert_eq!(r.enemies[1].hp, 90);
        for _ in 0..60 {
            if r.shot_cd == 0 && (r.enemies[1].y - 150.).abs() < 7.7 {
                break;
            }
            tick(&mut r, 1);
        }
        let intervening = (r.enemies[1].x, r.enemies[1].y);
        assert!(r.clearance.notched.is_some_and(|t| t.0 == 0));
        fire(&mut r);
        tick(&mut r, 9);
        assert!(
            r.enemies[1].hp < 90,
            "an unmarked body entered the line at {intervening:?}"
        );
        assert_eq!(r.enemies[0].hp, 89);
    }
    #[test]
    fn only_true_edge_hit_creates_short_exterior_arc_and_no_repeated_body_damage() {
        let mut r = room(1, vec![foe(235., 156., 1)]);
        fire(&mut r);
        for _ in 0..15 {
            if has(&r, Mark::Arc) {
                break;
            }
            tick(&mut r, 1);
        }
        assert!(has(&r, Mark::Arc) && r.enemies[0].hp == 89);
        let first = r.clearance_cues().find(|c| c.mark == Mark::Arc).unwrap();
        tick(&mut r, 3);
        let later = r.clearance_cues().find(|c| c.mark == Mark::Arc).unwrap();
        assert!(later.radius > r.enemies[0].radius() + 1.5);
        assert_ne!(later.b, first.b);
        tick(&mut r, 11);
        assert!(!has(&r, Mark::Arc) && r.enemies[0].hp == 89);
        let mut centered = room(1, vec![foe(235., 150., 1)]);
        fire(&mut centered);
        tick(&mut centered, 16);
        assert_eq!(centered.enemies[0].hp, 89);
        assert!(!has(&centered, Mark::Arc));
    }
    #[test]
    fn signed_press_moves_normal_body_sideways_but_not_through_cover_or_guardian() {
        let mut clear = room(2, vec![foe(236., 155., 1)]);
        fire(&mut clear);
        tick(&mut clear, 14);
        assert!(clear.enemies[0].y > 161. && clear.enemies[0].hp < 90);
        let mut blocked = room(2, vec![foe(236., 155., 1)]);
        blocked.layout.cover.push(Rect {
            x: 228,
            y: 162,
            w: 17,
            h: 10,
        });
        fire(&mut blocked);
        tick(&mut blocked, 14);
        assert!(blocked.enemies[0].hp < 90);
        assert!(blocked.enemies[0].y <= 156.);
        let mut guarding = room(2, vec![foe(236., 155., 4)]);
        fire(&mut guarding);
        tick(&mut guarding, 14);
        assert_eq!(guarding.enemies[0].y, 155.);
    }
    #[test]
    fn shell_protects_guardian_and_only_redirects_to_an_actual_visible_escort() {
        let mut r = room(3, vec![foe(227., 150., 4), foe(259., 174., 1)]);
        fire(&mut r);
        tick(&mut r, 20);
        assert_eq!(r.enemies[0].hp, 90);
        assert!(r.enemies[1].hp < 90);
        let mut blocked = room(3, vec![foe(227., 150., 4), foe(259., 174., 1)]);
        blocked.layout.cover.push(Rect {
            x: 239,
            y: 158,
            w: 11,
            h: 12,
        });
        fire(&mut blocked);
        tick(&mut blocked, 20);
        assert_eq!((blocked.enemies[0].hp, blocked.enemies[1].hp), (90, 90));
    }
    #[test]
    fn paid_center_hit_stroke_only_nicks_another_physically_crossing_body_once() {
        let mut r = room(
            4,
            vec![foe(230., 150., 1), foe(252., 171., 0), foe(269., 177., 0)],
        );
        fire(&mut r);
        tick(&mut r, 10);
        assert_eq!(r.enemies[0].hp, 89);
        assert!(has(&r, Mark::Stroke));
        assert_eq!((r.enemies[1].hp, r.enemies[2].hp), (90, 90));
        tick(&mut r, 65);
        assert_eq!(r.enemies[0].hp, 89);
        assert_eq!((r.enemies[1].hp, r.enemies[2].hp), (89, 90));
        assert!(!has(&r, Mark::Stroke));
    }
    #[test]
    fn live_rear_trip_requires_a_body_really_entering_and_never_damages_that_body() {
        let mut r = room(5, vec![foe(210., 160., 0)]);
        fire(&mut r);
        for _ in 0..22 {
            if r.clearance.tail_turns > 0 {
                break;
            }
            tick(&mut r, 1);
        }
        assert_eq!(r.clearance.tail_turns, 1);
        assert_eq!(r.enemies[0].hp, 90);
        assert!(
            r.shots
                .iter()
                .any(|p| p.motion == Motion::Normal && p.heading.1.abs() > 0.25)
        );
        let mut static_target = room(5, vec![foe(249., 160., 1)]);
        fire(&mut static_target);
        tick(&mut static_target, 20);
        assert_eq!(static_target.clearance.tail_turns, 0);
    }
}
