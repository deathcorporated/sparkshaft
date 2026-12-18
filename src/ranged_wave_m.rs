// SPDX-License-Identifier: GPL-3.0-only
//! Contact shape, corner geometry and real defensive events. No global
//! difficulty, base damage, arena cover or health settings are changed.
use super::{Enemy, Motion, Run, Shot, Stats, dist2, unit};
use super::{
    arena_difficulty::{RUBBLE, STEAM},
    ranged_wave_g::line_clear,
};
type Pos = (f32, f32);
pub const FIRST: usize = 126;
pub const LAST: usize = 133;
pub fn milestone_model(depth: usize) -> Option<u16> {
    match depth {
        23 => Some(129),
        47 => Some(133),
        _ => None,
    }
}
pub(super) fn controlled(m: Motion) -> bool {
    matches!(
        m,
        Motion::BroadPlate
            | Motion::GrowingKernel
            | Motion::CornerKey
            | Motion::WarningVeer
            | Motion::DecoyLamp
            | Motion::GuardMemory
            | Motion::CartJunction
            | Motion::ReversalRelay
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
    decoy: Option<Cue>,
    relay: Option<Cue>,
    guard: Option<(Pos, u8)>,
}
fn plus(a: Pos, b: Pos) -> Pos {
    (a.0 + b.0, a.1 + b.1)
}
fn delta(a: Pos, b: Pos) -> Pos {
    (a.0 - b.0, a.1 - b.1)
}
fn mult(a: Pos, t: f32) -> Pos {
    (a.0 * t, a.1 * t)
}
fn dot(a: Pos, b: Pos) -> f32 {
    a.0 * b.0 + a.1 * b.1
}
fn inside((x, y): Pos, r: f32) -> bool {
    ((super::X.0 + r)..=(super::X.1 - r)).contains(&x)
        && ((super::Y.0 + r)..=(super::Y.1 - r)).contains(&y)
}
fn near(a: Pos, b: Pos, r: f32) -> bool {
    let d = delta(a, b);
    dot(d, d) <= r * r
}
fn segment(a: Pos, b: Pos, p: Pos, r: f32) -> bool {
    let v = delta(b, a);
    let q = dot(v, v);
    let t = if q > 0.001 {
        (dot(delta(p, a), v) / q).clamp(0., 1.)
    } else {
        0.
    };
    near(plus(a, mult(v, t)), p, r)
}
fn half_plate(p: &Shot) -> f32 {
    if ((p.elapsed / 4) & 1) == 0 { 8. } else { 2. }
}
pub(super) fn mass_radius(p: &Shot) -> f32 {
    if p.motion == Motion::GrowingKernel {
        (1. + f32::from(p.elapsed) * 0.24).min(7.4)
    } else {
        0.
    }
}
pub(super) fn contact_shape(cover: &[super::Rect], p: &Shot, e: &Enemy) -> Option<bool> {
    let aim = p.heading;
    let at = (e.x, e.y);
    let pos = (p.x, p.y);
    let d = delta(at, pos);
    let contact = match p.motion {
        Motion::BroadPlate => {
            let u = (dot(d, aim).abs() - 2.6).max(0.);
            let v = (dot(d, (-aim.1, aim.0)).abs() - half_plate(p)).max(0.);
            dist2(u, v) <= e.radius().powi(2)
        }
        Motion::GrowingKernel => near(at, pos, mass_radius(p) + e.radius()),
        _ => return None,
    };
    Some(contact && line_clear(cover, pos, at))
}
pub(super) fn plate_edge(cover: &[super::Rect], p: &Shot, next: Pos) -> bool {
    if p.motion != Motion::BroadPlate {
        return false;
    }
    let n = mult((-p.heading.1, p.heading.0), half_plate(p));
    [plus(next, n), delta(next, n)]
        .into_iter()
        .any(|a| !inside(a, 0.) || !line_clear(cover, next, a))
}
fn aged(c: Option<Cue>) -> Option<Cue> {
    c.and_then(|mut c| {
        c.ttl -= 1;
        (c.ttl > 0).then_some(c)
    })
}
impl Run {
    pub fn load_decoy(&self) -> Option<Cue> {
        self.ranged_m.decoy
    }
    pub fn load_relay(&self) -> Option<Cue> {
        self.ranged_m.relay
    }
    pub fn load_guard_memory(&self) -> Option<(Pos, u8)> {
        self.ranged_m.guard
    }
    pub fn load_footprints(&self) -> impl Iterator<Item = (Pos, Pos, f32, bool)> + '_ {
        self.shots.iter().filter_map(|p| match p.motion {
            Motion::BroadPlate if !p.hostile => Some(((p.x, p.y), p.heading, half_plate(p), false)),
            Motion::GrowingKernel if !p.hostile => {
                Some(((p.x, p.y), p.heading, mass_radius(p), true))
            }
            _ => None,
        })
    }
    pub(super) fn wave_m_tick(&mut self) {
        let k = &mut self.ranged_m;
        k.decoy = aged(k.decoy);
        k.relay = aged(k.relay);
        k.guard = k.guard.and_then(|(d, t)| (t > 1).then_some((d, t - 1)));
    }
    pub(super) fn wave_m_place(&mut self, p: &Shot) -> bool {
        if p.hostile {
            return false;
        }
        let at = (p.x, p.y);
        if p.motion == Motion::DecoyLamp && p.elapsed == 9 {
            self.ranged_m.decoy = Some(Cue {
                at,
                dir: p.heading,
                ttl: 84,
            });
            return true;
        }
        if p.motion == Motion::ReversalRelay && p.elapsed == 9 && self.ranged_m.relay.is_none() {
            self.ranged_m.relay = Some(Cue {
                at,
                dir: p.heading,
                ttl: 115,
            });
            return true;
        }
        false
    }
    pub(super) fn wave_m_burn_decoy(&mut self) {
        if let Some(c) = self.ranged_m.decoy.take() {
            self.effect(c.at.0, c.at.1, 10., 12, 6);
        }
    }
    pub(super) fn wave_m_guard_block(&mut self, old_dir: Pos) {
        if self.active_gun_id() == 131 && old_dir != (0., 0.) {
            self.ranged_m.guard = Some((mult(old_dir, -1.), 66));
        }
    }
    pub(super) fn wave_m_guard_aim(&mut self, gun: usize) -> Option<Pos> {
        if gun != 131 {
            return None;
        }
        self.ranged_m.guard.take().map(|m| m.0)
    }
    pub(super) fn wave_m_corner(&mut self, p: &mut Shot, cx: bool, cy: bool, corner: bool) -> bool {
        if corner || cx == cy {
            return false;
        }
        use Motion::*;
        match p.motion {
            CornerKey => {
                p.motion = if cx { CornerTaggedX } else { CornerTaggedY };
                false
            }
            CornerTaggedX if cy => {
                self.wave_m_corner_spokes(p, true);
                true
            }
            CornerTaggedY if cx => {
                self.wave_m_corner_spokes(p, false);
                true
            }
            _ => false,
        }
    }
    fn wave_m_corner_spokes(&mut self, p: &Shot, horizontal: bool) {
        let at = (p.x, p.y);
        let inward = if horizontal {
            (0., -p.vy.signum())
        } else {
            (-p.vx.signum(), 0.)
        };
        let lateral = (-inward.1, inward.0);
        for side in [-1., 1.] {
            let d = plus(mult(lateral, side), mult(inward, 0.3));
            let d = unit(d.0, d.1);
            let to = plus(at, mult(d, 6.));
            if inside(to, 0.) && line_clear(&self.layout.cover, at, to) {
                let n = self.shots.len();
                self.friendly(at.0, at.1, d, Stats::default(), true, false, 0);
                if let Some(q) = self.shots.get_mut(n) {
                    q.age = q.age.min(23);
                }
            }
        }
        self.effect(at.0, at.1, 9., 13, 6);
    }
    pub(super) fn wave_m_dry(&mut self, p: &mut Shot) {
        if p.hostile || p.motion != Motion::WarningVeer {
            return;
        }
        let before = (p.x, p.y);
        let next = plus(before, (p.vx, p.vy));
        let Some(h) = self.hazards.iter().find(|h| {
            h.warn > 0
                && matches!(h.kind, RUBBLE | STEAM)
                && !near((h.x, h.y), before, h.radius)
                && near((h.x, h.y), next, h.radius)
                && line_clear(&self.layout.cover, before, (h.x, h.y))
        }) else {
            return;
        };
        let center = (h.x, h.y);
        let left = super::rotate(p.heading, -1.13);
        let right = super::rotate(p.heading, 1.13);
        let result = [left, right]
            .into_iter()
            .filter_map(|d| {
                let path = plus(before, mult(d, p.speed));
                let v = delta(path, center);
                (!near(path, center, h.radius)
                    && inside(path, 0.)
                    && line_clear(&self.layout.cover, before, path))
                .then_some((dot(v, v), d))
            })
            .max_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, d)) = result {
            p.heading = d;
            (p.vx, p.vy) = mult(d, p.speed);
            p.motion = Motion::Normal;
            p.age = p.age.min(38);
            self.effect(before.0, before.1, 7., 12, 6);
        }
    }
    pub(super) fn wave_m_cart(&mut self, p: &Shot, next: Pos) -> bool {
        if p.hostile || p.motion != Motion::CartJunction {
            return false;
        }
        let Some(c) = self.kinetic_cart() else {
            return false;
        };
        let from = (p.x, p.y);
        if !segment(from, next, c.at, 9.) || !line_clear(&self.layout.cover, from, c.at) {
            return false;
        }
        let cross = (-c.dir.1, c.dir.0);
        let n = dot(cross, p.heading);
        if n.abs() >= 0.52 && self.retarget_kinetic_cart(mult(cross, n.signum())) {
            self.effect(c.at.0, c.at.1, 8., 13, 6);
        }
        true
    }
    pub(super) fn wave_m_relay(&mut self, p: &Shot, next: Pos) -> bool {
        if p.hostile || p.motion != Motion::ReversalRelay {
            return false;
        }
        let Some(c) = self.ranged_m.relay else {
            return false;
        };
        let from = (p.x, p.y);
        if dot(p.heading, c.dir) > -0.78
            || !segment(from, next, c.at, 7.)
            || !line_clear(&self.layout.cover, from, c.at)
        {
            return false;
        }
        self.ranged_m.relay = None;
        for a in [-0.48, 0., 0.48] {
            let d = super::rotate(p.heading, a);
            if line_clear(&self.layout.cover, c.at, plus(c.at, mult(d, 5.))) {
                let n = self.shots.len();
                self.friendly(c.at.0, c.at.1, d, Stats::default(), true, false, 0);
                if let Some(q) = self.shots.get_mut(n) {
                    q.age = q.age.min(30);
                }
            }
        }
        self.effect(c.at.0, c.at.1, 11., 14, 6);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::delve::{Hazard, Input, Mode, Rect};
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
        r.enemies = vec![foe(331., 165.)];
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
    fn wall(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect { x, y, w, h }
    }
    #[test]
    fn broadside_reaches_offset_body_that_a_tiny_round_cannot() {
        let mut r = duel(126);
        r.enemies[0] = foe(184., 111.);
        fire(&mut r);
        ticks(&mut r, 6);
        assert_eq!(r.enemies[0].hp, 79);
        let mut r = duel(0);
        r.enemies[0] = foe(184., 111.);
        fire(&mut r);
        ticks(&mut r, 6);
        assert_eq!(r.enemies[0].hp, 80);
        let mut r = duel(126);
        r.enemies[0] = foe(184., 111.);
        r.layout.cover.push(wall(176, 105, 19, 4));
        fire(&mut r);
        ticks(&mut r, 6);
        assert_eq!(r.enemies[0].hp, 80);
    }
    #[test]
    fn grown_kernel_physically_catches_offset_enemy_but_cannot_squeeze_the_gap() {
        let mut r = duel(127);
        r.enemies[0] = foe(267., 112.);
        fire(&mut r);
        ticks(&mut r, 22);
        assert_eq!(r.enemies[0].hp, 79);
        let mut r = duel(127);
        r.enemies[0] = foe(267., 112.);
        r.layout.cover = vec![wall(231, 92, 72, 4), wall(231, 104, 72, 4)];
        fire(&mut r);
        ticks(&mut r, 22);
        assert!(r.shots.is_empty());
        assert_eq!(r.enemies[0].hp, 80);
    }
    #[test]
    fn corner_key_requires_two_real_solid_faces_with_different_axes() {
        let base = || {
            let mut r = duel(128);
            (r.px, r.py) = (185., 126.);
            r.layout.cover.push(wall(222, 67, 5, 82));
            r
        };
        let mut r = base();
        r.layout.cover.push(wall(182, 68, 33, 5));
        r.step(Input {
            ax: 1,
            ay: -1,
            fire: true,
            ..Default::default()
        });
        let first = (0..24)
            .find_map(|_| {
                ticks(&mut r, 1);
                let spokes = r
                    .shots
                    .iter()
                    .filter(|p| p.subshot)
                    .map(|p| p.vx)
                    .collect::<Vec<_>>();
                (!spokes.is_empty()).then_some(spokes)
            })
            .expect("orthogonal cover hits emit momentarily open spokes");
        assert_eq!(first.len(), 2);
        assert!(first[0] * first[1] < 0.);
        let mut r = base();
        r.step(Input {
            ax: 1,
            ay: -1,
            fire: true,
            ..Default::default()
        });
        ticks(&mut r, 19);
        assert!(r.shots.iter().all(|p| !p.subshot));
    }
    #[test]
    fn dry_veer_bends_at_real_warning_without_removing_or_postponing_it() {
        let mk = |warn| {
            let mut r = duel(129);
            r.difficulty = 4;
            r.hazards.push(Hazard {
                kind: RUBBLE,
                x: 207.,
                y: 100.,
                active: 90,
                warn,
                radius: 18.,
            });
            r
        };
        let mut r = mk(50);
        fire(&mut r);
        ticks(&mut r, 9);
        assert!(
            r.shots
                .iter()
                .any(|p| p.motion == Motion::Normal && p.vy.abs() > 3.)
        );
        assert_eq!((r.hazards[0].warn, r.hazards[0].active), (40, 90));
        let mut r = mk(0);
        fire(&mut r);
        ticks(&mut r, 9);
        assert!(
            r.shots
                .iter()
                .any(|p| p.motion == Motion::WarningVeer && p.vy == 0.)
        );
    }
    #[test]
    fn decoy_changes_one_real_ordinary_shooters_future_windup_only() {
        let mut r = duel(130);
        r.enemies[0] = foe(250., 111.);
        r.enemies[0].kind = 1;
        r.enemies[0].windup = 0;
        r.enemies[0].cooldown = 16;
        fire(&mut r);
        ticks(&mut r, 11);
        assert!(r.load_decoy().is_some() && r.enemies[0].windup == 0);
        ticks(&mut r, 4);
        let e = &r.enemies[0];
        assert!(e.windup > 0 && e.attack_dir.1 < -0.23 && e.hp == 80);
        assert!(r.load_decoy().is_none());
    }
    #[test]
    fn guard_memory_captures_true_prevention_then_aims_only_one_followup() {
        let mut r = duel(131);
        r.hero_guard_ready = true;
        r.friendly(178., 100., (-1., 0.), r.build.stats(), false, false, 0);
        r.shots.last_mut().unwrap().hostile = true;
        let hp = r.hp;
        ticks(&mut r, 1);
        assert_eq!(r.hp, hp);
        assert!(!r.hero_guard_ready);
        assert_eq!(r.load_guard_memory().unwrap().0, (1., 0.));
        r.step(Input {
            ax: -1,
            fire: true,
            ..Default::default()
        });
        assert!(r.load_guard_memory().is_none());
        assert!(
            r.shots
                .iter()
                .any(|p| p.motion == Motion::GuardMemory && p.vx > 0.)
        );
        r.shot_cd = 0;
        r.step(Input {
            ax: -1,
            fire: true,
            ..Default::default()
        });
        assert!(
            r.shots
                .iter()
                .any(|p| p.motion == Motion::GuardMemory && p.vx < 0.)
        );
    }
    #[test]
    fn side_strike_turns_physically_equipped_cart_without_renewing_lifetime() {
        let mut r = duel(111);
        r.gun_ids[1] = 132;
        fire(&mut r);
        ticks(&mut r, 9);
        let prior = r.kinetic_cart().unwrap();
        assert_eq!(prior.dir, (1., 0.));
        (r.px, r.py) = (221., 124.);
        r.step(Input {
            weapon_shift: 1,
            ..Default::default()
        });
        r.shot_cd = 0;
        r.step(Input {
            ay: -1,
            fire: true,
            ..Default::default()
        });
        ticks(&mut r, 7);
        let after = r.kinetic_cart().unwrap();
        assert_eq!(after.dir, (0., -1.));
        assert!(after.at.1 < 100. && after.ttl < prior.ttl);
    }
    #[test]
    fn relay_unfolds_only_from_opposite_side_after_real_placement() {
        let mut r = duel(133);
        fire(&mut r);
        ticks(&mut r, 10);
        let m = r.load_relay().unwrap();
        r.shot_cd = 0;
        fire(&mut r);
        ticks(&mut r, 10);
        assert!(r.load_relay().is_some());
        assert!(r.shots.iter().all(|p| !p.subshot));
        r.px = m.at.0 + 36.;
        r.shot_cd = 0;
        r.step(Input {
            ax: -1,
            fire: true,
            ..Default::default()
        });
        ticks(&mut r, 10);
        assert!(r.load_relay().is_none());
        let p = r.shots.iter().filter(|q| q.subshot).collect::<Vec<_>>();
        assert_eq!(p.len(), 3);
        assert!(p.iter().all(|q| q.vx < 0.));
    }
}
