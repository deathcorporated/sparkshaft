// SPDX-License-Identifier: GPL-3.0-only
//! Physical sequencing at an arena fixture. Every device mutates at most one
//! existing projectile, enemy or warning, never loot, spawn lists or healing.
use super::*;
type Pt = (f32, f32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Id {
    Signal,
    Clamp,
    Aperture,
    Arc,
}
impl Id {
    pub const ALL: [Self; 4] = [Self::Signal, Self::Clamp, Self::Aperture, Self::Arc];
    pub const fn bit(self) -> u8 {
        1 << (self as u8)
    }
    pub fn from_code(n: u8) -> Option<Self> {
        Self::ALL.get(n as usize).copied()
    }
    pub fn spec(self) -> &'static Spec {
        &SPECS[self as usize]
    }
}
#[derive(Clone, Copy)]
pub struct Spec {
    pub name: &'static str,
    pub desc: &'static str,
    pub price: u16,
    pub depth: usize,
    pub proof: u8,
}
pub const SPECS: [Spec; 4] = [
    Spec {
        name: "СЕМАФОР",
        desc: "ШАГНИ НА ДВА КОНТАКТА: ТОРМОЗ СНАРЯДА",
        price: 19,
        depth: 18,
        proof: 38,
    },
    Spec {
        name: "ПОВОРОТНАЯ СКОБА",
        desc: "УДАР КЛИНКОМ У СКОБЫ СДВИНЕТ ВРАГА ВБОК",
        price: 22,
        depth: 24,
        proof: 39,
    },
    Spec {
        name: "ПРОПУСКНОЙ КАРМАН",
        desc: "ПУЛЯ В АПЕРТУРУ ПРОЙДЁТ ОДНУ ТОНКУЮ СТЕНУ",
        price: 25,
        depth: 30,
        proof: 40,
    },
    Spec {
        name: "УЛОВИТЕЛЬ ШАГОВ",
        desc: "ДВА КОНТАКТА У ПАДЕНИЯ КАМНЕЙ (IV+)",
        price: 29,
        depth: 36,
        proof: 41,
    },
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    Signal {
        at: Pt,
        axis: Pt,
        pads: [Pt; 2],
        touched: u8,
        lease: u8,
    },
    Clamp {
        at: Pt,
        lease: u8,
    },
    Gate {
        at: Pt,
        axis: Pt,
        wall: Rect,
        lease: u8,
    },
    Arc {
        at: Pt,
        pads: [Pt; 2],
        target: Pt,
        kind: u8,
        touched: u8,
        lease: u8,
    },
}
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct ShotState {
    slow: Option<u8>,
    pub(super) primary: bool,
    // Only one exact cover rectangle is suppressed. No global ghost flag.
    bore: Option<(Rect, u8, Pt, bool)>,
}
impl ShotState {
    fn step(&mut self, at: Pt, v: &mut Pt) {
        if let Some(left) = self.slow {
            if left <= 1 {
                *v = (v.0 / 0.35, v.1 / 0.35);
                self.slow = None;
            } else {
                self.slow = Some(left - 1);
            }
        }
        if let Some((wall, left, axis, entered)) = self.bore {
            let forward = v.0 * axis.0 + v.1 * axis.1 > 0.;
            if left <= 1 || !forward || (entered && !in_wall(wall, at)) {
                self.bore = None;
            } else {
                let steps = v.0.hypot(v.1).ceil().clamp(1., 32.) as u32;
                let crossing =
                    (0..=steps).any(|i| in_wall(wall, add(at, *v, i as f32 / steps as f32)));
                self.bore = Some((wall, left - 1, axis, entered || crossing));
            }
        }
    }
    pub(super) fn omit(self) -> Option<Rect> {
        self.bore.map(|(w, ..)| w)
    }
}
#[derive(Default)]
pub struct State {
    selected: Option<Id>,
    cue: Option<Cue>,
    cooldown: u8,
}
impl State {
    pub fn selected(&self) -> Option<Id> {
        self.selected
    }
    pub fn cue(&self) -> Option<Cue> {
        self.cue
    }
    pub fn cooldown(&self) -> u8 {
        self.cooldown
    }
}
fn add(a: Pt, b: Pt, d: f32) -> Pt {
    (a.0 + b.0 * d, a.1 + b.1 * d)
}
fn sep(a: Pt, b: Pt) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}
fn cross_segment(at: Pt, axis: Pt, a: Pt, b: Pt, span: f32, forward: bool) -> bool {
    let side = |p: Pt| (p.0 - at.0) * axis.0 + (p.1 - at.1) * axis.1;
    let u = side(a);
    let v = side(b);
    if if forward {
        !(u < 0. && v >= 0.)
    } else {
        !(u > 0. && v <= 0.)
    } {
        return false;
    }
    let t = u / (u - v);
    let q = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
    ((q.0 - at.0) * axis.1 - (q.1 - at.1) * axis.0).abs() <= span
}
fn in_wall(w: Rect, p: Pt) -> bool {
    inside_cover(&[w], p.0, p.1, 0.)
}
fn bore_at(cover: &[Rect], at: Pt, axis: Pt) -> Option<Rect> {
    let (_, wall) = (2..=19).find_map(|d| {
        let q = add(at, axis, d as f32);
        cover
            .iter()
            .copied()
            .find(|b| in_wall(*b, q))
            .map(|b| (d, b))
    })?;
    // A wall may be wide in one axis and thin in the actual travel direction.
    let steps: Vec<_> = (1..=42).map(|d| add(at, axis, d as f32)).collect();
    let span = steps.iter().filter(|&&p| in_wall(wall, p)).count();
    let last = steps.iter().rposition(|&p| in_wall(wall, p))?;
    let exit = *steps.get(last + 1)?;
    if !(2..=16).contains(&span) || blocked(cover, exit.0, exit.1, 0.) {
        return None;
    }
    if steps
        .iter()
        .take(last + 1)
        .any(|&p| cover.iter().any(|&r| r != wall && in_wall(r, p)))
    {
        return None;
    }
    Some(wall)
}

impl Run {
    pub fn equip_workshop_e(&mut self, id: Option<Id>) {
        if self.workshop_e.selected != id {
            self.workshop_e = State {
                selected: id,
                ..State::default()
            };
        }
    }
    pub(super) fn workshop_e_enter(&mut self) {
        self.workshop_e.cue = None;
        self.workshop_e.cooldown = 0;
    }
    pub(super) fn workshop_e_step(&mut self, i: Input) {
        let e = &mut self.workshop_e;
        if e.selected.is_none() {
            return;
        }
        e.cooldown = e.cooldown.saturating_sub(1);
        e.cue = e.cue.and_then(|c| match c {
            Cue::Signal {
                at,
                axis,
                pads,
                touched,
                lease,
            } if lease > 1 => Some(Cue::Signal {
                at,
                axis,
                pads,
                touched,
                lease: lease - 1,
            }),
            Cue::Clamp { at, lease } if lease > 1 => Some(Cue::Clamp {
                at,
                lease: lease - 1,
            }),
            Cue::Gate {
                at,
                axis,
                wall,
                lease,
            } if lease > 1 => Some(Cue::Gate {
                at,
                axis,
                wall,
                lease: lease - 1,
            }),
            Cue::Arc {
                at,
                pads,
                target,
                kind,
                touched,
                lease,
            } if lease > 1 => Some(Cue::Arc {
                at,
                pads,
                target,
                kind,
                touched,
                lease: lease - 1,
            }),
            _ => None,
        });
        if !i.forge || e.cue.is_some() || e.cooldown != 0 || self.dodge > 0 {
            return;
        }
        let here = (self.px, self.py);
        let axis = self.aim_manual;
        if axis == (0., 0.) {
            return;
        }
        let cross = (-axis.1, axis.0);
        let at = add(here, axis, 19.);
        let clear = |p: Pt, r: f32| !blocked(&self.layout.cover, p.0, p.1, r);
        if !clear(at, 3.) || !line_clear(&self.layout.cover, here, at) {
            return;
        }
        e.cue = match e.selected {
            Some(Id::Signal) => {
                let pads = [add(at, cross, -12.), add(at, cross, 12.)];
                pads.into_iter()
                    .all(|p| clear(p, PLAYER_R))
                    .then_some(Cue::Signal {
                        at,
                        axis,
                        pads,
                        touched: 0,
                        lease: 145,
                    })
            }
            Some(Id::Clamp) => Some(Cue::Clamp { at, lease: 128 }),
            Some(Id::Aperture) => bore_at(&self.layout.cover, at, axis).map(|wall| Cue::Gate {
                at,
                axis,
                wall,
                lease: 145,
            }),
            Some(Id::Arc) => {
                use arena_difficulty::{RUBBLE, STEAM};
                self.hazards
                    .iter()
                    .filter(|h| matches!(h.kind, RUBBLE | STEAM) && h.warn > 9 && h.active > 0)
                    .filter(|h| sep(at, (h.x, h.y)) <= 24.)
                    .filter_map(|h| {
                        let at = (h.x, h.y);
                        let pads = [
                            add(at, rotate(axis, -1.05), 21.),
                            add(at, rotate(axis, 1.05), 21.),
                        ];
                        let target = add(at, axis, 33.);
                        (pads.into_iter().all(|p| clear(p, PLAYER_R))
                            && clear(target, h.radius + 1.)
                            && line_clear(&self.layout.cover, at, target))
                        .then_some((
                            h.warn,
                            Cue::Arc {
                                at,
                                pads,
                                target,
                                kind: h.kind,
                                touched: 0,
                                lease: h.warn.min(90) as u8,
                            },
                        ))
                    })
                    .max_by_key(|(warn, _)| *warn)
                    .map(|(_, c)| c)
            }
            None => None,
        };
    }
    pub(super) fn workshop_e_walk(&mut self, before: Pt) {
        let here = (self.px, self.py);
        if !(0.15..=3.8).contains(&sep(before, here)) || self.dodge > 0 {
            return;
        }
        let e = &mut self.workshop_e;
        match e.cue {
            Some(Cue::Signal {
                at,
                axis,
                pads,
                mut touched,
                lease,
            }) => {
                for (n, p) in pads.into_iter().enumerate() {
                    if sep(here, p) < 6. {
                        touched |= 1 << n;
                    }
                }
                e.cue = Some(Cue::Signal {
                    at,
                    axis,
                    pads,
                    touched,
                    lease,
                });
            }
            Some(Cue::Arc {
                at,
                pads,
                target,
                kind,
                mut touched,
                lease,
            }) => {
                if touched == 0 && sep(here, pads[0]) < 6. {
                    touched = 1;
                } else if touched == 1 && sep(here, pads[1]) < 6. {
                    if let Some(h) = self
                        .hazards
                        .iter_mut()
                        .find(|h| h.kind == kind && h.warn > 0 && sep((h.x, h.y), at) < 0.2)
                        && !blocked(&self.layout.cover, target.0, target.1, h.radius + 1.)
                        && line_clear(&self.layout.cover, at, target)
                    {
                        (h.x, h.y) = target;
                        e.cooldown = 110;
                        e.cue = None;
                        return;
                    }
                }
                e.cue = Some(Cue::Arc {
                    at,
                    pads,
                    target,
                    kind,
                    touched,
                    lease,
                });
            }
            _ => {}
        }
    }
    pub(super) fn workshop_e_melee(&mut self, n: usize) {
        let Some(Cue::Clamp { at, .. }) = self.workshop_e.cue else {
            return;
        };
        let Some(enemy) = self
            .enemies
            .get_mut(n)
            .filter(|e| e.hp > 0 && !guardian(e.kind))
        else {
            return;
        };
        let start = (enemy.x, enemy.y);
        let player = (self.px, self.py);
        let v = unit(start.0 - at.0, start.1 - at.1);
        if sep(at, start) > 27. || v == (0., 0.) || !line_clear(&self.layout.cover, at, start) {
            return;
        }
        let t = if (player.0 - at.0) * v.1 - (player.1 - at.1) * v.0 >= 0. {
            (-v.1, v.0)
        } else {
            (v.1, -v.0)
        };
        let radius = enemy.radius();
        for _ in 0..4 {
            move_body(
                &self.layout.cover,
                &mut enemy.x,
                &mut enemy.y,
                t.0 * 2.5,
                t.1 * 2.5,
                radius,
            );
        }
        if sep(start, (enemy.x, enemy.y)) > 2. {
            self.workshop_e.cue = None;
            self.workshop_e.cooldown = 105;
        }
    }
    pub(super) fn workshop_e_projectile(&mut self, p: &mut Shot) {
        let mut v = (p.vx, p.vy);
        p.master_e.step((p.x, p.y), &mut v);
        (p.vx, p.vy) = v;
        let a = (p.x, p.y);
        let b = add(a, v, 1.);
        let e = &mut self.workshop_e;
        match e.cue {
            Some(Cue::Signal {
                at,
                axis,
                touched: 3,
                ..
            }) if p.hostile
                && p.master_e.slow.is_none()
                && cross_segment(at, axis, a, b, 12., false)
                && line_clear(&self.layout.cover, a, at) =>
            {
                p.master_e.slow = Some(19);
                (p.vx, p.vy) = (v.0 * 0.35, v.1 * 0.35);
                e.cue = None;
                e.cooldown = 120;
            }
            Some(Cue::Gate { at, axis, wall, .. })
                if !p.hostile
                    && !p.ghost
                    && p.master_e.primary
                    && p.master_e.bore.is_none()
                    && p.motion == Motion::Normal
                    && cross_segment(at, axis, a, b, 4., true) =>
            {
                let u = unit(v.0, v.1);
                let speed = v.0.hypot(v.1);
                if speed >= 2.8
                    && (u.0 * axis.0 + u.1 * axis.1) > 0.975
                    && bore_at(&self.layout.cover, at, u) == Some(wall)
                {
                    p.master_e.bore = Some((wall, 17, u, false));
                    e.cue = None;
                    e.cooldown = 125;
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn foe(x: f32, y: f32) -> Enemy {
        Enemy {
            x,
            y,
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
    fn ready(id: Id) -> Run {
        let mut r = Run::new();
        r.resume_seeded(1, 0, 1, 64);
        r.layout.cover.clear();
        r.props.clear();
        r.hazards.clear();
        (r.px, r.py) = (180., 125.);
        r.enemies = vec![foe(335., 185.)];
        r.equip_workshop_e(Some(id));
        r
    }
    fn to(r: &mut Run, target: Pt) {
        for _ in 0..65 {
            let (x, y) = (target.0 - r.px, target.1 - r.py);
            if x.hypot(y) < 4. {
                return;
            }
            let a =
                (y.atan2(x) / std::f32::consts::FRAC_PI_4).round() * std::f32::consts::FRAC_PI_4;
            r.step(Input {
                dx: a.cos().round() as i8,
                dy: a.sin().round() as i8,
                ..Input::default()
            });
        }
        panic!("target not reachable");
    }
    #[test]
    fn two_walked_contacts_slow_exactly_one_real_hostile_and_restore_speed() {
        let mut r = ready(Id::Signal);
        r.step(Input {
            forge: true,
            ax: 1,
            ..Input::default()
        });
        let Some(Cue::Signal { pads, at, .. }) = r.workshop_e.cue() else {
            panic!("signal missing")
        };
        to(&mut r, pads[0]);
        to(&mut r, pads[1]);
        to(&mut r, (180., 160.));
        assert!(matches!(
            r.workshop_e.cue(),
            Some(Cue::Signal { touched: 3, .. })
        ));
        for y in [at.1, at.1 + 3.] {
            r.friendly(at.0 + 3., y, (-1., 0.), Stats::default(), false, false, 0);
            r.shots.last_mut().unwrap().hostile = true;
        }
        let speed = r.shots[0].vx;
        r.step(Input::default());
        assert_eq!(r.shots.len(), 2);
        assert!((r.shots[0].vx - speed * 0.35).abs() < 0.01);
        assert_eq!(r.shots[1].vx, speed);
        assert!(r.workshop_e.cue().is_none());
        for _ in 0..20 {
            r.step(Input::default());
        }
        assert!((r.shots[0].vx - speed).abs() < 0.01 && r.shots[0].hostile);
    }
    #[test]
    fn melee_tangential_displacement_requires_a_confirmed_blade_hit() {
        let mut r = ready(Id::Clamp);
        r.enemies.push(foe(206., 125.));
        r.step(Input {
            forge: true,
            ax: 1,
            ..Input::default()
        });
        assert!(matches!(r.workshop_e.cue(), Some(Cue::Clamp { .. })));
        r.melee_loadout = Some(super::super::melee::MeleeId::Ram);
        r.melee_active = true;
        r.step(Input {
            fire: true,
            ax: 1,
            ..Input::default()
        });
        for _ in 0..28 {
            r.step(Input::default());
            if r.workshop_e.cue().is_none() {
                break;
            }
        }
        assert!(r.enemies[1].hp < 42);
        assert!((r.enemies[1].y - 125.).abs() > 7.);
        assert!(r.workshop_e.cue().is_none());
    }
    #[test]
    fn aperture_admits_one_real_primary_shot_through_one_plate_only() {
        let mut r = ready(Id::Aperture);
        r.layout.cover.extend([
            Rect {
                x: 213,
                y: 111,
                w: 8,
                h: 28,
            },
            Rect {
                x: 248,
                y: 111,
                w: 8,
                h: 28,
            },
        ]);
        r.enemies.push(foe(271., 125.));
        r.step(Input {
            forge: true,
            ax: 1,
            ..Input::default()
        });
        assert!(matches!(r.workshop_e.cue(), Some(Cue::Gate { .. })));
        r.step(Input {
            ax: 1,
            fire: true,
            ..Input::default()
        });
        let mut crossed = false;
        for _ in 0..22 {
            r.step(Input::default());
            crossed |= r.shots.iter().any(|p| !p.hostile && p.x > 224.);
        }
        assert!(crossed);
        assert!(r.workshop_e.cue().is_none());
        assert_eq!(r.enemies[1].hp, 42);
        assert!(r.shots.is_empty());
        r.step(Input {
            ax: 1,
            fire: true,
            ..Input::default()
        });
        for _ in 0..9 {
            r.step(Input::default());
        }
        assert!(
            !r.shots.iter().any(|p| p.x > 221.),
            "gate armed only one bullet"
        );
    }
    #[test]
    fn physical_arc_moves_one_armed_warning_without_resetting_its_clock() {
        let mut r = ready(Id::Arc);
        r.difficulty = 4;
        r.hazards.push(arena_difficulty::Hazard {
            kind: arena_difficulty::RUBBLE,
            x: 206.,
            y: 125.,
            radius: 15.,
            warn: 90,
            active: 8,
        });
        r.step(Input {
            forge: true,
            ax: 1,
            ..Input::default()
        });
        let Some(Cue::Arc { pads, target, .. }) = r.workshop_e.cue() else {
            panic!("missing arc")
        };
        to(&mut r, pads[0]);
        let warning = r.hazards[0].warn;
        to(&mut r, pads[1]);
        assert_eq!(r.hazards.len(), 1);
        let h = r.hazards[0];
        assert_eq!((h.x, h.y), target);
        assert!(h.warn > 0 && h.warn < warning);
        assert_eq!(h.active, 8);
        assert!(r.workshop_e.cue().is_none());
    }
}
