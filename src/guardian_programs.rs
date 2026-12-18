// SPDX-License-Identifier: GPL-3.0-only
//! Data-authored dispatcher encounters. Programs enumerate actual attacks;
//! new names alone cannot enroll a new boss.
use super::*;
use guardian_trials::{Finish, GuardianDesk, Status};
pub type Point = (f32, f32);
pub const FIRST: u16 = 14;
pub const CAP: usize = 256;
pub const PAGE: usize = 6;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Mechanic {
    Spokes,
    Sump,
    Memory,
    Brake,
    Noise,
    Airlock,
    Counterflow,
    Cantilever,
    GateLatch,
    Watchglass,
    Tension,
    GravitySeal,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Pattern {
    pub mechanic: Mechanic,
    pub tell: u8,
    pub active: u8,
    pub rest: u8,
}
#[derive(Clone, Copy)]
pub struct Program {
    pub key: u16,
    pub title: &'static str,
    pub counter: &'static str,
    pub attacks: [Pattern; 2],
    pub zone: usize,
}
const fn a(mechanic: Mechanic, tell: u8, active: u8, rest: u8) -> Pattern {
    Pattern {
        mechanic,
        tell,
        active,
        rest,
    }
}
use Mechanic::*;
pub const PROGRAMS: [Program; 12] = [
    Program {
        key: 14,
        title: "ОСЬ ЗАРИ",
        counter: "ДЕРЖИСЬ МЕЖДУ СПИЦАМИ, А НЕ НА СТАРОЙ СПИЦЕ",
        attacks: [a(Spokes, 46, 26, 58), a(Airlock, 41, 20, 60)],
        zone: 0,
    },
    Program {
        key: 15,
        title: "ЛИВНЕПРИЁМНИК",
        counter: "F У НАСОСА, ИНАЧЕ УЙДИ НА СУХОЙ БЕРЕГ",
        attacks: [a(Sump, 61, 24, 52), a(Watchglass, 42, 19, 63)],
        zone: 1,
    },
    Program {
        key: 16,
        title: "АРХИВАРИУС СЛЕДОВ",
        counter: "ПОСЛЕ ЗАПИСИ УЙДИ С БЫЛОГО МАРШРУТА ВБОК",
        attacks: [a(Memory, 61, 28, 53), a(Counterflow, 44, 21, 59)],
        zone: 2,
    },
    Program {
        key: 17,
        title: "АВАРИЙНЫЙ ТОРМОЗ",
        counter: "НЕ НАБИРАЙ ХОД К ЦЕНТРУ НА МЕТКЕ ТОРМОЗА",
        attacks: [a(Brake, 48, 20, 55), a(Tension, 43, 20, 62)],
        zone: 3,
    },
    Program {
        key: 18,
        title: "СЛУХАЧ КОТЕЛЬНОЙ",
        counter: "ПРЕКРАТИ ОГОНЬ ПЕРЕД СЛУХОВЫМ ЩЕЛЧКОМ",
        attacks: [a(Noise, 52, 24, 53), a(Spokes, 52, 23, 56)],
        zone: 1,
    },
    Program {
        key: 19,
        title: "ПОРТОВОЙ СТВОР",
        counter: "УСПЕЙ В НОВЫЙ ШЛЮЗ; ПРЕЖНИЙ НЕ УКРОЕТ",
        attacks: [a(Airlock, 54, 23, 61), a(GateLatch, 54, 30, 56)],
        zone: 0,
    },
    Program {
        key: 20,
        title: "ВОЗВРАТНИК ВОДЫ",
        counter: "ИДИ ПО ПОТОКУ НА ВТОРОЙ СТРЕЛКЕ",
        attacks: [a(Counterflow, 45, 30, 56), a(Sump, 53, 22, 57)],
        zone: 2,
    },
    Program {
        key: 21,
        title: "ВЫНОСНОЙ РЫЧАГ",
        counter: "УЙДИ С КОНЦА ДАЛЬНЕЙ БАЛКИ, БЛИЖНИЙ КРАЙ ТИХ",
        attacks: [a(Cantilever, 49, 22, 59), a(Memory, 51, 28, 55)],
        zone: 3,
    },
    Program {
        key: 22,
        title: "ЗАПОРНИК ПЕЧАТЕЙ",
        counter: "ПЕРЕСЕКИ ПОРТАЛ И ТОЛЬКО ПОТОМ ДЕРЖИ ПОЗИЦИЮ",
        attacks: [a(GateLatch, 57, 28, 58), a(Brake, 44, 23, 55)],
        zone: 0,
    },
    Program {
        key: 23,
        title: "СТЕКЛЯННЫЙ ДОЗОР",
        counter: "СОТРИ ОТРАЖЕНИЕ ЗА КАМНЕМ, НЕ ОБГОНЯЙ ЛУЧ",
        attacks: [a(Watchglass, 48, 20, 59), a(Noise, 49, 25, 53)],
        zone: 2,
    },
    Program {
        key: 24,
        title: "ЛЕБЁДКА ДАВЛЕНИЯ",
        counter: "СОКРАТИ ПЛЕЧО ТЯГИ ДО РАЗРЯДА",
        attacks: [a(Tension, 46, 31, 53), a(Cantilever, 50, 21, 60)],
        zone: 1,
    },
    Program {
        key: 25,
        title: "ТЯЖЕЛОВЕС ПЕЧАТИ",
        counter: "В ТЯЖЁЛОЙ ЗОНЕ ИДИ, НО НЕ ТРАТЬ РЫВОК",
        attacks: [a(GravitySeal, 52, 20, 58), a(Watchglass, 49, 21, 52)],
        zone: 3,
    },
];
pub fn program(key: u16) -> Option<&'static Program> {
    PROGRAMS
        .get(usize::from(key.checked_sub(FIRST)?))
        .filter(|n| n.key == key)
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Desk {
    marks: [u64; 4],
    cursor: usize,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeskAction {
    Stay,
    Locked,
    Back,
    Start(u16),
}
impl Desk {
    pub fn page(self) -> usize {
        self.cursor / PAGE
    }
    pub fn cursor(self) -> usize {
        self.cursor % PAGE
    }
    pub fn menu(
        &mut self,
        older: GuardianDesk,
        rows: i8,
        pages: i8,
        enter: bool,
        back: bool,
    ) -> DeskAction {
        if back {
            return DeskAction::Back;
        }
        self.cursor = (self.cursor as i32
            + i32::from(rows.signum())
            + PAGE as i32 * i32::from(pages.signum()))
        .rem_euclid(PROGRAMS.len() as i32) as usize;
        if !enter {
            DeskAction::Stay
        } else if !older.unlocked() {
            DeskAction::Locked
        } else {
            DeskAction::Start(PROGRAMS[self.cursor].key)
        }
    }
    pub fn has(self, key: u16) -> bool {
        program(key).is_some() && self.marks[key as usize / 64] & (1u64 << (key % 64)) != 0
    }
    pub fn launch(self, older: GuardianDesk, key: u16) -> Option<Run> {
        older
            .unlocked()
            .then(|| Run::from_guardian_program(key))
            .flatten()
    }
    pub fn claim(&mut self, r: &Run) -> Option<u16> {
        let trial = r.guardian_program?;
        if !matches!(
            trial.status,
            Status::Result(Finish::DefeatedGuardian) | Status::ExitTown(Finish::DefeatedGuardian)
        ) || self.has(trial.key)
            || usize::from(trial.key) >= CAP
            || program(trial.key).is_none()
        {
            return None;
        }
        self.marks[usize::from(trial.key) / 64] |= 1u64 << (trial.key % 64);
        Some(trial.key)
    }
    pub fn encode(self) -> String {
        format!(
            "gp1:{:016x}{:016x}{:016x}{:016x}",
            self.marks[0], self.marks[1], self.marks[2], self.marks[3]
        )
    }
    pub fn decode(s: &str) -> Option<Self> {
        let data = s.strip_prefix("gp1:")?;
        if data.len() != 64 || !data.is_ascii() {
            return None;
        }
        let mut next = Self::default();
        for i in 0..4 {
            next.marks[i] = u64::from_str_radix(&data[i * 16..i * 16 + 16], 16).ok()?;
        }
        if next.encode() != s
            || (0..CAP as u16).any(|n| {
                next.marks[n as usize / 64] & (1u64 << (n % 64)) != 0 && program(n).is_none()
            })
        {
            return None;
        }
        Some(next)
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Phase {
    Tell,
    Live,
    Rest,
}
#[derive(Clone, Copy, Debug)]
pub struct Cue {
    pub key: u16,
    pub kind: Mechanic,
    pub phase: Phase,
    pub tick: u8,
    pub point: Point,
    pub pin: Point,
    pub history: [Point; 3],
    pub marked: bool,
    pub stroke: u32,
    pub moved: Point,
}
#[derive(Clone, Copy, Debug)]
pub struct Encounter {
    pub key: u16,
    pub status: Status,
    pub cue: Option<Cue>,
    turn: usize,
}
fn p(r: &Run) -> Point {
    (r.px, r.py)
}
fn diff(a: Point, b: Point) -> Point {
    (a.0 - b.0, a.1 - b.1)
}
fn dot(a: Point, b: Point) -> f32 {
    a.0 * b.0 + a.1 * b.1
}
fn dist(a: Point, b: Point) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}
fn inside(p: Point, a: Point, r: f32) -> bool {
    dist(p, a) <= r
}
fn near_segment(p: Point, a: Point, b: Point, width: f32) -> bool {
    let ab = diff(b, a);
    let ap = diff(p, a);
    let factor = dot(ab, ap) / dot(ab, ab).max(0.01);
    (0. ..=1.).contains(&factor) && dist(p, (a.0 + factor * ab.0, a.1 + factor * ab.1)) <= width
}
fn reset_cue(r: &Run, e: &Encounter, kind: Mechanic) -> Cue {
    let point = p(r);
    let boss = (192., 90.);
    let pin = match kind {
        Spokes | Brake | Tension => boss,
        Sump => (if point.0 < 192. { 148. } else { 236. }, 157.),
        Airlock => {
            if point.0 < 192. {
                (236., 138.)
            } else {
                (146., 138.)
            }
        }
        Cantilever => {
            if point.1 < 132. {
                (192., 110.)
            } else {
                (192., 153.)
            }
        }
        GateLatch => (if point.0 < 192. { 226. } else { 157. }, 167.),
        Watchglass => {
            if point.0 < 192. {
                (228., 107.)
            } else {
                (150., 107.)
            }
        }
        _ => point,
    };
    Cue {
        key: e.key,
        kind,
        phase: Phase::Tell,
        tick: 0,
        point,
        pin,
        history: [point; 3],
        marked: false,
        stroke: r.attack_count,
        moved: (0., 0.),
    }
}
fn lock_for(kind: Mechanic, tick: u8) -> bool {
    match kind {
        Spokes => matches!(tick, 1 | 15),
        Memory => matches!(tick, 0 | 9 | 18),
        Airlock => tick == 6,
        _ => tick == 8,
    }
}
fn danger(r: &Run, c: Cue) -> bool {
    if c.phase != Phase::Live || !lock_for(c.kind, c.tick) {
        return false;
    }
    let q = p(r);
    let base = (192., 90.);
    match c.kind {
        Spokes => {
            let angle = (q.1 - base.1).atan2(q.0 - base.0);
            let dir = (c.point.1 - base.1).atan2(c.point.0 - base.0)
                + if c.tick == 15 { 0.52 } else { 0. };
            let near = ((angle - dir) * 3.).sin().abs() < 0.31;
            near && dist(q, base) > 13. && line_clear(&r.layout.cover, base, q)
        }
        Sump => !c.marked && (q.0 - 192.) * (c.point.0 - 192.) >= 0. && (q.0 - 192.).abs() > 8.,
        Memory => {
            let n = usize::from(c.tick / 9);
            inside(q, c.history[n], 17.) && line_clear(&r.layout.cover, c.history[n], q)
        }
        Brake => {
            let towards = diff(base, q);
            let speed = dot(c.moved, unit(towards.0, towards.1));
            speed > 0.85 && line_clear(&r.layout.cover, base, q)
        }
        Noise => {
            c.marked && inside(q, c.history[2], 26.) && line_clear(&r.layout.cover, c.history[2], q)
        }
        Airlock => !inside(q, c.pin, 23.),
        Counterflow => {
            let initial = if c.point.0 >= 192. { 1. } else { -1. };
            c.moved.0 * initial > 0.7
        }
        Cantilever => {
            let pivot = (if c.point.0 < 192. { 99. } else { 287. }, c.pin.1);
            let far = (384. - pivot.0, c.pin.1);
            near_segment(q, pivot, far, 12.)
                && dist(q, pivot) > 46.
                && line_clear(&r.layout.cover, pivot, q)
        }
        GateLatch => !c.marked && (q.0 - c.pin.0).abs() < 27. && q.1 > 130.,
        Watchglass => near_segment(q, c.pin, c.point, 11.) && line_clear(&r.layout.cover, c.pin, q),
        Tension => dist(q, base) > 87. && line_clear(&r.layout.cover, base, q),
        GravitySeal => r.dodge > 0 && inside(q, c.point, 47.),
    }
}
impl Run {
    pub fn from_guardian_program(key: u16) -> Option<Self> {
        let rule = program(key)?;
        let mut r = Self::from_bestiary_test(Layout {
            zone: rule.zone,
            title: rule.title,
            cover: vec![
                Rect {
                    x: 96,
                    y: 104,
                    w: 20,
                    h: 18,
                },
                Rect {
                    x: 271,
                    y: 106,
                    w: 22,
                    h: 18,
                },
            ],
            spawn: vec![(192, 90, 4)],
            boss: true,
            rest: false,
        });
        r.guardian_program = Some(Encounter {
            key,
            status: Status::Fighting,
            cue: None,
            turn: 0,
        });
        Some(r)
    }
    pub fn guardian_program_status(&self) -> Option<Status> {
        self.guardian_program.map(|p| p.status)
    }
    pub(super) fn step_guardian_program(&mut self, i: Input) -> bool {
        let Some(mut e) = self.guardian_program else {
            return false;
        };
        let spec = program(e.key).expect("known dispatcher program");
        match e.status {
            Status::ExitTown(_) => return true,
            Status::Result(end) => {
                if i.escape || i.confirm {
                    e.status = Status::ExitTown(end);
                }
            }
            Status::Fighting => {
                if i.escape {
                    e.status = Status::ExitTown(Finish::Withdrawn);
                    self.mode = Mode::Dead;
                } else {
                    let old = p(self);
                    self.fight(i);
                    let shape = spec.attacks[e.turn % 2];
                    let mut cue = e.cue.unwrap_or_else(|| reset_cue(self, &e, shape.mechanic));
                    if e.cue.is_some() {
                        cue.tick += 1;
                    }
                    cue.moved = diff(p(self), old);
                    match cue.phase {
                        Phase::Tell => {
                            match cue.kind {
                                Memory if matches!(cue.tick, 12 | 27 | 42) => {
                                    let index = match cue.tick {
                                        12 => 0,
                                        27 => 1,
                                        _ => 2,
                                    };
                                    cue.history[index] = p(self);
                                }
                                Sump if i.forge
                                    && cue.tick < 39
                                    && inside(p(self), cue.pin, 14.) =>
                                {
                                    cue.marked = true
                                }
                                Noise if self.attack_count > cue.stroke => {
                                    cue.stroke = self.attack_count;
                                    cue.marked = true;
                                    cue.history[2] = p(self);
                                }
                                GateLatch
                                    if (old.0 - cue.pin.0) * (self.px - cue.pin.0) <= 0.
                                        && self.py >= 149.
                                        && (self.px - old.0).abs() > 1. =>
                                {
                                    cue.marked = true
                                }
                                _ => (),
                            }
                            if cue.tick >= shape.tell {
                                cue.phase = Phase::Live;
                                cue.tick = 0;
                            }
                        }
                        Phase::Live if cue.tick >= shape.active => {
                            cue.phase = Phase::Rest;
                            cue.tick = 0;
                        }
                        Phase::Rest if cue.tick >= shape.rest => {
                            e.turn = e.turn.wrapping_add(1);
                            cue = reset_cue(self, &e, spec.attacks[e.turn % 2].mechanic);
                        }
                        _ => (),
                    }
                    if self.enemies.iter().all(|n| n.hp <= 0) {
                        e.status = Status::Result(Finish::DefeatedGuardian);
                        self.mode = Mode::Won;
                    } else {
                        if danger(self, cue) {
                            self.hurt();
                        }
                        if self.hp == 0 {
                            e.status = Status::ExitTown(Finish::DefeatedHero);
                            self.mode = Mode::Dead;
                        }
                    }
                    e.cue = Some(cue);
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
        self.guardian_program = Some(e);
        true
    }
}
