// SPDX-License-Identifier: GPL-3.0-only
//! Six distinct, ordinary input and terrain interactions without extra resources.
use super::ranged_aux_ballistic_runtime::v_clear;
use super::*;
use Motion::*;
const PIN_TICKS: u16 = 116;
const PIN_R: f32 = 3.8;
const KICK_COST: f32 = 14.;

fn fit_segment(a: Point, b: Point, p: Point) -> bool {
    let d = (b.0 - a.0, b.1 - a.1);
    let q = (p.0 - a.0, p.1 - a.1);
    let t = ((d.0 * q.0 + d.1 * q.1) / (d.0 * d.0 + d.1 * d.1).max(0.001)).clamp(0., 1.);
    square((a.0 + t * d.0, a.1 + t * d.1), p) <= PIN_R * PIN_R
}

impl Shot {
    pub fn aux_machine_heading(&self) -> Option<Point> {
        (!self.hostile && matches!(self.motion, AuxEnginePin | AuxEnginePinAlt))
            .then_some(self.heading)
    }

    pub fn aux_machine_readout(&self) -> Option<(u8, u32)> {
        if self.hostile {
            return None;
        }
        match self.motion {
            AuxEngineCock if self.elapsed < 5 => Some((0, 0xe9a879)),
            AuxEnginePin | AuxEnginePinAlt => Some((1, 0x90edbf)),
            AuxEngineGuide => Some((2, 0xd6f4b5)),
            AuxEngineBackRay => Some((3, 0xecc284)),
            _ => None,
        }
    }
}

impl Run {
    pub(in super::super) fn aux_vii_cross(&self, shots: &mut [Shot]) {
        // Current armed pins are processed old-to-new per slot. One pin survives
        // at most and can redirect one other shot; merely being close is not
        // enough if a wall cuts either physical segment.
        for (source, parked) in [
            (AuxEngineTrace, AuxEnginePin),
            (AuxEngineTraceAlt, AuxEnginePinAlt),
        ] {
            let tip =
                shots.iter().enumerate().rev().find_map(|(n, p)| {
                    (p.age > 0 && !p.hostile && p.motion == parked).then_some(n)
                });
            let Some(pin) = tip else {
                continue;
            };
            for (idx, p) in shots.iter_mut().enumerate() {
                if idx != pin && p.motion == parked {
                    p.age = 0;
                }
            }
            let target = (shots[pin].x, shots[pin].y);
            let heading = shots[pin].heading;
            let shot = shots.iter().enumerate().find_map(|(i, p)| {
                let a = (p.x, p.y);
                let b = (p.x + p.vx, p.y + p.vy);
                (p.age > 0
                    && !p.hostile
                    && p.motion == source
                    && p.elapsed >= 1
                    && p.elapsed < 8
                    && fit_segment(a, b, target)
                    && v_clear(&self.layout.cover, a, target)
                    && v_clear(&self.layout.cover, a, b))
                .then_some(i)
            });
            if let Some(i) = shot {
                let p = &mut shots[i];
                p.motion = AuxEngineGuide;
                p.heading = heading;
                p.vx = heading.0 * p.speed;
                p.vy = heading.1 * p.speed;
                shots[pin].age = 0;
            }
        }
    }

    pub(in super::super) fn aux_vii_flight(&mut self, p: &mut Shot) -> Option<bool> {
        if p.hostile {
            return None;
        }
        match p.motion {
            AuxEngineCock => {
                let multiplier = if p.elapsed < 5 { -0.38 } else { 1. };
                p.vx = p.heading.0 * p.speed * multiplier;
                p.vy = p.heading.1 * p.speed * multiplier;
            }
            AuxEngineDrop => {
                p.vx = p.heading.0 * p.speed;
                p.vy = p.heading.1 * p.speed + (0.17 * f32::from(p.elapsed)).min(2.72);
            }
            AuxEngineTrace | AuxEngineTraceAlt if p.elapsed >= 8 => {
                p.motion = if p.motion == AuxEngineTrace {
                    AuxEnginePin
                } else {
                    AuxEnginePinAlt
                };
                p.vx = 0.;
                p.vy = 0.;
                p.age = PIN_TICKS;
                p.pair = None;
                return Some(true);
            }
            AuxEnginePin | AuxEnginePinAlt => return Some(true),
            AuxEngineSide
                if p.elapsed == 1
                    && !p.subshot
                    && !self.mech.mounted()
                    && self.stamina >= KICK_COST =>
            {
                let previous = (self.px, self.py);
                for _ in 0..5 {
                    move_body(
                        &self.layout.cover,
                        &mut self.px,
                        &mut self.py,
                        -p.heading.1 * 1.5,
                        p.heading.0 * 1.5,
                        PLAYER_R,
                    );
                }
                if square(previous, (self.px, self.py)) > 0.05 {
                    self.stamina -= KICK_COST;
                    self.effect(previous.0, previous.1, 6., 8, 0);
                }
            }
            _ => {}
        }
        None
    }

    pub(in super::super) fn aux_vii_clear(&self, p: &Shot, next: Point) -> bool {
        let mechanical = matches!(
            p.motion,
            AuxEngineCock
                | AuxEngineDrop
                | AuxEnginePull
                | AuxEngineReturn
                | AuxEngineBackRay
                | AuxEngineTrace
                | AuxEngineTraceAlt
                | AuxEngineGuide
                | AuxEngineSide
        );
        if p.hostile || !mechanical || v_clear(&self.layout.cover, (p.x, p.y), next) {
            return true;
        }
        // Use the normal collision/bounce branch if it will already see contact.
        // Discard only a step that tunnels completely through thin physical cover.
        (p.motion != AuxEngineCock || p.elapsed >= 5)
            && [next, (p.x, next.1), (next.0, p.y)]
                .into_iter()
                .any(|q| inside_cover(&self.layout.cover, q.0, q.1, 0.))
    }

    pub(super) fn aux_vii_before_contact(&self, p: &Shot, n: usize) -> Option<bool> {
        let harmless = matches!(p.motion, AuxEnginePin | AuxEnginePinAlt)
            || p.motion == AuxEngineCock
                && (p.elapsed < 5
                    || !p.bounced
                        && self.enemies.get(n).is_some_and(|e| {
                            (e.x - p.origin.0) * p.heading.0 + (e.y - p.origin.1) * p.heading.1 < 0.
                        }));
        (!p.hostile && harmless).then_some(true)
    }

    pub(in super::super) fn aux_vii_landed(&mut self, p: &Shot, n: usize, s: Stats) {
        if p.hostile || p.subshot {
            return;
        }
        let Some(e) = self.enemies.get(n) else {
            return;
        };
        let at = (e.x, e.y);
        match p.motion {
            AuxEnginePull
                if e.hp > 0 && !guardian(e.kind) && v_clear(&self.layout.cover, at, p.origin) =>
            {
                let d = unit(p.origin.0 - at.0, p.origin.1 - at.1);
                let stop = (PLAYER_R + e.radius() + 5.).powi(2);
                let radius = e.radius();
                let e = &mut self.enemies[n];
                for _ in 0..6 {
                    if square((e.x, e.y), p.origin) <= stop
                        || square((e.x, e.y), (self.px, self.py)) <= stop
                    {
                        break;
                    }
                    move_body(
                        &self.layout.cover,
                        &mut e.x,
                        &mut e.y,
                        d.0 * 1.15,
                        d.1 * 1.15,
                        radius,
                    );
                }
            }
            AuxEngineReturn if n < 64 => {
                let origin = (at.0 + 34. * p.heading.0, at.1 + 34. * p.heading.1);
                if blocked(&self.layout.cover, origin.0, origin.1, 1.)
                    || !v_clear(&self.layout.cover, at, origin)
                {
                    return;
                }
                let before = self.shots.len();
                self.emit_ray(QueuedRay {
                    frames: 0,
                    origin,
                    dir: (-p.heading.0, -p.heading.1),
                    stats: s,
                    frame: p.frame,
                    motion: AuxEngineBackRay,
                    speed: 4.4,
                    subshot: true,
                    echo: false,
                    charge: false,
                    pair: None,
                });
                if let Some(q) = self.shots.get_mut(before) {
                    q.hit_mask = hit_bit(n);
                    q.age = 14;
                    q.pierce = 0;
                    q.bounce = 0;
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{fire, foe, lab, tick};
    use super::*;

    #[test]
    fn spring_cocks_in_same_lane_ignores_rear_bodies_then_hits_ahead() {
        let mut r = lab(48);
        r.enemies.extend([foe(178., 125.), foe(216., 125.)]);
        fire(&mut r);
        let start = r.shots[0].x;
        tick(&mut r, 2);
        assert!(r.shots[0].x < start - 2.);
        assert_eq!(r.shots[0].y, 125.);
        tick(&mut r, 17);
        assert_eq!(r.enemies[1].hp, 40);
        assert_eq!(r.enemies[2].hp, 39);

        let mut closed = lab(48);
        fire(&mut closed);
        let x = closed.shots[0].x.floor() as i32 - 4;
        closed.layout.cover.push(Rect {
            x,
            y: 119,
            w: 1,
            h: 12,
        });
        tick(&mut closed, 8);
        assert!(closed.shots.is_empty());
    }

    #[test]
    fn plumb_round_falls_toward_room_south_even_aimed_upward() {
        let mut r = lab(49);
        r.step(Input {
            ax: 1,
            ay: -1,
            fire: true,
            ..Input::default()
        });
        let (vx, vy) = (r.shots[0].vx, r.shots[0].vy);
        tick(&mut r, 9);
        assert!((r.shots[0].vx - vx).abs() < 0.01);
        assert!(r.shots[0].vy > vy + 1.3 && r.shots[0].vy < 0.);
        let mut r = lab(49);
        fire(&mut r);
        tick(&mut r, 13);
        assert!(r.shots[0].y > 135.);
    }

    #[test]
    fn hook_uses_true_hit_and_pulls_only_an_ordinary_visible_target() {
        let mut r = lab(50);
        r.enemies.push(foe(216., 125.));
        fire(&mut r);
        tick(&mut r, 11);
        assert!(r.enemies[1].hp < 40);
        assert!(r.enemies[1].x < 211.);
        assert_eq!(r.enemies[1].y, 125.);

        let mut blocked_run = lab(50);
        blocked_run.enemies.push(foe(216., 125.));
        blocked_run.layout.cover.push(Rect {
            x: 201,
            y: 117,
            w: 2,
            h: 15,
        });
        fire(&mut blocked_run);
        tick(&mut blocked_run, 14);
        assert_eq!(blocked_run.enemies[1].hp, 40);
        assert_eq!(blocked_run.enemies[1].x, 216.);
    }

    #[test]
    fn return_ray_hurts_different_enemy_only_when_its_actual_origin_is_open() {
        for covered in [false, true] {
            let mut r = lab(51);
            r.enemies.extend([foe(211., 125.), foe(237., 125.)]);
            if covered {
                r.layout.cover.push(Rect {
                    x: 242,
                    y: 119,
                    w: 1,
                    h: 12,
                });
            }
            fire(&mut r);
            tick(&mut r, 22);
            assert_eq!(r.enemies[1].hp, 39);
            assert_eq!(r.enemies[2].hp, if covered { 40 } else { 39 });
        }
    }

    #[test]
    fn copy_pin_requires_real_crossing_same_slot_and_is_consumed_once() {
        for same in [true, false] {
            let mut r = lab(52);
            fire(&mut r);
            tick(&mut r, 35);
            let pin = r.shots.iter().find(|p| p.motion == AuxEnginePin).unwrap();
            let target = (pin.x, pin.y);
            r.px = target.0;
            r.py = target.1 - 30.;
            if !same {
                r.gun_ids[1] = r.gun_ids[0];
                r.step(Input {
                    weapon_shift: 1,
                    ..Input::default()
                });
                assert_eq!(r.weapon, 1);
            }
            r.step(Input {
                ay: 1,
                fire: true,
                ..Input::default()
            });
            tick(&mut r, 6);
            let redirected = r
                .shots
                .iter()
                .filter(|p| p.motion == AuxEngineGuide)
                .collect::<Vec<_>>();
            assert_eq!(redirected.len(), usize::from(same));
            assert_eq!(r.shots.iter().any(|p| p.motion == AuxEnginePin), !same);
            if same {
                assert_eq!(redirected[0].heading, (1., 0.));
                assert!(redirected[0].x > target.0 + 5.);
            }
        }
    }

    #[test]
    fn side_kick_only_spends_stamina_if_movement_is_real_and_grants_no_invulnerability() {
        for covered in [false, true] {
            let mut r = lab(53);
            if covered {
                r.layout.cover.push(Rect {
                    x: 170,
                    y: 132,
                    w: 30,
                    h: 5,
                });
            }
            let p = (r.px, r.py);
            let stamina = r.stamina;
            fire(&mut r);
            assert_eq!(r.invuln, 0);
            assert_eq!(r.px, p.0);
            assert_eq!(r.py > p.1 + 1., !covered);
            assert_eq!(r.stamina < stamina - 13.5, !covered);
            let moved = r.py;
            tick(&mut r, 5);
            assert_eq!(r.py, moved);
        }
    }
}
