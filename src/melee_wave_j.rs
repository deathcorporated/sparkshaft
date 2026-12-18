// SPDX-License-Identifier: GPL-3.0-only
//! The final rack page rewards using two systems together without changing global balance.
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
fn lane(r: &Run, s: &Swing, at: Point, dir: Point) -> bool {
    inside(
        p(r),
        dir,
        at,
        s.id.spec().inner,
        s.id.spec().outer,
        s.id.spec().cone,
    ) && line_clear(&r.layout.cover, p(r), at)
}
fn strike(r: &mut Run, s: &Swing, i: usize, amount: i16, kind: EventKind) -> bool {
    let hp = r.enemies[i].hp;
    r.damage(i, amount);
    if r.enemies[i].hp < hp {
        if r.enemies[i].hp > 0
            && let Some(stamp) = s.pair
        {
            r.pair_event(stamp, kind, Some(i));
        }
        true
    } else {
        false
    }
}
pub(super) fn active(r: &mut Run, s: &mut Swing, t: u8) -> bool {
    if !(72..=79).contains(&(s.id as u16)) {
        return false;
    }
    if t > 0 {
        return true;
    }
    let dir = if s.id == LongBell {
        (-s.aim.0, -s.aim.1)
    } else {
        s.aim
    };
    let mut v: Vec<_> = (0..r.enemies.len())
        .filter(|&i| r.enemies[i].hp > 0 && lane(r, s, q(r, i), dir))
        .collect();
    v.sort_unstable_by(|&a, &b| {
        d(p(r), q(r, a))
            .total_cmp(&d(p(r), q(r, b)))
            .then_with(|| a.cmp(&b))
    });
    let first = v.first().copied();
    match s.id {
        ClockLoom => {
            let mut ready = v
                .iter()
                .copied()
                .filter(|&i| !guardian(r.enemies[i].kind) && r.enemies[i].windup > 0);
            if let (Some(a), Some(b)) = (ready.next(), ready.next()) {
                let (fast, slow) = if r.enemies[a].windup <= r.enemies[b].windup {
                    (a, b)
                } else {
                    (b, a)
                };
                let delay = (r.enemies[slow].windup - r.enemies[fast].windup).min(6);
                if delay > 0 && strike(r, s, fast, 2, EventKind::TempoHit) && r.enemies[fast].hp > 0
                {
                    r.enemies[fast].windup += delay;
                }
            } else if let Some(i) = first {
                strike(r, s, i, 1, EventKind::Hit);
            }
        }
        EmberWick => {
            if let Some(a) = first {
                let at = q(r, a);
                let dest = (0..r.enemies.len())
                    .filter(|&b| {
                        r.enemies[b].hp > 0
                            && r.magic.can_relay_ember(a, b)
                            && d(at, q(r, b)) <= 22. * 22.
                            && line_clear(&r.layout.cover, at, q(r, b))
                    })
                    .min_by(|&a, &b| d(at, q(r, a)).total_cmp(&d(at, q(r, b))));
                if strike(
                    r,
                    s,
                    a,
                    2,
                    if dest.is_some() {
                        EventKind::LinkHit
                    } else {
                        EventKind::Hit
                    },
                ) && let Some(b) = dest
                {
                    r.magic.relay_ember(a, b);
                    let q = q(r, b);
                    r.effect(q.0, q.1, 10., 12, 4);
                }
            }
        }
        RelicGasket => {
            if let Some(i) = first {
                let hot = r.shot_cd >= 4;
                if strike(
                    r,
                    s,
                    i,
                    2,
                    if hot {
                        EventKind::TempoHit
                    } else {
                        EventKind::Hit
                    },
                ) && hot
                {
                    r.shot_cd = r.shot_cd.saturating_sub(7).max(1);
                }
            }
        }
        VentRail => {
            let a = p(r);
            let side = |x: f32| (x - a.0).signum();
            let vent = r.props.iter().find(|v| {
                v.kind == VENT
                    && !v.spent
                    && (1..=VENT_ACTIVE).contains(&v.fuse)
                    && (v.x - a.0).abs() >= 2.
                    && (v.x - a.0).abs() <= 12.
                    && (v.y - a.1).abs() <= 12.
                    && s.aim.0 * side(v.x) > 0.65
                    && line_clear(&r.layout.cover, a, (v.x, v.y))
            });
            if let Some(v) = vent {
                let vx = v.x;
                let mut b = a;
                for _ in 0..10 {
                    let mut next = b;
                    move_body(
                        &r.layout.cover,
                        &mut next.0,
                        &mut next.1,
                        s.aim.0 * 2.1,
                        s.aim.1 * 2.1,
                        PLAYER_R,
                    );
                    if d(next, b) < 0.15
                        || r.enemies.iter().any(|e| {
                            e.hp > 0 && d((e.x, e.y), next) < (e.radius() + PLAYER_R).powi(2)
                        })
                    {
                        break;
                    }
                    b = next;
                }
                if (b.0 - vx).signum() == side(vx) && (b.0 - vx).abs() >= 3. {
                    r.px = b.0;
                    r.py = b.1;
                    r.effect(vx, b.1, 10., 13, 2);
                }
            }
        }
        LongBell => {
            if let Some(i) = first {
                strike(r, s, i, 3, EventKind::TempoHit);
            }
        }
        WardScribe => {
            if let Some(i) = first {
                if r.magic.ward >= 13 && r.enemies[i].marked < 84 {
                    r.magic.ward -= 12;
                    r.enemies[i].marked = 84;
                    if let Some(stamp) = s.pair {
                        r.pair_event(stamp, EventKind::MarkApplied, Some(i));
                    }
                    let a = q(r, i);
                    r.effect(a.0, a.1, 9., 10, 2);
                } else {
                    strike(r, s, i, 1, EventKind::Hit);
                }
            }
        }
        PressureRule => {
            if let Some(i) = first {
                let at = q(r, i);
                let n = (-s.aim.1, s.aim.0);
                let tight = [-12., 12.]
                    .iter()
                    .all(|k| blocked(&r.layout.cover, at.0 + n.0 * k, at.1 + n.1 * k, 1.5));
                let rushed = r.enemies[i].lunge > 0 && !guardian(r.enemies[i].kind) && tight;
                if strike(
                    r,
                    s,
                    i,
                    if rushed { 4 } else { 2 },
                    if rushed {
                        EventKind::TempoHit
                    } else {
                        EventKind::Hit
                    },
                ) && rushed
                {
                    r.enemies[i].lunge = 0;
                    r.enemies[i].recovery = r.enemies[i].recovery.max(17);
                }
            }
        }
        ScrapFuse => {
            if let Some(i) = first {
                let at = q(r, i);
                if strike(r, s, i, 3, EventKind::Hit) && r.enemies[i].hp <= 0 {
                    if let Some(v) = r
                        .props
                        .iter_mut()
                        .filter(|v| {
                            v.kind != VENT
                                && !v.spent
                                && v.fuse >= 10
                                && d(at, (v.x, v.y)) <= 25. * 25.
                                && line_clear(&r.layout.cover, at, (v.x, v.y))
                        })
                        .min_by(|a, b| d(at, (a.x, a.y)).total_cmp(&d(at, (b.x, b.y))))
                    {
                        v.fuse -= 4;
                    }
                }
            }
        }
        _ => unreachable!(),
    };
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
    fn spell(r: &mut Run, fx: Effect) {
        let id = SPELLS
            .iter()
            .position(|s| s.primary == fx && s.secondary == Effect::None)
            .or_else(|| SPELLS.iter().position(|s| s.primary == fx))
            .unwrap();
        r.set_spellbook([Some(id as u16), None, None, None, None]);
        r.step(Input {
            ax: 1,
            spell: Some(0),
            ..Default::default()
        });
        r.stamina = STAMINA;
    }
    #[test]
    fn clock_loom_delays_only_faster_unfinished_enemy_tell() {
        let mut r = lab(ClockLoom);
        r.enemies.extend([e(199., 125.), e(205., 130.)]);
        r.step(Input {
            ax: 1,
            fire: true,
            ..Default::default()
        });
        tick(&mut r, usize::from(ClockLoom.spec().windup - 1));
        r.enemies[1].windup = 6;
        r.enemies[2].windup = 12;
        tick(&mut r, 1);
        assert_eq!((r.enemies[1].windup, r.enemies[2].windup), (11, 11));
        assert_eq!((r.enemies[1].hp, r.enemies[2].hp), (38, 40));
    }
    #[test]
    fn ember_relay_moves_existing_book_burn_without_copying_it() {
        let mut r = lab(EmberWick);
        r.enemies.extend([e(200., 125.), e(335., 185.)]);
        spell(&mut r, Effect::Burn);
        assert!(r.magic.can_relay_ember(1, 2));
        r.enemies[2].x = 201.;
        r.enemies[2].y = 142.;
        swing(&mut r, EmberWick);
        assert!(!r.magic.can_relay_ember(1, 2));
        assert!(r.magic.can_relay_ember(2, 1));
    }
    #[test]
    fn gasket_reduces_real_ranged_cooldown_only_after_landed_melee() {
        fn duel(with_target: bool) -> (u16, u16) {
            let mut r = lab(RelicGasket);
            r.melee_active = false;
            r.gun_ids[0] = GUNS
                .iter()
                .enumerate()
                .max_by_key(|(_, g)| g.cooldown)
                .unwrap()
                .0 as u16;
            r.step(Input {
                ay: -1,
                fire: true,
                ..Default::default()
            });
            let prior = r.shot_cd;
            assert!(prior >= 20);
            if with_target {
                r.enemies.push(e(202., 125.));
            }
            r.step(Input {
                melee_toggle: true,
                ..Default::default()
            });
            swing(&mut r, RelicGasket);
            (prior, r.shot_cd)
        }
        let (a, b) = duel(true);
        let (c, d) = duel(false);
        assert_eq!(a, c);
        assert_eq!(b + 7, d);
    }
    #[test]
    fn vent_rail_crosses_only_active_open_vent_and_never_wall() {
        fn travel(fuse: u16, wall: bool) -> f32 {
            let mut r = lab(VentRail);
            r.props.push(Prop {
                x: 189.,
                y: 125.,
                kind: VENT,
                spent: false,
                fuse,
            });
            if wall {
                r.layout.cover.push(Rect {
                    x: 191,
                    y: 110,
                    w: 7,
                    h: 32,
                });
            }
            swing(&mut r, VentRail);
            r.px
        }
        assert!(travel(100, false) > 192.);
        assert_eq!(travel(180, false), 180.);
        assert_eq!(travel(100, true), 180.);
    }
    #[test]
    fn bell_hits_rear_not_front_and_pose_telegraphs_rear() {
        let mut r = lab(LongBell);
        r.enemies.extend([e(201., 125.), e(159., 125.)]);
        r.step(Input {
            ax: 1,
            fire: true,
            ..Default::default()
        });
        assert_eq!(r.melee.pose().unwrap().aim, (-1., -0.));
        tick(&mut r, usize::from(LongBell.spec().windup));
        assert_eq!((r.enemies[1].hp, r.enemies[2].hp), (40, 37));
    }
    #[test]
    fn scribe_spends_exact_twelve_ward_ticks_for_a_real_enemy_mark() {
        let mut r = lab(WardScribe);
        r.enemies.push(e(202., 125.));
        spell(&mut r, Effect::Ward);
        let before = r.magic.ward;
        swing(&mut r, WardScribe);
        assert_eq!(
            r.magic.ward,
            before - (u16::from(WardScribe.spec().windup) + 1) - 12
        );
        assert!(r.enemies[1].marked >= 80);
        assert_eq!(r.enemies[1].hp, 40);
    }
    #[test]
    fn pressure_rule_stops_lunge_only_with_both_narrow_walls() {
        fn charge(wall: bool) -> (u8, i16) {
            let mut r = lab(PressureRule);
            r.enemies.push(e(201., 125.));
            r.step(Input {
                ax: 1,
                fire: true,
                ..Default::default()
            });
            tick(&mut r, usize::from(PressureRule.spec().windup - 1));
            if wall {
                for y in [109, 136] {
                    r.layout.cover.push(Rect {
                        x: 190,
                        y,
                        w: 29,
                        h: 6,
                    });
                }
            }
            r.enemies[1].lunge = 6;
            r.enemies[1].attack_dir = (-1., 0.);
            tick(&mut r, 1);
            (r.enemies[1].lunge, r.enemies[1].hp)
        }
        assert_eq!(charge(true), (0, 36));
        assert_eq!(charge(false), (5, 38));
    }
    #[test]
    fn scrap_fuse_shortens_one_real_active_countdown_only_after_kill() {
        fn strike_then_check(hp: i16) -> (u16, u16) {
            let mut r = lab(ScrapFuse);
            r.enemies.push(e(201., 125.));
            r.enemies[1].hp = hp;
            r.props.extend([
                Prop {
                    x: 210.,
                    y: 127.,
                    kind: 0,
                    spent: false,
                    fuse: 48,
                },
                Prop {
                    x: 213.,
                    y: 142.,
                    kind: 0,
                    spent: false,
                    fuse: 52,
                },
            ]);
            swing(&mut r, ScrapFuse);
            (r.props[0].fuse, r.props[1].fuse)
        }
        let (a, b) = strike_then_check(3);
        let (c, d) = strike_then_check(10);
        assert_eq!(a + 4, c);
        assert_eq!(b, d);
    }
}
