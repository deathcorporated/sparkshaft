// SPDX-License-Identifier: GPL-3.0-only
//! Auxiliary III reacts to actual physical slot selections, input and flight.
use super::*;
use Motion::*;
#[derive(Default)]
pub(in super::super) struct AuxGear {
    held: bool,
    pointing: Option<Point>,
    queue_slot: Option<u8>,
    receipt: Option<u64>,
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
        if motion != AuxSlotLatch {
            return motion;
        }
        match active_slot(self) {
            Some(0) => AuxSlotZero,
            Some(1) => AuxSlotOne,
            _ => Motion::Normal,
        }
    }
    pub(in super::super) fn aux_gear_input(
        &mut self,
        gun: usize,
        i: Input,
        melee: bool,
        pointing: Point,
    ) {
        let fresh = i.fire && !std::mem::replace(&mut self.aux_gear.held, i.fire);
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
