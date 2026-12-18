// SPDX-License-Identifier: GPL-3.0-only
// Only the production simulation issues hits and a real second weapon proc.
use super::*;
use crate::{delve::{Enemy, Input, Mode}, delve_build::{Effect as Mod, RANKS}, delve_layout::Rect};
use MeleeId::*;
use WeaponUnit::*;

fn arena(pair: [WeaponUnit; 2]) -> Run {
    let mut r = Run::new();
    r.mode = Mode::Fight;
    (r.px, r.py) = (170., 116.);
    r.auto_aim = false;
    r.layout.cover.clear();
    r.props.clear();
    r.enemies = vec![Enemy {
        x: 194., y: 116., kind: 0, hp: 100, max_hp: 100,
        attack_dir: (0.,0.), windup: 400, recovery: 0, marked: 0, cooldown: 0, lunge: 0,
    }];
    let melee: Vec<_> = pair.into_iter().filter_map(|u| match u { Melee(id) => Some(id), _ => None }).collect();
    r.melee_loadout = melee.first().copied();
    r.melee_secondary = melee.get(1).copied();
    r.set_pair_unlocked(true);
    r.select_weapon_pair(pair).unwrap();
    r
}
fn steps(r: &mut Run, ticks: usize) {
    for _ in 0..ticks { r.step(Input::default()); }
}
fn fire(r: &mut Run) {
    r.step(Input { ax: 1, fire: true, ..Input::default() });
}
fn switch(r: &mut Run, toggle: bool) {
    r.step(Input { melee_toggle: toggle, weapon_shift: i8::from(!toggle), ..Input::default() });
}
fn start(r: &mut Run, melee: bool) {
    if melee { switch(r, true); }
    assert_eq!(r.weapon_pair_pending(), None);
    assert_eq!(r.weapon_pair_receipt(), None);
    fire(r);
    steps(r, 8);
    assert!(r.enemies[0].hp < 100);
    assert!(r.weapon_pair_pending().is_some());
    assert_eq!(r.weapon_pair_receipt(), None);
}
fn finish(r: &mut Run, mixed: bool, want: Effect) {
    switch(r, mixed);
    steps(r, 20);
    assert_eq!(r.weapon_pair_receipt(), None, "weapon switching alone cannot proc");
    fire(r);
    steps(r, 23);
    let gotten = r.weapon_pair_receipt().unwrap_or_else(|| panic!("expected {want:?}; role {:?}, pending {:?}, HP {}, stamina {}, atk {}", r.active_melee_tool(), r.weapon_pair_pending(), r.enemies[0].hp, r.stamina, r.attack_count));
    assert_eq!(gotten.proc.effect, want);
    assert_eq!(gotten.proc.target, 0);
    assert!(r.enemies[0].hp > 0);
    assert!(r.weapon_pair_cooldown() > 0);
}
#[test]
fn universal_all_three_equipment_combinations_and_both_mixed_directions() {
    let mut r = arena([Ranged(0), Ranged(1)]);
    start(&mut r, false);
    finish(&mut r, false, Effect::Echo { damage: 1 });
    let mut r = arena([Melee(RushDrill), Melee(Flywheel)]);
    start(&mut r, true);
    finish(&mut r, false, Effect::Brace { ticks: 10 });
    let mut r = arena([Melee(RushDrill), Ranged(0)]);
    start(&mut r, true);
    finish(&mut r, true, Effect::Stagger { ticks: 8 });
    let mut r = arena([Ranged(0), Melee(RushDrill)]);
    start(&mut r, false);
    finish(&mut r, true, Effect::Recharge { amount: 10 });
}
#[test]
fn fallback_cannot_use_another_target_a_corpse_or_cover_and_available_mark_is_stronger() {
    // At default module counts this pair has only fallback in its lead direction.
    let mut via_cover = arena([Ranged(0), Melee(RushDrill)]);
    via_cover.layout.cover = vec![Rect{x:180,y:101,w:6,h:39}];
    fire(&mut via_cover);
    steps(&mut via_cover, 8);
    assert_eq!(via_cover.weapon_pair_pending(),None);
    assert_eq!(via_cover.weapon_pair_receipt(),None);

    let mut lethal = arena([Ranged(0), Melee(RushDrill)]);
    lethal.enemies[0].hp = 1;
    fire(&mut lethal);
    steps(&mut lethal, 8);
    assert_eq!(lethal.weapon_pair_pending(),None);
    assert_eq!(lethal.weapon_pair_receipt(),None);

    let mut new_target = arena([Ranged(0), Melee(RushDrill)]);
    start(&mut new_target, false);
    new_target.enemies[0].y = 190.;
    new_target.enemies.push(arena([Ranged(0), Melee(RushDrill)]).enemies.remove(0));
    switch(&mut new_target, true);
    steps(&mut new_target, 8);
    fire(&mut new_target);
    steps(&mut new_target, 8);
    assert!(new_target.enemies[1].hp < 100);
    assert_eq!(new_target.weapon_pair_receipt(),None);

    let mut specialized = arena([Ranged(0), Melee(RushDrill)]);
    specialized.build.owned[Mod::Mark as usize * RANKS] = true;
    specialized.select_weapon_pair([Ranged(0), Melee(RushDrill)]).unwrap();
    start(&mut specialized, false);
    assert!(specialized.enemies[0].marked > 0);
    finish(&mut specialized, true, Effect::Cut { bonus: 3 });
}
