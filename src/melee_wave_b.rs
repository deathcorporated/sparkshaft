// SPDX-License-Identifier: GPL-3.0-only
//! Wave B geometry. Scoped to the original melee simulation's confirmed windows.
use super::*;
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
                bolt.stats = Some(Build::default().stats());
                bolt.motion = Motion::Normal;
                bolt.damage = 2;
                bolt.age = bolt.age.max(18);
                s.took_target = true;
                break;
            }
        }
        return true;
    }
    let impact = match s.id {
        EchoAnvil => elapsed == 7,
        _ => elapsed == 0,
    };
    if !impact {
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
            let before = r.enemies[n].hp;
            r.damage(n, 2);
            let e = &mut r.enemies[n];
            if e.hp < before && e.hp > 0 {
                e.marked = e.marked.max(65);
            }
        }
        return true;
    }
    if s.id == CounterLever {
        hits.truncate(1);
        for (n, _) in hits {
            let e = &mut r.enemies[n];
            if guardian(e.kind) {
                r.damage(n, 2);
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
                r.damage(n, 3);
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
        r.damage(n, dmg);
    }
    true
}
