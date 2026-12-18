// SPDX-License-Identifier: GPL-3.0-only
//! Wave B geometry. Scoped to the original melee simulation's confirmed windows.
use super::*;
use crate::synergy::EventKind;
use MeleeId::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaveCue {
    pub id: MeleeId,
    pub center: (f32, f32),
    pub direction: (f32, f32),
    pub radius: f32,
    pub ready: bool,
}
#[derive(Clone, Copy, Debug)]
pub(super) struct Windup {
    origin: (f32, f32),
    socket: Option<(f32, f32)>,
    locked: Option<WaveCue>,
}
fn p(r: &Run) -> (f32, f32) {
    (r.px, r.py)
}
fn plus(a: (f32, f32), b: (f32, f32), s: f32) -> (f32, f32) {
    (a.0 + b.0 * s, a.1 + b.1 * s)
}
fn sub(a: (f32, f32), b: (f32, f32)) -> (f32, f32) {
    (a.0 - b.0, a.1 - b.1)
}
fn dot(a: (f32, f32), b: (f32, f32)) -> f32 {
    a.0 * b.0 + a.1 * b.1
}

impl Windup {
    pub(super) fn at(r: &Run, id: MeleeId, aim: (f32, f32)) -> Self {
        let origin = p(r);
        let socket = match id {
            GroundAnchor => (8..=32).find_map(|i| {
                let q = plus(origin, aim, i as f32);
                blocked(&r.layout.cover, q.0, q.1, 1.).then(|| plus(origin, aim, (i - 2) as f32))
            }),
            EchoAnvil => Some(plus(origin, aim, 26.)),
            _ => None,
        };
        Self {
            origin,
            socket,
            locked: None,
        }
    }
}
pub(super) fn cue(r: &Run, s: &Swing) -> Option<WaveCue> {
    let origin = p(r);
    let side = rotate(s.aim, std::f32::consts::FRAC_PI_2);
    let pose = s.wave_b;
    if pose.locked.is_some() {
        return pose.locked;
    }
    let (center, direction, radius, ready) = match s.id {
        GroundAnchor => (
            pose.socket.unwrap_or(plus(pose.origin, s.aim, 29.)),
            side,
            25.,
            pose.socket.is_some(),
        ),
        EaveSpear => {
            let edge = [-1., 1.].into_iter().find(|d| {
                [8., 11., 14.].into_iter().any(|i| {
                    let q = plus(origin, side, i * d);
                    blocked(&r.layout.cover, q.0, q.1, 1.)
                })
            });
            (origin, s.aim, 45., edge.is_some())
        }
        RetreatStake => (
            plus(pose.origin, s.aim, 16.),
            s.aim,
            23.,
            dot(sub(origin, pose.origin), s.aim) <= -10.,
        ),
        TwinVice => (origin, s.aim, 46., true),
        MirrorStamp => (origin, s.aim, 30., true),
        EchoAnvil => {
            let socket = pose.socket.unwrap();
            (
                socket,
                s.aim,
                19.,
                !blocked(&r.layout.cover, socket.0, socket.1, 1.)
                    && line_clear(&r.layout.cover, pose.origin, socket),
            )
        }
        CounterLever => (origin, (-s.aim.0, -s.aim.1), 24., true),
        RatchetLoop => {
            let dx = sub(origin, pose.origin);
            let signed = dot(dx, side);
            let aim = if signed < 0. {
                side
            } else {
                (-side.0, -side.1)
            };
            (origin, aim, 37., signed.abs() >= 10.)
        }
        _ => return None,
    };
    Some(WaveCue {
        id: s.id,
        center,
        direction,
        radius,
        ready,
    })
}

fn impact(r: &mut Run, s: &Swing, n: usize, damage: i16, event: EventKind, mark: bool) {
    let before = r.enemies[n].hp;
    r.damage(n, damage);
    if r.enemies[n].hp >= before || r.enemies[n].hp <= 0 {
        return;
    }
    r.workshop_d_melee(n);
    r.workshop_e_melee(n);
    r.wave_b_consume_seam(n);
    if mark {
        r.enemies[n].marked = r.enemies[n].marked.max(65);
    }
    if let Some(stamp) = s.pair {
        r.pair_event(stamp, event, Some(n));
    }
}

pub(super) fn active(r: &mut Run, s: &mut Swing, elapsed: u8) -> bool {
    let Some(shape) = cue(r, s) else {
        return false;
    };
    if elapsed == 0 {
        s.wave_b.locked = Some(shape);
    }
    if !shape.ready {
        return true;
    }
    let pos = p(r);
    let c = shape.center;
    let aim = shape.direction;
    let on = |q: (f32, f32), near: f32, cos: f32| inside(c, aim, q, near, shape.radius, cos);
    let edge = |q: (f32, f32)| {
        let v = sub(q, c);
        dot(v, aim).abs() <= shape.radius && dot(v, s.aim).abs() <= 6.
    };
    if s.id == MirrorStamp {
        if s.took_target {
            return true;
        }
        for bolt in &mut r.shots {
            let q = (bolt.x, bolt.y);
            if bolt.hostile
                && dot(sub(q, pos), (bolt.vx, bolt.vy)) < 0.
                && on(q, 8., 0.78)
                && line_clear(&r.layout.cover, pos, q)
            {
                let speed = bolt.vx.hypot(bolt.vy).clamp(2.2, 5.);
                let old = (bolt.vx, bolt.vy);
                let reflected = unit(
                    old.0 - 2. * dot(old, aim) * aim.0,
                    old.1 - 2. * dot(old, aim) * aim.1,
                );
                bolt.vx = reflected.0 * speed;
                bolt.vy = reflected.1 * speed;
                bolt.speed = speed;
                bolt.heading = reflected;
                bolt.hostile = false;
                bolt.bounce = 0;
                bolt.pierce = 0;
                bolt.ghost = false;
                bolt.subshot = true;
                bolt.pair = None; // reflected damage is not a second primary pair hit
                bolt.stats = Some(Build::default().stats());
                bolt.motion = Motion::Normal;
                bolt.damage = 2;
                bolt.age = bolt.age.max(18);
                s.took_target = true;
                break;
            }
        }
        if s.took_target
            && let Some(stamp) = s.pair
        {
            r.pair_event(stamp, EventKind::Parried, None);
        }
        return true;
    }
    let impact_now = match s.id {
        EchoAnvil => elapsed == 7,
        _ => elapsed == 0,
    };
    if !impact_now {
        return true;
    }
    if matches!(s.id, GroundAnchor | RetreatStake | EchoAnvil) {
        r.effect(c.0, c.1, shape.radius, 18, 5);
    }
    let mut hits: Vec<_> = r
        .enemies
        .iter()
        .take(64)
        .enumerate()
        .filter_map(|(i, e)| {
            if e.hp <= 0 {
                return None;
            }
            let q = (e.x, e.y);
            let inside = match s.id {
                GroundAnchor => edge(q),
                EaveSpear => on(q, 9., 0.98),
                RetreatStake | EchoAnvil => on(q, 0., -1.),
                TwinVice => on(q, 8., 0.55),
                CounterLever => on(q, 0., 0.61),
                RatchetLoop => on(q, 0., 0.9),
                _ => false,
            };
            (inside && line_clear(&r.layout.cover, c, q))
                .then_some((i, dist2(q.0 - c.0, q.1 - c.1)))
        })
        .collect();
    hits.sort_by(|a, b| a.1.total_cmp(&b.1));
    if s.id == TwinVice {
        let Some(&(a, _)) = hits.first() else {
            return true;
        };
        // Pins must straddle the axis or they won't close into a link.
        let a_side = dot(
            sub((r.enemies[a].x, r.enemies[a].y), c),
            rotate(aim, std::f32::consts::FRAC_PI_2),
        );
        let Some((b, _)) = hits.iter().copied().skip(1).find(|(n, _)| {
            let y = dot(
                sub((r.enemies[*n].x, r.enemies[*n].y), c),
                rotate(aim, std::f32::consts::FRAC_PI_2),
            );
            y * a_side < 0. && y.abs() >= 4. && a_side.abs() >= 4.
        }) else {
            return true;
        };
        for n in [a, b] {
            impact(r, s, n, 2, EventKind::LinkHit, true);
        }
        return true;
    }
    if s.id == CounterLever {
        hits.truncate(1);
        for (n, _) in hits {
            let e = &mut r.enemies[n];
            if guardian(e.kind) {
                impact(r, s, n, 2, EventKind::Hit, false);
                continue;
            }
            let before = (e.x, e.y);
            let radius = e.radius();
            let tangent = rotate(aim, std::f32::consts::FRAC_PI_2);
            for _ in 0..6 {
                move_body(
                    &r.layout.cover,
                    &mut e.x,
                    &mut e.y,
                    tangent.0 * 1.9,
                    tangent.1 * 1.9,
                    radius,
                );
            }
            if dist2(e.x - before.0, e.y - before.1) >= 4. {
                e.recovery = e.recovery.max(13);
                impact(r, s, n, 3, EventKind::Pushed, false);
            }
        }
        return true;
    }
    for (n, _) in hits {
        let dmg = match s.id {
            GroundAnchor | RatchetLoop => 3,
            EaveSpear => 4,
            RetreatStake | EchoAnvil => 3,
            _ => 0,
        };
        let event = match s.id {
            GroundAnchor | EaveSpear => EventKind::LinkHit,
            RetreatStake | EchoAnvil | RatchetLoop => EventKind::TempoHit,
            _ => EventKind::Hit,
        };
        impact(r, s, n, dmg, event, false);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    fn foe(x: f32, y: f32) -> Enemy {
        Enemy {
            x,
            y,
            hp: 40,
            max_hp: 40,
            kind: 0,
            windup: 0,
            recovery: 999,
            attack_dir: (0., 0.),
            marked: 0,
            cooldown: 999,
            lunge: 0,
        }
    }
    fn room() -> Run {
        let mut r = Run::new();
        r.enter(1, 0);
        r.layout.cover.clear();
        r.props.clear();
        r.enemies.clear();
        r.enemies.push(foe(350., 190.));
        r.px = 180.;
        r.py = 125.;
        r.aim = (1., 0.);
        r.aim_manual = (1., 0.);
        r.auto_aim = false;
        r
    }
    fn start(r: &mut Run, id: MeleeId) {
        r.melee_loadout = Some(id);
        r.melee_active = true;
        r.step(Input {
            fire: true,
            ax: 1,
            ..Input::default()
        });
        assert_eq!(r.selected_melee(), Some(id));
    }
    fn tick(r: &mut Run, id: MeleeId, dx: i8, dy: i8) {
        assert_eq!(r.selected_melee(), Some(id));
        r.step(Input {
            dx,
            dy,
            ..Input::default()
        });
    }
    fn charge(r: &mut Run, id: MeleeId, n: usize) {
        for _ in 0..n {
            tick(r, id, 0, 0);
        }
    }
    fn ptr(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect { x, y, w, h }
    }

    #[test]
    fn new_pair_traits_open_only_on_a_real_parry_and_finish_with_real_volley() {
        use super::super::weapon_profiles::WeaponUnit;
        use crate::synergy::Effect;
        let mut r = room();
        r.enemies.push(foe(216., 125.));
        r.enemies[1].windup = 200;
        r.enemies[1].recovery = 0;
        r.melee_loadout = Some(MirrorStamp);
        r.set_pair_unlocked(true);
        r.select_weapon_pair([WeaponUnit::Melee(MirrorStamp), WeaponUnit::Ranged(1)])
            .unwrap();
        start(&mut r, MirrorStamp);
        charge(&mut r, MirrorStamp, 4);
        assert!(r.weapon_pair_pending().is_none());
        r.friendly(199., 125., (-1., 0.), r.build.stats(), false, false, 0);
        r.shots.last_mut().unwrap().hostile = true;
        tick(&mut r, MirrorStamp, 0, 0);
        assert!(
            r.weapon_pair_pending().is_some(),
            "actual mirror contact must open parry rule"
        );
        r.step(Input {
            melee_toggle: true,
            ..Input::default()
        });
        r.step(Input {
            weapon_shift: 1,
            ..Input::default()
        });
        r.step(Input {
            fire: true,
            ax: 1,
            ..Input::default()
        });
        for _ in 0..15 {
            r.step(Input::default());
        }
        assert_eq!(
            r.weapon_pair_receipt().map(|r| r.proc.effect),
            Some(Effect::Stagger { ticks: 10 })
        );
    }

    #[test]
    fn wire_ids_keep_wave_a_values_and_wave_b_contiguous() {
        assert_eq!(MeleeId::FanTooth as u16, 7);
        assert_eq!(MeleeId::GroundAnchor as u16, 8);
        assert_eq!(MeleeId::RatchetLoop as u16, 15);
        for (i, id) in MeleeId::ALL.into_iter().enumerate() {
            assert_eq!(MeleeId::from_index(i as u16), Some(id));
        }
        assert_eq!(MeleeId::from_index(MeleeId::ALL.len() as u16), None);
    }
    #[test]
    fn anchor_needs_wall_and_sends_damage_parallel_to_near_face_only() {
        let mut r = room();
        r.enemies
            .extend([foe(199., 109.), foe(222., 125.), foe(187., 122.)]);
        r.layout.cover.push(ptr(201, 105, 9, 38));
        start(&mut r, GroundAnchor);
        assert!(r.melee_wave_b_cue().unwrap().ready);
        charge(&mut r, GroundAnchor, 14);
        assert_eq!(
            r.enemies.iter().map(|e| e.hp).collect::<Vec<_>>(),
            [40, 37, 40, 40]
        );
        let mut r = room();
        r.enemies.push(foe(199., 109.));
        start(&mut r, GroundAnchor);
        assert!(!r.melee_wave_b_cue().unwrap().ready);
        charge(&mut r, GroundAnchor, 14);
        assert_eq!(r.enemies[1].hp, 40);
    }
    #[test]
    fn eave_can_only_attack_long_along_a_close_sidewall() {
        let mut r = room();
        r.enemies.push(foe(219., 125.));
        start(&mut r, EaveSpear);
        charge(&mut r, EaveSpear, 11);
        assert_eq!(r.enemies[1].hp, 40);
        let mut r = room();
        r.enemies.push(foe(219., 125.));
        r.layout.cover.push(ptr(165, 135, 59, 9));
        start(&mut r, EaveSpear);
        charge(&mut r, EaveSpear, 11);
        assert_eq!(r.enemies[1].hp, 36);
    }
    #[test]
    fn retreat_stake_needs_real_backward_steps_and_holds_placement() {
        let mut r = room();
        r.enemies.push(foe(202., 125.));
        start(&mut r, RetreatStake);
        for _ in 0..8 {
            tick(&mut r, RetreatStake, -1, 0);
        }
        charge(&mut r, RetreatStake, 7);
        assert_eq!(r.enemies[1].hp, 37);
        assert!(r.px < 167.);
        let mut r = room();
        r.enemies.push(foe(202., 125.));
        start(&mut r, RetreatStake);
        charge(&mut r, RetreatStake, 16);
        assert_eq!(r.enemies[1].hp, 40);
    }
    #[test]
    fn vice_requires_two_targets_straddling_axis() {
        let mut r = room();
        r.enemies
            .extend([foe(199., 114.), foe(210., 137.), foe(219., 122.)]);
        start(&mut r, TwinVice);
        charge(&mut r, TwinVice, 11);
        assert_eq!(
            r.enemies.iter().map(|e| e.hp).collect::<Vec<_>>(),
            [40, 38, 38, 40]
        );
        assert!(r.enemies[1].marked > 0 && r.enemies[2].marked > 0);
        let mut r = room();
        r.enemies.extend([foe(199., 114.), foe(205., 112.)]);
        start(&mut r, TwinVice);
        charge(&mut r, TwinVice, 11);
        assert_eq!((r.enemies[1].hp, r.enemies[2].hp), (40, 40));
    }
    #[test]
    fn mirror_changes_single_incoming_bolt_and_real_projectile_impact_can_hit() {
        let mut r = room();
        r.enemies.push(foe(216., 125.));
        start(&mut r, MirrorStamp);
        charge(&mut r, MirrorStamp, 4);
        for y in [125., 130.] {
            r.friendly(199., y, (-1., 0.), r.build.stats(), false, false, 0);
            r.shots.last_mut().unwrap().hostile = true;
        }
        tick(&mut r, MirrorStamp, 0, 0);
        assert_eq!(r.shots.iter().filter(|p| !p.hostile).count(), 1);
        assert!(r.shots.iter().any(|p| !p.hostile && p.vx > 0.));
        charge(&mut r, MirrorStamp, 18);
        assert_eq!(r.enemies[1].hp, 38);
    }
    #[test]
    fn anvil_strikes_anchor_at_last_beat_after_hero_has_moved() {
        let mut r = room();
        r.enemies.push(foe(205., 125.));
        start(&mut r, EchoAnvil);
        for _ in 0..15 {
            tick(&mut r, EchoAnvil, -1, 0);
        }
        assert_eq!(r.enemies[1].hp, 40);
        charge(&mut r, EchoAnvil, 2);
        assert_eq!(r.enemies[1].hp, 37);
        assert!(r.px < 155.);
    }
    #[test]
    fn counterlever_shifts_only_rear_and_needs_real_displacement() {
        let mut r = room();
        r.enemies.extend([foe(160., 125.), foe(200., 125.)]);
        start(&mut r, CounterLever);
        charge(&mut r, CounterLever, 10);
        assert_eq!((r.enemies[1].hp, r.enemies[2].hp), (37, 40));
        assert!(r.enemies[1].y < 117.);
        let mut r = room();
        r.enemies.push(foe(160., 125.));
        r.layout.cover.push(ptr(151, 104, 17, 14));
        start(&mut r, CounterLever);
        charge(&mut r, CounterLever, 10);
        assert_eq!(r.enemies[1].hp, 40);
    }
    #[test]
    fn ratchet_turns_back_across_sidestep_instead_of_swapping_front() {
        let mut r = room();
        r.enemies.extend([foe(180., 111.), foe(201., 125.)]);
        start(&mut r, RatchetLoop);
        for _ in 0..7 {
            tick(&mut r, RatchetLoop, 0, 1);
        }
        charge(&mut r, RatchetLoop, 9);
        assert_eq!((r.enemies[1].hp, r.enemies[2].hp), (37, 40));
        let mut r = room();
        r.enemies.push(foe(180., 111.));
        start(&mut r, RatchetLoop);
        charge(&mut r, RatchetLoop, 16);
        assert_eq!(r.enemies[1].hp, 40);
    }
}
