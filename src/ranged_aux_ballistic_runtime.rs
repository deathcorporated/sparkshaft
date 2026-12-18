// SPDX-License-Identifier: GPL-3.0-only
//! Auxiliary V: readable inherent projectile trajectories, independent of gear.
use super::*;
use Motion::*;
// Exact against narrow cover at low flight distances. A stepping line can
// skip a thin plate entirely when its edges coincide with sample centers.
pub(super) fn v_clear(cover: &[Rect], a: Point, b: Point) -> bool {
    !cover.iter().any(|r| {
        let mut lo = 0f32;
        let mut hi = 1f32;
        for (start, end, min, max) in [
            (a.0, b.0, r.x as f32, (r.x + r.w) as f32),
            (a.1, b.1, r.y as f32, (r.y + r.h) as f32),
        ] {
            let d = end - start;
            if d.abs() < 1e-5 {
                if start < min || start > max {
                    return false;
                }
            } else {
                let p = (min - start) / d;
                let q = (max - start) / d;
                lo = lo.max(p.min(q));
                hi = hi.min(p.max(q));
                if lo > hi {
                    return false;
                }
            }
        }
        true
    })
}
impl Shot {
    /// Stable, non-flashing readout of a local contact shape.
    pub fn aux_v_readout(&self) -> Option<(f32, u32)> {
        if self.hostile {
            return None;
        }
        match self.motion {
            AuxSensorWait => Some((12., 0xd5bc91)),
            AuxPulseRow => Some((12., 0xd3a38b)),
            AuxExpanding if self.elapsed >= 5 => Some((
                1. + (f32::from(self.elapsed) - 4.).min(10.) * 0.76,
                0x7db2c4,
            )),
            AuxBodySkip if (5..=12).contains(&self.elapsed) => Some((4., 0x9daee9)),
            _ => None,
        }
    }
}

impl Run {
    pub(in super::super) fn aux_v_flight(&mut self, p: &mut Shot) -> Option<bool> {
        if p.hostile {
            return None;
        }
        match p.motion {
            AuxElliptic => {
                const T: u16 = 43;
                if p.elapsed > T {
                    return Some(false);
                }
                let theta = f32::from(p.elapsed) * std::f32::consts::TAU / f32::from(T);
                let (x, y) = (34. * (1. - theta.cos()), 19. * theta.sin());
                let h = p.heading;
                let at = (
                    p.origin.0 + h.0 * x - h.1 * y,
                    p.origin.1 + h.1 * x + h.0 * y,
                );
                p.vx = at.0 - p.x;
                p.vy = at.1 - p.y;
            }
            AuxPulseRow => {
                if matches!(p.elapsed, 8 | 14 | 20) {
                    let at = (p.x, p.y);
                    let room = &self.layout.cover;
                    let targets: Vec<_> = self
                        .enemies
                        .iter()
                        .enumerate()
                        .filter_map(|(i, e)| {
                            (e.hp > 0
                                && square(at, (e.x, e.y)) <= 12. * 12.
                                && v_clear(room, at, (e.x, e.y)))
                            .then_some(i)
                        })
                        .take(5)
                        .collect();
                    for i in targets {
                        self.damage(i, 2);
                    }
                    self.effect(at.0, at.1, 13., 14, 2);
                    if p.elapsed == 20 {
                        return Some(false);
                    }
                }
            }
            AuxAccelerant => {
                let speed = (p.speed * (0.46 + f32::from(p.elapsed).min(21.) * 0.039)).min(7.3);
                p.vx = p.heading.0 * speed;
                p.vy = p.heading.1 * speed;
            }
            AuxQuarterWing if p.elapsed == 11 => {
                let h = (-p.heading.1, p.heading.0);
                let at = (p.x, p.y);
                let start = (at.0 + h.0 * 4., at.1 + h.1 * 4.);
                if !blocked(&self.layout.cover, start.0, start.1, 0.6)
                    && line_clear(&self.layout.cover, at, start)
                {
                    let i = self.shots.len();
                    self.friendly(
                        start.0,
                        start.1,
                        h,
                        Build::default().stats(),
                        true,
                        false,
                        p.frame,
                    );
                    if let Some(extra) = self.shots.get_mut(i) {
                        extra.age = extra.age.min(16);
                        extra.damage = 1;
                        extra.pierce = 0;
                        extra.pair = None;
                    }
                    self.effect(at.0, at.1, 7., 10, 2);
                }
                p.motion = AuxWingDone;
            }
            AuxSenseNail if p.elapsed >= 12 => {
                p.motion = AuxSensorWait;
                p.age = p.age.min(39);
                p.vx = 0.;
                p.vy = 0.;
                self.effect(p.x, p.y, 11., 13, 2);
                return Some(true);
            }
            AuxSensorWait => {
                let at = (p.x, p.y);
                if let Some(i) = self.enemies.iter().position(|e| {
                    e.hp > 0
                        && square(at, (e.x, e.y)) <= 12. * 12.
                        && v_clear(&self.layout.cover, at, (e.x, e.y))
                }) {
                    self.damage(i, 3);
                    self.effect(at.0, at.1, 12., 11, 2);
                    return Some(false);
                }
                return Some(true);
            }
            _ => {}
        }
        None
    }
    pub(in super::super) fn aux_v_radius(&mut self, p: &Shot, next: Point) -> bool {
        if p.hostile || p.motion != AuxExpanding || p.elapsed < 5 {
            return false;
        }
        if self
            .enemies
            .iter()
            .any(|e| e.hp > 0 && square(next, (e.x, e.y)) <= (e.radius() + 1.).powi(2))
        {
            return false;
        }
        let reach = (f32::from(p.elapsed) - 4.).min(10.) * 0.76;
        if let Some(i) = self.enemies.iter().position(|e| {
            let across = (e.y - next.1) * p.heading.0 - (e.x - next.0) * p.heading.1;
            e.hp > 0
                && across.abs() > e.radius() + 1.
                && square(next, (e.x, e.y)) <= (e.radius() + 1. + reach).powi(2)
                && v_clear(&self.layout.cover, next, (e.x, e.y))
        }) {
            self.damage(i, 1);
            self.effect(next.0, next.1, 9., 8, 2);
            return true;
        }
        false
    }
    pub(in super::super) fn aux_v_bank(&mut self, p: &mut Shot, n: usize) -> bool {
        if p.hostile || p.motion != AuxBodyBank || n >= 64 || p.hit_mask != 0 {
            return false;
        }
        let e = &self.enemies[n];
        let normal = unit(p.x - e.x, p.y - e.y);
        let h = unit(p.vx, p.vy);
        let dot = h.0 * normal.0 + h.1 * normal.1;
        if !(-0.88..=-0.16).contains(&dot) {
            return false;
        }
        let dir = unit(h.0 - 2. * dot * normal.0, h.1 - 2. * dot * normal.1);
        p.motion = AuxBodyBankSpent;
        p.hit_mask |= hit_bit(n);
        p.heading = dir;
        p.vx = dir.0 * p.speed;
        p.vy = dir.1 * p.speed;
        p.age = p.age.min(32);
        p.pierce = 0;
        p.pair = None;
        self.effect(p.x, p.y, 8., 10, 2);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{fire, foe, lab, tick};
    use super::*;
    #[test]
    fn ellipse_crosses_both_sides_then_closes_once_and_never_homes() {
        let mut r = lab(32);
        fire(&mut r);
        let origin = r.shots[0].origin;
        tick(&mut r, 9);
        let a = (r.shots[0].x, r.shots[0].y);
        tick(&mut r, 23);
        let b = (r.shots[0].x, r.shots[0].y);
        assert!(a.0 > origin.0 && b.0 > origin.0 && a.1 > origin.1 + 12. && b.1 < origin.1 - 12.);
        tick(&mut r, 10);
        let last = (r.shots[0].x, r.shots[0].y);
        assert!(square(last, origin) < 1.);
        tick(&mut r, 1);
        assert!(r.shots.is_empty());
    }
    #[test]
    fn row_pulse_hits_visible_but_not_equally_close_target_beyond_cover() {
        fn proof(covered: bool) -> i16 {
            let mut r = lab(33);
            fire(&mut r);
            let b = &r.shots[0];
            let x = b.x + b.vx * 6.;
            r.enemies.push(foe(x, 133.));
            if covered {
                r.layout.cover.push(Rect {
                    x: x as i32 - 12,
                    y: 128,
                    w: 24,
                    h: 2,
                });
            }
            tick(&mut r, 23);
            assert!(r.shots.is_empty());
            r.enemies[1].hp
        }
        assert_eq!(proof(false), 38);
        assert_eq!(proof(true), 40);
    }
    #[test]
    fn acceleration_is_measured_along_its_real_heading_and_has_a_safe_cap() {
        let mut r = lab(34);
        fire(&mut r);
        let first = r.shots[0].vx;
        tick(&mut r, 8);
        let middle = r.shots[0].vx;
        tick(&mut r, 18);
        let last = r.shots[0].vx;
        assert!(first > 0. && middle > first && last > middle && last <= 7.3);
        assert_eq!(r.shots[0].vy, 0.);
    }
    #[test]
    fn expanding_outer_contact_is_weaker_than_its_core() {
        let mut center = lab(35);
        center.enemies.push(foe(247., 125.));
        fire(&mut center);
        tick(&mut center, 15);
        let mut edge = lab(35);
        edge.enemies.push(foe(247., 137.));
        fire(&mut edge);
        tick(&mut edge, 15);
        assert_eq!(center.enemies[1].hp, 38);
        assert_eq!(edge.enemies[1].hp, 39);
    }
    #[test]
    fn middle_phase_skips_near_body_but_not_wall_or_later_body() {
        let mut r = lab(36);
        r.enemies.extend([foe(220., 125.), foe(267., 125.)]);
        fire(&mut r);
        tick(&mut r, 19);
        assert_eq!(r.enemies[1].hp, 40);
        assert!(r.enemies[2].hp < 40);
        let mut r = lab(36);
        r.layout.cover.push(Rect {
            x: 220,
            y: 111,
            w: 8,
            h: 28,
        });
        r.enemies.push(foe(267., 125.));
        fire(&mut r);
        tick(&mut r, 19);
        assert_eq!(r.enemies[1].hp, 40);
        assert!(r.shots.is_empty());
    }
    #[test]
    fn quarter_wing_produces_exactly_one_perpendicular_ray_after_real_travel() {
        let mut r = lab(37);
        fire(&mut r);
        tick(&mut r, 8);
        assert_eq!(r.shots.len(), 1);
        tick(&mut r, 4);
        assert_eq!(r.shots.len(), 2);
        assert_eq!(
            r.shots
                .iter()
                .filter(|b| b.motion == AuxWingDone && b.vx > 0. && b.vy.abs() < 0.01)
                .count(),
            1
        );
        assert_eq!(
            r.shots
                .iter()
                .filter(|b| b.motion == Normal && b.vy > 0. && b.vx.abs() < 0.01)
                .count(),
            1
        );
        tick(&mut r, 3);
        assert_eq!(r.shots.len(), 2);
    }
    #[test]
    fn grazing_real_body_contact_banks_once_without_turning_head_on_impact() {
        let mut r = lab(38);
        r.enemies.push(foe(221., 131.));
        fire(&mut r);
        tick(&mut r, 8);
        assert!(r.enemies[1].hp < 40);
        assert!(
            r.shots
                .iter()
                .any(|p| p.motion == AuxBodyBankSpent && p.vy.abs() > 1.)
        );
        let mut r = lab(38);
        r.enemies.push(foe(221., 125.));
        fire(&mut r);
        tick(&mut r, 8);
        assert!(r.enemies[1].hp < 40);
        assert!(!r.shots.iter().any(|p| p.motion == AuxBodyBankSpent));
    }
    #[test]
    fn parked_nail_waits_for_actual_approach_and_never_senses_through_cover() {
        let mut r = lab(39);
        fire(&mut r);
        tick(&mut r, 13);
        let p = r.shots.iter().find(|p| p.motion == AuxSensorWait).unwrap();
        let (x, y) = (p.x, p.y);
        tick(&mut r, 3);
        assert_eq!((r.shots[0].x, r.shots[0].y), (x, y));
        r.enemies.push(foe(x, y + 9.));
        r.layout.cover.push(Rect {
            x: x as i32 - 8,
            y: y as i32 + 3,
            w: 16,
            h: 3,
        });
        tick(&mut r, 1);
        assert_eq!(r.enemies[1].hp, 40);
        r.layout.cover.clear();
        tick(&mut r, 1);
        assert_eq!(r.enemies[1].hp, 37);
        assert!(r.shots.is_empty());
    }
}
