// SPDX-License-Identifier: GPL-3.0-only
//! Counterpressure tools. All inputs use actual motion, timed warnings, or
//! confirmed contact; no damage/stamina bonuses are added to existing models.
use super::{Motion, PLAYER_R, Run, Shot, Stats, blocked, guardian, move_body, unit};
use super::{arena_difficulty::RUBBLE, ranged_wave_g::line_clear};
type Pos = (f32, f32);
pub const FIRST: usize = 102;
pub const LAST: usize = 109;
const PARRY: usize = 106;
const PIVOT: usize = 108;
pub fn milestone_model(depth: usize) -> Option<u16> {
    match depth {
        13 => Some(102),
        41 => Some(108),
        _ => None,
    }
}
pub(super) fn controlled(m: Motion) -> bool {
    matches!(
        m,
        Motion::SplayGap
            | Motion::WarningShift
            | Motion::LureUpdate
            | Motion::DashPad
            | Motion::ParryLoad
            | Motion::RewindBolt
            | Motion::TurnCock
            | Motion::ConvertBolt
    )
}
#[derive(Clone, Copy, Debug)]
pub struct Pad {
    pub at: Pos,
    pub normal: Pos,
    pub ttl: u8,
}
#[derive(Default)]
pub(super) struct Kit {
    pad: Option<Pad>,
    parry: Option<(Pos, u8)>,
    shifted: Option<Pos>,
    manual: Pos,
}
fn plus(a: Pos, b: Pos) -> Pos {
    (a.0 + b.0, a.1 + b.1)
}
fn diff(a: Pos, b: Pos) -> Pos {
    (a.0 - b.0, a.1 - b.1)
}
fn mult(a: Pos, n: f32) -> Pos {
    (a.0 * n, a.1 * n)
}
fn dot(a: Pos, b: Pos) -> f32 {
    a.0 * b.0 + a.1 * b.1
}
fn inside((x, y): Pos) -> bool {
    (super::X.0..=super::X.1).contains(&x) && (super::Y.0..=super::Y.1).contains(&y)
}
fn cross(a: Pos, b: Pos, at: Pos, r: f32) -> Option<f32> {
    let d = diff(b, a);
    let sq = dot(d, d);
    let t = if sq > 0.001 {
        (dot(diff(at, a), d) / sq).clamp(0., 1.)
    } else {
        0.
    };
    let v = diff(plus(a, mult(d, t)), at);
    (dot(v, v) <= r * r).then_some(t)
}

impl Run {
    pub fn pressure_pad(&self) -> Option<Pad> {
        self.ranged_j.pad
    }
    pub fn pressure_parry(&self) -> Option<u8> {
        self.ranged_j.parry.map(|r| r.1)
    }
    pub fn pressure_warning(&self) -> Option<Pos> {
        self.ranged_j.shifted
    }
    pub fn pressure_pivot(&self) -> Option<(Pos, Pos, u16)> {
        self.shots
            .iter()
            .find(|p| p.motion == Motion::TurnCock && !p.hostile && p.age > 0)
            .map(|p| ((p.x, p.y), p.heading, p.elapsed))
    }
    pub(super) fn wave_j_tick(&mut self, manual: Pos) {
        let k = &mut self.ranged_j;
        k.manual = manual;
        k.pad = k.pad.and_then(|mut p| {
            p.ttl -= 1;
            (p.ttl > 0).then_some(p)
        });
        k.parry = k.parry.and_then(|(d, t)| (t > 1).then_some((d, t - 1)));
        k.shifted = k.shifted.filter(|&p| {
            self.hazards
                .iter()
                .any(|h| h.kind == RUBBLE && h.warn > 0 && (h.x, h.y) == p)
        });
    }
    pub(super) fn wave_j_bank(&mut self, dir: Pos) -> bool {
        if self.active_gun_id() != PARRY || self.ranged_j.parry.is_some() {
            return false;
        }
        self.ranged_j.parry = Some((dir, 76));
        true
    }
    pub(super) fn wave_j_cancel_pending(&mut self) {
        self.shots.retain(|s| s.motion != Motion::TurnCock);
    }
    pub(super) fn wave_j_can_fire(&self, gun: usize) -> bool {
        match gun {
            PARRY => self.ranged_j.parry.is_some(),
            PIVOT => self.pressure_pivot().is_none(),
            _ => true,
        }
    }
    pub(super) fn wave_j_parry_aim(&mut self, gun: usize) -> Option<Pos> {
        if gun != PARRY {
            return None;
        }
        self.ranged_j.parry.take().map(|(d, _)| d)
    }
    pub(super) fn wave_j_cover_pad(&mut self, p: &Shot, cx: bool, cy: bool, corner: bool) -> bool {
        if p.motion != Motion::DashPad {
            return false;
        }
        if !corner && cx != cy {
            let n = if cx {
                (-p.heading.0.signum(), 0.)
            } else {
                (0., -p.heading.1.signum())
            };
            self.ranged_j.pad = Some(Pad {
                at: (p.x, p.y),
                normal: n,
                ttl: 100,
            });
        }
        true
    }
    pub(super) fn wave_j_slide(&mut self, before: Pos, step: Pos) {
        let Some(p) = self.ranged_j.pad else {
            return;
        };
        let here = (self.px, self.py);
        let d = diff(here, p.at);
        let actual = diff(here, before);
        // This is a paid dodge that really collided, not an automatic dash.
        if self.dodge == 0
            || dot(d, d) > 19. * 19.
            || dot(step, p.normal) > -1.8
            || dot(actual, p.normal) <= dot(step, p.normal) + 1.2
            || !blocked(
                &self.layout.cover,
                before.0 + step.0,
                before.1 + step.1,
                PLAYER_R,
            )
            || !line_clear(&self.layout.cover, here, p.at)
        {
            return;
        }
        let t = (-p.normal.1, p.normal.0);
        let manual = dot(t, self.ranged_j.manual);
        if manual.abs() < 0.5 {
            return;
        }
        let to = mult(t, manual.signum() * 6.);
        move_body(
            &self.layout.cover,
            &mut self.px,
            &mut self.py,
            to.0,
            to.1,
            PLAYER_R,
        );
        if here != (self.px, self.py) {
            self.ranged_j.pad = None;
            self.effect(here.0, here.1, 8., 14, 6);
        }
    }
    pub(super) fn wave_j_pivot(&mut self, p: &mut Shot) -> bool {
        if p.motion != Motion::TurnCock {
            return true;
        }
        if self.active_gun_id() != PIVOT || self.active_melee_tool().is_some() {
            return false;
        }
        if p.elapsed < 13 {
            (p.vx, p.vy) = (0., 0.);
            return true;
        }
        let d = self.ranged_j.manual;
        if d == (0., 0.)
            || dot(d, p.heading) > 0.1
            || !line_clear(
                &self.layout.cover,
                (p.x, p.y),
                plus((p.x, p.y), mult(d, p.speed)),
            )
        {
            return false;
        }
        p.heading = d;
        (p.vx, p.vy) = mult(d, p.speed);
        p.motion = Motion::Normal;
        p.age = p.age.min(36);
        self.effect(p.x, p.y, 8., 12, 2);
        true
    }
    pub(super) fn wave_j_warning(&mut self, p: &Shot, next: Pos) -> bool {
        if p.hostile || p.motion != Motion::WarningShift {
            return false;
        }
        let from = (p.x, p.y);
        let Some((n, _)) = self
            .hazards
            .iter()
            .enumerate()
            .filter_map(|(n, h)| {
                let at = (h.x, h.y);
                (h.kind == RUBBLE && h.warn > 0 && line_clear(&self.layout.cover, from, at))
                    .then(|| cross(from, next, at, 9.))
                    .flatten()
                    .map(|t| (n, t))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
        else {
            return false;
        };
        let h = self.hazards[n];
        let at = (h.x, h.y);
        if self.ranged_j.shifted == Some(at) {
            return true;
        }
        let shift = mult((-p.heading.1, p.heading.0), 15.);
        let to = plus(at, shift);
        if inside(to)
            && !blocked(&self.layout.cover, to.0, to.1, 6.)
            && line_clear(&self.layout.cover, at, to)
        {
            (self.hazards[n].x, self.hazards[n].y) = to;
            self.ranged_j.shifted = Some(to);
            self.effect(to.0, to.1, 8., 13, 3);
        }
        true
    }
    pub(super) fn wave_j_lure(&mut self, p: &Shot, next: Pos) -> bool {
        if p.hostile || p.motion != Motion::LureUpdate {
            return false;
        }
        let Some((_, m)) = self.positional_lure() else {
            return false;
        };
        let from = (p.x, p.y);
        if cross(from, next, m.at, 8.).is_none() || !line_clear(&self.layout.cover, from, m.at) {
            return false;
        }
        let to = plus(m.at, mult(p.heading, 20.));
        if inside(to) && self.retarget_positional_lure(to, p.heading) {
            self.effect(to.0, to.1, 7., 13, 2);
        }
        true
    }
    pub(super) fn wave_j_gap(&mut self, p: &Shot, next: Pos) -> bool {
        if p.hostile || p.motion != Motion::SplayGap {
            return false;
        }
        let from = (p.x, p.y);
        for (a, u) in self.enemies.iter().enumerate() {
            if u.hp <= 0 || guardian(u.kind) || u.lunge > 0 {
                continue;
            }
            for (b, v) in self.enemies.iter().enumerate().skip(a + 1) {
                if v.hp <= 0 || guardian(v.kind) || v.lunge > 0 {
                    continue;
                }
                let (left, right) = ((u.x, u.y), (v.x, v.y));
                let span = diff(left, right);
                let width = dot(span, span);
                if !(18. * 18. ..=41. * 41.).contains(&width) {
                    continue;
                }
                let m = mult(plus(left, right), 0.5);
                if cross(from, next, m, 4.).is_none()
                    || !line_clear(&self.layout.cover, from, m)
                    || !line_clear(&self.layout.cover, m, left)
                    || !line_clear(&self.layout.cover, m, right)
                {
                    continue;
                }
                let away = unit(span.0, span.1);
                let mut x = left;
                let mut y = right;
                move_body(
                    &self.layout.cover,
                    &mut x.0,
                    &mut x.1,
                    away.0 * 8.,
                    away.1 * 8.,
                    u.radius(),
                );
                move_body(
                    &self.layout.cover,
                    &mut y.0,
                    &mut y.1,
                    -away.0 * 8.,
                    -away.1 * 8.,
                    v.radius(),
                );
                if x == left || y == right {
                    continue;
                }
                (self.enemies[a].x, self.enemies[a].y) = x;
                (self.enemies[b].x, self.enemies[b].y) = y;
                self.effect(m.0, m.1, 11., 15, 2);
                return true;
            }
        }
        false
    }
    pub(super) fn wave_j_intercept(&mut self, shots: &mut [Shot]) {
        for i in 0..shots.len() {
            let a = &shots[i];
            if a.hostile
                || a.age == 0
                || !matches!(a.motion, Motion::RewindBolt | Motion::ConvertBolt)
            {
                continue;
            }
            let rewind = a.motion == Motion::RewindBolt;
            if !rewind && self.stamina < 16. {
                continue;
            }
            let Some((n, at, back)) = shots.iter().enumerate().find_map(|(n, b)| {
                if !b.hostile || b.age == 0 || b.motion != Motion::Normal {
                    return None;
                }
                let p = (a.x, a.y);
                let q = (b.x, b.y);
                let d = (b.vx, b.vy);
                let v = diff((a.vx, a.vy), d);
                let rel = diff(p, q);
                let sq = dot(v, v);
                let t = if sq > 0.00001 {
                    (-dot(rel, v) / sq).clamp(0., 1.)
                } else {
                    0.
                };
                let (x, y) = (plus(p, mult((a.vx, a.vy), t)), plus(q, mult(d, t)));
                let gap = diff(x, y);
                if dot(gap, gap) > 4. * 4.
                    || !inside(x)
                    || !inside(y)
                    || !line_clear(&self.layout.cover, p, x)
                    || !line_clear(&self.layout.cover, q, y)
                    || !line_clear(&self.layout.cover, x, y)
                {
                    return None;
                }
                let back = plus(q, mult(d, -4.));
                let along = diff(q, b.origin);
                let skew = along.0 * d.1 - along.1 * d.0;
                if rewind
                    && (dot(d, d) <= 0.001
                        || b.bounced
                        || b.ghost
                        || skew.abs() > 1.
                        || dot(along, d) < dot(d, d) * 4.
                        || !inside(back)
                        || !line_clear(&self.layout.cover, back, q))
                {
                    return None;
                }
                Some((n, x, back))
            }) else {
                continue;
            };
            let p = &mut shots[n];
            if rewind {
                (p.x, p.y) = back;
                p.motion = Motion::Rewound;
            } else {
                self.stamina -= 16.;
                self.stamina_delay = self.stamina_delay.max(22);
                p.hostile = false;
                p.motion = Motion::Converted;
                p.stats = Some(Stats::default());
                p.subshot = true;
                p.pair = None;
                p.charge = false;
                p.ghost = false;
                p.bounce = 0;
                p.pierce = 0;
                p.age = p.age.min(25);
            }
            shots[i].age = 0;
            self.effect(at.0, at.1, 10., 13, 6);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::delve::{Enemy, Hazard, Input, Mode, Rect, melee::MeleeId};
    fn foe(x: f32, y: f32) -> Enemy {
        Enemy {
            x,
            y,
            kind: 0,
            hp: 80,
            max_hp: 80,
            windup: 500,
            recovery: 0,
            cooldown: 0,
            lunge: 0,
            marked: 0,
            attack_dir: (0., 0.),
        }
    }
    fn duel(id: u16) -> Run {
        let mut r = Run::new();
        r.mode = Mode::Fight;
        r.gun_ids[0] = id;
        r.layout.cover.clear();
        r.props.clear();
        r.enemies = vec![foe(329., 165.)];
        r.auto_aim = false;
        (r.px, r.py) = (170., 100.);
        r
    }
    fn fire(r: &mut Run) {
        r.step(Input {
            ax: 1,
            fire: true,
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
    fn exchange(r: &mut Run) {
        r.step(Input {
            weapon_shift: 1,
            ..Default::default()
        });
    }
    fn melee(r: &mut Run) {
        r.step(Input {
            melee_toggle: true,
            ..Default::default()
        });
    }
    fn bullet(r: &mut Run, x: f32, y: f32, d: Pos, hostile: bool) {
        r.friendly(x, y, d, r.build.stats(), false, false, 0);
        r.shots.last_mut().unwrap().hostile = hostile;
    }
    #[test]
    fn gap_push_requires_two_visible_bodies_and_makes_no_damage() {
        let mut r = duel(102);
        r.enemies = vec![foe(206., 89.), foe(206., 111.)];
        fire(&mut r);
        ticks(&mut r, 9);
        assert_eq!((r.enemies[0].y, r.enemies[1].y), (81., 119.));
        assert!(r.shots.is_empty());
        assert!(r.enemies.iter().all(|e| e.hp == 80));
        let mut r = duel(102);
        r.enemies = vec![foe(206., 89.), foe(206., 111.)];
        r.layout.cover.push(rect(201, 94, 10, 3));
        fire(&mut r);
        ticks(&mut r, 9);
        assert_eq!((r.enemies[0].y, r.enemies[1].y), (89., 111.));
    }
    #[test]
    fn warning_shifts_only_unspent_rubble_and_preserves_activation_countdown() {
        let init = |warn| {
            let mut r = duel(103);
            r.difficulty = 4;
            r.hazards.push(Hazard {
                kind: RUBBLE,
                x: 205.,
                y: 100.,
                warn,
                active: 140,
                radius: 16.,
            });
            r
        };
        let mut r = init(48);
        fire(&mut r);
        ticks(&mut r, 9);
        assert_eq!(r.pressure_warning(), Some((205., 115.)));
        assert_eq!((r.hazards[0].warn, r.hazards[0].active), (38, 140));
        let mut r = init(0);
        fire(&mut r);
        ticks(&mut r, 9);
        assert_eq!(r.pressure_warning(), None);
        assert_eq!((r.hazards[0].x, r.hazards[0].y), (205., 100.));
    }
    #[test]
    fn lure_waypoint_reaims_a_real_living_lure_without_refreshing_it() {
        let mut r = duel(84);
        r.gun_ids[1] = 104;
        r.enemies[0] = foe(253., 100.);
        r.enemies[0].windup = 0;
        r.enemies[0].cooldown = 120;
        fire(&mut r);
        ticks(&mut r, 18);
        let a = r.positional_lure().unwrap().1;
        r.px = 142.;
        exchange(&mut r);
        r.shot_cd = 0;
        fire(&mut r);
        ticks(&mut r, 6);
        let b = r.positional_lure().unwrap().1;
        assert_eq!(b.at, (a.at.0 + 20., a.at.1));
        assert!(b.ttl < a.ttl);
        assert_eq!(r.enemies[0].hp, 80);
    }
    #[test]
    fn wall_pad_needs_real_dodge_collision_and_requested_tangential_direction() {
        let mut r = duel(105);
        r.layout.cover.push(rect(235, 74, 6, 70));
        fire(&mut r);
        ticks(&mut r, 15);
        assert!(r.pressure_pad().is_some());
        r.px = 211.;
        r.step(Input {
            dx: 1,
            ay: 1,
            dodge: true,
            ..Default::default()
        });
        for _ in 0..8 {
            r.step(Input {
                ay: 1,
                ..Default::default()
            });
        }
        assert_eq!(r.py, 106.);
        assert!(r.pressure_pad().is_none());
        let mut r = duel(105);
        r.layout.cover.push(rect(235, 74, 6, 70));
        fire(&mut r);
        ticks(&mut r, 15);
        r.px = 211.;
        r.step(Input {
            dx: 1,
            ax: 1,
            dodge: true,
            ..Default::default()
        });
        ticks(&mut r, 8);
        assert_eq!(r.py, 100.);
        assert!(r.pressure_pad().is_some());
    }
    #[test]
    fn real_damper_parry_can_be_spent_once_by_equipped_ranged_tool() {
        let mut r = duel(106);
        fire(&mut r);
        assert_eq!(r.attack_count, 0);
        ticks(&mut r, 1);
        r.melee_loadout = Some(MeleeId::Damper);
        melee(&mut r);
        fire(&mut r);
        ticks(&mut r, 3);
        bullet(&mut r, 191., 100., (-1., 0.), true);
        ticks(&mut r, 1);
        assert!(r.pressure_parry().is_some());
        assert!(r.shots.iter().all(|p| !p.hostile));
        melee(&mut r);
        r.step(Input {
            ax: -1,
            fire: true,
            ..Default::default()
        });
        assert_eq!(r.attack_count, 2);
        assert!(r.pressure_parry().is_none());
        assert!(
            r.shots
                .iter()
                .any(|p| p.motion == Motion::ParryLoad && p.vx > 0.)
        );
        r.shot_cd = 0;
        fire(&mut r);
        assert_eq!(r.attack_count, 2);
    }
    #[test]
    fn rewind_uses_only_prior_real_straight_travel_and_keeps_hostility() {
        let mut r = duel(107);
        bullet(&mut r, 245., 100., (-1., 0.), true);
        ticks(&mut r, 4);
        fire(&mut r);
        let mut before = None;
        for _ in 0..8 {
            let hostile = r.shots.iter().find(|p| p.hostile).unwrap();
            if hostile.motion == Motion::Rewound {
                assert!(hostile.vx < 0. && hostile.x > before.unwrap() + 10.);
                return;
            }
            before = Some(hostile.x);
            ticks(&mut r, 1);
        }
        panic!("straight actually-travelled trajectory was not rewound");
    }
    #[test]
    fn pivot_releases_only_by_changed_manual_aim_at_fixed_window() {
        let mut r = duel(108);
        fire(&mut r);
        for _ in 0..14 {
            r.step(Input {
                ay: -1,
                ..Default::default()
            });
        }
        assert!(
            r.shots
                .iter()
                .any(|p| p.motion == Motion::Normal && p.vy < 0.)
        );
        let mut r = duel(108);
        fire(&mut r);
        ticks(&mut r, 14);
        assert!(
            r.shots.is_empty(),
            "unchanged manual aim cannot release the cocked ray"
        );
        let mut r = duel(108);
        fire(&mut r);
        r.cancel_counterplay_charge(false);
        for _ in 0..14 {
            r.step(Input {
                ay: -1,
                ..Default::default()
            });
        }
        assert!(
            r.shots.is_empty(),
            "modal cancellation can't release it later"
        );
    }
    #[test]
    fn conversion_preserves_incoming_direction_but_spends_real_stamina_and_team() {
        let mut r = duel(109);
        r.stamina = 49.;
        r.stamina_delay = 90;
        fire(&mut r);
        bullet(&mut r, 221., 100., (-1., 0.), true);
        ticks(&mut r, 6);
        assert_eq!(r.stamina, 33.);
        assert_eq!(r.shots.len(), 1);
        let p = &r.shots[0];
        assert!(p.motion == Motion::Converted && !p.hostile && p.vx < 0. && p.pair.is_none());
        let mut r = duel(109);
        r.stamina = 15.;
        r.stamina_delay = 90;
        fire(&mut r);
        bullet(&mut r, 221., 100., (-1., 0.), true);
        ticks(&mut r, 6);
        assert_eq!(r.stamina, 15.);
        assert!(r.shots.iter().any(|p| p.hostile));
    }
}
