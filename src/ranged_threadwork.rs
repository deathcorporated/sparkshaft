// SPDX-License-Identifier: GPL-3.0-only
//! Direct player and projectile geometry: each commitment is visible and costs
//! the normal input. No changes to terrain, enemy intent, magic or save state.
use super::{Motion, Run, Shot, Stats, hit_bit, inside_cover, line_clear, unit};

pub const COUNT: usize = 8;
pub const FIRST: usize = crate::gun_catalog::THREADWORK_FIRST;
pub const LAST: usize = FIRST + COUNT - 1;
type Pos = (f32, f32);
#[derive(Default)]
pub(super) struct Kit {
    previous: Option<Pos>,
    swept: Option<(Pos, Pos)>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CueKind {
    LiveThread,
    LinkedNeedles,
    Anchored,
    Reeling,
    Comb,
}
#[derive(Clone, Copy, Debug)]
pub struct Cue {
    pub from: Pos,
    pub to: Pos,
    pub kind: CueKind,
    pub teeth_from: Option<Pos>,
}

pub(super) fn controlled(m: Motion) -> bool {
    matches!(
        m,
        Motion::ThreadPort
            | Motion::ThreadStar
            | Motion::ThreadSpool
            | Motion::ThreadShear
            | Motion::ThreadSquare
            | Motion::ThreadReel
            | Motion::ThreadRetracted
            | Motion::ThreadWingL
            | Motion::ThreadWingR
            | Motion::ThreadAnchor
            | Motion::ThreadHeld
            | Motion::ThreadComb
    )
}

fn add(a: Pos, b: Pos) -> Pos {
    (a.0 + b.0, a.1 + b.1)
}
fn sub(a: Pos, b: Pos) -> Pos {
    (a.0 - b.0, a.1 - b.1)
}
fn mul(a: Pos, n: f32) -> Pos {
    (a.0 * n, a.1 * n)
}
fn perp(a: Pos) -> Pos {
    (-a.1, a.0)
}
fn dot(a: Pos, b: Pos) -> f32 {
    a.0 * b.0 + a.1 * b.1
}
fn cross(a: Pos, b: Pos) -> f32 {
    a.0 * b.1 - a.1 * b.0
}
fn len2(v: Pos) -> f32 {
    dot(v, v)
}
fn norm(v: Pos) -> Pos {
    unit(v.0, v.1)
}
fn pos(p: &Shot) -> Pos {
    (p.x, p.y)
}
fn direct(p: &Shot) -> bool {
    !p.hostile && !p.bounced
        // Only these intentionally authored second heads preserve geometry.
        // The existing donor and echo gates normalize all synthetic motions.
        && (!p.subshot || matches!(p.motion,Motion::ThreadStar | Motion::ThreadWingR))
}
fn distance_to(line: (Pos, Pos), p: Pos) -> f32 {
    let d = sub(line.1, line.0);
    let len = len2(d);
    let t = if len < 0.01 {
        0.
    } else {
        (dot(sub(p, line.0), d) / len).clamp(0., 1.)
    };
    len2(sub(p, add(line.0, mul(d, t))))
}

fn intersection((a, b): (Pos, Pos), (c, d): (Pos, Pos)) -> Option<Pos> {
    let ab = sub(b, a);
    let cd = sub(d, c);
    let delta = sub(c, a);
    let q = cross(ab, cd);
    if q.abs() < 0.03 {
        return None;
    }
    let x = cross(delta, cd) / q;
    let y = cross(delta, ab) / q;
    // Exclude muzzle/bolt endpoints and stationary dashes: geometry is swept,
    // not distance to an invisible interaction key.
    ((0.10..=0.90).contains(&x) && (0.05..=1.0).contains(&y)).then(|| add(a, mul(ab, x)))
}
fn paired(a: &Shot, b: &Shot) -> bool {
    a.age > 0
        && b.age > 0
        && direct(a)
        && direct(b)
        && a.motion == Motion::ThreadPort
        && b.motion == Motion::ThreadStar
        && a.origin == b.origin
        && a.elapsed == b.elapsed
}
fn comb_line(p: &Shot) -> (Pos, Pos) {
    let side = perp(p.heading);
    let tip = pos(p);
    // Alternating left/right teeth are actual asymmetric collision extents.
    let reach = if p.elapsed % 10 < 5 {
        (10., 3.)
    } else {
        (3., 10.)
    };
    (add(tip, mul(side, -reach.0)), add(tip, mul(side, reach.1)))
}
impl Run {
    pub fn threadwork_cues(&self) -> impl Iterator<Item = Cue> + '_ {
        self.shots
            .iter()
            .filter_map(move |p| {
                if !direct(p) || p.age == 0 {
                    return None;
                }
                let (from, to, kind) = match p.motion {
                    Motion::ThreadShear => (p.origin, pos(p), CueKind::LiveThread),
                    Motion::ThreadPort => {
                        let b = self.shots.iter().find(|b| paired(p, b))?;
                        (pos(p), pos(b), CueKind::LinkedNeedles)
                    }
                    Motion::ThreadHeld => (p.origin, pos(p), CueKind::Anchored),
                    Motion::ThreadRetracted => (pos(p), (self.px, self.py), CueKind::Reeling),
                    Motion::ThreadComb if p.elapsed >= 5 => {
                        let (a, b) = comb_line(p);
                        (a, b, CueKind::Comb)
                    }
                    _ => return None,
                };
                (line_clear(&self.layout.cover, from, to) || matches!(kind, CueKind::Comb))
                    .then_some(Cue {
                        from,
                        to,
                        kind,
                        teeth_from: (kind == CueKind::Comb).then_some(pos(p)),
                    })
            })
            .take(10)
    }

    pub(super) fn threadwork_motion(&self, p: &mut Shot) -> Option<bool> {
        if !direct(p) {
            return None;
        }
        let player = (self.px, self.py);
        let h = p.heading;
        let side = perp(h);
        let forward = mul(h, p.speed);
        let velocity = match p.motion {
            Motion::ThreadPort | Motion::ThreadStar => {
                let lateral = if p.elapsed <= 6 {
                    if p.motion == Motion::ThreadPort {
                        -0.42
                    } else {
                        0.42
                    }
                } else {
                    0.
                };
                add(forward, mul(side, p.speed * lateral))
            }
            Motion::ThreadSpool => {
                let desired = dot(sub(player, p.origin), side).clamp(-36., 36.);
                let current = dot(sub(pos(p), p.origin), side);
                add(
                    forward,
                    mul(side, ((desired - current) * 0.29).clamp(-2.6, 2.6)),
                )
            }
            Motion::ThreadSquare => match p.elapsed {
                5..=9 => mul(side, -p.speed * 0.83),
                15..=19 => mul(side, p.speed * 0.83),
                25..=27 => mul(side, -p.speed * 0.75),
                _ => forward,
            },
            Motion::ThreadWingL | Motion::ThreadWingR if p.elapsed <= 7 => mul(
                side,
                if p.motion == Motion::ThreadWingL {
                    -p.speed * 0.8
                } else {
                    p.speed * 0.8
                },
            ),
            Motion::ThreadWingL | Motion::ThreadWingR => forward,
            Motion::ThreadRetracted => {
                let v = sub(player, pos(p));
                if len2(v) < 8_f32.powi(2) {
                    return Some(false);
                }
                mul(norm(v), p.speed * 0.8)
            }
            Motion::ThreadHeld => {
                let distance = len2(sub(player, pos(p))).sqrt();
                let initial = len2(sub(p.origin, pos(p))).sqrt();
                if distance >= initial + 13. && line_clear(&self.layout.cover, pos(p), player) {
                    p.motion = Motion::ThreadRetracted;
                    p.age = p.age.min(26);
                    p.bounce = 0;
                    p.pierce = 0;
                    mul(norm(sub(player, pos(p))), p.speed * 0.95)
                } else {
                    (0., 0.)
                }
            }
            _ => return None,
        };
        (p.vx, p.vy) = velocity;
        Some(true)
    }

    /// When the first actual cover collision is reported, the anchor stays on
    /// the last valid projectile point. Outer boundaries never call this.
    pub(super) fn threadwork_wall(&self, p: &mut Shot) -> bool {
        if !direct(p) || p.motion != Motion::ThreadAnchor {
            return false;
        }
        p.motion = Motion::ThreadHeld;
        p.origin = (self.px, self.py);
        p.age = 82;
        p.bounce = 0;
        p.pierce = 0;
        (p.vx, p.vy) = (0., 0.);
        true
    }

    pub(super) fn threadwork_swapped(&mut self, old: usize) {
        if old != FIRST + 4 || self.active_gun_id() == old {
            return;
        }
        if let Some(q) = self
            .shots
            .iter_mut()
            .rev()
            .find(|q| q.motion == Motion::ThreadReel && direct(q) && q.age > 0)
        {
            q.motion = Motion::ThreadRetracted;
            q.age = q.age.min(26);
            q.bounce = 0;
            q.pierce = 0;
        }
    }

    pub(super) fn threadwork_projectile(&mut self, p: &Shot, s: Stats) -> bool {
        if !direct(p) || p.motion != Motion::ThreadShear || p.elapsed < 3 || self.dodge == 0 {
            return false;
        }
        let Some(path) = self.threadwork.swept else {
            return false;
        };
        let Some(at) = intersection((p.origin, pos(p)), path) else {
            return false;
        };
        if !line_clear(&self.layout.cover, p.origin, pos(p))
            || inside_cover(&self.layout.cover, at.0, at.1, 0.)
        {
            return false;
        }
        for sign in [-1., 1.] {
            let before = self.shots.len();
            self.friendly(
                at.0,
                at.1,
                mul(perp(p.heading), sign),
                s,
                true,
                false,
                p.frame,
            );
            if let Some(q) = self.shots.get_mut(before) {
                q.age = q.age.min(10);
                q.bounce = 0;
                q.pierce = 0;
                q.ghost = false;
            }
        }
        self.effect(at.0, at.1, 12., 13, 6);
        true
    }

    pub(super) fn threadwork_before_shots(&mut self, shots: &mut [Shot]) {
        let current = (self.px, self.py);
        let old = self.threadwork.previous.replace(current).unwrap_or(current);
        self.threadwork.swept = (len2(sub(current, old)) > 0.01).then_some((old, current));
        for a in 0..shots.len() {
            if shots[a].motion != Motion::ThreadPort {
                continue;
            }
            let Some(b) = (0..shots.len()).find(|&b| paired(&shots[a], &shots[b])) else {
                continue;
            };
            let a_pos = pos(&shots[a]);
            let b_pos = pos(&shots[b]);
            if len2(sub(a_pos, b_pos)) < 100. || !line_clear(&self.layout.cover, a_pos, b_pos) {
                continue;
            }
            let target = self
                .enemies
                .iter()
                .enumerate()
                .find(|&(n, e)| {
                    let at = (e.x, e.y);
                    e.hp > 0
                        && hit_bit(n) != 0
                        && (shots[a].hit_mask | shots[b].hit_mask) & hit_bit(n) == 0
                        && len2(sub(at, a_pos)) > (e.radius() + 1.).powi(2)
                        && len2(sub(at, b_pos)) > (e.radius() + 1.).powi(2)
                        && distance_to((a_pos, b_pos), at) < (e.radius() + 1.).powi(2)
                        && line_clear(&self.layout.cover, a_pos, at)
                })
                .map(|(n, e)| (n, (e.x, e.y)));
            if let Some((n, at)) = target {
                let before = self.enemies[n].hp;
                self.damage(n, 1);
                if self.enemies[n].hp < before {
                    for i in [a, b] {
                        shots[i].motion = Motion::Normal;
                        shots[i].hit_mask |= hit_bit(n);
                    }
                    self.effect(at.0, at.1, 8., 15, 2);
                }
            }
        }
    }

    pub(super) fn threadwork_contact_shape(
        &self,
        p: &Shot,
        enemy: (f32, f32),
        radius: f32,
    ) -> Option<bool> {
        if p.motion == Motion::ThreadHeld {
            return Some(false);
        }
        if p.motion != Motion::ThreadComb || !direct(p) || p.elapsed < 5 {
            return None;
        }
        let line = comb_line(p);
        Some(
            distance_to(line, enemy) < (radius + 1.).powi(2)
                && line_clear(&self.layout.cover, pos(p), enemy),
        )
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

    fn room(rel: usize, target: Pos) -> Run {
        let mut r = Run::default();
        r.resume_seeded(0, 0, 1, 6727);
        r.mode = Mode::Fight;
        r.auto_aim = false;
        r.layout.cover.clear();
        r.props.clear();
        (r.px, r.py) = (190., 150.);
        r.enemies = vec![Enemy {
            x: target.0,
            y: target.1,
            hp: 90,
            max_hp: 90,
            kind: 1,
            windup: 0,
            recovery: 0,
            attack_dir: (0., 0.),
            marked: 0,
            cooldown: 120,
            lunge: 0,
        }];
        let w = GUNS[FIRST + rel].chassis;
        let frames = [Weapon::Impulse, Weapon::Fan, Weapon::Drill];
        r.gun_ids[w] = (FIRST + rel) as u16;
        r.fusion.slots = [
            Some(FusedGun::plain(frames[w])),
            Some(FusedGun::plain(frames[(w + 1) % 3])),
        ];
        r.weapon = w;
        r
    }
    fn tick(r: &mut Run, n: usize) {
        for _ in 0..n {
            r.step(Input::default());
        }
    }
    fn fire(r: &mut Run) {
        r.step(Input {
            ax: 1,
            fire: true,
            ..Default::default()
        });
    }
    fn walk(r: &mut Run, n: usize, dx: i8, dy: i8) {
        for _ in 0..n {
            r.step(Input {
                dx,
                dy,
                ..Default::default()
            });
        }
    }
    fn shot(r: &Run, m: Motion) -> Option<&Shot> {
        r.shots.iter().find(|s| s.motion == m)
    }
    fn as_cues(r: &Run) -> Vec<Cue> {
        r.threadwork_cues().collect()
    }

    #[test]
    fn live_link_hits_between_needles_once_and_physical_cover_blocks_it() {
        let mut r = room(0, (235., 150.));
        fire(&mut r);
        tick(&mut r, 6);
        assert!(as_cues(&r).iter().any(|x| x.kind == CueKind::LinkedNeedles));
        tick(&mut r, 9);
        assert_eq!(r.enemies[0].hp, 89);
        assert!(shot(&r, Motion::ThreadPort).is_none());
        tick(&mut r, 8);
        assert_eq!(r.enemies[0].hp, 89);

        let mut r = room(0, (235., 151.));
        r.layout.cover.push(Rect {
            x: 224,
            y: 141,
            w: 22,
            h: 4,
        });
        fire(&mut r);
        tick(&mut r, 18);
        assert_eq!(r.enemies[0].hp, 90, "a cover seam isn't a damaging ray");
    }
    #[test]
    fn spool_tracks_only_perpendicular_player_walk_without_turning_aim() {
        let mut lateral = room(1, (325., 95.));
        let mut axial = room(1, (325., 95.));
        fire(&mut lateral);
        fire(&mut axial);
        walk(&mut lateral, 12, 0, 1);
        walk(&mut axial, 12, 1, 0);
        let a = shot(&lateral, Motion::ThreadSpool).unwrap();
        let b = shot(&axial, Motion::ThreadSpool).unwrap();
        assert!(a.y > 160.);
        assert!((b.y - 150.).abs() < 0.1);
        assert_eq!(a.heading, (1., 0.));
        assert_eq!(a.x, b.x);
    }
    #[test]
    fn normal_walk_through_own_thread_does_nothing_but_true_crossing_dash_cuts_it() {
        let mut walking = room(2, (339., 138.));
        let mut dash = room(2, (339., 138.));
        for r in [&mut walking, &mut dash] {
            fire(r);
            walk(r, 10, 1, 1);
        }
        walk(&mut walking, 9, 0, -1);
        assert!(shot(&walking, Motion::ThreadShear).is_some());
        dash.step(Input {
            dy: -1,
            dodge: true,
            ..Default::default()
        });
        for _ in 0..10 {
            if shot(&dash, Motion::ThreadShear).is_none() {
                break;
            }
            walk(&mut dash, 1, 0, -1);
        }
        assert!(shot(&dash, Motion::ThreadShear).is_none());
        let needles = dash
            .shots
            .iter()
            .filter(|q| q.subshot && q.age > 0)
            .collect::<Vec<_>>();
        assert_eq!(needles.len(), 2);
        assert!(needles.iter().any(|q| q.vy > 0.) && needles.iter().any(|q| q.vy < 0.));
        assert!(needles.iter().all(|q| q.vx.abs() < 0.02 && q.age <= 10));
    }
    #[test]
    fn square_route_has_actual_orthogonal_steps_and_cannot_cross_cover() {
        let mut r = room(3, (340., 70.));
        fire(&mut r);
        tick(&mut r, 3);
        let step = pos(shot(&r, Motion::ThreadSquare).unwrap());
        tick(&mut r, 5);
        let corner = pos(shot(&r, Motion::ThreadSquare).unwrap());
        assert_eq!(step.0, corner.0);
        assert!(corner.1 < step.1 - 10.);
        tick(&mut r, 4);
        let next = pos(shot(&r, Motion::ThreadSquare).unwrap());
        assert!(next.0 > corner.0 && next.1 == corner.1);
        tick(&mut r, 8);
        let later = pos(shot(&r, Motion::ThreadSquare).unwrap());
        assert!(later.1 > next.1 + 8.);
        let mut r = room(3, (340., 70.));
        r.layout.cover.push(Rect {
            x: 203,
            y: 136,
            w: 10,
            h: 4,
        });
        fire(&mut r);
        tick(&mut r, 10);
        assert!(shot(&r, Motion::ThreadSquare).is_none());
    }
    #[test]
    fn genuine_tab_switch_reels_live_shot_and_it_never_hurts_on_arrival() {
        let mut r = room(4, (337., 70.));
        fire(&mut r);
        tick(&mut r, 7);
        assert!(shot(&r, Motion::ThreadReel).unwrap().vx > 0.);
        let hp = r.hp;
        r.step(Input {
            weapon_shift: 1,
            ..Default::default()
        });
        assert_ne!(r.active_gun_id(), FIRST + 4);
        assert!(shot(&r, Motion::ThreadRetracted).unwrap().vx < 0.);
        tick(&mut r, 22);
        assert!(shot(&r, Motion::ThreadRetracted).is_none());
        assert_eq!(r.hp, hp);
    }
    #[test]
    fn outboard_needles_travel_laterally_first_then_forward_in_two_separate_lanes() {
        let mut r = room(5, (338., 73.));
        fire(&mut r);
        tick(&mut r, 5);
        let a = pos(shot(&r, Motion::ThreadWingL).unwrap());
        let b = pos(shot(&r, Motion::ThreadWingR).unwrap());
        assert_eq!(a.0, b.0);
        assert!((a.0 - 190.).abs() < 1.);
        assert!(a.1 < 135. && b.1 > 165.);
        tick(&mut r, 8);
        let a = shot(&r, Motion::ThreadWingL).unwrap();
        let b = shot(&r, Motion::ThreadWingR).unwrap();
        assert!(a.x > 210. && b.x > 210. && a.vy == 0. && b.vy == 0. && a.y != b.y);
    }
    #[test]
    fn anchor_waits_at_first_actual_wall_until_physical_retreat_under_los() {
        let mut r = room(6, (339., 73.));
        r.layout.cover.push(Rect {
            x: 219,
            y: 144,
            w: 8,
            h: 14,
        });
        fire(&mut r);
        tick(&mut r, 9);
        let a = pos(shot(&r, Motion::ThreadHeld).unwrap());
        assert!(a.0 < 219. && a.0 > 210.);
        tick(&mut r, 8);
        assert_eq!(
            pos(shot(&r, Motion::ThreadHeld).unwrap()),
            a,
            "stationary input cannot release"
        );
        walk(&mut r, 12, -1, 0);
        assert!(shot(&r, Motion::ThreadHeld).is_none());
        assert!(shot(&r, Motion::ThreadRetracted).is_some_and(|p| p.x < a.0 && p.vx < 0.));
        assert_eq!(r.layout.cover.len(), 1);
    }
    #[test]
    fn travelling_comb_hits_off_axis_only_if_its_rendered_tooth_has_clear_geometry() {
        let mut clear = room(7, (229., 160.));
        fire(&mut clear);
        tick(&mut clear, 12);
        assert!(
            clear.enemies[0].hp < 90,
            "normal narrow head misses this fixed side target"
        );
        let mut r = room(7, (229., 160.));
        r.layout.cover.push(Rect {
            x: 221,
            y: 153,
            w: 20,
            h: 3,
        });
        fire(&mut r);
        tick(&mut r, 12);
        assert_eq!(r.enemies[0].hp, 90, "comb tooth must stop at cover");
    }
}
