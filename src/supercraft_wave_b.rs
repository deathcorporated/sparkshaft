// SPDX-License-Identifier: GPL-3.0-only
//! New Wave-B masterworks. Historical recipes, stocks and bench draft stay independent.
use super::*;
use crate::delve_build::Effect as Chip;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Id {
    SplitSeam = 4,
    RetreatScreen,
    ShelterMirror,
    PairDynamo,
}
impl Id {
    pub const ALL: [Self; 4] = [
        Self::SplitSeam,
        Self::RetreatScreen,
        Self::ShelterMirror,
        Self::PairDynamo,
    ];
    pub const fn spec(self) -> &'static Spec {
        &SPECS[self as usize - 4]
    }
    pub const fn bit(self) -> u8 {
        1 << (self as u8 - 4)
    }
}
#[derive(Clone, Copy)]
pub struct Spec {
    pub name: &'static str,
    pub desc: &'static str,
    pub price: u16,
    pub depth: usize,
    pub pairs: [(Chip, Chip); 2],
}
pub const MATERIALS: [&str; 4] = [
    "ШОВНАЯ НИТЬ",
    "КЛАПАН ЗАСЛОНКИ",
    "ЗЕРКАЛЬНАЯ СЛЮДА",
    "ПАРНЫЙ ЯКОРЬ",
];
pub const SPECS: [Spec; 4] = [
    Spec {
        name: "ДВОЙНОЙ ШОВ",
        desc: "ДВЕ МЕТКИ: ЛИНИЯ ОСТАВЛЯЕТ РАЗРЫВ В СЕРЕДИНЕ",
        price: 19,
        depth: 20,
        pairs: [(Chip::Mark, Chip::Chain), (Chip::Split, Chip::Phase)],
    },
    Spec {
        name: "ТЫЛОВАЯ ЗАСЛОНКА",
        desc: "ОТСТУПЛЕНИЕ ОТ УГРОЗЫ СТАВИТ КОРОТКИЙ ЭКРАН",
        price: 22,
        depth: 24,
        pairs: [(Chip::Phase, Chip::Pulse), (Chip::Bounce, Chip::Pierce)],
    },
    Spec {
        name: "ЗЕРКАЛО УБЕЖИЩА",
        desc: "ВОЗВРАЩАЕТ К ЗАПОМНЕННОМУ ТИХОМУ МЕСТУ",
        price: 25,
        depth: 30,
        pairs: [(Chip::Phase, Chip::Mark), (Chip::Split, Chip::Bounce)],
    },
    Spec {
        name: "ПАРНЫЙ ДИНАМОМЕТР",
        desc: "ТРИ УДАРА В РИТМЕ A-B-A УСИЛИВАЮТ СЛЕДУЮЩИЙ",
        price: 29,
        depth: 37,
        pairs: [(Chip::Bounce, Chip::Shard), (Chip::Chain, Chip::Pulse)],
    },
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Award {
    MainFixture(u8),
    DispatcherBoss(u8),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Blueprint,
    Duplicate,
    Depth,
    Material,
    Pairs,
    Bench,
}
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Stock {
    blueprints: u8,
    forged: u8,
    receipts: u8,
}
impl Stock {
    pub fn owns(&self, id: Id) -> bool {
        self.forged & id.bit() != 0
    }
    pub fn bought(&self, id: Id) -> bool {
        self.blueprints & id.bit() != 0
    }
    pub fn materials(&self) -> [u8; 4] {
        let full = (self.receipts >> 4).count_ones() as u8;
        let used = self.forged.count_ones() as u8;
        std::array::from_fn(|i| (full + (self.receipts >> i & 1)).saturating_sub(used))
    }
    /// Terminal boss identity only: alternative same-boss finishes share the
    /// same key, so changing route or outcome cannot mint another set.
    pub fn grant(&mut self, award: Award) -> bool {
        let bit = match award {
            Award::MainFixture(d @ 0..=3) => 1 << d,
            Award::DispatcherBoss(d @ 4..=7) => 1 << d,
            _ => return false,
        };
        if self.receipts & bit != 0 {
            return false;
        }
        self.receipts |= bit;
        true
    }
    pub fn buy(&mut self, id: Id, tokens: &mut u16) -> bool {
        if self.bought(id) {
            return false;
        }
        let Some(rem) = tokens.checked_sub(id.spec().price) else {
            return false;
        };
        self.blueprints |= id.bit();
        *tokens = rem;
        true
    }
    pub fn preview(&self, id: Id, depth: usize, build: &Build) -> Result<(), Error> {
        if !self.bought(id) {
            return Err(Error::Blueprint);
        }
        if self.owns(id) {
            return Err(Error::Duplicate);
        }
        if depth < id.spec().depth {
            return Err(Error::Depth);
        }
        if self.materials().contains(&0) {
            return Err(Error::Material);
        }
        let stats = build.stats();
        if id
            .spec()
            .pairs
            .into_iter()
            .any(|(a, b)| stats.level(a) == 0 || stats.level(b) == 0)
        {
            return Err(Error::Pairs);
        }
        Ok(())
    }
    pub fn craft(
        &mut self,
        id: Id,
        depth: usize,
        build: &Build,
        bench: &mut Fusion,
    ) -> Result<crate::delve_forge::FusionOutcome, Error> {
        self.preview(id, depth, build)?;
        let outcome = bench.fabricate().map_err(|_| Error::Bench)?;
        self.forged |= id.bit();
        Ok(outcome)
    }
    pub fn encode(&self) -> String {
        format!("wb1:{}:{}:{}", self.blueprints, self.forged, self.receipts)
    }
    pub fn decode(text: &str) -> Option<Self> {
        let [ver, b, f, r]: [&str; 4] = text
            .split(':')
            .take(5)
            .collect::<Vec<_>>()
            .try_into()
            .ok()?;
        if ver != "wb1" {
            return None;
        }
        let b = b.parse::<u8>().ok()?;
        let f = f.parse::<u8>().ok()?;
        let r = r.parse::<u8>().ok()?;
        let available = (r >> 4).count_ones() + u32::from(r & 15 == 15);
        (b <= 15 && f & !b == 0 && f.count_ones() <= available).then_some(Self {
            blueprints: b,
            forged: f,
            receipts: r,
        })
    }
}

type Pt = (f32, f32);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Hit {
    /// Monotonic delivery serial. One confirmed primary contact per receipt.
    pub serial: u64,
    pub slot: u8,
    pub profile: u16,
    pub target: usize,
    pub marked: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Hit(Hit),
    RetreatStart { threat: usize },
    SafeRecovery,
    DodgeEnded,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    Seam { ends: [Pt; 2], ticks: u8 },
    Screen { at: Pt, normal: Pt, ticks: u8 },
    Mirror { at: Pt, ticks: u8 },
    Dynamo { beats: u8, ticks: u8 },
}
#[derive(Default)]
pub struct Combat {
    id: Option<Id>,
    cooldown: u8,
    cue: Option<Cue>,
    retreat: Option<(Pt, Pt, u8)>,
    anchor: Option<(Pt, u8)>,
    beat: Option<(Hit, u32)>,
    last_serial: Option<u64>,
    armed: bool,
    marked: Option<(Hit, Pt, u32)>,
}
impl Combat {
    pub fn active(&self) -> Option<Id> {
        self.id
    }
    pub fn cue(&self) -> Option<Cue> {
        self.cue
    }
}
fn p(r: &Run) -> Pt {
    (r.px, r.py)
}
fn sub(a: Pt, b: Pt) -> Pt {
    (a.0 - b.0, a.1 - b.1)
}
fn dot(a: Pt, b: Pt) -> f32 {
    a.0 * b.0 + a.1 * b.1
}
fn square(a: Pt, b: Pt) -> f32 {
    dist2(a.0 - b.0, a.1 - b.1)
}
fn lerp(a: Pt, b: Pt, t: f32) -> Pt {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}
fn projection(at: Pt, a: Pt, b: Pt) -> (f32, f32) {
    let v = sub(b, a);
    let q = sub(at, a);
    let t = dot(v, q) / dot(v, v).max(0.0001);
    (t, square(at, lerp(a, b, t)))
}

impl Run {
    pub fn equip_wave_b(&mut self, id: Option<Id>, stock: &Stock) -> bool {
        if id.is_some_and(|id| !stock.owns(id)) {
            return false;
        }
        if self.wave_b.id != id {
            self.wave_b = Combat {
                id,
                cooldown: self.wave_b.cooldown,
                last_serial: self.wave_b.last_serial,
                ..Combat::default()
            };
        }
        true
    }
    pub(super) fn wave_b_observe_retreat(&mut self) {
        if self.wave_b.active() != Some(Id::RetreatScreen) || self.wave_b.retreat.is_some() {
            return;
        }
        let start = p(self);
        if let Some((threat, _)) = self
            .enemies
            .iter()
            .enumerate()
            .filter(|(_, e)| e.hp > 0)
            .filter(|(_, e)| line_clear(&self.layout.cover, start, (e.x, e.y)))
            .min_by(|(_, a), (_, b)| {
                square(start, (a.x, a.y)).total_cmp(&square(start, (b.x, b.y)))
            })
        {
            self.wave_b_event(Event::RetreatStart { threat });
        }
    }

    pub fn wave_b_event(&mut self, event: Event) {
        if self.mode != Mode::Fight {
            return;
        }
        if let Event::Hit(hit) = event {
            // The authoritative slot selector publishes only usable slots 0/1;
            // stale/replayed receipts cannot advance or claim a charge.
            if hit.slot > 1 || self.wave_b.last_serial.is_some_and(|n| hit.serial <= n) {
                return;
            }
            self.wave_b.last_serial = Some(hit.serial);
        }
        let Some(id) = self.wave_b.id else {
            return;
        };
        if self.wave_b.cooldown > 0 {
            return;
        }
        match (id, event) {
            (Id::SplitSeam, Event::Hit(h)) if h.marked && self.wave_b.cue.is_none() => {
                let Some(e) = self
                    .enemies
                    .get(h.target)
                    .filter(|e| e.hp > 0 && e.marked > 0)
                else {
                    return;
                };
                let at = (e.x, e.y);
                if let Some((old, first, tick)) = self.wave_b.marked
                    && old.target != h.target
                    && old.slot != h.slot
                    && self.tick.wrapping_sub(tick) <= 48
                    && (28. * 28. ..=108. * 108.).contains(&square(at, first))
                    && line_clear(&self.layout.cover, first, at)
                {
                    self.wave_b.cue = Some(Cue::Seam {
                        ends: [first, at],
                        ticks: 12,
                    });
                    self.wave_b.marked = None;
                    self.wave_b.cooldown = 110;
                } else {
                    self.wave_b.marked = Some((h, at, self.tick));
                }
            }
            (Id::RetreatScreen, Event::RetreatStart { threat }) if self.wave_b.cue.is_none() => {
                let Some(e) = self.enemies.get(threat).filter(|e| e.hp > 0) else {
                    return;
                };
                let start = p(self);
                let v = sub(start, (e.x, e.y));
                if square(start, (e.x, e.y)) <= 60. * 60.
                    && line_clear(&self.layout.cover, start, (e.x, e.y))
                {
                    self.wave_b.retreat = Some((start, unit(v.0, v.1), 24));
                }
            }
            (Id::ShelterMirror, Event::SafeRecovery) if self.wave_b.cue.is_none() => {
                let pos = p(self);
                if self.wave_b_safe(pos) {
                    self.wave_b.anchor = Some((pos, 105));
                }
            }
            (Id::ShelterMirror, Event::DodgeEnded) if self.wave_b.cue.is_none() => {
                if let Some((at, lease)) = self.wave_b.anchor.take() {
                    if lease > 0 && (14. * 14. ..=75. * 75.).contains(&square(at, p(self))) {
                        self.wave_b.cue = Some(Cue::Mirror { at, ticks: 11 });
                        self.wave_b.cooldown = 120;
                    }
                }
            }
            (Id::PairDynamo, Event::Hit(h)) if !self.wave_b.armed => {
                let beats = if let Some((prev, t)) = self.wave_b.beat
                    && prev.slot != h.slot
                    && prev.profile != h.profile
                    && (10..=38).contains(&self.tick.wrapping_sub(t))
                {
                    match self.wave_b.cue {
                        Some(Cue::Dynamo { beats, .. }) => beats + 1,
                        _ => 1,
                    }
                } else {
                    1
                };
                self.wave_b.beat = Some((h, self.tick));
                self.wave_b.cue = Some(Cue::Dynamo { beats, ticks: 39 });
                self.wave_b.armed = beats >= 3;
            }
            _ => (),
        }
    }

    /// Before final real-hit resolution, the adapter may consume one boost
    /// using the next fresh hit witness; don't call from misses or proc output.
    pub fn wave_b_take_boost(&mut self, h: Hit) -> i16 {
        let fresh = h.slot <= 1 && self.wave_b.last_serial.is_none_or(|n| h.serial > n);
        if self.mode != Mode::Fight
            || !self.wave_b.armed
            || !fresh
            || self.enemies.get(h.target).is_none_or(|e| e.hp <= 0)
        {
            return 0;
        }
        self.wave_b.armed = false;
        self.wave_b.cue = None;
        self.wave_b.beat = None;
        self.wave_b.cooldown = 72;
        self.wave_b.last_serial = Some(h.serial);
        3
    }

    fn wave_b_safe(&self, at: Pt) -> bool {
        !blocked(&self.layout.cover, at.0, at.1, PLAYER_R)
            && self
                .enemies
                .iter()
                .all(|e| e.hp <= 0 || square(at, (e.x, e.y)) >= 27. * 27.)
            && self
                .shots
                .iter()
                .all(|b| !b.hostile || square(at, (b.x, b.y)) >= 18. * 18.)
            && self.hazards.is_empty()
    }

    pub fn workshop_b_tick(&mut self) {
        if self.mode != Mode::Fight {
            return;
        }
        self.wave_b.cooldown = self.wave_b.cooldown.saturating_sub(1);
        if let Some((start, v, left)) = self.wave_b.retreat.take() {
            if dot(sub(p(self), start), v) >= 17. && line_clear(&self.layout.cover, start, p(self))
            {
                self.wave_b.cue = Some(Cue::Screen {
                    at: lerp(start, p(self), 0.43),
                    normal: v,
                    ticks: 45,
                });
                self.wave_b.cooldown = 95;
            } else if left > 1 {
                self.wave_b.retreat = Some((start, v, left - 1));
            }
        }
        if let Some((p, n)) = self.wave_b.anchor.take() {
            if n > 1 {
                self.wave_b.anchor = Some((p, n - 1));
            }
        }
        let Some(cue) = self.wave_b.cue.take() else {
            return;
        };
        match cue {
            Cue::Seam {
                ends: [a, b],
                ticks: 1,
            } => {
                for i in 0..self.enemies.len() {
                    let e = &self.enemies[i];
                    if e.hp <= 0 {
                        continue;
                    }
                    let q = (e.x, e.y);
                    let (t, d) = projection(q, a, b);
                    let near = if t < 0.5 { a } else { b };
                    if (-0.08..=1.08).contains(&t)
                        && !(0.34..=0.66).contains(&t)
                        && d <= 64.
                        && line_clear(&self.layout.cover, near, q)
                    {
                        self.damage(i, 4);
                    }
                }
            }
            Cue::Seam { ends, ticks } => {
                self.wave_b.cue = Some(Cue::Seam {
                    ends,
                    ticks: ticks - 1,
                })
            }
            Cue::Screen { at, normal, ticks } if ticks > 1 => {
                self.wave_b.cue = Some(Cue::Screen {
                    at,
                    normal,
                    ticks: ticks - 1,
                })
            }
            Cue::Mirror { at, ticks: 1 } => {
                if self.wave_b_safe(at)
                    && (1..=26).all(|i| {
                        let q = lerp(p(self), at, i as f32 / 26.);
                        !blocked(&self.layout.cover, q.0, q.1, PLAYER_R)
                    })
                {
                    self.effect(self.px, self.py, 13., 15, 5);
                    self.px = at.0;
                    self.py = at.1;
                    self.effect(at.0, at.1, 13., 15, 5);
                }
            }
            Cue::Mirror { at, ticks } => {
                self.wave_b.cue = Some(Cue::Mirror {
                    at,
                    ticks: ticks - 1,
                })
            }
            Cue::Dynamo { beats, ticks } if ticks > 1 => {
                self.wave_b.cue = Some(Cue::Dynamo {
                    beats,
                    ticks: ticks - 1,
                })
            }
            Cue::Dynamo { .. } => {
                self.wave_b.armed = false;
                self.wave_b.beat = None;
            }
            _ => (),
        }
    }

    pub(super) fn wave_b_projectile(&self, shot: &Shot, to: Pt) -> bool {
        let Some(Cue::Screen { at, normal, .. }) = self.wave_b.cue else {
            return false;
        };
        if !shot.hostile {
            return false;
        }
        let from = (shot.x, shot.y);
        let a = dot(sub(from, at), normal);
        let b = dot(sub(to, at), normal);
        if !(a <= 0. && b >= 0. && b > a) {
            return false;
        }
        // One-way, finite recess: blocks only an incoming normal aligned
        // across the screen, not from either side/back or outside the span.
        let cross = lerp(from, to, -a / (b - a));
        let tangent = rotate(normal, std::f32::consts::FRAC_PI_2);
        dot(sub(cross, at), tangent).abs() <= 22.
    }

    pub(super) fn wave_b_enter(&mut self) {
        self.wave_b = Combat {
            id: self.wave_b.id,
            cooldown: self.wave_b.cooldown,
            last_serial: self.wave_b.last_serial,
            ..Combat::default()
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::delve_build::RANKS;
    fn build(id: Id) -> Build {
        let mut b = Build::default();
        for (a, c) in id.spec().pairs {
            b.owned[a as usize * RANKS] = true;
            b.owned[c as usize * RANKS] = true;
        }
        b
    }
    fn enemy(x: f32, y: f32) -> Enemy {
        Enemy {
            x,
            y,
            hp: 42,
            max_hp: 42,
            kind: 0,
            windup: 0,
            recovery: 999,
            attack_dir: (0., 0.),
            marked: 120,
            cooldown: 0,
            lunge: 0,
        }
    }
    fn ready(id: Id) -> Run {
        let mut r = Run::new();
        r.enter(1, 0);
        r.enemies = vec![enemy(335., 181.)];
        r.px = 180.;
        r.py = 125.;
        r.layout.cover.clear();
        r.props.clear();
        r.hero_guard_ready = false;
        let mut s = Stock::default();
        let mut tokens = 100;
        assert!(s.buy(id, &mut tokens));
        assert!(s.grant(Award::DispatcherBoss(4)));
        r.fusion.open(6, false, false);
        assert!(s.craft(id, 48, &build(id), &mut r.fusion).is_ok());
        assert!(r.equip_wave_b(Some(id), &s));
        r
    }
    fn tick(r: &mut Run, i: Input) {
        r.step(i);
    }
    fn wait(r: &mut Run, n: usize) {
        for _ in 0..n {
            tick(r, Input::default());
        }
    }
    fn hit(serial: u64, slot: u8, profile: u16, target: usize) -> Hit {
        Hit {
            serial,
            slot,
            profile,
            target,
            marked: true,
        }
    }

    #[test]
    fn four_paid_once_even_with_repeat_boss_receipt_and_a_bank_unchanged() {
        let mut tokens = 220;
        let old = crate::delve::supercraft_wave_a::WaveStock::default().encode();
        let mut stock = Stock::default();
        let mut bench = Fusion::default();
        for d in 4..=7 {
            assert!(stock.grant(Award::DispatcherBoss(d)));
            assert!(!stock.grant(Award::DispatcherBoss(d))); // alternate result, no duplicate
        }
        assert!(!stock.grant(Award::DispatcherBoss(0)));
        for (id, depth) in Id::ALL.into_iter().zip([6, 18, 30, 42]) {
            bench.open(depth, false, false);
            assert!(stock.buy(id, &mut tokens));
            let snapshot = stock.clone();
            assert_eq!(
                stock.craft(id, 48, &build(id), &mut Fusion::default()),
                Err(Error::Bench)
            );
            assert_eq!(
                stock.craft(id, 48, &Build::default(), &mut bench),
                Err(Error::Pairs)
            );
            assert_eq!(stock, snapshot);
            assert_eq!(bench.remaining(), 3);
            stock.craft(id, 48, &build(id), &mut bench).unwrap();
            assert_eq!(
                stock.craft(id, 48, &build(id), &mut bench),
                Err(Error::Duplicate)
            );
            assert_eq!(bench.remaining(), 2);
            assert_eq!(Stock::decode(&stock.encode()), Some(stock.clone()));
        }
        assert_eq!(stock.materials(), [0; 4]);
        assert_eq!(
            crate::delve::supercraft_wave_a::WaveStock::default().encode(),
            old
        );
        assert_eq!(Stock::decode("wb1:15:15:16"), None);
    }
    #[test]
    fn seam_link_keeps_middle_gap_and_rejects_same_slot() {
        let mut r = ready(Id::SplitSeam);
        r.enemies.extend([
            enemy(170., 110.),
            enemy(242., 110.),
            enemy(207., 110.),
            enemy(186., 109.),
        ]);
        r.wave_b_event(Event::Hit(hit(1, 0, 9, 1)));
        r.wave_b_event(Event::Hit(hit(2, 0, 9, 2)));
        assert!(r.wave_b.cue().is_none());
        r.wave_b_event(Event::Hit(hit(3, 1, 17, 1)));
        wait(&mut r, 12);
        assert_eq!(
            r.enemies.iter().map(|e| e.hp).collect::<Vec<_>>(),
            [42, 38, 38, 42, 38]
        );
    }
    #[test]
    fn retreat_screen_intercepts_only_incoming_bolt_through_actual_projectile_step() {
        let mut r = ready(Id::RetreatScreen);
        r.enemies.push(enemy(150., 125.));
        for _ in 0..11 {
            tick(
                &mut r,
                Input {
                    dx: 1,
                    ..Input::default()
                },
            );
        }
        let Some(Cue::Screen { at, .. }) = r.wave_b.cue() else {
            panic!("no retreat screen")
        };
        for (x, y, dir) in [
            (at.0 - 5., 125., 1.),
            (at.0 + 5., 130., -1.),
            (at.0 - 5., 150., 1.),
        ] {
            r.friendly(x, y, (dir, 0.), r.build.stats(), false, false, 0);
            r.shots.last_mut().unwrap().hostile = true;
        }
        wait(&mut r, 5);
        assert_eq!(r.shots.len(), 2);
        assert!(!r.shots.iter().any(|p| p.y == 125.));
        assert!(r.shots.iter().any(|p| p.y == 130.));
        assert!(r.shots.iter().any(|p| p.y == 150.));
    }
    #[test]
    fn mirror_returns_only_if_anchor_and_path_stay_safe() {
        for obstacle in [false, true] {
            let mut r = ready(Id::ShelterMirror);
            tick(
                &mut r,
                Input {
                    dx: 1,
                    dodge: true,
                    ..Input::default()
                },
            );
            for _ in 0..11 {
                tick(
                    &mut r,
                    Input {
                        dx: 1,
                        ..Input::default()
                    },
                );
            }
            assert!(r.px > 218.);
            if obstacle {
                r.layout.cover.push(Rect {
                    x: 200,
                    y: 113,
                    w: 5,
                    h: 25,
                });
            }
            wait(&mut r, 11);
            if obstacle {
                assert!(r.px > 218.);
            } else {
                assert_eq!((r.px, r.py), (180., 125.));
            }
        }
    }
    #[test]
    fn dynamo_needs_distinct_profile_timed_alternation_then_single_fresh_hit() {
        let mut r = ready(Id::PairDynamo);
        r.wave_b_event(Event::Hit(hit(1, 0, 16, 0)));
        wait(&mut r, 12);
        r.wave_b_event(Event::Hit(hit(2, 1, 16, 0))); // same profile resets
        wait(&mut r, 12);
        r.wave_b_event(Event::Hit(hit(3, 0, 24, 0)));
        r.wave_b_event(Event::Hit(hit(3, 1, 17, 0))); // duplicated delivery ignored
        assert_eq!(r.wave_b_take_boost(hit(4, 1, 17, 0)), 0);
        wait(&mut r, 12);
        r.wave_b_event(Event::Hit(hit(4, 1, 17, 0)));
        assert_eq!(
            r.wave_b.cue(),
            Some(Cue::Dynamo {
                beats: 3,
                ticks: 39
            })
        );
        let witness = hit(5, 0, 24, 0);
        let extra = r.wave_b_take_boost(witness);
        assert_eq!(extra, 3);
        r.damage(0, 2 + extra);
        assert_eq!(r.enemies[0].hp, 37);
        assert_eq!(r.wave_b_take_boost(witness), 0);
    }
    #[test]
    fn real_bolts_from_two_physical_weapon_slots_link_the_marked_creatures() {
        let mut r = ready(Id::SplitSeam);
        r.fusion.slots = [
            Some(crate::delve_forge::FusedGun::plain(
                crate::delve_forge::Weapon::Impulse,
            )),
            Some(crate::delve_forge::FusedGun::plain(
                crate::delve_forge::Weapon::Fan,
            )),
        ];
        r.enemies = vec![enemy(218., 125.), enemy(180., 84.)];
        r.step(Input {
            ax: 1,
            fire: true,
            ..Input::default()
        });
        wait(&mut r, 16);
        assert_eq!(r.wave_b.last_serial, Some(1));
        assert!(r.wave_b.cue().is_none());
        r.step(Input {
            weapon_shift: 1,
            ay: -1,
            fire: true,
            ..Input::default()
        });
        for _ in 0..10 {
            if r.wave_b.cue().is_some() {
                break;
            }
            r.step(Input {
                ay: -1,
                fire: true,
                ..Input::default()
            });
        }
        assert!(matches!(r.wave_b.cue(), Some(Cue::Seam { .. })));
    }
    #[test]
    fn real_dynamo_fourth_volley_spends_exactly_one_earned_charge() {
        let mut r = ready(Id::PairDynamo);
        r.fusion.slots = [
            Some(crate::delve_forge::FusedGun::plain(
                crate::delve_forge::Weapon::Impulse,
            )),
            Some(crate::delve_forge::FusedGun::plain(
                crate::delve_forge::Weapon::Fan,
            )),
        ];
        r.enemies = vec![enemy(216., 125.)];
        for n in 0..3 {
            r.step(Input {
                ax: 1,
                fire: true,
                weapon_shift: if n == 0 { 0 } else { 1 },
                ..Input::default()
            });
            wait(&mut r, 17);
        }
        assert!(r.wave_b.armed);
        let hp = r.enemies[0].hp;
        // Keep the third selected weapon; an ordinary Impulse round alone hits for one.
        r.step(Input {
            ax: 1,
            fire: true,
            ..Input::default()
        });
        wait(&mut r, 10);
        assert_eq!(hp - r.enemies[0].hp, 4);
        assert!(!r.wave_b.armed);
        assert!(r.wave_b.cue().is_none());
    }
}
