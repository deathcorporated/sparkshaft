// SPDX-License-Identifier: GPL-3.0-only
//! Runtime for new catalog ids. The old 0–4 arena actors are dispatched
//! separately in the parent and keep their original moves.
use super::*;
use crate::{
    bestiary::{MobSpec, mob},
    bestiary_boss::{ATTACKS, Attack, BossSpec, boss},
    bestiary_waves::{charge, crossfire},
};

impl Enemy {
    /// During a tell/recovery, the phase is latched so crossing half HP cannot
    /// turn a visible attack cue into an entirely different attack.
    pub fn arena_attack(&self) -> Option<&'static Attack> {
        let spec = boss(self.kind)?;
        if (self.windup > 0 || self.recovery > 0)
            && self.cooldown > 0
            && let Some(pattern) = ATTACKS.get(usize::from(self.cooldown - 1))
        {
            return Some(pattern);
        }
        Some(spec.pattern(self.hp))
    }
}

impl Run {
    pub(super) fn think_bestiary(&mut self, n: usize) {
        let Some(e) = self.enemies.get_mut(n) else {
            return;
        };
        if e.hp <= 0 {
            return;
        }
        e.marked = e.marked.saturating_sub(1);
        let kind = e.kind;
        if let Some(spec) = mob(kind) {
            self.step_mob(n, spec);
        } else if let Some(spec) = boss(kind) {
            self.step_guardian(n, spec);
        }
    }

    /// Only active late-campaign tells can trigger a formation attack. Killing
    /// the lead attacker or breaking its sight before the follower commits
    /// prevents the combination. Already started tells are never skipped.
    fn formation_tell(&self, n: usize, s: &MobSpec, p: (f32, f32)) -> Option<u16> {
        if self.room < 2 * crate::delve_layout::ZONE_LEN || !self.is_campaign() {
            return None;
        }
        let e = &self.enemies[n];
        let ours = unit(e.x - p.0, e.y - p.1);
        for (i, lead) in self.enemies.iter().enumerate() {
            if i == n || lead.hp <= 0 || !line_clear(&self.layout.cover, (lead.x, lead.y), p) {
                continue;
            }
            let Some(other) = mob(lead.kind) else {
                continue;
            };
            // Mortar flushes a floor mark; the charger follows after the blast
            // instead of attacking at the same instant, leaving a dodge window.
            if charge(s.brain) && other.brain == 7 && (12..=28).contains(&lead.windup) {
                let locked = (lead.x + lead.attack_dir.0, lead.y + lead.attack_dir.1);
                if dist2(locked.0 - p.0, locked.1 - p.1) <= 42. * 42. {
                    return Some((lead.windup + 13).clamp(25, 41));
                }
            }
            // Two shooters need distinctly different angles. A second tell
            // begins before the first volley launches; moving behind either wall or
            // focusing one gunner avoids the crossfire.
            if crossfire(s.brain) && crossfire(other.brain) && (9..=22).contains(&lead.windup) {
                let theirs = unit(lead.x - p.0, lead.y - p.1);
                if ours.0 * theirs.0 + ours.1 * theirs.1 <= 0.60 {
                    return Some((lead.windup + 17).clamp(26, 39));
                }
            }
        }
        None
    }

    fn step_mob(&mut self, n: usize, s: &MobSpec) {
        let p = (self.px, self.py);
        let e = &self.enemies[n];
        let o = (e.x, e.y);
        let aim = unit(p.0 - o.0, p.1 - o.1);
        let d = dist2(p.0 - o.0, p.1 - o.1).sqrt();
        let los = line_clear(&self.layout.cover, o, p);
        let visible = los && !self.workshop_h.occludes(o, p);
        let r = e.radius();
        let tier = if self.is_campaign() {
            self.layout.zone.min(3) as u8
        } else {
            0
        };
        let tempo = tier.saturating_sub(1);
        let fork_bonus = u8::from(tempo > 0 && self.route != 0);
        if e.lunge > 0 {
            let e = &mut self.enemies[n];
            e.lunge -= 1;
            let a = unit(e.attack_dir.0, e.attack_dir.1);
            let sp = if s.brain == 9 { 5.2 } else { 5.7 };
            let before = (e.x, e.y);
            move_body(
                &self.layout.cover,
                &mut e.x,
                &mut e.y,
                a.0 * sp,
                a.1 * sp,
                r,
            );
            if dist2(e.x - before.0, e.y - before.1) < 0.2 {
                e.lunge = 0;
            }
            if self
                .workshop_d
                .lunge(&self.layout.cover, before, (e.x, e.y))
            {
                e.lunge = 0;
                return;
            }
            if dist2(e.x - p.0, e.y - p.1) < (r + 5.).powi(2)
                && line_clear(&self.layout.cover, (e.x, e.y), p)
            {
                self.hurt();
            }
            return;
        }

        if e.windup > 0 {
            let locked = self.workshop_d_lamp_keeps_lock(n) || self.workshop_i_keeps_vector(n);
            let e = &mut self.enemies[n];
            e.windup -= 1;
            if s.trick == 0 && e.windup == 10 && los && !locked {
                e.attack_dir = if s.brain == 7 {
                    (p.0 - o.0, p.1 - o.1)
                } else {
                    aim
                };
                self.effect(o.0, o.1, 10., 11, 2); // visible feint accent
            }
            if s.brain == 7 && self.enemies[n].windup % 6 == 0 {
                let v = self.enemies[n].attack_dir;
                self.effect(o.0 + v.0, o.1 + v.1, 21., 9, 9);
            }
            if s.trick == 2 && self.enemies[n].windup % 7 == 0 {
                self.effect(o.0, o.1, r + 3., 10, 2);
            }
            if self.enemies[n].windup == 0 {
                self.enemies[n].recovery = s.recovery;
                let cadence = if s.brain == 7 { 31u16 } else { 22u16 };
                // Faster re-engagement deep in the shaft, but s.recovery and
                // the full vulnerability window stay intact.
                self.enemies[n].cooldown = cadence - u16::from(tempo * 3 + fork_bonus * 2);
                self.mob_attack(n, s, false);
                if s.trick == 4 {
                    let e = &self.enemies[n];
                    let a = unit(e.attack_dir.0, e.attack_dir.1);
                    for angle in [-0.74, 0.74] {
                        self.bestiary_round(o, rotate(a, angle), 2.1, 53);
                    }
                }
            }
            return;
        }
        if e.recovery > 0 {
            let e = &mut self.enemies[n];
            e.recovery -= 1;
            if s.trick == 1 && e.recovery >= s.recovery.saturating_sub(16) {
                // Leave the opening in time, not just a different armor value.
                move_body(
                    &self.layout.cover,
                    &mut e.x,
                    &mut e.y,
                    -aim.0 * s.speed * 1.1,
                    -aim.1 * s.speed * 1.1,
                    r,
                );
            }
            let recovery = e.recovery;
            if s.trick == 3 && recovery == s.recovery.saturating_sub(9) {
                let q = if s.brain == 7 {
                    (e.x + e.attack_dir.0, e.y + e.attack_dir.1)
                } else {
                    (e.x, e.y)
                };
                self.effect(
                    q.0,
                    q.1,
                    if s.brain == 7 { 21. } else { 14. },
                    10,
                    if s.brain == 7 { 9 } else { 2 },
                );
            }
            if s.trick == 3 && recovery == s.recovery.saturating_sub(18) {
                self.mob_attack(n, s, true);
            }
            return;
        }

        let support = if visible && d <= s.range && (5..=15).contains(&e.cooldown) {
            self.formation_tell(n, s, p)
        } else {
            None
        };
        let e = &mut self.enemies[n];
        e.cooldown = e.cooldown.saturating_sub(1);
        let sign = if (self.tick / 35 + u32::from(e.kind)) % 2 == 0 {
            1.
        } else {
            -1.
        };
        if (e.cooldown == 0 || support.is_some()) && d <= s.range && visible {
            e.windup = support.unwrap_or(s.windup);
            let decoy = if matches!(s.brain, 1 | 3 | 5 | 6 | 7 | 8) {
                self.workshop_d.decoy(&self.layout.cover, o, p, n, s.range)
            } else {
                None
            };
            let focus = decoy.unwrap_or(p);
            e.attack_dir = if s.brain == 7 {
                (focus.0 - o.0, focus.1 - o.1)
            } else {
                unit(focus.0 - o.0, focus.1 - o.1)
            };
            if support.is_some() {
                self.effect(o.0, o.1, r + 4., 13, 2);
            }
            return;
        }
        let side = rotate(aim, std::f32::consts::FRAC_PI_2 * sign);
        let approach = steer(&self.layout.cover, o, p, r);
        let direction = if !visible || d > s.range + 12. {
            approach
        } else {
            // Each brain reacts independently to spacing; all steering falls
            // back to the shared cover-aware corner routing if occluded.
            match s.brain {
                0 | 2 => {
                    if d > 26. {
                        aim
                    } else {
                        (0., 0.)
                    }
                }
                1 => {
                    if d < 75. {
                        (-aim.0, -aim.1)
                    } else {
                        side
                    }
                }
                3 => {
                    if d > 43. {
                        aim
                    } else {
                        (0., 0.)
                    }
                }
                4 => radial(aim, side, if d > 78. { 0.32 } else { -0.30 }),
                5 => {
                    if d < 83. {
                        (-aim.0, -aim.1)
                    } else {
                        side
                    }
                }
                6 => radial(aim, side, 0.63),
                7 => {
                    if d < 36. {
                        radial(aim, side, -0.75)
                    } else {
                        (0., 0.)
                    }
                }
                8 => radial(aim, side, 0.42),
                _ => {
                    if d > s.range - 3. {
                        aim
                    } else {
                        (0., 0.)
                    }
                }
            }
        };
        let haste = if s.brain == 8 && self.tick % 28 < 7 {
            1.31
        } else {
            1.
        };
        let speed = s.speed * haste * (1. + f32::from(tempo * 6 + fork_bonus * 4) / 100.);
        move_body(
            &self.layout.cover,
            &mut e.x,
            &mut e.y,
            direction.0 * speed,
            direction.1 * speed,
            r,
        );
    }

    fn mob_attack(&mut self, n: usize, s: &MobSpec, echo: bool) {
        let e = &self.enemies[n];
        let o = (e.x, e.y);
        let dir = e.attack_dir;
        let a = unit(dir.0, dir.1);
        let p = (self.px, self.py);
        match s.brain {
            0 => {
                self.effect(o.0 + a.0 * 17., o.1 + a.1 * 17., 14., 12, 3);
                let dx = p.0 - o.0;
                let dy = p.1 - o.1;
                let f = dx * a.0 + dy * a.1;
                let across = dx * a.1 - dy * a.0;
                let sight = line_clear(&self.layout.cover, o, p);
                if (0. ..=s.range + 3.).contains(&f) && across.abs() < 11. && sight {
                    self.hurt();
                } else if !echo {
                    self.workshop_j.missed(n, o, p, sight);
                }
            }
            1 => self.bestiary_round(o, a, 3.3, 103),
            2 | 9 => {
                self.enemies[n].lunge = if echo {
                    8
                } else if s.brain == 9 {
                    12
                } else {
                    18
                };
            }
            3 => self.bestiary_fan(o, a, &[-0.63, -0.31, 0., 0.31, 0.63], 2.20),
            4 => {
                for i in 0..8 {
                    self.bestiary_round(
                        o,
                        rotate(a, i as f32 * std::f32::consts::TAU / 8.),
                        2.0,
                        71,
                    );
                }
            }
            5 => self.bestiary_fan(o, a, &[-0.16, 0.16], 2.7),
            6 => self.bestiary_fan(o, a, &[-0.29, 0.04, 0.36], 2.85),
            7 => {
                let target = (o.0 + dir.0, o.1 + dir.1);
                self.effect(target.0, target.1, 21., 20, 3);
                if dist2(target.0 - p.0, target.1 - p.1) < 21. * 21.
                    && line_clear(&self.layout.cover, target, p)
                {
                    self.hurt();
                }
                for i in 0..6 {
                    self.bestiary_round(
                        target,
                        rotate(a, i as f32 * std::f32::consts::TAU / 6.),
                        1.8,
                        43,
                    );
                }
            }
            _ => {
                // Opposite-origin charge pair converges on a tracked central lane.
                let side = (-a.1, a.0);
                for k in [-1., 1.] {
                    let origin = (o.0 + side.0 * k * 12., o.1 + side.1 * k * 12.);
                    self.bestiary_round(origin, rotate(a, -k * 0.24), 2.58, 78);
                }
            }
        }
    }

    fn step_guardian(&mut self, n: usize, s: &BossSpec) {
        let e = &self.enemies[n];
        let o = (e.x, e.y);
        let p = (self.px, self.py);
        let a = unit(p.0 - o.0, p.1 - o.1);
        let r = e.radius();
        let los = line_clear(&self.layout.cover, o, p);
        let d = dist2(p.0 - o.0, p.1 - o.1).sqrt();
        if e.windup > 0 || e.recovery > 0 {
            let pattern = self.enemies[n].arena_attack().unwrap();
            let phase = self.enemies[n].cooldown.saturating_sub(1) as u8;
            let e = &mut self.enemies[n];
            let direction = e.attack_dir;
            if e.windup > 0 {
                e.windup -= 1;
                if e.windup > 0 {
                    return;
                }
                e.recovery = pattern.recovery as u16;
                if phase == 6 && los && d < 86. && self.dodge == 0 {
                    let (dx, dy) = (-a.0 * 12., -a.1 * 12.);
                    move_body(
                        &self.layout.cover,
                        &mut self.px,
                        &mut self.py,
                        dx,
                        dy,
                        PLAYER_R,
                    );
                    self.effect(o.0, o.1, 53., 24, 7);
                }
                let end = if pattern.stagger > 0 { 1 } else { pattern.rays };
                for ray in 0..end {
                    self.guardian_ray(o, direction, phase, pattern, ray);
                }
            } else {
                e.recovery -= 1;
                let t = pattern.recovery as u16 - e.recovery;
                if e.recovery == 0 {
                    e.cooldown = if e.hp > s.hp / 2 { 26 } else { 19 };
                }
                if pattern.stagger > 0 && t % u16::from(pattern.stagger) == 0 {
                    let ray = t / u16::from(pattern.stagger);
                    if ray < u16::from(pattern.rays) {
                        self.guardian_ray(o, direction, phase, pattern, ray as u8);
                    }
                }
            }
            return;
        }
        let e = &mut self.enemies[n];
        e.cooldown = e.cooldown.saturating_sub(1);
        if e.cooldown == 0 && (los || d < 115.) && d < 195. {
            let phase = if e.hp > s.hp / 2 { s.phase1 } else { s.phase2 };
            e.cooldown = u16::from(phase) + 1;
            e.windup = ATTACKS[phase as usize].windup as u16;
            e.attack_dir = if a == (0., 0.) { (0., 1.) } else { a };
            return;
        }
        let sign = if (self.tick / 70 + u32::from(e.kind)) % 2 == 0 {
            1.
        } else {
            -1.
        };
        let side = (-a.1 * sign, a.0 * sign);
        let path = steer(&self.layout.cover, o, p, r);
        let (v, sp) = match s.motion {
            0 => (if d > 183. || !los { path } else { (0., 0.) }, 0.55),
            1 => (path, 1.10),
            2 => (
                if d < 170. && los {
                    radial(a, side, 0.25)
                } else {
                    path
                },
                0.98,
            ),
            3 => (
                if d < 174. && los {
                    radial(a, side, if d > 74. { 0.54 } else { -0.33 })
                } else {
                    path
                },
                1.13,
            ),
            4 => (
                if d < 98. && los {
                    radial(a, side, -0.85)
                } else if d > 155. || !los {
                    path
                } else {
                    side
                },
                1.08,
            ),
            5 => (if d > 173. || !los { path } else { (0., sign) }, 0.92),
            _ => (if d > 173. || !los { path } else { (sign, 0.) }, 1.02),
        };
        move_body(
            &self.layout.cover,
            &mut e.x,
            &mut e.y,
            v.0 * sp,
            v.1 * sp,
            r,
        );
    }

    fn guardian_ray(&mut self, o: (f32, f32), a: (f32, f32), phase: u8, p: &Attack, i: u8) {
        let angle = match phase {
            1 | 2 | 6 => f32::from(i) * p.gap,
            3 => 0.29 + f32::from(i) * p.gap,
            _ => (f32::from(i) - (f32::from(p.rays) - 1.) / 2.) * p.gap,
        };
        self.bestiary_round(o, rotate(a, angle), p.speed, 105);
    }

    fn bestiary_fan(&mut self, o: (f32, f32), a: (f32, f32), angles: &[f32], speed: f32) {
        for &offset in angles {
            self.bestiary_round(o, rotate(a, offset), speed, 94);
        }
    }

    fn bestiary_round(&mut self, (x, y): (f32, f32), (dx, dy): (f32, f32), speed: f32, age: u16) {
        if blocked(&self.layout.cover, x, y, 0.) || (dx, dy) == (0., 0.) {
            return;
        }
        self.push_shot(Shot {
            x,
            y,
            vx: dx * speed,
            vy: dy * speed,
            hostile: true,
            bounced: false,
            ghost: false,
            age,
            bounce: 0,
            pierce: 0,
            damage: 1,
            hit_mask: 0,
            subshot: false,
            charge: false,
            frame: 0,
            motion: Motion::Normal,
            stats: None,
            origin: (x, y),
            speed,
            elapsed: 0,
            heading: (dx, dy),
            pair: None,
            wave_b_slot: None,
            tech_brake_slowed: false,
            master_e: Default::default(),
            storm: Default::default(),
            rescue_hook: false,
            donor_impression: None,
            apprentice_pair: None,
            tread: Default::default(),
            primary_trigger_owner: None,
        });
    }
}
fn radial(a: (f32, f32), side: (f32, f32), bias: f32) -> (f32, f32) {
    unit(side.0 + a.0 * bias, side.1 + a.1 * bias)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        bestiary::{FIRST_MOB, MOBS},
        bestiary_boss::{BOSSES, FIRST_KIND},
    };

    fn single(kind: u8, hp: i16, d: f32) -> Run {
        let mut r = Run::new();
        let mut layout = room(0, 0);
        layout.cover.clear();
        layout.spawn = vec![(192, 110, kind)];
        r.enter_layout(0, 0, layout);
        r.enemies[0].hp = hp;
        r.enemies[0].max_hp = hp;
        r.enemies[0].cooldown = 0;
        r.px = 192.;
        r.py = 110. + d;
        r
    }

    #[test]
    fn every_new_mob_warns_then_executes_its_brain() {
        for (i, s) in MOBS.iter().enumerate() {
            let d = match s.brain {
                0 => 20.,
                2 => 58.,
                9 => 54.,
                _ => 49.,
            };
            let mut r = single(FIRST_MOB + i as u8, s.hp, d);
            r.think_bestiary(0);
            assert_eq!(r.enemies[0].windup, s.windup, "{}", s.name);
            for _ in 1..s.windup {
                r.think_bestiary(0);
                assert!(
                    r.shots.is_empty() && r.hp == HP,
                    "{} attacked during tell",
                    s.name
                );
            }
            r.think_bestiary(0);
            assert_eq!(r.enemies[0].recovery, s.recovery);
            match s.brain {
                0 => assert!(r.hp < HP),
                2 | 9 => {
                    let before = r.enemies[0].y;
                    for _ in 0..5 {
                        r.think_bestiary(0);
                    }
                    assert!(r.enemies[0].y > before + 12.);
                }
                7 => assert!(r.effects.iter().any(|e| e.kind == 9) && r.shots.len() >= 6),
                _ => assert!(!r.shots.is_empty()),
            }
        }
    }

    fn pair(lead: u8, follower: u8, room_id: usize) -> Run {
        let mut r = Run::new();
        let mut layout = room(room_id, 0);
        layout.cover.clear();
        layout.spawn = vec![
            (134, 120, FIRST_MOB + lead),
            (247, 110, FIRST_MOB + follower),
        ];
        r.enter_layout(room_id, 0, layout);
        r.px = 192.;
        r.py = 143.;
        r.enemies[0].attack_dir = (58., 23.);
        r.enemies[0].windup = 17;
        r.enemies[1].cooldown = 12;
        r
    }

    #[test]
    fn mortar_charge_preserves_two_readable_tells_and_is_cancelable_before_commit() {
        let mut r = pair(35, 10, 24);
        r.think_bestiary(1);
        assert_eq!(r.enemies[1].windup, 30);
        assert!(r.effects.iter().any(|e| e.kind == 2));
        for _ in 0..28 {
            r.think_bestiary(1);
            assert_eq!(r.enemies[1].lunge, 0);
        }
        r.think_bestiary(1);
        assert_eq!(r.enemies[1].lunge, 0);
        r.think_bestiary(1);
        assert_eq!(r.enemies[1].lunge, 18);

        let mut r = pair(35, 10, 24);
        r.enemies[0].hp = 0;
        r.think_bestiary(1);
        assert_eq!(r.enemies[1].windup, 0);
        let mut r = pair(35, 10, 12);
        r.think_bestiary(1);
        assert_eq!(r.enemies[1].windup, 0);
    }

    #[test]
    fn crossfire_requires_distinct_open_lanes_and_staggers_fire() {
        let mut r = pair(5, 25, 36);
        r.enemies[0].attack_dir = unit(58., 23.);
        r.think_bestiary(1);
        assert_eq!(r.enemies[1].windup, 34);
        for _ in 0..17 {
            r.think_bestiary(0);
            r.think_bestiary(1);
        }
        assert!(!r.shots.is_empty());
        assert_eq!(r.enemies[1].windup, 17);

        let mut r = pair(5, 25, 36);
        r.enemies[0].x = 247.;
        r.think_bestiary(1);
        assert_eq!(r.enemies[1].windup, 0);
        let mut r = pair(5, 25, 36);
        r.layout.cover.push(crate::delve_layout::Rect {
            x: 157,
            y: 120,
            w: 12,
            h: 20,
        });
        r.think_bestiary(1);
        assert_eq!(r.enemies[1].windup, 0);
    }

    #[test]
    fn all_guardians_release_real_and_different_full_patterns() {
        for (i, b) in BOSSES.iter().enumerate() {
            let mut result = Vec::new();
            for hp in [b.hp, b.hp / 2] {
                let mut r = single(FIRST_KIND + i as u8, hp, 70.);
                let a = b.pattern(hp);
                r.think_bestiary(0);
                assert_eq!(r.enemies[0].windup, u16::from(a.windup));
                // Crossing the phase boundary mid-tell doesn't invalidate a cue.
                r.enemies[0].hp = if hp == b.hp { b.hp / 2 } else { b.hp };
                assert_eq!(r.enemies[0].arena_attack(), Some(a));
                for _ in 1..a.windup {
                    r.think_bestiary(0);
                    assert!(r.shots.is_empty());
                }
                r.think_bestiary(0);
                let initial = r.shots.len();
                assert_eq!(
                    initial,
                    if a.stagger > 0 {
                        1
                    } else {
                        usize::from(a.rays)
                    }
                );
                for _ in 0..a.recovery {
                    r.think_bestiary(0);
                }
                assert_eq!(r.shots.len(), usize::from(a.rays), "{}", b.name);
                result.push(
                    r.shots
                        .iter()
                        .map(|p| ((p.vx * 100.) as i32, (p.vy * 100.) as i32))
                        .collect::<Vec<_>>(),
                );
            }
            assert_ne!(result[0], result[1], "{}", b.name);
        }
    }

    #[test]
    fn mortar_cue_covers_locked_future_impact() {
        let b = &MOBS[35];
        let mut r = single(FIRST_MOB + 35, b.hp, 49.);
        r.think_bestiary(0);
        for _ in 0..b.windup - 1 {
            r.think_bestiary(0);
        }
        assert!(
            r.effects
                .iter()
                .any(|e| e.kind == 9 && (e.x - 192.).abs() < 1. && (e.y - 159.).abs() < 1.)
        );
        r.px = 222.; // evades the warned circle before release
        r.think_bestiary(0);
        assert_eq!(r.hp, HP);
    }
}
