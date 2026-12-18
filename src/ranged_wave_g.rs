// SPDX-License-Identifier: GPL-3.0-only
//! Tools trading a real arena opportunity for a bounded alternate action.
//! All state is local to one room: no resources, damage bonuses or duplicate
//! roots are manufactured by routing, and every branch respects cover.
use super::arena_props::{BARREL, VALVE};
use super::{Motion, Run, Shot, dist2, guardian, inside_cover, move_body, unit};
type Pos = (f32, f32);
pub const FIRST: usize = 78;
pub const LAST: usize = 85;
pub fn milestone_model(depth: usize) -> Option<u16> {
    match depth {
        22 => Some(81),
        35 => Some(83),
        _ => None,
    }
}
pub(super) fn controlled(m: Motion) -> bool {
    matches!(
        m,
        Motion::Hub
            | Motion::GuardOffer
            | Motion::PairNode
            | Motion::FuseLoan
            | Motion::BreachKey
            | Motion::Curtain
            | Motion::Lure
            | Motion::SideNotch
    )
}
#[derive(Clone, Copy, Debug)]
pub struct Marker {
    pub at: Pos,
    pub dir: Pos,
    pub ttl: u8,
}
#[derive(Default)]
pub(super) struct Kit {
    held: bool,
    hub: Option<Pos>,
    pair_seen: Option<u64>,
    breach: Option<(usize, u8)>,
    offer: Option<(usize, u8)>,
    curtain: Option<Marker>,
    lure: Option<(usize, Marker)>,
}
// One-unit cover also blocks all special relay paths: the older sampled
// visibility helper can miss slivers. This local slab test doesn't change
// gun, spell or targeting behavior outside this catalogue wave.
pub(super) fn line_clear(cover: &[super::Rect], a: Pos, b: Pos) -> bool {
    !cover.iter().any(|r| {
        let mut near: f32 = 0.;
        let mut far: f32 = 1.;
        for (p, v, l, h) in [
            (a.0, b.0 - a.0, r.x as f32, (r.x + r.w) as f32),
            (a.1, b.1 - a.1, r.y as f32, (r.y + r.h) as f32),
        ] {
            if v.abs() < 0.0001 {
                if p < l || p > h {
                    return false;
                }
            } else {
                let (u, w) = ((l - p) / v, (h - p) / v);
                near = near.max(u.min(w));
                far = far.min(u.max(w));
                if near > far {
                    return false;
                }
            }
        }
        true
    })
}
fn gap(a: Pos, b: Pos, at: Pos) -> Option<f32> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let sq = dist2(dx, dy);
    let t = if sq > 0.001 {
        (((at.0 - a.0) * dx + (at.1 - a.1) * dy) / sq).clamp(0., 1.)
    } else {
        0.
    };
    (dist2(a.0 + dx * t - at.0, a.1 + dy * t - at.1) <= 7. * 7.).then_some(t)
}
fn armor(e: &super::Enemy) -> bool {
    e.windup > 0 && crate::bestiary::mob(e.kind).is_some_and(|m| m.trick == 2)
}

impl Run {
    pub(super) fn consume_positional_curtain(&mut self) {
        self.ranged_g.curtain = None;
    }
    pub fn positional_curtain(&self) -> Option<Marker> {
        self.ranged_g.curtain
    }
    pub fn positional_lure(&self) -> Option<(usize, Marker)> {
        self.ranged_g.lure
    }
    pub(super) fn retarget_positional_lure(&mut self, to: Pos, dir: Pos) -> bool {
        let Some((n, m)) = self.ranged_g.lure.as_mut() else {
            return false;
        };
        let Some(e) = self.enemies.get(*n) else {
            return false;
        };
        if e.hp <= 0
            || e.windup > 0
            || e.lunge > 0
            || e.recovery > 0
            || !line_clear(&self.layout.cover, m.at, to)
            || !line_clear(&self.layout.cover, (e.x, e.y), to)
            || super::blocked(&self.layout.cover, to.0, to.1, e.radius())
        {
            return false;
        }
        m.at = to;
        m.dir = dir;
        true
    }
    pub fn positional_hub(&self) -> Option<Pos> {
        self.ranged_g.hub
    }
    pub fn positional_offer(&self) -> Option<usize> {
        self.ranged_g.offer.map(|m| m.0)
    }
    pub fn positional_breach(&self) -> Option<usize> {
        self.ranged_g.breach.map(|m| m.0)
    }
    pub(super) fn wave_g_tick(&mut self) {
        let k = &mut self.ranged_g;
        k.curtain = k.curtain.and_then(|mut m| {
            m.ttl -= 1;
            (m.ttl > 0).then_some(m)
        });
        k.lure = k.lure.and_then(|(n, mut m)| {
            m.ttl -= 1;
            (m.ttl > 0
                && self
                    .enemies
                    .get(n)
                    .is_some_and(|e| e.hp > 0 && e.windup == 0))
            .then_some((n, m))
        });
        k.offer = k.offer.and_then(|(n, t)| {
            (t > 1 && self.hero_guard_ready && self.enemies.get(n).is_some_and(|e| e.hp > 0))
                .then_some((n, t - 1))
        });
        k.breach = k.breach.and_then(|(n, t)| {
            (t > 1 && self.enemies.get(n).is_some_and(|e| e.hp > 0 && armor(e)))
                .then_some((n, t - 1))
        });
    }
    pub(super) fn wave_g_cancel_fire(&mut self, held: bool) {
        self.ranged_g.hub = None;
        self.ranged_g.held = held;
    }
    pub(super) fn wave_g_fire(&mut self, gun: usize, held: bool, melee: bool) -> Option<Pos> {
        let k = &mut self.ranged_g;
        let pressed = held && !k.held;
        k.held = held;
        if gun != 78 || melee {
            k.hub = None;
            return None;
        }
        if self.dodge != 0 {
            if pressed && self.shot_cd == 0 && k.hub.is_none() {
                k.hub = Some(self.aim);
            }
            return None;
        }
        k.hub.take().filter(|_| self.shot_cd == 0)
    }
    pub(super) fn wave_g_pair_origin(&mut self, gun: usize, echo: bool, aim: Pos) -> Option<Pos> {
        if gun != 80 || echo {
            return None;
        }
        let rec = self.recent_weapon_pair(54)?;
        if self.ranged_g.pair_seen == Some(rec.tick) {
            return None;
        }
        let n = usize::try_from(rec.proc.target).ok()?;
        let e = self.enemies.get(n)?;
        let at = (e.x, e.y);
        if e.hp <= 0
            || !line_clear(&self.layout.cover, (self.px, self.py), at)
            || inside_cover(&self.layout.cover, at.0, at.1, 0.)
        {
            return None;
        }
        let reach = e.radius() + 3.;
        let from = (at.0 + aim.0 * reach, at.1 + aim.1 * reach);
        if !line_clear(&self.layout.cover, at, from)
            || !line_clear(&self.layout.cover, (self.px, self.py), from)
            || !(super::X.0..=super::X.1).contains(&from.0)
            || !(super::Y.0..=super::Y.1).contains(&from.1)
        {
            return None;
        }
        self.ranged_g.pair_seen = Some(rec.tick);
        self.effect(at.0, at.1, 8., 13, 6);
        Some(from)
    }
    pub(super) fn wave_g_prop(&mut self, p: &Shot, next: Pos) -> bool {
        if p.hostile || p.motion != Motion::FuseLoan {
            return false;
        }
        let from = self
            .props
            .iter()
            .enumerate()
            .filter_map(|(n, v)| {
                (matches!(v.kind, BARREL | VALVE)
                    && !v.spent
                    && line_clear(&self.layout.cover, (p.x, p.y), (v.x, v.y)))
                .then(|| gap((p.x, p.y), next, (v.x, v.y)))
                .flatten()
                .map(|t| (n, t))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((n, _)) = from else {
            return false;
        };
        let a = self.props[n];
        if a.fuse == 0 {
            return true;
        }
        let Some((m, _)) = self
            .props
            .iter()
            .enumerate()
            .filter_map(|(m, b)| {
                let sq = dist2(a.x - b.x, a.y - b.y);
                (n != m
                    && b.kind == a.kind
                    && !b.spent
                    && b.fuse == 0
                    && sq <= 78. * 78.
                    && line_clear(&self.layout.cover, (a.x, a.y), (b.x, b.y)))
                .then_some((m, sq))
            })
            .min_by(|x, y| x.1.total_cmp(&y.1))
        else {
            return true;
        };
        self.props[n].fuse = 0;
        self.props[m].fuse = a.fuse;
        self.effect(a.x, a.y, 8., 13, 2);
        let b = self.props[m];
        self.effect(b.x, b.y, 8., 13, 4);
        true
    }
    pub(super) fn wave_g_body(&mut self, p: &Shot, n: usize) -> bool {
        if !matches!(
            p.motion,
            Motion::GuardOffer | Motion::BreachKey | Motion::Lure
        ) {
            return false;
        }
        let e = &self.enemies[n];
        let at = (e.x, e.y);
        if guardian(e.kind) || !line_clear(&self.layout.cover, (p.x, p.y), at) {
            return true;
        }
        match p.motion {
            Motion::GuardOffer if self.hero_guard_ready => {
                self.ranged_g.offer = Some((n, 49));
            }
            Motion::BreachKey if armor(e) => self.ranged_g.breach = Some((n, 65)),
            Motion::Lure
                if e.windup == 0
                    && e.recovery == 0
                    && line_clear(&self.layout.cover, p.origin, at) =>
            {
                self.ranged_g.lure = Some((
                    n,
                    Marker {
                        at: p.origin,
                        dir: p.heading,
                        ttl: 42,
                    },
                ));
            }
            _ => {}
        }
        self.effect(at.0, at.1, 5., 9, 2);
        true
    }
    pub(super) fn wave_g_guard(&mut self, p: &Shot, next: Pos) -> bool {
        if !p.hostile || !self.hero_guard_ready {
            return false;
        }
        let Some((n, _)) = self.ranged_g.offer else {
            return false;
        };
        let Some(e) = self.enemies.get(n).filter(|e| e.hp > 0) else {
            return false;
        };
        let at = (e.x, e.y);
        if gap((p.x, p.y), next, at).is_none() || !line_clear(&self.layout.cover, (p.x, p.y), at) {
            return false;
        }
        self.ranged_g.offer = None;
        self.hero_guard_ready = false;
        self.effect(at.0, at.1, 9., 14, 6);
        true
    }
    pub(super) fn wave_g_breach(&mut self, p: &Shot, n: usize) -> bool {
        if p.subshot
            || p.hostile
            || p.ghost
            || controlled(p.motion)
            || self.tick % 2 != 0
            || !self.ranged_g.breach.is_some_and(|(i, _)| i == n)
            || !armor(&self.enemies[n])
            || !line_clear(&self.layout.cover, p.origin, (p.x, p.y))
        {
            return false;
        }
        self.ranged_g.breach = None;
        true
    }
    pub(super) fn wave_g_plant(&mut self, p: &Shot) -> bool {
        if p.hostile || p.motion != Motion::Curtain || p.elapsed != 9 {
            return false;
        }
        self.ranged_g.curtain = Some(Marker {
            at: (p.x, p.y),
            dir: p.heading,
            ttl: 60,
        });
        true
    }
    pub(super) fn wave_g_curtain(&mut self, p: &Shot, next: Pos) -> bool {
        // The screen is one-way, not team-selective. Approaching its front
        // eats one shot, including the player's own if fired from that side.
        let Some(c) = self.ranged_g.curtain else {
            return false;
        };
        if p.motion == Motion::Curtain {
            return false;
        }
        let side = |(x, y): Pos| (x - c.at.0) * c.dir.0 + (y - c.at.1) * c.dir.1;
        let before = side((p.x, p.y));
        let after = side(next);
        if !(before >= 0. && after < 0.) {
            return false;
        }
        let t = before / (before - after);
        let contact = (p.x + (next.0 - p.x) * t, p.y + (next.1 - p.y) * t);
        if dist2(contact.0 - c.at.0, contact.1 - c.at.1) > 11. * 11.
            || !line_clear(&self.layout.cover, (p.x, p.y), contact)
            || !line_clear(&self.layout.cover, c.at, contact)
        {
            return false;
        }
        self.ranged_g.curtain = None;
        self.effect(contact.0, contact.1, 7., 11, 2);
        true
    }
    pub(super) fn wave_g_notch(&mut self, p: &mut Shot, cx: bool, cy: bool, corner: bool) -> bool {
        if p.motion != Motion::SideNotch || corner || cx == cy {
            return false;
        }
        let lane = if cx {
            self.py - p.origin.1
        } else {
            self.px - p.origin.0
        };
        if lane.abs() < 12. {
            return false;
        }
        let d = if cx {
            (0., lane.signum())
        } else {
            (lane.signum(), 0.)
        };
        if inside_cover(
            &self.layout.cover,
            p.x + d.0 * p.speed,
            p.y + d.1 * p.speed,
            0.,
        ) || !line_clear(&self.layout.cover, (self.px, self.py), (p.x, p.y))
        {
            return false;
        }
        (p.vx, p.vy) = (d.0 * p.speed, d.1 * p.speed);
        p.heading = d;
        p.motion = Motion::Normal;
        p.bounce = 0;
        p.pair = None;
        p.subshot = true;
        p.age = p.age.min(20);
        self.effect(p.x, p.y, 6., 11, 2);
        true
    }
    pub(super) fn wave_g_lure_step(&mut self, n: usize) -> bool {
        let Some((i, m)) = self.ranged_g.lure else {
            return false;
        };
        if n != i {
            return false;
        }
        let e = &mut self.enemies[n];
        let delta = (m.at.0 - e.x, m.at.1 - e.y);
        if e.hp <= 0
            || e.windup != 0
            || e.recovery != 0
            || e.lunge != 0
            || dist2(delta.0, delta.1) <= 9. * 9.
            || !line_clear(&self.layout.cover, (e.x, e.y), m.at)
        {
            self.ranged_g.lure = None;
            return false;
        }
        e.cooldown = e.cooldown.saturating_sub(1);
        e.marked = e.marked.saturating_sub(1);
        let (dx, dy) = unit(delta.0, delta.1);
        let r = e.radius();
        move_body(
            &self.layout.cover,
            &mut e.x,
            &mut e.y,
            dx * 1.15,
            dy * 1.15,
            r,
        );
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::delve::{Enemy, Input, Mode, Prop, Rect, weapon_profiles::WeaponUnit};
    fn enemy(x: f32, y: f32) -> Enemy {
        Enemy {
            x,
            y,
            kind: 0,
            hp: 80,
            max_hp: 80,
            windup: 400,
            recovery: 0,
            attack_dir: (0., 0.),
            marked: 0,
            cooldown: 0,
            lunge: 0,
        }
    }
    fn duel(id: u16) -> Run {
        let mut r = Run::new();
        r.mode = Mode::Fight;
        r.px = 170.;
        r.py = 100.;
        r.auto_aim = false;
        r.layout.cover.clear();
        r.props.clear();
        r.enemies = vec![enemy(328., 166.)];
        r.gun_ids[0] = id;
        r
    }
    fn fire(r: &mut Run) {
        r.step(Input {
            fire: true,
            ax: 1,
            ..Default::default()
        });
    }
    fn run(r: &mut Run, n: usize) {
        for _ in 0..n {
            r.step(Input::default());
        }
    }
    fn swap(r: &mut Run) {
        r.step(Input {
            weapon_shift: 1,
            ..Default::default()
        });
    }
    fn bullet(r: &mut Run, x: f32, y: f32, dir: Pos, hostile: bool) {
        r.friendly(x, y, dir, r.build.stats(), false, false, 0);
        r.shots.last_mut().unwrap().hostile = hostile;
    }
    fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect { x, y, w, h }
    }
    #[test]
    fn hub_remembers_only_a_fresh_press_during_a_real_dodge() {
        let mut r = duel(78);
        r.step(Input {
            dx: 1,
            ax: 1,
            fire: true,
            dodge: true,
            ..Default::default()
        });
        assert!(r.dodge > 0 && r.attack_count == 0 && r.positional_hub().is_some());
        r.step(Input {
            ax: -1,
            ..Default::default()
        });
        run(&mut r, 24);
        assert_eq!(r.attack_count, 1);
        assert!(r.shots.iter().any(|p| p.motion == Motion::Hub && p.vx > 0.));
        assert!(r.positional_hub().is_none());
        let mut r = duel(78);
        r.step(Input {
            dx: 1,
            ax: 1,
            fire: true,
            dodge: true,
            ..Default::default()
        });
        r.cancel_counterplay_charge(false);
        run(&mut r, 24);
        assert_eq!(r.attack_count, 0);
    }
    #[test]
    fn guard_is_spent_only_by_one_actual_enemy_projectile_at_marked_body() {
        let mut r = duel(79);
        r.enemies[0] = enemy(205., 100.);
        r.hero_guard_ready = true;
        fire(&mut r);
        run(&mut r, 7);
        assert_eq!(r.positional_offer(), Some(0));
        assert!(r.hero_guard_ready, "mark does not spend the only guard");
        bullet(&mut r, 206., 128., (0., -1.), false);
        run(&mut r, 5);
        assert!(r.hero_guard_ready, "friendly round doesn't spend it");
        bullet(&mut r, 206., 110., (0., -1.), true);
        run(&mut r, 2);
        assert!(r.positional_offer().is_none());
        assert!(!r.hero_guard_ready);
        assert!(!r.shots.iter().any(|p| p.hostile));
        bullet(&mut r, 206., 110., (0., -1.), true);
        run(&mut r, 2);
        assert!(r.shots.iter().any(|p| p.hostile));
    }
    #[test]
    fn pair_node_uses_real_receipt_once_and_never_through_cover() {
        let mut r = duel(80);
        r.enemies[0] = enemy(195., 100.);
        r.gun_ids[1] = 1;
        r.set_pair_unlocked(true);
        r.select_weapon_pair([WeaponUnit::Ranged(1), WeaponUnit::Ranged(80)])
            .unwrap();
        swap(&mut r);
        fire(&mut r);
        run(&mut r, 7);
        assert!(r.weapon_pair_pending().is_some());
        swap(&mut r);
        run(&mut r, 19);
        fire(&mut r);
        run(&mut r, 7);
        let receipt = r.weapon_pair_receipt().unwrap();
        run(&mut r, 30);
        r.layout.cover.push(rect(178, 85, 3, 30));
        fire(&mut r);
        assert_eq!(r.ranged_g.pair_seen, None);
        r.layout.cover.clear();
        r.shot_cd = 0;
        fire(&mut r);
        let ray = r
            .shots
            .iter()
            .find(|p| p.origin.0 > 195. && p.motion == Motion::PairNode)
            .unwrap();
        assert!(ray.pair.is_none());
        assert_eq!(r.ranged_g.pair_seen, Some(receipt.tick));
        r.shot_cd = 0;
        fire(&mut r);
        assert!(
            r.shots
                .iter()
                .any(|p| p.motion == Motion::PairNode && p.origin.0 == r.px)
        );
    }
    #[test]
    fn fuse_loan_relocates_exact_countdown_without_starting_an_extra_fixture() {
        let setup = || {
            let mut r = duel(81);
            r.props = vec![
                Prop {
                    x: 189.,
                    y: 100.,
                    kind: BARREL,
                    fuse: 22,
                    spent: false,
                },
                Prop {
                    x: 221.,
                    y: 100.,
                    kind: BARREL,
                    fuse: 0,
                    spent: false,
                },
                Prop {
                    x: 205.,
                    y: 126.,
                    kind: VALVE,
                    fuse: 0,
                    spent: false,
                },
            ];
            r
        };
        let mut r = setup();
        fire(&mut r);
        run(&mut r, 4);
        assert_eq!(
            r.props.iter().map(|p| p.fuse).collect::<Vec<_>>(),
            [0, 17, 0]
        );
        let mut r = setup();
        r.layout.cover.push(rect(206, 89, 3, 23));
        fire(&mut r);
        run(&mut r, 4);
        assert_eq!(
            r.props.iter().map(|p| p.fuse).collect::<Vec<_>>(),
            [17, 0, 0]
        );
    }
    #[test]
    fn breach_key_is_not_damage_and_is_spent_only_when_armor_would_block() {
        let mut r = duel(82);
        r.enemies[0] = enemy(202., 100.);
        r.enemies[0].kind = crate::bestiary::FIRST_MOB + 2;
        r.gun_ids[1] = 1;
        fire(&mut r);
        run(&mut r, 7);
        assert_eq!(r.positional_breach(), Some(0));
        assert_eq!(r.enemies[0].hp, 80);
        swap(&mut r);
        r.shot_cd = 0;
        let mut next_tick = r.tick + 1;
        if next_tick % 2 != 0 {
            run(&mut r, 1);
            next_tick += 1;
        }
        assert_eq!(next_tick % 2, 0);
        let (x, y) = (r.enemies[0].x, r.enemies[0].y);
        bullet(&mut r, x - 10., y, (1., 0.), false);
        run(&mut r, 1);
        assert_eq!(r.positional_breach(), None);
        assert_eq!(r.enemies[0].hp, 79, "no damage bonus");
    }
    #[test]
    fn curtain_has_one_front_hit_for_either_team_and_passes_from_back() {
        let mut r = duel(83);
        fire(&mut r);
        run(&mut r, 9);
        let m = r.positional_curtain().unwrap();
        bullet(&mut r, m.at.0 - 3., m.at.1, (1., 0.), true);
        run(&mut r, 1);
        assert!(r.positional_curtain().is_some() && r.shots.iter().any(|p| p.hostile));
        bullet(&mut r, m.at.0 + 3., m.at.1, (-1., 0.), false);
        run(&mut r, 1);
        assert!(r.positional_curtain().is_none());
        assert!(!r.shots.iter().any(|p| !p.hostile));
    }
    #[test]
    fn lure_never_steals_a_live_windup_and_draws_to_old_muzzle_not_current_hero() {
        let mut r = duel(84);
        r.enemies[0] = enemy(203., 100.);
        fire(&mut r);
        run(&mut r, 7);
        assert!(r.positional_lure().is_none());
        let mut r = duel(84);
        r.enemies[0] = enemy(205., 100.);
        r.enemies[0].windup = 0;
        r.enemies[0].cooldown = 100;
        fire(&mut r);
        run(&mut r, 7);
        assert_eq!(r.positional_lure().unwrap().1.at, (170., 100.));
        r.px = 264.;
        let x = r.enemies[0].x;
        run(&mut r, 5);
        assert!(r.enemies[0].x < x - 4.);
        assert_eq!(r.enemies[0].hp, 80);
    }
    #[test]
    fn notch_needs_a_real_wall_and_lateral_player_displacement() {
        let make = || {
            let mut r = duel(85);
            r.layout.cover.push(rect(216, 80, 5, 55));
            r
        };
        let mut r = make();
        fire(&mut r);
        run(&mut r, 12);
        assert!(r.shots.is_empty());
        let mut r = make();
        fire(&mut r);
        r.py += 18.;
        run(&mut r, 12);
        assert!(
            r.shots
                .iter()
                .any(|p| p.motion == Motion::Normal && p.vx == 0. && p.vy > 0.)
        );
    }
}
