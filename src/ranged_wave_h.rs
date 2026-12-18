// SPDX-License-Identifier: GPL-3.0-only
//! Workshop instruments which deliberately trade movement, time or an existing
//! arena fixture. Hooks act on actual projectiles, prop releases and contacts;
//! no separate damage tick or permanent resource is manufactured.
use super::{Motion, PLAYER_R, Run, STAMINA, Shot, Stats, blocked, dist2, guardian, move_body};
use super::{
    arena_props::{BARREL, VALVE},
    ranged_wave_g::line_clear,
};
type Pos = (f32, f32);
pub const FIRST: usize = 86;
pub const LAST: usize = 93;
const PILOT: usize = 88;
const RELOAD: usize = 92;
pub fn milestone_model(depth: usize) -> Option<u16> {
    match depth {
        17 => Some(86),
        38 => Some(92),
        _ => None,
    }
}
pub(super) fn controlled(m: Motion) -> bool {
    matches!(
        m,
        Motion::Mover
            | Motion::FuseWire
            | Motion::Pilot
            | Motion::RecoveryTrade
            | Motion::RecoilStep
            | Motion::LungeHarness
            | Motion::CarryBack
            | Motion::CurtainSalvage
    )
}
#[derive(Clone, Copy)]
struct Wire {
    at: Pos,
    heading: Pos,
    kind: u8,
    stat: Stats,
    frame: usize,
    ttl: u8,
}
#[derive(Default)]
pub(super) struct Kit {
    wire: Option<Wire>,
    pilot: Pos,
    key: Option<(Pos, u8)>,
}

fn contact(a: Pos, b: Pos, p: Pos) -> Option<f32> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let sq = dist2(dx, dy);
    let t = if sq > 0.001 {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / sq).clamp(0., 1.)
    } else {
        0.
    };
    (dist2(p.0 - a.0 - dx * t, p.1 - a.1 - dy * t) <= 7. * 7.).then_some(t)
}
fn distance_to_lane(a: Pos, b: Pos, p: Pos) -> f32 {
    let d = (b.0 - a.0, b.1 - a.1);
    let sq = dist2(d.0, d.1);
    let frac = if sq > 0.001 {
        (((p.0 - a.0) * d.0 + (p.1 - a.1) * d.1) / sq).clamp(0., 1.)
    } else {
        0.
    };
    dist2(p.0 - a.0 - d.0 * frac, p.1 - a.1 - d.1 * frac)
}
fn place_ok(cover: &[super::Rect], a: Pos, b: Pos, radius: f32) -> bool {
    line_clear(cover, a, b)
        && (0..=6).all(|i| {
            let f = i as f32 / 6.;
            let at = (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
            !blocked(cover, at.0, at.1, radius)
        })
}
impl Run {
    pub fn workshop_wire(&self) -> Option<Pos> {
        self.ranged_h.wire.map(|w| w.at)
    }
    pub fn workshop_key(&self) -> Option<Pos> {
        self.ranged_h.key.map(|(p, _)| p)
    }
    pub fn workshop_pilot(&self) -> Option<Pos> {
        (self.active_gun_id() == PILOT && self.active_melee_tool().is_none())
            .then(|| {
                self.shots
                    .iter()
                    .find(|p| p.motion == Motion::Pilot && !p.hostile && p.age > 0)
            })
            .flatten()
            .map(|p| (p.x, p.y))
    }
    pub(super) fn wave_h_tick(&mut self, manual: Pos) {
        let pointing = if self.active_gun_id() == PILOT && self.active_melee_tool().is_none() {
            manual
        } else {
            (0., 0.)
        };
        let k = &mut self.ranged_h;
        k.pilot = pointing;
        k.wire = k.wire.and_then(|mut w| {
            w.ttl -= 1;
            (w.ttl > 0).then_some(w)
        });
        k.key = k.key.and_then(|(p, t)| (t > 1).then_some((p, t - 1)));
    }
    pub(super) fn wave_h_can_fire(&self, gun: usize) -> bool {
        gun != PILOT
            || self
                .shots
                .iter()
                .all(|p| p.motion != Motion::Pilot || p.hostile || p.age == 0)
    }
    pub(super) fn wave_h_steer(&self, p: &mut Shot) {
        let d = self.ranged_h.pilot;
        if p.hostile || p.motion != Motion::Pilot || d == (0., 0.) {
            return;
        }
        let old = p.heading;
        let a = (old.0 * d.1 - old.1 * d.0)
            .atan2(old.0 * d.0 + old.1 * d.1)
            .clamp(-0.23, 0.23);
        let v = super::rotate(old, a);
        p.heading = v;
        (p.vx, p.vy) = (v.0 * p.speed, v.1 * p.speed);
    }
    pub(super) fn wave_h_fixture(&mut self, p: &Shot, next: Pos) -> bool {
        if p.hostile || !matches!(p.motion, Motion::Mover | Motion::FuseWire) {
            return false;
        }
        let from = (p.x, p.y);
        let Some((n, _)) = self
            .props
            .iter()
            .enumerate()
            .filter_map(|(n, q)| {
                (!q.spent
                    && matches!(q.kind, BARREL | VALVE)
                    && line_clear(&self.layout.cover, from, (q.x, q.y)))
                .then(|| contact(from, next, (q.x, q.y)))
                .flatten()
                .map(|t| (n, t))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
        else {
            return false;
        };
        let q = self.props[n];
        let at = (q.x, q.y);
        if p.motion == Motion::FuseWire {
            if q.fuse > 0
                && let Some(stat) = p.stats
            {
                self.ranged_h.wire = Some(Wire {
                    at,
                    heading: p.heading,
                    kind: q.kind,
                    stat,
                    frame: p.frame,
                    ttl: 74,
                });
                self.effect(at.0, at.1, 8., 13, 6);
            }
            return true;
        }
        if q.fuse == 0 && q.kind == BARREL {
            let to = (at.0 + p.heading.0 * 18., at.1 + p.heading.1 * 18.);
            let avoids = |b: Pos, limit: f32| distance_to_lane(at, to, b) > limit * limit;
            if ((super::X.0 + 8.)..=(super::X.1 - 8.)).contains(&to.0)
                && ((super::Y.0 + 8.)..=(super::Y.1 - 8.)).contains(&to.1)
                && place_ok(&self.layout.cover, at, to, 9.)
                && avoids((self.px, self.py), 16.)
                && self
                    .enemies
                    .iter()
                    .all(|e| e.hp <= 0 || avoids((e.x, e.y), e.radius() + 8.))
                && self
                    .props
                    .iter()
                    .enumerate()
                    .all(|(i, h)| i == n || h.spent || avoids((h.x, h.y), 18.))
                && [crate::delve_layout::ENTRY, crate::delve_layout::EXIT]
                    .iter()
                    .all(|&(x, y)| avoids((x as f32, y as f32), 16.))
            {
                (self.props[n].x, self.props[n].y) = to;
                self.effect(to.0, to.1, 7., 12, 6);
            }
        }
        true
    }
    pub(super) fn wave_h_release_fixture(&mut self, at: Pos, kind: u8) {
        let Some(w) = self.ranged_h.wire.filter(|w| w.at == at && w.kind == kind) else {
            return;
        };
        self.ranged_h.wire = None;
        let from = (at.0 + w.heading.0 * 8., at.1 + w.heading.1 * 8.);
        if !line_clear(&self.layout.cover, at, from)
            || !line_clear(&self.layout.cover, (self.px, self.py), at)
            || !(super::X.0..=super::X.1).contains(&from.0)
            || !(super::Y.0..=super::Y.1).contains(&from.1)
        {
            return;
        }
        let here = self.shots.len();
        self.friendly(from.0, from.1, w.heading, w.stat, true, false, w.frame);
        if let Some(p) = self.shots.get_mut(here) {
            p.ghost = false;
            p.age = p.age.min(27);
        }
        self.effect(from.0, from.1, 12., 14, 6);
    }
    pub(super) fn wave_h_body(&mut self, p: &mut Shot, n: usize) -> Option<bool> {
        // Some(true) means rerouted and retained; Some(false) means consumed.
        let a = &self.enemies[n];
        let at = (a.x, a.y);
        if p.motion == Motion::LungeHarness && a.lunge > 0 && !guardian(a.kind) {
            let d = a.attack_dir;
            let to = (p.x + d.0 * p.speed, p.y + d.1 * p.speed);
            if d != (0., 0.) && line_clear(&self.layout.cover, (p.x, p.y), to) {
                p.hit_mask |= super::hit_bit(n);
                p.motion = Motion::Normal;
                p.heading = d;
                (p.vx, p.vy) = (d.0 * p.speed, d.1 * p.speed);
                p.age = p.age.min(24);
                p.pair = None;
                p.subshot = true;
                self.effect(at.0, at.1, 7., 12, 6);
                return Some(true);
            }
        }
        if p.motion != Motion::RecoveryTrade {
            return None;
        }
        if guardian(a.kind) || a.recovery == 0 || a.windup > 0 || a.lunge > 0 {
            return Some(false);
        }
        let recovery = a.recovery;
        if let Some((target, _)) = self
            .enemies
            .iter()
            .enumerate()
            .filter_map(|(i, e)| {
                let dist = dist2(at.0 - e.x, at.1 - e.y);
                (i != n
                    && e.hp > 0
                    && !guardian(e.kind)
                    && e.recovery == 0
                    && e.windup == 0
                    && e.lunge == 0
                    && dist <= 47. * 47.
                    && line_clear(&self.layout.cover, at, (e.x, e.y)))
                .then_some((i, dist))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
        {
            self.enemies[n].recovery = 0;
            let e = &mut self.enemies[target];
            e.recovery = recovery;
            let to = (e.x, e.y);
            self.effect(to.0, to.1, 9., 14, 2);
        }
        Some(false)
    }
    pub(super) fn wave_h_recoil(&mut self, p: &Shot) -> bool {
        if p.motion != Motion::RecoilStep {
            return false;
        }
        if self.dodge == 0 && line_clear(&self.layout.cover, (self.px, self.py), (p.x, p.y)) {
            let before = (self.px, self.py);
            move_body(
                &self.layout.cover,
                &mut self.px,
                &mut self.py,
                -p.heading.0 * 12.,
                -p.heading.1 * 12.,
                PLAYER_R,
            );
            if before != (self.px, self.py) {
                self.effect(before.0, before.1, 8., 11, 4);
            }
        }
        true
    }
    pub(super) fn wave_h_plant(&mut self, p: &Shot) -> bool {
        if p.hostile || p.motion != Motion::CarryBack || p.elapsed != 10 {
            return false;
        }
        self.ranged_h.key = Some(((p.x, p.y), 65));
        true
    }
    pub(super) fn wave_h_retrieve(&mut self) {
        let Some((at, _)) = self.ranged_h.key else {
            return;
        };
        if self.shot_cd == 0
            || self.active_gun_id() != RELOAD
            || self.dodge != 0
            || self.active_melee_tool().is_some()
            || dist2(self.px - at.0, self.py - at.1) > 8. * 8.
            || !line_clear(&self.layout.cover, (self.px, self.py), at)
        {
            return;
        }
        self.ranged_h.key = None;
        self.shot_cd = self.shot_cd.saturating_sub(27);
        self.effect(at.0, at.1, 9., 12, 6);
    }
    pub(super) fn wave_h_salvage(&mut self, p: &Shot, next: Pos) -> bool {
        if p.hostile || p.motion != Motion::CurtainSalvage || self.stamina > STAMINA - 11. {
            return false;
        }
        let Some(m) = self.positional_curtain() else {
            return false;
        };
        if contact((p.x, p.y), next, m.at).is_none()
            || !line_clear(&self.layout.cover, (p.x, p.y), m.at)
            || !line_clear(&self.layout.cover, (self.px, self.py), m.at)
        {
            return false;
        }
        self.consume_positional_curtain();
        self.stamina = (self.stamina + 11.).min(STAMINA);
        self.effect(m.at.0, m.at.1, 9., 14, 6);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::delve::{Enemy, Input, Mode, Prop, Rect};
    fn enemy(x: f32, y: f32) -> Enemy {
        Enemy {
            x,
            y,
            kind: 0,
            hp: 80,
            max_hp: 80,
            windup: 400,
            recovery: 0,
            cooldown: 0,
            lunge: 0,
            marked: 0,
            attack_dir: (0., 0.),
        }
    }
    fn run_with(id: u16) -> Run {
        let mut r = Run::new();
        r.mode = Mode::Fight;
        r.layout.cover.clear();
        r.props.clear();
        r.enemies = vec![enemy(329., 168.)];
        r.gun_ids[0] = id;
        r.auto_aim = false;
        (r.px, r.py) = (170., 100.);
        r
    }
    fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect { x, y, w, h }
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
    fn prop(x: f32, y: f32, fuse: u16) -> Prop {
        Prop {
            x,
            y,
            kind: BARREL,
            fuse,
            spent: false,
        }
    }
    #[test]
    fn jack_moves_only_a_dormant_barrel_and_never_through_occupied_lanes() {
        let mut r = run_with(86);
        r.props = vec![prop(195., 100., 0)];
        fire(&mut r);
        ticks(&mut r, 9);
        assert_eq!((r.props[0].x, r.props[0].fuse), (213., 0));
        let mut blocked = run_with(86);
        blocked.props = vec![prop(195., 100., 0)];
        blocked.layout.cover.push(rect(206, 86, 3, 28));
        fire(&mut blocked);
        ticks(&mut blocked, 9);
        assert_eq!((blocked.props[0].x, blocked.props[0].fuse), (195., 0));
        let mut hot = run_with(86);
        hot.props = vec![prop(195., 100., 24)];
        fire(&mut hot);
        ticks(&mut hot, 9);
        assert_eq!((hot.props[0].x, hot.props[0].fuse), (195., 14));
    }
    #[test]
    fn wire_reacts_to_one_actual_fixture_release_not_to_contact_or_warning() {
        let mut r = run_with(87);
        r.props = vec![prop(201., 100., 24)];
        fire(&mut r);
        ticks(&mut r, 6);
        assert!(r.shots.is_empty());
        assert_eq!(r.workshop_wire(), Some((201., 100.)));
        let rest = r.props[0].fuse;
        ticks(&mut r, usize::from(rest - 1));
        assert!(r.shots.is_empty());
        ticks(&mut r, 1);
        assert!(r.props[0].spent);
        assert!(r.workshop_wire().is_none());
        assert_eq!(
            r.shots
                .iter()
                .filter(|p| !p.hostile && p.subshot && p.origin.0 == 209.)
                .count(),
            1
        );
        ticks(&mut r, 4);
        assert_eq!(
            r.shots.iter().filter(|p| !p.hostile && p.subshot).count(),
            1
        );
        let mut cold = run_with(87);
        cold.props = vec![prop(201., 100., 0)];
        fire(&mut cold);
        ticks(&mut cold, 8);
        assert!(cold.workshop_wire().is_none() && cold.props[0].fuse == 0);
    }
    #[test]
    fn steering_needs_manual_input_and_allows_only_one_live_pilot() {
        let mut r = run_with(88);
        fire(&mut r);
        ticks(&mut r, 4);
        let init = r.workshop_pilot().unwrap();
        assert!(init.0 > 170. && init.1 == 100.);
        for _ in 0..7 {
            r.shot_cd = 0;
            r.step(Input {
                fire: true,
                ay: 1,
                ..Default::default()
            });
        }
        let end = r.workshop_pilot().unwrap();
        assert!(end.1 > init.1 + 15.);
        assert_eq!(r.attack_count, 1);
        assert_eq!(
            r.shots.iter().filter(|p| p.motion == Motion::Pilot).count(),
            1
        );
    }
    #[test]
    fn recovery_trade_moves_the_existing_timer_without_damage_or_new_ticks() {
        let mut r = run_with(89);
        r.enemies = vec![enemy(200., 100.), enemy(221., 124.)];
        r.enemies[0].windup = 0;
        r.enemies[0].recovery = 40;
        r.enemies[1].windup = 0;
        r.enemies[1].cooldown = 200;
        fire(&mut r);
        ticks(&mut r, 7);
        assert_eq!(r.enemies[0].recovery, 0);
        assert_eq!(r.enemies[1].recovery, 32);
        assert!(r.enemies.iter().all(|e| e.hp == 80));
        let mut r = run_with(89);
        r.enemies = vec![enemy(200., 100.), enemy(221., 124.)];
        r.enemies[0].windup = 0;
        r.enemies[0].recovery = 40;
        fire(&mut r);
        ticks(&mut r, 7);
        assert_eq!((r.enemies[0].recovery, r.enemies[1].recovery), (32, 0));
    }
    #[test]
    fn physical_recoil_needs_real_cover_and_obeys_body_collision() {
        let mut r = run_with(90);
        r.layout.cover.push(rect(211, 85, 6, 30));
        fire(&mut r);
        ticks(&mut r, 14);
        assert!(r.px < 160.);
        assert!(r.shots.is_empty());
        let mut r = run_with(90);
        r.layout.cover.push(rect(211, 85, 6, 30));
        r.layout.cover.push(rect(153, 85, 10, 30));
        fire(&mut r);
        ticks(&mut r, 14);
        assert!(r.px >= 163. + PLAYER_R);
        let mut r = run_with(90);
        fire(&mut r);
        ticks(&mut r, 80);
        assert_eq!(r.px, 170.);
    }
    #[test]
    fn harness_only_turns_at_a_real_active_lunge_without_hitting_the_runner() {
        let mut r = run_with(91);
        r.enemies[0] = enemy(195., 93.);
        let e = &mut r.enemies[0];
        e.kind = 2;
        e.windup = 1;
        e.attack_dir = (0., 1.);
        fire(&mut r);
        ticks(&mut r, 7);
        assert_eq!(r.enemies[0].hp, 80);
        assert!(r.shots.iter().any(|p| p.motion == Motion::Normal
            && p.vy > 2.
            && p.vx.abs() < 0.01
            && p.pair.is_none()));
        let mut r = run_with(91);
        r.enemies[0] = enemy(195., 100.);
        fire(&mut r);
        ticks(&mut r, 7);
        assert_eq!(r.enemies[0].hp, 79);
    }
    #[test]
    fn workshop_key_pays_a_real_walk_and_only_reduces_running_reload_once() {
        let mut r = run_with(92);
        fire(&mut r);
        ticks(&mut r, 10);
        assert!(r.workshop_key().is_some());
        let start = r.shot_cd;
        let mut walk = 0;
        while r.workshop_key().is_some() && walk < 30 {
            r.step(Input {
                dx: 1,
                ..Default::default()
            });
            walk += 1;
        }
        assert!((9..=30).contains(&walk));
        assert!(r.workshop_key().is_none());
        assert_eq!(r.shot_cd, start.saturating_sub(walk + 27));
        let after = r.shot_cd;
        ticks(&mut r, 3);
        assert_eq!(r.shot_cd, after.saturating_sub(3));
    }
    #[test]
    fn salvage_uses_legally_equipped_second_frame_and_spends_existing_curtain() {
        let mut r = run_with(83);
        assert_eq!(crate::gun_catalog::GUNS[93].chassis, 1);
        r.gun_ids[1] = 93;
        fire(&mut r);
        ticks(&mut r, 9);
        assert!(r.positional_curtain().is_some());
        r.step(Input {
            weapon_shift: 1,
            ..Default::default()
        });
        assert_eq!(r.active_gun_id(), 93);
        r.shot_cd = 0;
        r.stamina = 29.;
        r.stamina_delay = 100;
        fire(&mut r);
        ticks(&mut r, 12);
        assert!(r.positional_curtain().is_none());
        assert_eq!(r.stamina, 40.);
        r.shot_cd = 0;
        fire(&mut r);
        ticks(&mut r, 12);
        assert_eq!(r.stamina, 40., "no second harvest without a real curtain");
    }
}
