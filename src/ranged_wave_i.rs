// SPDX-License-Identifier: GPL-3.0-only
//! Deliberate aim and timing instruments. The arena still performs every
//! collision, time step and hit; these tools relocate one actual opportunity.
use super::{Input, Motion, PLAYER_R, Run, Shot, blocked, dist2, move_body, unit};
use super::{arena_props::BARREL, ranged_wave_g::line_clear};
type Pos = (f32, f32);
pub const FIRST: usize = 94;
pub const LAST: usize = 101;
pub fn milestone_model(depth: usize) -> Option<u16> {
    match depth {
        18 => Some(94),
        40 => Some(100),
        _ => None,
    }
}
pub(super) fn controlled(m: Motion) -> bool {
    matches!(
        m,
        Motion::TetherAnchor
            | Motion::Listen
            | Motion::LifeRelay
            | Motion::EarlyDraw
            | Motion::SpellDebt
            | Motion::LeadLine
            | Motion::DriftFire
            | Motion::BarrelCone
    )
}
#[derive(Clone, Copy, Debug)]
pub struct Cue {
    pub at: Pos,
    pub dir: Pos,
    pub ttl: u8,
}
#[derive(Default)]
pub(super) struct Kit {
    held: bool,
    anchor: Option<Cue>,
    listened: Option<Cue>,
    barrel: Option<Cue>,
    flare: Option<Cue>,
    histories: Vec<(Pos, Pos)>,
    drift: Pos,
}
fn aged(c: Option<Cue>) -> Option<Cue> {
    c.and_then(|mut c| {
        c.ttl -= 1;
        (c.ttl > 0).then_some(c)
    })
}
fn dot(a: Pos, b: Pos) -> f32 {
    a.0 * b.0 + a.1 * b.1
}
fn delta(a: Pos, b: Pos) -> Pos {
    (a.0 - b.0, a.1 - b.1)
}
fn distance(a: Pos, b: Pos) -> f32 {
    dist2(a.0 - b.0, a.1 - b.1)
}
fn cross(a: &Shot, b: &Shot) -> Option<(Pos, Pos)> {
    let rel = (a.x - b.x, a.y - b.y);
    let dv = (a.vx - b.vx, a.vy - b.vy);
    let q = dot(dv, dv);
    let t = if q > 0.0001 {
        (-dot(rel, dv) / q).clamp(0., 1.)
    } else {
        0.
    };
    let x = (a.x + t * a.vx, a.y + t * a.vy);
    let y = (b.x + t * b.vx, b.y + t * b.vy);
    (distance(x, y) <= 4. * 4.).then_some((x, y))
}
fn segment(a: Pos, b: Pos, p: Pos) -> Option<f32> {
    let v = delta(b, a);
    let q = dot(v, v);
    let t = if q > 0.0001 {
        (dot(delta(p, a), v) / q).clamp(0., 1.)
    } else {
        0.
    };
    (distance((a.0 + t * v.0, a.1 + t * v.1), p) <= 7. * 7.).then_some(t)
}
pub(super) fn cone_contains(cover: &[super::Rect], cone: Option<Cue>, at: Pos) -> bool {
    cone.is_none_or(|c| {
        let v = delta(at, c.at);
        (dot(v, c.dir) >= v.0.hypot(v.1) * 0.62) && line_clear(cover, c.at, at)
    })
}
impl Run {
    pub fn dial_anchor(&self) -> Option<Cue> {
        self.ranged_i.anchor
    }
    pub fn dial_source(&self) -> Option<Cue> {
        self.ranged_i.listened
    }
    pub fn dial_cone(&self) -> Option<(Cue, bool)> {
        self.ranged_i
            .flare
            .map(|c| (c, true))
            .or(self.ranged_i.barrel.map(|c| (c, false)))
    }
    pub(super) fn wave_i_tick(&mut self) {
        let k = &mut self.ranged_i;
        k.anchor = aged(k.anchor);
        k.listened = aged(k.listened);
        k.barrel = aged(k.barrel);
        k.flare = aged(k.flare);
        k.drift = (0., 0.);
        if self.active_gun_id() != 99 {
            self.ranged_i.histories.clear();
        }
    }
    pub(super) fn wave_i_cancel_fire(&mut self, held: bool) {
        self.ranged_i.held = held;
    }
    pub(super) fn wave_i_anchor_press(&mut self, gun: usize, i: Input, melee: bool) -> bool {
        let pressed = i.fire && !self.ranged_i.held;
        self.ranged_i.held = i.fire;
        if gun != 94 || !i.fire || melee {
            return false;
        }
        let Some(a) = self.ranged_i.anchor else {
            return false;
        };
        if !pressed {
            return true;
        }
        let from = (self.px, self.py);
        let range = distance(a.at, from).sqrt();
        if self.dodge > 0
            || self.stamina < 20.
            || !(18. ..=95.).contains(&range)
            || !line_clear(&self.layout.cover, from, a.at)
        {
            return true;
        }
        let (dx, dy) = delta(a.at, from);
        let (dx, dy) = unit(dx, dy);
        let want = (range - 14.).min(21.);
        if !(1..=7).all(|s| {
            let f = want * (s as f32 / 7.);
            !blocked(
                &self.layout.cover,
                from.0 + dx * f,
                from.1 + dy * f,
                PLAYER_R,
            )
        }) {
            return true;
        }
        move_body(
            &self.layout.cover,
            &mut self.px,
            &mut self.py,
            dx * want,
            dy * want,
            PLAYER_R,
        );
        if (self.px, self.py) != from {
            self.stamina = (self.stamina - 20.).max(0.);
            self.stamina_delay = self.stamina_delay.max(24);
            self.ranged_i.anchor = None;
            self.effect(from.0, from.1, 9., 13, 6);
        }
        true
    }
    pub(super) fn wave_i_anchor_cover(&mut self, p: &Shot) -> bool {
        if p.motion != Motion::TetherAnchor {
            return false;
        }
        self.ranged_i.anchor = Some(Cue {
            at: (p.x, p.y),
            dir: p.heading,
            ttl: 82,
        });
        true
    }
    pub(super) fn wave_i_draw(&mut self, from: usize) {
        if self.active_gun_id() != 97 {
            return;
        }
        let hero = (self.px, self.py);
        if let Some(ray) = self
            .queued_rays
            .iter_mut()
            .filter(|p| {
                p.frame == from
                    && !p.echo
                    && p.subshot
                    && p.frames >= 3
                    && line_clear(&self.layout.cover, hero, p.origin)
            })
            .min_by_key(|p| p.frames)
        {
            ray.frames = 1;
            let at = ray.origin;
            self.effect(at.0, at.1, 9., 13, 6);
        }
    }
    pub(super) fn wave_i_spell_trade(&mut self, slot: usize, aimed: bool) {
        if self.active_gun_id() != 98 || !aimed || self.spell_cooldown[slot] <= 70 {
            return;
        }
        let here = (self.px, self.py);
        let Some(n) = self.shots.iter().position(|p| {
            !p.hostile
                && p.motion == Motion::SpellDebt
                && p.age > 0
                && distance((p.x, p.y), here) < 90. * 90.
                && line_clear(&self.layout.cover, here, (p.x, p.y))
        }) else {
            return;
        };
        let p = self.shots.remove(n);
        self.spell_cooldown[slot] -= 34;
        self.effect(p.x, p.y, 10., 13, 6);
    }
    pub(super) fn wave_i_movement(&mut self, before: Pos) {
        if self.active_gun_id() == 100 && self.dodge == 0 {
            self.ranged_i.drift = delta((self.px, self.py), before);
        }
    }
    pub(super) fn wave_i_think_before(&mut self) {
        if self.active_gun_id() == 99 {
            self.ranged_i.histories.clear();
            self.ranged_i
                .histories
                .extend(self.enemies.iter().map(|e| ((e.x, e.y), (0., 0.))));
        }
    }
    pub(super) fn wave_i_think_after(&mut self) {
        for ((before, vel), e) in self.ranged_i.histories.iter_mut().zip(&self.enemies) {
            *vel = delta((e.x, e.y), *before);
        }
    }
    pub(super) fn wave_i_aim(&self, gun: usize, echo: bool, aim: Pos) -> Pos {
        if echo {
            return aim;
        }
        if gun == 100 {
            // Only lateral movement changes the heading, independent of
            // forwards input and only after real terrain resolution.
            let d = self.ranged_i.drift;
            let side = (-aim.1, aim.0);
            let w = (dot(d, side) * 0.22).clamp(-0.48, 0.48);
            return unit(aim.0 + side.0 * w, aim.1 + side.1 * w);
        }
        if gun != 99 {
            return aim;
        }
        let from = (self.px, self.py);
        self.enemies
            .iter()
            .enumerate()
            .filter_map(|(i, e)| {
                let (_, v) = *self.ranged_i.histories.get(i)?;
                if e.hp <= 0 || dot(v, v) < 0.15 {
                    return None;
                }
                let at = (e.x, e.y);
                let d = delta(at, from);
                let d2 = dot(d, d);
                if d2 > 125. * 125.
                    || dot(unit(d.0, d.1), aim) < 0.975
                    || !line_clear(&self.layout.cover, from, at)
                {
                    return None;
                }
                let t = (d2.sqrt() / 5.).clamp(0., 18.);
                let to = (at.0 + v.0 * t, at.1 + v.1 * t);
                (line_clear(&self.layout.cover, from, to)
                    && (super::X.0..=super::X.1).contains(&to.0)
                    && (super::Y.0..=super::Y.1).contains(&to.1))
                .then_some((d2, to))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map_or(aim, |(_, to)| unit(to.0 - from.0, to.1 - from.1))
    }
    pub(super) fn wave_i_intercepts(&mut self, shots: &mut [Shot]) {
        for i in 0..shots.len() {
            let a = &shots[i];
            if a.hostile || a.age == 0 || !matches!(a.motion, Motion::Listen | Motion::LifeRelay) {
                continue;
            }
            let listening = a.motion == Motion::Listen;
            let Some((j, contact)) = shots.iter().enumerate().find_map(|(j, b)| {
                if j == i
                    || b.age == 0
                    || (listening != b.hostile)
                    || (!listening && (b.motion != Motion::Normal || b.age >= 78 || b.ghost))
                {
                    return None;
                }
                let (x, y) = cross(a, b)?;
                let clear = |p, q| line_clear(&self.layout.cover, p, q);
                let inside = |(x, y): Pos| {
                    (super::X.0..=super::X.1).contains(&x) && (super::Y.0..=super::Y.1).contains(&y)
                };
                (inside(x)
                    && inside(y)
                    && clear((a.x, a.y), x)
                    && clear((b.x, b.y), y)
                    && clear(x, y))
                .then_some((j, x))
            }) else {
                continue;
            };
            if listening {
                self.ranged_i.listened = Some(Cue {
                    at: shots[j].origin,
                    dir: shots[j].heading,
                    ttl: 52,
                });
            } else {
                let donor = shots[i].age.min(16);
                shots[j].age = (shots[j].age + donor).min(78);
            }
            shots[i].age = 0;
            self.effect(contact.0, contact.1, 7., 12, 6);
        }
    }
    pub(super) fn wave_i_prop(&mut self, p: &Shot, next: Pos) -> bool {
        if p.hostile || p.motion != Motion::BarrelCone {
            return false;
        }
        let from = (p.x, p.y);
        let Some((a, _)) = self
            .props
            .iter()
            .filter_map(|q| {
                (q.kind == BARREL && !q.spent && line_clear(&self.layout.cover, from, (q.x, q.y)))
                    .then(|| segment(from, next, (q.x, q.y)))
                    .flatten()
                    .map(|t| (*q, t))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
        else {
            return false;
        };
        if a.fuse > 0 {
            self.ranged_i.barrel = Some(Cue {
                at: (a.x, a.y),
                dir: p.heading,
                ttl: 44,
            });
        }
        true
    }
    pub(super) fn wave_i_cone_release(&mut self, at: Pos) -> Option<Cue> {
        self.ranged_i.barrel.filter(|c| c.at == at)?;
        let c = self.ranged_i.barrel.take()?;
        self.ranged_i.flare = Some(Cue { ttl: 20, ..c });
        Some(c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::delve::{Enemy, Mode, Prop, Rect, SPELL_COOLDOWNS};
    fn foe(x: f32, y: f32) -> Enemy {
        Enemy {
            x,
            y,
            kind: 0,
            hp: 80,
            max_hp: 80,
            windup: 400,
            recovery: 0,
            lunge: 0,
            marked: 0,
            cooldown: 0,
            attack_dir: (0., 0.),
        }
    }
    fn duel(id: u16) -> Run {
        let mut r = Run::new();
        r.mode = Mode::Fight;
        r.gun_ids[0] = id;
        r.layout.cover.clear();
        r.props.clear();
        r.enemies = vec![foe(330., 165.)];
        r.auto_aim = false;
        (r.px, r.py) = (170., 100.);
        r
    }
    fn fire(r: &mut Run) {
        r.step(Input {
            fire: true,
            ax: 1,
            ..Default::default()
        });
    }
    fn ticks(r: &mut Run, n: usize) {
        for _ in 0..n {
            r.step(Input::default());
        }
    }
    fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect { x, y, w, h }
    }
    fn bullet(r: &mut Run, x: f32, y: f32, dir: Pos, hostile: bool) {
        r.friendly(x, y, dir, r.build.stats(), false, false, 0);
        r.shots.last_mut().unwrap().hostile = hostile;
    }
    #[test]
    fn anchor_needs_fresh_press_and_real_open_footing_to_spend_stamina() {
        let mut r = duel(94);
        r.layout.cover.push(rect(223, 80, 8, 45));
        for _ in 0..13 {
            fire(&mut r);
        }
        assert!(r.dial_anchor().is_some());
        assert_eq!(r.px, 170.);
        let stamina = r.stamina;
        ticks(&mut r, 1);
        fire(&mut r);
        assert!(r.px > 188. && r.px < 198.);
        assert_eq!(r.attack_count, 1);
        assert_eq!(r.stamina, stamina - 20.);
        assert_eq!(r.dodge, 0);
        assert_eq!(r.invuln, 0);
        assert!(r.dial_anchor().is_none());
        let mut r = duel(94);
        r.layout.cover.push(rect(223, 80, 8, 45));
        fire(&mut r);
        ticks(&mut r, 12);
        r.layout.cover.push(rect(184, 92, 1, 18));
        let stamina = r.stamina;
        fire(&mut r);
        assert_eq!(r.px, 170.);
        assert_eq!(r.stamina, stamina);
        assert!(r.dial_anchor().is_some());
    }
    #[test]
    fn listener_preserves_incoming_round_and_records_its_actual_source() {
        let mut r = duel(95);
        fire(&mut r);
        bullet(&mut r, 215., 100., (-1., 0.), true);
        ticks(&mut r, 5);
        let source = r.dial_source().unwrap();
        assert_eq!(source.at, (215., 100.));
        assert_eq!(source.dir, (-1., 0.));
        assert!(r.shots.iter().any(|p| p.hostile && p.vx < 0.));
        assert!(!r.shots.iter().any(|p| p.motion == Motion::Listen));
        let mut r = duel(95);
        r.layout.cover.push(rect(193, 90, 3, 30));
        fire(&mut r);
        bullet(&mut r, 215., 100., (-1., 0.), true);
        ticks(&mut r, 5);
        assert!(r.dial_source().is_none());
    }
    #[test]
    fn relay_spends_the_donor_and_never_turns_or_duplicates_the_receiver() {
        let mut r = duel(96);
        fire(&mut r);
        bullet(&mut r, 216., 100., (-1., 0.), false);
        r.shots.last_mut().unwrap().age = 28;
        ticks(&mut r, 6);
        assert_eq!(r.shots.len(), 1);
        let p = &r.shots[0];
        assert!(p.age > 28 && p.vx < 0. && p.motion == Motion::Normal);
        assert_eq!(p.origin, (216., 100.));
    }
    #[test]
    fn drawing_early_accelerates_one_legacy_scheduled_ray_in_actual_game() {
        let mut r = duel(4); // String produces a delayed secondary at tick 8.
        r.gun_ids[1] = 97;
        fire(&mut r);
        assert_eq!(r.queued_rays.len(), 1);
        assert_eq!(r.shots.len(), 1);
        r.step(Input {
            weapon_shift: 1,
            ..Default::default()
        });
        assert_eq!(r.active_gun_id(), 97);
        assert_eq!(r.attack_count, 1);
        assert_eq!(r.shots.len(), 2);
        assert!(r.queued_rays.is_empty());
        ticks(&mut r, 10);
        assert_eq!(r.shots.len(), 2);
    }
    #[test]
    fn spell_trade_removes_visible_spark_only_after_real_aimed_cast() {
        let mut baseline = duel(98);
        baseline.spells_unlocked = 1 << 1;
        baseline.step(Input {
            ax: 1,
            spell: Some(1),
            ..Default::default()
        });
        assert_eq!(baseline.spell_cooldown[1], SPELL_COOLDOWNS[1]);
        let mut r = duel(98);
        fire(&mut r);
        r.step(Input {
            ax: 1,
            spell: Some(1),
            ..Default::default()
        });
        assert_eq!(r.spell_cooldown[1], 0, "locked cast can't eat spark");
        assert!(r.shots.iter().any(|p| p.motion == Motion::SpellDebt));
        r.spells_unlocked = 1 << 1;
        r.step(Input {
            ax: 1,
            spell: Some(1),
            ..Default::default()
        });
        assert_eq!(r.spell_cooldown[1], baseline.spell_cooldown[1] - 34);
        assert!(r.shots.iter().all(|p| p.motion != Motion::SpellDebt));
    }
    #[test]
    fn lead_calculates_once_from_real_target_motion_without_homing() {
        let mut r = duel(99);
        r.enemies[0] = foe(229., 100.);
        r.enemies[0].kind = 2;
        r.enemies[0].attack_dir = (0., 1.);
        r.enemies[0].windup = 0;
        r.enemies[0].lunge = 4;
        ticks(&mut r, 1);
        fire(&mut r);
        let dir = r
            .shots
            .iter()
            .find(|p| p.motion == Motion::LeadLine)
            .unwrap()
            .heading;
        assert!(dir.1 > 0.25);
        r.enemies[0].y -= 90.;
        ticks(&mut r, 3);
        assert_eq!(r.shots[0].heading, dir);
        let mut r = duel(99);
        r.enemies[0] = foe(229., 100.);
        ticks(&mut r, 1);
        fire(&mut r);
        assert_eq!(r.shots[0].heading, (1., 0.));
    }
    #[test]
    fn drift_uses_actual_displacement_not_input_that_a_wall_prevented() {
        let mut r = duel(100);
        r.step(Input {
            ax: 1,
            dy: 1,
            fire: true,
            ..Default::default()
        });
        assert!(r.py > 100.);
        assert!(r.shots[0].vy > 0.7);
        let mut r = duel(100);
        r.layout.cover.push(rect(155, 107, 38, 6));
        r.step(Input {
            ax: 1,
            dy: 1,
            fire: true,
            ..Default::default()
        });
        assert_eq!(r.py, 100.);
        assert_eq!(r.shots[0].vy, 0.);
    }
    #[test]
    fn cone_narrows_real_barrel_damage_and_cannot_originate_a_new_fuse() {
        let mut r = duel(101);
        r.props = vec![Prop {
            x: 201.,
            y: 100.,
            kind: BARREL,
            spent: false,
            fuse: 18,
        }];
        r.enemies = vec![foe(224., 100.), foe(191., 114.)];
        let start = r.hp;
        fire(&mut r);
        ticks(&mut r, 17);
        assert!(r.props[0].spent);
        assert_eq!(r.enemies[0].hp, 74);
        assert_eq!(r.enemies[1].hp, 80);
        assert_eq!(r.hp, start);
        assert!(r.dial_cone().is_some_and(|(_, seen)| seen));
        let mut cold = duel(101);
        cold.props = vec![Prop {
            x: 201.,
            y: 100.,
            kind: BARREL,
            spent: false,
            fuse: 0,
        }];
        fire(&mut cold);
        ticks(&mut cold, 7);
        assert_eq!(cold.props[0].fuse, 0);
        assert!(cold.dial_cone().is_none());
    }
}
