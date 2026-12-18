// SPDX-License-Identifier: GPL-3.0-only
//! Open-lane transit, queued hardware, and authentic warning/cast interventions.
use super::*;
type Pt = (f32, f32);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Id {
    Walk,
    Mount,
    Insulate,
    Fork,
}
impl Id {
    pub const ALL: [Self; 4] = [Self::Walk, Self::Mount, Self::Insulate, Self::Fork];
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
        name: "ПЕШИЙ ШЛЮЗ",
        desc: "ПРОЙДИ В ПЕРВУЮ ДУГУ / ВЫХОД БЕЗ СТЕН",
        price: 18,
        depth: 18,
        proof: 54,
    },
    Spec {
        name: "СТАНИНА ЗАЛПА",
        desc: "ОДИН ЗАДЕРЖАННЫЙ ЛУЧ СТАРТУЕТ СО СТАНИНЫ",
        price: 21,
        depth: 24,
        proof: 55,
    },
    Spec {
        name: "ИЗОЛЯТОР ПОЛОСЫ",
        desc: "ОДИН ЗАЗОР В ЭЛЕКТРОПОЛОСЕ (VIII+)",
        price: 25,
        depth: 30,
        proof: 56,
    },
    Spec {
        name: "СМЕННАЯ РАДИОКАРЕТКА",
        desc: "ДВА УЖЕ НАЧАТЫХ ПРИЦЕЛА МЕНЯЮТСЯ",
        price: 28,
        depth: 36,
        proof: 57,
    },
];
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    First { at: Pt, axis: Pt, lease: u8 },
    Walk { a: Pt, b: Pt, axis: Pt, lease: u8 },
    Mount { at: Pt, lease: u8 },
    Cut { x: f32, y: f32, lease: u8 },
    Fork { a: usize, b: usize, lease: u8 },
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
fn sub(a: Pt, b: Pt) -> Pt {
    (a.0 - b.0, a.1 - b.1)
}
fn dist(a: Pt, b: Pt) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}
fn add(a: Pt, b: Pt, t: f32) -> Pt {
    (a.0 + b.0 * t, a.1 + b.1 * t)
}
fn dot(a: Pt, b: Pt) -> f32 {
    a.0 * b.0 + a.1 * b.1
}
fn lane(cover: &[Rect], a: Pt, b: Pt, r: f32) -> bool {
    let v = sub(b, a);
    let n = dist(a, b).ceil().max(1.) as u16;
    (0..=n).all(|i| {
        let q = add(a, v, i as f32 / n as f32);
        !blocked(cover, q.0, q.1, r)
    })
}
pub const GAP_HALF: f32 = 13.;
pub(super) fn is_gap(cut: Option<(f32, f32)>, h: arena_difficulty::Hazard, p: Pt) -> bool {
    cut.is_some_and(|(x, y)| {
        h.kind == arena_difficulty::ELECTRIC
            && (x - h.x).abs() < 0.25
            && (p.1 - y).abs() <= GAP_HALF
    })
}
impl Run {
    pub fn equip_workshop_i(&mut self, id: Option<Id>) {
        if self.workshop_i.selected != id {
            self.workshop_i = State {
                selected: id,
                ..State::default()
            };
        }
    }
    pub(super) fn workshop_i_enter(&mut self) {
        self.workshop_i.cue = None;
        self.workshop_i.cooldown = 0;
    }
    pub fn workshop_i_gap(&self) -> Option<(f32, f32)> {
        if let Some(Cue::Cut { x, y, .. }) = self.workshop_i.cue {
            Some((x, y))
        } else {
            None
        }
    }
    pub(super) fn workshop_i_step(&mut self, i: Input) {
        let state = &mut self.workshop_i;
        if state.selected.is_none() {
            return;
        }
        state.cooldown = state.cooldown.saturating_sub(1);
        state.cue = state.cue.and_then(|q| match q {
            Cue::First { at, axis, lease } if lease > 1 => Some(Cue::First {
                at,
                axis,
                lease: lease - 1,
            }),
            Cue::Walk { a, b, axis, lease } if lease > 1 => Some(Cue::Walk {
                a,
                b,
                axis,
                lease: lease - 1,
            }),
            Cue::Mount { at, lease } if lease > 1 => Some(Cue::Mount {
                at,
                lease: lease - 1,
            }),
            Cue::Cut { x, y, lease } if lease > 1 => Some(Cue::Cut {
                x,
                y,
                lease: lease - 1,
            }),
            Cue::Fork { a, b, lease } if lease > 1 => Some(Cue::Fork {
                a,
                b,
                lease: lease - 1,
            }),
            _ => None,
        });
        if !i.forge || state.cooldown != 0 || self.dodge > 0 {
            return;
        }
        let here = (self.px, self.py);
        let axis = self.aim_manual;
        let at = add(here, axis, 18.);
        let valid = || {
            !blocked(&self.layout.cover, at.0, at.1, PLAYER_R)
                && line_clear(&self.layout.cover, here, at)
        };
        match (state.selected, state.cue) {
            (Some(Id::Walk), None) if valid() => {
                state.cue = Some(Cue::First {
                    at,
                    axis,
                    lease: 155,
                })
            }
            (Some(Id::Walk), Some(Cue::First { at: a, axis, .. }))
                if valid()
                    && (31. ..=84.).contains(&dist(a, at))
                    && lane(&self.layout.cover, a, at, PLAYER_R + 1.) =>
            {
                state.cue = Some(Cue::Walk {
                    a,
                    b: at,
                    axis,
                    lease: 175,
                })
            }
            (Some(Id::Mount), None) if valid() => state.cue = Some(Cue::Mount { at, lease: 140 }),
            (Some(Id::Insulate), None) => {
                if let Some(h) = self.hazards.iter().find(|h| {
                    h.kind == arena_difficulty::ELECTRIC
                        && h.warn > 1
                        && h.active > 0
                        && (h.x - here.0).abs() <= h.radius + 18.
                }) {
                    let y = here.1.clamp(Y.0 + GAP_HALF + 1., Y.1 - GAP_HALF - 1.);
                    if lane(
                        &self.layout.cover,
                        (h.x - h.radius - 8., y),
                        (h.x + h.radius + 8., y),
                        PLAYER_R,
                    ) {
                        state.cue = Some(Cue::Cut {
                            x: h.x,
                            y,
                            lease: h.warn.saturating_add(h.active).min(160) as u8,
                        });
                        state.cooldown = 160;
                    }
                }
            }
            (Some(Id::Fork), None) => self.workshop_i_fork(at),
            _ => {}
        }
    }
    pub(super) fn workshop_i_walk(&mut self, before: Pt, manual: bool) {
        let Some(Cue::Walk { a, b, axis, .. }) = self.workshop_i.cue else {
            return;
        };
        let here = (self.px, self.py);
        let move_v = sub(here, before);
        let span = dist(here, before);
        if !manual
            || self.dodge > 0
            || !(0.15..=3.8).contains(&span)
            || dot(move_v, axis) < 0.72 * span
            || dist(here, a) > 5.
            || dist(before, a) <= 5.
            || !lane(&self.layout.cover, here, b, PLAYER_R + 1.)
            || self
                .enemies
                .iter()
                .any(|e| e.hp > 0 && dist((e.x, e.y), b) < e.radius() + 10.)
            || self
                .shots
                .iter()
                .any(|p| p.hostile && dist((p.x, p.y), b) < 14.)
            || self
                .props
                .iter()
                .any(|p| !p.spent && dist((p.x, p.y), b) < 11.)
            || self.hazards.iter().any(|h| {
                h.active > 0
                    && if h.kind == arena_difficulty::ELECTRIC {
                        (h.x - b.0).abs() < h.radius + PLAYER_R
                    } else {
                        dist((h.x, h.y), b) < h.radius + PLAYER_R
                    }
            })
        {
            return;
        }
        (self.px, self.py) = b;
        self.workshop_i.cue = None;
        self.workshop_i.cooldown = 135;
    }
    pub(super) fn workshop_i_mount(&mut self, ray: &mut QueuedRay) {
        let Some(Cue::Mount { at, .. }) = self.workshop_i.cue else {
            return;
        };
        if ray.echo
            || ray.frames > 1
            || dist(ray.origin, at) > 62.
            || !line_clear(&self.layout.cover, ray.origin, at)
            || !lane(&self.layout.cover, at, add(at, ray.dir, 8.), 1.)
        {
            return;
        }
        ray.origin = at;
        self.workshop_i.cue = None;
        self.workshop_i.cooldown = 112;
    }
    fn workshop_i_fork(&mut self, at: Pt) {
        let mut pair = None;
        for (a, e) in self
            .enemies
            .iter()
            .enumerate()
            .filter(|(_, e)| directional(e))
        {
            if dist(at, (e.x, e.y)) > 86. || !line_clear(&self.layout.cover, at, (e.x, e.y)) {
                continue;
            }
            for (b, f) in self
                .enemies
                .iter()
                .enumerate()
                .skip(a + 1)
                .filter(|(_, e)| directional(e))
            {
                if dist(at, (f.x, f.y)) > 86. || !line_clear(&self.layout.cover, at, (f.x, f.y)) {
                    continue;
                }
                let score = dot(e.attack_dir, f.attack_dir);
                if score < 0.60 && pair.is_none_or(|(x, _, _)| score < x) {
                    pair = Some((score, a, b));
                }
            }
        }
        if let Some((_, a, b)) = pair {
            let va = self.enemies[a].attack_dir;
            let vb = self.enemies[b].attack_dir;
            self.enemies[a].attack_dir = vb;
            self.enemies[b].attack_dir = va;
            self.workshop_i.cue = Some(Cue::Fork { a, b, lease: 36 });
            self.workshop_i.cooldown = 135;
        }
    }
    pub(super) fn workshop_i_keeps_vector(&self, n: usize) -> bool {
        matches!(self.workshop_i.cue,Some(Cue::Fork{a,b,..}) if n==a||n==b)
    }
}
fn directional(e: &Enemy) -> bool {
    e.hp > 0
        && e.windup >= 2
        && e.attack_dir.0.hypot(e.attack_dir.1) > 0.5
        && (e.kind == 1
            || crate::bestiary::mob(e.kind).is_some_and(|m| matches!(m.brain, 1 | 3 | 5 | 6 | 8)))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn foe(kind: u8, x: f32, y: f32) -> Enemy {
        Enemy {
            kind,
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
        r.resume_seeded(1, 0, 1, 112);
        r.layout.cover.clear();
        r.props.clear();
        r.hazards.clear();
        r.enemies = vec![foe(0, 335., 185.)];
        (r.px, r.py) = (180., 125.);
        r.equip_workshop_i(Some(id));
        r
    }
    fn step(r: &mut Run, n: usize) {
        for _ in 0..n {
            r.step(Input::default());
        }
    }
    fn walk(r: &mut Run, dx: i8, dy: i8, n: usize) {
        for _ in 0..n {
            r.step(Input {
                dx,
                dy,
                ..Input::default()
            });
        }
    }
    fn f(r: &mut Run) {
        r.step(Input {
            forge: true,
            ax: 1,
            ..Input::default()
        });
    }
    #[test]
    fn two_floor_rails_move_live_body_once_on_real_directed_walk() {
        let mut r = ready(Id::Walk);
        f(&mut r);
        walk(&mut r, 0, 1, 20);
        walk(&mut r, 1, 0, 9);
        f(&mut r);
        let Some(Cue::Walk { b, .. }) = r.workshop_i.cue() else {
            panic!("second threshold absent");
        };
        walk(&mut r, -1, 0, 9);
        walk(&mut r, 0, -1, 20);
        for _ in 0..16 {
            if r.workshop_i.cue().is_none() {
                break;
            }
            r.step(Input {
                dx: 1,
                ..Input::default()
            });
        }
        assert!((r.px - b.0).abs() < 0.01 && (r.py - b.1).abs() < 0.01);
        assert!(r.workshop_i.cue().is_none());
    }
    #[test]
    fn actual_authored_delayed_ray_releases_from_the_mount_once() {
        let mut r = ready(Id::Mount);
        f(&mut r);
        let Some(Cue::Mount { at, .. }) = r.workshop_i.cue() else {
            panic!("missing mount");
        };
        let (gun, spec) = GUNS
            .iter()
            .enumerate()
            .skip(3)
            .find(|(_, g)| g.chassis == 0 && g.pattern.iter().any(|p| p.delay > 1))
            .unwrap();
        assert!(spec.pattern.iter().any(|p| p.delay > 1));
        r.gun_ids[0] = gun as _;
        r.step(Input {
            fire: true,
            ax: 1,
            ..Input::default()
        });
        assert!(!r.queued_rays.is_empty());
        step(&mut r, 29);
        assert!(r.workshop_i.cue().is_none());
        assert_eq!(r.shots.iter().filter(|p| p.origin == at).count(), 1);
    }
    #[test]
    fn existing_stripe_damages_outside_but_not_within_exact_cropped_gap() {
        let mut r = ready(Id::Insulate);
        r.difficulty = 8;
        r.hazards.push(arena_difficulty::Hazard {
            kind: arena_difficulty::ELECTRIC,
            x: 180.,
            y: 130.,
            radius: 16.,
            warn: 12,
            active: 30,
        });
        let hp = r.hp;
        f(&mut r);
        step(&mut r, 14);
        assert_eq!(r.hp, hp);
        assert_eq!(r.workshop_i_gap(), Some((180., 125.)));
        walk(&mut r, 0, 1, 9);
        assert!(r.hp < hp);
        assert_eq!(r.hazards.len(), 1);
    }
    #[test]
    fn two_real_started_shots_exchange_committed_headings_not_fuse_times() {
        let mut r = ready(Id::Fork);
        r.enemies.extend([foe(1, 146., 90.), foe(1, 217., 91.)]);
        r.enemies[1].recovery = 0;
        r.enemies[2].recovery = 0;
        step(&mut r, 1);
        let before = [r.enemies[1].attack_dir, r.enemies[2].attack_dir];
        let remaining = r.enemies[1].windup;
        assert!(remaining > 0 && before[0] != before[1]);
        f(&mut r);
        assert_eq!(
            [r.enemies[1].attack_dir, r.enemies[2].attack_dir],
            [before[1], before[0]]
        );
        assert_eq!(r.enemies[1].windup, remaining - 1);
        assert!(matches!(
            r.workshop_i.cue(),
            Some(Cue::Fork { a: 1, b: 2, .. })
        ));
        step(&mut r, usize::from(remaining));
        assert!(r.shots.iter().filter(|p| p.hostile).count() >= 2);
    }
}
