// SPDX-License-Identifier: GPL-3.0-only
//! Treadwork listens to displaced feet, never direction keys alone.
use super::{Motion, Run, Shot, dist2, guardian, rotate};

pub const FIRST: usize = crate::gun_catalog::TREADWORK_FIRST;
pub const LAST: usize = FIRST + crate::ranged_treadwork_catalog::COUNT - 1;

#[derive(Clone, Copy, Default)]
pub(super) struct State {
    stage: u8,
    beat: u8,
    side: i8,
}

pub(super) fn controlled(m: Motion) -> bool {
    matches!(
        m,
        Motion::TreadSled
            | Motion::TreadTripod
            | Motion::TreadChase
            | Motion::TreadFeint
            | Motion::TreadCrossbar
            | Motion::TreadRepose
    )
}

fn dot(a: (f32, f32), b: (f32, f32)) -> f32 {
    a.0 * b.0 + a.1 * b.1
}
fn side(n: f32, dead: f32) -> i8 {
    if n > dead {
        1
    } else if n < -dead {
        -1
    } else {
        0
    }
}

impl Run {
    pub(super) fn treadwork_motion(&self, p: &mut Shot) -> bool {
        if p.hostile || p.subshot || !controlled(p.motion) {
            return false;
        }
        let h = p.heading;
        let right = (-h.1, h.0);
        let foot = (self.px - self.trail[0].0, self.py - self.trail[0].1);
        // A displaced vehicle or a dash is not a walking beat.
        let foot = if self.mech.mounted() || self.dodge > 0 || dist2(foot.0, foot.1) > 11. {
            (0., 0.)
        } else {
            foot
        };
        let (forward, lateral) = (dot(foot, h), dot(foot, right));
        let awake = dist2(foot.0, foot.1) > 0.12;
        let mut d = h;
        let mut speed = p.speed;
        match p.motion {
            // Continuous bounded parallel carriage: walk sideways to move the
            // live carriage, then it finishes from the new lane under its own power.
            Motion::TreadSled if p.elapsed <= 14 => {
                p.vx = h.0 * speed + right.0 * lateral.clamp(-1.4, 1.4) * 0.88;
                p.vy = h.1 * speed + right.1 * lateral.clamp(-1.4, 1.4) * 0.88;
                return true;
            }
            // Stay planted for six actual ticks, then step backwards. Forward
            // movement instead cancels the bonus and sends an ordinary shot.
            Motion::TreadTripod => {
                if p.tread.stage == 0 {
                    if !awake {
                        p.tread.beat = p.tread.beat.saturating_add(1);
                    } else if forward < -0.60 && p.tread.beat >= 6 {
                        p.tread.stage = 2;
                    } else {
                        p.tread.stage = 1;
                    }
                    if p.elapsed > 22 && p.tread.stage == 0 {
                        p.tread.stage = 1;
                    }
                }
                speed *= match p.tread.stage {
                    0 => 0.09,
                    2 => 1.65,
                    _ => 1.,
                };
            }
            // Keep pace on the same lane. Side-running or stopping the
            // chase lets the projectile immediately coast at normal speed.
            Motion::TreadChase => {
                let separation = (p.x - self.px, p.y - self.py);
                if forward > 0.65 && dot(separation, h) > 12. && dot(separation, right).abs() < 6. {
                    speed *= 1.34;
                }
            }
            // Physically step left-right (or right-left) after launch. The
            // second opposite foot commits the live dart to that side.
            Motion::TreadFeint => {
                let s = side(lateral, 0.55);
                if p.tread.stage == 0 && p.elapsed <= 18 && s != 0 {
                    if p.tread.side == 0 {
                        p.tread.side = s;
                    } else if s != p.tread.side {
                        p.tread.side = s;
                        p.tread.stage = 1;
                    }
                }
                if p.tread.stage == 1 {
                    d = rotate(h, f32::from(p.tread.side) * 0.68);
                }
            }
            // Cross the actual launch line after stepping far enough to
            // define the first side. Reversing without crossing does not arm.
            Motion::TreadCrossbar => {
                let pos = (self.px - p.origin.0, self.py - p.origin.1);
                let s = side(dot(pos, right), 5.);
                if p.tread.stage == 0 && s != 0 && awake {
                    if p.tread.side == 0 {
                        p.tread.side = s;
                    } else if p.tread.side != s {
                        p.tread.stage = 1;
                    }
                }
            }
            // Stand to observe, then really withdraw as the shot travels.
            // The bonus holds only through a sufficiently continuous retreat.
            Motion::TreadRepose if p.tread.stage != 3 => {
                if !awake && p.tread.stage == 0 {
                    p.tread.beat = p.tread.beat.saturating_add(1);
                } else if forward < -0.60 && (p.tread.beat >= 4 || p.tread.stage == 1) {
                    p.tread.stage = 1;
                    p.tread.beat = 4;
                } else if awake {
                    p.tread.stage = 2;
                    p.tread.beat = 0;
                }
            }
            _ => {}
        }
        (p.vx, p.vy) = (d.0 * speed, d.1 * speed);
        true
    }

    /// Called only after actual paid damage. Neither action affects bosses,
    /// adds damage, nor cancels the recipient's active attack.
    pub(super) fn treadwork_landed(&mut self, p: &mut Shot, n: usize) {
        if p.hostile || p.subshot {
            return;
        }
        let Some(e) = self
            .enemies
            .get_mut(n)
            .filter(|e| e.hp > 0 && !guardian(e.kind))
        else {
            return;
        };
        match p.motion {
            Motion::TreadCrossbar if p.tread.stage == 1 && e.windup == 0 && e.lunge == 0 => {
                // Caliper trips the recovery/cooldown clutch of a body that
                // wasn't already committed. Active attacks do not get erased.
                e.cooldown = e.cooldown.max(28);
                e.recovery = e.recovery.max(16);
            }
            Motion::TreadRepose if p.tread.stage == 1 && e.recovery > 0 => {
                // One paid opening refunds a small expenditure, not a second
                // stun. Piercing through several foes cannot duplicate payment.
                self.stamina = (self.stamina + 6.).min(super::STAMINA);
                p.tread.stage = 3;
            }
            _ => {}
        }
    }
}

impl Shot {
    /// Static shapes intentionally survive reduced-effects mode.
    pub fn treadwork_cue(&self) -> Option<u8> {
        if self.hostile || self.subshot {
            return None;
        }
        match self.motion {
            Motion::TreadSled if self.elapsed <= 14 => Some(0),
            Motion::TreadTripod if self.tread.stage == 0 => Some(1),
            Motion::TreadTripod if self.tread.stage == 2 => Some(2),
            Motion::TreadChase if dist2(self.vx, self.vy) > self.speed.powi(2) * 1.5 => Some(3),
            Motion::TreadFeint if self.tread.stage == 1 => Some(4),
            Motion::TreadCrossbar if self.tread.stage == 1 => Some(5),
            Motion::TreadRepose if self.tread.stage == 1 => Some(6),
            _ => None,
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

    fn foe(x: f32, y: f32, kind: u8, recovery: u16) -> Enemy {
        Enemy {
            x,
            y,
            kind,
            hp: 90,
            max_hp: 90,
            windup: 0,
            recovery,
            attack_dir: (0., 0.),
            marked: 0,
            cooldown: 210,
            lunge: 0,
        }
    }
    fn arena(n: usize, e: Enemy) -> Run {
        let mut r = Run::default();
        r.resume_seeded(0, 0, 1, 2939);
        r.mode = Mode::Fight;
        r.auto_aim = false;
        r.layout.cover.clear();
        r.props.clear();
        (r.px, r.py) = (190., 150.);
        r.enemies = vec![e];
        let w = GUNS[FIRST + n].chassis;
        r.weapon = w;
        r.gun_ids[w] = (FIRST + n) as u16;
        r.fusion.slots = [
            Some(FusedGun::plain(
                [Weapon::Impulse, Weapon::Fan, Weapon::Drill][w],
            )),
            None,
        ];
        r
    }
    fn fire(r: &mut Run) {
        r.step(Input {
            ax: 1,
            fire: true,
            ..Default::default()
        });
    }
    fn step(r: &mut Run, n: usize, dx: i8, dy: i8) {
        for _ in 0..n {
            r.step(Input {
                dx,
                dy,
                ..Default::default()
            });
        }
    }
    fn projectile(r: &Run) -> &Shot {
        r.shots
            .iter()
            .find(|p| !p.hostile && controlled(p.motion))
            .unwrap()
    }

    #[test]
    fn treadwork_sled_rebased_lane_after_real_sideways_walk() {
        let mut r = arena(0, foe(340., 179., 1, 0));
        fire(&mut r);
        let y = projectile(&r).y;
        step(&mut r, 6, 0, 1);
        assert!(projectile(&r).y > y + 4.);
        step(&mut r, 10, 0, 0);
        let y2 = projectile(&r).y;
        step(&mut r, 1, 0, -1);
        assert_eq!(projectile(&r).y, y2);
    }

    #[test]
    fn treadwork_tripod_has_quick_stand_back_release_and_normal_forward_shot() {
        let mut r = arena(1, foe(342., 179., 1, 0));
        fire(&mut r);
        step(&mut r, 6, 0, 0);
        let slow = projectile(&r).vx;
        assert_eq!(projectile(&r).treadwork_cue(), Some(1));
        step(&mut r, 1, -1, 0);
        assert_eq!(projectile(&r).treadwork_cue(), Some(2));
        assert!(projectile(&r).vx > slow * 10.);
        let mut other = arena(1, foe(342., 179., 1, 0));
        fire(&mut other);
        step(&mut other, 3, -1, 0);
        assert_eq!(projectile(&other).treadwork_cue(), None);
        assert!(projectile(&other).vx > slow * 5. && projectile(&other).vx < projectile(&r).vx);
    }

    #[test]
    fn treadwork_chase_requires_displaced_feet_not_a_key_against_cover() {
        let mut r = arena(2, foe(342., 179., 1, 0));
        fire(&mut r);
        step(&mut r, 8, 0, 0);
        step(&mut r, 1, 1, 0);
        assert_eq!(projectile(&r).treadwork_cue(), Some(3));
        step(&mut r, 1, 0, 1);
        assert_eq!(projectile(&r).treadwork_cue(), None);

        let mut wall = arena(2, foe(342., 179., 1, 0));
        fire(&mut wall);
        step(&mut wall, 10, 0, 0);
        wall.layout.cover.push(Rect {
            x: 198,
            y: 135,
            w: 8,
            h: 30,
        });
        step(&mut wall, 8, 1, 0);
        assert!(wall.px < 196.);
        assert_eq!(projectile(&wall).treadwork_cue(), None);
    }

    #[test]
    fn treadwork_feint_does_not_turn_until_opposite_displacement() {
        let mut r = arena(3, foe(342., 179., 1, 0));
        fire(&mut r);
        step(&mut r, 3, 0, 1);
        assert_eq!(projectile(&r).vy, 0.);
        step(&mut r, 1, 0, -1);
        assert!(projectile(&r).vy < -0.5);
        step(&mut r, 3, 0, 0);
        assert!(projectile(&r).vy < -0.5);
    }

    #[test]
    fn treadwork_crossbar_pays_only_after_two_sides_and_real_contact() {
        let target = || foe(251., 150., 1, 0);
        let mut r = arena(4, target());
        fire(&mut r);
        step(&mut r, 3, 0, 1);
        step(&mut r, 6, 0, -1);
        assert_eq!(projectile(&r).treadwork_cue(), Some(5));
        assert_eq!(r.enemies[0].hp, 90);
        for _ in 0..40 {
            if r.enemies[0].hp < 90 {
                break;
            }
            step(&mut r, 1, 0, 0);
        }
        assert!(r.enemies[0].hp < 90);
        assert_eq!(r.enemies[0].recovery, 16);
        let mut baseline = arena(4, target());
        fire(&mut baseline);
        step(&mut baseline, 35, 0, 0);
        assert!(baseline.enemies[0].hp < 90);
        assert_eq!(baseline.enemies[0].recovery, 0);
    }

    #[test]
    fn treadwork_repose_counts_existing_recovery_once_and_only_on_damage() {
        let mut r = arena(5, foe(252., 150., 1, 50));
        r.stamina = 49.;
        r.stamina_delay = 100;
        fire(&mut r);
        step(&mut r, 5, 0, 0);
        step(&mut r, 1, -1, 0);
        assert_eq!(r.stamina, 49.);
        assert_eq!(projectile(&r).treadwork_cue(), Some(6));
        step(&mut r, 20, 0, 0);
        assert_eq!(r.stamina, 55.);
        assert!(r.enemies[0].hp < 90);
        let mut not_exposed = arena(5, foe(252., 150., 1, 0));
        not_exposed.stamina = 49.;
        not_exposed.stamina_delay = 100;
        fire(&mut not_exposed);
        step(&mut not_exposed, 5, 0, 0);
        step(&mut not_exposed, 1, -1, 0);
        step(&mut not_exposed, 20, 0, 0);
        assert!(not_exposed.enemies[0].hp < 90);
        assert_eq!(not_exposed.stamina, 49.);
    }
}
