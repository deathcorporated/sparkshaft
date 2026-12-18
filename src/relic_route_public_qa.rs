// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use KeyCode::*;
use sparkshaft::{
    delve::bench_grid::BenchSource,
    delve_build::{CHIPS, Effect},
    delve_forge::Item,
};
fn key(a: &mut App, k: Option<KeyCode>) {
    let mut b = ButtonInput::default();
    if let Some(k) = k {
        b.press(k);
    }
    a.insert_resource(b);
    a.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_micros(16_667));
    a.update();
}
fn p(a: &App) -> &ArenaPlay {
    a.world().resource::<ArenaPlay>()
}
fn place(a: &mut App, n: usize) {
    let mut p = a.world_mut().resource_mut::<ArenaPlay>();
    (p.town.x, p.town.y) = (NPCS[n].x as f32, NPCS[n].y as f32);
    p.town.dialog = None;
    p.town.near = Some(n);
}
fn cursor(a: &mut App, goal: usize) {
    use crate::slot_grid::Direction;
    use std::collections::{HashSet, VecDeque};
    let mut q = VecDeque::from([(p(a).run.bench_cursor, vec![])]);
    let mut seen = HashSet::new();
    let path = loop {
        let (i, s) = q.pop_front().expect("bench keyboard path");
        if !seen.insert(i) {
            continue;
        }
        if i == goal {
            break s;
        }
        for (d, k) in [
            (Direction::Down, ArrowDown),
            (Direction::Up, ArrowUp),
            (Direction::Left, ArrowLeft),
            (Direction::Right, ArrowRight),
        ] {
            let j = delve_paint::bench_grid_paint::navigate(i, d);
            if i != j {
                let mut s = s.clone();
                s.push(k);
                q.push_back((j, s));
            }
        }
    };
    for k in path {
        key(a, Some(k));
    }
    key(a, Some(Enter));
}
#[test]
fn first_contracts_supply_account_materials_and_workshop_equips_separate_run_loot() {
    let mut a = App::new();
    a.init_resource::<Time>()
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(load_play(&[], None).unwrap())
        .add_systems(Update, update);
    key(&mut a, Some(Enter));
    for (step, id) in [Digit1, Digit2, Digit3, Digit4, Digit6, Digit1]
        .into_iter()
        .enumerate()
    {
        place(&mut a, 4);
        key(&mut a, Some(KeyF));
        assert_eq!(p(&a).town.dialog, Some(4));
        key(&mut a, Some(Enter));
        assert!(p(&a).town.contract_menu);
        key(&mut a, Some(id));
        let selected = p(&a).town.selected;
        assert_eq!(
            p(&a).town.master.contract_relics_claimed(selected),
            step == 5
        );
        if matches!(step, 0 | 4 | 5) {
            capture(&a, &format!("contract-card-{step}"));
        }
        key(&mut a, Some(Enter));
        assert!(p(&a).run.contract.is_some() && !p(&a).home);
        // The arena still performs its normal clear/payout; the fixture skips aiming.
        for i in &mut a.world_mut().resource_mut::<ArenaPlay>().run.enemies {
            i.hp = 0;
        }
        key(&mut a, None);
        assert_eq!(p(&a).run.mode, Mode::Won);
        let mut want = [0; 4];
        if step < 4 {
            want[..step + 1].fill(1);
        } else {
            want.fill(2);
        }
        assert_eq!(p(&a).town.master.relics, want);
        key(&mut a, Some(Enter));
        assert!(p(&a).home);
        assert!(p(&a).town.master.contract_relics_claimed(selected));
        let expected = [
            "ПОЛУЧЕН СИНИЙ ОСКОЛОК. ГРИГ: F, G.",
            "ПОЛУЧЕНА СТАРАЯ ЗАВОДЬ. ГРИГ: F, G.",
            "ПОЛУЧЕНО МЕДНОЕ ЗЕРНО. ГРИГ: F, G.",
            "ПОЛУЧЕНО ЯДРО СТРАЖА. ГРИГ: F, G.",
            "ПОЛУЧЕНЫ РЕЛИКВИИ СВЕРХКРАФТА. ГРИГ: F, G.",
            "КОНТРАКТ ПОВТОРЁН. НАГРАДА УЖЕ ПОЛУЧЕНА.",
        ][step];
        assert_eq!(p(&a).town.message, Some(expected));
        assert!(p(&a).contract_relic_receipt.is_none());
        if step == 0 {
            capture(&a, "contract-paid");
        }
    }
    place(&mut a, 2);
    key(&mut a, Some(KeyF));
    key(&mut a, Some(KeyG));
    assert!(p(&a).town.master_shop);
    assert_eq!(p(&a).town.master.relics, [2; 4]);
    key(&mut a, Some(Enter));
    assert!(p(&a).town.master.bought(0));
    {
        let mut p = a.world_mut().resource_mut::<ArenaPlay>();
        p.home = false;
        p.run = Run::new();
        let seed = (1..500)
            .find(|&s| {
                p.run.resume_seeded(1, 1, 1, s);
                p.run.mode == Mode::Fight && !p.run.enemies.is_empty()
            })
            .unwrap();
        p.run.resume_seeded(1, 1, 1, seed);
        enter_run(&mut p, TownAction::Resume, false);
        for e in &mut p.run.enemies {
            e.hp = 0;
        }
    }
    key(&mut a, None);
    assert_eq!(
        p(&a)
            .run
            .bench_source_relic(BenchSource::Relic(Item::RingEtching)),
        Some(Item::RingEtching)
    );
    assert_eq!(p(&a).town.master.relics, [2; 4]);
    {
        let mut p = a.world_mut().resource_mut::<ArenaPlay>();
        let stock = p.town.master.clone();
        p.run.resume_seeded(17, 0, 1, 13);
        (p.run.px, p.run.py) = p.run.bench_spot();
        p.run.master_stock = stock;
        for (dep, fx) in [
            (1, Effect::Bounce),
            (2, Effect::Pulse),
            (3, Effect::Chain),
            (7, Effect::Mark),
        ] {
            let i = CHIPS
                .iter()
                .position(|c| c.effect == fx && c.tier == 1)
                .unwrap();
            assert!(p.run.build.take(i, dep));
        }
    }
    key(&mut a, Some(KeyF));
    assert!(p(&a).run.bench_ui);
    cursor(&mut a, 7);
    cursor(&mut a, 10);
    assert_eq!(p(&a).run.bench_preview().unwrap().gun.relics, 1);
    cursor(&mut a, 3);
    assert_eq!(p(&a).run.active_gun().unwrap().relics, 1);
    assert_eq!(p(&a).run.fusion.remaining(), 2);
    assert_eq!(p(&a).town.master.relics, [2; 4]);
    cursor(&mut a, 6);
    assert!(p(&a).run.master_menu);
    let build = p(&a).run.build.owned;
    key(&mut a, Some(Enter));
    assert_eq!(p(&a).run.fusion.remaining(), 1);
    assert_eq!(p(&a).run.active_gun().unwrap().relics, 1);
    assert_eq!(p(&a).town.master.relics, [1; 4]);
    assert_eq!(p(&a).run.build.owned, build);
}

fn capture(a: &App, name: &str) {
    if let Some(dir) = std::env::var_os("SPARK_RELIC_FRAME_DIR") {
        let mut out = vec![0; crate::hi_canvas::WIDTH * crate::hi_canvas::HEIGHT * 4];
        crate::town_paint::paint(&mut out, &p(a).town);
        std::fs::write(PathBuf::from(dir).join(format!("{name}.rgba")), out).unwrap();
    }
}

#[test]
fn capped_existing_inventory_does_not_show_a_new_relic_receipt() {
    let mut p = load_play(&[], None).unwrap();
    p.run = Run::from_contract(0).unwrap();
    p.run.mode = Mode::Won;
    p.town.master.relics = [3; 4];
    assert!(reward_after_tick(&mut p, Mode::Fight));
    assert!(p.town.master.contract_relics_claimed(0));
    assert!(p.payout);
    assert_eq!(p.town.master.relics, [3; 4]);
    assert_eq!(p.contract_relic_receipt, None);
}
