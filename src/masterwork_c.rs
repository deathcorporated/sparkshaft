// SPDX-License-Identifier: GPL-3.0-only
//! Physical workshop implements. All are player-operated and none deals
//! direct damage or fakes a hit, receipt or kill.
use super::*;

type Point = (f32, f32);
pub const PROOF_BASE: u8 = 10;

#[repr(u8)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Id {
    Cable,
    Differential,
    Lens,
    Rail,
}

#[derive(Clone, Copy)]
pub struct Recipe {
    pub title: &'static str,
    pub hint: &'static str,
    pub price: u16,
    pub proof: u8,
    pub depth: usize,
}

impl Id {
    pub const ALL: [Self; 4] = [Self::Cable, Self::Differential, Self::Lens, Self::Rail];
    pub fn from_code(value: u8) -> Option<Self> {
        Self::ALL.get(value as usize).copied()
    }
    pub const fn bit(self) -> u8 {
        1 << self as u8
    }
    pub const fn spec(self) -> Recipe {
        match self {
            Self::Cable => Recipe {
                title: "ПУЛЬТ ПЕРЕБРОСА",
                hint: "ДВА КОНЦА: ОТРАЗИТЬ ОДИН СНАРЯД",
                price: 13,
                proof: 10,
                depth: 12,
            },
            Self::Differential => Recipe {
                title: "ШАРНИР РЫВКА",
                hint: "В РЫВКЕ: ДЕЙСТВИЕ И НОВЫЙ УГОЛ",
                price: 17,
                proof: 11,
                depth: 18,
            },
            Self::Lens => Recipe {
                title: "СИГНАЛЬНАЯ ЛИНЗА",
                hint: "ЛИНЗА ПОВОРАЧИВАЕТ СВОЙ СНАРЯД",
                price: 19,
                proof: 12,
                depth: 24,
            },
            Self::Rail => Recipe {
                title: "РЕЙКА НАВОДКИ",
                hint: "ШАГНИ ВДОЛЬ РЕЙКИ И ОТПУСТИ ХОД",
                price: 21,
                proof: 13,
                depth: 30,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trace {
    Anchor { a: Point },
    Cable { a: Point, b: Point },
    Lens { at: Point, direction: Point },
    Rail { a: Point, b: Point, glide: u8 },
    Pivot { at: Point, direction: Point },
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Field {
    pub selected: Option<Id>,
    pub trace: Option<Trace>,
    pub cooldown: u16,
    ttl: u16,
    pub activations: u16,
}

fn add((x, y): Point, (a, b): Point, f: f32) -> Point {
    (x + a * f, y + b * f)
}
fn sub((x, y): Point, (a, b): Point) -> Point {
    (x - a, y - b)
}
fn dot((x, y): Point, (a, b): Point) -> f32 {
    x * a + y * b
}
fn cross((x, y): Point, (a, b): Point) -> f32 {
    x * b - y * a
}
fn len((x, y): Point) -> f32 {
    x.hypot(y)
}

fn cross_tick(a: Point, b: Point, c: Point, d: Point) -> Option<f32> {
    let v = sub(b, a);
    let w = sub(d, c);
    let off = sub(c, a);
    let z = cross(v, w);
    if z.abs() < 0.0001 {
        return None;
    }
    let t = cross(off, w) / z;
    let u = cross(off, v) / z;
    ((0.002..=1.).contains(&t) && (0.015..=0.985).contains(&u)).then_some(t)
}

fn close_to(p: Point, a: Point, b: Point) -> (f32, f32) {
    let axis = sub(b, a);
    let denom = dot(axis, axis).max(0.001);
    let t = (dot(sub(p, a), axis) / denom).clamp(0., 1.);
    (len(sub(p, add(a, axis, t))), t)
}

impl Field {
    fn set(&mut self, trace: Trace, ttl: u16) {
        self.trace = Some(trace);
        self.ttl = ttl;
    }
    fn fire(&mut self, cooldown: u16) {
        self.activations = self.activations.saturating_add(1);
        self.cooldown = cooldown;
    }
    fn clear(&mut self) {
        self.trace = None;
        self.ttl = 0;
    }
}

impl Run {
    pub fn equip_workshop_c(&mut self, next: Option<Id>) {
        if self.workshop_c.selected != next {
            self.workshop_c = Field {
                selected: next,
                ..Field::default()
            };
        }
    }

    pub(super) fn workshop_c_enter(&mut self) {
        self.workshop_c = Field {
            selected: self.workshop_c.selected,
            ..Field::default()
        };
    }

    fn workshop_c_active(&self) -> bool {
        self.run_seed != 0
            && self.is_campaign()
            && self.mode == Mode::Fight
            && !self.mech.mounted()
            && self.workshop_c.selected.is_some()
    }

    fn rail_clear(&self, a: Point, b: Point, r: f32) -> bool {
        [a, b]
            .into_iter()
            .all(|(x, y)| (X.0 + r..=X.1 - r).contains(&x) && (Y.0 + r..=Y.1 - r).contains(&y))
            && (0..=16).all(|n| {
                let (x, y) = add(a, sub(b, a), n as f32 / 16.);
                !blocked(&self.layout.cover, x, y, r)
            })
    }

    /// Called once per fighting tick, after ordinary dash initiation and
    /// after manual/keyboard aim has resolved. No timeout or input outside
    /// a live eligible campaign fight can actuate the implement.
    pub(super) fn workshop_c_input(&mut self, input: Input, movement: Point, pointing: Point) {
        self.workshop_c.cooldown = self.workshop_c.cooldown.saturating_sub(1);
        self.workshop_c.ttl = self.workshop_c.ttl.saturating_sub(1);
        if self.workshop_c.ttl == 0 {
            self.workshop_c.clear();
        }
        if !self.workshop_c_active() || !input.forge || self.workshop_c.cooldown > 0 {
            return;
        }
        let Some(id) = self.workshop_c.selected else {
            return;
        };
        let here = (self.px, self.py);
        let aim = if pointing != (0., 0.) {
            pointing
        } else {
            self.aim_manual
        };
        match id {
            Id::Cable => {
                if let Some(Trace::Anchor { a }) = self.workshop_c.trace {
                    let distance = len(sub(here, a));
                    if (18. ..=124.).contains(&distance) && self.rail_clear(a, here, 1.) {
                        self.workshop_c.set(Trace::Cable { a, b: here }, 210);
                    }
                } else if self.workshop_c.trace.is_none() && self.rail_clear(here, here, 1.) {
                    self.workshop_c.set(Trace::Anchor { a: here }, 260);
                }
            }
            Id::Differential => {
                let twist = if movement != (0., 0.) {
                    movement
                } else {
                    pointing
                };
                if self.dodge >= 3
                    && !input.dodge
                    && twist != (0., 0.)
                    && dot(twist, self.dodge_dir).abs() < 0.8
                    && self.rail_clear(here, add(here, twist, 11.), PLAYER_R)
                {
                    self.dodge_dir = twist;
                    self.workshop_c.set(
                        Trace::Pivot {
                            at: here,
                            direction: twist,
                        },
                        22,
                    );
                    self.workshop_c.fire(135);
                }
            }
            Id::Lens => {
                let at = add(here, aim, 21.);
                if self.rail_clear(here, at, 2.) && self.workshop_c.trace.is_none() {
                    self.workshop_c.set(Trace::Lens { at, direction: aim }, 200);
                }
            }
            Id::Rail => {
                let end = add(here, aim, 43.);
                if self.dodge == 0
                    && self.workshop_c.trace.is_none()
                    && self.rail_clear(here, end, PLAYER_R)
                {
                    self.workshop_c.set(
                        Trace::Rail {
                            a: here,
                            b: end,
                            glide: 0,
                        },
                        195,
                    );
                }
            }
        }
    }

    pub(super) fn workshop_c_travel(
        &mut self,
        movement: Point,
        ordinary: Point,
        speed: f32,
    ) -> (Point, f32) {
        let Some(Trace::Rail { a, b, mut glide }) = self.workshop_c.trace else {
            return (ordinary, speed);
        };
        if !self.workshop_c_active() || self.dodge != 0 {
            return (ordinary, speed);
        }
        let here = (self.px, self.py);
        let axis = unit(b.0 - a.0, b.1 - a.1);
        let along = dot(sub(b, here), axis);
        let (miss, _) = close_to(here, a, b);
        if miss > 6. || along < 1. || movement != (0., 0.) && dot(movement, axis) < 0.55 {
            if glide > 0 {
                self.workshop_c.clear();
            }
            return (ordinary, speed);
        }
        if glide == 0 {
            if dot(movement, axis) < 0.86 {
                return (ordinary, speed);
            }
            self.workshop_c.fire(150);
            glide = 10;
        }
        let driven = (1.9 + f32::from(glide) * 0.13).min(along);
        if !self.rail_clear(here, add(here, axis, driven), PLAYER_R) {
            self.workshop_c.clear();
            return (ordinary, speed);
        }
        glide -= 1;
        if glide == 0 {
            self.workshop_c.clear();
        } else {
            self.workshop_c.trace = Some(Trace::Rail { a, b, glide });
        }
        (axis, driven)
    }

    pub(super) fn workshop_c_projectile(&mut self, p: &mut Shot) {
        if !self.workshop_c_active() || self.workshop_c.cooldown > 0 {
            return;
        }
        let here = (p.x, p.y);
        let velocity = (p.vx, p.vy);
        let ahead = add(here, velocity, 1.);
        let magnitude = len(velocity);
        if magnitude < 0.7 {
            return;
        }
        match self.workshop_c.trace {
            Some(Trace::Cable { a, b }) if p.hostile => {
                let Some(t) = cross_tick(here, ahead, a, b) else {
                    return;
                };
                let tangent = unit(b.0 - a.0, b.1 - a.1);
                let reversed = sub(
                    add((0., 0.), tangent, 2. * dot(velocity, tangent)),
                    velocity,
                );
                let point = add(here, velocity, t);
                if !self.rail_clear(point, add(point, reversed, 1.), 0.5) {
                    return;
                }
                let origin = add(point, reversed, -t);
                p.x = origin.0;
                p.y = origin.1;
                (p.vx, p.vy) = reversed;
                p.heading = unit(reversed.0, reversed.1);
                self.workshop_c.clear();
                self.workshop_c.fire(135);
            }
            Some(Trace::Lens { at, direction }) if !p.hostile && !p.subshot => {
                let (miss, t) = close_to(at, here, ahead);
                let point = add(here, velocity, t);
                if miss > 5.
                    || dot(unit(velocity.0, velocity.1), direction) > 0.88
                    || !self.rail_clear(point, add(point, direction, 11.), 0.5)
                {
                    return;
                }
                (p.vx, p.vy) = add((0., 0.), direction, magnitude);
                p.heading = direction;
                self.workshop_c.clear();
                self.workshop_c.fire(125);
            }
            _ => {}
        }
    }
}

pub fn fabricate(fusion: &mut Fusion) -> Result<crate::delve_forge::FusionOutcome, FusionError> {
    fusion.fabricate()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn game(id: Id) -> Run {
        let mut r = Run::new();
        r.resume_seeded(0, 0, 1, 71);
        r.layout.cover.clear();
        r.hazards.clear();
        r.props.clear();
        r.enemies.truncate(1);
        for e in &mut r.enemies {
            e.recovery = 999;
            (e.x, e.y) = (348., 75.);
        }
        r.auto_aim = false;
        r.equip_workshop_c(Some(id));
        r
    }
    #[test]
    fn cable_only_reflects_a_live_hostile_crossing() {
        let mut r = game(Id::Cable);
        let use_it = Input {
            forge: true,
            ..Input::default()
        };
        (r.px, r.py) = (129., 131.);
        r.step(use_it);
        (r.px, r.py) = (242., 131.);
        r.layout.cover.push(Rect {
            x: 168,
            y: 120,
            w: 12,
            h: 22,
        });
        r.step(use_it);
        assert!(matches!(r.workshop_c.trace, Some(Trace::Anchor { .. })));
        r.layout.cover.clear();
        r.step(use_it);
        assert!(matches!(r.workshop_c.trace, Some(Trace::Cable { .. })));
        r.friendly(201., 129., (0., 1.), r.build.stats(), false, false, 0);
        r.step(Input::default());
        assert_eq!(r.workshop_c.activations, 0);
        r.shots.clear();
        r.friendly(176., 129., (0., 1.), r.build.stats(), false, false, 0);
        r.shots.last_mut().unwrap().hostile = true;
        r.step(Input::default());
        let bolt = r.shots.iter().find(|p| p.hostile).unwrap();
        assert!(bolt.vy < 0. && bolt.y <= 131.);
        assert_eq!(bolt.damage, 1);
        assert_eq!(r.workshop_c.activations, 1);
    }
    #[test]
    fn hinge_changes_existing_dash_direction_without_time_or_armor() {
        let mut r = game(Id::Differential);
        (r.px, r.py) = (160., 119.);
        r.step(Input {
            dx: 1,
            dodge: true,
            ..Input::default()
        });
        let (x, y, ticks, armor) = (r.px, r.py, r.dodge, r.invuln);
        r.step(Input {
            forge: true,
            dy: 1,
            ..Input::default()
        });
        assert_eq!(r.dodge_dir, (0., 1.));
        assert_eq!(r.px, x);
        assert!(r.py > y + 3.);
        assert_eq!(r.dodge, ticks - 1);
        assert!(r.invuln <= armor);
        assert_eq!(r.workshop_c.activations, 1);
    }
    #[test]
    fn lens_turns_one_fired_shot_preserving_damage() {
        let mut r = game(Id::Lens);
        (r.px, r.py) = (132., 108.);
        r.step(Input {
            forge: true,
            ax: 1,
            ..Input::default()
        });
        let Some(Trace::Lens { at, .. }) = r.workshop_c.trace else {
            panic!("missing lens");
        };
        (r.px, r.py) = (at.0, at.1 + 32.);
        r.step(Input {
            fire: true,
            ay: -1,
            ..Input::default()
        });
        assert_eq!(r.attack_count, 1);
        for _ in 0..15 {
            if r.workshop_c.activations > 0 {
                break;
            }
            r.step(Input::default());
        }
        assert_eq!(r.workshop_c.activations, 1);
        assert_eq!(r.shots.len(), 1);
        assert!(r.shots[0].vx > 4. && r.shots[0].vy.abs() < 0.01);
        assert_eq!(r.shots[0].damage, 1);
    }
    #[test]
    fn rail_glides_after_release_and_yields_to_side_keys() {
        let mut r = game(Id::Rail);
        (r.px, r.py) = (149., 123.);
        r.step(Input {
            forge: true,
            ax: 1,
            ..Input::default()
        });
        r.step(Input {
            dx: 1,
            ..Input::default()
        });
        assert_eq!(r.workshop_c.activations, 1);
        let x = r.px;
        r.step(Input::default());
        assert!(r.px > x + 2.);
        assert_eq!(r.invuln, 0);
        let x = r.px;
        r.step(Input {
            dy: 1,
            ..Input::default()
        });
        assert_eq!(r.px, x);
        assert!(r.workshop_c.trace.is_none());
    }
}
