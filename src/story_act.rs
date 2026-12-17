// SPDX-License-Identifier: GPL-3.0-only
//! Optional, profile-local story rail. No rewards or campaign gates.
use crate::delve::{Mode, Run};
use crate::delve_layout::ENTRY;

pub const SAVE_FILE: &str = "story-act-v1.txt";
pub const STATION: (i32, i32) = ENTRY;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Act {
    #[default]
    Unheard,
    Searching,
    HasMembrane,
    Resolved(Choice),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    SoundIt,
    KeepIt,
}

impl Act {
    pub fn accept(&mut self) -> bool {
        if *self != Self::Unheard {
            return false;
        }
        *self = Self::Searching;
        true
    }

    pub fn station_visible(self, run: &Run) -> bool {
        self == Self::Searching
            && run.is_campaign()
            && run.room < 4
            && run.special_room == 0
            && run.side_event == u8::MAX
            && matches!(run.mode, Mode::Reward | Mode::Fork)
    }

    pub fn can_listen(self, run: &Run) -> bool {
        self.station_visible(run)
            && (run.px - STATION.0 as f32).powi(2) + (run.py - STATION.1 as f32).powi(2)
                <= 18.0_f32.powi(2)
    }

    pub fn take_membrane(&mut self, run: &Run) -> bool {
        if !self.can_listen(run) {
            return false;
        }
        *self = Self::HasMembrane;
        true
    }

    pub fn resolve(&mut self, choice: Choice) -> bool {
        if *self != Self::HasMembrane {
            return false;
        }
        *self = Self::Resolved(choice);
        true
    }

    pub fn encode(self) -> String {
        let state = match self {
            Self::Unheard => "unheard",
            Self::Searching => "searching",
            Self::HasMembrane => "membrane",
            Self::Resolved(Choice::SoundIt) => "sounded",
            Self::Resolved(Choice::KeepIt) => "kept",
        };
        format!("sparkshaft-story-act-v1\n{state}\n")
    }

    pub fn decode(contents: &str) -> Option<Self> {
        let mut lines = contents.lines();
        if lines.next()? != "sparkshaft-story-act-v1" {
            return None;
        }
        let value = match lines.next()? {
            "unheard" => Self::Unheard,
            "searching" => Self::Searching,
            "membrane" => Self::HasMembrane,
            "sounded" => Self::Resolved(Choice::SoundIt),
            "kept" => Self::Resolved(Choice::KeepIt),
            _ => return None,
        };
        lines.next().is_none().then_some(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::delve::Input;

    #[test]
    fn both_endings_are_reachable_through_a_real_first_clear_without_changing_run() {
        for choice in [Choice::SoundIt, Choice::KeepIt] {
            let mut act = Act::default();
            let mut run = Run::default();
            assert!(!act.resolve(choice));
            assert!(act.accept());
            assert!(!act.accept());
            run.resume_seeded(0, 0, 1, 23);
            assert!(!act.take_membrane(&run));
            for enemy in &mut run.enemies {
                enemy.hp = 0;
            }
            run.step(Input::default());
            assert!(act.station_visible(&run));
            run.px += 40.;
            assert!(!act.take_membrane(&run));
            (run.px, run.py) = (STATION.0 as f32, STATION.1 as f32);
            let before = (run.room, run.mode, run.hp, run.kills);
            assert!(act.take_membrane(&run));
            assert!(!act.take_membrane(&run));
            assert_eq!(Act::decode(&act.encode()), Some(Act::HasMembrane));
            assert!(act.resolve(choice));
            assert!(!act.resolve(choice));
            assert_eq!((run.room, run.mode, run.hp, run.kills), before);
            assert_eq!(Act::decode(&act.encode()), Some(Act::Resolved(choice)));
        }
    }

    #[test]
    fn wrong_modes_and_rooms_never_require_the_act() {
        let act = Act::Searching;
        let mut run = Run::default();
        run.resume_seeded(3, 0, 1, 23);
        run.mode = Mode::Fork;
        assert!(act.station_visible(&run));
        run.special_room = 1;
        assert!(!act.station_visible(&run));
        run.special_room = 0;
        run.side_event = 1;
        assert!(!act.station_visible(&run));
        run.side_event = u8::MAX;
        run.room = 4;
        assert!(!act.station_visible(&run));
        run.room = 0;
        run.contract = Some(0);
        assert!(!act.station_visible(&run));
        run.contract = None;
        run.endless_floor = 1;
        assert!(!act.station_visible(&run));
    }

    #[test]
    fn strict_decode_preserves_legacy_and_rejects_corruption() {
        for state in [Act::Unheard, Act::Searching, Act::HasMembrane] {
            assert_eq!(Act::decode(&state.encode()), Some(state));
        }
        for bad in [
            "",
            "sparkshaft-story-act-v1\nunknown\n",
            "sparkshaft-story-act-v1\nkept\nextra\n",
        ] {
            assert_eq!(Act::decode(bad), None);
        }
    }
}

pub const ACT_TWO_FILE: &str = "story-act-2-v1.txt";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Relay {
    #[default]
    Dormant,
    Seeking,
    Returning,
    Grounded,
    Reported,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Device {
    Exciter,
    Ground,
}

impl Act {
    pub fn ending(self) -> Option<Choice> {
        match self {
            Self::Resolved(choice) => Some(choice),
            _ => None,
        }
    }
}

impl Relay {
    pub fn begin(&mut self, act: Act) -> bool {
        if *self != Self::Dormant || act.ending().is_none() {
            return false;
        }
        *self = Self::Seeking;
        true
    }

    pub fn report(&mut self, act: Act) -> bool {
        if *self != Self::Grounded || act.ending().is_none() {
            return false;
        }
        *self = Self::Reported;
        true
    }

    pub fn visible(self, act: Act, run: &Run) -> bool {
        act.ending().is_some()
            && matches!(self, Self::Seeking | Self::Returning)
            && run.is_campaign()
            && run.room < 4
            && run.special_room == 0
            && run.side_event == u8::MAX
            && matches!(run.mode, Mode::Reward | Mode::Fork)
    }

    pub fn spot(choice: Choice, device: Device) -> (i32, i32) {
        let right = matches!(choice, Choice::KeepIt) ^ matches!(device, Device::Ground);
        (ENTRY.0 + if right { 43 } else { -43 }, ENTRY.1)
    }

    pub fn nearby(self, act: Act, run: &Run) -> Option<Device> {
        let choice = act.ending().filter(|_| self.visible(act, run))?;
        [Device::Exciter, Device::Ground]
            .into_iter()
            .find(|&device| {
                let (x, y) = Self::spot(choice, device);
                (run.px - x as f32).powi(2) + (run.py - y as f32).powi(2) <= 16.0_f32.powi(2)
            })
    }

    /// Wrong order is a safe, observable result, not a reset or a cost.
    pub fn press(&mut self, act: Act, run: &Run) -> Option<Device> {
        let device = self.nearby(act, run)?;
        *self = match (*self, device) {
            (Self::Seeking, Device::Exciter) => Self::Returning,
            (Self::Returning, Device::Ground) => Self::Grounded,
            _ => *self,
        };
        Some(device)
    }

    pub fn encode(self) -> String {
        let value = match self {
            Self::Dormant => "dormant",
            Self::Seeking => "seeking",
            Self::Returning => "returning",
            Self::Grounded => "grounded",
            Self::Reported => "reported",
        };
        format!("sparkshaft-story-act-2-v1\n{value}\n")
    }

    pub fn decode(contents: &str) -> Option<Self> {
        let mut lines = contents.lines();
        if lines.next()? != "sparkshaft-story-act-2-v1" {
            return None;
        }
        let state = match lines.next()? {
            "dormant" => Self::Dormant,
            "seeking" => Self::Seeking,
            "returning" => Self::Returning,
            "grounded" => Self::Grounded,
            "reported" => Self::Reported,
            _ => return None,
        };
        lines.next().is_none().then_some(state)
    }
}

#[cfg(test)]
mod relay_tests {
    use super::*;
    use crate::delve::Input;

    fn walk(run: &mut Run, x: i32) {
        for _ in 0..135 {
            if (run.px - x as f32).abs() < 5.0 {
                return;
            }
            run.step(Input {
                dx: if run.px < x as f32 { 1 } else { -1 },
                ..Input::default()
            });
        }
        panic!(
            "fixture blocked at ({}, {}) while walking to {x}",
            run.px, run.py
        );
    }

    #[test]
    fn relay_is_walkable_in_both_directions_and_reloads_between_devices() {
        for choice in [Choice::SoundIt, Choice::KeepIt] {
            let act = Act::Resolved(choice);
            let mut relay = Relay::default();
            assert!(!relay.begin(Act::HasMembrane));
            assert!(relay.begin(act));
            let mut run = Run::default();
            run.resume_seeded(0, 0, 1, 21);
            assert_eq!(relay.press(act, &run), None);
            run.enemies.clear();
            run.step(Input::default());
            if run.mode == Mode::Reward {
                run.step(Input {
                    confirm: true,
                    ..Input::default()
                });
            }
            assert_eq!(run.mode, Mode::Fork);
            let before = (run.hp, run.kills, run.room);
            walk(&mut run, Relay::spot(choice, Device::Ground).0);
            assert_eq!(relay.press(act, &run), Some(Device::Ground));
            assert_eq!(relay, Relay::Seeking);
            walk(&mut run, Relay::spot(choice, Device::Exciter).0);
            assert_eq!(relay.press(act, &run), Some(Device::Exciter));
            relay = Relay::decode(&relay.encode()).unwrap();
            assert_eq!(relay, Relay::Returning);
            walk(&mut run, Relay::spot(choice, Device::Ground).0);
            assert_eq!(relay.press(act, &run), Some(Device::Ground));
            assert!(relay.report(act));
            assert!(!relay.report(act));
            assert_eq!(Relay::decode(&relay.encode()), Some(Relay::Reported));
            assert_eq!((run.hp, run.kills, run.room), before);
        }
    }
}

pub const ACT_THREE_FILE: &str = "story-act-3-v1.txt";
pub const WATCH_TICKS: u8 = 24;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Roster {
    #[default]
    Unheard,
    Observing,
    Witnessed(Witness),
    Decided(Witness, Recipient),
    Warned(Witness, Recipient),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Witness {
    Print,
    Lamp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recipient {
    Sonya,
    Foma,
}

/// A local dwell meter, not saved: exiting the marked spot simply stops the
/// observation. Once observed, the clue is durable via `Roster`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Observation {
    mark: Option<(u64, usize, u8, Witness)>,
    pub ticks: u8,
}

impl Witness {
    pub const ALL: [Self; 2] = [Self::Print, Self::Lamp];

    pub fn spot(self) -> (i32, i32) {
        (
            ENTRY.0 + if self == Self::Print { -43 } else { 43 },
            ENTRY.1,
        )
    }

    fn id(self) -> &'static str {
        match self {
            Self::Print => "print",
            Self::Lamp => "lamp",
        }
    }
}

impl Roster {
    pub fn begin(&mut self, relay: Relay) -> bool {
        if *self != Self::Unheard || relay != Relay::Reported {
            return false;
        }
        *self = Self::Observing;
        true
    }

    pub fn visible(self, run: &Run) -> bool {
        self == Self::Observing
            && run.is_campaign()
            && run.room < 4
            && run.special_room == 0
            && run.side_event == u8::MAX
            && run.mode == Mode::Fork
    }

    pub fn near(self, run: &Run) -> Option<Witness> {
        if !self.visible(run) {
            return None;
        }
        Witness::ALL.into_iter().find(|mark| {
            let (x, y) = mark.spot();
            (run.px - x as f32).powi(2) + (run.py - y as f32).powi(2) <= 13.0_f32.powi(2)
        })
    }

    pub fn watch(&mut self, timer: &mut Observation, run: &Run, walking: bool) -> Option<Witness> {
        let Some(witness) = self.near(run).filter(|_| !walking) else {
            *timer = Observation::default();
            return None;
        };
        let mark = (run.run_seed, run.room, run.route, witness);
        if timer.mark != Some(mark) {
            *timer = Observation {
                mark: Some(mark),
                ticks: 0,
            };
        }
        timer.ticks += 1;
        if timer.ticks < WATCH_TICKS {
            return None;
        }
        *self = Self::Witnessed(witness);
        *timer = Observation::default();
        Some(witness)
    }

    pub fn warn(&mut self, recipient: Recipient) -> bool {
        let Self::Witnessed(witness) = *self else {
            return false;
        };
        *self = Self::Decided(witness, recipient);
        true
    }

    pub fn deliver(&mut self, at: Recipient) -> bool {
        let Self::Decided(witness, target) = *self else {
            return false;
        };
        if at != target {
            return false;
        }
        *self = Self::Warned(witness, at);
        true
    }

    pub fn encode(self) -> String {
        let state = match self {
            Self::Unheard => "unheard".to_string(),
            Self::Observing => "observing".to_string(),
            Self::Witnessed(mark) => mark.id().to_string(),
            Self::Decided(mark, recipient) | Self::Warned(mark, recipient) => format!(
                "{} {}{}",
                mark.id(),
                match recipient {
                    Recipient::Sonya => "sonya",
                    Recipient::Foma => "foma",
                },
                if matches!(self, Self::Warned(_, _)) {
                    "-warned"
                } else {
                    ""
                },
            ),
        };
        format!("sparkshaft-story-act-3-v1\n{state}\n")
    }

    pub fn decode(contents: &str) -> Option<Self> {
        let mut lines = contents.lines();
        if lines.next()? != "sparkshaft-story-act-3-v1" {
            return None;
        }
        let row = lines.next()?;
        if lines.next().is_some() {
            return None;
        }
        match row {
            "unheard" => Some(Self::Unheard),
            "observing" => Some(Self::Observing),
            _ => {
                let (key, to) = row
                    .split_once(' ')
                    .map_or((row, None), |(key, to)| (key, Some(to)));
                let mark = match key {
                    "print" => Witness::Print,
                    "lamp" => Witness::Lamp,
                    _ => return None,
                };
                match to {
                    None => Some(Self::Witnessed(mark)),
                    Some("sonya") => Some(Self::Decided(mark, Recipient::Sonya)),
                    Some("sonya-warned") => Some(Self::Warned(mark, Recipient::Sonya)),
                    Some("foma") => Some(Self::Decided(mark, Recipient::Foma)),
                    Some("foma-warned") => Some(Self::Warned(mark, Recipient::Foma)),
                    _ => None,
                }
            }
        }
    }
}

#[cfg(test)]
mod roster_tests {
    use super::*;
    use crate::delve::Input;

    #[test]
    fn actual_walking_reaches_either_observation_and_resume_keeps_only_chosen_clue() {
        for witness in Witness::ALL {
            let mut roster = Roster::default();
            assert!(!roster.begin(Relay::Grounded));
            assert!(roster.begin(Relay::Reported));
            let mut run = Run::default();
            run.resume_seeded(0, 0, 1, 39);
            let mut timer = Observation::default();
            assert_eq!(roster.watch(&mut timer, &run, false), None);
            run.enemies.clear();
            run.step(Input::default());
            if run.mode == Mode::Reward {
                run.step(Input {
                    confirm: true,
                    ..Input::default()
                });
            }
            assert_eq!(run.mode, Mode::Fork);
            let before = (run.hp, run.kills, run.room);
            let direction = if witness == Witness::Print { -1 } else { 1 };
            for _ in 0..100 {
                run.step(Input {
                    dx: direction,
                    ..Input::default()
                });
                assert_eq!(roster.watch(&mut timer, &run, true), None);
                if roster.near(&run) == Some(witness) {
                    break;
                }
            }
            assert_eq!(roster.near(&run), Some(witness));
            for _ in 1..WATCH_TICKS {
                assert_eq!(roster.watch(&mut timer, &run, false), None);
            }
            assert_eq!(roster.watch(&mut timer, &run, true), None);
            assert_eq!(timer.ticks, 0);
            for _ in 1..WATCH_TICKS {
                roster.watch(&mut timer, &run, false);
            }
            assert_eq!(roster.watch(&mut timer, &run, false), Some(witness));
            let saved = Roster::decode(&roster.encode()).unwrap();
            assert_eq!(saved, Roster::Witnessed(witness));
            for recipient in [Recipient::Sonya, Recipient::Foma] {
                let mut copy = saved;
                assert!(copy.warn(recipient));
                assert!(!copy.warn(recipient));
                assert_eq!(
                    Roster::decode(&copy.encode()),
                    Some(Roster::Decided(witness, recipient))
                );
                assert!(copy.deliver(recipient));
                assert_eq!(
                    Roster::decode(&copy.encode()),
                    Some(Roster::Warned(witness, recipient))
                );
            }
            assert_eq!(before, (run.hp, run.kills, run.room));
        }
    }
}
