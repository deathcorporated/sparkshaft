// SPDX-License-Identifier: GPL-3.0-only
//! Bounded tactical arena tools. Conditions are simulated in the normal fight
//! loop; these fictional gadgets cannot remove walls or duplicate resources.

use super::{Input, Motion, Run, STAMINA, Shot, dist2, guardian, hit_bit, line_clear, unit};

pub const BRACE: usize = 38;
pub const SIGNAL: usize = 39;
pub const GUIDE: usize = 40;
pub const INTERCEPT: usize = 41;
pub const SEAM: usize = 42;
pub const LANTERN: usize = 43;
pub const RELAY: usize = 44;
pub const JAM: usize = 45;

pub(super) fn controlled(m: Motion) -> bool {
    matches!(
        m,
        Motion::Brace
            | Motion::Signal
            | Motion::Guide
            | Motion::Intercept
            | Motion::Seam
            | Motion::Lantern
            | Motion::Relay
            | Motion::Jam
    )
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FieldKind {
    Brace,
    Signal,
    Lantern,
}
#[derive(Clone, Copy, Debug)]
pub struct Field {
    pub kind: FieldKind,
    pub at: (f32, f32),
    pub ttl: u16,
}
#[derive(Default)]
pub(super) struct Kit {
    brace: Option<Field>,
    trap: Option<Field>,
    lantern: Option<Field>,
    lantern_used: bool,
    seam: Option<(usize, u16)>,
    held: bool,
    fresh_press: bool,
    aim: Option<(f32, f32)>,
    guiding: bool,
}
impl Kit {
    fn age(slot: &mut Option<Field>) {
        if let Some(old) = slot {
            old.ttl = old.ttl.saturating_sub(1);
            if old.ttl == 0 {
                *slot = None;
            }
        }
    }
}

impl Run {
    /// Used by the renderer without allowing it to modify tactical state.
    pub fn ranged_fields(&self) -> impl Iterator<Item = Field> + use<> {
        [
            self.ranged_b.brace,
            self.ranged_b.trap,
            self.ranged_b.lantern,
        ]
        .into_iter()
        .flatten()
    }
    pub fn ranged_seam_target(&self) -> Option<usize> {
        self.ranged_b.seam.map(|(id, _)| id)
    }

    pub(super) fn wave_b_tick(&mut self, i: Input, melee: bool) {
        let kit = &mut self.ranged_b;
        kit.fresh_press = i.fire && !kit.held;
        kit.held = i.fire;
        kit.guiding = !melee && i.fire;
        let aim = unit(f32::from(i.ax), f32::from(i.ay));
        kit.aim = (aim != (0., 0.)).then_some(aim);
        Kit::age(&mut kit.trap);
        Kit::age(&mut kit.brace);
        Kit::age(&mut kit.lantern);
        kit.seam = kit.seam.and_then(|(n, t)| (t > 1).then_some((n, t - 1)));
        if let Some(field) = kit.lantern
            && self.stamina < STAMINA
            && dist2(self.px - field.at.0, self.py - field.at.1) < 15. * 15.
            && line_clear(&self.layout.cover, (self.px, self.py), field.at)
        {
            kit.lantern = None;
            self.stamina = (self.stamina + 18.).min(STAMINA);
            self.effect(field.at.0, field.at.1, 9., 14, 2);
        }
    }
    pub(super) fn wave_b_can_fire(&self, gun: usize) -> bool {
        gun != SIGNAL
            || self.ranged_b.fresh_press
                && self
                    .ranged_b
                    .trap
                    .is_none_or(|f| line_clear(&self.layout.cover, (self.px, self.py), f.at))
    }
    pub(super) fn wave_b_signal(&mut self, gun: usize) -> bool {
        if gun != SIGNAL {
            return false;
        }
        let Some(trap) = self.ranged_b.trap.take() else {
            return false;
        };
        self.area(trap.at.0, trap.at.1, 22., 3, None);
        true
    }
    pub(super) fn wave_b_guide(&self, p: &mut Shot) {
        if p.hostile || p.motion != Motion::Guide {
            return;
        }
        if !self.ranged_b.guiding || p.elapsed > 16 || self.active_gun_id() != GUIDE {
            p.motion = Motion::Normal;
            return;
        }
        if let Some(a) = self.ranged_b.aim {
            let h = p.heading;
            // The input bends at a bounded rate, never instantly flips a ray.
            let cross = h.0 * a.1 - h.1 * a.0;
            let dot = h.0 * a.0 + h.1 * a.1;
            let angle = cross.atan2(dot).clamp(-0.24, 0.24);
            p.heading = super::rotate(h, angle);
            (p.vx, p.vy) = (p.heading.0 * p.speed, p.heading.1 * p.speed);
        }
    }
    pub(super) fn wave_b_plant(&mut self, p: &Shot) -> bool {
        if p.hostile || p.elapsed != 8 {
            return false;
        }
        let at = (p.x, p.y);
        match p.motion {
            Motion::Signal => {
                self.ranged_b.trap = Some(Field {
                    kind: FieldKind::Signal,
                    at,
                    ttl: 135,
                });
                true
            }
            Motion::Lantern => {
                if !self.ranged_b.lantern_used {
                    self.ranged_b.lantern_used = true;
                    self.ranged_b.lantern = Some(Field {
                        kind: FieldKind::Lantern,
                        at,
                        ttl: 180,
                    });
                }
                true
            }
            _ => false,
        }
    }
    pub(super) fn wave_b_cover(&mut self, p: &Shot) -> bool {
        if p.motion != Motion::Brace {
            return false;
        }
        let at = (p.x, p.y);
        self.ranged_b.brace = Some(Field {
            kind: FieldKind::Brace,
            at,
            ttl: 120,
        });
        self.effect(at.0, at.1, 8., 12, 2);
        true
    }
    pub(super) fn wave_b_block(&mut self, p: &Shot) -> bool {
        let Some(f) = self.ranged_b.brace else {
            return false;
        };
        if dist2(p.x - f.at.0, p.y - f.at.1) > 12. * 12.
            || !line_clear(&self.layout.cover, f.at, (p.x, p.y))
        {
            return false;
        }
        self.ranged_b.brace = None;
        self.effect(p.x, p.y, 9., 14, 2);
        true
    }
    pub(super) fn wave_b_intercepts(&mut self, shots: &mut [Shot]) {
        for i in 0..shots.len() {
            let a = &shots[i];
            if a.hostile || a.motion != Motion::Intercept || a.age == 0 {
                continue;
            }
            let p = (a.x, a.y);
            let q = (a.x + a.vx, a.y + a.vy);
            let hit = shots.iter().position(|b| {
                if !b.hostile || b.age == 0 {
                    return false;
                }
                let rel = (p.0 - b.x, p.1 - b.y);
                let dv = (a.vx - b.vx, a.vy - b.vy);
                let t = if dist2(dv.0, dv.1) > 0.01 {
                    (-(rel.0 * dv.0 + rel.1 * dv.1) / dist2(dv.0, dv.1)).clamp(0., 1.)
                } else {
                    0.
                };
                let at = (p.0 + a.vx * t, p.1 + a.vy * t);
                let other = (b.x + b.vx * t, b.y + b.vy * t);
                dist2(at.0 - other.0, at.1 - other.1) < 4. * 4.
                    && (super::X.0..=super::X.1).contains(&at.0)
                    && (super::Y.0..=super::Y.1).contains(&at.1)
                    && line_clear(&self.layout.cover, p, q)
                    && line_clear(&self.layout.cover, (b.x, b.y), other)
                    && line_clear(&self.layout.cover, at, other)
            });
            if let Some(j) = hit {
                shots[i].age = 0;
                shots[j].age = 0;
                self.effect(p.0, p.1, 7., 11, 2);
            }
        }
    }
    pub(super) fn wave_b_hit(&mut self, p: &mut Shot, n: usize) -> bool {
        let e = &mut self.enemies[n];
        if e.hp > 0 {
            match p.motion {
                Motion::Seam if line_clear(&self.layout.cover, (self.px, self.py), (e.x, e.y)) => {
                    self.ranged_b.seam = Some((n, 100))
                }
                Motion::Jam
                    if !guardian(e.kind)
                        && e.windup > 0
                        && line_clear(&self.layout.cover, (self.px, self.py), (e.x, e.y)) =>
                {
                    e.windup = 0;
                    e.recovery = e.recovery.max(10);
                }
                _ => {}
            }
        }
        if p.motion != Motion::Relay {
            return false;
        }
        let here = (p.x, p.y);
        let next = self
            .enemies
            .iter()
            .enumerate()
            .filter(|(i, e)| {
                *i != n
                    && e.hp > 0
                    && e.marked > 0
                    && p.hit_mask & hit_bit(*i) == 0
                    && dist2(e.x - p.x, e.y - p.y) < 88. * 88.
                    && line_clear(&self.layout.cover, here, (e.x, e.y))
            })
            .min_by(|(_, a), (_, b)| {
                dist2(a.x - p.x, a.y - p.y).total_cmp(&dist2(b.x - p.x, b.y - p.y))
            });
        let Some((_, target)) = next else {
            return false;
        };
        let aim = unit(target.x - p.x, target.y - p.y);
        if aim == (0., 0.) {
            return false;
        }
        p.heading = aim;
        (p.vx, p.vy) = (aim.0 * p.speed, aim.1 * p.speed);
        p.hit_mask |= hit_bit(n);
        p.motion = Motion::Normal;
        p.subshot = true;
        p.pair = None;
        p.pierce = 0;
        p.bounce = 0;
        p.age = p.age.min(22);
        self.effect(p.x, p.y, 7., 10, 2);
        true
    }
    pub(super) fn wave_b_consume_seam(&mut self, n: usize) {
        let Some((target, _)) = self.ranged_b.seam else {
            return;
        };
        if target != n {
            return;
        }
        self.ranged_b.seam = None;
        let e = &self.enemies[n];
        if e.hp > 0 && line_clear(&self.layout.cover, (self.px, self.py), (e.x, e.y)) {
            self.damage_raw(n, 2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        delve::{Enemy, Mode, melee::MeleeId},
        delve_build::Build,
        delve_layout::Rect,
        gun_catalog::GUNS,
    };
    fn enemy(x: f32, y: f32) -> Enemy {
        Enemy {
            x,
            y,
            hp: 40,
            max_hp: 40,
            kind: 0,
            windup: 700,
            recovery: 0,
            attack_dir: (0., 0.),
            marked: 0,
            cooldown: 0,
            lunge: 0,
        }
    }
    fn duel(id: usize) -> Run {
        let mut r = Run::new();
        r.mode = Mode::Fight;
        r.px = 110.;
        r.py = 100.;
        r.auto_aim = false;
        r.layout.cover.clear();
        r.props.clear();
        r.enemies = vec![enemy(333., 170.)];
        r.gun_ids[0] = id as u16;
        r
    }
    fn f(r: &mut Run) {
        r.step(Input {
            fire: true,
            ax: 1,
            ..Input::default()
        });
    }
    fn tick(r: &mut Run, n: usize) {
        for _ in 0..n {
            r.step(Input::default());
        }
    }
    fn wall(r: &mut Run, x: i32) {
        r.layout.cover.push(Rect {
            x,
            y: 70,
            w: 9,
            h: 72,
        });
    }
    fn hostile(r: &mut Run, x: f32, y: f32, aim: (f32, f32)) {
        r.friendly(x, y, aim, r.build.stats(), false, false, 0);
        r.shots.last_mut().unwrap().hostile = true;
    }

    #[test]
    fn brace_stops_one_passing_round_on_its_side_of_cover() {
        let mut r = duel(BRACE);
        wall(&mut r, 139);
        f(&mut r);
        tick(&mut r, 10);
        let brace = r
            .ranged_fields()
            .next()
            .expect("cover contact installs brace");
        assert_eq!(brace.kind, FieldKind::Brace);
        hostile(&mut r, brace.at.0 - 2., brace.at.1 + 5., (-1., 0.));
        hostile(&mut r, brace.at.0 - 2., brace.at.1 + 6., (-1., 0.));
        tick(&mut r, 1);
        assert_eq!(r.ranged_fields().count(), 0);
        assert_eq!(r.shots.iter().filter(|p| p.hostile).count(), 1);
    }

    #[test]
    fn signal_must_be_repressed_and_the_directed_blast_respects_cover() {
        let mut r = duel(SIGNAL);
        r.enemies.push(enemy(147., 114.));
        r.enemies.push(enemy(162., 100.));
        wall(&mut r, 147);
        f(&mut r);
        for _ in 0..39 {
            f(&mut r);
        } // held fire must not remotely detonate
        assert_eq!(r.ranged_fields().next().unwrap().kind, FieldKind::Signal);
        assert_eq!((r.enemies[1].hp, r.enemies[2].hp), (40, 40));
        tick(&mut r, 1);
        f(&mut r);
        assert_eq!(r.ranged_fields().count(), 0);
        assert_eq!((r.enemies[1].hp, r.enemies[2].hp), (37, 40));
    }

    #[test]
    fn guide_bends_while_held_but_cannot_resume_after_release() {
        let mut r = duel(GUIDE);
        f(&mut r);
        for _ in 0..7 {
            r.step(Input {
                fire: true,
                ay: 1,
                ..Input::default()
            });
        }
        let angle = r.shots[0].heading;
        assert!(angle.1 > 0.9);
        tick(&mut r, 1);
        assert_eq!(r.shots[0].motion, Motion::Normal);
        for _ in 0..3 {
            r.step(Input {
                fire: true,
                ax: -1,
                ..Input::default()
            });
        }
        assert_eq!(r.shots[0].heading, angle);
    }

    #[test]
    fn intercept_does_not_consume_a_second_bullet_or_reach_through_cover() {
        let mut r = duel(INTERCEPT);
        hostile(&mut r, 133., 100., (-1., 0.));
        hostile(&mut r, 135., 101., (-1., 0.));
        f(&mut r);
        tick(&mut r, 1);
        assert!(r.shots.iter().all(|p| p.hostile));
        assert_eq!(r.shots.len(), 1);

        let mut r = duel(INTERCEPT);
        wall(&mut r, 118);
        hostile(&mut r, 134., 100., (-1., 0.));
        f(&mut r);
        tick(&mut r, 1);
        assert!(!r.effects.iter().any(|e| e.kind == 2));
    }

    #[test]
    fn seam_is_consumed_by_the_first_real_melee_hit_only() {
        let mut r = duel(SEAM);
        r.enemies[0] = enemy(132., 100.);
        r.melee_loadout = Some(MeleeId::RushDrill);
        f(&mut r);
        tick(&mut r, 5);
        assert_eq!(r.ranged_seam_target(), Some(0));
        let hp = r.enemies[0].hp;
        r.step(Input {
            melee_toggle: true,
            ..Input::default()
        });
        f(&mut r);
        tick(&mut r, 8);
        assert_eq!(r.enemies[0].hp, hp - 5);
        assert_eq!(r.ranged_seam_target(), None);
        tick(&mut r, 35);
        r.enemies[0].x = r.px + 20.;
        f(&mut r);
        tick(&mut r, 8);
        assert_eq!(r.enemies[0].hp, hp - 8);
    }

    #[test]
    fn lantern_is_one_actual_stamina_pickup_per_room() {
        let mut r = duel(LANTERN);
        r.stamina = 40.;
        r.stamina_delay = 220;
        f(&mut r);
        tick(&mut r, 8);
        let pick = r.ranged_fields().next().unwrap();
        assert_eq!(pick.kind, FieldKind::Lantern);
        assert_eq!(r.stamina, 40.);
        (r.px, r.py) = pick.at;
        tick(&mut r, 1);
        assert_eq!(r.stamina, 58.);
        assert_eq!(r.ranged_fields().count(), 0);
        tick(&mut r, 30);
        f(&mut r);
        tick(&mut r, 8);
        assert_eq!(r.ranged_fields().count(), 0);
        assert_eq!(r.stamina, 58.);
    }

    #[test]
    fn relay_uses_only_one_visible_marked_target_and_does_not_chain() {
        let mut r = duel(RELAY);
        r.enemies = vec![enemy(140., 100.), enemy(168., 121.), enemy(193., 143.)];
        // Their second and third targets are both marked; only the second can be a relay.
        r.enemies[1].marked = 100;
        r.enemies[2].marked = 100;
        f(&mut r);
        tick(&mut r, 23);
        assert_eq!(
            [r.enemies[0].hp, r.enemies[1].hp, r.enemies[2].hp],
            [39, 39, 40]
        );

        let mut r = duel(RELAY);
        r.enemies = vec![enemy(140., 100.), enemy(168., 121.)];
        r.enemies[1].marked = 100;
        wall(&mut r, 154);
        f(&mut r);
        tick(&mut r, 23);
        assert_eq!([r.enemies[0].hp, r.enemies[1].hp], [39, 40]);
    }

    #[test]
    fn jam_interrupts_only_a_real_windup_and_respects_guardians() {
        let mut r = duel(JAM);
        r.enemies[0] = enemy(137., 100.);
        f(&mut r);
        tick(&mut r, 5);
        assert!(r.enemies[0].hp < 40 && r.enemies[0].windup == 0 && r.enemies[0].recovery > 0);
        let mut r = duel(JAM);
        r.enemies[0] = enemy(137., 100.);
        r.enemies[0].kind = 4;
        f(&mut r);
        tick(&mut r, 5);
        assert!(r.enemies[0].hp < 40 && r.enemies[0].windup > 0);
    }

    #[test]
    fn all_eight_models_are_reachable_without_changing_late_clears() {
        for (id, g) in GUNS.iter().enumerate().skip(BRACE).take(8) {
            let d = [6, 18, 30, 42]
                .into_iter()
                .find(|d| *d >= g.unlock)
                .unwrap();
            let mut r = Run::from_checkpoint(d - 1, 0, Build::default(), 6).unwrap();
            assert!(r.fusion.open(d, false, false));
            r.open_atelier();
            r.atelier_sel = id;
            r.atelier_step(Input {
                confirm: true,
                ..Input::default()
            });
            assert_eq!(r.active_gun_id(), id);
            assert_eq!(r.fusion.remaining(), 2);
        }
    }
}
