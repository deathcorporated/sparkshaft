// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use sparkshaft::{
    gun_catalog::GUNS,
    ranged_aux_catalog::{COUNT, FIRST},
};
use std::time::Duration;
fn app() -> App {
    let mut app = App::new();
    app.init_resource::<Time>()
        .insert_resource(ButtonInput::<KeyCode>::default())
        .insert_resource(load_play(&[], None).unwrap())
        .add_systems(Update, update);
    app
}
fn game(app: &App) -> &ArenaPlay {
    app.world().resource::<ArenaPlay>()
}
fn key(app: &mut App, k: KeyCode) {
    let mut input = ButtonInput::default();
    input.press(k);
    app.world_mut().insert_resource(input);
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_micros(16667));
    app.update();
}
#[test]
fn auxiliary_all_eight_real_crafts_and_blue_cache_rewards_use_stable_relative_ids() {
    use KeyCode::*;
    for id in FIRST..FIRST + COUNT {
        let mut a = app();
        {
            let mut p = a.world_mut().resource_mut::<ArenaPlay>();
            p.home = false;
            p.run.resume_seeded(41, 0, 1, 55);
            assert!(p.run.forge_available());
            (p.run.px, p.run.py) = p.run.bench_spot();
        }
        key(&mut a, KeyF);
        assert!(game(&a).run.bench_ui);
        key(&mut a, Digit6);
        key(&mut a, Enter);
        for _ in 0..GUNS.len() {
            assert!(game(&a).run.atelier);
            if game(&a).run.atelier_sel == id {
                break;
            }
            key(&mut a, ArrowDown);
        }
        assert_eq!(game(&a).run.atelier_sel, id);
        key(&mut a, Enter);
        assert_eq!(game(&a).run.active_gun_id(), id);
        assert_eq!(game(&a).run.fusion.remaining(), 2);
        assert_eq!(
            decode_checkpoint(&checkpoint(&game(&a).run))
                .unwrap()
                .active_gun_id(),
            id
        );

        let mut a = app();
        {
            let mut p = a.world_mut().resource_mut::<ArenaPlay>();
            p.home = false;
            let seed = (1..80_000)
                .find(|&seed| {
                    p.run.resume_seeded(44, 0, 1, seed);
                    p.run.has_case() && choose_cache_reward(&p) == CaseReward::Gun(id as u16)
                })
                .expect("natural blue-cache seed");
            p.run.resume_seeded(44, 0, 1, seed);
            (p.run.px, p.run.py) = p.run.case_spot();
        }
        key(&mut a, KeyF);
        assert!(game(&a).run.case_taken);
        assert!(game(&a).run.spare_guns.contains(&Some(id as u16)));
        assert_eq!(
            game(&a).loot_toast.unwrap().item,
            crate::case_toast::Item::Gun(id as u16)
        );
        assert!(
            decode_checkpoint(&checkpoint(&game(&a).run))
                .unwrap()
                .spare_guns
                .contains(&Some(id as u16))
        );
        if id == FIRST + COUNT - 1
            && let Some(dir) = std::env::var_os("SPARK_AUX_TEST_FRAMES")
        {
            let mut pixels = vec![0; 1536 * 864 * 4];
            crate::ui_icons::draw(
                &mut pixels,
                crate::ui_icons::Icon::Gun(id),
                180,
                100,
                4,
                false,
            );
            assert!(pixels.iter().any(|&p| p != 0));
            std::fs::write(PathBuf::from(dir).join("ranged-aux-card.rgba"), pixels).unwrap();
        }
    }
}
