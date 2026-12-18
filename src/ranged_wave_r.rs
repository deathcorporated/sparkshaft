// SPDX-License-Identifier: GPL-3.0-only
//! Original guns whose paths answer body posture, equipment and nearby terrain.
use super::ranged_wave_g::line_clear;
use super::{Motion, Run, Shot, Stats, hit_bit, unit};

type Vec2 = (f32, f32);
pub const FIRST: usize = 166;
pub const LAST: usize = 173;
pub(super) fn controlled(m: Motion) -> bool {
    use Motion::*;
    matches!(
        m,
        CopperCross
            | TriageLens
            | RoofPin
            | FoldJoint
            | LandingGate
            | PagingWheel
            | SplitVein
            | SlipstreamCut
    )
}
fn add(a: Vec2, b: Vec2) -> Vec2 {
    (a.0 + b.0, a.1 + b.1)
}
fn sub(a: Vec2, b: Vec2) -> Vec2 {
    (a.0 - b.0, a.1 - b.1)
}
fn mul(a: Vec2, k: f32) -> Vec2 {
    (a.0 * k, a.1 * k)
}
fn dot(a: Vec2, b: Vec2) -> f32 {
    a.0 * b.0 + a.1 * b.1
}
fn ortho(a: Vec2) -> Vec2 {
    (-a.1, a.0)
}
fn len(a: Vec2) -> f32 {
    a.0.hypot(a.1)
}
fn norm(a: Vec2) -> Vec2 {
    unit(a.0, a.1)
}
fn inside(p: Vec2) -> bool {
    (super::X.0..=super::X.1).contains(&p.0) && (super::Y.0..=super::Y.1).contains(&p.1)
}
#[derive(Clone, Copy)]
struct Pin {
    at: Vec2,
    return_to: Vec2,
    aim: Vec2,
    frame: usize,
    stats: Stats,
    ttl: u8,
}
#[derive(Default)]
pub(super) struct Kit {
    movement: Vec2,
    pin: Option<Pin>,
}
impl Run {
    fn wave_r_lane(&self, a: Vec2, b: Vec2) -> bool {
        inside(a) && inside(b) && line_clear(&self.layout.cover, a, b)
    }
    fn wave_r_friendly(&mut self, at: Vec2, dir: Vec2, s: Stats, f: usize, mask: u64, life: u16) {
        let n = self.shots.len();
        self.friendly(at.0, at.1, dir, s, true, false, f);
        if let Some(p) = self.shots.get_mut(n) {
            p.ghost = false;
            p.hit_mask = mask;
            p.age = p.age.min(life);
        }
    }
    pub(super) fn wave_r_step(&mut self, before: Vec2) {
        let at = (self.px, self.py);
        self.ranged_r.movement = sub(at, before);
        let Some(mut pin) = self.ranged_r.pin.take() else {
            return;
        };
        if pin.ttl == 0 {
            return;
        }
        pin.ttl -= 1;
        let crossed_back = len(sub(at, pin.return_to)) <= 5.
            && len(sub(before, pin.return_to)) > 5.
            && self.active_gun_id() == 168
            && self.active_melee_tool().is_none()
            && self.wave_r_lane(pin.at, at);
        if crossed_back {
            let away = mul(pin.aim, -1.);
            let side = ortho(away);
            for d in [
                norm(add(away, mul(side, 0.44))),
                norm(add(away, mul(side, -0.44))),
            ] {
                if self.wave_r_lane(pin.at, add(pin.at, mul(d, 8.))) {
                    self.wave_r_friendly(pin.at, d, pin.stats, pin.frame, 0, 18);
                }
            }
        } else {
            self.ranged_r.pin = Some(pin);
        }
    }
    pub fn structure_pin(&self) -> Option<(Vec2, Vec2, u8)> {
        self.ranged_r.pin.map(|p| (p.at, p.return_to, p.ttl))
    }
    pub fn structure_layers(&self) -> impl Iterator<Item = (Vec2, bool)> + '_ {
        self.shots.iter().filter_map(|p| {
            matches!(p.motion, Motion::LandingGate).then_some(((p.x, p.y), Self::wave_r_contact(p)))
        })
    }
    pub(super) fn wave_r_aim(&self, gun: usize, echo: bool, at: Vec2, aim: Vec2) -> Vec2 {
        if gun != 167 || echo {
            return aim;
        }
        self.enemies
            .iter()
            .filter_map(|e| {
                let dst = (e.x, e.y);
                let toward = sub(dst, at);
                let distance = len(toward);
                (0 < e.hp
                    && e.hp < e.max_hp
                    && distance < 116.
                    && dot(norm(toward), aim) > 0.92
                    && self.wave_r_lane(at, dst))
                .then_some((distance, norm(toward)))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map_or(aim, |(_, towards)| towards)
    }
    pub(super) fn wave_r_side_muzzle(
        &mut self,
        gun: usize,
        echo: bool,
        at: Vec2,
        aim: Vec2,
        s: Stats,
    ) {
        if gun != 166 || echo {
            return;
        }
        let displacement = self.ranged_r.movement;
        let direction = norm(displacement);
        if len(displacement) > 0.7
            && dot(direction, aim).abs() < 0.33
            && self.wave_r_lane(at, add(at, mul(direction, 7.)))
        {
            self.wave_r_friendly(at, direction, s, super::GUNS[gun].chassis, 0, 16);
        }
    }
    pub(super) fn wave_r_wall(&mut self, p: &mut Shot, edge: bool) -> bool {
        if p.hostile || edge || p.motion != Motion::RoofPin || p.elapsed < 4 {
            return false;
        }
        let at = (p.x, p.y);
        if len(sub(at, p.origin)) < 13. || self.ranged_r.pin.is_some() {
            return false;
        }
        if let Some(stats) = p.stats {
            self.ranged_r.pin = Some(Pin {
                at,
                return_to: p.origin,
                aim: p.heading,
                frame: p.frame,
                stats,
                ttl: 108,
            });
            return true;
        }
        false
    }
    pub(super) fn wave_r_move(&self, p: &mut Shot) -> bool {
        use Motion::*;
        if p.hostile {
            return true;
        }
        let at = (p.x, p.y);
        let dir = p.heading;
        match p.motion {
            FoldJoint => {
                // Trace a continuous Z: forward -> 90-degree leg -> forward.
                let sign = if p.origin.1 < (super::Y.0 + super::Y.1) * 0.5 {
                    1.
                } else {
                    -1.
                };
                let leg = if (6..=9).contains(&p.elapsed) {
                    mul(ortho(dir), sign)
                } else {
                    dir
                };
                (p.vx, p.vy) = mul(leg, p.speed);
            }
            PagingWheel => {
                // Stop at two real steps and then glide; continuous collision during glide.
                let gate = match p.elapsed {
                    5..=8 | 13..=16 => 0.,
                    _ => 1.,
                };
                (p.vx, p.vy) = mul(dir, gate * p.speed);
            }
            SlipstreamCut if p.elapsed == 8 => {
                // A single late lane jump is a traversed diagonal, never a teleport.
                let side = ortho(dir);
                let cap = (super::X.0 + super::X.1) * 0.5;
                let lean = if (at.0 - cap) * side.0 + (at.1 - 105.) * side.1 > 0. {
                    -1.
                } else {
                    1.
                };
                (p.vx, p.vy) = add(mul(dir, p.speed), mul(side, 12. * lean));
            }
            SlipstreamCut if p.elapsed > 8 => (p.vx, p.vy) = mul(dir, p.speed),
            _ => return true,
        }
        self.wave_r_lane(at, add(at, (p.vx, p.vy)))
    }
    pub(super) fn wave_r_contact(p: &Shot) -> bool {
        match p.motion {
            Motion::LandingGate => (p.elapsed / 4) % 2 == 1,
            Motion::PagingWheel => matches!(p.elapsed,5..=8|13..=16),
            Motion::RoofPin => false,
            _ => true,
        }
    }
    pub(super) fn wave_r_split(&mut self, p: &Shot, n: usize) -> bool {
        if p.motion != Motion::SplitVein {
            return false;
        }
        let e = &self.enemies[n];
        let at = (e.x, e.y);
        let width = e.radius() + 3.;
        let side = ortho(p.heading);
        let Some(stats) = p.stats else {
            return true;
        };
        for hand in [1., -1.] {
            let fork = add(at, mul(side, hand * width));
            if self.wave_r_lane((p.x, p.y), fork)
                && self.wave_r_lane(fork, add(fork, mul(p.heading, 7.)))
            {
                self.wave_r_friendly(fork, p.heading, stats, p.frame, hit_bit(n), 21);
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::delve::{Enemy, Input, Mode};
    use crate::delve_layout::Rect;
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
    fn steps(r: &mut Run, n: usize) {
        for _ in 0..n {
            r.step(Input::default());
        }
    }
    #[test]
    fn copper_cross_has_side_round_only_from_confirmed_perpendicular_step() {
        let mut r = duel(166);
        fire(&mut r);
        assert_eq!(r.shots.len(), 1);
        let mut r = duel(166);
        r.step(Input {
            fire: true,
            ax: 1,
            dy: 1,
            ..Default::default()
        });
        assert!(r.shots.iter().any(|p| p.vx > 2. && p.vy.abs() < 0.1));
        assert!(r.shots.iter().any(|p| p.vx.abs() < 0.1 && p.vy > 2.));
    }
    #[test]
    fn triage_is_local_to_aim_wounded_and_honors_real_cover() {
        let mut r = duel(167);
        let mut wounded = foe(218., 115.);
        wounded.hp = 35;
        let mut left = foe(150., 106.);
        left.hp = 8;
        r.enemies.extend([foe(187., 106.), wounded, left]);
        fire(&mut r);
        assert!(r.shots[0].vy > 0.6);
        let mut r = duel(167);
        r.enemies.push(foe(218., 115.));
        r.enemies[1].hp = 5;
        r.layout.cover.push(Rect {
            x: 194,
            y: 90,
            w: 6,
            h: 31,
        });
        fire(&mut r);
        assert!(r.shots[0].vy.abs() < 0.01);
    }
    #[test]
    fn pin_is_armed_only_by_real_cover_then_requires_reentering_old_position() {
        let mut r = duel(168);
        r.layout.cover.push(Rect {
            x: 223,
            y: 88,
            w: 5,
            h: 25,
        });
        fire(&mut r);
        steps(&mut r, 20);
        assert!(r.structure_pin().is_some());
        assert!(r.shots.is_empty());
        for _ in 0..10 {
            r.step(Input {
                dy: 1,
                ..Default::default()
            });
        }
        assert!(r.structure_pin().is_some());
        for _ in 0..10 {
            r.step(Input {
                dy: -1,
                ..Default::default()
            });
        }
        assert!(r.structure_pin().is_none());
        assert_eq!(r.shots.iter().filter(|p| p.vx < -1.).count(), 2);
    }
    #[test]
    fn fold_joint_holds_physical_x_until_lateral_step_and_respects_lateral_cover() {
        let mut r = duel(169);
        fire(&mut r);
        steps(&mut r, 4);
        let at = (r.shots[0].x, r.shots[0].y);
        steps(&mut r, 4);
        assert!((r.shots[0].x - at.0).abs() < 0.1 && (r.shots[0].y - at.1).abs() > 12.);
        steps(&mut r, 2);
        assert!(r.shots[0].x > at.0 + 5.);
        let mut r = duel(169);
        r.layout.cover.push(Rect {
            x: 180,
            y: 106,
            w: 39,
            h: 5,
        });
        fire(&mut r);
        steps(&mut r, 9);
        assert!(r.shots.is_empty());
    }
    #[test]
    fn exposed_shutter_hits_after_first_closed_body_passes() {
        let mut r = duel(170);
        r.enemies.extend([foe(173., 100.), foe(209., 100.)]);
        fire(&mut r);
        steps(&mut r, 7);
        assert_eq!(r.enemies[1].hp, 80);
        assert!(r.enemies[2].hp < 80);
    }
    #[test]
    fn paging_wheel_stops_exactly_twice_and_cannot_hit_while_rolling() {
        let mut r = duel(171);
        r.enemies.push(foe(175., 100.));
        fire(&mut r);
        steps(&mut r, 4);
        let a = r.shots[0].x;
        steps(&mut r, 2);
        assert_eq!(a, r.shots[0].x);
        steps(&mut r, 5);
        let b = r.shots[0].x;
        assert!(b > a + 12.);
        steps(&mut r, 3);
        assert_eq!(b, r.shots[0].x);
        assert_eq!(r.enemies[1].hp, 80);
        let mut r = duel(171);
        r.enemies.push(foe(a, 100.));
        fire(&mut r);
        steps(&mut r, 5);
        assert!(r.enemies[1].hp < 80);
    }
    #[test]
    fn split_vein_routes_both_sides_of_real_body_but_wall_cuts_one_branch() {
        let mut r = duel(172);
        r.enemies.push(foe(210., 100.));
        r.layout.cover.push(Rect {
            x: 199,
            y: 107,
            w: 23,
            h: 6,
        });
        fire(&mut r);
        steps(&mut r, 8);
        assert_eq!(r.enemies[1].hp, 80);
        assert_eq!(r.shots.len(), 1);
        assert!(r.shots[0].y < 94.);
    }
    #[test]
    fn slipstream_makes_single_inward_shift_and_collects_no_ghost_clearance() {
        let mut r = duel(173);
        r.py = 136.;
        fire(&mut r);
        steps(&mut r, 6);
        assert_eq!(r.shots[0].y, 136.);
        steps(&mut r, 2);
        assert_eq!(r.shots[0].y, 124.);
        steps(&mut r, 3);
        assert_eq!(r.shots[0].y, 124.);
        let mut r = duel(173);
        r.py = 136.;
        r.layout.cover.push(Rect {
            x: 201,
            y: 126,
            w: 25,
            h: 4,
        });
        fire(&mut r);
        steps(&mut r, 9);
        assert!(r.shots.is_empty());
    }
}
