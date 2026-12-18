// SPDX-License-Identifier: GPL-3.0-only
//! Data-authored dispatcher encounters. Programs enumerate actual attacks;
//! new names alone cannot enroll a new boss.
use super::*;
use guardian_trials::{Finish, GuardianDesk, Status};
#[path = "guardian_protocols.rs"]
mod guardian_protocols;
pub use guardian_protocols::{EXTENDED, PROTOCOLS, Protocol, Seal, protocol};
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
    Orientation,
    TwoFuses,
    Dwell,
    Baffle,
    WeaponScan,
    HaulTether,
    SteppingStones,
    BlueShift,
}
impl Mechanic {
    pub fn label(self) -> &'static str {
        match self {
            Self::Spokes => "СПИЦЫ",
            Self::Sump => "НАСОС",
            Self::Memory => "ЭХО",
            Self::Brake => "ТОРМОЗ",
            Self::Noise => "ТИШИНА",
            Self::Airlock => "ШЛЮЗ",
            Self::Counterflow => "ПОТОК",
            Self::Cantilever => "БАЛКА",
            Self::GateLatch => "ЗАСОВ",
            Self::Watchglass => "ЛУЧ",
            Self::Tension => "НАТЯГ",
            Self::GravitySeal => "ТЯЖЕСТЬ",
            Self::Orientation => "КОНТАКТ",
            Self::TwoFuses => "ДВА ПРЕДОХР.",
            Self::Dwell => "ПЛИТА",
            Self::Baffle => "ЭКРАН",
            Self::WeaponScan => "ОБМЕН",
            Self::HaulTether => "КАНАТ",
            Self::SteppingStones => "ДВЕ ПЛИТЫ",
            Self::BlueShift => "СИНИЙ ШОВ",
        }
    }
    pub fn instruction(self) -> &'static str {
        match self {
            Self::Spokes => "ШАГНИ МЕЖДУ СПИЦАМИ",
            Self::Sump => "F У НАСОСА ИЛИ НА СУХОЙ БЕРЕГ",
            Self::Memory => "СОЙДИ С ПРОШЛЫХ ТОЧЕК",
            Self::Brake => "НЕ БЕГИ К ЦЕНТРУ НА УДАРЕ",
            Self::Noise => "НЕ СТРЕЛЯЙ ПЕРЕД ЩЕЛЧКОМ",
            Self::Airlock => "ВСТАНЬ В СВЕТЛОЕ КОЛЬЦО",
            Self::Counterflow => "ИДИ ПО СТРЕЛКАМ",
            Self::Cantilever => "ПОКИНЬ ПОЛОСУ ДАЛЬНЕЙ БАЛКИ",
            Self::GateLatch => "ПЕРЕСЕКИ ВЕРТИКАЛЬНУЮ ЧЕРТУ",
            Self::Watchglass => "УЙДИ С ЛУЧА ИЛИ ЗА КАМЕНЬ",
            Self::Tension => "СОКРАТИ ДИСТАНЦИЮ ДО БОССА",
            Self::GravitySeal => "В КРУГЕ ИДИ, НО НЕ РЫВКОМ",
            Self::Orientation => "СМОТРИ НА КОНТАКТ, ДАЖЕ ЕСЛИ УХОДИШЬ",
            Self::TwoFuses => "F У ДВУХ ПРЕДОХРАНИТЕЛЕЙ ПО ПОРЯДКУ",
            Self::Dwell => "ПОСТОЙ НА ПЛИТЕ, НЕ ПРОСТО ПРОБЕГИ",
            Self::Baffle => "ПОПАДИ ИЗ ПУШКИ В ТЁМНУЮ КНОПКУ",
            Self::WeaponScan => "TAB СМЕНИ СНАРЯЖЕНИЕ ДО ПРОВЕРКИ",
            Self::HaulTether => "РАЗМОТАЙ КАНАТ, УХОДЯ ОТ КРЮКА",
            Self::SteppingStones => "ДВА ИМПУЛЬСА: ПЛИТЫ НЕ В ОДНОМ МЕСТЕ",
            Self::BlueShift => "ПРОСКОЧИ СИНИЙ ШОВ ИМЕННО РЫВКОМ",
        }
    }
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
pub const PROGRAMS: [Program; 20] = [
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
    Program {
        key: 26,
        title: "НАВОДЧИК ЗЕРКАЛА",
        counter: "ЦЕЛЬСЯ В КОНТАКТ, НЕ В БОССА",
        attacks: [a(Orientation, 64, 60, 55), a(Spokes, 58, 32, 63)],
        zone: 2,
    },
    Program {
        key: 27,
        title: "ПРЕДОХРАНИТЕЛЬ",
        counter: "ПОРЯДОК КОНТАКТОВ 1, ЗАТЕМ 2",
        attacks: [a(TwoFuses, 64, 60, 55), a(Noise, 58, 32, 63)],
        zone: 1,
    },
    Program {
        key: 28,
        title: "ДЕЖУРНЫЙ ПОДЪЁМНИКА",
        counter: "НА ПЛИТЕ НУЖНО ЗАДЕРЖАТЬСЯ",
        attacks: [a(Dwell, 64, 60, 55), a(GravitySeal, 58, 32, 63)],
        zone: 0,
    },
    Program {
        key: 29,
        title: "СТРЕЛОЧНЫЙ БАРЬЕР",
        counter: "ПОГАСИ КЛАПАН ПРЯМЫМ ПОПАДАНИЕМ",
        attacks: [a(Baffle, 64, 60, 55), a(Counterflow, 58, 32, 63)],
        zone: 3,
    },
    Program {
        key: 30,
        title: "РЕВИЗОР РЕЗЕРВА",
        counter: "ПЕРЕКЛЮЧИ ОРУЖИЕ ДО СЪЁМА ПОКАЗАНИЙ",
        attacks: [a(WeaponScan, 64, 60, 55), a(Memory, 58, 32, 63)],
        zone: 2,
    },
    Program {
        key: 31,
        title: "ЛЕБЁДЧИК КРЮКА",
        counter: "ОТОЙДИ ОТ КРЮКА И УДЕРЖИ ДИСТАНЦИЮ",
        attacks: [a(HaulTether, 64, 60, 55), a(GateLatch, 58, 32, 63)],
        zone: 0,
    },
    Program {
        key: 32,
        title: "КАМЕНЩИК ТОКА",
        counter: "ПЕРЕХОДИ НА НОВУЮ ПЛИТУ ПОСЛЕ ПУЛЬСА",
        attacks: [a(SteppingStones, 64, 60, 55), a(Tension, 58, 32, 63)],
        zone: 1,
    },
    Program {
        key: 33,
        title: "РЕЛЬСОВОЙ СПРИНТЕР",
        counter: "ПЕРЕСЕКИ ШОВ ИМЕННО В РЫВКЕ",
        attacks: [a(BlueShift, 64, 60, 55), a(Cantilever, 58, 32, 63)],
        zone: 3,
    },
];
pub fn program(key: u16) -> Option<&'static Program> {
    PROGRAMS
        .get(usize::from(key.checked_sub(FIRST)?))
        .filter(|n| n.key == key)
        .or_else(|| protocol(key).map(|p| &p.leading))
}
pub fn catalog() -> impl Iterator<Item = &'static Program> {
    PROGRAMS
        .iter()
        .chain(PROTOCOLS.iter().chain(EXTENDED.iter()).map(|p| &p.leading))
}
pub const COUNT: usize = PROGRAMS.len() + PROTOCOLS.len() + EXTENDED.len();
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
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Jump {
    First,
    Last,
    PreviousPage,
    NextPage,
}
impl Desk {
    pub fn selected(self) -> u16 {
        FIRST + self.cursor as u16
    }
    pub fn jump(&mut self, how: Jump) {
        self.cursor = match how {
            Jump::First => 0,
            Jump::Last => COUNT - 1,
            Jump::PreviousPage => self.cursor.saturating_sub(PAGE),
            Jump::NextPage => (self.cursor + PAGE).min(COUNT - 1),
        };
    }
    pub fn page(self) -> usize {
        self.cursor / PAGE
    }
    pub fn visual_cursor(mut self, source: Self) -> Self {
        self.cursor = source.cursor;
        self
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
        .rem_euclid(COUNT as i32) as usize;
        if !enter {
            DeskAction::Stay
        } else if !older.unlocked() {
            DeskAction::Locked
        } else {
            DeskAction::Start(self.selected())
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
    pub progress: u8,
    pub item: usize,
}
#[derive(Clone, Copy, Debug)]
pub struct Encounter {
    pub key: u16,
    pub status: Status,
    pub cue: Option<Cue>,
    turn: usize,
    pub sealed: bool,
    clean: u8,
    failed: bool,
    rest_contact: u8,
    rest_item: usize,
}
impl Encounter {
    pub fn protocol_progress(self) -> Option<(usize, usize, u8)> {
        protocol(self.key).map(|q| (q.stages(), self.turn % q.stages(), self.clean))
    }
    pub fn lock_ready(self) -> bool {
        self.sealed
            && self.clean == protocol(self.key).map_or(3, |q| q.mask())
            && !self.failed
            && self.cue.is_some_and(|c| c.phase == Phase::Rest)
    }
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
        Orientation => (246., 139.),
        TwoFuses => (157., 154.),
        Dwell => (213., 154.),
        Baffle => (223., 134.),
        HaulTether => (
            point.0 + if point.0 < 192. { 25. } else { -25. },
            point.1 - 20.,
        ),
        SteppingStones => (151., 150.),
        BlueShift => (207., 166.),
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
        progress: 0,
        item: r.active_gun_id(),
    }
}
fn lock_for(kind: Mechanic, tick: u8) -> bool {
    match kind {
        Spokes => matches!(tick, 1 | 15),
        Memory => matches!(tick, 0 | 9 | 18),
        SteppingStones => matches!(tick, 7 | 52),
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
        Sump => {
            !c.marked
                && if c.point.0 >= 192. {
                    q.0 > 200.
                } else {
                    q.0 < 184.
                }
        }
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
        Orientation => {
            let v = diff(c.pin, q);
            dot(r.aim, unit(v.0, v.1)) < 0.72
        }
        TwoFuses => c.progress < 2 && line_clear(&r.layout.cover, base, q),
        Dwell => !c.marked,
        Baffle => !c.marked && line_clear(&r.layout.cover, c.pin, q),
        WeaponScan => r.active_gun_id() == c.item,
        HaulTether => !c.marked || dist(q, c.pin) < 52.,
        SteppingStones => !inside(q, if c.tick == 7 { c.pin } else { (224., 136.) }, 19.),
        BlueShift => !c.marked && (q.0 - c.pin.0).abs() < 53.,
    }
}
fn program_cover(geometry: u8) -> Vec<Rect> {
    let rect = |x, y, w, h| Rect { x, y, w, h };
    if geometry == 0 {
        return vec![rect(96, 104, 20, 18), rect(271, 106, 22, 18)];
    }
    let profile = u32::from(geometry.min(11));
    let u = (profile % 4) as i32;
    let v = (profile / 4) as i32;
    let mut cover = vec![
        rect(72 + 8 * u, 91 + v * 11, 14 + u * 2, 18 + v * 5),
        rect(276 + u * 11, 101 + v * 6, 18 + v * 3, 12 + u * 2),
    ];
    if geometry % 2 == 0 {
        cover.push(rect(106 + u * 5, 160, v * 4 + 12, 12));
    }
    if geometry % 3 == 0 {
        cover.push(rect(258 + v * 8, 151, 12 + u * 4, 20));
    }
    cover
}
impl Run {
    pub fn from_guardian_program(key: u16) -> Option<Self> {
        let rule = program(key)?;
        let mut r = Self::from_bestiary_test(Layout {
            zone: rule.zone,
            title: rule.title,
            cover: program_cover(protocol(key).map_or(0, |q| q.geometry)),
            spawn: vec![(192, 90, 4)],
            boss: true,
            rest: false,
        });
        r.guardian_program = Some(Encounter {
            key,
            status: Status::Fighting,
            cue: None,
            turn: 0,
            sealed: protocol(key).is_some(),
            clean: 0,
            failed: false,
            rest_contact: 0,
            rest_item: 0,
        });
        Some(r)
    }
    pub fn guardian_program_status(&self) -> Option<Status> {
        self.guardian_program.map(|p| p.status)
    }
    pub(super) fn guardian_program_immune(&self, index: usize) -> bool {
        index == 0 && self.guardian_program.is_some_and(|e| e.sealed)
    }
    pub(super) fn guardian_program_relay(&mut self, shot: &Shot, to: Point) -> bool {
        if shot.hostile || shot.subshot {
            return false;
        }
        let Some(e) = &mut self.guardian_program else {
            return false;
        };
        let Some(c) = &mut e.cue else {
            return false;
        };
        if c.kind != Baffle
            || c.phase != Phase::Tell
            || c.marked
            || !inside(to, c.pin, 8.)
            || !line_clear(&self.layout.cover, (shot.x, shot.y), c.pin)
        {
            return false;
        }
        c.marked = true;
        true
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
                    // The relay can be struck by actual movement of a shot
                    // inside fight(), prior to the phase bookkeeping below.
                    e.cue = self.guardian_program.and_then(|live| live.cue);
                    let proto = protocol(e.key);
                    let shape = proto.map_or(spec.attacks[e.turn % 2], |q| q.pattern(e.turn));
                    let stage = e.turn % proto.map_or(2, |q| q.stages());
                    let mask = proto.map_or(3, |q| q.mask());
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
                                TwoFuses if i.forge && cue.progress < 2 => {
                                    let nodes = [cue.pin, (227., 151.)];
                                    if let Some(n) =
                                        nodes.into_iter().position(|q| inside(p(self), q, 13.))
                                    {
                                        cue.progress = if n == usize::from(cue.progress) {
                                            (cue.progress + 1).min(2)
                                        } else if n == 0 {
                                            1
                                        } else {
                                            0
                                        };
                                    }
                                }
                                Dwell => {
                                    if inside(p(self), cue.pin, 15.) {
                                        cue.progress = cue.progress.saturating_add(1);
                                    } else if !cue.marked {
                                        cue.progress = 0;
                                    }
                                    cue.marked |= cue.progress >= 18;
                                }
                                HaulTether => {
                                    if dist(p(self), cue.pin) >= 54. {
                                        cue.progress = cue.progress.saturating_add(1);
                                    } else if !cue.marked {
                                        cue.progress = 0;
                                    }
                                    cue.marked |= cue.progress >= 8;
                                }
                                BlueShift
                                    if self.dodge > 0
                                        && (old.0 - cue.pin.0) * (self.px - cue.pin.0) <= 0.
                                        && (self.py - cue.pin.1).abs() <= 25. =>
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
                            e.rest_item = self.active_gun_id();
                            if !e.failed {
                                e.clean |= 1 << stage;
                                if e.clean == mask
                                    && protocol(e.key).is_some_and(|q| q.seal == Seal::Sequence)
                                {
                                    e.sealed = false;
                                }
                            }
                        }
                        Phase::Rest => {
                            if !e.failed
                                && e.sealed
                                && e.clean == mask
                                && let Some(q) = protocol(e.key)
                            {
                                let v = diff(q.lock, p(self));
                                let action = match q.seal {
                                    Seal::Sequence => true,
                                    Seal::Brace => {
                                        if inside(p(self), q.lock, 15.) && dist(old, p(self)) < 0.75
                                        {
                                            e.rest_contact = e.rest_contact.saturating_add(1);
                                        } else {
                                            e.rest_contact = 0;
                                        }
                                        e.rest_contact >= 12
                                    }
                                    Seal::Bond => {
                                        i.forge
                                            && inside(p(self), q.lock, 14.)
                                            && line_clear(&self.layout.cover, p(self), q.lock)
                                    }
                                    Seal::Swap => self.active_gun_id() != e.rest_item,
                                    Seal::Withdraw => dist(p(self), q.lock) >= 44.,
                                    Seal::Aim => {
                                        dot(self.aim, unit(v.0, v.1)) > 0.87
                                            && dist(p(self), q.lock) <= 70.
                                    }
                                };
                                if action {
                                    e.sealed = false;
                                    self.effect(q.lock.0, q.lock.1, 19., 21, 5);
                                }
                            }
                            if cue.tick >= shape.rest {
                                // The player learns the same failed phase again.
                                if !e.sealed || !e.failed {
                                    e.turn = e.turn.wrapping_add(1);
                                }
                                e.failed = false;
                                e.rest_contact = 0;
                                cue = reset_cue(
                                    self,
                                    &e,
                                    proto
                                        .map_or(spec.attacks[e.turn % 2], |q| q.pattern(e.turn))
                                        .mechanic,
                                );
                            }
                        }
                        _ => (),
                    }
                    if self.enemies.iter().all(|n| n.hp <= 0) {
                        e.status = Status::Result(Finish::DefeatedGuardian);
                        self.mode = Mode::Won;
                    } else {
                        if danger(self, cue) {
                            e.failed = true;
                            if cue.kind == GravitySeal {
                                self.dodge = 0;
                            }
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

#[cfg(test)]
mod tests {
    use super::*;
    fn trial(key: u16, start: Point) -> Run {
        let mut r = Run::from_guardian_program(key).unwrap();
        (r.px, r.py) = start;
        r.auto_aim = false;
        r.hero_guard_ready = false;
        r
    }
    fn drive(r: &mut Run, dx: i8, dy: i8, fire: bool, dodge: bool) {
        r.step(Input {
            dx,
            dy,
            ax: 0,
            ay: -1,
            fire,
            dodge,
            ..Input::default()
        });
    }
    fn until(r: &mut Run, phase: Phase, tick: u8) {
        for _ in 0..235 {
            if r.guardian_program
                .unwrap()
                .cue
                .is_some_and(|c| c.phase == phase && c.tick >= tick)
            {
                return;
            }
            drive(r, 0, 0, false, false);
        }
        panic!(
            "no expected phase on program {}",
            r.guardian_program.unwrap().key
        );
    }
    fn walk(r: &mut Run, target: Point) {
        for _ in 0..130 {
            let d = diff(target, p(r));
            if dist(p(r), target) < 5. {
                return;
            }
            let key = |v: f32| if v.abs() > 2. { v.signum() as i8 } else { 0 };
            drive(r, key(d.0), key(d.1), false, false);
        }
        panic!("counter path blocked to {target:?}");
    }
    #[test]
    fn stable_ids_complete_legal_pages_and_actual_program_not_early_damage() {
        let mut existing = std::collections::HashSet::new();
        for (i, s) in PROGRAMS.iter().enumerate() {
            assert_eq!(usize::from(s.key), usize::from(FIRST) + i);
            assert!(existing.insert(s.attacks[0].mechanic));
            assert_ne!(s.attacks[0].mechanic, s.attacks[1].mechanic);
            let mut r = trial(s.key, (192., 180.));
            until(&mut r, Phase::Tell, s.attacks[0].tell - 2);
            assert_eq!(r.hp, HP);
            assert!(!r.is_campaign());
        }
        let mut menu = Desk::default();
        assert_eq!(
            menu.menu(GuardianDesk::default(), 0, 1, true, false),
            DeskAction::Locked
        );
        let mut older = GuardianDesk::default();
        older.recognize_prior_clear(true);
        assert_eq!(menu.page(), 1);
        assert_eq!(menu.menu(older, -1, 0, true, false), DeskAction::Start(19));
    }
    #[test]
    fn spokes_leave_gaps_between_actual_locked_angles() {
        let mut fail = trial(14, (192., 180.));
        until(&mut fail, Phase::Live, 17);
        assert!(fail.hp < HP);
        let mut pass = trial(14, (192., 180.));
        drive(&mut pass, 0, 0, false, false);
        walk(&mut pass, (171., 180.));
        until(&mut pass, Phase::Live, 20);
        assert_eq!(pass.hp, HP);
    }
    #[test]
    fn sump_pump_on_tell_saves_wet_side_but_not_unattended_bank() {
        let mut fail = trial(15, (225., 180.));
        until(&mut fail, Phase::Live, 9);
        assert!(fail.hp < HP);
        let mut pass = trial(15, (225., 180.));
        drive(&mut pass, 0, 0, false, false);
        walk(&mut pass, (236., 157.));
        pass.step(Input {
            forge: true,
            ..Input::default()
        });
        until(&mut pass, Phase::Live, 9);
        assert_eq!(pass.hp, HP);
    }
    #[test]
    fn archivist_only_hits_historical_waypoints() {
        let mut fail = trial(16, (193., 180.));
        until(&mut fail, Phase::Live, 20);
        assert!(fail.hp < HP);
        let mut pass = trial(16, (193., 180.));
        until(&mut pass, Phase::Tell, 43);
        walk(&mut pass, (157., 180.));
        until(&mut pass, Phase::Live, 20);
        assert_eq!(pass.hp, HP);
    }
    #[test]
    fn brake_punishes_late_move_inward_but_stationary_recovers() {
        let mut fail = trial(17, (192., 180.));
        until(&mut fail, Phase::Live, 7);
        drive(&mut fail, 0, -1, false, false);
        assert!(fail.hp < HP);
        let mut pass = trial(17, (192., 180.));
        until(&mut pass, Phase::Live, 9);
        assert_eq!(pass.hp, HP);
    }
    #[test]
    fn noise_tracks_actual_primary_attack_not_pressing_direction() {
        let mut fail = trial(18, (192., 180.));
        until(&mut fail, Phase::Tell, 11);
        drive(&mut fail, 0, 0, true, false);
        until(&mut fail, Phase::Live, 9);
        assert!(fail.hp < HP);
        let mut pass = trial(18, (192., 180.));
        until(&mut pass, Phase::Live, 9);
        assert_eq!(pass.hp, HP);
    }
    #[test]
    fn airlock_has_walkable_new_safe_chamber() {
        let mut fail = trial(19, (192., 180.));
        until(&mut fail, Phase::Live, 7);
        assert!(fail.hp < HP);
        let mut pass = trial(19, (192., 180.));
        drive(&mut pass, 0, 0, false, false);
        walk(&mut pass, (146., 138.));
        until(&mut pass, Phase::Live, 8);
        assert_eq!(pass.hp, HP);
    }
    #[test]
    fn same_tick_motion_opposes_or_honors_counterflow() {
        let mut fail = trial(20, (215., 180.));
        until(&mut fail, Phase::Live, 7);
        drive(&mut fail, 1, 0, false, false);
        assert!(fail.hp < HP);
        let mut pass = trial(20, (215., 180.));
        until(&mut pass, Phase::Live, 7);
        drive(&mut pass, -1, 0, false, false);
        assert_eq!(pass.hp, HP);
    }
    #[test]
    fn cantilever_carves_strip_not_circle() {
        let mut fail = trial(21, (201., 152.));
        until(&mut fail, Phase::Live, 9);
        assert!(fail.hp < HP);
        let mut pass = trial(21, (201., 152.));
        drive(&mut pass, 0, 0, false, false);
        walk(&mut pass, (201., 178.));
        until(&mut pass, Phase::Live, 9);
        assert_eq!(pass.hp, HP);
    }
    #[test]
    fn latch_window_witnesses_real_crossing() {
        let mut fail = trial(22, (192., 180.));
        drive(&mut fail, 0, 0, false, false);
        walk(&mut fail, (169., 180.));
        until(&mut fail, Phase::Live, 9);
        assert!(fail.hp < HP);
        let mut pass = trial(22, (192., 180.));
        drive(&mut pass, 0, 0, false, false);
        walk(&mut pass, (148., 180.));
        walk(&mut pass, (172., 180.));
        until(&mut pass, Phase::Live, 9);
        assert_eq!(pass.hp, HP);
    }
    #[test]
    fn watchglass_holds_painted_line_visible_from_reflector() {
        let mut fail = trial(23, (192., 180.));
        until(&mut fail, Phase::Live, 9);
        assert!(fail.hp < HP);
        let mut pass = trial(23, (192., 180.));
        drive(&mut pass, 0, 0, false, false);
        walk(&mut pass, (228., 180.));
        until(&mut pass, Phase::Live, 9);
        assert_eq!(pass.hp, HP);
    }
    #[test]
    fn tension_counterintuitively_rewards_closing_distance() {
        let mut fail = trial(24, (192., 181.));
        until(&mut fail, Phase::Live, 9);
        assert!(fail.hp < HP);
        let mut pass = trial(24, (192., 181.));
        drive(&mut pass, 0, 0, false, false);
        walk(&mut pass, (192., 156.));
        until(&mut pass, Phase::Live, 9);
        assert_eq!(pass.hp, HP);
    }
    #[test]
    fn gravity_checks_actual_dodge_state_before_shared_invulnerability_and_has_stationary_counter()
    {
        let mut fail = trial(25, (192., 180.));
        until(&mut fail, Phase::Live, 7);
        drive(&mut fail, 1, 0, false, true);
        // A dodge is already immune to direct contact; the seal cancels its
        // sprint on the marked beat before a second hit is applied.
        assert_eq!(fail.dodge, 0);
        assert!(fail.hp < HP);
        let mut pass = trial(25, (192., 180.));
        until(&mut pass, Phase::Live, 9);
        assert_eq!(pass.hp, HP);
    }
    #[test]
    fn mirror_orientation_is_real_aim_not_body_position() {
        let mut bad = trial(26, (192., 180.));
        until(&mut bad, Phase::Live, 9);
        assert!(bad.hp < HP);
        let mut yes = trial(26, (192., 180.));
        until(&mut yes, Phase::Live, 7);
        yes.step(Input {
            ax: 1,
            ay: -1,
            ..Input::default()
        });
        assert_eq!(yes.hp, HP);
    }
    #[test]
    fn fusebox_order_cannot_be_faked_by_repeating_same_plate() {
        let mut bad = trial(27, (192., 180.));
        drive(&mut bad, 0, 0, false, false);
        walk(&mut bad, (227., 151.));
        for _ in 0..3 {
            bad.step(Input {
                forge: true,
                ..Input::default()
            });
        }
        until(&mut bad, Phase::Live, 9);
        assert!(bad.hp < HP);
        let mut yes = trial(27, (192., 173.));
        drive(&mut yes, 0, 0, false, false);
        for at in [(157., 154.), (227., 151.)] {
            walk(&mut yes, at);
            yes.step(Input {
                forge: true,
                ..Input::default()
            });
        }
        until(&mut yes, Phase::Live, 9);
        assert_eq!(yes.hp, HP);
    }
    #[test]
    fn platform_requires_sustained_weight_not_brief_contact() {
        let mut bad = trial(28, (192., 180.));
        until(&mut bad, Phase::Tell, 55);
        walk(&mut bad, (213., 154.));
        until(&mut bad, Phase::Live, 9);
        assert!(bad.hp < HP);
        let mut yes = trial(28, (192., 180.));
        drive(&mut yes, 0, 0, false, false);
        walk(&mut yes, (213., 154.));
        until(&mut yes, Phase::Live, 9);
        assert_eq!(yes.hp, HP);
    }
    #[test]
    fn baffle_uses_real_primary_bullet_contact_not_hold_attack() {
        let mut bad = trial(29, (199., 180.));
        drive(&mut bad, 0, 0, false, false);
        for _ in 0..42 {
            drive(&mut bad, 0, 0, true, false);
        }
        until(&mut bad, Phase::Live, 9);
        assert!(bad.hp < HP);
        let mut yes = trial(29, (199., 180.));
        drive(&mut yes, 0, 0, false, false);
        walk(&mut yes, (223., 180.));
        for _ in 0..35 {
            drive(&mut yes, 0, 0, true, false);
        }
        assert!(yes.guardian_program.unwrap().cue.unwrap().marked);
        until(&mut yes, Phase::Live, 9);
        assert_eq!(yes.hp, HP);
    }
    #[test]
    fn scanner_reads_a_real_carried_weapon_change() {
        let mut bad = trial(30, (192., 180.));
        until(&mut bad, Phase::Live, 9);
        assert!(bad.hp < HP);
        let mut yes = trial(30, (192., 180.));
        drive(&mut yes, 0, 0, false, false);
        let equip = yes.active_gun_id();
        yes.step(Input {
            weapon_shift: 1,
            ..Input::default()
        });
        assert_ne!(equip, yes.active_gun_id());
        until(&mut yes, Phase::Live, 9);
        assert_eq!(yes.hp, HP);
    }
    #[test]
    fn haul_requires_distance_without_returning_before_release() {
        let mut bad = trial(31, (192., 180.));
        until(&mut bad, Phase::Live, 9);
        assert!(bad.hp < HP);
        let mut yes = trial(31, (192., 180.));
        drive(&mut yes, 0, 0, false, false);
        walk(&mut yes, (233., 180.));
        until(&mut yes, Phase::Live, 9);
        assert_eq!(yes.hp, HP);
    }
    #[test]
    fn two_stones_require_switching_between_distinct_impacts() {
        let mut bad = trial(32, (192., 180.));
        drive(&mut bad, 0, 0, false, false);
        walk(&mut bad, (151., 150.));
        until(&mut bad, Phase::Live, 54);
        assert!(bad.hp < HP);
        let mut yes = trial(32, (192., 180.));
        drive(&mut yes, 0, 0, false, false);
        walk(&mut yes, (151., 150.));
        until(&mut yes, Phase::Live, 8);
        walk(&mut yes, (224., 136.));
        until(&mut yes, Phase::Live, 54);
        assert_eq!(yes.hp, HP);
    }
    #[test]
    fn blue_seam_requires_actual_dash_crossing_not_normal_walking() {
        for dash in [false, true] {
            let mut r = trial(33, (192., 166.));
            drive(&mut r, 0, 0, false, false);
            if dash {
                drive(&mut r, 1, 0, false, true);
                for _ in 0..5 {
                    drive(&mut r, 1, 0, false, false);
                }
            } else {
                walk(&mut r, (218., 166.));
            }
            until(&mut r, Phase::Live, 9);
            assert_eq!(r.hp == HP, dash);
        }
    }
    #[test]
    fn genuine_ballistics_can_end_program_and_credit_once() {
        let mut r = trial(23, (192., 182.));
        r.enemies[0].hp = 1;
        for _ in 0..75 {
            drive(&mut r, 0, 0, true, false);
            if r.mode == Mode::Won {
                break;
            }
        }
        assert_eq!(
            r.guardian_program_status(),
            Some(Status::Result(Finish::DefeatedGuardian))
        );
        let mut d = Desk::default();
        assert_eq!(d.claim(&r), Some(23));
        assert_eq!(d.claim(&r), None);
        assert!(Desk::decode(&d.encode()).unwrap().has(23));
        assert!(
            Desk::decode("gp1:0000000000000001000000000000000000000000000000000000000000000000")
                .is_none()
        );
    }
}

#[cfg(test)]
mod protocol_acceptance {
    use super::*;

    fn towards(from: Point, to: Point, r: f32) -> (i8, i8) {
        let delta = diff(to, from);
        if dist(from, to) <= r {
            return (0, 0);
        }
        let yaw = delta.1.atan2(delta.0);
        let a = (yaw / (std::f32::consts::PI / 4.)).round() * (std::f32::consts::PI / 4.);
        (a.cos().round() as i8, a.sin().round() as i8)
    }

    fn try_unlock(r: &mut Run, s: &Protocol) {
        for _ in 0..1300 {
            let e = r.guardian_program.unwrap();
            if !e.sealed {
                return;
            }
            let mut i = Input::default();
            if let Some(c) = e.cue {
                let here = p(r);
                match c.phase {
                    Phase::Tell | Phase::Live => match c.kind {
                        Noise | Brake | Counterflow => (),
                        WeaponScan if r.active_gun_id() == c.item => i.weapon_shift = 1,
                        WeaponScan => (),
                        Orientation => {
                            (i.ax, i.ay) = towards(here, c.pin, 0.5);
                        }
                        Airlock | Dwell => {
                            (i.dx, i.dy) = towards(here, c.pin, 8.);
                        }
                        Sump => {
                            let other = (if c.point.0 >= 192. { 166. } else { 222. }, here.1);
                            (i.dx, i.dy) = towards(here, other, 9.);
                        }
                        Tension => {
                            (i.dx, i.dy) = towards(here, (192., 146.), 7.);
                        }
                        Memory if c.phase == Phase::Tell && c.tick >= 44 => {
                            let goal = (
                                if c.history[2].0 >= 192. { 147. } else { 235. },
                                c.history[2].1,
                            );
                            (i.dx, i.dy) = towards(here, goal, 8.);
                        }
                        Memory => (),
                        BlueShift => {
                            if !c.marked {
                                let door = (c.pin.0 - 16., c.pin.1);
                                if c.phase == Phase::Tell && dist(here, door) < 7. || r.dodge > 0 {
                                    i.dx = 1;
                                    i.dodge = true;
                                } else {
                                    (i.dx, i.dy) = towards(here, door, 6.);
                                }
                            }
                        }
                        Baffle => {
                            let bore = (c.pin.0, c.pin.1 + 48.);
                            (i.dx, i.dy) = towards(here, bore, 5.);
                            if dist(here, bore) < 6. && !c.marked {
                                i.ay = -1;
                                i.fire = true;
                            }
                        }
                        TwoFuses => {
                            if c.progress < 2 {
                                let node = if c.progress == 0 { c.pin } else { (227., 151.) };
                                (i.dx, i.dy) = towards(here, node, 8.);
                                i.forge = dist(here, node) <= 12.;
                            }
                        }
                        HaulTether => {
                            let side = if c.pin.0 > c.point.0 { -1. } else { 1. };
                            let x = (c.point.0 + side * 62.).clamp(25., 356.);
                            (i.dx, i.dy) = towards(here, (x, 179.), 7.);
                        }
                        SteppingStones => {
                            let next = if c.phase == Phase::Live && c.tick >= 8 {
                                (224., 136.)
                            } else {
                                c.pin
                            };
                            (i.dx, i.dy) = towards(here, next, 6.);
                        }
                        other => panic!("no keyboard counter fixture for {:?}", other),
                    },
                    Phase::Rest if e.clean == s.mask() && !e.failed => match s.seal {
                        Seal::Sequence => (),
                        Seal::Brace | Seal::Bond => {
                            (i.dx, i.dy) = towards(here, s.lock, 9.);
                            i.forge = s.seal == Seal::Bond && dist(here, s.lock) < 13.;
                        }
                        Seal::Swap => i.weapon_shift = 1,
                        Seal::Withdraw => {
                            let q = (
                                if s.lock.0 >= 192. {
                                    s.lock.0 - 60.
                                } else {
                                    s.lock.0 + 60.
                                },
                                here.1,
                            );
                            (i.dx, i.dy) = towards(here, q, 3.);
                        }
                        Seal::Aim => {
                            if dist(here, s.lock) > 57. {
                                (i.dx, i.dy) = towards(here, s.lock, 50.);
                            }
                            (i.ax, i.ay) = towards(here, s.lock, 0.5);
                        }
                    },
                    // Make rest harmless. Tests never mutate positions or
                    // bypass collision while attempting to open the shield.
                    _ => (),
                }
            }
            r.step(i);
        }
        panic!(
            "{} impossible to open: {:?} at {:?}",
            s.leading.title,
            r.guardian_program,
            p(r)
        )
    }

    #[test]
    fn every_protocol_blocks_early_fire_then_has_actual_key_and_ballistic_victory() {
        let mut keys = std::collections::HashSet::new();
        let mut signatures = std::collections::HashSet::new();
        let mut unordered = std::collections::HashSet::new();
        for s in PROTOCOLS.iter().chain(EXTENDED.iter()) {
            assert!(keys.insert(s.leading.key));
            assert!(signatures.insert((
                s.leading.attacks[0].mechanic,
                s.leading.attacks[1].mechanic,
                s.seal as u8,
                s.third.map(|p| p.mechanic),
            )));
            if let Some(last) = s.third {
                let mut mechanisms = [
                    s.leading.attacks[0].mechanic as u8,
                    s.leading.attacks[1].mechanic as u8,
                    last.mechanic as u8,
                ];
                mechanisms.sort_unstable();
                assert!(unordered.insert((mechanisms, s.seal as u8)));
            }
            let mut r = Run::from_guardian_program(s.leading.key).unwrap();
            r.auto_aim = false;
            r.enemies[0].hp = 1;
            for _ in 0..35 {
                // Only the later unsealed hit can end the fight.
                r.step(Input {
                    ay: -1,
                    fire: true,
                    ..Input::default()
                });
            }
            assert_eq!(r.enemies[0].hp, 1);
            assert!(r.guardian_program.unwrap().sealed);
            try_unlock(&mut r, s);
            assert!(!r.guardian_program.unwrap().sealed);
            for _ in 0..115 {
                let q = p(&r);
                let boss = (r.enemies[0].x, r.enemies[0].y);
                let (dx, dy) = towards(q, (boss.0, 145.), 4.);
                let (ax, ay) = towards(q, boss, 0.5);
                r.step(Input {
                    dx,
                    dy,
                    ax,
                    ay,
                    fire: true,
                    ..Input::default()
                });
                if r.mode == Mode::Won {
                    break;
                }
            }
            assert_eq!(
                r.guardian_program_status(),
                Some(Status::Result(Finish::DefeatedGuardian)),
                "{}",
                s.leading.title
            );
        }
    }
    #[test]
    fn middle_and_terminal_guardian_defeated_at_stock_health_and_damage() {
        for key in [128, 199] {
            let s = protocol(key).unwrap();
            let mut r = Run::from_guardian_program(key).unwrap();
            r.auto_aim = false;
            assert!(r.enemies[0].hp > 1);
            try_unlock(&mut r, s);
            for _ in 0..2900 {
                let q = p(&r);
                let boss = (r.enemies[0].x, r.enemies[0].y);
                let (dx, dy) = towards(q, (boss.0, 145.), 4.);
                let (ax, ay) = towards(q, boss, 0.5);
                r.step(Input {
                    dx,
                    dy,
                    ax,
                    ay,
                    fire: true,
                    ..Input::default()
                });
                if r.mode == Mode::Won {
                    break;
                }
            }
            assert_eq!(
                r.guardian_program_status(),
                Some(Status::Result(Finish::DefeatedGuardian)),
                "boss {key}: {:?}",
                r.guardian_program
            );
            let mut desk = Desk::default();
            assert_eq!(desk.claim(&r), Some(key));
            assert_eq!(desk.claim(&r), None);
            let restored = Desk::decode(&desk.encode()).unwrap();
            assert!(restored.has(key));
            assert!(!restored.has(key - 1));
        }
    }

    #[test]
    fn live_breach_tool_melee_and_ranged_pair_cannot_skip_seals_but_pair_lands_after() {
        use crate::delve::expedition_tools::Tool;
        use crate::delve::melee::MeleeId;
        use crate::delve::weapon_profiles::WeaponUnit::Ranged;
        use crate::synergy::Effect;
        use crate::delve_build::{Effect as Mod,RANKS};

        let fire = |r:&mut Run| { r.step(Input{ay:-1,fire:true,..Input::default()}); };
        let wait = |r:&mut Run,n:usize| {for _ in 0..n {r.step(Input::default());}};
        let switch = |r:&mut Run| {r.step(Input{weapon_shift:1,..Input::default()});};
        let mut ids = Vec::new();
        for key in [34,59,199] {
            let spec=protocol(key).unwrap();
            let mut r=Run::from_guardian_program(key).unwrap();
            r.auto_aim=false;
            r.enemies[0].hp=100;
            r.enemies[0].max_hp=100;
            let original=r.enemies[0].hp;
            r.gun_ids[0]=82;            // G Breach Key special projectile
            fire(&mut r); wait(&mut r,19);
            assert!(r.attack_count>0,"weapon actually fired at {key}");
            assert_eq!(r.positional_breach(),None,"guardian cannot receive a normal-mob Breach key");
            assert_eq!(r.enemies[0].hp,original);
            assert_eq!(r.kills,0);
            assert!(r.guardian_program.unwrap().sealed);
            assert_eq!(Desk::default().claim(&r),None);

            // Same physical pair, genuinely emitted Mark/Pierce and volley rays.
            r.gun_ids=[2,1,2];
            r.build.owned[Mod::Mark as usize*RANKS]=true;
            r.set_pair_unlocked(true);
            r.select_weapon_pair([Ranged(1),Ranged(2)]).unwrap();
            wait(&mut r,20);
            switch(&mut r);
            fire(&mut r); wait(&mut r,26);
            switch(&mut r);
            fire(&mut r); wait(&mut r,26);
            assert!(r.attack_count>=3,"real party attempts are not discarded at dispatch");
            assert_eq!(r.enemies[0].hp,original);
            assert_eq!(r.weapon_pair_pending(),None);
            assert_eq!(r.weapon_pair_receipt(),None);

            // Seal guard is also downstream of the tool and live melee hit callbacks.
            wait(&mut r,28);
            let (bx,by)=(r.enemies[0].x,r.enemies[0].y);
            (r.px,r.py)=(bx,by+24.);
            let mastery_spell=crate::magic_catalog::SPELLS.iter().position(|m|
                m.primary == crate::magic_catalog::Effect::Burst).unwrap() as u16;
            r.set_spellbook([Some(mastery_spell),None,None,None,None]);
            r.magic_mastery=3;
            r.step(Input{ay:-1,spell:Some(0),..Input::default()});
            assert!(r.spell_cooldown[0]>0,"mastered spell actually cast");
            assert_eq!(r.enemies[0].hp,original);
            r.equip_expedition_tool(Some(Tool::Front));
            r.melee_loadout=Some(MeleeId::RushDrill);
            r.step(Input{ay:-1,tool:true,..Input::default()});
            assert!(r.tool_used(),"real equipment activation");
            r.step(Input{melee_toggle:true,..Input::default()});
            assert_eq!(r.selected_melee(),Some(MeleeId::RushDrill));
            fire(&mut r); wait(&mut r,14);
            assert_eq!(r.enemies[0].hp,original);
            assert_eq!(r.kills,0);
            assert!(r.guardian_program.unwrap().sealed);
            // Do not use a test shortcut to open the shield. Restart the same
            // scenario for author geometry, then play the real counters.
            let mut r=Run::from_guardian_program(key).unwrap();
            r.enemies[0].hp=100;
            let hp=r.enemies[0].hp;
            try_unlock(&mut r,spec);
            assert!(!r.guardian_program.unwrap().sealed);
            // Isolate genuine impacts after the lawful unlock, at a fixed
            // near range on the same boss; never manually toggle armor.
            r.auto_aim=false;
            wait(&mut r,28);
            let (bx,by)=(r.enemies[0].x,r.enemies[0].y);
            (r.px,r.py)=(bx,by+25.);
            r.gun_ids=[0,1,2];
            r.weapon=0;
            r.set_pair_unlocked(true);
            r.select_weapon_pair([Ranged(1),Ranged(0)]).unwrap();
            switch(&mut r); fire(&mut r); wait(&mut r,7);
            assert!(r.enemies[0].hp<hp);
            assert!(r.weapon_pair_pending().is_some(),"actual volley hit eligible after unlock");
            switch(&mut r); wait(&mut r,12);
            fire(&mut r); wait(&mut r,9);
            assert_eq!(r.weapon_pair_receipt().unwrap().proc.effect,Effect::Echo{damage:2});
            let after_pair=r.enemies[0].hp;
            r.set_spellbook([Some(mastery_spell),None,None,None,None]);
            r.magic_mastery=3;
            r.step(Input{ay:-1,spell:Some(0),..Input::default()});
            assert!(r.spell_cooldown[0]>0 && r.enemies[0].hp<after_pair,
                "real mastery damage lands only with the seal open");
            ids.push(key);
        }
        eprintln!("full damage-gate/control path passed at archived IDs {ids:?}");
    }

    #[test]
    fn pending_case_and_bronze_receipt_never_cross_real_room_transition() {
        let mut r=Run::new();
        let seed=(1..1000).find(|&seed|{
            r.resume_seeded(7,0,1,seed);
            r.has_case() && r.mode==Mode::Fork
        }).unwrap();
        r.resume_seeded(7,0,1,seed);
        (r.px,r.py)=r.crate_spot();
        r.step(Input{forge:true,..Input::default()});
        assert!(r.field_crate_taken);
        assert!(r.spare_guns.iter().any(Option::is_some),"actual bronze reserve entered bag");
        r.pending_case=Some(CaseReward::Gun(9)); // fixed loot fixture, not a new roll
        assert!(r.has_case());
        let door=r.room_doors()[0];
        (r.px,r.py)=(door.x,door.y);
        r.step(Input{confirm:true,..Input::default()});
        assert_eq!(r.mode,Mode::Transit);
        for _ in 0..80 {
            r.step(Input::default());
            if r.room==8 {break;}
        }
        assert_eq!(r.room,8);
        assert_eq!(r.pending_case,None);
        assert!(!r.field_crate_taken);
        assert!(r.spare_guns.iter().any(Option::is_some),"collected physical item is carried");
    }
}
