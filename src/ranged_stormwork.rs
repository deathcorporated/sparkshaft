// SPDX-License-Identifier: GPL-3.0-only
//! Stormwork guns react to visible ordinary arena affordances. Their only
//! mutable object is the original live projectile; no extra ammo, no loot,
//! no changing hazards, and no echo-triggered double casts.
use super::*;
use arena_difficulty::{ELECTRIC, PULL, RUBBLE, STEAM};
type Pt = (f32, f32);
pub const COUNT: usize = 8;
pub const FIRST: usize = {
    let mut i = 0;
    while i < GUNS.len() {
        if matches!(GUNS[i].pattern[0].motion, Motion::StormLamp) {
            break;
        }
        i += 1;
    }
    i
};
pub fn index(id: usize) -> Option<usize> {
    id.checked_sub(FIRST).filter(|i| *i < COUNT)
}
pub(super) fn controlled(m: Motion) -> bool {
    matches!(
        m,
        Motion::StormLamp
            | Motion::StormDrip
            | Motion::StormRail
            | Motion::StormSteam
            | Motion::StormOrbit
            | Motion::StormSpan
            | Motion::StormWait
            | Motion::StormGate
    )
}
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct RayState {
    reacted: bool,
    left: u8,
    base: Pt,
    anchor: Pt,
    sign: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Trace {
    pub kind: Motion,
    pub at: Pt,
    pub end: Pt,
    pub left: u8,
}
#[derive(Default)]
pub(super) struct Kit {
    traces: [Option<Trace>; 4],
}
impl Kit {
    fn add(&mut self, v: Trace) {
        if let Some(slot) = self.traces.iter_mut().find(|slot| slot.is_none()) {
            *slot = Some(v);
        } else if let Some(slot) = self
            .traces
            .iter_mut()
            .min_by_key(|s| s.map_or(0, |t| t.left))
        {
            *slot = Some(v);
        }
    }
}
fn add(a: Pt, b: Pt, t: f32) -> Pt {
    (a.0 + b.0 * t, a.1 + b.1 * t)
}
fn sub(a: Pt, b: Pt) -> Pt {
    (a.0 - b.0, a.1 - b.1)
}
fn dot(a: Pt, b: Pt) -> f32 {
    a.0 * b.0 + a.1 * b.1
}
fn hypot(a: Pt) -> f32 {
    a.0.hypot(a.1)
}
fn turn(a: Pt) -> Pt {
    (-a.1, a.0)
}
fn q(p: &Shot) -> Pt {
    (p.x, p.y)
}
fn vel(p: &Shot) -> Pt {
    (p.vx, p.vy)
}
fn segment_near(a: Pt, b: Pt, o: Pt, r: f32) -> bool {
    let direction = sub(b, a);
    let t = (dot(sub(o, a), direction) / dot(direction, direction).max(0.0001)).clamp(0., 1.);
    hypot(sub(add(a, direction, t), o)) < r
}
fn incoming(a: Pt, b: Pt, o: Pt, r: f32) -> bool {
    hypot(sub(a, o)) >= r && segment_near(a, b, o, r)
}
fn choose_side(a: Pt, b: Pt) -> f32 {
    if a.0 * b.1 - a.1 * b.0 >= 0. { 1. } else { -1. }
}
fn velocity(p: &mut Shot, d: Pt) {
    (p.vx, p.vy) = d;
    p.heading = unit(d.0, d.1);
}
fn opening(cover: &[Rect], at: Pt, d: Pt) -> Option<Pt> {
    let u = unit(d.0, d.1);
    let t = turn(u);
    let side = |dir: f32| {
        (5..=21).find_map(|i| {
            let xy = add(at, t, dir * i as f32);
            cover
                .iter()
                .position(|b| inside_cover(&[*b], xy.0, xy.1, 0.))
                .map(|n| (n, i))
        })
    };
    let ((left, l), (right, r)) = side(-1.).zip(side(1.))?;
    if left == right || l + r > 30 {
        return None;
    }
    let axis = if u.0.abs() >= u.1.abs() {
        (u.0.signum(), 0.)
    } else {
        (0., u.1.signum())
    };
    (!blocked(cover, at.0, at.1, 2.)
        && line_clear(cover, at, add(at, axis, 20.))
        && dot(axis, u) < 0.998)
        .then_some(axis)
}
impl Run {
    pub fn storm_traces(&self) -> impl Iterator<Item = Trace> + use<> {
        self.ranged_storm.traces.into_iter().flatten()
    }
    pub(super) fn storm_enter(&mut self) {
        self.ranged_storm = Kit::default();
    }
    pub(super) fn storm_tick(&mut self) {
        for slot in &mut self.ranged_storm.traces {
            *slot = slot.and_then(|t| {
                (t.left > 1).then_some(Trace {
                    left: t.left - 1,
                    ..t
                })
            });
        }
    }
    fn storm_note(&mut self, kind: Motion, at: Pt, end: Pt) {
        self.ranged_storm.add(Trace {
            kind,
            at,
            end,
            left: 24,
        });
    }
    /// True while a real shot is waiting outside an unspent warning. The
    /// existing projectile stays in the owning Vec and lifetime continues.
    pub(super) fn storm_path(&mut self, p: &mut Shot) -> bool {
        if p.hostile || p.subshot || !controlled(p.motion) {
            return false;
        }
        let at = q(p);
        let d = vel(p);
        let next = add(at, d, 1.);
        if p.storm.reacted {
            if p.storm.left == 0 {
                return false;
            }
            match p.motion {
                Motion::StormWait => {
                    let key = p.storm.anchor;
                    if p.storm.left > 1
                        && self.hazards.iter().any(|h| {
                            h.kind == RUBBLE && h.active > 0 && hypot(sub((h.x, h.y), key)) < 0.2
                        })
                    {
                        p.storm.left -= 1;
                        return true;
                    }
                    velocity(p, p.storm.base);
                    p.storm.left = 0;
                }
                Motion::StormRail => {
                    p.storm.left -= 1;
                    if p.storm.left == 0 {
                        velocity(p, p.storm.base);
                    }
                }
                Motion::StormDrip => {
                    p.storm.left -= 1;
                    let base = p.storm.base;
                    let wave = (p.storm.left as f32 * 0.95).sin() * 0.44;
                    velocity(p, add(base, turn(base), wave));
                    if p.storm.left == 0 {
                        velocity(p, base);
                    }
                }
                Motion::StormOrbit => {
                    p.storm.left -= 1;
                    let center = p.storm.anchor;
                    if !self.hazards.iter().any(|h| {
                        h.kind == PULL
                            && h.warn == 0
                            && h.active > 0
                            && hypot(sub((h.x, h.y), center)) < 0.2
                    }) {
                        p.storm.left = 0;
                        return false;
                    }
                    let radial = unit(at.0 - center.0, at.1 - center.1);
                    if radial != (0., 0.) {
                        let tangent = turn(radial);
                        let v = unit(
                            tangent.0 * p.storm.sign - radial.0 * 0.20,
                            tangent.1 * p.storm.sign - radial.1 * 0.20,
                        );
                        velocity(p, (v.0 * hypot(p.storm.base), v.1 * hypot(p.storm.base)));
                    }
                }
                Motion::StormGate => {
                    p.storm.left -= 1;
                    velocity(p, rotate(d, p.storm.sign * std::f32::consts::PI / 12.));
                }
                _ => {
                    p.storm.left = 0;
                }
            }
            return false;
        }
        if hypot(d) < 1. || !line_clear(&self.layout.cover, at, next) {
            return false;
        }
        let applied = match p.motion {
            Motion::StormLamp => self
                .ranged_fields()
                .filter(|f| f.kind == ranged_wave_b::FieldKind::Lantern && f.ttl > 0)
                .find(|f| incoming(at, next, f.at, 13.) && line_clear(&self.layout.cover, at, f.at))
                .map(|f| {
                    let n = unit(at.0 - f.at.0, at.1 - f.at.1);
                    (
                        if dot(d, n) < 0. {
                            add(d, n, -2. * dot(d, n))
                        } else {
                            d
                        },
                        f.at,
                        0,
                        0.,
                    )
                }),
            Motion::StormDrip => self
                .props
                .iter()
                .filter(|f| f.kind == arena_props::VENT && f.spent)
                .find(|f| {
                    incoming(at, next, (f.x, f.y), 18.)
                        && line_clear(&self.layout.cover, at, (f.x, f.y))
                })
                .map(|f| (add(d, turn(d), 0.40), (f.x, f.y), 11, 0.)),
            Motion::StormRail => self
                .hazards
                .iter()
                .find(|h| {
                    h.kind == ELECTRIC
                        && h.warn == 0
                        && h.active > 0
                        && (at.0 - h.x).abs() > h.radius
                        && (next.0 - h.x).abs() <= h.radius
                })
                .map(|h| {
                    (
                        (
                            0.,
                            hypot(d)
                                * if d.1.abs() < 0.2 {
                                    if at.1 < 132. { 1. } else { -1. }
                                } else {
                                    d.1.signum()
                                },
                        ),
                        (h.x, at.1),
                        8,
                        0.,
                    )
                }),
            Motion::StormSteam => self
                .hazards
                .iter()
                .find(|h| {
                    h.kind == STEAM
                        && h.warn == 0
                        && h.active > 0
                        && incoming(at, next, (h.x, h.y), h.radius)
                })
                .map(|h| {
                    (
                        rotate(d, choose_side(d, sub((h.x, h.y), at)) * 0.83),
                        (h.x, h.y),
                        0,
                        0.,
                    )
                }),
            Motion::StormOrbit => self
                .hazards
                .iter()
                .find(|h| {
                    h.kind == PULL
                        && h.warn == 0
                        && h.active > 0
                        && incoming(at, next, (h.x, h.y), h.radius)
                })
                .map(|h| {
                    let ctr = (h.x, h.y);
                    let n = unit(at.0 - ctr.0, at.1 - ctr.1);
                    let sign = choose_side(n, d);
                    let t = turn(n);
                    ((t.0 * hypot(d) * sign, t.1 * hypot(d) * sign), ctr, 9, sign)
                }),
            Motion::StormSpan => opening(&self.layout.cover, at, d)
                .map(|u| ((u.0 * hypot(d), u.1 * hypot(d)), at, 0, 0.)),
            Motion::StormWait => self
                .hazards
                .iter()
                .find(|h| {
                    h.kind == RUBBLE
                        && (2..=19).contains(&h.warn)
                        && h.active > 0
                        && incoming(at, next, (h.x, h.y), h.radius + 4.)
                })
                .map(|h| {
                    (
                        (0., 0.),
                        (h.x, h.y),
                        h.warn.saturating_add(h.active).saturating_add(3).min(28) as u8,
                        0.,
                    )
                }),
            Motion::StormGate => {
                let (gx, gy) = crate::delve_layout::EXIT;
                let g = (gx as f32, gy as f32 + 15.);
                (self.mode == Mode::Fight
                    && !self.layout.rest
                    && (at.0 - g.0).abs() < 23.
                    && at.1 >= g.1
                    && next.1 < g.1
                    && d.1 < -2.)
                    .then(|| {
                        let sign = if at.0 < g.0 { -1. } else { 1. };
                        (rotate(d, sign * std::f32::consts::PI / 12.), g, 11, sign)
                    })
            }
            _ => None,
        };
        if let Some((v, anchor, left, sign)) = applied {
            let exit = add(at, v, 1.);
            if !blocked(&self.layout.cover, exit.0, exit.1, 0.)
                && line_clear(&self.layout.cover, at, exit)
            {
                p.storm = RayState {
                    reacted: true,
                    left,
                    base: d,
                    anchor,
                    sign,
                };
                velocity(p, v);
                self.storm_note(
                    p.motion,
                    at,
                    if p.motion == Motion::StormWait {
                        anchor
                    } else {
                        add(at, v, 3.)
                    },
                );
                return p.motion == Motion::StormWait;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn enemy() -> Enemy {
        Enemy {
            x: 335.,
            y: 185.,
            kind: 0,
            hp: 42,
            max_hp: 42,
            windup: 0,
            recovery: 999,
            attack_dir: (0., 0.),
            marked: 0,
            cooldown: 0,
            lunge: 0,
        }
    }
    fn prepare(n: usize) -> Run {
        let mut r = Run::new();
        r.resume_seeded(1, 0, 1, 133);
        r.layout.cover.clear();
        r.props.clear();
        r.hazards.clear();
        r.enemies = vec![enemy()];
        (r.px, r.py) = (180., 125.);
        let id = FIRST + n;
        let chassis = GUNS[id].chassis;
        r.weapon = chassis;
        r.gun_ids[chassis] = id as _;
        r
    }
    fn fire(r: &mut Run, aim: Pt) {
        r.step(Input {
            fire: true,
            pointer_aim: Some((aim.0 * 20., aim.1 * 20.)),
            ..Input::default()
        });
    }
    fn wait(r: &mut Run, n: usize) {
        for _ in 0..n {
            r.step(Input::default());
        }
    }
    fn hazard(
        kind: u8,
        x: f32,
        y: f32,
        radius: f32,
        warn: u16,
        active: u16,
    ) -> arena_difficulty::Hazard {
        arena_difficulty::Hazard {
            kind,
            x,
            y,
            radius,
            warn,
            active,
        }
    }
    fn vent(x: f32, y: f32) -> arena_props::Prop {
        arena_props::Prop {
            kind: arena_props::VENT,
            x,
            y,
            fuse: 0,
            spent: false,
        }
    }
    fn shot(r: &Run, m: Motion) -> &Shot {
        r.shots
            .iter()
            .find(|p| p.motion == m)
            .unwrap_or_else(|| panic!("missing {m:?} projectile"))
    }
    #[test]
    fn real_lantern_bends_one_primary_round_and_never_mints_another() {
        let mut r = prepare(0);
        let light = GUNS
            .iter()
            .position(|g| g.pattern[0].motion == Motion::Lantern)
            .unwrap();
        r.fusion.slots = [
            Some(crate::delve_forge::FusedGun::plain(
                crate::delve_forge::Weapon::Impulse,
            )),
            Some(crate::delve_forge::FusedGun::plain(
                crate::delve_forge::Weapon::Drill,
            )),
        ];
        r.weapon = 0;
        r.gun_ids[0] = light as _;
        fire(&mut r, (1., 0.));
        wait(&mut r, 32);
        assert!(
            r.ranged_fields()
                .any(|f| f.kind == ranged_wave_b::FieldKind::Lantern)
        );
        assert!(r.shots.is_empty());
        r.step(Input {
            weapon_shift: 1,
            ..Input::default()
        });
        fire(&mut r, (1., 0.));
        wait(&mut r, 9);
        let p = shot(&r, Motion::StormLamp);
        assert!(p.storm.reacted && p.vx < 0.);
        assert_eq!(r.shots.iter().filter(|p| !p.hostile).count(), 1);
    }
    #[test]
    fn real_vent_is_wet_only_after_shutdown_and_condensation_bends_one_bolt() {
        let mut r = prepare(1);
        r.props.push(vent(200., 125.));
        r.step(Input {
            forge: true,
            ..Input::default()
        });
        wait(&mut r, 31);
        assert!(!r.props[0].spent && r.props[0].fuse > 0);
        r.step(Input {
            forge: true,
            ..Input::default()
        });
        assert!(r.props[0].spent);
        fire(&mut r, (1., 0.));
        let p = shot(&r, Motion::StormDrip);
        assert!(p.storm.reacted && p.vy.abs() > 1.);
        wait(&mut r, 13);
        let p = shot(&r, Motion::StormDrip);
        assert_eq!(p.vy, 0.);
        assert_eq!(r.shots.iter().filter(|p| !p.hostile).count(), 1);
    }
    #[test]
    fn authentic_live_electric_edge_slides_vertically_then_releases_direction() {
        let mut r = prepare(2);
        r.difficulty = 8;
        r.hazards.push(hazard(ELECTRIC, 205., 130., 11., 0, 42));
        fire(&mut r, (1., 0.));
        wait(&mut r, 3);
        let p = shot(&r, Motion::StormRail);
        assert!(p.storm.reacted && p.vx == 0. && p.vy > 1.);
        wait(&mut r, 8);
        let p = shot(&r, Motion::StormRail);
        assert!(p.vx > 1. && p.vy == 0.);
        assert_eq!(r.hazards[0].active, 30);
    }
    #[test]
    fn live_steam_redirects_at_edge_without_eating_its_duration() {
        let mut r = prepare(3);
        r.difficulty = 7;
        r.hazards.push(hazard(STEAM, 206., 132., 17., 0, 42));
        fire(&mut r, (1., 0.));
        wait(&mut r, 5);
        let p = shot(&r, Motion::StormSteam);
        assert!(p.storm.reacted && p.vy.abs() > 1.9);
        assert_eq!(r.hazards[0].active, 36);
    }
    #[test]
    fn real_pull_zone_sends_one_paid_bolt_on_an_orbit() {
        let mut r = prepare(4);
        r.difficulty = 9;
        r.hazards.push(hazard(PULL, 219., 130., 23., 0, 44));
        fire(&mut r, (1., 0.));
        wait(&mut r, 4);
        let p = shot(&r, Motion::StormOrbit);
        assert!(p.storm.reacted && p.storm.left > 0 && p.vy.abs() > 2.);
        let v = vel(p);
        wait(&mut r, 3);
        assert_ne!(vel(shot(&r, Motion::StormOrbit)), v);
        assert_eq!(r.hazards[0].active, 36);
    }
    #[test]
    fn actual_two_faces_align_light_round_without_phasing() {
        let mut r = prepare(5);
        r.layout.cover.extend([
            Rect {
                x: 201,
                y: 93,
                w: 35,
                h: 23,
            },
            Rect {
                x: 201,
                y: 137,
                w: 35,
                h: 23,
            },
        ]);
        fire(&mut r, (1., 0.17));
        wait(&mut r, 5);
        let p = shot(&r, Motion::StormSpan);
        assert!(p.storm.reacted && p.vy.abs() < 0.001);
        assert!(!p.ghost);
    }
    #[test]
    fn rubble_holds_one_original_shot_then_returns_it_once() {
        let mut r = prepare(6);
        r.difficulty = 4;
        r.hazards.push(hazard(RUBBLE, 205., 125., 13., 12, 8));
        fire(&mut r, (1., 0.));
        wait(&mut r, 4);
        let p = shot(&r, Motion::StormWait);
        assert!(p.storm.reacted && p.vx == 0.);
        let at = q(p);
        wait(&mut r, 4);
        assert_eq!(q(shot(&r, Motion::StormWait)), at);
        wait(&mut r, 20);
        let p = shot(&r, Motion::StormWait);
        assert!(p.x > at.0 && p.vx > 0.);
        assert_eq!(r.shots.iter().filter(|p| !p.hostile).count(), 1);
    }
    #[test]
    fn closed_exit_lintel_guides_one_real_u_turn() {
        let mut r = prepare(7);
        (r.px, r.py) = (193., 99.);
        fire(&mut r, (0., -1.));
        wait(&mut r, 17);
        let p = shot(&r, Motion::StormGate);
        assert!(p.storm.reacted && p.vy > 2.);
        assert!(!p.ghost);
    }
}
