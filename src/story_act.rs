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
