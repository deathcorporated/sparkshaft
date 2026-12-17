// SPDX-License-Identifier: GPL-3.0-only
//! Optional combat pockets. No campaign rewards, writes or timers.
use crate::{
    delve::{Input, Mode, Run},
    delve_layout::{Layout, Rect},
    story_act::{Recipient, Roster, Witness},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Episode {
    Echo,
    Outpost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Case {
    pub episode: Episode,
    pub witness: Witness,
    pub recipient: Recipient,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Sweep,
    Inspect,
    Shielded,
    Grounded,
    Won,
    Lost,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    pub echo_done: bool,
    pub outpost_done: bool,
}

impl Episode {
    pub fn file(self) -> &'static str {
        match self {
            Self::Echo => "story-act-4-v1.txt",
            Self::Outpost => "story-act-5-v1.txt",
        }
    }

    pub fn encode(self) -> &'static str {
        match self {
            Self::Echo => "sparkshaft-story-act-4-v1\nrepaired\n",
            Self::Outpost => "sparkshaft-story-act-5-v1\nsecured\n",
        }
    }

    pub fn completed(self, text: &str) -> bool {
        text.lines().eq(self.encode().lines())
    }
}

impl Progress {
    pub fn available(self, roster: Roster, run: &Run) -> Option<Case> {
        let Roster::Warned(witness, recipient) = roster else {
            return None;
        };
        if self.outpost_done
            || !run.is_campaign()
            || run.mode != Mode::Fork
            || run.room >= 4
            || run.special_room != 0
            || run.side_event != u8::MAX
        {
            return None;
        }
        Some(Case {
            episode: if self.echo_done {
                Episode::Outpost
            } else {
                Episode::Echo
            },
            witness,
            recipient,
        })
    }

    pub fn mark(&mut self, episode: Episode) {
        match episode {
            Episode::Echo => self.echo_done = true,
            Episode::Outpost if self.echo_done => self.outpost_done = true,
            Episode::Outpost => {}
        }
    }
}

pub const STORY_TRIAL: usize = usize::MAX;
pub const PORTAL: (i32, i32) = (192, 180);

impl Case {
    pub fn near_portal(self, run: &Run) -> bool {
        near(run, PORTAL, 17.)
    }

    pub fn scene_spot(self) -> (i32, i32) {
        let right = match self.episode {
            Episode::Echo => self.witness == Witness::Lamp,
            Episode::Outpost => self.recipient == Recipient::Sonya,
        };
        (if right { 267 } else { 117 }, 82)
    }

    pub fn title(self) -> &'static str {
        match self.episode {
            Episode::Echo => "ЛОЖНЫЙ ОТКЛИК",
            Episode::Outpost => "ПОСЛЕДНИЙ ФОРПОСТ",
        }
    }
}

pub struct Battle {
    pub case: Case,
    pub phase: Phase,
}

fn near(run: &Run, (x, y): (i32, i32), range: f32) -> bool {
    (run.px - x as f32).powi(2) + (run.py - y as f32).powi(2) <= range.powi(2)
}

impl Battle {
    pub fn start(case: Case) -> (Self, Run) {
        let (layout, phase) = match case.episode {
            Episode::Echo => (
                Layout {
                    zone: 0,
                    title: case.title(),
                    boss: false,
                    rest: false,
                    cover: vec![
                        Rect {
                            x: 116,
                            y: 105,
                            w: 52,
                            h: 16,
                        },
                        Rect {
                            x: 216,
                            y: 105,
                            w: 52,
                            h: 16,
                        },
                    ],
                    spawn: vec![(100, 91, 13), (285, 91, 13), (193, 126, 9)],
                },
                Phase::Sweep,
            ),
            Episode::Outpost => (
                Layout {
                    zone: 1,
                    title: case.title(),
                    boss: false,
                    rest: false,
                    cover: vec![
                        Rect {
                            x: 129,
                            y: 112,
                            w: 18,
                            h: 38,
                        },
                        Rect {
                            x: 237,
                            y: 112,
                            w: 18,
                            h: 38,
                        },
                    ],
                    spawn: vec![(192, 72, 31), (90, 114, 15), (294, 114, 16)],
                },
                Phase::Shielded,
            ),
        };
        let mut run = Run::from_bestiary_test(layout);
        // Stops the production combat state machine at Won instead of issuing
        // campaign rewards. This isolated Run is never passed to reward_after_tick.
        run.trial = Some(STORY_TRIAL);
        run.spells_unlocked = 0;
        run.props.clear();
        (Self { case, phase }, run)
    }

    pub fn step(&mut self, run: &mut Run, input: Input) {
        match self.phase {
            Phase::Inspect => {
                // Re-use the same cover-aware motion with no fire, hazards,
                // enemies or checkpoint processing.
                run.mode = Mode::Fight;
                run.step(Input {
                    dx: input.dx,
                    dy: input.dy,
                    ..Input::default()
                });
                if near(run, self.case.scene_spot(), 18.) {
                    self.phase = Phase::Won;
                }
            }
            Phase::Sweep | Phase::Shielded | Phase::Grounded => {
                if self.phase == Phase::Shielded {
                    if near(run, self.case.scene_spot(), 19.) {
                        self.phase = Phase::Grounded;
                        if let Some(guard) = run.enemies.first_mut() {
                            guard.hp = 12;
                            guard.max_hp = 12;
                        }
                    } else if let Some(guard) = run.enemies.first_mut() {
                        // Applies before the entire combat tick; escorts are
                        // unaffected and the loaned gun cannot beat this shield.
                        guard.hp = 1024;
                        guard.max_hp = 1024;
                    }
                }
                run.step(input);
                if run.hp == 0 || run.mode == Mode::Dead {
                    self.phase = Phase::Lost;
                } else if run.mode == Mode::Won {
                    self.phase = if self.phase == Phase::Sweep {
                        Phase::Inspect
                    } else {
                        Phase::Won
                    };
                }
            }
            Phase::Won | Phase::Lost => {}
        }
        if matches!(self.phase, Phase::Inspect | Phase::Won | Phase::Lost) {
            run.mode = Mode::Fight;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn steer(b: &mut Battle, r: &mut Run, waypoint: (i32, i32)) {
        for _ in 0..180 {
            let (dx, dy) = (waypoint.0 as f32 - r.px, waypoint.1 as f32 - r.py);
            if dx.abs() <= 3. && dy.abs() <= 3. {
                return;
            }
            b.step(
                r,
                Input {
                    dx: if dx.abs() > 3. { dx.signum() as i8 } else { 0 },
                    dy: if dy.abs() > 3. { dy.signum() as i8 } else { 0 },
                    ..Input::default()
                },
            );
        }
        assert!(
            near(r, waypoint, 19.),
            "walk stopped at ({}, {})",
            r.px,
            r.py
        );
    }

    #[test]
    fn echo_requires_clear_then_physical_inspection_and_encodes_its_own_completion() {
        for (witness, recipient) in [
            (Witness::Print, Recipient::Sonya),
            (Witness::Lamp, Recipient::Foma),
        ] {
            let case = Case {
                episode: Episode::Echo,
                witness,
                recipient,
            };
            let (mut b, mut r) = Battle::start(case);
            assert_eq!(r.enemies.len(), 3);
            assert_eq!(b.phase, Phase::Sweep);
            // Exercise actual shot/collision updates before speeding up the test.
            r.enemies[0].x = 192.;
            r.enemies[0].y = 153.;
            let original = r.enemies[0].hp;
            for _ in 0..40 {
                b.step(
                    &mut r,
                    Input {
                        ax: 0,
                        ay: -1,
                        fire: true,
                        ..Input::default()
                    },
                );
            }
            assert!(r.enemies[0].hp < original);
            r.enemies.clear();
            b.step(&mut r, Input::default());
            assert_eq!(b.phase, Phase::Inspect);
            assert_eq!(r.mode, Mode::Fight);
            steer(&mut b, &mut r, (192, 82));
            steer(&mut b, &mut r, case.scene_spot());
            assert_eq!(b.phase, Phase::Won);
            assert!(Episode::Echo.completed(Episode::Echo.encode()));
            assert!(!Episode::Outpost.completed(Episode::Echo.encode()));
        }
    }

    #[test]
    fn outpost_guard_stays_shielded_until_the_physical_pad_is_reached() {
        for recipient in [Recipient::Sonya, Recipient::Foma] {
            let case = Case {
                episode: Episode::Outpost,
                witness: Witness::Lamp,
                recipient,
            };
            let (mut b, mut r) = Battle::start(case);
            r.enemies.truncate(1);
            r.enemies[0].x = 192.;
            r.enemies[0].y = 151.;
            for _ in 0..30 {
                b.step(
                    &mut r,
                    Input {
                        ax: 0,
                        ay: -1,
                        fire: true,
                        ..Input::default()
                    },
                );
            }
            assert_ne!(r.attack_count, 0);
            assert!(r.enemies[0].hp > 1000);
            assert_eq!(b.phase, Phase::Shielded);
            steer(&mut b, &mut r, (192, 82));
            steer(&mut b, &mut r, case.scene_spot());
            assert_eq!(b.phase, Phase::Grounded);
            assert_eq!(r.enemies[0].max_hp, 12);
            r.enemies.clear();
            b.step(&mut r, Input::default());
            assert_eq!(b.phase, Phase::Won);
        }
    }
}
