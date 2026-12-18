// SPDX-License-Identifier: GPL-3.0-only
//! Room-aware aiming instruments and actual collision-contingent attacks.
use super::ranged_wave_g::line_clear;
use super::{Motion, Run, Shot, Stats, hit_bit, unit};
type Pos = (f32, f32);
pub const FIRST: usize = 174;
pub const LAST: usize = 181;
pub(super) fn controlled(m: Motion) -> bool {
    use Motion::*;
    matches!(
        m,
        PairedStaple
            | LethalSplice
            | TunnelRibs
            | CoverDuplex
            | SnapRail
            | CounterWeight
            | TellTrap
            | RecoveryLatch
    )
}
fn add(a: Pos, b: Pos) -> Pos {
    (a.0 + b.0, a.1 + b.1)
}
fn sub(a: Pos, b: Pos) -> Pos {
    (a.0 - b.0, a.1 - b.1)
}
fn mul(a: Pos, k: f32) -> Pos {
    (a.0 * k, a.1 * k)
}
fn dot(a: Pos, b: Pos) -> f32 {
    a.0 * b.0 + a.1 * b.1
}
fn len(a: Pos) -> f32 {
    a.0.hypot(a.1)
}
fn ortho(a: Pos) -> Pos {
    (-a.1, a.0)
}
fn norm(a: Pos) -> Pos {
    unit(a.0, a.1)
}
fn inside((x, y): Pos) -> bool {
    (super::X.0..=super::X.1).contains(&x) && (super::Y.0..=super::Y.1).contains(&y)
}
#[derive(Clone, Copy)]
struct Tell {
    at: Pos,
    ttl: u8,
    watched: Option<(usize, u8)>,
    stats: Stats,
    frame: usize,
}
#[derive(Default)]
pub(super) struct Kit {
    trap: Option<Tell>,
}
impl Run {
    fn wave_s_lane(&self, a: Pos, b: Pos) -> bool {
        inside(a) && inside(b) && line_clear(&self.layout.cover, a, b)
    }
    fn wave_s_tap(&mut self, a: Pos, d: Pos, s: Stats, f: usize, mask: u64, life: u16) {
        let n = self.shots.len();
        self.friendly(a.0, a.1, d, s, true, false, f);
        if let Some(p) = self.shots.get_mut(n) {
            p.ghost = false;
            p.hit_mask = mask;
            p.age = p.age.min(life);
        }
    }
    pub(super) fn wave_s_ports(
        &mut self,
        gun: usize,
        echo: bool,
        at: Pos,
        aim: Pos,
        s: Stats,
    ) -> bool {
        if echo || !matches!(gun, FIRST_PLUS_TWO | FIRST_PLUS_THREE) {
            return false;
        }
        let side = ortho(aim);
        let frame = super::GUNS[gun].chassis;
        let left = add(at, mul(side, 12.));
        let right = add(at, mul(side, -12.));
        let head = add(at, mul(aim, 26.));
        if gun == FIRST + 2 {
            // Only an actual double-walled channel converges the ports.
            if self.wave_s_lane(at, head)
                && !self.wave_s_lane(at, left)
                && !self.wave_s_lane(at, right)
                && inside(left)
                && inside(right)
            {
                self.wave_s_tap(at, aim, s, frame, 0, 36);
                self.wave_s_tap(at, norm(add(aim, mul(side, 0.055))), s, frame, 0, 22);
                self.wave_s_tap(at, norm(add(aim, mul(side, -0.055))), s, frame, 0, 22);
                return true;
            }
        } else if !self.wave_s_lane(at, head)
            && inside(head)
            && [left, right]
                .into_iter()
                .all(|p| self.wave_s_lane(at, p) && self.wave_s_lane(p, add(p, mul(aim, 29.))))
        {
            self.wave_s_tap(left, aim, s, frame, 0, 29);
            self.wave_s_tap(right, aim, s, frame, 0, 29);
            return true;
        }
        false
    }
    pub(super) fn wave_s_path(&self, p: &mut Shot) -> bool {
        if p.hostile {
            return true;
        }
        let at = (p.x, p.y);
        match p.motion {
            Motion::SnapRail if p.elapsed == 7 => {
                let equal = (p.heading.0.abs() - p.heading.1.abs()).abs() < 0.001;
                let center = (
                    (super::X.0 + super::X.1) * 0.5,
                    (super::Y.0 + super::Y.1) * 0.5,
                );
                let toward = sub(center, at);
                let x_first = if equal {
                    toward.0 * p.heading.0 >= toward.1 * p.heading.1
                } else {
                    p.heading.0.abs() > p.heading.1.abs()
                };
                let dir = if x_first {
                    (p.heading.0.signum(), 0.)
                } else {
                    (0., p.heading.1.signum())
                };
                p.heading = dir;
                (p.vx, p.vy) = mul(dir, p.speed);
            }
            Motion::CounterWeight => {
                let side = ortho(p.heading);
                let hero = (self.px, self.py);
                let shift = -dot(sub(hero, p.origin), side).clamp(-13., 13.);
                let current = dot(sub(at, p.origin), side);
                (p.vx, p.vy) = add(
                    mul(p.heading, p.speed),
                    mul(side, (shift - current).clamp(-2., 2.)),
                );
            }
            _ => return true,
        }
        self.wave_s_lane(at, add(at, (p.vx, p.vy)))
    }
    pub(super) fn wave_s_contact(&self, p: &Shot, n: usize) -> bool {
        match p.motion {
            Motion::PairedStaple | Motion::TellTrap => false,
            Motion::RecoveryLatch => {
                self.enemies[n].recovery > 0
                    && self.enemies[n].windup == 0
                    && self.enemies[n].lunge == 0
            }
            _ => true,
        }
    }
    pub fn workshop_staples(&self) -> impl Iterator<Item = (Pos, Pos)> + '_ {
        self.shots
            .iter()
            .filter(|p| p.motion == Motion::PairedStaple)
            .map(|p| {
                let at = (p.x, p.y);
                let side = mul(ortho(p.heading), 13.);
                (add(at, side), sub(at, side))
            })
    }
    pub fn workshop_trap(&self) -> Option<(Pos, bool)> {
        self.ranged_s.trap.map(|t| (t.at, t.watched.is_some()))
    }
    pub(super) fn wave_s_staple(&mut self, p: &Shot) -> bool {
        if p.motion != Motion::PairedStaple {
            return false;
        }
        let at = (p.x, p.y);
        let side = mul(ortho(p.heading), 13.);
        let a = add(at, side);
        let b = sub(at, side);
        let find = |pos: Pos, exclude: Option<usize>| {
            self.enemies
                .iter()
                .enumerate()
                .find(|&(n, e)| {
                    e.hp > 0
                        && exclude != Some(n)
                        && len(sub(pos, (e.x, e.y))) <= e.radius()
                        && self.wave_s_lane(at, pos)
                        && self.wave_s_lane(pos, (e.x, e.y))
                })
                .map(|(n, _)| n)
        };
        let Some(first) = find(a, None) else {
            return false;
        };
        let Some(second) = find(b, Some(first)) else {
            return false;
        };
        self.damage(first, p.damage);
        self.damage(second, p.damage);
        true
    }
    pub(super) fn wave_s_death(&mut self, p: &Shot, n: usize) -> bool {
        if p.motion != Motion::LethalSplice || self.enemies[n].hp > 0 {
            return false;
        }
        let at = (p.x, p.y);
        let origin = add(at, mul(p.heading, 7.));
        if let Some(s) = p.stats {
            if self.wave_s_lane(at, origin)
                && self.wave_s_lane(origin, add(origin, mul(p.heading, 3.)))
            {
                self.wave_s_tap(origin, p.heading, s, p.frame, p.hit_mask | hit_bit(n), 18);
            }
        }
        true
    }
    pub(super) fn wave_s_plant(&mut self, p: &Shot) -> bool {
        if p.motion != Motion::TellTrap || p.elapsed != 7 {
            return false;
        }
        let at = (p.x, p.y);
        if self.ranged_s.trap.is_none() && self.wave_s_lane(p.origin, at) {
            if let Some(stats) = p.stats {
                self.ranged_s.trap = Some(Tell {
                    at,
                    ttl: 108,
                    watched: None,
                    stats,
                    frame: p.frame,
                });
            }
        }
        true
    }
    pub(super) fn wave_s_tell(&mut self) {
        let Some(mut t) = self.ranged_s.trap.take() else {
            return;
        };
        if t.ttl == 0 {
            return;
        }
        t.ttl -= 1;
        let can_see = |e: &super::Enemy| {
            e.hp > 0 && len(sub((e.x, e.y), t.at)) <= 43. && self.wave_s_lane(t.at, (e.x, e.y))
        };
        if let Some((i, off)) = t.watched {
            if let Some(e) = self.enemies.get(i) {
                if e.kind == off && e.windup == 0 && e.lunge == 0 && e.recovery > 0 && can_see(e) {
                    let aim = norm(sub((e.x, e.y), t.at));
                    self.wave_s_tap(t.at, aim, t.stats, t.frame, 0, 20);
                    return;
                }
                if e.kind != off || !can_see(e) {
                    t.watched = None;
                }
            } else {
                t.watched = None;
            }
        }
        if t.watched.is_none() {
            t.watched = self
                .enemies
                .iter()
                .enumerate()
                .find(|(_, e)| e.windup > 0 && can_see(e))
                .map(|(n, e)| (n, e.kind));
        }
        self.ranged_s.trap = Some(t);
    }
}
const FIRST_PLUS_TWO: usize = FIRST + 2;
const FIRST_PLUS_THREE: usize = FIRST + 3;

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
            attack_dir: (-1., 0.),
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
    fn tick(r: &mut Run, n: usize) {
        for _ in 0..n {
            r.step(Input::default());
        }
    }
    #[test]
    fn paired_staple_lands_only_on_two_distinct_visible_bodies() {
        let mut r = duel(174);
        r.enemies
            .extend([foe(200., 113.), foe(200., 87.), foe(200., 100.)]);
        fire(&mut r);
        tick(&mut r, 8);
        assert!(r.enemies[1].hp < 80 && r.enemies[2].hp < 80);
        assert_eq!(r.enemies[3].hp, 80);
        let mut r = duel(174);
        r.enemies.extend([foe(200., 113.), foe(200., 100.)]);
        fire(&mut r);
        tick(&mut r, 8);
        assert!(r.enemies.iter().all(|e| e.hp == 80));
    }
    #[test]
    fn lethal_splice_emits_once_only_after_confirmed_first_death() {
        let mut r = duel(175);
        r.enemies.extend([foe(194., 100.), foe(232., 100.)]);
        r.enemies[1].hp = 1;
        fire(&mut r);
        tick(&mut r, 14);
        assert_eq!(r.enemies[1].hp, 0);
        assert!(r.enemies[2].hp < 80 && r.shots.is_empty());
        let mut r = duel(175);
        r.enemies.extend([foe(194., 100.), foe(232., 100.)]);
        fire(&mut r);
        tick(&mut r, 14);
        assert_eq!(r.enemies[2].hp, 80);
    }
    #[test]
    fn tunnel_ribs_need_two_real_side_walls_with_a_clear_center() {
        let mut r = duel(176);
        r.layout.cover.extend([
            Rect {
                x: 159,
                y: 89,
                w: 35,
                h: 4,
            },
            Rect {
                x: 159,
                y: 108,
                w: 35,
                h: 4,
            },
        ]);
        fire(&mut r);
        assert_eq!(r.shots.len(), 3);
        assert!(r.shots.iter().any(|p| p.vy > 0.1) && r.shots.iter().any(|p| p.vy < -0.1));
        let mut r = duel(176);
        r.layout.cover.push(Rect {
            x: 159,
            y: 89,
            w: 35,
            h: 4,
        });
        fire(&mut r);
        assert_eq!(r.shots.len(), 1);
    }
    #[test]
    fn duplex_replaces_blocked_center_with_two_safely_open_muzzles() {
        let mut r = duel(177);
        r.layout.cover.push(Rect {
            x: 185,
            y: 96,
            w: 6,
            h: 8,
        });
        fire(&mut r);
        assert_eq!(r.shots.len(), 2);
        assert!(r.shots.iter().any(|p| p.y == 88.) && r.shots.iter().any(|p| p.y == 112.));
        let mut r = duel(177);
        r.layout.cover.extend([
            Rect {
                x: 185,
                y: 96,
                w: 6,
                h: 8,
            },
            Rect {
                x: 185,
                y: 85,
                w: 4,
                h: 4,
            },
        ]);
        fire(&mut r);
        assert_eq!(r.shots.len(), 1);
    }
    #[test]
    fn rail_chooses_the_axis_of_actual_free_aim_at_the_seventh_tick() {
        let mut r = duel(178);
        r.step(Input {
            fire: true,
            pointer_aim: Some((80., 35.)),
            ..Default::default()
        });
        tick(&mut r, 4);
        assert!(r.shots[0].vy > 0.1);
        tick(&mut r, 3);
        assert_eq!(r.shots[0].vy, 0.);
        let mut r = duel(178);
        r.step(Input {
            fire: true,
            pointer_aim: Some((35., 80.)),
            ..Default::default()
        });
        tick(&mut r, 7);
        assert_eq!(r.shots[0].vx, 0.);
        assert!(r.shots[0].vy > 2.);
    }
    #[test]
    fn counterweight_responds_opposite_to_actual_walk_then_stays_bounded() {
        let mut r = duel(179);
        fire(&mut r);
        for _ in 0..12 {
            r.step(Input {
                dy: 1,
                ..Default::default()
            });
        }
        assert!(r.py > 116.);
        assert!((r.shots[0].y - 87.).abs() < 0.1);
        let mut r = duel(179);
        fire(&mut r);
        tick(&mut r, 12);
        assert_eq!(r.shots[0].y, 100.);
    }
    #[test]
    fn tell_trap_tracks_real_windup_finish_then_fires_once_not_before() {
        let mut r = duel(180);
        let mut e = foe(218., 100.);
        e.kind = 1;
        e.windup = 15;
        r.enemies.push(e);
        fire(&mut r);
        tick(&mut r, 11);
        assert!(r.workshop_trap().is_some_and(|(_, watched)| watched));
        assert!(!r.shots.iter().any(|p| !p.hostile));
        tick(&mut r, 10);
        assert!(r.workshop_trap().is_none());
        assert!(r.enemies[1].hp < 80);
        let mut r = duel(180);
        r.enemies.push(foe(218., 100.));
        fire(&mut r);
        tick(&mut r, 20);
        assert!(r.workshop_trap().is_some());
        assert_eq!(r.enemies[1].hp, 80);
    }
    #[test]
    fn latch_leaves_winding_body_untouched_and_hits_a_recovering_one() {
        let mut r = duel(181);
        let mut e = foe(216., 100.);
        e.kind = 1;
        e.windup = 1;
        r.enemies.extend([foe(188., 100.), e]);
        fire(&mut r);
        tick(&mut r, 12);
        assert_eq!(r.enemies[1].hp, 80);
        assert!(r.enemies[2].hp < 80 && r.enemies[2].recovery > 0);
    }
}
