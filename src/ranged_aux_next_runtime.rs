// SPDX-License-Identifier: GPL-3.0-only
//! Auxiliary II: bounded interactions with the current room's bodies, bolts and cover.
use super::*;
use Motion::*;
fn near_progress(a: &Shot, b: &Shot, r: f32) -> bool {
    segment_square(
        (a.x - b.x, a.y - b.y),
        (a.x + a.vx - b.x - b.vx, a.y + a.vy - b.y - b.vy),
        (0., 0.),
    ) <= r * r
}
impl Run {
    pub(in super::super) fn aux_next_cross(&mut self, shots: &mut [Shot]) {
        let hurt = self.hp < std::mem::replace(&mut self.aux_last_hp, self.hp);
        if hurt
            && let Some(p) = shots.iter_mut().find(|p| {
                !p.hostile
                    && p.motion == AuxCrown
                    && p.elapsed > 0
                    && p.age > 1
                    && square((p.x, p.y), (self.px, self.py)) >= 9.
                    && line_clear(&self.layout.cover, (p.x, p.y), (self.px, self.py))
            })
        {
            p.heading = unit(p.x - self.px, p.y - self.py);
            p.vx = p.heading.0 * p.speed;
            p.vy = p.heading.1 * p.speed;
            p.motion = AuxCrownSpent;
            self.effect(p.x, p.y, 9., 10, 2);
        }
        for i in 0..shots.len() {
            let a = &shots[i];
            if a.hostile || a.age < 2 {
                continue;
            }
            if a.motion == AuxTwinCatch {
                let found = shots
                    .iter()
                    .enumerate()
                    .find(|(j, b)| {
                        *j != i
                            && !b.hostile
                            && b.age > 1
                            && b.motion == AuxTwinLead
                            && a.frame == b.frame
                            && a.origin == b.origin
                            && (5..=7).contains(&b.elapsed.saturating_sub(a.elapsed))
                            && near_progress(a, b, 3.2)
                            && line_clear(&self.layout.cover, (a.x, a.y), (b.x, b.y))
                    })
                    .map(|(j, _)| j);
                if let Some(j) = found {
                    shots[j].age = 0;
                    shots[i].motion = AuxTwinned;
                    shots[i].damage = shots[i].damage.saturating_add(2);
                    self.effect(shots[i].x, shots[i].y, 7., 10, 2);
                }
            } else if a.motion == AuxBrickStitch {
                let probe = (a.x + a.vx, a.y + a.vy);
                let Some(wall) = self
                    .layout
                    .cover
                    .iter()
                    .find(|b| inside_cover(std::slice::from_ref(*b), probe.0, probe.1, 0.))
                else {
                    continue;
                };
                let found = shots
                    .iter()
                    .enumerate()
                    .find(|(j, b)| {
                        *j != i
                            && !b.hostile
                            && b.age > 1
                            && b.motion == AuxBrickPinned
                            && inside_cover(std::slice::from_ref(wall), b.origin.0, b.origin.1, 0.)
                            && square((a.x, a.y), (b.x, b.y)) <= 15. * 15.
                    })
                    .map(|(j, _)| j);
                if let Some(j) = found {
                    let speed = shots[i].speed;
                    let loc = (shots[i].x, shots[i].y);
                    let old = shots[i].heading;
                    let normal_x = inside_cover(std::slice::from_ref(wall), probe.0, loc.1, 0.);
                    let p = &mut shots[i];
                    let sign = if normal_x {
                        old.1.signum()
                    } else {
                        old.0.signum()
                    };
                    let sign = if sign == 0. { 1. } else { sign };
                    p.heading = if normal_x { (0., sign) } else { (sign, 0.) };
                    p.vx = p.heading.0 * speed;
                    p.vy = p.heading.1 * speed;
                    p.motion = AuxBrickSkim;
                    p.age = p.age.min(25);
                    shots[j].age = 0;
                    self.effect(loc.0, loc.1, 8., 12, 2);
                }
            }
        }
    }
    pub(in super::super) fn aux_next_wall(
        &mut self,
        p: &mut Shot,
        next: Point,
        _cx: bool,
        _cy: bool,
    ) -> bool {
        if p.hostile {
            return false;
        }
        if p.motion == AuxBrickStitch {
            if !inside_cover(&self.layout.cover, next.0, next.1, 0.) {
                return false;
            }
            p.motion = AuxBrickPinned;
            p.origin = next;
            p.vx = 0.;
            p.vy = 0.;
            p.age = p.age.min(75);
            self.effect(p.x, p.y, 8., 12, 2);
            return true;
        }
        if p.motion != AuxThinGlass {
            return false;
        }
        let mut entered = false;
        for i in 1..=16 {
            let t = i as f32 * 0.8;
            let a = (p.x + p.heading.0 * t, p.y + p.heading.1 * t);
            if !(X.0..=X.1).contains(&a.0) || !(Y.0..=Y.1).contains(&a.1) {
                break;
            }
            if inside_cover(&self.layout.cover, a.0, a.1, 0.2) {
                entered = true;
            } else if entered {
                p.x = a.0;
                p.y = a.1;
                p.speed *= 0.66;
                p.vx = p.heading.0 * p.speed;
                p.vy = p.heading.1 * p.speed;
                p.motion = AuxThinSpent;
                p.bounce = 0;
                p.ghost = false;
                self.effect(a.0, a.1, 8., 9, 2);
                return true;
            }
        }
        false
    }
    pub(in super::super) fn aux_next_floor(&mut self, p: &Shot, next: Point) -> bool {
        if p.hostile {
            return false;
        }
        if p.motion == AuxRubbleBrake {
            if let Some(h) = self.hazards.iter_mut().find(|h| {
                h.kind == arena_difficulty::RUBBLE
                    && h.warn == 0
                    && h.active > 2
                    && square(next, (h.x, h.y)) <= h.radius * h.radius
                    && line_clear(&self.layout.cover, next, (h.x, h.y))
            }) {
                h.active = h.active.saturating_sub(4).max(1);
                let at = (h.x, h.y);
                self.effect(at.0, at.1, 10., 12, 2);
                return true;
            }
        }
        if p.motion == AuxSpentCapsule {
            if let Some(v) = self.props.iter().find(|v| {
                v.spent
                    && v.fuse == 0
                    && v.kind != VENT
                    && square(next, (v.x, v.y)) <= 7. * 7.
                    && line_clear(&self.layout.cover, next, (v.x, v.y))
            }) {
                let sign = if (self.px - v.x) * (-p.heading.1) + (self.py - v.y) * p.heading.0 >= 0.
                {
                    -1.
                } else {
                    1.
                };
                let dir = (-p.heading.1 * sign, p.heading.0 * sign);
                let at = (v.x, v.y);
                let i = self.shots.len();
                self.friendly(
                    at.0,
                    at.1,
                    dir,
                    Build::default().stats(),
                    true,
                    false,
                    p.frame,
                );
                if let Some(b) = self.shots.get_mut(i) {
                    b.damage = 1;
                    b.age = b.age.min(18);
                    b.pair = None;
                }
                self.effect(at.0, at.1, 9., 11, 2);
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{fire, foe, lab, tick};
    use super::*;
    fn slab(x: i32, w: i32) -> Rect {
        Rect {
            x,
            y: 109,
            w,
            h: 34,
        }
    }
    #[test]
    fn real_clipping_places_a_short_clamped_wall_seam_then_followed_by_slide() {
        let mut r = lab(8);
        r.layout.cover.push(slab(208, 8));
        fire(&mut r);
        tick(&mut r, 8);
        assert!(
            r.shots
                .iter()
                .any(|b| b.motion == AuxBrickPinned && b.vx == 0. && b.vy == 0.)
        );
        tick(&mut r, 21);
        fire(&mut r);
        tick(&mut r, 8);
        assert!(!r.shots.iter().any(|b| b.motion == AuxBrickPinned));
        assert!(
            r.shots
                .iter()
                .any(|b| b.motion == AuxBrickSkim && b.vx == 0. && b.vy.abs() > 0.5 && b.x < 208.)
        );
    }
    #[test]
    fn belt_shortens_only_a_landed_real_lunge() {
        let mut r = lab(9);
        r.enemies.push(foe(226., 125.));
        r.enemies[1].lunge = 18;
        r.enemies[1].attack_dir = (-1., 0.);
        fire(&mut r);
        tick(&mut r, 5);
        assert!(r.enemies[1].hp < 40);
        assert!(r.enemies[1].lunge <= 2);
    }
    #[test]
    fn rubble_brake_shortens_only_active_rubble_and_leaves_warning_in_place() {
        fn time(warn: u16) -> (u16, u16) {
            let mut r = lab(10);
            r.difficulty = 4;
            r.hazards.push(Hazard {
                kind: arena_difficulty::RUBBLE,
                x: 209.,
                y: 125.,
                radius: 9.,
                warn,
                active: 27,
            });
            fire(&mut r);
            tick(&mut r, 6);
            (r.hazards[0].warn, r.hazards[0].active)
        }
        assert_eq!(time(20), (13, 27));
        let (warn, a) = time(0);
        assert_eq!(warn, 0);
        assert_eq!(a, 16);
    }
    #[test]
    fn quiet_stamp_marks_recovering_ordinary_enemy_and_never_damages_it() {
        let mut r = lab(11);
        r.enemies.push(foe(207., 125.));
        fire(&mut r);
        tick(&mut r, 7);
        assert_eq!(r.enemies[1].hp, 40);
        assert!(r.enemies[1].marked > 115);
        let mut r = lab(11);
        let mut e = foe(207., 125.);
        e.recovery = 0;
        r.enemies.push(e);
        fire(&mut r);
        tick(&mut r, 7);
        assert!(r.enemies[1].hp < 40);
        assert_eq!(r.enemies[1].marked, 0);
    }
    #[test]
    fn glass_physically_exits_one_thin_wall_but_not_two_or_one_thick_wall() {
        let mut r = lab(12);
        r.layout.cover.extend([slab(196, 5), slab(216, 6)]);
        r.enemies.push(foe(238., 125.));
        fire(&mut r);
        tick(&mut r, 4);
        assert!(
            r.shots
                .iter()
                .any(|b| b.motion == AuxThinSpent && b.x > 201. && b.x < 216.)
        );
        tick(&mut r, 11);
        assert_eq!(r.enemies[1].hp, 40);
        assert!(r.shots.is_empty());
        let mut r = lab(12);
        r.layout.cover.push(slab(196, 22));
        fire(&mut r);
        tick(&mut r, 10);
        assert!(r.shots.is_empty());
    }
    #[test]
    fn delayed_second_needle_actually_catches_its_first_without_cloning() {
        let mut r = lab(13);
        fire(&mut r);
        tick(&mut r, 16);
        assert_eq!(
            r.shots
                .iter()
                .filter(|p| p.motion == AuxTwinned && p.damage >= 3)
                .count(),
            1
        );
        assert!(
            !r.shots
                .iter()
                .any(|p| matches!(p.motion, AuxTwinLead | AuxTwinCatch))
        );
    }
    #[test]
    fn crown_waits_for_real_hp_loss_not_absorbed_hit_and_changes_once() {
        let mut r = lab(14);
        fire(&mut r);
        tick(&mut r, 2);
        r.px = 235.;
        r.hero_guard_ready = true;
        let hp = r.hp;
        r.hurt();
        tick(&mut r, 1);
        assert_eq!(r.hp, hp);
        assert!(r.shots.iter().any(|p| p.motion == AuxCrown && p.vx > 0.));
        r.invuln = 0;
        r.hurt();
        tick(&mut r, 1);
        assert!(r.hp < hp);
        assert!(
            r.shots
                .iter()
                .any(|p| p.motion == AuxCrownSpent && p.vx < 0.)
        );
        r.px = 165.;
        r.invuln = 0;
        r.hurt();
        tick(&mut r, 1);
        assert!(
            r.shots
                .iter()
                .any(|p| p.motion == AuxCrownSpent && p.vx < 0.)
        );
    }
    #[test]
    fn spent_capsule_turns_only_a_real_empty_prop_and_removes_primary() {
        let mut r = lab(15);
        r.props.push(Prop {
            x: 203.,
            y: 125.,
            kind: 0,
            spent: true,
            fuse: 0,
        });
        fire(&mut r);
        tick(&mut r, 6);
        assert!(!r.shots.iter().any(|p| p.motion == AuxSpentCapsule));
        assert_eq!(
            r.shots
                .iter()
                .filter(|p| p.motion == Normal && p.vx.abs() < 0.001 && p.vy.abs() > 1.)
                .count(),
            1
        );
        let mut r = lab(15);
        r.props.push(Prop {
            x: 203.,
            y: 125.,
            kind: 0,
            spent: false,
            fuse: 0,
        });
        fire(&mut r);
        tick(&mut r, 6);
        assert!(r.props[0].fuse > 0);
        assert!(
            !r.shots
                .iter()
                .any(|p| p.motion == Normal && p.vy.abs() > 1.)
        );
    }
}
