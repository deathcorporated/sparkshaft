// SPDX-License-Identifier: GPL-3.0-only
//! Auxiliary VI: finite, visible trajectories and tactile contact responses.
use super::ranged_aux_ballistic_runtime::v_clear;
use super::*;
use Motion::*;
fn set_local(p: &mut Shot, x: f32, y: f32) {
    let d = p.heading;
    let at = (
        p.origin.0 + d.0 * x - d.1 * y,
        p.origin.1 + d.1 * x + d.0 * y,
    );
    p.vx = at.0 - p.x;
    p.vy = at.1 - p.y;
}
fn tip_positions(elapsed: u16, o: Point) -> [Point; 2] {
    let a = f32::from(elapsed) * 0.48;
    let (x, y) = (a.cos() * 9., a.sin() * 9.);
    [(o.0 + x, o.1 + y), (o.0 - x, o.1 - y)]
}
impl Shot {
    pub fn aux_shear_edges(&self) -> Option<[Point; 2]> {
        (!self.hostile && self.motion == AuxShearTips)
            .then(|| tip_positions(self.elapsed, (self.x, self.y)))
    }
}
impl Run {
    pub(in super::super) fn aux_vi_flight(&mut self, p: &mut Shot) -> Option<bool> {
        if p.hostile {
            return None;
        }
        let t = f32::from(p.elapsed);
        match p.motion {
            AuxOpenSpiral => {
                if p.elapsed > 34 {
                    return Some(false);
                }
                let a = t * 0.21;
                let r = t * 0.99;
                set_local(p, r * a.cos(), r * a.sin());
            }
            AuxWaveNorth | AuxWaveSouth => {
                let sign = if p.motion == AuxWaveNorth { 1. } else { -1. };
                set_local(p, t * 3.75, sign * 11. * (t * 0.25).sin());
            }
            AuxCubicPath => {
                let u = (t / 25.).min(1.);
                set_local(p, t * 3.6, 3. * u * (1. - u) * (1. - 2. * u) * 47.);
            }
            AuxCounterAim => {
                let brake = self
                    .aux_gear
                    .pointing
                    .is_some_and(|d| d.0 * p.heading.0 + d.1 * p.heading.1 < -0.56);
                let v = if brake { p.speed * 0.42 } else { p.speed };
                p.vx = p.heading.0 * v;
                p.vy = p.heading.1 * v;
            }
            AuxFlankWrap => {
                let Some(e) = self
                    .enemies
                    .get(p.hit_mask.trailing_zeros() as usize)
                    .filter(|e| {
                        e.hp > 0
                            && !guardian(e.kind)
                            && v_clear(&self.layout.cover, (p.x, p.y), (e.x, e.y))
                    })
                else {
                    return Some(false);
                };
                if p.elapsed <= 9 {
                    let radial = rotate(p.heading, t * std::f32::consts::PI / 9.);
                    let next = (e.x + radial.0 * 11.5, e.y + radial.1 * 11.5);
                    p.vx = next.0 - p.x;
                    p.vy = next.1 - p.y;
                    if !v_clear(&self.layout.cover, (p.x, p.y), next) {
                        return Some(false);
                    }
                } else {
                    let dir = unit(e.x - p.x, e.y - p.y);
                    p.heading = dir;
                    p.vx = dir.0 * p.speed;
                    p.vy = dir.1 * p.speed;
                    p.hit_mask = 0;
                    p.motion = AuxFlankBite;
                    p.pierce = 0;
                }
            }
            _ => {}
        }
        None
    }
    pub(super) fn aux_vi_before_contact(&self, p: &mut Shot, n: usize) -> Option<bool> {
        if p.hostile {
            return None;
        }
        if matches!(p.motion, AuxShearTips | AuxFlankWrap) {
            return Some(true);
        }
        if p.motion != AuxFlankArc || n >= 64 || guardian(self.enemies[n].kind) {
            return None;
        }
        let e = &self.enemies[n];
        let d = unit(p.x - e.x, p.y - e.y);
        p.heading = if d == (0., 0.) {
            (-p.heading.0, -p.heading.1)
        } else {
            d
        };
        p.motion = AuxFlankWrap;
        p.elapsed = 0;
        p.hit_mask = hit_bit(n);
        p.age = p.age.min(24);
        p.pair = None;
        Some(true)
    }
    pub(in super::super) fn aux_vi_tips(&mut self, p: &Shot, next: Point, stats: Stats) -> bool {
        if p.hostile || p.motion != AuxShearTips {
            return false;
        }
        let ends = tip_positions(p.elapsed, next);
        let hit = self.enemies.iter().enumerate().find_map(|(i, e)| {
            let q = (e.x, e.y);
            (e.hp > 0
                && ends.iter().any(|&tip| {
                    square(tip, q) <= (e.radius() + 0.25).powi(2)
                        && v_clear(&self.layout.cover, next, tip)
                        && v_clear(&self.layout.cover, tip, q)
                }))
            .then_some(i)
        });
        if let Some(i) = hit {
            self.impact(p, i, stats);
            self.effect(next.0, next.1, 8., 10, 2);
            true
        } else {
            false
        }
    }
    pub(in super::super) fn aux_vi_landed(&mut self, p: &mut Shot, n: usize) -> bool {
        if p.motion == AuxImpactRecoil && !self.mech.mounted() {
            for _ in 0..5 {
                move_body(
                    &self.layout.cover,
                    &mut self.px,
                    &mut self.py,
                    -p.heading.0 * 1.5,
                    -p.heading.1 * 1.5,
                    PLAYER_R,
                );
            }
        }
        if p.motion != AuxFinitePierce || n >= 64 || p.hit_mask != 0 {
            return false;
        }
        p.motion = AuxFiniteSpent;
        p.damage = 1;
        p.hit_mask |= hit_bit(n);
        p.pierce = 0;
        p.pair = None;
        p.speed *= 0.58;
        p.vx = p.heading.0 * p.speed;
        p.vy = p.heading.1 * p.speed;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{fire, foe, lab, tick};
    use super::*;

    #[test]
    fn open_spiral_grows_crosses_both_axes_and_ends() {
        let mut r = lab(40);
        fire(&mut r);
        let mut then = 0.;
        let (mut north, mut south, mut west) = (false, false, false);
        for _ in 0..26 {
            let p = &r.shots[0];
            let radius = square((p.x, p.y), p.origin).sqrt();
            assert!(radius > then);
            then = radius;
            north |= p.y < p.origin.1 - 4.;
            south |= p.y > p.origin.1 + 4.;
            west |= p.x < p.origin.0 - 4.;
            tick(&mut r, 1);
        }
        assert!(north && south && west);
        tick(&mut r, 15);
        assert!(r.shots.is_empty());
    }

    #[test]
    fn waves_curve_symmetrically_and_cross_without_joining() {
        let mut r = lab(41);
        fire(&mut r);
        tick(&mut r, 3);
        assert_eq!(r.shots.len(), 2);
        let (a, b) = (&r.shots[0], &r.shots[1]);
        assert!((a.x - b.x).abs() < 0.05);
        assert!((a.y + b.y - 2. * a.origin.1).abs() < 0.05);
        assert!(a.y > b.y + 8.);
        tick(&mut r, 12);
        assert_eq!(r.shots.len(), 2);
        assert!(r.shots[0].y < r.shots[1].y - 8.);
    }

    #[test]
    fn cubic_crosses_once_then_runs_straight() {
        let mut r = lab(42);
        fire(&mut r);
        tick(&mut r, 5);
        assert!(r.shots[0].y > r.shots[0].origin.1 + 4.);
        tick(&mut r, 12);
        assert!(r.shots[0].y < r.shots[0].origin.1 - 4.);
        tick(&mut r, 14);
        assert!((r.shots[0].y - r.shots[0].origin.1).abs() < 0.03);
    }

    #[test]
    fn orbit_hits_from_behind_but_never_passes_a_thin_wall() {
        for covered in [false, true] {
            let mut r = lab(43);
            r.enemies.push(foe(212., 125.));
            if covered {
                r.layout.cover.push(Rect {
                    x: 194,
                    y: 115,
                    w: 34,
                    h: 2,
                });
            }
            fire(&mut r);
            let mut saw_wrap = false;
            let mut saw_right = false;
            for _ in 0..24 {
                saw_wrap |= r.shots.iter().any(|p| p.motion == AuxFlankWrap);
                saw_right |= r
                    .shots
                    .iter()
                    .any(|p| p.motion == AuxFlankWrap && p.x > 218.);
                tick(&mut r, 1);
            }
            assert!(saw_wrap);
            assert_eq!(r.enemies[1].hp < 40, !covered);
            assert_eq!(saw_right, !covered);
        }
    }

    #[test]
    fn recoil_only_on_damage_and_respects_player_radius() {
        let mut miss = lab(44);
        fire(&mut miss);
        tick(&mut miss, 16);
        assert_eq!(miss.px, 180.);
        for covered in [false, true] {
            let mut r = lab(44);
            r.enemies.push(foe(211., 125.));
            if covered {
                r.layout.cover.push(Rect {
                    x: 171,
                    y: 110,
                    w: 2,
                    h: 30,
                });
            }
            fire(&mut r);
            tick(&mut r, 16);
            assert!(r.enemies[1].hp < 40);
            if covered {
                assert!(r.px >= 173. + PLAYER_R);
            } else {
                assert!((r.px - 172.5).abs() < 0.1);
            }
        }
    }

    #[test]
    fn manual_reverse_aim_slows_existing_shot_without_reverse_or_repeat() {
        let mut r = lab(45);
        fire(&mut r);
        let mut x = r.shots[0].x;
        tick(&mut r, 1);
        let normal = r.shots[0].x - x;
        x = r.shots[0].x;
        r.step(Input {
            ax: -1,
            ..Input::default()
        });
        let braked = r.shots[0].x - x;
        assert!((braked / normal - 0.42).abs() < 0.01);
        assert_eq!(r.shots.len(), 1);
        x = r.shots[0].x;
        tick(&mut r, 1);
        assert!((r.shots[0].x - x - normal).abs() < 0.01);
    }

    #[test]
    fn rotating_tips_contact_only_actual_unoccluded_edge() {
        for (edge, covered) in [(false, false), (true, false), (true, true)] {
            let mut r = lab(46);
            fire(&mut r);
            let p = &r.shots[0];
            let c = (p.x + p.vx, p.y + p.vy);
            let e = tip_positions(p.elapsed + 1, c)[0];
            let q = if edge { e } else { c };
            r.enemies.push(foe(q.0, q.1));
            if covered {
                let x = (c.0 + e.0) * 0.5;
                r.layout.cover.push(Rect {
                    x: x as i32,
                    y: 118,
                    w: 2,
                    h: 16,
                });
            }
            tick(&mut r, 1);
            assert_eq!(r.enemies[1].hp < 40, edge && !covered, "{q:?}");
        }
    }

    #[test]
    fn finite_pierce_hits_exactly_two_distinct_targets_and_slows() {
        let mut r = lab(47);
        r.enemies
            .extend([foe(206., 125.), foe(241., 125.), foe(271., 125.)]);
        fire(&mut r);
        let baseline = r.shots[0].speed;
        let mut weakened = false;
        for _ in 0..38 {
            if let Some(p) = r.shots.iter().find(|p| p.motion == AuxFiniteSpent) {
                assert!(p.speed < baseline * 0.65);
                weakened = true;
            }
            tick(&mut r, 1);
        }
        assert!(weakened);
        assert!(r.enemies[1].hp < 39);
        assert_eq!((r.enemies[2].hp, r.enemies[3].hp), (39, 40));
    }
}
