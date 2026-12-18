// SPDX-License-Identifier: GPL-3.0-only
//! One apparatus reacts to genuine arena state, and may react only once.
use super::*;
#[path = "melee_wave_h.rs"]
mod melee_wave_h;
#[derive(Debug)]
pub(super) enum Watch {
    Extra(melee_wave_h::Extra),
    Mana([u16; 5]),
    Gear(u32),
    Hurt(u8),
    Needle([bool; MAX_TRACK]),
    Echo(Option<usize>),
    Dash(bool, bool),
    Pair(Option<u64>),
    Kills(u32),
}
pub(super) fn opts(id: MeleeId) -> (f32, u16, f32) {
    match id {
        ManaDynamo => (11., 124, 22.),
        GearLedger => (7., 121, 27.),
        AfterglowClamp => (0., 106, 27.),
        FalseNeedle => (16., 119, 25.),
        AftershockProbe => (16., 113, 27.),
        DashDynamo => (25., 120, 14.),
        PairTribunal => (13., 159, 30.),
        KillAbacus => (12., 144, 28.),
        _ => melee_wave_h::opts(id),
    }
}
impl Watch {
    pub(super) fn observe(r: &Run, id: MeleeId, at: Point, rad: f32) -> Option<Self> {
        Some(match id {
            ManaDynamo => Self::Mana(r.spell_cooldown),
            GearLedger => Self::Gear(r.attack_count),
            AfterglowClamp => Self::Hurt(r.hp),
            FalseNeedle => {
                let mut w = [false; MAX_TRACK];
                for (w, e) in w.iter_mut().zip(&r.enemies) {
                    *w = e.windup > 0;
                }
                Self::Needle(w)
            }
            AftershockProbe => Self::Echo(
                r.props
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| {
                        p.kind != VENT
                            && !p.spent
                            && p.fuse > 0
                            && d(at, (p.x, p.y)) <= rad * rad
                            && line_clear(&r.layout.cover, at, (p.x, p.y))
                    })
                    .min_by(|(_, a), (_, b)| d(at, (a.x, a.y)).total_cmp(&d(at, (b.x, b.y))))
                    .map(|(i, _)| i),
            ),
            DashDynamo => Self::Dash(r.dodge > 0, false),
            PairTribunal => Self::Pair(r.weapon_pair_receipt().map(|p| p.tick)),
            KillAbacus => Self::Kills(r.kills),
            _ => Self::Extra(melee_wave_h::Extra::observe(r, id, at, rad)?),
        })
    }
}
fn push(r: &mut Run, n: usize, at: Point, power: f32) -> bool {
    let e = &mut r.enemies[n];
    let before = (e.x, e.y);
    if guardian(e.kind) || d(before, at) < 1. {
        return false;
    }
    let radius = e.radius();
    let dir = unit(e.x - at.0, e.y - at.1);
    move_body(
        &r.layout.cover,
        &mut e.x,
        &mut e.y,
        dir.0 * power,
        dir.1 * power,
        radius,
    );
    d(before, (e.x, e.y)) > 0.25
}
fn pulse(r: &mut Run, f: &Fixture, at: Point, rad: f32, inner: f32, amount: i16, kind: EventKind) {
    let ids: Vec<_> = (0..r.enemies.len())
        .filter(|&i| live(r, i, at, rad) && d(q(r, i), at) >= inner * inner)
        .take(7)
        .collect();
    let mut stamp = f.stamp;
    for i in ids {
        if hit(r, stamp, i, amount, kind) {
            stamp = None;
        }
    }
    r.effect(at.0, at.1, rad, 14, 2);
}
pub(super) fn advance(r: &mut Run, f: &mut Fixture) -> bool {
    let Some(mut watch) = f.watcher.take() else {
        return true;
    };
    let FieldView {
        at, dir, radius, ..
    } = f.view;
    let near = |r: &Run| d(at, p(r)) <= radius * radius && line_clear(&r.layout.cover, at, p(r));
    let done = match &mut watch {
        Watch::Extra(extra) => extra.advance(r, f),
        Watch::Mana(old) => {
            let cast = old.iter().zip(r.spell_cooldown).any(|(&b, a)| a > b);
            *old = r.spell_cooldown;
            if cast && near(r) {
                let n = r.shots.len();
                for delta in [-0.25, 0., 0.25] {
                    r.friendly(at.0, at.1, rotate(dir, delta), stats(), true, false, 0);
                }
                for b in &mut r.shots[n..] {
                    b.damage = 1;
                    b.pair = None;
                }
                true
            } else {
                false
            }
        }
        Watch::Gear(old) => {
            let fresh = r.attack_count > *old && !r.melee_active;
            *old = r.attack_count;
            if fresh && near(r) {
                pulse(r, f, at, radius, 0., 2, EventKind::LinkHit);
                true
            } else {
                false
            }
        }
        Watch::Hurt(old) => {
            let hurt = r.hp < *old;
            *old = r.hp;
            if hurt && near(r) {
                let source = p(r);
                let ids: Vec<_> = (0..r.enemies.len())
                    .filter(|&i| live(r, i, source, radius))
                    .take(6)
                    .collect();
                let mut moved = None;
                for i in ids {
                    if push(r, i, source, 8.) {
                        moved.get_or_insert(i);
                    }
                }
                if let Some(stamp) = f.stamp
                    && let Some(n) = moved
                {
                    r.pair_event(stamp, EventKind::Pushed, Some(n));
                }
                r.effect(source.0, source.1, radius, 14, 2);
                true
            } else {
                false
            }
        }
        Watch::Needle(old) => {
            let mut turned = false;
            for (i, was) in old.iter_mut().enumerate().take(r.enemies.len()) {
                let e = &r.enemies[i];
                let fresh = e.windup > 0 && !*was;
                *was = e.windup > 0;
                let mob = crate::bestiary::mob(e.kind);
                let directional =
                    mob.is_none_or(|m| m.brain != 4 && !(m.trick == 0 && e.windup > 10));
                if !turned
                    && fresh
                    && directional
                    && !guardian(e.kind)
                    && live(r, i, at, radius)
                    && d(q(r, i), at) > 9.
                    && d(p(r), at) >= 49.
                {
                    let e = &mut r.enemies[i];
                    e.attack_dir = if mob.is_some_and(|m| m.brain == 7) {
                        (at.0 - e.x, at.1 - e.y)
                    } else {
                        unit(at.0 - e.x, at.1 - e.y)
                    };
                    turned = true;
                }
            }
            turned
        }
        Watch::Echo(old) => {
            if let Some(i) = *old
                && let Some(prop) = r.props.get(i)
                && prop.kind != VENT
                && prop.spent
                && prop.fuse == 0
            {
                pulse(r, f, (prop.x, prop.y), 20., 0., 2, EventKind::TempoHit);
                true
            } else {
                old.is_none()
            }
        }
        Watch::Dash(was, started) => {
            let active = r.dodge > 0;
            *started |= active && !*was;
            let ended = *started && *was && !active;
            *was = active;
            if ended && near(r) {
                r.stamina = (r.stamina + 9.).min(STAMINA);
                r.effect(at.0, at.1, radius, 14, 2);
                true
            } else {
                if ended {
                    *started = false;
                }
                false
            }
        }
        Watch::Pair(old) => {
            let receipt = r.weapon_pair_receipt();
            let now = receipt.map(|p| p.tick);
            let fresh = now.is_some() && now != *old;
            *old = now;
            if fresh && let Some(receipt) = receipt {
                let target = Some(receipt.proc.target as usize);
                if let Some(n) = (0..r.enemies.len()).find(|&i| {
                    Some(i) != target && live(r, i, at, radius) && !guardian(r.enemies[i].kind)
                }) {
                    push(r, n, at, 11.);
                }
                true
            } else {
                false
            }
        }
        Watch::Kills(old) => {
            if r.kills.saturating_sub(*old) >= 2 {
                pulse(r, f, at, radius, 12., 3, EventKind::TempoHit);
                true
            } else {
                false
            }
        }
    };
    if !done {
        f.watcher = Some(watch);
    }
    done
}
#[cfg(test)]
mod tests {
    use super::super::super::weapon_profiles::WeaponUnit;
    use super::super::tests::{deploy, e, lab, tick};
    use super::*;

    #[test]
    fn dynamo_requires_paid_spell_and_releases_exactly_three_low_damage_needles() {
        let mut r = lab(ManaDynamo);
        deploy(&mut r, ManaDynamo);
        r.step(Input {
            spell: Some(0),
            ..Default::default()
        });
        assert!(r.shots.is_empty());
        r.spells_unlocked = 1;
        r.step(Input {
            spell: Some(0),
            ..Default::default()
        });
        assert_eq!(
            r.shots
                .iter()
                .filter(|s| !s.hostile && s.damage == 1)
                .count(),
            3
        );
        assert!(r.spell_cooldown[0] > 0);
        assert!(r.melee_wave_f_field().is_none());
        tick(&mut r, 2);
        assert_eq!(r.shots.len(), 3);
    }
    #[test]
    fn ledger_only_acts_on_ranged_fire() {
        let mut r = lab(GearLedger);
        r.enemies.push(e(199., 125.));
        deploy(&mut r, GearLedger);
        tick(&mut r, 20);
        assert_eq!(r.enemies[1].hp, 40);
        r.step(Input {
            melee_toggle: true,
            ..Default::default()
        });
        r.step(Input {
            fire: true,
            ay: 1,
            ..Default::default()
        });
        tick(&mut r, 1);
        assert_eq!(r.enemies[1].hp, 38);
        assert!(r.melee_wave_f_field().is_none());
    }
    #[test]
    fn clamp_ignores_guarded_hit_then_pushes_without_refunding_hp() {
        let mut r = lab(AfterglowClamp);
        r.enemies.push(e(199., 125.));
        deploy(&mut r, AfterglowClamp);
        r.hero_guard_ready = true;
        let hp = r.hp;
        r.hurt();
        tick(&mut r, 1);
        assert_eq!(r.hp, hp);
        assert_eq!(r.enemies[1].x, 199.);
        r.invuln = 0;
        r.hurt();
        tick(&mut r, 1);
        assert!(r.hp < hp);
        assert!(r.enemies[1].x > 204.);
        assert!(r.melee_wave_f_field().is_none());
    }
    #[test]
    fn needle_turns_new_aim_without_restarting_enemy_tell() {
        let mut r = lab(FalseNeedle);
        r.enemies.push(e(202., 140.));
        deploy(&mut r, FalseNeedle);
        r.enemies[1].windup = 21;
        r.enemies[1].attack_dir = unit(-22., -15.);
        tick(&mut r, 1);
        assert_eq!(r.enemies[1].windup, 20);
        assert_eq!(r.enemies[1].attack_dir, unit(-6., -15.));
        assert!(r.melee_wave_f_field().is_none());
    }
    #[test]
    fn probe_waits_for_normal_valve_fuse_then_hits_once() {
        let mut r = lab(AftershockProbe);
        r.enemies.push(e(210., 125.));
        r.props.push(Prop {
            x: 199.,
            y: 125.,
            kind: 1,
            fuse: 29,
            spent: false,
        });
        deploy(&mut r, AftershockProbe);
        assert_eq!(r.enemies[1].hp, 40);
        tick(&mut r, 22);
        assert!(r.props[0].spent);
        assert_eq!(r.enemies[1].hp, 38);
        assert!(r.melee_wave_f_field().is_none());
    }
    #[test]
    fn dash_anchor_refunds_only_at_end_of_genuine_paid_dash() {
        let mut r = lab(DashDynamo);
        deploy(&mut r, DashDynamo);
        tick(&mut r, 25);
        r.px = 150.;
        let before = r.stamina;
        r.step(Input {
            dx: 1,
            dodge: true,
            ..Default::default()
        });
        assert!(r.dodge > 0);
        assert_eq!(r.stamina, before - 35.);
        tick(&mut r, 12);
        assert_eq!(r.dodge, 0);
        assert_eq!(r.stamina, before - 26.);
        assert!(r.melee_wave_f_field().is_none());
    }
    #[test]
    fn tribunal_listens_to_real_pair_receipt_not_arming_and_excludes_its_target() {
        let mut r = lab(PairTribunal);
        r.enemies.extend([e(205., 125.), e(208., 137.)]);
        r.set_pair_unlocked(true);
        let lead = WeaponUnit::Ranged(1);
        let follow = WeaponUnit::Ranged(0);
        r.select_weapon_pair([lead, follow]).unwrap();
        deploy(&mut r, PairTribunal);
        let a = r.pair_stamp(lead).unwrap();
        let b = r.pair_stamp(follow).unwrap();
        r.pair_event(a, EventKind::VolleyHit, Some(1));
        tick(&mut r, 1);
        assert_eq!(r.enemies[2].x, 208.);
        r.pair_event(b, EventKind::Hit, Some(1));
        assert_eq!(r.weapon_pair_receipt().unwrap().proc.target, 1);
        tick(&mut r, 1);
        assert_eq!(r.enemies[1].x, 205.);
        assert!(r.enemies[2].x > 209.);
        assert!(r.melee_wave_f_field().is_none());
    }
    #[test]
    fn abacus_counts_actual_enemy_deaths_then_hits_only_outer_ring() {
        let mut r = lab(KillAbacus);
        r.enemies
            .extend([e(320., 165.), e(214., 125.), e(192., 125.)]);
        deploy(&mut r, KillAbacus);
        r.damage(0, 80);
        tick(&mut r, 1);
        assert_eq!(r.enemies[2].hp, 40);
        r.damage(1, 80);
        tick(&mut r, 1);
        assert_eq!(r.enemies[2].hp, 37);
        assert_eq!(r.enemies[3].hp, 40);
        assert!(r.melee_wave_f_field().is_none());
    }
}
