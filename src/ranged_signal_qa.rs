// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use sparkshaft::delve::ranged_signal::{FIRST, LAST};

#[test]
fn actual_f_case_and_keyboard_workbench_expose_each_signal_model() {
    assert_actual_f_routes(FIRST, LAST);
}
#[test]
fn actual_f_routes_expose_each_threadwork_model_and_keep_existing_checkpoints() {
    use sparkshaft::delve::ranged_threadwork::{FIRST, LAST};
    assert_actual_f_routes(FIRST, LAST);
}
#[test]
fn actual_f_routes_expose_each_clearance_model_without_touching_profile_data() {
    use sparkshaft::delve::ranged_clearance::{FIRST, LAST};
    assert_actual_f_routes(FIRST, LAST);
}

fn assert_actual_f_routes(first: usize, last: usize) {
    let mut seeds = vec![None; last - first + 1];
    let mut missing = seeds.len();
    let mut scout = load_play(&[], None).unwrap();
    for seed in 1..150_000 {
        scout.run.resume_seeded(44, 0, 1, seed);
        if scout.run.has_case()
            && let CaseReward::Gun(id) = choose_cache_reward(&scout)
            && (first..=last).contains(&usize::from(id))
        {
            let slot = &mut seeds[usize::from(id) - first];
            if slot.replace(seed).is_none() {
                missing -= 1;
                if missing == 0 {
                    break;
                }
            }
        }
    }
    for id in first..=last {
        let home = Profile::new();
        let mut a = app(&home.0);
        {
            let mut p = a.world_mut().resource_mut::<ArenaPlay>();
            p.home = false;
            let found = (GUNS[id].unlock.max(42)..48).any(|depth| {
                (1..255).any(|seed| {
                    p.run.resume_seeded(depth - 1, 0, 1, seed);
                    p.run.forge_available() && p.run.mode == Mode::Fork
                })
            });
            assert!(found, "no reachable bench route for {id}");
            (p.run.px, p.run.py) = p.run.bench_spot();
        }
        key(&mut a, KeyF);
        assert!(p(&a).run.bench_ui);
        key(&mut a, Digit6);
        key(&mut a, Enter);
        assert!(p(&a).run.atelier);
        let rows = sparkshaft::blueprint_browser::ROWS;
        for _ in 0..GUNS.len() {
            let current = p(&a).run.atelier_sel;
            if current == id {
                break;
            }
            let k = if id >= current + rows {
                PageDown
            } else if id + rows <= current {
                PageUp
            } else if id > current {
                ArrowDown
            } else {
                ArrowUp
            };
            key(&mut a, k);
        }
        assert_eq!(p(&a).run.atelier_sel, id);
        key(&mut a, Enter);
        assert_eq!(p(&a).run.active_gun_id(), id);
        assert_eq!(p(&a).run.fusion.remaining(), 2);
        assert_eq!(
            decode_checkpoint(&checkpoint(&p(&a).run))
                .unwrap()
                .active_gun_id(),
            id
        );

        let home = Profile::new();
        let mut a = app(&home.0);
        {
            let mut p = a.world_mut().resource_mut::<ArenaPlay>();
            p.home = false;
            let seed =
                seeds[id - first].unwrap_or_else(|| panic!("no actual natural case seed for {id}"));
            p.run.resume_seeded(44, 0, 1, seed);
            assert_eq!(p.run.mode, Mode::Fork);
            (p.run.px, p.run.py) = p.run.case_spot();
        }
        key(&mut a, KeyF);
        assert!(p(&a).run.case_taken && p(&a).run.spare_guns.contains(&Some(id as u16)));
        assert_eq!(
            p(&a).loot_toast.unwrap().item,
            crate::case_toast::Item::Gun(id as u16)
        );
        assert!(
            decode_checkpoint(&checkpoint(&p(&a).run))
                .unwrap()
                .spare_guns
                .contains(&Some(id as u16))
        );
    }
}

#[test]
fn actual_f_routes_expose_each_treadwork_tool_and_keep_checkpoint() {
    use sparkshaft::delve::ranged_treadwork::{FIRST, LAST};
    assert_actual_f_routes(FIRST, LAST);
}

#[test]
fn actual_treadwork_sled_uses_real_step_and_static_native_cue() {
    use sparkshaft::{
        delve::ranged_treadwork::FIRST,
        delve_forge::{FusedGun, Weapon},
    };
    let mut r = Run::default();
    r.resume_seeded(0, 0, 1, 2939);
    r.mode = Mode::Fight;
    r.auto_aim = false;
    r.layout.cover.clear();
    r.props.clear();
    (r.px, r.py) = (190., 150.);
    r.gun_ids[0] = FIRST as u16;
    r.weapon = 0;
    r.fusion.slots = [Some(FusedGun::plain(Weapon::Impulse)), None];
    r.step(sparkshaft::delve::Input {
        ax: 1,
        fire: true,
        ..Default::default()
    });
    let before = r
        .shots
        .iter()
        .find(|s| s.treadwork_cue() == Some(0))
        .unwrap()
        .y;
    r.step(sparkshaft::delve::Input {
        dy: 1,
        ..Default::default()
    });
    let p = r
        .shots
        .iter()
        .find(|s| s.treadwork_cue() == Some(0))
        .unwrap();
    assert!(p.y > before + 0.8);
    let (x, y) = (p.x.round() as usize - 4, p.y.round() as usize - 3);
    let mut pixels = vec![0; 1536 * 864 * 4];
    crate::delve_paint::paint_adjusted(&mut pixels, &r, true);
    let i = ((y * 4) * 1536 + (x * 4)) * 4;
    assert_eq!(pixels[i..i + 4], [0xa9, 0xe5, 0xe6, 255]);
    if let Some(path) = std::env::var_os("SPARK_TREADWORK_NATIVE") {
        std::fs::write(path, pixels).unwrap();
    }
}
