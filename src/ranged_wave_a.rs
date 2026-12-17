// SPDX-License-Identifier: GPL-3.0-only
//! Arcade projectile controllers for the first extended blueprint wave.

use super::{Motion, Run, Shot, Stats, rotate, unit};

pub(super) fn velocity(p: &Shot) -> Option<(f32, f32)> {
    let h = p.heading;
    let v = match p.motion {
        Motion::Switchback => {
            let scale = match p.elapsed {
                0..=11 => 1.,
                12..=15 => 0.,
                _ => -1.14,
            };
            (h.0 * scale, h.1 * scale)
        }
        Motion::Dogleg if (7..12).contains(&p.elapsed) => (-h.1 * 0.8, h.0 * 0.8),
        Motion::Dogleg => h,
        Motion::Ratchet => {
            let scale = if p.elapsed % 9 < 4 { 0.26 } else { 1.55 };
            (h.0 * scale, h.1 * scale)
        }
        Motion::Glider => {
            let t = f32::from(p.elapsed.min(30)) / 30.;
            let glide = 1.07 - 0.42 * t;
            (h.0 * glide, h.1 * glide + 0.61 * t * t)
        }
        _ => return None,
    };
    Some((v.0 * p.speed, v.1 * p.speed))
}

/// The first contact changes the trajectory once. No teleport, collision
/// bypass, extra bounce budget or adjustment toward a target is performed.
pub(super) fn slide(p: &mut Shot, x: bool, y: bool, corner: bool) -> bool {
    if corner || x == y {
        return false;
    }
    fn sign(v: f32) -> f32 {
        if v < -0.0001 { -1. } else { 1. }
    }
    let dir = if x {
        (0., sign(p.vy))
    } else {
        (sign(p.vx), 0.)
    };
    p.vx = dir.0 * p.speed;
    p.vy = dir.1 * p.speed;
    p.heading = dir;
    p.bounced = true;
    true
}

impl Run {
    pub(super) fn fracture_cover(&mut self, projectile: &Shot, stats: Stats, x: bool, y: bool) {
        let reflected = unit(
            if x { -projectile.vx } else { projectile.vx },
            if y { -projectile.vy } else { projectile.vy },
        );
        self.effect(projectile.x, projectile.y, 8., 13, 4);
        for angle in [-0.35, 0.35] {
            let i = self.shots.len();
            self.friendly(
                projectile.x,
                projectile.y,
                rotate(reflected, angle),
                stats,
                true,
                false,
                projectile.frame,
            );
            if let Some(child) = self.shots.get_mut(i) {
                child.hit_mask = projectile.hit_mask;
                // A contact cannot start another contact-trigger program.
                child.bounce = 0;
                child.pierce = 0;
                child.age = child.age.min(24);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        delve::Input,
        delve_build::Build,
        delve_layout::Rect,
        gun_catalog::{GUNS, LEGACY_GUN_COUNT},
    };

    fn clear() -> Run {
        let mut r = Run::new();
        r.enter(0, 0);
        r.layout.cover.clear();
        r.props.clear();
        r.enemies.clear();
        (r.px, r.py) = (110., 100.);
        r
    }
    fn fire(r: &mut Run, id: usize) {
        r.shoot((1., 0.), r.build.stats(), false, id);
    }
    fn tick(r: &mut Run, n: usize) {
        for _ in 0..n {
            r.move_shots(r.build.stats());
        }
    }
    fn wall(r: &mut Run, x: i32) {
        r.layout.cover = vec![Rect {
            x,
            y: 75,
            w: 11,
            h: 72,
        }];
    }
    fn enemy(r: &mut Run, x: f32, y: f32) {
        let mut seed = Run::new();
        seed.enter(0, 0);
        let mut e = seed.enemies.remove(0);
        (e.x, e.y, e.hp) = (x, y, 12);
        r.enemies.push(e);
    }

    #[test]
    fn switchback_passes_its_launch_point_after_an_actual_pause() {
        let mut r = clear();
        fire(&mut r, 30);
        tick(&mut r, 11);
        let peak = r.shots[0].x;
        assert!(peak - r.px > 50.);
        tick(&mut r, 4);
        assert_eq!(r.shots[0].x, peak);
        tick(&mut r, 12);
        assert!(r.shots[0].x < r.px && r.shots[0].vx < 0.);
    }

    #[test]
    fn dogleg_obeys_cover_before_and_after_its_sideways_leg() {
        let mut r = clear();
        fire(&mut r, 31);
        tick(&mut r, 6);
        let (ix, iy) = (r.shots[0].x, r.shots[0].y);
        tick(&mut r, 5);
        assert_eq!(r.shots[0].x, ix);
        assert!(r.shots[0].y > iy + 20.);
        tick(&mut r, 2);
        assert!(r.shots[0].x > ix + 10.);
        wall(&mut r, 161);
        tick(&mut r, 4);
        assert!(r.shots.is_empty());
    }

    #[test]
    fn ratchet_has_two_distinct_acceleration_cycles_and_delayed_second_ray() {
        let mut r = clear();
        fire(&mut r, 32);
        assert_eq!(r.queued_rays.len(), 1);
        assert_eq!(r.queued_rays[0].frames, 6);
        let speed = |r: &Run| r.shots[0].vx.hypot(r.shots[0].vy);
        tick(&mut r, 1);
        let slow = speed(&r);
        tick(&mut r, 3);
        assert!(speed(&r) > slow * 5.);
        tick(&mut r, 5);
        assert!((speed(&r) - slow).abs() < 0.001);
        tick(&mut r, 4);
        assert!(speed(&r) > slow * 5.);
    }

    #[test]
    fn timed_pulse_damages_nearby_without_a_direct_hit_and_dies_on_early_cover() {
        let mut r = clear();
        enemy(&mut r, 159., 115.);
        fire(&mut r, 33);
        tick(&mut r, 10);
        assert_eq!(r.enemies[0].hp, 12);
        tick(&mut r, 1);
        assert_eq!(r.enemies[0].hp, 10);
        assert!(r.shots.is_empty());

        let mut blocked = clear();
        wall(&mut blocked, 134);
        fire(&mut blocked, 33);
        tick(&mut blocked, 12);
        assert!(blocked.shots.is_empty() && blocked.effects.is_empty());
    }

    #[test]
    fn fault_only_triggers_on_cover_and_does_not_damage_through_it() {
        let mut r = clear();
        wall(&mut r, 140);
        enemy(&mut r, 132., 113.);
        enemy(&mut r, 151., 100.);
        fire(&mut r, 34);
        tick(&mut r, 7);
        assert_eq!(r.enemies[0].hp, 10);
        assert_eq!(r.enemies[1].hp, 12);
        assert!(r.shots.is_empty());

        let mut rim = clear();
        rim.px = 358.;
        fire(&mut rim, 34);
        tick(&mut rim, 5);
        assert!(rim.effects.is_empty());
    }

    #[test]
    fn fracture_rebounds_two_bounded_nonrecursive_children() {
        let mut r = clear();
        wall(&mut r, 132);
        fire(&mut r, 35);
        tick(&mut r, 5);
        assert_eq!(r.shots.len(), 2);
        assert!(
            r.shots
                .iter()
                .all(|p| p.vx < 0. && p.age <= 24 && p.bounce == 0 && p.motion == Motion::Normal)
        );
        assert!(r.shots[0].vy * r.shots[1].vy < 0.);
        tick(&mut r, 30);
        assert!(r.shots.is_empty());
    }

    #[test]
    fn skim_turns_once_and_remains_outside_cover() {
        let mut r = clear();
        wall(&mut r, 132);
        fire(&mut r, 36);
        tick(&mut r, 5);
        let (x, y, vx, vy, bounced) = (
            r.shots[0].x,
            r.shots[0].y,
            r.shots[0].vx,
            r.shots[0].vy,
            r.shots[0].bounced,
        );
        assert_eq!(vx, 0.);
        assert!(bounced && vy > 0.);
        tick(&mut r, 4);
        assert_eq!(r.shots[0].x, x);
        assert!(r.shots[0].y > y);
    }

    #[test]
    fn glider_descends_without_any_enemy_or_homing() {
        let mut r = clear();
        (r.px, r.py) = (32., 148.);
        fire(&mut r, 37);
        tick(&mut r, 1);
        let (ix, ivx, ivy) = (r.shots[0].x, r.shots[0].vx, r.shots[0].vy);
        assert!(ivy < 0.);
        tick(&mut r, 29);
        let later = &r.shots[0];
        assert!(later.vx < ivx && later.vy > 0. && later.x > ix);
    }

    #[test]
    fn every_new_gun_can_be_fabricated_in_a_real_bench_and_fired() {
        for (id, spec) in GUNS.iter().enumerate().skip(LEGACY_GUN_COUNT).take(8) {
            let depth = [6, 18, 30, 42]
                .into_iter()
                .find(|d| *d >= spec.unlock)
                .unwrap();
            let mut r = Run::from_checkpoint(depth - 1, 0, Build::default(), 6).unwrap();
            assert!(r.fusion.open(depth, false, false));
            r.open_atelier();
            r.atelier_sel = id;
            r.atelier_step(Input {
                confirm: true,
                ..Input::default()
            });
            assert_eq!(r.active_gun_id(), id);
            assert_eq!(r.fusion.remaining(), 2);
            r.enter(0, 0);
            r.layout.cover.clear();
            r.props.clear();
            r.step(Input {
                fire: true,
                ax: 1,
                ..Input::default()
            });
            let motion = spec.pattern[0].motion;
            assert!(
                r.shots.iter().any(|p| p.motion == motion),
                "catalog model {id} did not fire"
            );
        }
    }
}
