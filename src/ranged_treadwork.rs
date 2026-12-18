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
        let foot = if self.mech.mounted() || dist2(foot.0, foot.1) > 11. {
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
            Motion::TreadRepose => {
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
    /// adds damage, nor fakes the recipient's phase or attack.
    pub(super) fn treadwork_landed(&mut self, p: &Shot, n: usize) {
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
                // Knowing when a foe is already recovering buys a short window,
                // never a stun against an attack in progress or infinite stacking.
                e.recovery = e.recovery.max(27);
            }
            _ => {}
        }
    }
}
