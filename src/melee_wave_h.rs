// SPDX-License-Identifier: GPL-3.0-only
//! Eighth rack page: authored circuit breakers built on actual combat state.
use super::*;
type Living = [Option<i16>; MAX_TRACK];
#[derive(Debug)]
pub(in super::super) enum Extra {
    Ward {
        ward: u16,
        guard: bool,
        hp: u8,
        invuln: u16,
    },
    Swap {
        prior: Option<usize>,
        handoffs: u8,
    },
    Pierce,
    Fuse,
    Vent,
    Cover([u8; MAX_TRACK]),
    Impact,
    Crown(Living),
}
fn health_snapshot(r: &Run) -> Living {
    let mut hp = [None; MAX_TRACK];
    for (x, e) in hp.iter_mut().zip(&r.enemies) {
        *x = Some(e.hp);
    }
    hp
}
pub(super) fn opts(id: MeleeId) -> (f32, u16, f32) {
    match id {
        WardRoot => (0., 114, 25.),
        SwapCam => (10., 150, 34.),
        SpringJaw => (16., 117, 16.),
        FuseTong => (15., 98, 22.),
        VentLoom => (14., 108, 22.),
        CoverLatch => (0., 140, 60.),
        TwinForging => (9., 149, 31.),
        CrownCounter => (15., 133, 36.),
        _ => (0., 0, 0.),
    }
}
impl Extra {
    pub(super) fn observe(r: &Run, id: MeleeId, _at: Point, _radius: f32) -> Option<Self> {
        Some(match id {
            WardRoot => Self::Ward {
                ward: r.magic.ward,
                guard: r.hero_guard_ready,
                hp: r.hp,
                invuln: r.invuln,
            },
            SwapCam => Self::Swap {
                prior: None,
                handoffs: 0,
            },
            SpringJaw => Self::Pierce,
            FuseTong => Self::Fuse,
            VentLoom => Self::Vent,
            CoverLatch => Self::Cover([0; MAX_TRACK]),
            TwinForging => Self::Impact,
            CrownCounter => Self::Crown(health_snapshot(r)),
            _ => return None,
        })
    }
    pub(super) fn advance(&mut self, r: &mut Run, f: &Fixture) -> bool {
        let FieldView { at, radius, .. } = f.view;
        let near = d(at, p(r)) <= radius * radius && line_clear(&r.layout.cover, at, p(r));
        match self {
            Self::Ward {
                ward,
                guard,
                hp,
                invuln,
            } => {
                let blocked_now = *hp == r.hp
                    && (22..=24).contains(&r.invuln)
                    && r.invuln > *invuln
                    && ((*ward >= 2 && r.magic.ward == 0) || (*guard && !r.hero_guard_ready));
                *ward = r.magic.ward;
                *guard = r.hero_guard_ready;
                *hp = r.hp;
                *invuln = r.invuln;
                if blocked_now && near {
                    pulse(r, f, p(r), radius, 0., 2, EventKind::TempoHit);
                    true
                } else {
                    false
                }
            }
            Self::Swap { prior, handoffs } => {
                if !r.melee_active {
                    let id = r.active_gun_id();
                    if Some(id) != *prior {
                        if prior.is_some() {
                            *handoffs += 1;
                        }
                        *prior = Some(id);
                    }
                }
                if *handoffs >= 2 && near {
                    if let Some(n) = (0..r.enemies.len())
                        .filter(|&i| live(r, i, at, radius))
                        .min_by(|&a, &b| d(at, q(r, a)).total_cmp(&d(at, q(r, b))))
                    {
                        r.enemies[n].marked = r.enemies[n].marked.max(74);
                        r.effect(r.enemies[n].x, r.enemies[n].y, 11., 14, 2);
                    }
                    true
                } else {
                    false
                }
            }
            Self::Pierce => {
                let bolt = r.shots.iter_mut().find(|b| {
                    !b.hostile
                        && b.bounced
                        && b.pierce < 5
                        && matches!(b.motion, Motion::Normal)
                        && d(at, (b.x, b.y)) <= radius * radius
                        && line_clear(&r.layout.cover, at, (b.x, b.y))
                });
                if let Some(b) = bolt {
                    b.pierce += 1;
                    true
                } else {
                    false
                }
            }
            Self::Fuse => {
                let victim = r
                    .props
                    .iter_mut()
                    .filter(|x| {
                        x.kind == 0
                            && !x.spent
                            && (1..=7).contains(&x.fuse)
                            && d(at, (x.x, x.y)) <= radius * radius
                            && line_clear(&r.layout.cover, at, (x.x, x.y))
                    })
                    .min_by_key(|x| x.fuse);
                if let Some(x) = victim {
                    // Mark it spent without any blast, so it cannot be ignited repeatedly.
                    x.spent = true;
                    x.fuse = 0;
                    let (x, y) = (x.x, x.y);
                    r.effect(x, y, 10., 14, 2);
                    true
                } else {
                    false
                }
            }
            Self::Vent => {
                let vent = r.props.iter().find(|x| {
                    x.kind == VENT
                        && !x.spent
                        && (1..=VENT_ACTIVE).contains(&x.fuse)
                        && d(at, (x.x, x.y)) <= radius * radius
                        && line_clear(&r.layout.cover, at, (x.x, x.y))
                });
                if let Some(v) = vent {
                    let projectile = r.shots.iter_mut().find(|b| {
                        !b.hostile
                            && matches!(b.motion, Motion::Normal)
                            && b.speed < 6.
                            && b.speed > 0.1
                            && d((v.x, v.y), (b.x, b.y)) <= 16. * 16.
                            && line_clear(&r.layout.cover, (v.x, v.y), (b.x, b.y))
                    });
                    if let Some(b) = projectile {
                        let dir = unit(b.vx, b.vy);
                        b.speed = (b.speed * 1.3).min(6.);
                        b.vx = dir.0 * b.speed;
                        b.vy = dir.1 * b.speed;
                        return true;
                    }
                }
                false
            }
            Self::Cover(seen) => {
                for (i, hidden) in seen.iter_mut().enumerate().take(r.enemies.len()) {
                    let target = q(r, i);
                    if r.enemies[i].hp <= 0
                        || guardian(r.enemies[i].kind)
                        || d(at, target) > radius * radius
                    {
                        *hidden = 0;
                        continue;
                    }
                    if !line_clear(&r.layout.cover, p(r), target) {
                        *hidden = hidden.saturating_add(1);
                        continue;
                    }
                    let reveal = *hidden >= 6;
                    *hidden = 0;
                    if reveal
                        && d(at, p(r)) < radius * radius
                        && r.enemies[i].windup == 0
                        && r.enemies[i].lunge == 0
                    {
                        r.enemies[i].recovery = r.enemies[i].recovery.max(20);
                        r.effect(target.0, target.1, 11., 14, 2);
                        return true;
                    }
                }
                false
            }
            Self::Impact => false, // resolved by the synchronous melee-impact scope
            Self::Crown(old) => {
                for (i, prior) in old.iter_mut().enumerate().take(r.enemies.len()) {
                    let e = &r.enemies[i];
                    let before = prior.replace(e.hp);
                    if guardian(e.kind)
                        && live(r, i, at, radius)
                        && near
                        && e.hp * 2 <= e.max_hp
                        && before.is_some_and(|b| b * 2 > e.max_hp)
                        && r.stamina < STAMINA - 1.
                    {
                        r.stamina = (r.stamina + 15.).min(STAMINA);
                        r.effect(at.0, at.1, radius, 16, 2);
                        return true;
                    }
                }
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::{deploy, e, lab, tick};
    use super::*;

    #[test]
    fn ward_root_only_reacts_to_absorption_not_quiet_expiry() {
        let mut r = lab(WardRoot);
        r.enemies.push(e(195., 125.));
        r.magic.ward = 60;
        deploy(&mut r, WardRoot);
        tick(&mut r, 3);
        assert_eq!(r.enemies[1].hp, 40);
        let hp = r.hp;
        r.hurt();
        assert_eq!(r.hp, hp);
        tick(&mut r, 1);
        assert_eq!(r.enemies[1].hp, 38);
        assert!(r.melee_wave_f_field().is_none());
    }
    #[test]
    fn swap_cam_requires_two_distinct_slot_changes() {
        let mut r = lab(SwapCam);
        r.enemies.push(e(202., 125.));
        deploy(&mut r, SwapCam);
        r.step(Input {
            melee_toggle: true,
            ..Default::default()
        });
        tick(&mut r, 2);
        r.step(Input {
            weapon_shift: 1,
            ..Default::default()
        });
        tick(&mut r, 1);
        assert_eq!(r.enemies[1].marked, 0);
        r.step(Input {
            weapon_shift: -1,
            ..Default::default()
        });
        tick(&mut r, 1);
        assert!(r.enemies[1].marked > 60);
        assert!(r.melee_wave_f_field().is_none());
    }
    #[test]
    fn spring_jaw_does_not_consume_unbounced_flight() {
        let mut r = lab(SpringJaw);
        deploy(&mut r, SpringJaw);
        r.friendly(197., 125., (0., 1.), stats(), true, false, 0);
        let orig = r.shots[0].pierce;
        tick(&mut r, 1);
        assert_eq!(r.shots[0].pierce, orig);
        r.shots[0].bounced = true;
        tick(&mut r, 1);
        assert_eq!(r.shots[0].pierce, orig + 1);
        assert!(r.melee_wave_f_field().is_none());
    }
    #[test]
    fn fuse_tong_disarms_a_real_countdown_without_damage() {
        let mut r = lab(FuseTong);
        r.props.push(Prop {
            x: 197.,
            y: 125.,
            kind: 0,
            spent: false,
            fuse: 25,
        });
        r.enemies.push(e(207., 125.));
        deploy(&mut r, FuseTong);
        assert!(!r.props[0].spent);
        tick(&mut r, 15);
        assert!(r.props[0].spent);
        assert_eq!(r.props[0].fuse, 0);
        assert_eq!(r.enemies[1].hp, 40);
        assert!(r.melee_wave_f_field().is_none());
    }
    #[test]
    fn vent_loom_requires_active_not_warning_steam_and_only_increases_one_bolt() {
        let mut r = lab(VentLoom);
        r.props.push(Prop {
            x: 194.,
            y: 125.,
            kind: VENT,
            spent: false,
            fuse: 180,
        });
        deploy(&mut r, VentLoom);
        for y in [122., 129.] {
            r.friendly(194., y, (0., 1.), stats(), true, false, 0);
        }
        let s = r.shots[0].speed;
        tick(&mut r, 1);
        assert_eq!(r.shots[0].speed, s);
        r.props[0].fuse = VENT_ACTIVE;
        tick(&mut r, 1);
        assert!(r.shots[0].speed > s);
        assert_eq!(r.shots[1].speed, s);
        assert!(r.melee_wave_f_field().is_none());
    }
    #[test]
    fn cover_latch_delays_only_after_six_frames_of_solid_occlusion() {
        let mut r = lab(CoverLatch);
        r.enemies.push(e(212., 125.));
        r.enemies[1].recovery = 0;
        r.layout.cover.push(Rect {
            x: 192,
            y: 109,
            w: 7,
            h: 30,
        });
        deploy(&mut r, CoverLatch);
        tick(&mut r, 8);
        assert_eq!(r.enemies[1].recovery, 0);
        r.px = 188.;
        r.py = 79.;
        tick(&mut r, 1);
        assert!(r.enemies[1].recovery >= 19);
        assert!(r.melee_wave_f_field().is_none());
    }
    #[test]
    fn twin_forging_does_not_mistake_other_damage_for_a_direct_melee_hit() {
        let mut r = lab(TwinForging);
        r.enemies.push(e(198., 125.));
        deploy(&mut r, TwinForging);
        r.damage(1, 1);
        tick(&mut r, 22);
        assert_eq!(r.enemies[1].hp, 39);
        assert!(r.melee_wave_f_field().is_some());
        r.melee_loadout = Some(MeleeId::RushDrill);
        r.step(Input {
            ax: 1,
            fire: true,
            ..Default::default()
        });
        tick(&mut r, usize::from(MeleeId::RushDrill.spec().windup));
        assert!(r.enemies[1].hp <= 34);
        assert!(r.melee_wave_f_field().is_none());
    }
    #[test]
    fn crown_counter_waits_for_a_real_half_health_transition_in_range() {
        let mut r = lab(CrownCounter);
        r.enemies.push(e(209., 125.));
        r.enemies[1].kind = 4;
        deploy(&mut r, CrownCounter);
        let s = r.stamina;
        r.damage(1, 18);
        tick(&mut r, 1);
        assert_eq!(r.stamina, s);
        r.damage(1, 4);
        tick(&mut r, 1);
        assert_eq!(r.stamina, (s + 15.).min(STAMINA));
        assert!(r.melee_wave_f_field().is_none());
    }
}
