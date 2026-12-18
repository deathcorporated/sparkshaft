// SPDX-License-Identifier: GPL-3.0-only
//! A rescue beacon terminates at the actual room entry, not an unearned teleport.
//! Only the real paid projectile turns; ordinary cover and damage still apply.
use super::*;

pub const COUNT: usize = 3;
pub const FIRST: usize = {
    let mut i = 0;
    while i < GUNS.len() {
        if matches!(GUNS[i].pattern[0].motion, Motion::RescueBeacon) {
            break;
        }
        i += 1;
    }
    i
};

pub fn index(model: usize) -> Option<usize> {
    model.checked_sub(FIRST).filter(|&i| i < COUNT)
}

pub(super) fn controlled(m: Motion) -> bool {
    matches!(
        m,
        Motion::RescueBeacon
            | Motion::RescueInterlock
            | Motion::RescueSurvey
            | Motion::RescueSurveyExtended
    )
}

type Point = (f32, f32);
const HOMING_FROM: u16 = 6;
const ARRIVAL: f32 = 7.;
const REACH: f32 = 84.;

#[derive(Default)]
pub(super) struct Station {
    entry: Option<Point>,
    aim: Point,
    settled: u8,
    released: bool,
    measured: bool,
}
impl Station {
    pub(super) fn set_entry(&mut self, position: Point) {
        *self = Self {
            entry: Some(position),
            ..Self::default()
        };
    }
}

impl Run {
    pub fn rescue_survey_ready(&self) -> bool {
        index(self.active_gun_id()) == Some(2) && self.rescue.measured
    }

    pub(super) fn rescue_model_track(&mut self, gun: usize) {
        if index(gun) != Some(2) {
            self.rescue.measured = false;
        }
    }

    pub(super) fn rescue_measured_motion(&mut self, motion: Motion, root: bool) -> Motion {
        if root
            && motion == Motion::RescueSurvey
            && self.rescue_survey_ready()
            && self.shots.len() < self.wave_e_shot_limit()
        {
            self.rescue.measured = false;
            return Motion::RescueSurveyExtended;
        }
        motion
    }

    pub(super) fn rescue_impact(&mut self, p: &Shot) {
        if p.motion == Motion::RescueSurvey
            && !p.subshot
            && !p.hostile
            && p.hit_mask == 0
            && p.donor_impression.is_none()
            && index(self.active_gun_id()) == Some(2)
        {
            self.rescue.measured = true;
        }
    }

    pub fn rescue_interlock(&self) -> Option<(Point, u8, bool)> {
        (index(self.active_gun_id()) == Some(1)).then_some((
            self.rescue.aim,
            self.rescue.settled,
            self.rescue.released,
        ))
    }

    pub(super) fn rescue_can_fire(&mut self, gun: usize, press: bool, aim: Point) -> bool {
        if index(gun) != Some(1) || !press {
            self.rescue.settled = 0;
            self.rescue.released = false;
            return index(gun) != Some(1);
        }
        if self.rescue.released {
            return false;
        }
        let at = (self.px, self.py);
        let nose = (at.0 + aim.0 * 23., at.1 + aim.1 * 23.);
        let clear = aim.0.hypot(aim.1) > 0.9
            && !blocked(&self.layout.cover, nose.0, nose.1, 0.)
            && line_clear(&self.layout.cover, at, nose);
        if !clear {
            self.rescue.settled = 0;
            return false;
        }
        let prior = self.rescue.aim;
        self.rescue.aim = aim;
        if aim.0 * prior.0 + aim.1 * prior.1 < 0.995 {
            self.rescue.settled = 1;
        } else {
            self.rescue.settled = self.rescue.settled.saturating_add(1).min(3);
        }
        self.rescue.settled == 3
    }

    pub(super) fn rescue_released(&mut self, gun: usize) {
        if index(gun) == Some(1) {
            self.rescue.released = true;
        }
    }

    /// True consumes the paid projectile. It doesn't spawn an effect that can deal damage.
    pub(super) fn rescue_path(&self, p: &mut Shot) -> bool {
        if p.hostile
            || p.subshot
            || p.donor_impression.is_some()
            || p.motion != Motion::RescueBeacon
            || p.elapsed < HOMING_FROM
        {
            return false;
        }
        let Some(entry) = self.rescue.entry else {
            return false;
        };
        let at = (p.x, p.y);
        let to = (entry.0 - p.x, entry.1 - p.y);
        let d = to.0.hypot(to.1);
        let aimed = ((entry.0 - p.origin.0), (entry.1 - p.origin.1));
        let aiming_back = p.heading.0 * aimed.0 + p.heading.1 * aimed.1 > 5.;
        if p.elapsed == HOMING_FROM
            && aiming_back
            && d <= REACH
            && line_clear(&self.layout.cover, p.origin, entry)
            && line_clear(&self.layout.cover, at, entry)
        {
            // Only the true apex installs the hook; use this projectile's
            // own transient state. An ordinary shot never tries again later.
            p.rescue_hook = true;
        }
        if !p.rescue_hook {
            return false;
        }
        if !line_clear(&self.layout.cover, at, entry) {
            p.rescue_hook = false;
            return false;
        }
        if d <= ARRIVAL + 0.01 {
            return true;
        }
        let speed = p.speed.min(d - ARRIVAL);
        p.heading = unit(to.0, to.1);
        (p.vx, p.vy) = (p.heading.0 * speed, p.heading.1 * speed);
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn opened() -> Run {
        let mut r = Run::new();
        r.enter(7, 0);
        r.layout.cover.clear();
        r.enemies.clear();
        r.px = 151.;
        r.py = 140.;
        r
    }
    #[test]
    fn paid_beacon_pivots_to_entry_and_cannot_hit_past_it() {
        let mut r = opened();
        r.shoot((1., 0.), r.build.stats(), false, FIRST);
        assert_eq!(r.shots.len(), 1);
        for _ in 0..HOMING_FROM {
            r.move_shots(r.build.stats());
        }
        assert_eq!(r.shots.len(), 1);
        assert!(r.shots[0].rescue_hook && r.shots[0].vy > 2.);
        for _ in 0..30 {
            r.move_shots(r.build.stats());
        }
        assert!(r.shots.is_empty());
        assert!(r.effects.iter().any(|e| e.kind == 2 && e.y > 171.));
    }
    #[test]
    fn hidden_entry_and_firing_away_stay_normal() {
        for cover in [false, true] {
            let mut r = opened();
            if cover {
                r.layout.cover.push(Rect {
                    x: 180,
                    y: 151,
                    w: 20,
                    h: 6,
                });
            }
            r.shoot(
                (if cover { 1. } else { -1. }, 0.),
                r.build.stats(),
                false,
                FIRST,
            );
            for _ in 0..HOMING_FROM {
                r.move_shots(r.build.stats());
            }
            assert_eq!(r.shots.len(), 1);
            assert!(!r.shots[0].rescue_hook);
            assert_eq!(r.shots[0].vy, 0.);
        }
    }
}

#[cfg(test)]
mod interlock_tests {
    use super::*;

    fn press(ax: i8, ay: i8) -> Input {
        Input {
            fire: true,
            ax,
            ay,
            ..Input::default()
        }
    }

    #[test]
    fn interlock_validates_clear_line_relearns_aim_and_requires_new_press() {
        let mut r = Run::new();
        r.enter(7, 0);
        r.layout.cover.clear();
        r.gun_ids[0] = (FIRST + 1) as _;
        r.auto_aim = false;
        let start = r.attack_count;
        let (x, y) = (r.px, r.py);
        r.layout.cover.push(Rect {
            x: (x + 12.) as i32,
            y: (y - 3.) as i32,
            w: 4,
            h: 8,
        });
        for _ in 0..6 {
            r.step(press(1, 0));
        }
        assert_eq!(r.attack_count, start);
        r.layout.cover.clear();
        r.step(press(1, 0));
        r.step(press(1, 0));
        assert_eq!(r.attack_count, start);
        r.step(press(0, -1));
        r.step(press(0, -1));
        assert_eq!(r.attack_count, start);
        r.step(press(0, -1));
        assert_eq!(r.attack_count, start + 1);
        assert!(r.rescue_interlock().is_some_and(|x| x.2));
        for _ in 0..25 {
            r.step(press(0, -1));
        }
        assert_eq!(r.attack_count, start + 1);
        r.step(Input::default());
        for _ in 0..3 {
            r.step(press(0, -1));
        }
        assert_eq!(r.attack_count, start + 2);
    }
}

#[cfg(test)]
mod survey_tests {
    use super::*;
    #[test]
    fn only_confirmed_close_root_unlocks_one_long_shot() {
        let mut r = Run::new();
        r.enter(7, 0);
        r.layout.cover.clear();
        r.gun_ids[0] = (FIRST + 2) as _;
        r.enemies.truncate(1);
        r.enemies[0].x = r.px + 18.;
        r.enemies[0].y = r.py;
        r.enemies[0].hp = 10;
        let stats = r.build.stats();
        r.shoot((-1., 0.), stats, false, FIRST + 2);
        for _ in 0..6 {
            r.move_shots(stats);
        }
        assert!(r.shots.is_empty());
        assert!(!r.rescue_survey_ready());
        r.shoot((1., 0.), stats, false, FIRST + 2);
        for _ in 0..6 {
            r.move_shots(stats);
        }
        assert!(r.enemies[0].hp < 10);
        assert!(r.rescue_survey_ready());
        r.shoot((1., 0.), stats, false, FIRST + 2);
        assert_eq!(r.shots.len(), 1);
        assert_eq!(r.shots[0].motion, Motion::RescueSurveyExtended);
        assert!(!r.rescue_survey_ready());
        for _ in 0..6 {
            r.move_shots(stats);
        }
        assert!(!r.rescue_survey_ready());
        r.shoot((1., 0.), stats, false, FIRST + 2);
        assert_eq!(r.shots[0].motion, Motion::RescueSurvey);
    }
}
