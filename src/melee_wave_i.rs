// SPDX-License-Identifier: GPL-3.0-only
//! Ninth rack page: reactive direct strikes and deliberate use of terrain.
use super::*;
use crate::synergy::EventKind;
use MeleeId::*;

type Point = (f32, f32);
fn p(r: &Run) -> Point {
    (r.px, r.py)
}
fn q(r: &Run, i: usize) -> Point {
    (r.enemies[i].x, r.enemies[i].y)
}
fn d(a: Point, b: Point) -> f32 {
    dist2(a.0 - b.0, a.1 - b.1)
}
fn side(a: Point, o: Point, dir: Point) -> f32 {
    (a.1 - o.1) * dir.0 - (a.0 - o.0) * dir.1
}
fn aim(r: &Run, s: &Swing, t: Point) -> bool {
    inside(
        p(r),
        s.aim,
        t,
        s.id.spec().inner,
        s.id.spec().outer,
        s.id.spec().cone,
    ) && line_clear(&r.layout.cover, p(r), t)
}
fn targets(r: &Run, s: &Swing) -> Vec<usize> {
    let mut v: Vec<_> = (0..r.enemies.len())
        .filter(|&i| r.enemies[i].hp > 0 && aim(r, s, q(r, i)))
        .collect();
    v.sort_unstable_by(|&a, &b| {
        d(p(r), q(r, a))
            .total_cmp(&d(p(r), q(r, b)))
            .then_with(|| a.cmp(&b))
    });
    v
}
fn strike(r: &mut Run, s: &Swing, n: usize, amount: i16, verb: EventKind) -> bool {
    let old = r.enemies[n].hp;
    r.damage(n, amount);
    if old > r.enemies[n].hp {
        if r.enemies[n].hp > 0
            && let Some(stamp) = s.pair
        {
            r.pair_event(stamp, verb, Some(n));
        }
        true
    } else {
        false
    }
}
pub(super) fn active(r: &mut Run, s: &mut Swing, t: u8) -> bool {
    if !(64..=71).contains(&(s.id as u16)) {
        return false;
    }
    if t > 0 {
        return true;
    }
    let foes = targets(r, s);
    let first = foes.first().copied();
    match s.id {
        BackstopPiston => {
            if let Some(i) = first {
                let at = q(r, i);
                let rad = r.enemies[i].radius();
                let intended = (s.aim.0 * 9., s.aim.1 * 9.);
                let mut moved = at;
                move_body(
                    &r.layout.cover,
                    &mut moved.0,
                    &mut moved.1,
                    intended.0,
                    intended.1,
                    rad,
                );
                let ordinary = !guardian(r.enemies[i].kind);
                let compact = ordinary && d(at, moved) < 36.;
                if ordinary {
                    r.enemies[i].x = moved.0;
                    r.enemies[i].y = moved.1;
                }
                let event = if ordinary && d(at, moved) > 0.25 {
                    EventKind::Pushed
                } else {
                    EventKind::Hit
                };
                if strike(r, s, i, if compact { 4 } else { 2 }, event) && compact {
                    r.enemies[i].recovery = r.enemies[i].recovery.max(13);
                }
            }
        }
        CrossBrace => {
            let a = foes
                .iter()
                .copied()
                .find(|&i| side(q(r, i), p(r), s.aim) < -3.);
            let b = foes
                .iter()
                .copied()
                .find(|&i| side(q(r, i), p(r), s.aim) > 3.);
            if let (Some(a), Some(b)) = (a, b) {
                strike(r, s, a, 3, EventKind::LinkHit);
                // Two real prongs but only one event from this swing.
                r.damage(b, 3);
            } else if let Some(n) = first {
                strike(r, s, n, 1, EventKind::Hit);
            }
        }
        FinishGauge => {
            if let Some(i) = first {
                let exposed = r.magic.exposed(i);
                if strike(
                    r,
                    s,
                    i,
                    if exposed { 3 } else { 2 },
                    if exposed {
                        EventKind::TempoHit
                    } else {
                        EventKind::Hit
                    },
                ) && exposed
                {
                    let saved = 8;
                    r.melee.lock = r.melee.lock.saturating_sub(saved);
                    s.time = s.time.saturating_add(saved);
                }
            }
        }
        ColdChisel => {
            if let Some(i) = first {
                let frozen = r.magic.frozen_for_tool(i);
                if strike(
                    r,
                    s,
                    i,
                    if frozen { 6 } else { 2 },
                    if frozen {
                        EventKind::TempoHit
                    } else {
                        EventKind::Hit
                    },
                ) && frozen
                {
                    r.magic.shatter_frost(i, !guardian(r.enemies[i].kind));
                    let at = q(r, i);
                    r.effect(at.0, at.1, 11., 13, 2);
                }
            }
        }
        PropSkates => {
            let candidate = r
                .props
                .iter()
                .enumerate()
                .filter(|(_, v)| v.kind != VENT && !v.spent && v.fuse == 0 && aim(r, s, (v.x, v.y)))
                .min_by(|(_, a), (_, b)| d(p(r), (a.x, a.y)).total_cmp(&d(p(r), (b.x, b.y))))
                .map(|(i, _)| i);
            if let Some(i) = candidate {
                let at = (r.props[i].x, r.props[i].y);
                let mut next = at;
                for _ in 0..6 {
                    let mut trial = next;
                    move_body(
                        &r.layout.cover,
                        &mut trial.0,
                        &mut trial.1,
                        s.aim.0 * 2.,
                        s.aim.1 * 2.,
                        6.,
                    );
                    if r.enemies
                        .iter()
                        .any(|e| e.hp > 0 && d((e.x, e.y), trial) < (e.radius() + 6.).powi(2))
                        || r.props
                            .iter()
                            .enumerate()
                            .any(|(n, v)| n != i && !v.spent && d((v.x, v.y), trial) < 13. * 13.)
                    {
                        break;
                    }
                    next = trial;
                }
                if d(at, next) > 0.25 {
                    r.props[i].x = next.0;
                    r.props[i].y = next.1;
                    r.effect(next.0, next.1, 8., 13, 2);
                }
            }
        }
        ReversalSpanner => {
            let candidate = r.shots.iter().position(|b| {
                !b.hostile
                    && b.speed > 0.1
                    && matches!(b.motion, Motion::Normal)
                    && (b.vx * s.aim.0 + b.vy * s.aim.1) > 0.07
                    && aim(r, s, (b.x, b.y))
            });
            if let Some(i) = candidate {
                let b = &mut r.shots[i];
                b.vx = -b.vx;
                b.vy = -b.vy;
                b.heading = (-b.heading.0, -b.heading.1);
                b.pair = None;
            }
        }
        CorpseCradle => {
            let body = (0..r.enemies.len())
                .filter(|&i| r.enemies[i].hp <= 0 && aim(r, s, q(r, i)))
                .min_by(|&a, &b| d(p(r), q(r, a)).total_cmp(&d(p(r), q(r, b))));
            if let Some(body) = body {
                let a = q(r, body);
                let o = p(r);
                if let Some(i) = r.shots.iter().position(|b| {
                    b.hostile
                        && d(a, (b.x, b.y)) <= 13. * 13.
                        && (b.x - o.0) * b.vx + (b.y - o.1) * b.vy < 0.
                        && line_clear(&r.layout.cover, a, (b.x, b.y))
                }) {
                    r.shots.remove(i);
                    r.effect(a.0, a.1, 11., 12, 2);
                    if let Some(stamp) = s.pair {
                        r.pair_event(stamp, EventKind::Parried, None);
                    }
                }
            }
        }
        KnockoutSeal => {
            if let Some(i) = first {
                let recovering = r.enemies[i].recovery > 0;
                let at = q(r, i);
                if strike(
                    r,
                    s,
                    i,
                    if recovering { 4 } else { 2 },
                    if recovering {
                        EventKind::TempoHit
                    } else {
                        EventKind::Hit
                    },
                ) && recovering
                    && r.enemies[i].hp <= 0
                {
                    let n = (0..r.enemies.len())
                        .filter(|&n| {
                            r.enemies[n].hp > 0
                                && !guardian(r.enemies[n].kind)
                                && r.enemies[n].windup == 0
                                && r.enemies[n].lunge == 0
                                && d(at, q(r, n)) <= 25. * 25.
                                && line_clear(&r.layout.cover, at, q(r, n))
                        })
                        .min_by(|&a, &b| d(at, q(r, a)).total_cmp(&d(at, q(r, b))));
                    if let Some(n) = n {
                        r.enemies[n].recovery = r.enemies[n].recovery.max(20);
                    }
                }
            }
        }
        _ => unreachable!(),
    }
    true
}

#[cfg(test)]
mod tests {
    use super::super::melee_wave_f::tests::{e, lab, tick};
    use super::*;
    use crate::magic_catalog::{Effect, SPELLS};
    fn swing(r: &mut Run, id: MeleeId) {
        r.step(Input {
            ax: 1,
            fire: true,
            ..Default::default()
        });
        tick(r, usize::from(id.spec().windup));
    }
    #[test]
    fn piston_hits_harder_only_when_real_push_is_stopped_by_wall() {
        let mut open = lab(BackstopPiston);
        open.enemies.push(e(207., 125.));
        swing(&mut open, BackstopPiston);
        assert_eq!(open.enemies[1].hp, 38);
        assert!(open.enemies[1].x > 211.);
        let mut wall = lab(BackstopPiston);
        wall.enemies.push(e(207., 125.));
        wall.layout.cover.push(Rect {
            x: 216,
            y: 108,
            w: 10,
            h: 36,
        });
        swing(&mut wall, BackstopPiston);
        assert_eq!(wall.enemies[1].hp, 36);
        assert!(wall.enemies[1].x < 213.);
    }
    #[test]
    fn cross_brace_needs_opposite_sides_not_two_on_a_single_side() {
        let mut r = lab(CrossBrace);
        r.enemies
            .extend([e(201., 117.), e(201., 133.), e(210., 135.)]);
        swing(&mut r, CrossBrace);
        assert_eq!(
            (r.enemies[1].hp, r.enemies[2].hp, r.enemies[3].hp),
            (37, 37, 40)
        );
        let mut r = lab(CrossBrace);
        r.enemies.extend([e(201., 117.), e(201., 115.)]);
        swing(&mut r, CrossBrace);
        assert_eq!((r.enemies[1].hp, r.enemies[2].hp), (39, 40));
    }
    #[test]
    fn gauge_hurries_recovery_only_after_real_book_exposure() {
        let mut r = lab(FinishGauge);
        r.enemies.push(e(202., 125.));
        swing(&mut r, FinishGauge);
        let normal = r.melee.lock;
        let mut r = lab(FinishGauge);
        r.enemies.push(e(202., 125.));
        let id = SPELLS
            .iter()
            .position(|s| s.primary == Effect::Mark && s.secondary == Effect::Drain)
            .unwrap();
        r.set_spellbook([Some(id as u16), None, None, None, None]);
        r.step(Input {
            ax: 1,
            spell: Some(0),
            ..Default::default()
        });
        assert!(r.magic.exposed(1));
        r.stamina = STAMINA;
        swing(&mut r, FinishGauge);
        assert_eq!(r.melee.lock + 8, normal);
    }
    #[test]
    fn chisel_spends_existing_freeze_without_removing_chill() {
        let mut r = lab(ColdChisel);
        r.enemies.push(e(201., 125.));
        let id = SPELLS
            .iter()
            .position(|s| s.primary == Effect::Freeze && s.secondary == Effect::None)
            .unwrap();
        r.set_spellbook([Some(id as u16), None, None, None, None]);
        r.step(Input {
            ax: 1,
            spell: Some(0),
            ..Default::default()
        });
        assert!(r.magic.frozen_for_tool(1));
        r.stamina = STAMINA;
        swing(&mut r, ColdChisel);
        assert!(!r.magic.frozen_for_tool(1));
        assert!(r.enemies[1].hp <= 34);
        assert!((r.tick..r.tick + 2).any(|t| r.magic.enemy_waits(1, t)));
    }
    #[test]
    fn skates_move_dormant_barrel_without_touching_active_fuse() {
        let mut r = lab(PropSkates);
        r.props.extend([
            Prop {
                x: 199.,
                y: 125.,
                kind: 0,
                fuse: 0,
                spent: false,
            },
            Prop {
                x: 204.,
                y: 107.,
                kind: 0,
                fuse: 40,
                spent: false,
            },
        ]);
        swing(&mut r, PropSkates);
        assert!(r.props[0].x >= 210.);
        assert_eq!(r.props[0].fuse, 0);
        assert_eq!(r.props[1].x, 204.);
        assert!(!r.props[1].spent);
    }
    #[test]
    fn reversal_turns_one_unmodified_owned_bolt_and_never_an_enemy() {
        let mut r = lab(ReversalSpanner);
        r.step(Input {
            ax: 1,
            fire: true,
            ..Default::default()
        });
        tick(&mut r, usize::from(ReversalSpanner.spec().windup - 1));
        for y in [122., 126., 130.] {
            r.friendly(200., y, (1., 0.), r.build.stats(), true, false, 0);
        }
        r.shots[2].hostile = true;
        tick(&mut r, 1);
        assert!(r.shots[0].vx < 0.);
        assert!(r.shots[1].vx > 0.);
        assert!(r.shots[2].vx > 0. && r.shots[2].hostile);
    }
    #[test]
    fn corpse_cradle_uses_real_defeat_and_consumes_only_one_incoming_bolt() {
        let mut r = lab(CorpseCradle);
        r.enemies.push(e(209., 125.));
        r.damage(1, 50);
        r.step(Input {
            ax: 1,
            fire: true,
            ..Default::default()
        });
        tick(&mut r, usize::from(CorpseCradle.spec().windup - 1));
        for y in [124., 129.] {
            r.friendly(210., y, (-1., 0.), r.build.stats(), true, false, 0);
        }
        for b in &mut r.shots {
            b.hostile = true;
        }
        tick(&mut r, 1);
        assert_eq!(r.shots.iter().filter(|b| b.hostile).count(), 1);
    }
    #[test]
    fn knockout_relays_stagger_only_after_real_finisher_on_recovery() {
        let mut r = lab(KnockoutSeal);
        r.enemies.extend([e(198., 125.), e(211., 139.)]);
        r.enemies[1].hp = 4;
        r.enemies[2].recovery = 0;
        swing(&mut r, KnockoutSeal);
        assert_eq!(r.enemies[1].hp, 0);
        assert!(r.enemies[2].recovery >= 18);
        assert_eq!(r.enemies[2].hp, 40);
    }
}
