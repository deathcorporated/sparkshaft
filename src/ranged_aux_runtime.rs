// SPDX-License-Identifier: GPL-3.0-only
//! Scoped fantasy projectile interactions. No new items, saves or currencies.
use super::*;
#[path = "ranged_aux_next_runtime.rs"]
mod ranged_aux_next_runtime;
#[path="ranged_aux_gear_runtime.rs"]
mod ranged_aux_gear_runtime;
#[path="ranged_aux_ballistic_runtime.rs"]
mod ranged_aux_ballistic_runtime;
#[path="ranged_aux_flight_runtime.rs"]
mod ranged_aux_flight_runtime;
#[path="ranged_aux_machine_runtime.rs"]
mod ranged_aux_machine_runtime;
pub(super) use ranged_aux_gear_runtime::AuxGear;
type Point = (f32, f32);
fn square(a: Point, b: Point) -> f32 {
    dist2(a.0 - b.0, a.1 - b.1)
}
fn segment_square(a: Point, b: Point, o: Point) -> f32 {
    let v = (b.0 - a.0, b.1 - a.1);
    let r = (o.0 - a.0, o.1 - a.1);
    let denom = dist2(v.0, v.1);
    if denom <= 1E-6 {
        return square(a, o);
    }
    let t = ((r.0 * v.0 + r.1 * v.1) / denom).clamp(0., 1.);
    square(o, (a.0 + v.0 * t, a.1 + v.1 * t))
}
impl Run {
    pub(super) fn aux_cross(&mut self, shots: &mut [Shot]) {
        for i in 0..shots.len() {
            let a = &shots[i];
            if a.hostile || a.age < 2 || a.motion != Motion::AuxCrossedRails {
                continue;
            }
            let origin = (a.x, a.y);
            let target = shots
                .iter()
                .enumerate()
                .find(|(j, b)| {
                    *j != i
                        && !b.hostile
                        && b.age > 1
                        && b.motion == Motion::Normal
                        && a.frame != b.frame
                        && b.speed > 0.1
                        && a.speed > 0.1
                        && a.heading.0 * b.heading.0 + a.heading.1 * b.heading.1 < 0.25
                        && square(origin, (b.x, b.y)) < 10. * 10.
                        && segment_square(
                            (a.x - b.x, a.y - b.y),
                            (a.x + a.vx - b.x - b.vx, a.y + a.vy - b.y - b.vy),
                            (0., 0.),
                        ) < 3.3 * 3.3
                        && line_clear(&self.layout.cover, origin, (b.x, b.y))
                })
                .map(|(j, _)| j);
            if let Some(j) = target {
                shots[i].age = 0;
                shots[j].motion = Motion::AuxChargedRail;
                shots[j].damage = shots[j].damage.saturating_add(1);
                self.effect(origin.0, origin.1, 8., 10, 2);
            }
        }
    }
    pub(super) fn aux_wait(&self, p: &mut Shot) -> bool {
        if p.hostile {
            return false;
        }
        match p.motion {
            Motion::AuxBrickPinned => return true,
            Motion::AuxFalseReload => {
                let o = (p.x, p.y);
                if let Some((i, _)) = self.enemies.iter().enumerate().take(64).find(|(_, e)| {
                    let target = (e.x, e.y);
                    let ahead = (e.x - p.x) * p.heading.0 + (e.y - p.y) * p.heading.1;
                    e.hp > 0
                        && !guardian(e.kind)
                        && (1..=9).contains(&e.windup)
                        && (8. ..=33.).contains(&ahead)
                        && segment_square(
                            o,
                            (p.x + p.heading.0 * 33., p.y + p.heading.1 * 33.),
                            target,
                        ) < 7. * 7.
                        && line_clear(&self.layout.cover, o, target)
                }) {
                    p.motion = Motion::AuxWaitLatched;
                    p.hit_mask = hit_bit(i);
                    return true;
                }
            }
            Motion::AuxWaitLatched => {
                let i = p.hit_mask.trailing_zeros() as usize;
                if self.enemies.get(i).is_some_and(|e| {
                    e.hp > 0
                        && e.windup > 0
                        && square((p.x, p.y), (e.x, e.y)) < 42. * 42.
                        && line_clear(&self.layout.cover, (p.x, p.y), (e.x, e.y))
                }) {
                    return true;
                }
                p.motion = Motion::AuxWaitReleased;
                p.hit_mask = 0;
            }
            _ => {}
        }
        false
    }
    pub(super) fn aux_brush(&mut self, p: &mut Shot, next: Point) {
        if p.hostile || p.motion != Motion::AuxEdgeBrush {
            return;
        }
        let point = (p.x, p.y);
        let n = self.enemies.iter().enumerate().find_map(|(i, e)| {
            let o = (e.x, e.y);
            let radius = e.radius();
            let gap = segment_square(point, next, o);
            let beside = (o.0 - point.0) * p.heading.0 + (o.1 - point.1) * p.heading.1;
            (e.hp > 0
                && !guardian(e.kind)
                && beside.abs() < 6.
                && gap > (radius + 2.).powi(2)
                && gap < (radius + 6.).powi(2)
                && line_clear(&self.layout.cover, next, o))
            .then_some(i)
        });
        if let Some(n) = n {
            self.magic.aux_chill(n, 26);
            self.effect(self.enemies[n].x, self.enemies[n].y, 10., 10, 2);
            p.motion = Motion::Normal;
        }
    }
    pub(super) fn aux_pre_contact(&mut self, p: &mut Shot, n: usize) -> Option<bool> {
        if p.hostile {
            return None;
        }
        if let Some(reaction)=self.aux_vii_before_contact(p,n){return Some(reaction);}
        if let Some(reaction)=self.aux_vi_before_contact(p,n){return Some(reaction);}
        if p.motion == Motion::AuxPulseRow
            || p.motion == Motion::AuxBodySkip && (5..=12).contains(&p.elapsed)
        {
            return Some(true);
        }
        if p.motion==Motion::AuxManualNock && n<64 {p.hit_mask|=hit_bit(n);return Some(true);}
        if p.motion == Motion::AuxQuietStamp
            && !guardian(self.enemies[n].kind)
            && self.enemies[n].recovery >= 14
            && self.enemies[n].windup == 0
        {
            let e = &mut self.enemies[n];
            e.marked = e.marked.max(132);
            self.effect(p.x, p.y, 8., 11, 2);
            return Some(false);
        }
        if p.motion == Motion::AuxTwoCount && p.hit_mask == 0 && n < 64 {
            let e = &mut self.enemies[n];
            e.marked = e.marked.max(70);
            p.hit_mask |= hit_bit(n);
            self.effect(p.x, p.y, 8., 10, 2);
            return Some(true);
        }
        if p.motion != Motion::AuxShiftSeats || guardian(self.enemies[n].kind) {
            return None;
        }
        let a = (self.enemies[n].x, self.enemies[n].y);
        let target = self
            .enemies
            .iter()
            .enumerate()
            .filter_map(|(m, e)| {
                let b = (e.x, e.y);
                let ds = square(a, b);
                if m == n
                    || e.hp <= 0
                    || guardian(e.kind)
                    || !(16. * 16. ..=34. * 34.).contains(&ds)
                    || !line_clear(&self.layout.cover, (p.x, p.y), b)
                {
                    return None;
                }
                for j in 0..=8 {
                    let t = j as f32 / 8.;
                    if blocked(
                        &self.layout.cover,
                        a.0 + (b.0 - a.0) * t,
                        a.1 + (b.1 - a.1) * t,
                        7.,
                    ) {
                        return None;
                    }
                }
                if self.enemies.iter().enumerate().any(|(j, e)| {
                    j != n
                        && j != m
                        && e.hp > 0
                        && (square(a, (e.x, e.y)).min(square(b, (e.x, e.y))))
                            < (e.radius() + 7.).powi(2)
                }) {
                    return None;
                }
                Some((m, ds))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(m, _)| m);
        let m = target?;
        let b = (self.enemies[m].x, self.enemies[m].y);
        (self.enemies[n].x, self.enemies[n].y) = b;
        (self.enemies[m].x, self.enemies[m].y) = a;
        self.effect(a.0, a.1, 10., 11, 2);
        self.effect(b.0, b.1, 10., 11, 2);
        Some(false)
    }
    pub(super) fn aux_bonus(&self, p: &mut Shot, n: usize) -> bool {
        let exposed = p.motion == Motion::AuxExposeSiphon && self.magic.exposed(n);
        let raised = if exposed {
            3
        } else if p.motion == Motion::AuxTwoCount && p.hit_mask != 0 {
            2
        } else if p.motion == Motion::AuxStillBore && p.elapsed >= 24 && p.hit_mask == 0 {
            2
        } else {
            0
        };
        p.damage = p.damage.saturating_add(raised);
        exposed
    }
    pub(super) fn aux_after_contact(&mut self, p: &Shot, n: usize, before: i16, exposed: bool) {
        if self.enemies[n].hp >= before {
            return;
        }
        self.aux_iv_hit(p,n);
        if p.motion == Motion::AuxShortBelt && !guardian(self.enemies[n].kind) {
            self.enemies[n].lunge = self.enemies[n].lunge.min(2);
        }
        if exposed {
            self.magic.aux_close_exposure(n);
        }
        if p.motion == Motion::AuxLastEcho
            && before > 0
            && self.enemies[n].hp <= 0
            && p.hit_mask == 0
        {
            let slot = self.shots.len();
            self.friendly(
                p.x,
                p.y,
                (-p.heading.0, -p.heading.1),
                Build::default().stats(),
                true,
                false,
                p.frame,
            );
            if let Some(b) = self.shots.get_mut(slot) {
                b.age = b.age.min(15);
                b.damage = 1;
                b.hit_mask = hit_bit(n);
                b.pair = None;
            }
        }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::{
        magic_catalog::{Effect, SPELLS},
        ranged_aux_catalog,
    };
    pub(super) fn foe(x: f32, y: f32) -> Enemy {
        Enemy {
            x,
            y,
            hp: 40,
            max_hp: 40,
            kind: 0,
            windup: 0,
            recovery: 360,
            attack_dir: (1., 0.),
            marked: 0,
            cooldown: 360,
            lunge: 0,
        }
    }
    pub(super) fn lab(relative: usize) -> Run {
        let mut r = Run::new();
        r.enter(1, 0);
        r.px = 180.;
        r.py = 125.;
        r.auto_aim = false;
        r.layout.cover.clear();
        r.props.clear();
        r.enemies = vec![foe(345., 194.)];
        r.gun_ids[0] = ranged_aux_catalog::id(relative).unwrap() as u16;
        r
    }
    pub(super) fn fire(r: &mut Run) {
        r.step(Input {
            ax: 1,
            fire: true,
            ..Default::default()
        });
    }
    pub(super) fn tick(r: &mut Run, n: usize) {
        for _ in 0..n {
            r.step(Input::default());
        }
    }
    #[test]
    fn auxiliary_two_count_marks_first_and_hurts_second_once() {
        let mut r = lab(0);
        r.enemies.extend([foe(202., 125.), foe(227., 125.)]);
        fire(&mut r);
        tick(&mut r, 13);
        assert_eq!(r.enemies[1].hp, 40);
        assert!(r.enemies[1].marked > 0);
        assert!(r.enemies[2].hp <= 37);
    }
    #[test]
    fn auxiliary_siphon_consumes_actual_spell_exposure_after_contact() {
        let mut r = lab(1);
        r.enemies.push(foe(211., 125.));
        let id = SPELLS
            .iter()
            .position(|s| s.primary == Effect::Mark && s.secondary == Effect::Drain)
            .unwrap();
        r.set_spellbook([Some(id as u16), None, None, None, None]);
        r.step(Input {
            ax: 1,
            spell: Some(0),
            ..Default::default()
        });
        assert!(r.magic.exposed(1));
        let old = r.enemies[1].hp;
        fire(&mut r);
        tick(&mut r, 8);
        assert!(!r.magic.exposed(1));
        assert!(r.enemies[1].hp <= old - 4);
    }
    #[test]
    fn auxiliary_brush_hits_engine_chill_only_on_real_near_miss() {
        let mut r = lab(2);
        r.enemies.extend([foe(208., 135.5), foe(231., 137.5)]);
        fire(&mut r);
        tick(&mut r, 12);
        assert_eq!(r.enemies[1].hp, 40);
        assert_eq!(r.enemies[2].hp, 40);
        assert!((r.tick..r.tick + 2).any(|t| r.magic.enemy_waits(1, t)));
        assert!(!(r.tick..r.tick + 2).any(|t| r.magic.enemy_waits(2, t)));
    }
    #[test]
    fn auxiliary_swap_respects_clear_occupied_and_guardian_boundaries() {
        let mut r = lab(3);
        r.enemies.extend([foe(205., 125.), foe(211., 145.)]);
        fire(&mut r);
        tick(&mut r, 8);
        assert_eq!((r.enemies[1].x, r.enemies[1].y), (211., 145.));
        assert_eq!((r.enemies[2].x, r.enemies[2].y), (205., 125.));
        let mut r = lab(3);
        r.enemies.extend([foe(205., 125.), foe(211., 145.)]);
        r.layout.cover.push(Rect {
            x: 201,
            y: 134,
            w: 20,
            h: 4,
        });
        fire(&mut r);
        tick(&mut r, 8);
        assert_eq!((r.enemies[1].x, r.enemies[1].y), (205., 125.));
        assert!(r.enemies[1].hp < 40);
    }
    #[test]
    fn auxiliary_bore_awards_damage_only_after_long_uninterrupted_flight() {
        fn landed(x: f32) -> i16 {
            let mut r = lab(4);
            r.enemies.push(foe(x, 125.));
            fire(&mut r);
            tick(&mut r, 37);
            r.enemies[1].hp
        }
        assert_eq!(landed(212.) - landed(336.), 2);
    }
    #[test]
    fn auxiliary_wait_latches_a_real_windup_and_releases_when_enemy_fires() {
        let mut r = lab(5);
        let mut shooter = foe(210., 125.);
        shooter.kind = 1;
        shooter.windup = 8;
        shooter.attack_dir = (0., 1.);
        r.enemies.push(shooter);
        fire(&mut r);
        tick(&mut r, 1);
        let shot = r
            .shots
            .iter()
            .find(|s| s.motion == Motion::AuxWaitLatched)
            .unwrap();
        let x = shot.x;
        tick(&mut r, 3);
        assert_eq!(
            r.shots
                .iter()
                .find(|s| s.motion == Motion::AuxWaitLatched)
                .unwrap()
                .x,
            x
        );
        assert_eq!(r.enemies[1].hp, 40);
        tick(&mut r, 15);
        assert!(r.shots.iter().any(|s| s.hostile));
        assert!(r.enemies[1].hp < 40);
    }
    #[test]
    fn auxiliary_cross_requires_another_chassis_and_only_transfers_one_damage() {
        let frame = crate::ranged_aux_catalog::AUX[6].chassis;
        let mut r = lab(6);
        r.friendly(
            195.,
            125.,
            (-1., 0.),
            r.build.stats(),
            false,
            false,
            (frame + 1) % 3,
        );
        let damage = r.shots[0].damage;
        fire(&mut r);
        tick(&mut r, 2);
        let charged = r
            .shots
            .iter()
            .find(|s| s.motion == Motion::AuxChargedRail)
            .unwrap();
        assert_eq!(charged.damage, damage + 1);
        assert!(charged.vx < 0.);
        assert!(!r.shots.iter().any(|s| s.motion == Motion::AuxCrossedRails));
        let mut r = lab(6);
        r.friendly(195., 125., (-1., 0.), r.build.stats(), false, false, frame);
        fire(&mut r);
        tick(&mut r, 2);
        assert!(!r.shots.iter().any(|s| s.motion == Motion::AuxChargedRail));
    }
    #[test]
    fn auxiliary_echo_releases_one_short_rear_fragment_only_on_kill() {
        let mut r = lab(7);
        r.enemies.push(foe(205., 125.));
        r.enemies[1].hp = 1;
        fire(&mut r);
        tick(&mut r, 6);
        assert_eq!(r.enemies[1].hp, 0);
        assert_eq!(
            r.shots
                .iter()
                .filter(|s| s.vx < 0. && !s.hostile && s.age <= 15)
                .count(),
            1
        );
        let mut r = lab(7);
        r.enemies.push(foe(205., 125.));
        fire(&mut r);
        tick(&mut r, 6);
        assert!(r.enemies[1].hp > 0);
        assert!(!r.shots.iter().any(|s| s.vx < 0.));
    }
}
