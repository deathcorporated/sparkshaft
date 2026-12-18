// SPDX-License-Identifier: GPL-3.0-only
//! Auxiliary IV: physical rack states and bounded live input choreography.
use super::*;
#[derive(Default)]
pub(super) struct Ensemble {
    player: Option<Point>,
    moved: bool,
    witness: Option<Shuttle>,
    tip: Option<(Point, u32)>,
}
struct Shuttle {
    origin: Point,
    birth: u32,
    target: usize,
    left: bool,
    used: bool,
}
impl Run {
    pub(in super::super::super) fn aux_solo_branch(
        &self,
        ray: QueuedRay,
    ) -> Option<[QueuedRay; 2]> {
        if ray.motion != AuxSoloYoke || ray.echo || self.fusion.slots.iter().flatten().count() != 1
        {
            return None;
        }
        Some([-0.25, 0.25].map(|angle| QueuedRay {
            motion: AuxSoloBranch,
            dir: rotate(ray.dir, angle),
            speed: ray.speed * 0.9,
            subshot: true,
            pair: None,
            ..ray
        }))
    }
    pub(super) fn aux_iv_emit(&self, m: Motion) -> Motion {
        match m {
            AuxDonorCoil => match self
                .active_gun()
                .map_or(0, |g| g.patterns & !(1u8 << g.weapon.index()))
                .trailing_zeros()
            {
                0 | 2 => AuxDonorLeft,
                1 => AuxDonorRight,
                _ => AuxDonorCoil,
            },
            AuxGearTempo => match active_slot(self) {
                Some(0) => AuxTempoZero,
                Some(1) => AuxTempoOne,
                _ => AuxGearTempo,
            },
            _ => m,
        }
    }
    pub(super) fn aux_iv_after_shot(&mut self, gun: usize) {
        if let Some(slot) = active_slot(self) {
            let previous = if slot == 0 { AuxTempoOne } else { AuxTempoZero };
            let at = (self.px, self.py);
            if let Some(p) = self.shots.iter_mut().find(|p| {
                !p.hostile
                    && p.motion == previous
                    && p.elapsed > 0
                    && square(at, (p.x, p.y)) <= 70. * 70.
                    && line_clear(&self.layout.cover, at, (p.x, p.y))
            }) {
                p.speed = (p.speed * 1.26).min(9.);
                redirect(p, p.heading);
                p.motion = AuxTempoDone;
            }
        }
        if crate::ranged_aux_catalog::relative(gun) != Some(31) {
            return;
        }
        let Some((point, until)) = self.aux_gear.ensemble.tip.take() else {
            return;
        };
        if self.tick > until {
            return;
        }
        if let Some(p) = self.shots.last_mut().filter(|p| {
            p.motion == AuxFadingGuide
                && (16. ..=96. * 96.).contains(&square((p.x, p.y), point))
                && line_clear(&self.layout.cover, (p.x, p.y), point)
        }) {
            let dir = unit(point.0 - p.x, point.1 - p.y);
            redirect(p, dir);
            p.motion = AuxGuideFollow;
        }
    }
    pub(in super::super::super) fn aux_iv_sample(&mut self, shots: &[Shot]) {
        let pos = (self.px, self.py);
        let sample = &mut self.aux_gear.ensemble;
        sample.moved = sample
            .player
            .replace(pos)
            .is_some_and(|old| square(pos, old) > 0.28);
        if let Some(tip) = shots.iter().find(|p| {
            !p.hostile
                && p.motion == AuxFadingGuide
                && p.age == 0
                && p.elapsed >= 12
                && p.hit_mask == 0
                && !p.bounced
        }) {
            sample.tip = Some(((tip.x, tip.y), self.tick.saturating_add(110)));
        }
    }
    pub(in super::super::super) fn aux_iv_flight(&mut self, p: &mut Shot) -> bool {
        if p.hostile {
            return false;
        }
        match p.motion {
            AuxDonorLeft | AuxDonorRight => {
                if (4..=21).contains(&p.elapsed) {
                    let s = if p.motion == AuxDonorLeft { -1. } else { 1. };
                    let h = rotate(p.heading, s * (p.elapsed as f32 * 0.20).sin() * 0.6);
                    p.vx = h.0 * p.speed;
                    p.vy = h.1 * p.speed;
                } else {
                    redirect(p, p.heading);
                }
            }
            AuxBladeBend => {
                if let Some(pose) = self
                    .melee
                    .pose()
                    .filter(|s| s.phase == crate::delve::melee::Phase::Active)
                    && self.melee_active
                    && p.elapsed > 0
                    && square((self.px, self.py), (p.x, p.y)) <= 25. * 25.
                    && line_clear(&self.layout.cover, (self.px, self.py), (p.x, p.y))
                {
                    redirect(p, pose.aim);
                    p.motion = AuxBladeAfter;
                    self.effect(p.x, p.y, 8., 9, 2);
                }
            }
            AuxQuietCoil => {
                let factor = if self.aux_gear.ensemble.moved {
                    1.22
                } else {
                    0.63
                };
                p.vx = p.heading.0 * p.speed * factor;
                p.vy = p.heading.1 * p.speed * factor;
            }
            AuxMuzzleTether => {
                if p.elapsed == 1 {
                    p.age = p.age.min(28);
                }
                if self.aux_gear.held
                    && !self.melee_active
                    && !self.mech.mounted()
                    && crate::ranged_aux_catalog::relative(self.active_gun_id()) == Some(29)
                {
                    let (x, y) = (self.px, self.py);
                    let dir = self.aim_manual;
                    let next = (x + dir.0 * 7., y + dir.1 * 7.);
                    if !blocked(&self.layout.cover, next.0, next.1, 0.7)
                        && line_clear(&self.layout.cover, (x, y), next)
                    {
                        (p.x, p.y) = next;
                    }
                    return true;
                }
                let dir = if self.aim_manual != (0., 0.) {
                    self.aim_manual
                } else {
                    p.heading
                };
                redirect(p, dir);
                p.motion = AuxMuzzleOut;
            }
            AuxFadingGuide if p.elapsed == 1 => p.age = p.age.min(17),
            _ => {}
        }
        false
    }
    pub(in super::super::super) fn aux_iv_hit(&mut self, p: &Shot, n: usize) {
        if !matches!(p.motion, AuxShuttleLeft | AuxShuttleRight) || p.hit_mask != 0 {
            return;
        }
        let left = p.motion == AuxShuttleLeft;
        let birth = self.tick.saturating_sub(u32::from(p.elapsed));
        let witness = &mut self.aux_gear.ensemble.witness;
        if let Some(w) = witness
            .as_mut()
            .filter(|w| w.origin == p.origin && w.birth == birth)
        {
            if !w.used && w.target != n && w.left != left {
                w.used = true;
                self.stamina = (self.stamina + 7.).min(STAMINA);
                self.effect(p.x, p.y, 8., 11, 2);
            }
        } else {
            *witness = Some(Shuttle {
                origin: p.origin,
                birth,
                target: n,
                left,
                used: false,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::{fire, foe, lab, tick};
    use super::*;
    use crate::delve::melee::MeleeId;
    use crate::ranged_aux_catalog::AUX;
    #[test]
    fn true_empty_second_slot_switches_the_solo_round_to_two_weak_branches() {
        let mut a = lab(24);
        fire(&mut a);
        assert_eq!(
            a.shots.iter().filter(|p| p.motion == AuxSoloYoke).count(),
            1
        );
        let mut b = lab(24);
        b.fusion.slots[1] = None;
        fire(&mut b);
        assert_eq!(
            b.shots
                .iter()
                .filter(|p| p.motion == AuxSoloBranch && p.damage == 1)
                .count(),
            2
        );
        assert!(!b.shots.iter().any(|p| p.motion == AuxSoloYoke));
    }
    #[test]
    fn donor_coil_reads_actual_union_not_the_base_chassis_as_donor() {
        let mut a = lab(25);
        fire(&mut a);
        tick(&mut a, 6);
        assert!(
            a.shots
                .iter()
                .any(|p| p.motion == AuxDonorCoil && p.vy.abs() < 0.01)
        );
        let mut b = lab(25);
        b.fusion.slots[0].as_mut().unwrap().patterns |= 1 << 2;
        fire(&mut b);
        tick(&mut b, 6);
        assert!(
            b.shots
                .iter()
                .any(|p| p.motion == AuxDonorLeft && p.vy < 0.)
        );
    }
    #[test]
    fn only_actual_near_active_melee_bends_a_visible_own_ray() {
        fn drive(wall: bool) -> Run {
            let mut r = lab(26);
            r.melee_loadout = Some(MeleeId::RushDrill);
            fire(&mut r);
            r.step(Input {
                melee_toggle: true,
                ..Default::default()
            });
            r.step(Input {
                ay: -1,
                fire: true,
                ..Default::default()
            });
            tick(&mut r, usize::from(MeleeId::RushDrill.spec().windup - 1));
            let b = r.shots.iter().find(|p| p.motion == AuxBladeBend).unwrap();
            r.px = b.x - 11.;
            r.py = b.y;
            if wall {
                r.layout.cover.push(Rect {
                    x: (b.x - 6.) as i32,
                    y: 116,
                    w: 3,
                    h: 19,
                });
            }
            tick(&mut r, 1);
            r
        }
        let open = drive(false);
        assert!(
            open.shots
                .iter()
                .any(|p| p.motion == AuxBladeAfter && p.vy < 0.)
        );
        let closed = drive(true);
        assert!(!closed.shots.iter().any(|p| p.motion == AuxBladeAfter));
    }
    #[test]
    fn gear_tempo_requires_another_hand_successful_fire_not_a_swap_alone() {
        let mut r = lab(27);
        fire(&mut r);
        tick(&mut r, usize::from(AUX[27].cooldown));
        let old = r.shots.iter().find(|p| p.motion == AuxTempoZero).unwrap();
        let speed = old.speed;
        r.px = old.x - 18.;
        r.py = old.y;
        r.step(Input {
            weapon_shift: 1,
            ..Default::default()
        });
        assert!(
            r.shots
                .iter()
                .any(|p| p.motion == AuxTempoZero && p.speed == speed)
        );
        r.step(Input {
            ax: 1,
            fire: true,
            ..Default::default()
        });
        assert!(
            r.shots
                .iter()
                .any(|p| p.motion == AuxTempoDone && p.speed > speed)
        );
    }
    #[test]
    fn quiet_coil_uses_measured_displacement_not_mere_held_direction() {
        let mut r = lab(28);
        fire(&mut r);
        tick(&mut r, 2);
        let slow = r.shots[0].vx;
        r.step(Input {
            dx: 1,
            ..Default::default()
        });
        assert!(r.shots[0].vx > slow * 1.6);
        tick(&mut r, 1);
        assert_eq!(r.shots[0].vx, slow);
        r.layout.cover.push(Rect {
            x: 170,
            y: 130,
            w: 36,
            h: 9,
        });
        r.step(Input {
            dy: 1,
            ..Default::default()
        });
        assert_eq!(r.shots[0].vx, slow);
    }
    #[test]
    fn muzzle_tether_follows_current_dual_hand_muzzle_till_real_release() {
        let mut r = lab(29);
        for _ in 0..6 {
            r.step(Input {
                dx: 1,
                ax: 1,
                fire: true,
                ..Default::default()
            });
        }
        assert_eq!(r.shots.len(), 1);
        let p = &r.shots[0];
        assert_eq!(p.motion, AuxMuzzleTether);
        assert!((p.x - r.px - 7.).abs() < 0.1);
        let age = p.age;
        r.step(Input {
            ay: -1,
            ..Default::default()
        });
        let p = &r.shots[0];
        assert_eq!(p.motion, AuxMuzzleOut);
        assert!(p.vy < 0. && p.age < age);
    }
    #[test]
    fn shuttle_requires_both_actual_contacts_on_different_foes_from_same_trigger() {
        let mut r = lab(30);
        r.enemies.extend([foe(225., 113.), foe(225., 137.)]);
        r.stamina = 50.;
        r.stamina_delay = 100;
        fire(&mut r);
        tick(&mut r, 14);
        assert!(r.enemies[1].hp < 40 && r.enemies[2].hp < 40);
        assert_eq!(r.stamina, 57.);
        let mut r = lab(30);
        r.enemies.push(foe(225., 113.));
        r.stamina = 50.;
        r.stamina_delay = 100;
        fire(&mut r);
        tick(&mut r, 14);
        assert_eq!(r.stamina, 50.);
    }
    #[test]
    fn a_room_transition_cannot_carry_a_probe_target_or_shuttle_witness() {
        let mut r = lab(31);
        fire(&mut r);
        tick(&mut r, 34);
        assert!(r.aux_gear.ensemble.tip.is_some());
        r.enter(2, 0);
        assert!(r.aux_gear.ensemble.tip.is_none());
        assert!(r.aux_gear.ensemble.witness.is_none());
        assert_eq!(r.aux_last_hp, r.hp);
        assert!(r.shots.is_empty());
    }

    #[test]
    fn fading_guide_requires_true_expiry_and_a_visible_reachable_tip() {
        fn check(wall: bool) {
            let mut r = lab(31);
            fire(&mut r);
            tick(&mut r, 34);
            assert!(r.aux_gear.ensemble.tip.is_some());
            r.py = 153.;
            if wall {
                r.layout.cover.push(Rect {
                    x: 217,
                    y: 120,
                    w: 6,
                    h: 37,
                });
            }
            r.step(Input {
                ay: -1,
                fire: true,
                ..Default::default()
            });
            if wall {
                assert!(
                    r.shots
                        .iter()
                        .any(|p| p.motion == AuxFadingGuide && p.vy < 0. && p.vx.abs() < 0.1)
                );
            } else {
                assert!(
                    r.shots
                        .iter()
                        .any(|p| p.motion == AuxGuideFollow && p.vy < 0. && p.vx > 1.)
                );
            }
            assert!(r.aux_gear.ensemble.tip.is_none());
        }
        check(false);
        check(true);
    }
}
