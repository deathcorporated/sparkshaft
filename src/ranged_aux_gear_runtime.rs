// SPDX-License-Identifier: GPL-3.0-only
//! Auxiliary III reacts to actual physical slot selections, input and flight.
use super::*;
#[path = "ranged_aux_ensemble_runtime.rs"]
mod ranged_aux_ensemble_runtime;
use Motion::*;
#[derive(Default)]
pub(in super::super) struct AuxGear {
    held: bool,
    pub(in super::super) pointing: Option<Point>,
    queue_slot: Option<u8>,
    receipt: Option<u64>,
    ensemble: ranged_aux_ensemble_runtime::Ensemble,
}
fn redirect(b: &mut Shot, v: Point) {
    b.heading = v;
    b.vx = v.0 * b.speed;
    b.vy = v.1 * b.speed;
}
fn active_slot(r: &Run) -> Option<u8> {
    r.fusion
        .slots
        .iter()
        .position(|g| g.is_some_and(|g| g.weapon.index() == r.weapon))
        .map(|n| n as u8)
}
fn crossings(a: &Shot, b: &Shot) -> bool {
    let d = (a.x - b.x, a.y - b.y);
    segment_square(d, (d.0 + a.vx - b.vx, d.1 + a.vy - b.vy), (0., 0.)) <= 3.4 * 3.4
}
impl Run {
    pub(in super::super) fn aux_emit_motion(&self, motion: Motion) -> Motion {
        match motion {
            AuxSlotLatch => match active_slot(self) {
                Some(0) => AuxSlotZero,
                Some(1) => AuxSlotOne,
                _ => Motion::Normal,
            },
            AuxEngineTrace => match active_slot(self) {
                Some(0) => AuxEngineTrace,
                Some(1) => AuxEngineTraceAlt,
                _ => Motion::Normal,
            },
            _ => self.aux_iv_emit(motion),
        }
    }
    pub(in super::super) fn aux_gear_input(
        &mut self,
        gun: usize,
        i: Input,
        melee: bool,
        pointing: Point,
    ) {
        let was_held = std::mem::replace(&mut self.aux_gear.held, i.fire);
        let fresh = i.fire && !was_held;
        self.aux_gear.pointing = (pointing != (0., 0.) && !melee).then_some(pointing);
        if melee
            || self.mech.mounted()
            || crate::ranged_aux_catalog::relative(gun) != Some(19)
            || !fresh
            || self.shot_cd == 0
            || self.stamina < 8.
            || self.dodge > 0
        {
            return;
        }
        let pick = self.shots.iter().position(|p| {
            !p.hostile
                && p.motion == AuxTapSplit
                && (4..=17).contains(&p.elapsed)
                && line_clear(&self.layout.cover, (self.px, self.py), (p.x, p.y))
        });
        if let Some(n) = pick {
            let b = &mut self.shots[n];
            let (x, y, dir, frame, age) = (b.x, b.y, b.heading, b.frame, b.age);
            b.motion = AuxSplitOut;
            b.damage = 1;
            b.pierce = 0;
            b.pair = None;
            redirect(b, rotate(dir, 0.37));
            self.stamina -= 8.;
            let spawn = self.shots.len();
            self.friendly(
                x,
                y,
                rotate(dir, -0.37),
                Build::default().stats(),
                true,
                false,
                frame,
            );
            if let Some(extra) = self.shots.get_mut(spawn) {
                extra.damage = 1;
                extra.age = extra.age.min(age);
                extra.pierce = 0;
                extra.pair = None;
                extra.motion = AuxSplitOut;
            }
        }
    }
    pub(in super::super) fn aux_gear_after_shot(&mut self, gun: usize) {
        self.aux_iv_after_shot(gun);
        let Some(slot) = active_slot(self) else {
            return;
        };
        if crate::ranged_aux_catalog::relative(gun) == Some(21) {
            self.aux_gear.queue_slot = Some(slot);
            return;
        }
        if !self.aux_gear.queue_slot.is_some_and(|old| old != slot) {
            return;
        }
        let dest = (self.px, self.py);
        if let Some(ray) = self.queued_rays.iter_mut().find(|q| {
            q.motion == AuxQueuedShift
                && q.frames > 1
                && (16. ..=48. * 48.).contains(&square(q.origin, dest))
                && line_clear(&self.layout.cover, q.origin, dest)
        }) {
            ray.origin = dest;
            ray.motion = AuxQueueMoved;
        }
    }
    pub(in super::super) fn aux_gear_pause(&mut self, p: &mut Shot) -> bool {
        if p.hostile {
            return false;
        }
        match p.motion {
            AuxSlotZero | AuxSlotOne => {
                let owner = u8::from(p.motion == AuxSlotOne);
                if active_slot(self).is_some_and(|slot| slot != owner) {
                    return true;
                }
            }
            AuxBorrowSpare if p.elapsed >= 6 => {
                let chosen = self
                    .spare_guns
                    .iter()
                    .find_map(|g| g.and_then(|id| GUNS.get(id as usize)));
                if let Some(g) = chosen {
                    match g.chassis {
                        0 => redirect(p, rotate(p.heading, -0.46)),
                        1 => redirect(p, rotate(p.heading, 0.46)),
                        2 => p.pierce = p.pierce.saturating_add(1).min(6),
                        _ => {}
                    }
                }
                p.motion = AuxBorrowed;
            }
            AuxManualNock if p.elapsed >= 5 => {
                if let Some(manual) = self.aux_gear.pointing
                    && manual.0 * p.heading.0 + manual.1 * p.heading.1 >= 0.5
                    && line_clear(&self.layout.cover, (self.px, self.py), (p.x, p.y))
                {
                    p.motion = AuxManualArmed;
                    self.effect(p.x, p.y, 8., 9, 2);
                }
            }
            AuxRelayPickup if p.elapsed >= 12 => {
                p.motion = AuxPickupPark;
                p.age = p.age.min(66);
                self.effect(p.x, p.y, 8., 11, 2);
                return true;
            }
            AuxPickupPark => {
                let d = square((self.px, self.py), (p.x, p.y));
                if d <= 49. && line_clear(&self.layout.cover, (self.px, self.py), (p.x, p.y)) {
                    p.motion = AuxPickupOut;
                    p.hit_mask = 0;
                    redirect(p, self.aim_manual);
                    p.pair = None;
                } else {
                    return true;
                }
            }
            _ => {}
        }
        false
    }
    pub(in super::super) fn aux_gear_cross(&mut self, shots: &mut [Shot]) {
        let receipt = self.weapon_pair_receipt();
        let old = std::mem::replace(&mut self.aux_gear.receipt, receipt.map(|p| p.tick));
        if let Some(completed) = receipt
            && Some(completed.tick) != old
            && let Some(target) = self
                .enemies
                .get(completed.proc.target as usize)
                .filter(|e| e.hp > 0)
            && let Some(p) = shots.iter_mut().find(|p| {
                !p.hostile
                    && p.motion == AuxReceiptPath
                    && p.elapsed > 0
                    && (9. ..=70. * 70.).contains(&square((p.x, p.y), (target.x, target.y)))
                    && line_clear(&self.layout.cover, (p.x, p.y), (target.x, target.y))
            })
        {
            let dir = unit(target.x - p.x, target.y - p.y);
            redirect(p, dir);
            p.motion = AuxReceiptOut;
            p.pair = None;
        }
        for i in 0..shots.len() {
            let a = &shots[i];
            if a.hostile || a.motion != AuxOrbitSwap || a.age < 2 {
                continue;
            }
            let target = shots
                .iter()
                .enumerate()
                .find(|(j, b)| {
                    *j != i
                        && !b.hostile
                        && b.motion == Motion::Normal
                        && b.age > 1
                        && a.frame != b.frame
                        && a.heading.0 * b.heading.0 + a.heading.1 * b.heading.1 < 0.76
                        && crossings(a, b)
                        && line_clear(&self.layout.cover, (a.x, a.y), (b.x, b.y))
                })
                .map(|(j, _)| j);
            if let Some(j) = target {
                let (ahead, behind) = (shots[i].heading, shots[j].heading);
                redirect(&mut shots[i], behind);
                redirect(&mut shots[j], ahead);
                shots[i].motion = AuxSwapped;
                shots[j].motion = AuxSwapped;
                self.effect(shots[i].x, shots[i].y, 8., 9, 2);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::weapon_profiles::WeaponUnit;
    use super::super::tests::{fire, foe, lab, tick};
    use super::*;
    use crate::{
        ranged_aux_catalog::{self, AUX},
        synergy::EventKind,
    };
    #[test]
    fn slot_latch_parks_with_real_other_slot_and_only_resumes_at_original() {
        let mut r = lab(16);
        fire(&mut r);
        tick(&mut r, 2);
        assert!(r.shots.iter().any(|p| p.motion == AuxSlotZero));
        let x = r.shots[0].x;
        let age = r.shots[0].age;
        r.step(Input {
            weapon_shift: 1,
            ..Default::default()
        });
        tick(&mut r, 3);
        assert_eq!(r.shots[0].x, x);
        assert!(r.shots[0].age < age);
        r.step(Input {
            melee_toggle: true,
            ..Default::default()
        });
        tick(&mut r, 1);
        assert_eq!(r.shots[0].x, x);
        r.step(Input {
            melee_toggle: true,
            ..Default::default()
        });
        r.step(Input {
            weapon_shift: -1,
            ..Default::default()
        });
        assert!(r.shots[0].x > x);
    }
    #[test]
    fn orbit_axes_preserve_both_speeds_and_damage_when_courses_are_truly_crossing() {
        let mut r = lab(17);
        r.friendly(
            196.,
            125.,
            (-1., 0.),
            r.build.stats(),
            false,
            false,
            (AUX[17].chassis + 1) % 3,
        );
        let (damage, speed) = (r.shots[0].damage, r.shots[0].speed);
        fire(&mut r);
        tick(&mut r, 3);
        let changed: Vec<_> = r.shots.iter().filter(|b| b.motion == AuxSwapped).collect();
        assert_eq!(changed.len(), 2);
        assert_eq!((changed[0].damage, changed[0].speed), (damage, speed));
        assert!(changed[0].vx > 0. && changed[1].vx < 0.);
    }
    #[test]
    fn spare_calibration_uses_first_real_model_and_never_consumes_it() {
        let mut r = lab(18);
        r.spare_guns[1] = Some(0);
        r.spare_guns[2] = Some(1);
        let before = r.spare_guns;
        fire(&mut r);
        tick(&mut r, 7);
        assert!(r.shots[0].vy < 0.);
        assert_eq!(r.shots[0].motion, AuxBorrowed);
        assert_eq!(r.spare_guns, before);
        let mut r = lab(18);
        r.spare_guns[1] = Some(1);
        fire(&mut r);
        tick(&mut r, 7);
        assert!(r.shots[0].vy > 0.);
    }
    #[test]
    fn tap_split_waits_for_fresh_press_then_pays_once_and_retires_original_mode() {
        let mut r = lab(19);
        fire(&mut r);
        for _ in 0..7 {
            fire(&mut r);
        }
        assert_eq!(r.shots.len(), 1);
        assert_eq!(r.shots[0].motion, AuxTapSplit);
        tick(&mut r, 1);
        let before = r.stamina;
        fire(&mut r);
        assert_eq!(r.stamina, before - 8.);
        assert_eq!(
            r.shots
                .iter()
                .filter(|p| p.motion == AuxSplitOut && p.damage == 1)
                .count(),
            2
        );
        assert!(r.shots.iter().any(|p| p.vy < 0.) && r.shots.iter().any(|p| p.vy > 0.));
        tick(&mut r, 1);
        fire(&mut r);
        assert_eq!(
            r.shots.iter().filter(|p| p.motion == AuxSplitOut).count(),
            2
        );
    }
    #[test]
    fn unarmed_manual_bolt_passes_target_and_true_aim_after_launch_rearms() {
        let mut normal = lab(20);
        normal.enemies.push(foe(220., 125.));
        fire(&mut normal);
        tick(&mut normal, 12);
        assert_eq!(normal.enemies[1].hp, 40);
        let mut r = lab(20);
        r.enemies.push(foe(220., 125.));
        fire(&mut r);
        tick(&mut r, 4);
        r.step(Input {
            ax: 1,
            ..Default::default()
        });
        assert!(r.shots.iter().any(|p| p.motion == AuxManualArmed));
        tick(&mut r, 10);
        assert!(r.enemies[1].hp < 40);
    }
    #[test]
    fn actual_second_hand_fire_moves_one_pending_needle_without_restarting_delay() {
        fn check(block: bool) {
            let mut r = lab(21);
            fire(&mut r);
            let origin = r
                .queued_rays
                .iter()
                .find(|q| q.motion == AuxQueuedShift)
                .unwrap()
                .origin;
            tick(&mut r, 10);
            let timing = r
                .queued_rays
                .iter()
                .find(|q| q.motion == AuxQueuedShift)
                .unwrap()
                .frames;
            r.px = 212.;
            r.py = 125.;
            if block {
                r.layout.cover.push(Rect {
                    x: 197,
                    y: 114,
                    w: 7,
                    h: 21,
                });
            }
            let count = r.attack_count;
            r.step(Input {
                weapon_shift: 1,
                fire: true,
                ax: 1,
                ..Default::default()
            });
            assert_eq!(r.attack_count, count + 1);
            let pending = r
                .queued_rays
                .iter()
                .find(|q| matches!(q.motion, AuxQueuedShift | AuxQueueMoved))
                .unwrap();
            assert_eq!(pending.frames + 1, timing);
            if block {
                assert_eq!(pending.origin, origin);
                assert_eq!(pending.motion, AuxQueuedShift);
            } else {
                assert_eq!(pending.origin, (212., 125.));
                assert_eq!(pending.motion, AuxQueueMoved);
            }
        }
        check(false);
        check(true);
        let mut held = lab(21);
        for _ in 0..19 {
            fire(&mut held);
        }
        assert_eq!(
            held.queued_rays
                .iter()
                .filter(|q| q.motion == AuxQueuedShift)
                .count(),
            1
        );
    }
    #[test]
    fn physical_pickup_resumes_parked_ray_from_its_location_and_never_clones() {
        let mut r = lab(22);
        fire(&mut r);
        tick(&mut r, 13);
        let p = r.shots.iter().find(|b| b.motion == AuxPickupPark).unwrap();
        let (x, y, age) = (p.x, p.y, p.age);
        tick(&mut r, 3);
        assert_eq!((r.shots[0].x, r.shots[0].y), (x, y));
        r.px = x - 3.;
        r.py = y;
        r.step(Input {
            ay: -1,
            ..Default::default()
        });
        assert_eq!(r.shots.len(), 1);
        assert_eq!(r.shots[0].motion, AuxPickupOut);
        assert!(r.shots[0].vy < 0. && r.shots[0].age < age);
    }
    #[test]
    fn receipt_path_reacts_to_the_actual_new_pair_result_not_pending_tag() {
        let mut r = lab(23);
        r.enemies.push(foe(217., 150.));
        let aux = ranged_aux_catalog::id(23).unwrap() as u16;
        let lead = WeaponUnit::Ranged(1);
        let follow = WeaponUnit::Ranged(aux);
        r.set_pair_unlocked(true);
        r.select_weapon_pair([lead, follow]).unwrap();
        fire(&mut r);
        tick(&mut r, 1);
        let a = r.pair_stamp(lead).unwrap();
        let b = r.pair_stamp(follow).unwrap();
        r.pair_event(a, EventKind::VolleyHit, Some(1));
        tick(&mut r, 1);
        assert!(r.shots.iter().any(|p| p.motion == AuxReceiptPath));
        assert!(r.weapon_pair_receipt().is_none());
        r.pair_event(b, EventKind::Hit, Some(1));
        assert_eq!(r.weapon_pair_receipt().unwrap().proc.target, 1);
        tick(&mut r, 1);
        assert!(
            r.shots
                .iter()
                .any(|p| p.motion == AuxReceiptOut && p.vy > 0. && p.pair.is_none())
        );
    }
}
