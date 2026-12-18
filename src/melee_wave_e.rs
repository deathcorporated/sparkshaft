// SPDX-License-Identifier: GPL-3.0-only
//! Industrial service tools; every effect checks the live arena.
use super::*;
use crate::synergy::EventKind;
use MeleeId::*;

fn here(r: &Run) -> (f32, f32) {
    (r.px, r.py)
}
fn loc(r: &Run, n: usize) -> (f32, f32) {
    (r.enemies[n].x, r.enemies[n].y)
}
fn sq(a: (f32, f32), b: (f32, f32)) -> f32 {
    dist2(a.0 - b.0, a.1 - b.1)
}
fn visible(r: &Run, s: &Swing, q: (f32, f32)) -> bool {
    inside(here(r), s.aim, q, 1., s.id.spec().outer, s.id.spec().cone)
        && line_clear(&r.layout.cover, here(r), q)
}
fn enemies(r: &Run, s: &Swing, filter: impl Fn(&Enemy) -> bool) -> Vec<usize> {
    let p = here(r);
    let mut indices: Vec<_> = r
        .enemies
        .iter()
        .enumerate()
        .filter(|(_, e)| e.hp > 0 && filter(e) && visible(r, s, (e.x, e.y)))
        .map(|(i, _)| i)
        .collect();
    indices.sort_by(|&a, &b| sq(p, loc(r, a)).total_cmp(&sq(p, loc(r, b))));
    indices
}
fn nearest(r: &Run, s: &Swing, filter: impl Fn(&Enemy) -> bool) -> Option<usize> {
    enemies(r, s, filter).first().copied()
}
fn hazard(r: &Run, s: &Swing) -> Option<usize> {
    r.hazards
        .iter()
        .enumerate()
        .filter(|(_, h)| {
            h.warn == 0
                && h.active > 0
                && matches!(h.kind, arena_difficulty::STEAM | arena_difficulty::ELECTRIC)
                && visible(r, s, (h.x, h.y))
        })
        .min_by(|(_, a), (_, b)| sq(here(r), (a.x, a.y)).total_cmp(&sq(here(r), (b.x, b.y))))
        .map(|(i, _)| i)
}
fn shot(r: &Run, s: &Swing) -> Option<usize> {
    r.shots
        .iter()
        .enumerate()
        .filter(|(_, b)| {
            !b.hostile
                && matches!(b.motion, Motion::Normal)
                && b.speed > 0.1
                && visible(r, s, (b.x, b.y))
        })
        .min_by(|(_, a), (_, b)| sq(here(r), (a.x, a.y)).total_cmp(&sq(here(r), (b.x, b.y))))
        .map(|(i, _)| i)
}
fn narrow(r: &Run, s: &Swing) -> bool {
    let p = here(r);
    let perpendicular = (-s.aim.1, s.aim.0);
    [-1., 1.].into_iter().all(|sign| {
        [10., 13., 16.].into_iter().any(|width| {
            blocked(
                &r.layout.cover,
                p.0 + perpendicular.0 * sign * width,
                p.1 + perpendicular.1 * sign * width,
                1.,
            )
        })
    })
}
fn props(r: &Run, s: &Swing) -> Option<(usize, usize)> {
    let mut match_ = None;
    for (n, a) in r.props.iter().enumerate() {
        if a.spent
            || a.fuse == 0
            || !matches!(a.kind, arena_props::BARREL | arena_props::VALVE)
            || !visible(r, s, (a.x, a.y))
        {
            continue;
        }
        for (i, b) in r.props.iter().enumerate() {
            if b.spent || b.fuse != 0 || b.kind != a.kind || !visible(r, s, (b.x, b.y)) {
                continue;
            }
            let gap = sq((a.x, a.y), (b.x, b.y));
            if gap > 37. * 37. || !line_clear(&r.layout.cover, (a.x, a.y), (b.x, b.y)) {
                continue;
            }
            if match_.is_none_or(|(_, _, best)| gap < best) {
                match_ = Some((n, i, gap));
            }
        }
    }
    match_.map(|(a, b, _)| (a, b))
}
fn press_targets(r: &Run, s: &Swing) -> Option<(usize, usize)> {
    let front = enemies(r, s, |e| !guardian(e.kind));
    for (n, &a) in front.iter().enumerate() {
        if let Some(&b) = front[n + 1..].iter().find(|&&b| {
            (17. * 17. ..=39. * 39.).contains(&sq(loc(r, a), loc(r, b)))
                && line_clear(&r.layout.cover, loc(r, a), loc(r, b))
        }) {
            return Some((a, b));
        }
    }
    None
}
pub(super) fn cue(r: &Run, s: &Swing) -> Option<WorkshopCue> {
    let p = here(r);
    let mut origin = p;
    let point = match s.id {
        MarkFerry => nearest(r, s, |e| e.marked > 0).and_then(|i| {
            origin = loc(r, i);
            nearest(r, s, |e| e.marked == 0).map(|j| loc(r, j))
        }),
        GroundPlate => hazard(r, s).map(|i| (r.hazards[i].x, r.hazards[i].y)),
        SnapTether => nearest(r, s, |e| e.lunge > 0 && !guardian(e.kind)).map(|i| loc(r, i)),
        ShotTurner => shot(r, s).map(|i| (r.shots[i].x, r.shots[i].y)),
        CorridorGauge => narrow(r, s).then(|| (p.0 + s.aim.0 * 15., p.1 + s.aim.1 * 15.)),
        CrownShear => nearest(r, s, |e| guardian(e.kind)).map(|i| loc(r, i)),
        PortFitter => props(r, s).map(|(a, b)| {
            let source = r.props[a];
            origin = (source.x, source.y);
            (r.props[b].x, r.props[b].y)
        }),
        ChainPress => press_targets(r, s).map(|(a, b)| {
            origin = loc(r, a);
            loc(r, b)
        }),
        _ => return None,
    };
    Some(WorkshopCue {
        id: s.id,
        here: p,
        origin,
        aim: s.aim,
        radius: s.id.spec().outer,
        point,
        ready: point.is_some(),
    })
}
fn wound(r: &mut Run, s: &Swing, n: usize, damage: i16, event: EventKind) -> bool {
    let before = r.enemies[n].hp;
    r.damage(n, damage);
    let success = r.enemies[n].hp < before;
    if success && r.enemies[n].hp > 0 {
        r.workshop_d_melee(n);
        r.workshop_e_melee(n);
        if let Some(stamp) = s.pair {
            r.pair_event(stamp, event, Some(n));
        }
    }
    success
}
pub(super) fn active(r: &mut Run, s: &mut Swing, t: u8) -> bool {
    let Some(c) = cue(r, s) else { return false };
    if t != 0 {
        return true;
    }
    match s.id {
        MarkFerry => {
            if let (Some(i), Some(j)) = (
                nearest(r, s, |e| e.marked > 0),
                nearest(r, s, |e| e.marked == 0),
            ) && wound(r, s, j, 2, EventKind::LinkHit)
                && r.enemies[j].hp > 0
            {
                r.enemies[j].marked = std::mem::take(&mut r.enemies[i].marked);
            }
        }
        GroundPlate => {
            if let Some(i) = hazard(r, s) {
                r.hazards[i].active = 1;
            }
            if let Some(i) = nearest(r, s, |_| true) {
                wound(r, s, i, 2, EventKind::LinkHit);
            }
        }
        SnapTether => {
            if let Some(i) = nearest(r, s, |e| e.lunge > 0 && !guardian(e.kind)) {
                if wound(r, s, i, 3, EventKind::TempoHit) && r.enemies[i].hp > 0 {
                    r.enemies[i].lunge = 0;
                    r.enemies[i].recovery = r.enemies[i].recovery.max(13);
                }
            }
        }
        ShotTurner => {
            if let Some(i) = shot(r, s) {
                let b = &mut r.shots[i];
                let heading = rotate(s.aim, 0.50);
                b.heading = heading;
                b.vx = heading.0 * b.speed;
                b.vy = heading.1 * b.speed;
                b.pair = None;
            }
            if let Some(i) = nearest(r, s, |_| true) {
                wound(r, s, i, 2, EventKind::LinkHit);
            }
        }
        CorridorGauge => {
            if c.ready {
                for _ in 0..8 {
                    move_body(
                        &r.layout.cover,
                        &mut r.px,
                        &mut r.py,
                        s.aim.0 * 1.8,
                        s.aim.1 * 1.8,
                        PLAYER_R,
                    );
                }
                if let Some(i) = nearest(r, s, |_| true) {
                    wound(r, s, i, 3, EventKind::TempoHit);
                }
            }
        }
        CrownShear => {
            if let Some(i) = nearest(r, s, |e| guardian(e.kind)) {
                let at = loc(r, i);
                if wound(r, s, i, 3, EventKind::TempoHit) {
                    let nearest = r
                        .shots
                        .iter()
                        .enumerate()
                        .filter(|(_, b)| {
                            b.hostile
                                && sq(at, (b.x, b.y)) <= 400.
                                && line_clear(&r.layout.cover, at, (b.x, b.y))
                        })
                        .min_by(|(_, a), (_, b)| sq(at, (a.x, a.y)).total_cmp(&sq(at, (b.x, b.y))))
                        .map(|(i, _)| i);
                    if let Some(i) = nearest {
                        r.shots.remove(i);
                    }
                }
            }
        }
        PortFitter => {
            if let Some((a, b)) = props(r, s) {
                r.props[b].fuse = std::mem::take(&mut r.props[a].fuse);
            } else if let Some(i) = nearest(r, s, |_| true) {
                wound(r, s, i, 2, EventKind::LinkHit);
            }
        }
        ChainPress => {
            if let Some((a, b)) = press_targets(r, s) {
                let (x, y) = (loc(r, a), loc(r, b));
                let mid = ((x.0 + y.0) * 0.5, (x.1 + y.1) * 0.5);
                for i in [a, b] {
                    let old = loc(r, i);
                    let (x, y) = unit(mid.0 - old.0, mid.1 - old.1);
                    let e = &mut r.enemies[i];
                    let rad = e.radius();
                    for _ in 0..3 {
                        move_body(&r.layout.cover, &mut e.x, &mut e.y, x * 1.7, y * 1.7, rad);
                    }
                    if sq(old, loc(r, i)) >= 4. {
                        wound(r, s, i, 2, EventKind::Pushed);
                    }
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
    fn begin(r: &mut Run) {
        r.step(Input {
            ax: 1,
            fire: true,
            ..Default::default()
        });
    }
    fn tick(r: &mut Run, n: usize) {
        for _ in 0..n {
            r.step(Input::default());
        }
    }
    #[test]
    fn marks_move_without_duplication() {
        let mut r = lab(MarkFerry);
        let mut marked = e(200., 124.);
        marked.marked = 90;
        r.enemies.extend([marked, e(210., 130.)]);
        begin(&mut r);
        tick(&mut r, 9);
        assert!(r.enemies[2].marked > 0);
        assert_eq!(r.enemies[1].marked, 0);
        assert_eq!(r.enemies[2].hp, 38);
        let mut r = lab(MarkFerry);
        r.enemies.push(e(205., 125.));
        begin(&mut r);
        tick(&mut r, 9);
        assert_eq!(r.enemies[1].hp, 40);
    }
    #[test]
    fn plate_grounds_existing_active_hazard_not_warning() {
        let mut r = lab(GroundPlate);
        r.difficulty = 8;
        r.hazards.extend([
            Hazard {
                kind: arena_difficulty::STEAM,
                x: 207.,
                y: 125.,
                radius: 11.,
                warn: 0,
                active: 100,
            },
            Hazard {
                kind: arena_difficulty::ELECTRIC,
                x: 202.,
                y: 119.,
                radius: 11.,
                warn: 75,
                active: 100,
            },
        ]);
        begin(&mut r);
        tick(&mut r, 12);
        assert!(
            r.hazards
                .iter()
                .all(|h| h.kind != arena_difficulty::STEAM || h.active <= 1)
        );
        assert!(
            r.hazards
                .iter()
                .any(|h| h.kind == arena_difficulty::ELECTRIC && h.warn > 0)
        );
    }
    #[test]
    fn snap_tether_targets_only_real_lunge() {
        let mut r = lab(SnapTether);
        r.enemies.extend([e(198., 125.), e(205., 130.)]);
        begin(&mut r);
        tick(&mut r, 8);
        r.enemies[2].lunge = 5;
        tick(&mut r, 1);
        assert_eq!(
            (r.enemies[1].hp, r.enemies[2].hp, r.enemies[2].lunge),
            (40, 37, 0)
        );
    }
    #[test]
    fn turning_preserves_friendly_projectile_and_leaves_hostile_direction() {
        let mut r = lab(ShotTurner);
        begin(&mut r);
        tick(&mut r, 7);
        for y in [124., 127.] {
            r.friendly(201., y, (1., 0.), r.build.stats(), false, false, 0);
            r.shots.last_mut().unwrap().hostile = y == 127.;
        }
        tick(&mut r, 1);
        assert!(r.shots.iter().any(|b| !b.hostile && b.vy > 0.));
        assert!(r.shots.iter().any(|b| b.hostile && b.vy == 0.));
    }
    #[test]
    fn gauge_advances_only_between_two_real_parallel_walls() {
        let mut r = lab(CorridorGauge);
        r.layout.cover.extend([
            Rect {
                x: 160,
                y: 110,
                w: 52,
                h: 6,
            },
            Rect {
                x: 160,
                y: 134,
                w: 52,
                h: 6,
            },
        ]);
        begin(&mut r);
        tick(&mut r, 13);
        assert!(r.px > 191.);
        let mut r = lab(CorridorGauge);
        begin(&mut r);
        tick(&mut r, 13);
        assert_eq!(r.px, 180.);
    }
    #[test]
    fn crown_needs_guardian_hit_and_only_removes_one_near_bolt() {
        let mut r = lab(CrownShear);
        let mut guard = e(207., 125.);
        guard.kind = 4;
        r.enemies.extend([e(199., 125.), guard]);
        begin(&mut r);
        tick(&mut r, 11);
        for y in [131., 137.] {
            r.friendly(207., y, (-1., 0.), r.build.stats(), false, false, 0);
            r.shots.last_mut().unwrap().hostile = true;
        }
        tick(&mut r, 1);
        assert_eq!((r.enemies[1].hp, r.enemies[2].hp), (40, 37));
        assert_eq!(r.shots.iter().filter(|b| b.hostile).count(), 1);
    }
    #[test]
    fn port_moves_exact_existing_fuse_to_one_same_kind_object() {
        let mut r = lab(PortFitter);
        r.props.extend([
            arena_props::Prop {
                x: 201.,
                y: 121.,
                kind: arena_props::BARREL,
                fuse: 20,
                spent: false,
            },
            arena_props::Prop {
                x: 204.,
                y: 130.,
                kind: arena_props::VALVE,
                fuse: 0,
                spent: false,
            },
            arena_props::Prop {
                x: 210.,
                y: 126.,
                kind: arena_props::BARREL,
                fuse: 0,
                spent: false,
            },
        ]);
        begin(&mut r);
        tick(&mut r, 11);
        assert_eq!(
            (r.props[0].fuse, r.props[1].fuse, r.props[2].fuse),
            (0, 0, 8)
        );
    }
    #[test]
    fn chain_press_brings_two_targets_together_and_nothing_with_one() {
        let mut r = lab(ChainPress);
        r.enemies.extend([e(205., 114.), e(205., 136.)]);
        let gap = sq(loc(&r, 1), loc(&r, 2));
        begin(&mut r);
        tick(&mut r, 14);
        assert!(sq(loc(&r, 1), loc(&r, 2)) < gap);
        assert_eq!((r.enemies[1].hp, r.enemies[2].hp), (38, 38));
        let mut r = lab(ChainPress);
        r.enemies.push(e(206., 125.));
        begin(&mut r);
        tick(&mut r, 14);
        assert_eq!(r.enemies[1].hp, 40);
    }
}
