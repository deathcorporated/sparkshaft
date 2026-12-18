// SPDX-License-Identifier: GPL-3.0-only
//! Dispatcher III: six authored encounter controllers, no campaign registration.
use super::*;
use guardian_trials::{Finish, GuardianDesk, Status};

pub type Point = (f32, f32);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum GuardianC {
    Tug = 8,
    Kiln,
    Ledger,
    Valve,
    Mortise,
    Clock,
}
impl GuardianC {
    pub const ALL: [Self; 6] = [
        Self::Tug,
        Self::Kiln,
        Self::Ledger,
        Self::Valve,
        Self::Mortise,
        Self::Clock,
    ];
    pub fn from_index(i: u8) -> Option<Self> {
        Self::ALL.get(usize::from(i.checked_sub(8)?)).copied()
    }
    fn bit(self) -> u8 {
        1 << (self as u8 - 8)
    }
    pub fn plan(self) -> &'static Plan {
        &PLANS[self as usize - 8]
    }
    fn layout(self) -> Layout {
        fn q(x: i32, y: i32, w: i32, h: i32) -> Rect {
            Rect { x, y, w, h }
        }
        let (zone, cover) = match self {
            Self::Tug => (0, vec![q(116, 123, 24, 17), q(245, 121, 24, 17)]),
            Self::Kiln => (1, vec![q(92, 101, 24, 14), q(269, 99, 23, 15)]),
            Self::Ledger => (2, vec![q(111, 103, 23, 15), q(254, 141, 21, 13)]),
            Self::Valve => (3, vec![q(89, 111, 21, 18), q(279, 113, 20, 15)]),
            Self::Mortise => (1, vec![q(80, 136, 18, 18), q(288, 113, 20, 17)]),
            Self::Clock => (2, vec![q(108, 101, 21, 19), q(260, 103, 20, 18)]),
        };
        Layout {
            zone,
            title: self.plan().title,
            cover,
            spawn: vec![(192, 84, 4)],
            boss: true,
            rest: false,
        }
    }
}
#[derive(Clone, Copy)]
pub struct Plan {
    pub title: &'static str,
    pub hint: &'static str,
    pub ticks: [u8; 3],
}
pub const PLANS: [Plan; 6] = [
    Plan {
        title: "БУКСИРОВЩИК",
        hint: "СОЙДИ С ЦЕПИ ВБОК",
        ticks: [50, 26, 60],
    },
    Plan {
        title: "ОБЖИГАЛЬЩИК",
        hint: "НЕ БЕГИ ЗА ФРОНТОМ ЖАРА",
        ticks: [53, 64, 53],
    },
    Plan {
        title: "РАЗМЕТЧИК",
        hint: "МЕНЯЙ ОСЬ, НЕ ИДИ ВДОЛЬ ЧЕРТЫ",
        ticks: [46, 32, 59],
    },
    Plan {
        title: "РАСПРЕДЕЛИТЕЛЬ",
        hint: "СВЕТЛАЯ ПОЛОВИНА ИЛИ F НА КЛАПАНЕ",
        ticks: [62, 24, 63],
    },
    Plan {
        title: "ДРОБИЛЬЩИК",
        hint: "ИЩИ ПРОХОД ПО ДИАГОНАЛИ",
        ticks: [55, 40, 57],
    },
    Plan {
        title: "ВРЕМЯНЩИК",
        hint: "НА ДВУХ УДАРАХ СТОЙ НА МЕСТЕ",
        ticks: [54, 37, 57],
    },
];

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DeskC {
    cursor: usize,
    claimed: u8,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MenuAction {
    Stay,
    Locked,
    Back,
    Start(GuardianC),
}
impl DeskC {
    pub fn visual_cursor(mut self, other: Self) -> Self {
        self.cursor = other.cursor;
        self
    }
    pub fn selected(self) -> GuardianC {
        GuardianC::ALL[self.cursor]
    }
    pub fn menu(&mut self, first: GuardianDesk, axis: i8, enter: bool, escape: bool) -> MenuAction {
        if escape {
            return MenuAction::Back;
        }
        self.cursor = (self.cursor as i8 + axis.signum()).rem_euclid(6) as usize;
        if !enter {
            MenuAction::Stay
        } else if !first.unlocked() {
            MenuAction::Locked
        } else {
            MenuAction::Start(self.selected())
        }
    }
    pub fn launch(self, first: GuardianDesk, id: GuardianC) -> Option<Run> {
        first.unlocked().then(|| Run::from_guardian_wave_c(id))
    }
    pub fn earned(self, id: GuardianC) -> bool {
        self.claimed & id.bit() != 0
    }
    pub fn claim(&mut self, r: &Run) -> Option<GuardianC> {
        let trial = r.guardian_wave_c_trial?;
        let (Status::Result(end) | Status::ExitTown(end)) = trial.status else {
            return None;
        };
        if !end.victory() || self.earned(trial.id) {
            return None;
        }
        self.claimed |= trial.id.bit();
        Some(trial.id)
    }
    pub fn encode(self) -> String {
        format!("gc1:{}", self.claimed)
    }
    pub fn decode(s: &str) -> Option<Self> {
        let claimed = s.strip_prefix("gc1:")?.parse::<u8>().ok()?;
        (claimed <= 63).then_some(Self { cursor: 0, claimed })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phase {
    Tell,
    Live,
    Recovery,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Cable {
        points: [Point; 3],
    },
    Heat {
        vents: [Point; 2],
    },
    Scribe {
        origin: Point,
        dir: Point,
    },
    Valve {
        axis: f32,
        hot_right: bool,
        switch: Point,
        tripped: bool,
    },
    Frame {
        anchor: Point,
    },
    Clock {
        moving: bool,
        previous: Point,
    },
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    pub id: GuardianC,
    pub phase: Phase,
    pub elapsed: u8,
    pub shape: Shape,
}
impl Cue {
    pub fn heat_rings(self) -> [Option<f32>; 2] {
        if self.phase != Phase::Live {
            return [None, None];
        }
        [
            Some(1. + 2.3 * f32::from(self.elapsed)),
            self.elapsed
                .checked_sub(22)
                .map(|t| 1. + 2.5 * f32::from(t)),
        ]
    }
    pub fn frame_radius(self) -> f32 {
        if self.phase == Phase::Live {
            93. - f32::from(self.elapsed) * 1.68
        } else {
            93.
        }
    }
    pub fn pulse(self) -> bool {
        self.phase == Phase::Live
            && match self.id {
                GuardianC::Tug => matches!(self.elapsed,0..=1|11..=12),
                GuardianC::Ledger => matches!(self.elapsed, 0 | 13),
                GuardianC::Valve => self.elapsed == 6,
                GuardianC::Clock => matches!(self.elapsed, 8 | 27),
                _ => false,
            }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Encounter {
    pub id: GuardianC,
    pub status: Status,
    pub cue: Option<Cue>,
    cycle: u32,
}
fn v(a: Point, b: Point) -> Point {
    (a.0 - b.0, a.1 - b.1)
}
fn dot(a: Point, b: Point) -> f32 {
    a.0 * b.0 + a.1 * b.1
}
fn distance(a: Point, b: Point) -> f32 {
    let d = v(a, b);
    d.0.hypot(d.1)
}
fn close_ray(p: Point, a: Point, b: Point, w: f32) -> bool {
    let d = v(b, a);
    let q = v(p, a);
    let t = dot(d, q) / dot(d, d).max(0.01);
    (0. ..=1.).contains(&t) && distance(p, (a.0 + t * d.0, a.1 + t * d.1)) <= w
}
fn current(r: &Run) -> Point {
    (r.px, r.py)
}
fn shape(r: &Run, id: GuardianC, n: u32) -> Shape {
    let p = current(r);
    let boss = r.enemies.first().map_or((192., 84.), |e| (e.x, e.y));
    let sign = if n % 2 == 0 { 1. } else { -1. };
    match id {
        GuardianC::Tug => Shape::Cable {
            points: [boss, (p.0 + 28. * sign, p.1 - 25.), p],
        },
        GuardianC::Kiln => Shape::Heat {
            vents: [(148., 125.), (241., 115.)],
        },
        GuardianC::Ledger => Shape::Scribe {
            origin: p,
            dir: unit(r.aim.0, r.aim.1),
        },
        GuardianC::Valve => {
            let hot_right = p.0 >= 192.;
            let switch = (if hot_right { 237. } else { 146. }, 163.);
            Shape::Valve {
                axis: 192.,
                hot_right,
                switch,
                tripped: false,
            }
        }
        GuardianC::Mortise => Shape::Frame {
            anchor: (192., 112.),
        },
        GuardianC::Clock => Shape::Clock {
            moving: false,
            previous: p,
        },
    }
}
fn hits(r: &Run, c: Cue) -> bool {
    let p = current(r);
    match c.shape {
        Shape::Cable { points: [a, b, d] } => {
            c.pulse()
                && (close_ray(p, a, b, 8.) && line_clear(&r.layout.cover, a, p)
                    || close_ray(p, b, d, 8.)
                        && line_clear(&r.layout.cover, b, p)
                        && line_clear(&r.layout.cover, a, b))
        }
        Shape::Heat { vents } => vents.into_iter().zip(c.heat_rings()).any(|(a, rad)| {
            rad.is_some_and(|rad| {
                (distance(p, a) - rad).abs() <= 4.5 && line_clear(&r.layout.cover, a, p)
            })
        }),
        Shape::Scribe { origin, dir } => {
            let d = v(p, origin);
            let a = dot(d, dir);
            let b = dot(d, rotate(dir, std::f32::consts::FRAC_PI_2));
            // Both flashes use the same stripe; the second is delayed, never
            // an unannounced ninety-degree sweep.
            c.pulse() && a.abs() <= 118. && b.abs() <= 8. && line_clear(&r.layout.cover, origin, p)
        }
        Shape::Valve {
            axis, hot_right, ..
        } => {
            c.pulse()
                && if hot_right {
                    p.0 >= axis + 7.
                } else {
                    p.0 <= axis - 7.
                }
        }
        Shape::Frame { anchor } => {
            let q = v(p, anchor);
            let d = q.0.abs().max(q.1.abs());
            let corner = (q.0.abs() - q.1.abs()).abs() <= 14.;
            !corner && (d - c.frame_radius()).abs() <= 5.5
        }
        Shape::Clock { moving, .. } => c.pulse() && moving,
    }
}
impl Run {
    pub fn from_guardian_wave_c(id: GuardianC) -> Self {
        let mut r = Self::from_bestiary_test(id.layout());
        r.guardian_wave_c_trial = Some(Encounter {
            id,
            status: Status::Fighting,
            cue: None,
            cycle: 0,
        });
        r
    }
    pub fn guardian_wave_c_status(&self) -> Option<Status> {
        self.guardian_wave_c_trial.map(|r| r.status)
    }
    pub(super) fn step_guardian_wave_c(&mut self, input: Input) -> bool {
        let Some(mut e) = self.guardian_wave_c_trial else {
            return false;
        };
        match e.status {
            Status::ExitTown(_) => return true,
            Status::Result(end) => {
                if input.escape || input.confirm {
                    e.status = Status::ExitTown(end)
                }
            }
            Status::Fighting => {
                if input.escape {
                    e.status = Status::ExitTown(Finish::Withdrawn);
                    self.mode = Mode::Dead;
                } else {
                    self.fight(input);
                    self.guardian_wave_c_tick(&mut e, input.forge);
                    if self.hp == 0 {
                        e.status = Status::ExitTown(Finish::DefeatedHero);
                        self.mode = Mode::Dead;
                    } else if self.enemies.iter().all(|m| m.hp <= 0) {
                        e.status = Status::Result(Finish::DefeatedGuardian);
                        self.mode = Mode::Won;
                    }
                }
            }
        }
        if e.status != Status::Fighting {
            e.cue = None;
            self.shots.clear();
            self.hazards.clear();
            self.aim_target = None;
            self.spell_lock = None;
        }
        self.effects.retain_mut(|fx| {
            fx.ttl = fx.ttl.saturating_sub(1);
            fx.ttl > 0
        });
        self.guardian_wave_c_trial = Some(e);
        true
    }
    fn guardian_wave_c_tick(&mut self, e: &mut Encounter, forge: bool) {
        if self.enemies.first().is_none_or(|m| m.hp <= 0) {
            return;
        }
        let Some(mut c) = e.cue else {
            e.cue = Some(Cue {
                id: e.id,
                phase: Phase::Tell,
                elapsed: 0,
                shape: shape(self, e.id, e.cycle),
            });
            return;
        };
        c.elapsed += 1;
        let [tell, live, rest] = e.id.plan().ticks;
        let p = current(self);
        if let Shape::Clock { moving, previous } = &mut c.shape {
            *moving = distance(*previous, p) > 0.75;
            *previous = p;
        }
        match c.phase {
            Phase::Tell => {
                if let Shape::Valve {
                    hot_right,
                    switch,
                    tripped,
                    ..
                } = &mut c.shape
                {
                    if c.elapsed < 34
                        && !*tripped
                        && forge
                        && distance(p, *switch) <= 13.
                        && line_clear(&self.layout.cover, p, *switch)
                    {
                        *hot_right = !*hot_right;
                        *tripped = true;
                        self.effect(switch.0, switch.1, 14., 18, 5);
                    }
                }
                if c.elapsed >= tell {
                    c.phase = Phase::Live;
                    c.elapsed = 0;
                }
            }
            Phase::Live if c.elapsed >= live => {
                c.phase = Phase::Recovery;
                c.elapsed = 0;
            }
            Phase::Recovery if c.elapsed >= rest => {
                e.cycle = e.cycle.wrapping_add(1);
                c.phase = Phase::Tell;
                c.elapsed = 0;
                c.shape = shape(self, e.id, e.cycle);
            }
            _ => (),
        }
        if c.phase == Phase::Live && hits(self, c) {
            self.hurt();
        }
        e.cue = Some(c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn live(r: &mut Run, at: u8) {
        for _ in 0..170 {
            if r.guardian_wave_c_trial
                .and_then(|e| e.cue)
                .is_some_and(|c| c.phase == Phase::Live && c.elapsed >= at)
            {
                return;
            }
            r.step(Input::default());
        }
        panic!("phase missing {at}");
    }
    fn walk(r: &mut Run, at: Point) {
        let step = |x: f32| if x.abs() > 2. { x.signum() as i8 } else { 0 };
        for _ in 0..155 {
            if distance(current(r), at) <= 5. {
                return;
            }
            r.step(Input {
                dx: step(at.0 - r.px),
                dy: step(at.1 - r.py),
                ..Input::default()
            });
        }
        panic!("unreachable target {at:?} at {:?}", current(r));
    }
    fn ordinary() -> GuardianDesk {
        let mut r = Run::new();
        let mut board = GuardianDesk::default();
        r.step(Input {
            confirm: true,
            ..Input::default()
        });
        for e in &mut r.enemies {
            e.hp = 0;
        }
        r.step(Input::default());
        assert!(board.recognize_ordinary_clear(&r));
        board
    }
    #[test]
    fn ids_unlocked_by_real_earlier_room_and_old_dispatcher_ids_unchanged() {
        let mut d = DeskC::default();
        let a = ordinary();
        assert_eq!(
            crate::delve::guardian_wave_b::GuardianB::from_index(7),
            Some(crate::delve::guardian_wave_b::GuardianB::Collector)
        );
        for (n, id) in GuardianC::ALL.into_iter().enumerate() {
            assert_eq!(GuardianC::from_index(8 + n as u8), Some(id));
            assert!(d.launch(GuardianDesk::default(), id).is_none());
            let mut r = d.launch(a, id).unwrap();
            assert!(!r.is_campaign());
            assert_eq!(r.layout.title, id.plan().title);
            r.step(Input {
                escape: true,
                ..Input::default()
            });
            assert_eq!(
                r.guardian_wave_c_status(),
                Some(Status::ExitTown(Finish::Withdrawn))
            );
            assert_eq!(d.claim(&r), None);
        }
        assert_eq!(
            d.menu(a, -1, true, false),
            MenuAction::Start(GuardianC::Clock)
        );
        assert_eq!(DeskC::decode("gc1:64"), None);
    }
    #[test]
    fn tether_honest_tell_then_only_side_steps_leave_anchor() {
        let mut bad = Run::from_guardian_wave_c(GuardianC::Tug);
        for _ in 0..49 {
            bad.step(Input::default());
        }
        assert_eq!(bad.hp, HP);
        live(&mut bad, 2);
        assert!(bad.hp < HP);
        let mut yes = Run::from_guardian_wave_c(GuardianC::Tug);
        yes.step(Input::default());
        walk(&mut yes, (156., 180.));
        live(&mut yes, 15);
        assert_eq!(yes.hp, HP);
    }
    #[test]
    fn heating_both_vents_is_punishing_but_hard_cover_path_works() {
        let mut bad = Run::from_guardian_wave_c(GuardianC::Kiln);
        bad.px = 148.;
        bad.py = 125.;
        live(&mut bad, 2);
        assert!(bad.hp < HP);
        let mut yes = Run::from_guardian_wave_c(GuardianC::Kiln);
        yes.px = 148.;
        yes.py = 125.;
        yes.step(Input::default());
        walk(&mut yes, (78., 126.));
        walk(&mut yes, (78., 104.));
        live(&mut yes, 60);
        assert_eq!(yes.hp, HP);
    }
    #[test]
    fn walking_along_ink_remains_at_risk_but_one_normal_lateral_move_escapes() {
        let mut bad = Run::from_guardian_wave_c(GuardianC::Ledger);
        bad.step(Input::default());
        walk(&mut bad, (192., 153.));
        live(&mut bad, 13);
        assert!(bad.hp < HP);
        let mut yes = Run::from_guardian_wave_c(GuardianC::Ledger);
        yes.step(Input::default());
        walk(&mut yes, (166., 180.));
        live(&mut yes, 15);
        assert_eq!(yes.hp, HP);
    }
    #[test]
    fn early_f_switch_flips_half_once_and_does_not_finish_the_boss() {
        let mut bad = Run::from_guardian_wave_c(GuardianC::Valve);
        bad.px = 225.;
        live(&mut bad, 6);
        assert!(bad.hp < HP);
        let mut yes = Run::from_guardian_wave_c(GuardianC::Valve);
        yes.px = 225.;
        yes.step(Input::default());
        walk(&mut yes, (237., 163.));
        for _ in 0..5 {
            yes.step(Input {
                forge: true,
                ..Input::default()
            });
        }
        let Shape::Valve {
            hot_right, tripped, ..
        } = yes.guardian_wave_c_trial.unwrap().cue.unwrap().shape
        else {
            panic!("no valve")
        };
        assert!(!hot_right && tripped);
        live(&mut yes, 7);
        assert_eq!(yes.hp, HP);
        assert_eq!(yes.guardian_wave_c_status(), Some(Status::Fighting));
    }
    #[test]
    fn shrinking_frame_has_a_physical_diagonal_reach() {
        let mut bad = Run::from_guardian_wave_c(GuardianC::Mortise);
        live(&mut bad, 23);
        assert!(bad.hp < HP);
        let mut yes = Run::from_guardian_wave_c(GuardianC::Mortise);
        yes.step(Input::default());
        walk(&mut yes, (243., 163.));
        live(&mut yes, 38);
        assert_eq!(yes.hp, HP);
    }
    #[test]
    fn clock_punishes_moving_on_beat_but_still_allows_ordinary_gun_victory() {
        let mut bad = Run::from_guardian_wave_c(GuardianC::Clock);
        live(&mut bad, 7);
        bad.step(Input {
            dx: 1,
            ..Input::default()
        });
        assert!(bad.hp < HP);
        let mut yes = Run::from_guardian_wave_c(GuardianC::Clock);
        live(&mut yes, 30);
        assert_eq!(yes.hp, HP);
        yes.enemies[0].hp = 1;
        for _ in 0..60 {
            yes.step(Input {
                ay: -1,
                fire: true,
                ..Input::default()
            });
            if yes.guardian_wave_c_status() == Some(Status::Result(Finish::DefeatedGuardian)) {
                break;
            }
        }
        assert_eq!(
            yes.guardian_wave_c_status(),
            Some(Status::Result(Finish::DefeatedGuardian))
        );
        let mut d = DeskC::default();
        assert_eq!(d.claim(&yes), Some(GuardianC::Clock));
        assert_eq!(d.claim(&yes), None);
        assert!(DeskC::decode(&d.encode()).unwrap().earned(GuardianC::Clock));
    }
}
