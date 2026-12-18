// SPDX-License-Identifier: GPL-3.0-only
// Exhaustive plan coverage; real contact effects are verified in universal_pair_0141_qa.
use super::*;
use crate::{
    delve_build::{Effect as Mod, RANKS},
    synergy::{FollowTarget, candidates},
};
fn put(r: &mut Run, units: [WeaponUnit; 2], mark_relic_mask: u8) {
    for (arm, unit) in units.into_iter().enumerate() {
        match unit {
            WeaponUnit::Ranged(id) => {
                let physical = r.fusion.slots[arm]
                    .as_mut()
                    .expect("two distinct starter chassis");
                r.gun_ids[physical.weapon.index()] = id;
                physical.relics = if mark_relic_mask & (1 << arm) != 0 {
                    2
                } else {
                    0
                };
            }
            WeaponUnit::Melee(id) => {
                if arm == 0 {
                    r.melee_loadout = Some(id);
                } else {
                    r.melee_secondary = Some(id);
                }
            }
        }
    }
}
#[test]
fn all_real_catalogue_pairs_both_orders_without_mark_each_arm_mark_and_shared_module() {
    let count = GUNS.len();
    let melee_count = MeleeId::ALL.len();
    let all: Vec<_> = (0..count)
        .map(|id| WeaponUnit::Ranged(id as GunId))
        .chain(MeleeId::ALL.into_iter().map(WeaponUnit::Melee))
        .collect();
    let mut audited = 0usize;
    for (i, &first) in all.iter().enumerate() {
        for &second in &all[i + 1..] {
            for pair in [[first, second], [second, first]] {
                for (mask, global_mark) in
                    [(0, false), (1, false), (2, false), (3, false), (0, true)]
                {
                    let mut r = Run::new();
                    if global_mark {
                        r.build.owned[Mod::Mark as usize * RANKS] = true;
                    }
                    r.set_pair_unlocked(true);
                    put(&mut r, pair, mask);
                    r.select_weapon_pair(pair)
                        .unwrap_or_else(|e| panic!("{pair:?}, Mark mask={mask}: {e:?}"));
                    assert_eq!(r.selected_weapon_pair(), Some(pair));
                    let p = r.plan_in_run(pair).unwrap();
                    for (lead, role) in [(0, Role::Lead), (1, Role::Partner)] {
                        let a = profile(pair[lead]).unwrap().traits;
                        let b = profile(pair[1 - lead]).unwrap().traits;
                        let mark_here = global_mark
                            || match pair[lead] {
                                WeaponUnit::Ranged(id) => {
                                    mask & (1 << lead) != 0
                                        || GUNS[usize::from(id)]
                                            .pattern
                                            .iter()
                                            .any(|ray| ray.motion == Motion::RecoveryMark)
                                }
                                _ => false,
                            };
                        let special = candidates(a.class, b.class).iter().copied().find(|rule| {
                            a.verbs.contains(rule.opener)
                                && b.verbs.contains(rule.partner)
                                && (rule.trigger != EventKind::MarkApplied || mark_here)
                        });
                        let actual = p
                            .ready(role)
                            .expect("fallback if the direction has no available specialized rule");
                        if let Some(expected) = special {
                            assert_eq!(
                                actual, expected,
                                "{pair:?} {role:?} mask {mask} module {global_mark}"
                            );
                        } else {
                            assert_eq!(
                                (actual.trigger, actual.target),
                                (EventKind::Hit, FollowTarget::Same)
                            );
                            let expected = match (a.class, b.class) {
                                (WeaponClass::Ranged, WeaponClass::Ranged) => {
                                    Effect::Echo { damage: 1 }
                                }
                                (WeaponClass::Melee, WeaponClass::Melee) => {
                                    Effect::Brace { ticks: 10 }
                                }
                                (WeaponClass::Melee, WeaponClass::Ranged) => {
                                    Effect::Stagger { ticks: 8 }
                                }
                                (WeaponClass::Ranged, WeaponClass::Melee) => {
                                    Effect::Recharge { amount: 10 }
                                }
                            };
                            assert_eq!(actual.effect, expected);
                        }
                        audited += 1;
                    }
                }
            }
        }
    }
    assert_eq!(audited, 10 * all.len() * all.len().saturating_sub(1));
    eprintln!(
        "{} ranged + {} melee = {} ordered real pairs; {audited} directional Mark/equipment checks",
        count,
        melee_count,
        all.len() * all.len().saturating_sub(1)
    );
}
