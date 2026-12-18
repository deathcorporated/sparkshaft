// SPDX-License-Identifier: GPL-3.0-only
//! Displacement, counterfire, and collision mechanisms using existing bodies.
use super::*;
use crate::delve_layout;
use std::collections::VecDeque;
type Pt = (f32, f32);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Id {
    Chute,
    Swap,
    Counter,
    Hinge,
}
impl Id {
    pub const ALL: [Self; 4] = [Self::Chute, Self::Swap, Self::Counter, Self::Hinge];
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
        name: "ПЕРЕВОДНОЙ ЛОТОК",
        desc: "ОБЕ ВОРОНКИ: ОДНА ПУЛЯ В ДРУГОЙ ПРОХОД",
        price: 17,
        depth: 18,
        proof: 46,
    },
    Spec {
        name: "РАЗМЕН",
        desc: "ДВА ТЕЛА НА ПЛОЩАДКАХ: ПОМЕНЯЙ МЕСТА",
        price: 21,
        depth: 24,
        proof: 47,
    },
    Spec {
        name: "ВСТРЕЧНЫЙ ЗАТВОР",
        desc: "ВСТРЕЧА ДВУХ СНАРЯДОВ ПОГАСИТ ОБА",
        price: 25,
        depth: 30,
        proof: 48,
    },
    Spec {
        name: "ШАРНИР ПЛИТЫ",
        desc: "ПОВЕРНИ СТЕНКУ, НЕ ПЕРЕКРЫВАЯ ПРОХОДЫ",
        price: 29,
        depth: 36,
        proof: 49,
    },
];
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    First { at: Pt, axis: Pt, lease: u8 },
    Chutes { a: Pt, b: Pt, axis: Pt, lease: u8 },
    Pads { a: Pt, b: Pt, lease: u8 },
    Counter { at: Pt, lease: u8 },
    Slab { at: Pt, lease: u8 },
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
fn dist(a: Pt, b: Pt) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}
fn add(p: Pt, v: Pt, t: f32) -> Pt {
    (p.0 + v.0 * t, p.1 + v.1 * t)
}
fn sub(a: Pt, b: Pt) -> Pt {
    (a.0 - b.0, a.1 - b.1)
}
fn dot(a: Pt, b: Pt) -> f32 {
    a.0 * b.0 + a.1 * b.1
}
fn body_line(cover: &[Rect], a: Pt, b: Pt, r: f32) -> bool {
    let v = sub(b, a);
    let n = dist(a, b).ceil().clamp(1., 128.) as u16;
    (0..=n).all(|i| {
        let q = add(a, v, i as f32 / n as f32);
        !blocked(cover, q.0, q.1, r)
    })
}
fn rotated(w: Rect) -> Rect {
    Rect {
        x: (2 * w.x + w.w - w.h) / 2,
        y: (2 * w.y + w.h - w.w) / 2,
        w: w.h,
        h: w.w,
    }
}
fn overlap(a: Rect, b: Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}
fn reachable(cover: &[Rect], start: Pt, goals: impl Iterator<Item = Pt>) -> bool {
    const W: usize = 110;
    const H: usize = 41;
    const O: Pt = (24., 65.);
    const STEP: f32 = 3.;
    let grid = |(x, y): (usize, usize)| (O.0 + x as f32 * STEP, O.1 + y as f32 * STEP);
    let near = |p: Pt| {
        let q = ((p.0 - O.0) / STEP, (p.1 - O.1) / STEP);
        (
            (q.0.round() as i32).clamp(0, W as i32 - 1) as usize,
            (q.1.round() as i32).clamp(0, H as i32 - 1) as usize,
        )
    };
    let mut seen = [false; W * H];
    let n = near(start);
    if !body_line(cover, start, grid(n), PLAYER_R) {
        return false;
    }
    let mut pending = VecDeque::from([n]);
    seen[n.1 * W + n.0] = true;
    while let Some((x, y)) = pending.pop_front() {
        let opts = [
            x.checked_sub(1).map(|q| (q, y)),
            (x + 1 < W).then_some((x + 1, y)),
            y.checked_sub(1).map(|q| (x, q)),
            (y + 1 < H).then_some((x, y + 1)),
        ];
        for n in opts.into_iter().flatten() {
            let k = n.1 * W + n.0;
            if !seen[k] && body_line(cover, grid((x, y)), grid(n), PLAYER_R) {
                seen[k] = true;
                pending.push_back(n);
            }
        }
    }
    goals.into_iter().all(|p| {
        let n = near(p);
        seen[n.1 * W + n.0] && body_line(cover, grid(n), p, PLAYER_R)
    })
}
impl Run {
    pub fn equip_workshop_g(&mut self, id: Option<Id>) {
        if self.workshop_g.selected != id {
            self.workshop_g = State {
                selected: id,
                ..State::default()
            };
        }
    }
    pub(super) fn workshop_g_enter(&mut self) {
        self.workshop_g.cue = None;
        self.workshop_g.cooldown = 0;
    }
    pub(super) fn workshop_g_step(&mut self, i: Input) {
        let g = &mut self.workshop_g;
        if g.selected.is_none() {
            return;
        }
        g.cooldown = g.cooldown.saturating_sub(1);
        g.cue = g.cue.and_then(|q| match q {
            Cue::First { at, axis, lease } if lease > 1 => Some(Cue::First {
                at,
                axis,
                lease: lease - 1,
            }),
            Cue::Chutes { a, b, axis, lease } if lease > 1 => Some(Cue::Chutes {
                a,
                b,
                axis,
                lease: lease - 1,
            }),
            Cue::Pads { a, b, lease } if lease > 1 => Some(Cue::Pads {
                a,
                b,
                lease: lease - 1,
            }),
            Cue::Counter { at, lease } if lease > 1 => Some(Cue::Counter {
                at,
                lease: lease - 1,
            }),
            Cue::Slab { at, lease } if lease > 1 => Some(Cue::Slab {
                at,
                lease: lease - 1,
            }),
            _ => None,
        });
        if !i.forge || self.dodge > 0 || g.cooldown > 0 {
            return;
        }
        let here = (self.px, self.py);
        let axis = self.aim_manual;
        if axis == (0., 0.) {
            return;
        }
        if g.selected == Some(Id::Hinge) {
            self.workshop_g_hinge(here, axis);
            return;
        }
        if let Some(Cue::Pads { a, b, .. }) = g.cue {
            self.workshop_g_swap(a, b);
            return;
        }
        let at = add(here, axis, 16.);
        if blocked(&self.layout.cover, at.0, at.1, PLAYER_R)
            || !line_clear(&self.layout.cover, here, at)
        {
            return;
        }
        g.cue = match (g.selected, g.cue) {
            (Some(Id::Counter), None) => Some(Cue::Counter { at, lease: 135 }),
            (Some(Id::Chute | Id::Swap), None) => Some(Cue::First {
                at,
                axis,
                lease: 160,
            }),
            (Some(Id::Chute), Some(Cue::First { at: a, axis, .. }))
                if (22. ..=88.).contains(&dist(a, at)) && line_clear(&self.layout.cover, a, at) =>
            {
                Some(Cue::Chutes {
                    a,
                    b: at,
                    axis,
                    lease: 145,
                })
            }
            (Some(Id::Swap), Some(Cue::First { at: a, .. }))
                if (26. ..=65.).contains(&dist(a, at))
                    && body_line(&self.layout.cover, a, at, 10.) =>
            {
                Some(Cue::Pads {
                    a,
                    b: at,
                    lease: 170,
                })
            }
            (_, cue) => cue,
        };
    }
    fn workshop_g_swap(&mut self, a: Pt, b: Pt) {
        let here = (self.px, self.py);
        let other = if dist(a, here) <= 7. {
            b
        } else if dist(b, here) <= 7. {
            a
        } else {
            return;
        };
        let Some((n, enemy)) = self
            .enemies
            .iter()
            .enumerate()
            .find(|(_, e)| e.hp > 0 && !guardian(e.kind) && dist((e.x, e.y), other) <= 7.)
        else {
            return;
        };
        let at = (enemy.x, enemy.y);
        if self.layout.boss
            || !body_line(&self.layout.cover, here, at, PLAYER_R.max(enemy.radius()))
            || self.enemies.iter().enumerate().any(|(i, e)| {
                i != n && e.hp > 0 && dist((e.x, e.y), here) < e.radius() + enemy.radius()
            })
            || self.hazards.iter().any(|h| {
                h.active > 0
                    && if h.kind == arena_difficulty::ELECTRIC {
                        (at.0 - h.x).abs() < h.radius + PLAYER_R
                    } else {
                        dist(at, (h.x, h.y)) < h.radius + PLAYER_R
                    }
            })
            || self
                .props
                .iter()
                .any(|p| !p.spent && dist(at, (p.x, p.y)) < 10.)
        {
            return;
        }
        (self.enemies[n].x, self.enemies[n].y) = here;
        (self.px, self.py) = at;
        self.workshop_g.cue = None;
        self.workshop_g.cooldown = 140;
    }
    pub(super) fn workshop_g_chute(&mut self, p: &mut Shot) {
        if p.hostile || p.ghost || !p.master_e.primary || p.motion != Motion::Normal {
            return;
        }
        let Some(Cue::Chutes { a, b, axis, .. }) = self.workshop_g.cue else {
            return;
        };
        let at = (p.x, p.y);
        let v = (p.vx, p.vy);
        let s = dot(sub(at, a), axis);
        let step = dot(v, axis);
        if s >= 0. || s + step < 0. || step <= 0. || step / v.0.hypot(v.1) < 0.74 {
            return;
        }
        let t = -s / step;
        let cross = add(at, v, t);
        if dist(cross, a) > 6. || !line_clear(&self.layout.cover, at, cross) {
            return;
        }
        let offset = sub(cross, a);
        let mouth = add(b, offset, 1.);
        let start = add(mouth, v, -t);
        let end = add(start, v, 1.);
        if !body_line(&self.layout.cover, start, end, 1.) {
            return;
        }
        (p.x, p.y) = start;
        self.workshop_g.cue = None;
        self.workshop_g.cooldown = 130;
    }
    pub(super) fn workshop_g_counter(&mut self, shots: &mut Vec<Shot>) {
        let Some(Cue::Counter { at, .. }) = self.workshop_g.cue else {
            return;
        };
        let mut hit = None;
        for (i, a) in shots.iter().enumerate().filter(|(_, p)| {
            !p.hostile && p.master_e.primary && p.age > 0 && p.motion == Motion::Normal
        }) {
            if dist(at, (a.x, a.y)) > 25. {
                continue;
            }
            for (j, b) in shots
                .iter()
                .enumerate()
                .filter(|(_, p)| p.hostile && p.age > 0)
            {
                let av = (a.vx, a.vy);
                let bv = (b.vx, b.vy);
                if dot(av, bv) >= 0. {
                    continue;
                }
                let from = sub((a.x, a.y), (b.x, b.y));
                let v = sub(av, bv);
                let t = (-dot(from, v) / dot(v, v).max(0.0001)).clamp(0., 1.);
                let aq = add((a.x, a.y), av, t);
                let bq = add((b.x, b.y), bv, t);
                if dist(aq, bq) <= 3.
                    && dist(at, aq) < 12.
                    && dist(at, bq) < 12.
                    && line_clear(&self.layout.cover, (a.x, a.y), aq)
                    && line_clear(&self.layout.cover, (b.x, b.y), bq)
                    && hit.is_none_or(|(old, _, _)| t < old)
                {
                    hit = Some((t, i, j));
                }
            }
        }
        if let Some((_, a, b)) = hit {
            shots.remove(a.max(b));
            shots.remove(a.min(b));
            self.workshop_g.cue = None;
            self.workshop_g.cooldown = 115;
        }
    }
    fn workshop_g_hinge(&mut self, here: Pt, axis: Pt) {
        if self.layout.boss {
            return;
        }
        let midpoint = |b: Rect| (b.x as f32 + b.w as f32 * 0.5, b.y as f32 + b.h as f32 * 0.5);
        let Some((i, &w)) = self
            .layout
            .cover
            .iter()
            .enumerate()
            .filter(|(_, b)| b.w.max(b.h) <= 82 && b.w.abs_diff(b.h) >= 10)
            .filter(|(_, b)| {
                let to = sub(midpoint(**b), here);
                let u = unit(to.0, to.1);
                to.0.hypot(to.1) <= 50. && dot(axis, u) >= 0.64
            })
            .min_by(|(_, a), (_, b)| {
                dist(here, midpoint(**a)).total_cmp(&dist(here, midpoint(**b)))
            })
        else {
            return;
        };
        let turn = rotated(w);
        if (turn.x as f32) < X.0 + PLAYER_R
            || (turn.y as f32) < Y.0 + PLAYER_R
            || (turn.x + turn.w) as f32 > X.1 - PLAYER_R
            || (turn.y + turn.h) as f32 > Y.1 - PLAYER_R
            || self
                .layout
                .cover
                .iter()
                .enumerate()
                .any(|(n, &b)| n != i && overlap(b, turn))
            || inside_cover(&[turn], here.0, here.1, PLAYER_R)
            || self
                .enemies
                .iter()
                .any(|e| e.hp > 0 && inside_cover(&[turn], e.x, e.y, e.radius()))
            || self
                .props
                .iter()
                .any(|p| !p.spent && inside_cover(&[turn], p.x, p.y, 9.))
            || self
                .shots
                .iter()
                .any(|p| inside_cover(&[turn], p.x, p.y, 1.))
        {
            return;
        }
        let mut proposal = self.layout.cover.clone();
        proposal[i] = turn;
        let goals = [delve_layout::ENTRY, delve_layout::EXIT];
        if !reachable(
            &proposal,
            here,
            goals
                .into_iter()
                .map(|(x, y)| (x as f32, y as f32))
                .chain(self.enemies.iter().filter(|e| e.hp > 0).map(|e| (e.x, e.y))),
        ) {
            return;
        }
        self.layout.cover = proposal;
        self.workshop_g.cue = Some(Cue::Slab {
            at: midpoint(turn),
            lease: 56,
        });
        self.workshop_g.cooldown = 180;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn foe(x: f32, y: f32) -> Enemy {
        Enemy {
            kind: 0,
            x,
            y,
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
        r.resume_seeded(1, 0, 1, 87);
        r.layout.cover.clear();
        r.props.clear();
        r.enemies = vec![foe(334., 190.)];
        (r.px, r.py) = (180., 125.);
        r.equip_workshop_g(Some(id));
        r
    }
    fn to(r: &mut Run, q: Pt) {
        for _ in 0..60 {
            let v = sub(q, (r.px, r.py));
            if v.0.hypot(v.1) < 3.8 {
                return;
            }
            let a = (v.1.atan2(v.0) / std::f32::consts::FRAC_PI_4).round()
                * std::f32::consts::FRAC_PI_4;
            r.step(Input {
                dx: a.cos().round() as i8,
                dy: a.sin().round() as i8,
                ..Input::default()
            });
        }
        panic!("failed to walk to {q:?}");
    }
    fn f(r: &mut Run) {
        r.step(Input {
            forge: true,
            ax: 1,
            ..Input::default()
        });
    }
    fn fire(r: &mut Run) {
        r.step(Input {
            fire: true,
            ax: 1,
            ..Input::default()
        });
    }
    #[test]
    fn real_round_changes_lane_once_without_adding_an_extra_projectile() {
        let mut r = ready(Id::Chute);
        f(&mut r);
        to(&mut r, (180., 158.));
        f(&mut r);
        let Some(Cue::Chutes { b, .. }) = r.workshop_g.cue() else {
            panic!("two chutes not installed");
        };
        to(&mut r, (180., 125.));
        fire(&mut r);
        for _ in 0..8 {
            r.step(Input::default());
        }
        assert_eq!(r.shots.len(), 1);
        assert!((r.shots[0].y - b.1).abs() < 4. && r.shots[0].x > b.0);
        assert!(r.workshop_g.cue().is_none());
    }
    #[test]
    fn two_actual_occupied_pads_exchange_bodies_and_never_cross_cover() {
        for obstruction in [false, true] {
            let mut r = ready(Id::Swap);
            f(&mut r);
            to(&mut r, (180., 160.));
            f(&mut r);
            let Some(Cue::Pads { a, b, .. }) = r.workshop_g.cue() else {
                panic!("two pads not installed");
            };
            r.enemies.push(foe(b.0, b.1));
            to(&mut r, a);
            if obstruction {
                r.layout.cover.push(Rect {
                    x: 190,
                    y: 139,
                    w: 13,
                    h: 7,
                });
            }
            let previous = (r.px, r.py);
            f(&mut r);
            if obstruction {
                assert_eq!((r.px, r.py), previous);
            } else {
                assert_eq!((r.px, r.py), b);
                assert_eq!((r.enemies[1].x, r.enemies[1].y), previous);
                assert_eq!(r.enemies[1].hp, 42);
            }
        }
    }
    #[test]
    fn only_one_simultaneous_pair_is_removed_at_the_fixture() {
        let mut r = ready(Id::Counter);
        f(&mut r);
        for y in [125., 155.] {
            r.friendly(204., y, (-1., 0.), Stats::default(), false, false, 0);
            r.shots.last_mut().unwrap().hostile = true;
        }
        fire(&mut r);
        for _ in 0..4 {
            r.step(Input::default());
        }
        assert_eq!(r.shots.len(), 1);
        assert!(r.shots[0].hostile && r.shots[0].y == 155.);
        assert!(r.workshop_g.cue().is_none());
    }
    #[test]
    fn rotating_slab_changes_real_sight_and_rejects_live_occupants() {
        for obstruction in [false, true] {
            let mut r = ready(Id::Hinge);
            let slab = Rect {
                x: 204,
                y: 117,
                w: 36,
                h: 12,
            };
            r.layout.cover.push(slab);
            if obstruction {
                r.enemies.push(foe(223., 103.));
            }
            let before = line_clear(&r.layout.cover, (203., 107.), (241., 107.));
            assert!(before);
            f(&mut r);
            assert_eq!(
                r.layout.cover[0],
                if obstruction { slab } else { rotated(slab) }
            );
            assert_eq!(
                line_clear(&r.layout.cover, (203., 107.), (241., 107.)),
                obstruction
            );
        }
    }
}
