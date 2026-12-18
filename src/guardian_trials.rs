// SPDX-License-Identifier: GPL-3.0-only
//! Optional encounters: separate town desk, receipts and arena routing.
use super::*;
use extra_guardians::{GuardianId, Phase, Shape};

pub const DOOR_SIGN: &str = "ДИСПЕТЧЕРСКАЯ ИСПЫТАНИЙ";
pub const LOCKED_HINT: &str = "ПОСЛЕ ПЕРВОЙ ОБЫЧНОЙ ЗАЧИСТКИ";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TrialId {
    Ground,
    Press,
    Rails,
    Echo,
}
impl TrialId {
    pub const ALL: [Self; 4] = [Self::Ground, Self::Press, Self::Rails, Self::Echo];
    pub fn guardian(self) -> GuardianId {
        match self {
            Self::Ground => GuardianId::LinkWarden,
            Self::Press => GuardianId::PressMaster,
            Self::Rails => GuardianId::RailWeaver,
            Self::Echo => GuardianId::EchoKeeper,
        }
    }
    pub fn sign(self) -> &'static str {
        match self {
            Self::Ground => "ЗАЗЕМЛЁННОЕ ЗВЕНО",
            Self::Press => "ПОПЕРЕЧНЫЙ ПРЕСС",
            Self::Rails => "ОБХОДНОЙ ПУТЬ",
            Self::Echo => "ЖУРНАЛ ЭХА",
        }
    }
    fn bit(self) -> u8 {
        1 << (self as u8)
    }
    pub fn layout(self) -> Layout {
        let b = |x, y, w, h| Rect { x, y, w, h };
        let (zone, cover, x, y) = match self {
            Self::Ground => (0, vec![b(100, 102, 25, 19), b(258, 102, 25, 19)], 192, 92),
            Self::Press => (1, vec![b(82, 96, 30, 12), b(274, 155, 30, 12)], 192, 88),
            Self::Rails => (2, vec![b(132, 116, 18, 35), b(234, 116, 18, 35)], 192, 88),
            Self::Echo => (3, vec![b(110, 99, 24, 15), b(245, 98, 24, 15)], 192, 87),
        };
        Layout {
            zone,
            title: self.sign(),
            cover,
            spawn: vec![(x, y, 4)],
            boss: true,
            rest: false,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Finish {
    DefeatedGuardian,
    Grounded,
    Restored,
    DefeatedHero,
    Withdrawn,
}
impl Finish {
    pub fn victory(self) -> bool {
        matches!(
            self,
            Self::DefeatedGuardian | Self::Grounded | Self::Restored
        )
    }
    pub fn alternate(self) -> bool {
        matches!(self, Self::Grounded | Self::Restored)
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Status {
    Fighting,
    Result(Finish),
    ExitTown(Finish),
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DispatcherMenu {
    cursor: usize,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MenuAction {
    Stay,
    Locked,
    BackTown,
    Start(TrialId),
}
impl DispatcherMenu {
    pub fn selected(self) -> TrialId {
        TrialId::ALL[self.cursor]
    }
    pub fn input(&mut self, desk: GuardianDesk, nav: i8, enter: bool, escape: bool) -> MenuAction {
        if escape {
            return MenuAction::BackTown;
        }
        self.cursor = (self.cursor as i8 + nav.signum()).rem_euclid(4) as usize;
        if !enter {
            MenuAction::Stay
        } else if !desk.unlocked() {
            MenuAction::Locked
        } else {
            MenuAction::Start(self.selected())
        }
    }
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct GuardianDesk {
    unlocked: bool,
    claimed: u8,
    alternate: u8,
}

impl GuardianDesk {
    /// Migrate only verified persisted ordinary campaign progress.
    pub fn recognize_prior_clear(&mut self, proven: bool) -> bool {
        if proven && !self.unlocked {
            self.unlocked = true;
            true
        } else {
            false
        }
    }
    pub fn unlocked(self) -> bool {
        self.unlocked
    }
    /// Adapter first validates that the event is an already-cleared ordinary
    /// campaign room (not a contract, lesson, boss, or an endless challenge).
    pub fn recognize_ordinary_clear(&mut self, run: &Run) -> bool {
        if self.unlocked
            || !run.is_campaign()
            || run.layout.boss
            || run.layout.rest
            || !matches!(run.mode, Mode::Reward | Mode::Fork)
            || run.enemies.is_empty()
            || run.enemies.iter().any(|e| e.hp > 0)
        {
            return false;
        }
        self.unlocked = true;
        true
    }
    pub fn launch(self, id: TrialId) -> Option<Run> {
        self.unlocked.then(|| Run::from_guardian_trial(id))
    }
    pub fn claimed(self, id: TrialId) -> bool {
        self.claimed & id.bit() != 0
    }
    pub fn alternate(self, id: TrialId) -> bool {
        self.alternate & id.bit() != 0
    }
    pub fn claim(&mut self, run: &Run) -> Option<Finish> {
        if !self.unlocked {
            return None;
        }
        let trial = run.guardian_trial.as_ref()?;
        let (Status::Result(finish) | Status::ExitTown(finish)) = trial.status else {
            return None;
        };
        if !finish.victory()
            || self.claimed(trial.id) && (!finish.alternate() || self.alternate(trial.id))
        {
            return None;
        }
        self.claimed |= trial.id.bit();
        if finish.alternate() {
            self.alternate |= trial.id.bit();
        }
        Some(finish)
    }
    pub fn encode(self) -> String {
        format!(
            "gd1:{}:{}:{}",
            u8::from(self.unlocked),
            self.claimed,
            self.alternate
        )
    }
    pub fn decode(raw: &str) -> Option<Self> {
        let [tag, open, claimed, alternate]: [&str; 4] =
            raw.split(':').take(5).collect::<Vec<_>>().try_into().ok()?;
        if tag != "gd1" {
            return None;
        }
        let unlocked = match open {
            "0" => false,
            "1" => true,
            _ => return None,
        };
        let claimed: u8 = claimed.parse().ok()?;
        let alternate: u8 = alternate.parse().ok()?;
        if claimed & !15 != 0
            || alternate & !9 != 0
            || alternate & !claimed != 0
            || !unlocked && claimed != 0
        {
            return None;
        }
        Some(Self {
            unlocked,
            claimed,
            alternate,
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Console {
    pub at: (f32, f32),
    pub order: usize,
    pub lit: bool,
}
const ECHO: [(f32, f32); 3] = [(136., 158.), (192., 150.), (248., 158.)];
const ECHO_ORDER: [usize; 3] = [1, 0, 2];
#[derive(Clone, Copy, Debug)]
pub struct TrialState {
    pub id: TrialId,
    pub status: Status,
    progress: usize,
    used_recovery: bool,
}
impl TrialState {
    pub fn progress(self) -> usize {
        self.progress
    }
}
impl Run {
    pub fn from_guardian_trial(id: TrialId) -> Self {
        let mut run = Self::from_bestiary_test(id.layout());
        run.guardian_trial = Some(TrialState {
            id,
            status: Status::Fighting,
            progress: 0,
            used_recovery: false,
        });
        run
    }
    pub fn guardian_trial_status(&self) -> Option<Status> {
        self.guardian_trial.as_ref().map(|trial| trial.status)
    }

    pub fn guardian_consoles(&self) -> Vec<Console> {
        let Some(trial) = self.guardian_trial else {
            return Vec::new();
        };
        if trial.status != Status::Fighting {
            return Vec::new();
        }
        match trial.id {
            TrialId::Ground => {
                let Some(cue) = self.extra_guardians.cue() else {
                    return Vec::new();
                };
                if cue.phase != Phase::Recovery || trial.used_recovery {
                    return Vec::new();
                }
                if let Shape::PairedLanes {
                    center, vertical, ..
                } = cue.shape
                {
                    let pos = if vertical {
                        (center, 176.)
                    } else {
                        (192., center)
                    };
                    if !blocked(&self.layout.cover, pos.0, pos.1, PLAYER_R) {
                        return vec![Console {
                            at: pos,
                            order: trial.progress + 1,
                            lit: true,
                        }];
                    }
                }
                Vec::new()
            }
            TrialId::Echo => ECHO
                .into_iter()
                .enumerate()
                .map(|(i, at)| {
                    let order = ECHO_ORDER.iter().position(|&k| k == i).unwrap_or(0) + 1;
                    Console {
                        at,
                        order,
                        lit: order <= trial.progress,
                    }
                })
                .collect(),
            _ => Vec::new(),
        }
    }

    /// Return true when the independent encounter consumed the whole step.
    pub(super) fn step_guardian_trial(&mut self, input: Input) -> bool {
        let Some(mut trial) = self.guardian_trial else {
            return false;
        };
        let finish = match trial.status {
            Status::Result(finish) => {
                if input.confirm || input.escape {
                    trial.status = Status::ExitTown(finish);
                }
                self.guardian_trial = Some(trial);
                return true;
            }
            Status::ExitTown(_) => return true,
            Status::Fighting if input.escape => Some(Finish::Withdrawn),
            Status::Fighting => {
                // Resolve the fight normally before using the trial adapter
                // so these are actual movement, shots, stamina and hurt ticks.
                self.fight(input);
                self.extra_guardian_frame(trial.id.guardian(), 0);
                if self.hp == 0 {
                    Some(Finish::DefeatedHero)
                } else if self.enemies.iter().all(|e| e.hp <= 0) {
                    Some(Finish::DefeatedGuardian)
                } else {
                    if self
                        .extra_guardians
                        .cue()
                        .is_none_or(|cue| cue.phase != Phase::Recovery)
                    {
                        trial.used_recovery = false;
                    }
                    // Displayed consoles are recomputed against the actual
                    // frame just rendered, never part of the campaign save.
                    self.guardian_trial = Some(trial);
                    if input.forge
                        && let Some(marker) = self.guardian_consoles().into_iter().find(|m| {
                            dist2(self.px - m.at.0, self.py - m.at.1) < 15. * 15.
                                && line_clear(&self.layout.cover, (self.px, self.py), m.at)
                        })
                    {
                        match trial.id {
                            TrialId::Ground => {
                                trial.progress += 1;
                                trial.used_recovery = true;
                                self.effect(marker.at.0, marker.at.1, 14., 17, 5);
                            }
                            TrialId::Echo => {
                                trial.progress = if marker.order == trial.progress + 1 {
                                    trial.progress + 1
                                } else if marker.order == 1 {
                                    1
                                } else {
                                    0
                                };
                                self.effect(
                                    marker.at.0,
                                    marker.at.1,
                                    12.,
                                    16,
                                    if marker.order == trial.progress { 5 } else { 4 },
                                );
                            }
                            _ => (),
                        }
                    }
                    match (trial.id, trial.progress) {
                        (TrialId::Ground, 2) => Some(Finish::Grounded),
                        (TrialId::Echo, 3) => Some(Finish::Restored),
                        _ => None,
                    }
                }
            }
        };
        if let Some(finish) = finish {
            self.mode = if finish.victory() {
                Mode::Won
            } else {
                Mode::Dead
            };
            trial.status = if finish.victory() {
                Status::Result(finish)
            } else {
                Status::ExitTown(finish)
            };
            self.aim_target = None;
            self.spell_lock = None;
            self.shots.clear();
            self.hazards.clear();
            self.extra_guardians = Default::default();
        }
        self.guardian_trial = Some(trial);
        // Run::step returns early, so preserve its usual effect lifetime.
        self.effects.retain_mut(|fx| {
            fx.ttl = fx.ttl.saturating_sub(1);
            fx.ttl > 0
        });
        true
    }

    pub(super) fn extra_guardian_slot(&self, n: usize) -> bool {
        n == 0
            && self
                .guardian_program
                .is_some_and(|t| t.status == Status::Fighting)
            || n == 0
                && self
                    .guardian_wave_c_trial
                    .is_some_and(|t| t.status == Status::Fighting)
            || n == 0
                && self
                    .guardian_wave_b_trial
                    .is_some_and(|t| t.status == Status::Fighting)
            || n == 0
                && self
                    .guardian_trial
                    .is_some_and(|t| t.status == Status::Fighting)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unlocked() -> GuardianDesk {
        let mut profile = GuardianDesk::default();
        let mut ordinary = Run::new();
        ordinary.step(Input {
            confirm: true,
            ..Input::default()
        });
        assert!(!profile.recognize_ordinary_clear(&ordinary));
        for e in &mut ordinary.enemies {
            e.hp = 0;
        }
        ordinary.step(Input::default());
        assert!(profile.recognize_ordinary_clear(&ordinary));
        assert!(!profile.recognize_ordinary_clear(&ordinary));
        profile
    }
    fn walk(r: &mut Run, at: (f32, f32)) {
        for _ in 0..180 {
            if dist2(r.px - at.0, r.py - at.1) < 9. * 9. {
                return;
            }
            let dx = if (r.px - at.0).abs() > 4. {
                (at.0 - r.px).signum() as i8
            } else {
                0
            };
            let dy = if (r.py - at.1).abs() > 4. {
                (at.1 - r.py).signum() as i8
            } else {
                0
            };
            r.step(Input {
                dx,
                dy,
                ..Input::default()
            });
        }
        panic!("console unreachable: {:?} from {:?}", at, (r.px, r.py));
    }
    fn forge(r: &mut Run) {
        r.step(Input {
            forge: true,
            ..Input::default()
        });
    }
    #[test]
    fn all_four_dispatcher_routes_are_reachable_after_genuine_first_clear_only() {
        for id in TrialId::ALL {
            assert!(GuardianDesk::default().launch(id).is_none());
        }
        let mut desk = unlocked();
        for id in TrialId::ALL {
            let mut r = desk.launch(id).unwrap();
            assert_eq!(r.layout.title, id.sign());
            assert_eq!(r.guardian_trial_status(), Some(Status::Fighting));
            assert!(!r.is_campaign() && r.trial.is_none() && r.contract.is_none());
            r.step(Input::default());
            assert_eq!(r.extra_guardians.cue().unwrap().id, id.guardian());
            r.step(Input {
                escape: true,
                ..Input::default()
            });
            assert_eq!(
                r.guardian_trial_status(),
                Some(Status::ExitTown(Finish::Withdrawn))
            );
            assert!(desk.claim(&r).is_none());
        }
    }

    #[test]
    fn dispatcher_menu_wraps_and_rejects_start_while_locked() {
        let locked = GuardianDesk::default();
        let desk = unlocked();
        let mut menu = DispatcherMenu::default();
        assert_eq!(menu.input(locked, 0, true, false), MenuAction::Locked);
        assert_eq!(
            menu.input(desk, -1, true, false),
            MenuAction::Start(TrialId::Echo)
        );
        assert_eq!(
            menu.input(desk, 1, true, false),
            MenuAction::Start(TrialId::Ground)
        );
        assert_eq!(menu.input(desk, 1, true, true), MenuAction::BackTown);
    }

    #[test]
    fn two_locked_ground_windows_end_the_fight_with_live_boss() {
        let mut desk = unlocked();
        let mut r = desk.launch(TrialId::Ground).unwrap();
        let boss_hp = r.enemies[0].hp;
        for expected in 1..=2 {
            r.step(Input::default());
            while let Some(cue) = r.extra_guardians.cue() {
                if cue.phase == Phase::Tell
                    && let Shape::PairedLanes {
                        center, vertical, ..
                    } = cue.shape
                {
                    walk(
                        &mut r,
                        if vertical {
                            (center, 176.)
                        } else {
                            (192., center)
                        },
                    );
                }
                if let Some(marker) = r.guardian_consoles().first().copied() {
                    walk(&mut r, marker.at);
                    forge(&mut r);
                    assert_eq!(r.guardian_trial.unwrap().progress(), expected);
                    break;
                }
                r.step(Input::default());
            }
            if expected == 1 {
                forge(&mut r);
                assert_eq!(r.guardian_trial.unwrap().progress(), 1);
            }
        }
        assert_eq!(r.enemies[0].hp, boss_hp);
        assert_eq!(
            r.guardian_trial_status(),
            Some(Status::Result(Finish::Grounded))
        );
        assert_eq!(desk.claim(&r), Some(Finish::Grounded));
        assert!(desk.claim(&r).is_none());
        r.step(Input {
            confirm: true,
            ..Input::default()
        });
        assert_eq!(
            r.guardian_trial_status(),
            Some(Status::ExitTown(Finish::Grounded))
        );
        assert_eq!(GuardianDesk::decode(&desk.encode()), Some(desk));
    }

    #[test]
    fn echo_note_sequence_is_a_pacifist_exit_and_bad_order_not_a_win() {
        let mut desk = unlocked();
        let mut r = desk.launch(TrialId::Echo).unwrap();
        let boss_hp = r.enemies[0].hp;
        walk(&mut r, ECHO[2]);
        forge(&mut r);
        assert_eq!(r.guardian_trial.unwrap().progress(), 0);
        for idx in ECHO_ORDER {
            walk(&mut r, ECHO[idx]);
            forge(&mut r);
        }
        assert_eq!(
            r.guardian_trial_status(),
            Some(Status::Result(Finish::Restored))
        );
        assert_eq!(r.enemies[0].hp, boss_hp);
        assert_eq!(desk.claim(&r), Some(Finish::Restored));
        assert!(desk.alternate(TrialId::Echo));
    }

    #[test]
    fn losing_real_hp_exits_without_receipt_and_do_not_restart_in_arena() {
        let mut desk = unlocked();
        let mut r = desk.launch(TrialId::Press).unwrap();
        for _ in 0..1500 {
            r.step(Input::default());
            if r.guardian_trial_status() == Some(Status::ExitTown(Finish::DefeatedHero)) {
                break;
            }
        }
        assert_eq!(r.hp, 0);
        assert!(desk.claim(&r).is_none());
        r.step(Input {
            confirm: true,
            ..Input::default()
        });
        assert_eq!(
            r.guardian_trial_status(),
            Some(Status::ExitTown(Finish::DefeatedHero))
        );
    }
}
