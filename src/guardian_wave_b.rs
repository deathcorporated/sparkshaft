// SPDX-License-Identifier: GPL-3.0-only
//! Four independent opt-in guardian encounters; never replace campaign bosses.
use super::*;
use guardian_trials::{Finish, GuardianDesk, Status};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum GuardianB {
    Sluice = 4,
    Deflector,
    Polar,
    Collector,
}
impl GuardianB {
    pub const ALL: [Self; 4] = [Self::Sluice, Self::Deflector, Self::Polar, Self::Collector];
    pub fn from_index(n: u8) -> Option<Self> {
        Self::ALL.get(usize::from(n.checked_sub(4)?)).copied()
    }
    pub fn bit(self) -> u8 {
        1 << ((self as u8) - 4)
    }
    pub fn sign(self) -> &'static str {
        match self {
            Self::Sluice => "СМОТРИТЕЛЬ ШЛЮЗОВ",
            Self::Deflector => "ДЕФЛЕКТОР",
            Self::Polar => "ПОЛЯРНИК",
            Self::Collector => "СБОРЩИК НАПРЯЖЕНИЯ",
        }
    }
    pub fn timing(self) -> (u8, u8, u8) {
        match self {
            Self::Sluice => (52, 94, 52),
            Self::Deflector => (44, 24, 66),
            Self::Polar => (60, 70, 58),
            Self::Collector => (52, 44, 61),
        }
    }
    pub fn layout(self) -> Layout {
        let r = |x, y, w, h| Rect { x, y, w, h };
        let (zone, cover, at) = match self {
            Self::Sluice => (0, vec![r(90, 115, 18, 21), r(273, 115, 18, 21)], (192, 84)),
            Self::Deflector => (2, vec![r(97, 131, 24, 14), r(272, 128, 22, 14)], (192, 87)),
            Self::Polar => (3, vec![r(117, 88, 27, 15), r(252, 155, 27, 15)], (192, 86)),
            Self::Collector => (1, vec![r(89, 103, 25, 15), r(272, 101, 25, 15)], (192, 84)),
        };
        Layout {
            zone,
            title: self.sign(),
            cover,
            spawn: vec![(at.0, at.1, 4)],
            boss: true,
            rest: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DeskB {
    cursor: usize,
    claimed: u8,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MenuAction {
    Stay,
    Locked,
    PageA,
    Start(GuardianB),
}
impl DeskB {
    pub fn visual_cursor(mut self, other: Self) -> Self {
        self.cursor = other.cursor;
        self
    }
    pub fn selected(self) -> GuardianB {
        GuardianB::ALL[self.cursor]
    }
    pub fn input(&mut self, a: GuardianDesk, nav: i8, enter: bool, escape: bool) -> MenuAction {
        if escape {
            return MenuAction::PageA;
        }
        self.cursor = (self.cursor as i8 + nav.signum()).rem_euclid(4) as usize;
        if !enter {
            MenuAction::Stay
        } else if !a.unlocked() {
            MenuAction::Locked
        } else {
            MenuAction::Start(self.selected())
        }
    }
    pub fn launch(self, a: GuardianDesk, id: GuardianB) -> Option<Run> {
        a.unlocked().then(|| Run::from_guardian_wave_b(id))
    }
    pub fn claim(&mut self, run: &Run) -> Option<GuardianB> {
        let t = run.guardian_wave_b_trial?;
        let (Status::ExitTown(v) | Status::Result(v)) = t.status else {
            return None;
        };
        if !v.victory() || self.claimed & t.id.bit() != 0 {
            return None;
        }
        self.claimed |= t.id.bit();
        Some(t.id)
    }
    pub fn claimed(self, id: GuardianB) -> bool {
        self.claimed & id.bit() != 0
    }
    pub fn encode(self) -> String {
        format!("gb1:{}", self.claimed)
    }
    pub fn decode(text: &str) -> Option<Self> {
        let claim = text.strip_prefix("gb1:")?.parse::<u8>().ok()?;
        (claim <= 15).then_some(Self {
            cursor: 0,
            claimed: claim,
        })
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
    Sluice {
        gaps: [f32; 2],
        half: f32,
    },
    Deflect {
        start: (f32, f32),
        mirror: (f32, f32),
        end: (f32, f32),
    },
    Polar {
        poles: [(f32, f32); 2],
        radius: f32,
    },
    Collector {
        origin: (f32, f32),
        rod: (f32, f32),
        drained: bool,
    },
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    pub id: GuardianB,
    pub phase: Phase,
    pub elapsed: u8,
    pub shape: Shape,
}

impl Cue {
    /// World coordinates, not display-pixel positions; both hit and render
    /// use the same locked trajectory.
    pub fn sluice_bar(self) -> Option<(f32, usize)> {
        if self.phase != Phase::Live || !matches!(self.shape, Shape::Sluice { .. }) {
            return None;
        }
        match self.elapsed {
            t @ 0..=44 => Some((72. + t as f32 * 240. / 44., 0)),
            t @ 48..=92 => Some((312. - (t - 48) as f32 * 240. / 44., 1)),
            _ => None,
        }
    }
    pub fn collector_front(self) -> Option<f32> {
        (self.phase == Phase::Live && matches!(self.shape, Shape::Collector { drained: false, .. }))
            .then_some(f32::from(self.elapsed) * 2.6)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Encounter {
    pub id: GuardianB,
    pub status: Status,
    pub cue: Option<Cue>,
    cycle: u32,
}

fn arena_shape(run: &Run, id: GuardianB, cycle: u32) -> Shape {
    let boss = run.enemies.first().map_or((192., 87.), |e| (e.x, e.y));
    let hero = (run.px, run.py);
    let order = if cycle % 2 == 0 { [0, 1] } else { [1, 0] };
    match id {
        GuardianB::Sluice => {
            let ys = [100., 157.];
            Shape::Sluice {
                gaps: order.map(|i| ys[i]),
                half: 16.,
            }
        }
        GuardianB::Deflector => {
            let mirror = if cycle % 2 == 0 {
                (245., 110.)
            } else {
                (139., 110.)
            };
            let v = unit(hero.0 - mirror.0, hero.1 - mirror.1);
            let len = dist2(hero.0 - mirror.0, hero.1 - mirror.1).sqrt() + 20.;
            Shape::Deflect {
                start: boss,
                mirror,
                end: (
                    (mirror.0 + v.0 * len).clamp(23., 361.),
                    (mirror.1 + v.1 * len).clamp(65., 195.),
                ),
            }
        }
        GuardianB::Polar => {
            let poles = [(155., 150.), (225., 123.)];
            Shape::Polar {
                poles: order.map(|i| poles[i]),
                radius: 19.,
            }
        }
        GuardianB::Collector => {
            let rod = if hero.0 >= 192. {
                (142., 168.)
            } else {
                (242., 168.)
            };
            Shape::Collector {
                origin: hero,
                rod,
                drained: false,
            }
        }
    }
}

fn near_segment(p: (f32, f32), a: (f32, f32), b: (f32, f32), width: f32) -> bool {
    let d = (b.0 - a.0, b.1 - a.1);
    let len = d.0 * d.0 + d.1 * d.1;
    if len <= 0. {
        return false;
    }
    let t = ((p.0 - a.0) * d.0 + (p.1 - a.1) * d.1) / len;
    (0. ..=1.).contains(&t) && dist2(p.0 - a.0 - d.0 * t, p.1 - a.1 - d.1 * t) <= width * width
}

fn cue_hits(run: &Run, cue: Cue) -> bool {
    let p = (run.px, run.py);
    match cue.shape {
        Shape::Sluice { gaps, half } => cue
            .sluice_bar()
            .is_some_and(|(x, slot)| (x - p.0).abs() <= 6. && (p.1 - gaps[slot]).abs() > half),
        Shape::Deflect { start, mirror, end } => {
            let segment = match cue.elapsed {
                0..=2 => Some((start, mirror)),
                12..=15 if line_clear(&run.layout.cover, start, mirror) => Some((mirror, end)),
                _ => None,
            };
            segment.is_some_and(|(a, b)| {
                near_segment(p, a, b, 9.) && line_clear(&run.layout.cover, a, p)
            })
        }
        Shape::Polar { poles, radius } => {
            let slot = match cue.elapsed {
                5 => 0,
                59 => 1,
                _ => return false,
            };
            dist2(p.0 - poles[slot].0, p.1 - poles[slot].1) > radius * radius
        }
        Shape::Collector { origin, .. } => cue.collector_front().is_some_and(|radius| {
            (dist2(p.0 - origin.0, p.1 - origin.1).sqrt() - radius).abs() <= 5.
                && line_clear(&run.layout.cover, origin, p)
        }),
    }
}

impl Run {
    pub fn from_guardian_wave_b(id: GuardianB) -> Self {
        let mut r = Self::from_bestiary_test(id.layout());
        r.guardian_wave_b_trial = Some(Encounter {
            id,
            status: Status::Fighting,
            cue: None,
            cycle: 0,
        });
        r
    }
    pub fn guardian_wave_b_status(&self) -> Option<Status> {
        self.guardian_wave_b_trial.map(|r| r.status)
    }
    pub(super) fn step_guardian_wave_b(&mut self, i: Input) -> bool {
        let Some(mut state) = self.guardian_wave_b_trial else {
            return false;
        };
        match state.status {
            Status::ExitTown(_) => return true,
            Status::Result(f) => {
                if i.confirm || i.escape {
                    state.status = Status::ExitTown(f);
                }
            }
            Status::Fighting => {
                if i.escape {
                    state.status = Status::ExitTown(Finish::Withdrawn);
                    self.mode = Mode::Dead;
                } else {
                    self.fight(i);
                    self.wave_b_boss_tick(&mut state, i.forge);
                    if self.hp == 0 {
                        state.status = Status::ExitTown(Finish::DefeatedHero);
                        self.mode = Mode::Dead;
                    } else if self.enemies.iter().all(|e| e.hp <= 0) {
                        state.status = Status::Result(Finish::DefeatedGuardian);
                        self.mode = Mode::Won;
                    }
                }
            }
        }
        if state.status != Status::Fighting {
            state.cue = None;
            self.shots.clear();
            self.hazards.clear();
            self.aim_target = None;
            self.spell_lock = None;
        }
        self.effects.retain_mut(|fx| {
            fx.ttl = fx.ttl.saturating_sub(1);
            fx.ttl > 0
        });
        self.guardian_wave_b_trial = Some(state);
        true
    }

    fn wave_b_boss_tick(&mut self, state: &mut Encounter, forge: bool) {
        if self.enemies.first().is_none_or(|e| e.hp <= 0) {
            return;
        }
        let Some(mut cue) = state.cue else {
            state.cue = Some(Cue {
                id: state.id,
                phase: Phase::Tell,
                elapsed: 0,
                shape: arena_shape(self, state.id, state.cycle),
            });
            return;
        };
        cue.elapsed += 1;
        let (tell, live, recovery) = state.id.timing();
        match cue.phase {
            Phase::Tell => {
                if let Shape::Collector {
                    origin: _,
                    rod,
                    drained,
                } = &mut cue.shape
                {
                    if !*drained
                        && forge
                        && dist2(self.px - rod.0, self.py - rod.1) <= 13. * 13.
                        && line_clear(&self.layout.cover, (self.px, self.py), *rod)
                    {
                        *drained = true;
                        self.effect(rod.0, rod.1, 18., 19, 5);
                        // Grounding opens this single window instead of replacing
                        // the boss fight: multiple fought cycles or attacks win.
                        self.damage(0, 3);
                    }
                }
                if cue.elapsed >= tell {
                    cue.phase = Phase::Live;
                    cue.elapsed = 0;
                }
            }
            Phase::Live if cue.elapsed >= live => {
                cue.phase = Phase::Recovery;
                cue.elapsed = 0;
            }
            Phase::Recovery if cue.elapsed >= recovery => {
                state.cycle = state.cycle.wrapping_add(1);
                cue.phase = Phase::Tell;
                cue.elapsed = 0;
                cue.shape = arena_shape(self, state.id, state.cycle);
            }
            _ => (),
        }
        if cue.phase == Phase::Live && cue_hits(self, cue) {
            self.hurt();
        }
        state.cue = Some(cue);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn direction(v: f32) -> i8 {
        if v.abs() > 3. { v.signum() as i8 } else { 0 }
    }
    fn walk(r: &mut Run, at: (f32, f32)) {
        for _ in 0..180 {
            if dist2(r.px - at.0, r.py - at.1) < 7. * 7. {
                return;
            }
            r.step(Input {
                dx: direction(at.0 - r.px),
                dy: direction(at.1 - r.py),
                ..Input::default()
            });
        }
        panic!("bad walk from {:?}", (r.px, r.py));
    }
    fn until_live(r: &mut Run, n: u8) {
        for _ in 0..180 {
            if r.guardian_wave_b_trial
                .and_then(|t| t.cue)
                .is_some_and(|c| c.phase == Phase::Live && c.elapsed >= n)
            {
                return;
            }
            r.step(Input::default());
        }
        panic!("did not reach expected phase {n}");
    }
    fn unlocked() -> GuardianDesk {
        let mut run = Run::new();
        let mut desk = GuardianDesk::default();
        run.step(Input {
            confirm: true,
            ..Input::default()
        });
        for e in &mut run.enemies {
            e.hp = 0;
        }
        run.step(Input::default());
        assert!(desk.recognize_ordinary_clear(&run));
        desk
    }
    #[test]
    fn distinct_wave_b_ids_roundtrip_and_page_routes_only_after_first_clear() {
        let mut board = DeskB::default();
        let unlocked = unlocked();
        for (n, id) in GuardianB::ALL.into_iter().enumerate() {
            assert_eq!(GuardianB::from_index(4 + n as u8), Some(id));
            assert!(board.launch(GuardianDesk::default(), id).is_none());
            let mut r = board.launch(unlocked, id).unwrap();
            assert_eq!(r.layout.title, id.sign());
            assert!(!r.is_campaign() && r.guardian_trial.is_none());
            r.step(Input {
                escape: true,
                ..Input::default()
            });
            assert_eq!(
                r.guardian_wave_b_status(),
                Some(Status::ExitTown(Finish::Withdrawn))
            );
            assert!(board.claim(&r).is_none());
        }
        assert_eq!(
            board.input(unlocked, -1, true, false),
            MenuAction::Start(GuardianB::Collector)
        );
        assert_eq!(DeskB::decode("gb1:16"), None);
    }
    #[test]
    fn sluice_two_varying_gaps_have_actual_walkable_transition() {
        let mut bad = Run::from_guardian_wave_b(GuardianB::Sluice);
        until_live(&mut bad, 30);
        assert!(bad.hp < HP);
        let mut r = Run::from_guardian_wave_b(GuardianB::Sluice);
        r.step(Input::default());
        walk(&mut r, (192., 100.));
        until_live(&mut r, 33);
        walk(&mut r, (192., 157.));
        until_live(&mut r, 82);
        assert_eq!(r.hp, HP);
    }
    #[test]
    fn deflector_locks_original_ray_and_second_leg_respects_cover() {
        let mut bad = Run::from_guardian_wave_b(GuardianB::Deflector);
        until_live(&mut bad, 16);
        assert!(bad.hp < HP);
        let mut r = Run::from_guardian_wave_b(GuardianB::Deflector);
        r.step(Input::default());
        walk(&mut r, (150., 179.));
        until_live(&mut r, 16);
        assert_eq!(r.hp, HP);
        let mut r = Run::from_guardian_wave_b(GuardianB::Deflector);
        r.layout.cover.push(Rect {
            x: 213,
            y: 144,
            w: 20,
            h: 8,
        });
        until_live(&mut r, 16);
        assert_eq!(r.hp, HP);
    }
    #[test]
    fn polar_platform_swaps_with_time_for_keyboard_only_traverse() {
        let mut bad = Run::from_guardian_wave_b(GuardianB::Polar);
        until_live(&mut bad, 5);
        assert!(bad.hp < HP);
        let mut r = Run::from_guardian_wave_b(GuardianB::Polar);
        r.step(Input::default());
        walk(&mut r, (155., 150.));
        until_live(&mut r, 7);
        walk(&mut r, (225., 123.));
        until_live(&mut r, 61);
        assert_eq!(r.hp, HP);
    }
    #[test]
    fn grounded_collector_loses_some_hp_once_and_keeps_fighting() {
        let mut bad = Run::from_guardian_wave_b(GuardianB::Collector);
        until_live(&mut bad, 3);
        assert!(bad.hp < HP);
        let mut r = Run::from_guardian_wave_b(GuardianB::Collector);
        r.step(Input::default());
        let hp = r.enemies[0].hp;
        walk(&mut r, (142., 168.));
        for _ in 0..4 {
            r.step(Input {
                forge: true,
                ..Input::default()
            });
        }
        assert_eq!(r.enemies[0].hp, hp - 3);
        until_live(&mut r, 40);
        assert_eq!(r.hp, HP);
        assert_eq!(r.guardian_wave_b_status(), Some(Status::Fighting));
    }
    #[test]
    fn real_gun_can_finish_guardian_and_receipt_never_repeats() {
        let mut desk = DeskB::default();
        let mut r = desk.launch(unlocked(), GuardianB::Deflector).unwrap();
        r.enemies[0].hp = 1; // Short fixture: still use real ballistic damage.
        for _ in 0..60 {
            r.step(Input {
                ay: -1,
                fire: true,
                ..Input::default()
            });
            if r.guardian_wave_b_status() == Some(Status::Result(Finish::DefeatedGuardian)) {
                break;
            }
        }
        assert_eq!(
            r.guardian_wave_b_status(),
            Some(Status::Result(Finish::DefeatedGuardian))
        );
        assert_eq!(desk.claim(&r), Some(GuardianB::Deflector));
        assert_eq!(desk.claim(&r), None);
        assert!(
            DeskB::decode(&desk.encode())
                .unwrap()
                .claimed(GuardianB::Deflector)
        );
        r.step(Input {
            confirm: true,
            ..Input::default()
        });
        assert_eq!(
            r.guardian_wave_b_status(),
            Some(Status::ExitTown(Finish::DefeatedGuardian))
        );
    }
}
