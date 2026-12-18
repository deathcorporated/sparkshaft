// SPDX-License-Identifier: GPL-3.0-only
//! Wave D uses observed enemy recovery, props, cover and actual movement.
use super::*;
use crate::synergy::EventKind;
use MeleeId::*;

fn player(r: &Run) -> (f32, f32) {
    (r.px, r.py)
}
fn position(r: &Run, i: usize) -> (f32, f32) {
    (r.enemies[i].x, r.enemies[i].y)
}
fn sq(a: (f32, f32), b: (f32, f32)) -> f32 {
    dist2(a.0 - b.0, a.1 - b.1)
}
fn dot(a: (f32, f32), b: (f32, f32)) -> f32 {
    a.0 * b.0 + a.1 * b.1
}
fn along(a: (f32, f32), b: (f32, f32), scale: f32) -> (f32, f32) {
    (a.0 + b.0 * scale, a.1 + b.1 * scale)
}
fn forward(r: &Run, s: &Swing, q: (f32, f32)) -> bool {
    let p = player(r);
    inside(p, s.aim, q, 1., s.id.spec().outer, s.id.spec().cone)
        && line_clear(&r.layout.cover, p, q)
}
fn first(r: &Run, s: &Swing, f: impl Fn(&Enemy) -> bool) -> Option<usize> {
    let p = player(r);
    r.enemies
        .iter()
        .enumerate()
        .filter(|(_, e)| e.hp > 0 && f(e) && forward(r, s, (e.x, e.y)))
        .min_by(|a, b| sq(p, (a.1.x, a.1.y)).total_cmp(&sq(p, (b.1.x, b.1.y))))
        .map(|(i, _)| i)
}
fn axial(r: &Run, s: &Swing, sign: f32) -> Option<usize> {
    let p = player(r);
    let facing = (s.aim.0 * sign, s.aim.1 * sign);
    r.enemies
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            e.hp > 0
                && inside(p, facing, (e.x, e.y), 5., s.id.spec().outer, 0.83)
                && line_clear(&r.layout.cover, p, (e.x, e.y))
        })
        .min_by(|a, b| sq(p, (a.1.x, a.1.y)).total_cmp(&sq(p, (b.1.x, b.1.y))))
        .map(|(i, _)| i)
}
fn near_prop(r: &Run, s: &Swing, valid: impl Fn(&arena_props::Prop) -> bool) -> Option<usize> {
    r.props
        .iter()
        .enumerate()
        .filter(|(_, p)| !p.spent && valid(p) && forward(r, s, (p.x, p.y)))
        .min_by(|a, b| sq(player(r), (a.1.x, a.1.y)).total_cmp(&sq(player(r), (b.1.x, b.1.y))))
        .map(|(i, _)| i)
}
fn corner(r: &Run, s: &Swing) -> Option<(usize, (f32, f32))> {
    let p = player(r);
    let side = (-s.aim.1, s.aim.0);
    let radius = s.id.spec().outer;
    let mut best = None;
    for (n, e) in r.enemies.iter().enumerate() {
        let q = (e.x, e.y);
        if e.hp <= 0
            || sq(p, q) > radius * radius
            || line_clear(&r.layout.cover, p, q)
            || dot((q.0 - p.0, q.1 - p.1), s.aim) < 13.
        {
            continue;
        }
        for sign in [-1., 1.] {
            let knee = along(along(p, side, sign * 16.), s.aim, 10.);
            if line_clear(&r.layout.cover, p, knee)
                && line_clear(&r.layout.cover, knee, q)
                && sq(p, knee).sqrt() + sq(knee, q).sqrt() <= radius + 5.
                && best.is_none_or(|(old, _)| sq(p, q) < sq(p, position(r, old)))
            {
                best = Some((n, knee));
            }
        }
    }
    best
}
fn low(e: &Enemy) -> bool {
    e.hp.saturating_mul(3) < e.max_hp
}
fn recovering(e: &Enemy) -> bool {
    (1..=28).contains(&e.recovery) && e.windup == 0
}
fn vent(r: &Run, s: &Swing) -> Option<usize> {
    near_prop(r, s, |p| {
        p.kind == VENT && (1..=VENT_ACTIVE).contains(&p.fuse)
    })
}
fn fuse(r: &Run, s: &Swing) -> Option<usize> {
    near_prop(r, s, |p| {
        matches!(p.kind, arena_props::BARREL | arena_props::VALVE) && (1..=8).contains(&p.fuse)
    })
}
pub(super) fn cue(r: &Run, s: &Swing) -> Option<WorkshopCue> {
    let p = player(r);
    let prop = |n: usize| (r.props[n].x, r.props[n].y);
    let target = match s.id {
        TallyBlade => first(r, s, low).map(|i| position(r, i)),
        Tailcomb => first(r, s, recovering).map(|i| position(r, i)),
        AxialComb => axial(r, s, 1.).and_then(|n| axial(r, s, -1.).map(|_| position(r, n))),
        SafetyFork => fuse(r, s).map(prop),
        TorqueSling => first(r, s, |_| true).map(|i| position(r, i)),
        HallmarkCompass => corner(r, s)
            .map(|(i, _)| position(r, i))
            .or_else(|| first(r, s, |_| true).map(|i| position(r, i))),
        DodgeCleaver => first(r, s, |_| true).map(|i| position(r, i)),
        VentWick => vent(r, s).map(prop),
        _ => return None,
    };
    let ready = match s.id {
        SafetyFork => true,
        DodgeCleaver => s.workshop.dodge_seen,
        _ => target.is_some(),
    };
    let origin = if s.id == HallmarkCompass {
        corner(r, s).map_or(p, |(_, knee)| knee)
    } else {
        p
    };
    Some(WorkshopCue {
        id: s.id,
        here: p,
        origin,
        aim: s.aim,
        radius: s.id.spec().outer,
        point: target,
        ready,
    })
}
fn hit(r: &mut Run, s: &Swing, i: usize, damage: i16, event: EventKind) -> bool {
    let hp = r.enemies[i].hp;
    r.damage(i, damage);
    let damaged = r.enemies[i].hp < hp;
    if damaged {
        r.workshop_e_melee(i);
    }
    if damaged
        && r.enemies[i].hp > 0
        && let Some(pair) = s.pair
    {
        r.pair_event(pair, event, Some(i));
    }
    damaged
}
pub(super) fn active(r: &mut Run, s: &mut Swing, n: u8) -> bool {
    let Some(q) = cue(r, s) else { return false };
    if !q.ready || n != 0 {
        return true;
    }
    match s.id {
        TallyBlade => {
            if let Some(i) = first(r, s, low) {
                hit(r, s, i, 5, EventKind::TempoHit);
            }
        }
        Tailcomb => {
            if let Some(i) = first(r, s, recovering) {
                hit(r, s, i, 4, EventKind::TempoHit);
            }
        }
        AxialComb => {
            if let (Some(front), Some(back)) = (axial(r, s, 1.), axial(r, s, -1.)) {
                hit(r, s, front, 3, EventKind::LinkHit);
                hit(r, s, back, 3, EventKind::LinkHit);
            }
        }
        SafetyFork => {
            if let Some(i) = fuse(r, s) {
                let prop = &mut r.props[i];
                prop.fuse = prop.fuse.saturating_add(10);
            } else if let Some(i) = first(r, s, |_| true) {
                hit(r, s, i, 2, EventKind::LinkHit);
            }
        }
        TorqueSling => {
            if let Some(i) = first(r, s, |_| true)
                && hit(r, s, i, 3, EventKind::TempoHit)
            {
                for _ in 0..6 {
                    move_body(
                        &r.layout.cover,
                        &mut r.px,
                        &mut r.py,
                        -s.aim.0 * 1.85,
                        -s.aim.1 * 1.85,
                        PLAYER_R,
                    );
                }
            }
        }
        HallmarkCompass => {
            if let Some((i, _)) = corner(r, s) {
                hit(r, s, i, 3, EventKind::LinkHit);
            } else if let Some(i) = first(r, s, |_| true) {
                hit(r, s, i, 1, EventKind::LinkHit);
            }
        }
        DodgeCleaver => {
            if let Some(i) = first(r, s, |_| true) {
                hit(r, s, i, 4, EventKind::TempoHit);
            }
        }
        VentWick => {
            if let Some(i) = vent(r, s) {
                let v = (r.props[i].x, r.props[i].y);
                let eligible: Vec<_> = r
                    .enemies
                    .iter()
                    .enumerate()
                    .filter(|(_, e)| {
                        e.hp > 0
                            && (e.x - v.0).abs() <= 7.
                            && (e.y - v.1).abs() <= VENT_HALF
                            && line_clear(&r.layout.cover, v, (e.x, e.y))
                    })
                    .map(|(i, _)| i)
                    .take(6)
                    .collect();
                for i in eligible {
                    hit(r, s, i, 3, EventKind::LinkHit);
                }
            }
        }
        _ => {}
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    fn e(x: f32, y: f32) -> Enemy {
        Enemy {
            x,
            y,
            kind: 0,
            hp: 40,
            max_hp: 40,
            windup: 0,
            recovery: 200,
            attack_dir: (0., 0.),
            marked: 0,
            cooldown: 300,
            lunge: 0,
        }
    }
    fn lab(id: MeleeId) -> Run {
        let mut r = Run::new();
        r.enter(1, 0);
        r.px = 180.;
        r.py = 125.;
        r.auto_aim = false;
        r.melee_loadout = Some(id);
        r.melee_active = true;
        r.layout.cover.clear();
        r.props.clear();
        r.enemies = vec![e(350., 185.)];
        r
    }
    fn aim(r: &mut Run) {
        r.step(Input {
            ax: 1,
            fire: true,
            ..Default::default()
        });
    }
    fn wait(r: &mut Run, n: usize) {
        for _ in 0..n {
            r.step(Input::default());
        }
    }
    #[test]
    fn tally_ignores_healthy_nearer_targets() {
        let mut r = lab(TallyBlade);
        let mut weak = e(208., 125.);
        weak.hp = 12;
        r.enemies.extend([e(197., 125.), weak]);
        aim(&mut r);
        wait(&mut r, 12);
        assert_eq!((r.enemies[1].hp, r.enemies[2].hp), (40, 7));
    }
    #[test]
    fn tailcomb_only_hits_in_actual_recovery_window() {
        let mut r = lab(Tailcomb);
        let mut near = e(204., 125.);
        near.recovery = 25;
        r.enemies.extend([e(195., 125.), near]);
        aim(&mut r);
        wait(&mut r, 10);
        assert_eq!((r.enemies[1].hp, r.enemies[2].hp), (40, 36));
    }
    #[test]
    fn axial_comb_requires_two_opposed_targets() {
        let mut r = lab(AxialComb);
        r.enemies
            .extend([e(203., 126.), e(156., 122.), e(181., 143.)]);
        aim(&mut r);
        wait(&mut r, 12);
        assert_eq!(
            [r.enemies[1].hp, r.enemies[2].hp, r.enemies[3].hp],
            [37, 37, 40]
        );
        let mut r = lab(AxialComb);
        r.enemies.push(e(204., 125.));
        aim(&mut r);
        wait(&mut r, 12);
        assert_eq!(r.enemies[1].hp, 40);
    }
    #[test]
    fn safety_fork_delays_only_a_short_active_fuse() {
        let mut r = lab(SafetyFork);
        r.props.extend([
            arena_props::Prop {
                x: 204.,
                y: 125.,
                kind: arena_props::BARREL,
                fuse: 15,
                spent: false,
            },
            arena_props::Prop {
                x: 198.,
                y: 123.,
                kind: arena_props::VALVE,
                fuse: 0,
                spent: false,
            },
        ]);
        aim(&mut r);
        wait(&mut r, 9);
        assert!(r.props[0].fuse > 8 && !r.props[0].spent);
        assert_eq!(r.props[1].fuse, 0);
        wait(&mut r, 25);
        assert!(r.props[0].spent);
    }
    #[test]
    fn torque_lands_then_recoils_and_never_recoils_on_whiff() {
        let mut r = lab(TorqueSling);
        r.enemies.push(e(201., 125.));
        aim(&mut r);
        wait(&mut r, 8);
        assert_eq!(r.enemies[1].hp, 37);
        assert!(r.px < 172.);
        let mut r = lab(TorqueSling);
        aim(&mut r);
        wait(&mut r, 8);
        assert_eq!(r.px, 180.);
    }
    #[test]
    fn compass_hits_around_corner_without_crossing_its_solid_cover() {
        let mut r = lab(HallmarkCompass);
        r.enemies.push(e(208., 125.));
        r.layout.cover.push(Rect {
            x: 192,
            y: 119,
            w: 5,
            h: 12,
        });
        assert!(!line_clear(&r.layout.cover, player(&r), (208., 125.)));
        aim(&mut r);
        wait(&mut r, 13);
        assert_eq!(r.enemies[1].hp, 37);
        let mut r = lab(HallmarkCompass);
        r.enemies.push(e(208., 125.));
        r.layout.cover.push(Rect {
            x: 192,
            y: 100,
            w: 5,
            h: 48,
        });
        aim(&mut r);
        wait(&mut r, 13);
        assert_eq!(r.enemies[1].hp, 40);
    }
    #[test]
    fn dodge_cleaver_needs_completed_real_dodge_not_an_extra_flag() {
        let mut idle = lab(DodgeCleaver);
        idle.enemies.push(e(207., 125.));
        aim(&mut idle);
        wait(&mut idle, 30);
        assert_eq!(idle.enemies[1].hp, 40);
        let mut r = lab(DodgeCleaver);
        r.enemies.push(e(251., 125.));
        aim(&mut r);
        wait(&mut r, 14);
        r.step(Input {
            dodge: true,
            dx: 1,
            ..Default::default()
        });
        assert!(r.dodge > 0, "uses the real stamina-delay gate");
        wait(&mut r, 15);
        assert_eq!((r.dodge, r.enemies[1].hp), (0, 36));
    }
    #[test]
    fn vent_wick_needs_an_already_live_curtain_and_hits_only_that_column() {
        let mut r = lab(VentWick);
        r.enemies.extend([e(207., 144.), e(219., 140.)]);
        r.props.push(arena_props::Prop {
            x: 207.,
            y: 125.,
            kind: VENT,
            fuse: 73,
            spent: false,
        });
        aim(&mut r);
        wait(&mut r, 11);
        assert_eq!((r.enemies[1].hp, r.enemies[2].hp), (37, 40));
        let mut r = lab(VentWick);
        r.enemies.push(e(207., 144.));
        r.props.push(arena_props::Prop {
            x: 207.,
            y: 125.,
            kind: VENT,
            fuse: 0,
            spent: false,
        });
        aim(&mut r);
        wait(&mut r, 11);
        assert_eq!(r.enemies[1].hp, 40);
    }
}
