// SPDX-License-Identifier: GPL-3.0-only
//! Scoped fantasy projectile interactions. No new items, saves or currencies.
use super::*;
type Point = (f32, f32);
fn square(a: Point, b: Point) -> f32 {
    dist2(a.0 - b.0, a.1 - b.1)
}
fn segment_square(a: Point, b: Point, o: Point) -> f32 {
    let v = (b.0 - a.0, b.1 - a.1);
    let r = (o.0 - a.0, o.1 - a.1);
    let denom = dist2(v.0, v.1);
    if denom <= 1E-6 {
        return square(a, o);
    }
    let t = ((r.0 * v.0 + r.1 * v.1) / denom).clamp(0., 1.);
    square(o, (a.0 + v.0 * t, a.1 + v.1 * t))
}
impl Run {
    pub(super) fn aux_cross(&mut self, shots: &mut [Shot]) {
        for i in 0..shots.len() {
            let a = &shots[i];
            if a.hostile || a.age < 2 || a.motion != Motion::AuxCrossedRails {
                continue;
            }
            let origin = (a.x, a.y);
            let target = shots
                .iter()
                .enumerate()
                .find(|(j, b)| {
                    *j != i
                        && !b.hostile
                        && b.age > 1
                        && b.motion == Motion::Normal
                        && a.frame != b.frame
                        && b.speed > 0.1
                        && a.speed > 0.1
                        && a.heading.0 * b.heading.0 + a.heading.1 * b.heading.1 < 0.25
                        && square(origin, (b.x, b.y)) < 10. * 10.
                        && segment_square(
                            (a.x - b.x, a.y - b.y),
                            (a.x + a.vx - b.x - b.vx, a.y + a.vy - b.y - b.vy),
                            (0., 0.),
                        ) < 3.3 * 3.3
                        && line_clear(&self.layout.cover, origin, (b.x, b.y))
                })
                .map(|(j, _)| j);
            if let Some(j) = target {
                shots[i].age = 0;
                shots[j].motion = Motion::AuxChargedRail;
                shots[j].damage = shots[j].damage.saturating_add(1);
                self.effect(origin.0, origin.1, 8., 10, 2);
            }
        }
    }
    pub(super) fn aux_wait(&self, p: &mut Shot) -> bool {
        if p.hostile {
            return false;
        }
        match p.motion {
            Motion::AuxFalseReload => {
                let o = (p.x, p.y);
                if let Some((i, _)) = self.enemies.iter().enumerate().take(64).find(|(_, e)| {
                    let target = (e.x, e.y);
                    let ahead = (e.x - p.x) * p.heading.0 + (e.y - p.y) * p.heading.1;
                    e.hp > 0
                        && !guardian(e.kind)
                        && (1..=9).contains(&e.windup)
                        && (8. ..=33.).contains(&ahead)
                        && segment_square(
                            o,
                            (p.x + p.heading.0 * 33., p.y + p.heading.1 * 33.),
                            target,
                        ) < 7. * 7.
                        && line_clear(&self.layout.cover, o, target)
                }) {
                    p.motion = Motion::AuxWaitLatched;
                    p.hit_mask = hit_bit(i);
                    return true;
                }
            }
            Motion::AuxWaitLatched => {
                let i = p.hit_mask.trailing_zeros() as usize;
                if self.enemies.get(i).is_some_and(|e| {
                    e.hp > 0
                        && e.windup > 0
                        && square((p.x, p.y), (e.x, e.y)) < 42. * 42.
                        && line_clear(&self.layout.cover, (p.x, p.y), (e.x, e.y))
                }) {
                    return true;
                }
                p.motion = Motion::AuxWaitReleased;
                p.hit_mask = 0;
            }
            _ => {}
        }
        false
    }
    pub(super) fn aux_brush(&mut self, p: &mut Shot, next: Point) {
        if p.hostile || p.motion != Motion::AuxEdgeBrush {
            return;
        }
        let point = (p.x, p.y);
        let n = self.enemies.iter().enumerate().find_map(|(i, e)| {
            let o = (e.x, e.y);
            let radius = e.radius();
            let gap = segment_square(point, next, o);
            let beside = (o.0 - point.0) * p.heading.0 + (o.1 - point.1) * p.heading.1;
            (e.hp > 0
                && !guardian(e.kind)
                && beside.abs() < 6.
                && gap > (radius + 2.).powi(2)
                && gap < (radius + 6.).powi(2)
                && line_clear(&self.layout.cover, next, o))
            .then_some(i)
        });
        if let Some(n) = n {
            self.magic.aux_chill(n, 26);
            self.effect(self.enemies[n].x, self.enemies[n].y, 10., 10, 2);
            p.motion = Motion::Normal;
        }
    }
    pub(super) fn aux_pre_contact(&mut self, p: &mut Shot, n: usize) -> Option<bool> {
        if p.hostile {
            return None;
        }
        if p.motion == Motion::AuxTwoCount && p.hit_mask == 0 && n < 64 {
            let e = &mut self.enemies[n];
            e.marked = e.marked.max(70);
            p.hit_mask |= hit_bit(n);
            self.effect(p.x, p.y, 8., 10, 2);
            return Some(true);
        }
        if p.motion != Motion::AuxShiftSeats || guardian(self.enemies[n].kind) {
            return None;
        }
        let a = (self.enemies[n].x, self.enemies[n].y);
        let target = self
            .enemies
            .iter()
            .enumerate()
            .filter_map(|(m, e)| {
                let b = (e.x, e.y);
                let ds = square(a, b);
                if m == n
                    || e.hp <= 0
                    || guardian(e.kind)
                    || !(16. * 16. ..=34. * 34.).contains(&ds)
                    || !line_clear(&self.layout.cover, (p.x, p.y), b)
                {
                    return None;
                }
                for j in 0..=8 {
                    let t = j as f32 / 8.;
                    if blocked(
                        &self.layout.cover,
                        a.0 + (b.0 - a.0) * t,
                        a.1 + (b.1 - a.1) * t,
                        7.,
                    ) {
                        return None;
                    }
                }
                if self.enemies.iter().enumerate().any(|(j, e)| {
                    j != n
                        && j != m
                        && e.hp > 0
                        && (square(a, (e.x, e.y)).min(square(b, (e.x, e.y))))
                            < (e.radius() + 7.).powi(2)
                }) {
                    return None;
                }
                Some((m, ds))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(m, _)| m);
        let m = target?;
        let b = (self.enemies[m].x, self.enemies[m].y);
        (self.enemies[n].x, self.enemies[n].y) = b;
        (self.enemies[m].x, self.enemies[m].y) = a;
        self.effect(a.0, a.1, 10., 11, 2);
        self.effect(b.0, b.1, 10., 11, 2);
        Some(false)
    }
    pub(super) fn aux_bonus(&self, p: &mut Shot, n: usize) -> bool {
        let exposed = p.motion == Motion::AuxExposeSiphon && self.magic.exposed(n);
        let raised = if exposed {
            3
        } else if p.motion == Motion::AuxTwoCount && p.hit_mask != 0 {
            2
        } else if p.motion == Motion::AuxStillBore && p.elapsed >= 24 && p.hit_mask == 0 {
            2
        } else {
            0
        };
        p.damage = p.damage.saturating_add(raised);
        exposed
    }
    pub(super) fn aux_after_contact(&mut self, p: &Shot, n: usize, before: i16, exposed: bool) {
        if self.enemies[n].hp >= before {
            return;
        }
        if exposed {
            self.magic.aux_close_exposure(n);
        }
        if p.motion == Motion::AuxLastEcho
            && before > 0
            && self.enemies[n].hp <= 0
            && p.hit_mask == 0
        {
            let slot = self.shots.len();
            self.friendly(
                p.x,
                p.y,
                (-p.heading.0, -p.heading.1),
                Build::default().stats(),
                true,
                false,
                p.frame,
            );
            if let Some(b) = self.shots.get_mut(slot) {
                b.age = b.age.min(15);
                b.damage = 1;
                b.hit_mask = hit_bit(n);
                b.pair = None;
            }
        }
    }
}
