// SPDX-License-Identifier: GPL-3.0-only
//! Independent arena controllers for four future Sparkshaft guardians.
//! Identity, room placement and native rendering belong to integration.
use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GuardianId {
    LinkWarden,
    PressMaster,
    RailWeaver,
    EchoKeeper,
}
impl GuardianId {
    pub fn label(self) -> &'static str {
        match self {
            Self::LinkWarden => "СМОТРИТЕЛЬ ЗВЕНА",
            Self::PressMaster => "ХОЗЯИН ПРЕССА",
            Self::RailWeaver => "ТКАЧ РЕЛЬСОВ",
            Self::EchoKeeper => "ХРАНИТЕЛЬ ЭХА",
        }
    }
    fn timing(self) -> (u8, u8, u8) {
        match self {
            Self::LinkWarden => (52, 20, 72),
            Self::PressMaster => (60, 30, 72),
            Self::RailWeaver => (46, 24, 64),
            Self::EchoKeeper => (66, 36, 58),
        }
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
    /// Two charged groups split around a clearly outlined safe lane.
    PairedLanes {
        center: f32,
        half: f32,
        vertical: bool,
    },
    /// Two closing plates; safe on the gap axis or ahead/behind their travel range.
    Press {
        gap: f32,
        half: f32,
        begin: f32,
        end: f32,
    },
    Beam {
        from: (f32, f32),
        toward: (f32, f32),
        spread: f32,
        range: f32,
    },
    Echoes {
        centers: [(f32, f32); 3],
        count: usize,
        radius: f32,
    },
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    pub id: GuardianId,
    pub phase: Phase,
    pub elapsed: u8,
    pub shape: Shape,
}
#[derive(Debug, Default)]
pub struct ExtraGuardians {
    cue: Option<Cue>,
    occupant: Option<usize>,
    cycle: u32,
}

impl ExtraGuardians {
    pub fn cue(&self) -> Option<Cue> {
        self.cue
    }
}
fn p(r: &Run) -> (f32, f32) {
    (r.px, r.py)
}

fn safe_lane(r: &Run, vertical: bool, desired: f32) -> f32 {
    let (min, max) = if vertical { (X.0, X.1) } else { (Y.0, Y.1) };
    let start = if vertical { r.px } else { r.py };
    let other = if vertical { r.py } else { r.px };
    for delta in [0., -10., 10., -20., 20.] {
        let axis = (desired + delta).clamp(min + 22., max - 22.);
        let q = if vertical {
            (axis, other)
        } else {
            (other, axis)
        };
        let start = (r.px, r.py);
        if traversable(&r.layout.cover, start, q) {
            return axis;
        }
    }
    // If terrain boxed in the player, leave a refuge at its current axis
    // rather than promising a gap through solid rock.
    start.clamp(min + PLAYER_R, max - PLAYER_R)
}

fn traversable(cover: &[Rect], a: (f32, f32), b: (f32, f32)) -> bool {
    let n = (dist2(b.0 - a.0, b.1 - a.1).sqrt() / 3.).ceil().max(1.) as usize;
    (1..=n).all(|i| {
        let t = i as f32 / n as f32;
        !blocked(
            cover,
            a.0 + (b.0 - a.0) * t,
            a.1 + (b.1 - a.1) * t,
            PLAYER_R,
        )
    })
}

fn shape(r: &Run, id: GuardianId, holder: (f32, f32), cycle: u32) -> Shape {
    let (x, y) = p(r);
    match id {
        GuardianId::LinkWarden => {
            let vertical = cycle % 2 == 0;
            let (axis, mid) = if vertical { (x, 192.) } else { (y, 128.) };
            // Move the refuge a short, traversable distance toward center.
            let center = safe_lane(r, vertical, axis + (mid - axis).signum() * 25.);
            Shape::PairedLanes {
                center,
                half: 20.,
                vertical,
            }
        }
        GuardianId::PressMaster => {
            let gap = safe_lane(r, true, x + if cycle % 2 == 0 { 30. } else { -30. });
            Shape::Press {
                gap,
                half: 22.,
                begin: (y - 31.).max(63.),
                end: (y + 34.).min(198.),
            }
        }
        GuardianId::RailWeaver => {
            let mut aim = unit(x - holder.0, y - holder.1);
            if aim == (0., 0.) {
                aim = (1., 0.);
            }
            Shape::Beam {
                from: holder,
                toward: aim,
                spread: 0.86,
                range: 176.,
            }
        }
        GuardianId::EchoKeeper => Shape::Echoes {
            centers: [(x, y); 3],
            count: 1,
            radius: 21.,
        },
    }
}

impl Run {
    /// Call once per fixed Fight tick after player movement for the assigned
    /// living guardian. Do not also run its stock enemy attack controller.
    /// Invalid/dead guardian identity clears the cue; all hits use shared hurt.
    pub fn extra_guardian_frame(&mut self, id: GuardianId, occupant: usize) {
        if self.mode != Mode::Fight || !self.enemies.get(occupant).is_some_and(|e| e.hp > 0) {
            self.extra_guardians = ExtraGuardians::default();
            return;
        }
        let (tell, live, recover) = id.timing();
        let holder = (self.enemies[occupant].x, self.enemies[occupant].y);
        if self.extra_guardians.occupant != Some(occupant)
            || self.extra_guardians.cue.is_none_or(|cue| cue.id != id)
        {
            self.extra_guardians = ExtraGuardians {
                occupant: Some(occupant),
                cue: Some(Cue {
                    id,
                    phase: Phase::Tell,
                    elapsed: 0,
                    shape: shape(self, id, holder, 0),
                }),
                cycle: 0,
            };
            return;
        }
        let mut cue = self.extra_guardians.cue.take().unwrap();
        cue.elapsed += 1;
        match cue.phase {
            Phase::Tell => {
                if let Shape::Echoes { centers, count, .. } = &mut cue.shape {
                    // Three distinct visible samples, then stop tracking. The
                    // last sample grants a full 30 fixed ticks to leave.
                    if matches!(cue.elapsed, 18 | 36) {
                        centers[*count] = p(self);
                        *count += 1;
                    }
                }
                if cue.elapsed >= tell {
                    cue.phase = Phase::Live;
                    cue.elapsed = 0;
                    if self.extra_guardian_hit(cue) {
                        self.hurt();
                    }
                }
            }
            Phase::Live => {
                if cue.elapsed >= live {
                    cue.phase = Phase::Recovery;
                    cue.elapsed = 0;
                } else if self.extra_guardian_hit(cue) {
                    self.hurt();
                }
            }
            Phase::Recovery if cue.elapsed >= recover => {
                self.extra_guardians.cycle = self.extra_guardians.cycle.wrapping_add(1);
                cue.phase = Phase::Tell;
                cue.elapsed = 0;
                cue.shape = shape(self, id, holder, self.extra_guardians.cycle);
            }
            Phase::Recovery => {}
        }
        self.extra_guardians.cue = Some(cue);
    }

    fn extra_guardian_hit(&self, cue: Cue) -> bool {
        let (x, y) = p(self);
        match cue.shape {
            Shape::PairedLanes {
                center,
                half,
                vertical,
            } => {
                // Electrical conduction through floor: dodge with outlined lane.
                cue.elapsed == 6 && ((if vertical { x } else { y }) - center).abs() > half
            }
            Shape::Press {
                gap,
                half,
                begin,
                end,
            } => {
                // Slow silhouette moves along the attack ray on a fixed axis.
                let leading = begin + (end - begin) * f32::from(cue.elapsed) / 29.;
                (y - leading).abs() <= 6. && (x - gap).abs() > half
            }
            Shape::Beam {
                from,
                toward,
                spread,
                range,
            } => {
                if !matches!(cue.elapsed, 0 | 8 | 16) {
                    return false;
                }
                let onward = rotate(toward, [0., -0.22, 0.22][(cue.elapsed / 8) as usize]);
                let delta = (x - from.0, y - from.1);
                delta.0.hypot(delta.1) <= range
                    && delta.0 * onward.0 + delta.1 * onward.1 >= delta.0.hypot(delta.1) * spread
                    && line_clear(&self.layout.cover, from, p(self))
            }
            Shape::Echoes {
                centers,
                count,
                radius,
            } => {
                if cue.elapsed % 12 != 0 {
                    return false;
                }
                centers
                    .get((cue.elapsed / 12) as usize)
                    .filter(|_| ((cue.elapsed / 12) as usize) < count)
                    .is_some_and(|&(cx, cy)| {
                        dist2(x - cx, y - cy) < radius * radius
                            && line_clear(&self.layout.cover, (cx, cy), p(self))
                    })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run() -> Run {
        let mut r = Run::new();
        r.enter(1, 0);
        r.px = 150.;
        r.py = 128.;
        r.hero_guard_ready = false;
        r.layout.cover.clear();
        r.props.clear();
        r.enemies = vec![Enemy {
            x: 100.,
            y: 128.,
            hp: 50,
            max_hp: 50,
            kind: 4,
            windup: 0,
            recovery: 1000,
            attack_dir: (0., 0.),
            marked: 0,
            cooldown: 1000,
            lunge: 0,
        }];
        r
    }
    fn frame(r: &mut Run, id: GuardianId, dx: i8, dy: i8) {
        r.step(Input {
            dx,
            dy,
            ..Input::default()
        });
        r.extra_guardian_frame(id, 0);
    }
    fn stand(r: &mut Run, id: GuardianId, n: usize) {
        for _ in 0..n {
            frame(r, id, 0, 0);
        }
    }
    #[test]
    fn links_lock_reachable_gap_before_pulse() {
        let id = GuardianId::LinkWarden;
        let mut bad = run();
        stand(&mut bad, id, 78);
        assert!(bad.hp < HP);
        let mut ok = run();
        frame(&mut ok, id, 0, 0);
        let Cue {
            shape: Shape::PairedLanes { center, .. },
            ..
        } = ok.extra_guardians.cue().unwrap()
        else {
            panic!("missing vertical gap")
        };
        assert!(center > ok.px + 20.);
        for _ in 0..13 {
            frame(&mut ok, id, 1, 0);
        }
        stand(&mut ok, id, 65);
        assert_eq!(ok.hp, HP);
        stand(&mut ok, id, 80);
        assert!(matches!(
            ok.extra_guardians.cue().unwrap().shape,
            Shape::PairedLanes {
                vertical: false,
                ..
            }
        ));
    }
    #[test]
    fn press_hazard_travels_instead_of_damaging_the_entire_room_at_once() {
        let id = GuardianId::PressMaster;
        let mut bad = run();
        stand(&mut bad, id, 62);
        assert_eq!(bad.hp, HP);
        stand(&mut bad, id, 24);
        assert!(bad.hp < HP);
        let mut ok = run();
        frame(&mut ok, id, 0, 0);
        for _ in 0..16 {
            frame(&mut ok, id, 1, 0);
        }
        stand(&mut ok, id, 90);
        assert_eq!(ok.hp, HP);
        assert_eq!(ok.extra_guardians.cue().unwrap().phase, Phase::Recovery);
    }
    #[test]
    fn weaver_targets_fixed_fan_and_cannot_burn_through_cover() {
        let id = GuardianId::RailWeaver;
        let mut bad = run();
        stand(&mut bad, id, 70);
        assert!(bad.hp < HP);
        let mut ok = run();
        ok.layout.cover.push(Rect {
            x: 128,
            y: 111,
            w: 10,
            h: 40,
        });
        stand(&mut ok, id, 70);
        assert_eq!(ok.hp, HP);
        let mut moved = run();
        frame(&mut moved, id, 0, 0);
        for _ in 0..34 {
            frame(&mut moved, id, 0, -1);
        }
        stand(&mut moved, id, 40);
        assert_eq!(moved.hp, HP);
    }
    #[test]
    fn echo_remembers_three_history_spots_without_homing_after_tell() {
        let id = GuardianId::EchoKeeper;
        let mut bad = run();
        stand(&mut bad, id, 85);
        assert!(bad.hp < HP);
        let mut ok = run();
        stand(&mut ok, id, 19);
        for _ in 0..18 {
            frame(&mut ok, id, 1, 0);
        }
        for _ in 0..34 {
            frame(&mut ok, id, 0, -1);
        }
        let Cue {
            shape: Shape::Echoes { centers, count, .. },
            ..
        } = ok.extra_guardians.cue().unwrap()
        else {
            panic!("missing echo set")
        };
        assert_eq!(count, 3);
        assert!(centers[2].0 > centers[0].0 + 30.);
        stand(&mut ok, id, 44);
        assert_eq!(ok.hp, HP);
        ok.enemies[0].hp = 0;
        ok.extra_guardian_frame(id, 0);
        assert!(ok.extra_guardians.cue().is_none());
    }
}
