// SPDX-License-Identifier: GPL-3.0-only
//! Four independent rescue tools, driven by real line, movement and impact.
//! Only genuine shots create tactical state; terrain and damage still apply.
use super::*;

pub const COUNT: usize = 4;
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
            | Motion::RescueSpacing
    )
}

type Point = (f32, f32);
const HOMING_FROM: u16 = 6;
const ARRIVAL: f32 = 7.;
const REACH: f32 = 84.;
const SPACING_NEAR: f32 = 24.;
const SPACING_FAR: f32 = 58.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spacing {
    Near,
    InBand,
    Far,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Contact {
    Ordinary,
    Slip,
    Stop,
}
fn spacing(from: Point, target: Point) -> Spacing {
    let d = (target.0 - from.0).hypot(target.1 - from.1);
    if d < SPACING_NEAR {
        Spacing::Near
    } else if d <= SPACING_FAR {
        Spacing::InBand
    } else {
        Spacing::Far
    }
}

// Continuous segment/rectangle test: even a thin cover edge cannot be
// threaded by crossing between two discrete projectile or aim samples.
fn segment_clear(cover: &[Rect], from: Point, to: Point) -> bool {
    cover.iter().all(|wall| {
        let mut enter = 0_f32;
        let mut exit = 1_f32;
        for (a, b, lo, hi) in [
            (from.0, to.0, wall.x as f32, (wall.x + wall.w) as f32),
            (from.1, to.1, wall.y as f32, (wall.y + wall.h) as f32),
        ] {
            let d = b - a;
            if d.abs() <= f32::EPSILON {
                if a < lo || a > hi {
                    return true;
                }
            } else {
                let t0 = (lo - a) / d;
                let t1 = (hi - a) / d;
                enter = enter.max(t0.min(t1));
                exit = exit.min(t0.max(t1));
                if enter > exit {
                    return true;
                }
            }
        }
        false
    })
}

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
    /// Indicator follows a real visible focus, not a target selected through cover.
    pub fn rescue_spacing_hint(&self) -> Option<(Point, Spacing)> {
        if index(self.active_gun_id()) != Some(3) {
            return None;
        }
        let at = (self.px, self.py);
        let trace = |e: &Enemy| e.hp > 0 && segment_clear(&self.layout.cover, at, (e.x, e.y));
        self.aim_target
            .and_then(|i| self.enemies.get(i))
            .filter(|e| trace(e))
            .or_else(|| {
                self.enemies
                    .iter()
                    .filter(|e| trace(e))
                    .filter_map(|e| {
                        let (dx, dy) = (e.x - at.0, e.y - at.1);
                        let forward = dx * self.aim.0 + dy * self.aim.1;
                        let side = (dx * self.aim.1 - dy * self.aim.0).abs();
                        (forward > 0. && forward < 120. && side <= e.radius() + 1.)
                            .then_some((e, forward))
                    })
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|(e, _)| e)
            })
            .map(|e| ((e.x, e.y), spacing(at, (e.x, e.y))))
    }

    pub(super) fn rescue_spacing_clear(&self, p: &Shot, next: Point) -> bool {
        p.motion != Motion::RescueSpacing || segment_clear(&self.layout.cover, (p.x, p.y), next)
    }

    pub(super) fn rescue_spacing_hit(&self, p: &mut Shot, enemy: usize) -> Contact {
        if p.motion != Motion::RescueSpacing
            || p.hostile
            || p.subshot
            || p.donor_impression.is_some()
        {
            return Contact::Ordinary;
        }
        let e = &self.enemies[enemy];
        let at = (self.px, self.py);
        if !segment_clear(&self.layout.cover, at, (e.x, e.y)) {
            return Contact::Stop;
        }
        match spacing(at, (e.x, e.y)) {
            Spacing::InBand => Contact::Ordinary,
            Spacing::Near if e.radius() <= 7. && !p.rescue_hook => {
                p.rescue_hook = true;
                p.hit_mask |= hit_bit(enemy);
                Contact::Slip
            }
            _ => Contact::Stop,
        }
    }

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
            && segment_clear(&self.layout.cover, at, nose);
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
            && segment_clear(&self.layout.cover, p.origin, entry)
            && segment_clear(&self.layout.cover, at, entry)
        {
            // Only the true apex installs the hook; use this projectile's
            // own transient state. An ordinary shot never tries again later.
            p.rescue_hook = true;
        }
        if !p.rescue_hook {
            return false;
        }
        if !segment_clear(&self.layout.cover, at, entry) {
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

#[cfg(test)]
mod spacing_tests {
    use super::*;

    fn range() -> Run {
        let mut r = Run::new();
        r.enter(7, 0);
        r.layout.cover.clear();
        r.px = 150.;
        r.py = 140.;
        r.gun_ids[0] = (FIRST + 3) as _;
        r.auto_aim = false;
        assert!(r.enemies.len() >= 2);
        r.enemies.truncate(2);
        for (i, e) in r.enemies.iter_mut().enumerate() {
            e.x = [169., 192.][i];
            e.y = 140.;
            e.kind = 0;
            e.hp = 10;
            e.windup = 120;
        }
        r
    }

    #[test]
    fn one_small_near_body_is_skipped_for_a_real_farther_contact() {
        let mut r = range();
        let s = r.build.stats();
        r.shoot((1., 0.), s, false, FIRST + 3);
        for _ in 0..18 {
            r.move_shots(s);
        }
        assert_eq!(r.enemies[0].hp, 10);
        assert_eq!(r.enemies[1].hp, 9);
        assert!(r.shots.is_empty());
    }

    #[test]
    fn moving_after_launch_changes_range_but_thin_cover_still_blocks() {
        let mut stationary = range();
        let mut moving = range();
        let mut blocked = range();
        blocked.layout.cover.push(Rect {
            x: 155,
            y: 128,
            w: 1,
            h: 24,
        });
        for r in [&mut stationary, &mut moving, &mut blocked] {
            r.enemies[0].x = 172.;
            r.enemies.truncate(1);
            r.shoot((1., 0.), r.build.stats(), false, FIRST + 3);
        }
        for _ in 0..8 {
            stationary.step(Input::default());
            moving.step(Input {
                dx: -1,
                ..Input::default()
            });
            blocked.step(Input::default());
        }
        assert!(moving.px < stationary.px - 8.);
        assert_eq!(stationary.enemies[0].hp, 10);
        assert_eq!(moving.enemies[0].hp, 9);
        assert_eq!(blocked.enemies[0].hp, 10);
        assert!(blocked.shots.is_empty());
        assert!(!segment_clear(
            &blocked.layout.cover,
            (150., 140.),
            (160., 140.)
        ));
    }

    #[test]
    fn same_paid_piercing_root_does_not_hit_a_guardian_twice() {
        let mut r = range();
        r.enemies.truncate(1);
        r.enemies[0].kind = 4;
        assert!(guardian(r.enemies[0].kind));
        r.enemies[0].x = 190.;
        let mut s = r.build.stats();
        s.pierce = 3;
        r.shoot((1., 0.), s, false, FIRST + 3);
        for _ in 0..14 {
            r.move_shots(s);
        }
        assert_eq!(r.enemies[0].hp, 9);
    }
}
