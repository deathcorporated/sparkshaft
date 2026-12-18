// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use sparkshaft::{
    gun_catalog::GUNS,
    ranged_aux_catalog::{COUNT, id as aux_id},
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
fn independent_ranges_real_crafts_and_blue_cache_rewards_use_stable_relative_ids() {
    use KeyCode::*;
    use sparkshaft::{ranged_spell_conduit as conduit,ranged_conduit_next as next,ranged_tech_rack as tech,ranged_guardrails as guard,ranged_foundry_primer as primer};
    for id in (0..COUNT).map(|offset| aux_id(offset).unwrap())
        .chain(conduit::FIRST..conduit::FIRST + conduit::COUNT)
        .chain(next::FIRST..next::FIRST + next::COUNT)
        .chain(tech::FIRST..tech::FIRST + tech::COUNT)
        .chain(guard::FIRST..guard::FIRST + guard::COUNT)
        .chain(primer::FIRST..primer::FIRST + primer::COUNT) {
        let mut a = app();
        {
            let mut p = a.world_mut().resource_mut::<ArenaPlay>();
            p.home = false;
            let found = (GUNS[id].unlock.max(42)..=48).any(|depth| {
                (1..255).any(|seed| {
                    p.run.resume_seeded(depth - 1, 0, 1, seed);
                    p.run.forge_available() && p.run.mode == Mode::Fork
                })
            });
            assert!(found, "actual bench after unlock for {id}");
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
        if id == aux_id(COUNT - 1).expect("registered final auxiliary")
            && let Some(dir) = std::env::var_os("SPARK_AUX_TEST_FRAMES")
        {
            let p = game(&a);
            let mut pixels = vec![0; 1536 * 864 * 4];
            crate::delve_paint::paint(&mut pixels, &p.run);
            crate::case_toast::paint(&mut pixels, &p.run, p.loot_toast.as_ref().unwrap(), true);
            let path = PathBuf::from(dir);
            std::fs::write(path.join("ranged-aux-case-receipt.rgba"), pixels).unwrap();
            let mut atlas = vec![0; 1536 * 864 * 4];
            crate::hi_canvas::Canvas::new(&mut atlas).rect(0, 0, 1536, 864, 0x1b2535);
            for (tile, offset) in (COUNT.saturating_sub(8)..COUNT).enumerate() {
                let id = aux_id(offset).unwrap();
                let x = 10 + 93 * (tile % 4) as i32;
                let y = 57 + 51 * (tile / 4) as i32;
                crate::hi_canvas::Canvas::new(&mut atlas).rect(
                    x * 4,
                    y * 4,
                    88 * 4,
                    47 * 4,
                    0x2c4053,
                );
                crate::gun_texture::draw(
                    &mut atlas,
                    id,
                    (x as f32 + 20., y as f32 + 19.),
                    (1., 0.),
                    1.6,
                    0,
                    0,
                );
                crate::font::label(&mut atlas, &format!("{:03}", id), x + 3, y + 2, 1, 0xf2c788);
                let short = GUNS[id].name.chars().take(13).collect::<String>();
                crate::font::label(&mut atlas, &short, x + 3, y + 36, 1, 0xf3e0c6);
            }
            std::fs::write(path.join("ranged-aux-armory.rgba"), atlas).unwrap();
        }
    }
}

#[test]
fn tech_rack_uses_real_remappable_gadget_and_dodge_inputs() {
    use KeyCode::*;
    use sparkshaft::{expedition_tools::Tool,ranged_tech_rack as tech};
    let mut a=app();
    {
        let mut p=a.world_mut().resource_mut::<ArenaPlay>();
        p.home=false;
        p.options.auto_aim=false;
        p.run.resume_seeded(1,0,1,116);
        for (i,e) in p.run.enemies.iter_mut().enumerate(){
            (e.x,e.y)=(319.+i as f32,183.);
            e.recovery=400;
            e.windup=0;
        }
        p.run.layout.cover.clear();
        p.run.props.clear();
        p.run.equip_expedition_tool(Some(Tool::Decoy));
        p.run.gun_ids[0]=tech::FIRST as u16;
        (p.run.px,p.run.py)=(180.,125.);
        p.controls.set(crate::controls::Action::Tool,Some(KeyU),None).unwrap();
    }
    key(&mut a,ArrowRight);
    key(&mut a,KeyG);
    assert!(game(&a).run.expedition_field().is_none());
    key(&mut a,KeyU);
    let before=game(&a).run.expedition_field().unwrap();
    key(&mut a,KeyJ);
    for _ in 0..16 {key(&mut a,ArrowRight);}
    assert!(game(&a).run.expedition_field().unwrap().x>before.x+10.);

    let mut b=app();
    {
        let mut p=b.world_mut().resource_mut::<ArenaPlay>();
        p.home=false;
        p.options.auto_aim=false;
        p.run.resume_seeded(1,0,1,116);
        for (i,e) in p.run.enemies.iter_mut().enumerate(){
            (e.x,e.y)=(319.+i as f32,183.);
            e.recovery=400;
            e.windup=0;
        }
        p.run.layout.cover.clear();p.run.props.clear();
        p.run.gun_ids[0]=(tech::FIRST+7) as u16;
        (p.run.px,p.run.py)=(180.,125.);
        assert!(p.run.restore_mech_checkpoint("m,3"));
    }
    key(&mut b,ArrowRight);key(&mut b,KeyJ);key(&mut b,Space);
    assert_eq!(game(&b).run.mech_checkpoint(),"m,2");
    assert!(game(&b).run.mech_wave_cd>0);
}

#[test]
fn trigger_buffer_accepts_real_keys_but_inventory_revokes_ownership() {
    use KeyCode::*;
    use sparkshaft::ranged_guardrails::FIRST as BUFFER;
    fn primed() -> App {
        let mut a=app();
        {
            let mut p=a.world_mut().resource_mut::<ArenaPlay>();
            p.home=false;
            p.options.auto_aim=false;
            p.run.resume_seeded(1,0,1,116);
            p.run.layout.cover.clear();
            p.run.props.clear();
            for (i,e) in p.run.enemies.iter_mut().enumerate(){
                (e.x,e.y)=(325.+i as f32,189.);
                e.recovery=400;e.windup=0;
            }
            (p.run.px,p.run.py)=(165.,125.);
            p.run.gun_ids[0]=BUFFER as u16;
            p.controls.set(crate::controls::Action::Fire,Some(KeyU),None).unwrap();
        }
        key(&mut a,ArrowRight);key(&mut a,KeyU);
        assert_eq!(game(&a).run.attack_count,1);
        for _ in 0..GUNS[BUFFER].cooldown-4 {key(&mut a,ArrowRight);}
        key(&mut a,KeyU);
        assert_eq!(game(&a).run.guardrail_hint(),Some(1));
        a
    }
    let mut accepted=primed();
    key(&mut accepted,ArrowUp);
    assert_eq!(game(&accepted).run.guardrail_hint(),Some(2));
    for _ in 0..8 {key(&mut accepted,ArrowUp);}
    assert_eq!(game(&accepted).run.attack_count,2);

    let mut revoked=primed();
    key(&mut revoked,KeyI);assert!(game(&revoked).bag_open);
    key(&mut revoked,KeyU);
    key(&mut revoked,Escape);assert!(!game(&revoked).bag_open);
    for _ in 0..12 {key(&mut revoked,ArrowRight);}
    assert_eq!(game(&revoked).run.attack_count,1);
    assert!(game(&revoked).run.guardrail_hint().is_none());
}

#[test]
fn primer_first_sector_fabricates_loots_and_fires_without_class_or_tool() {
    use KeyCode::*;
    use sparkshaft::ranged_foundry_primer as primer;
    for id in primer::FIRST..primer::FIRST+primer::COUNT {
        let mut a=app();
        {
            let mut p=a.world_mut().resource_mut::<ArenaPlay>();
            p.home=false;p.options.auto_aim=false;
            assert!(p.town.hero.school.is_none());
            p.run.resume_seeded(5,0,1,55); // first guaranteed real workshop
            assert!(p.run.forge_available());
            (p.run.px,p.run.py)=p.run.bench_spot();
        }
        key(&mut a,KeyF);assert!(game(&a).run.bench_ui);
        key(&mut a,Digit6);key(&mut a,Enter);
        for _ in 0..GUNS.len(){
            if game(&a).run.atelier_sel==id{break;}
            key(&mut a,ArrowDown);
        }
        assert_eq!(game(&a).run.atelier_sel,id);
        key(&mut a,Enter);assert_eq!(game(&a).run.active_gun_id(),id);
        let saved=decode_checkpoint(&checkpoint(&game(&a).run)).unwrap();
        assert_eq!(saved.active_gun_id(),id);
        {
            let mut p=a.world_mut().resource_mut::<ArenaPlay>();
            p.run=saved;p.run.resume_seeded(1,0,1,116);
            (p.run.px,p.run.py)=(185.,125.);
            p.run.layout.cover.clear();p.run.props.clear();
            assert!(p.run.equipped_expedition_tool().is_none());
        }
        key(&mut a,ArrowRight);key(&mut a,KeyJ);
        assert_eq!(game(&a).run.attack_count,1);
        assert_eq!(game(&a).run.shots.len(),if id==primer::FIRST+1 {2}else{1});

        let mut loot=app();
        {
            let mut p=loot.world_mut().resource_mut::<ArenaPlay>();
            p.home=false;
            let seed=(1..30_000).find(|&s|{
                p.run.resume_seeded(4,0,1,s); // fifth room, cannot be guaranteed workshop
                p.run.has_case()&&choose_cache_reward(&p)==CaseReward::Gun(id as u16)
            }).expect("first-sector natural gun loot");
            p.run.resume_seeded(4,0,1,seed);
            (p.run.px,p.run.py)=p.run.case_spot();
        }
        key(&mut loot,KeyF);
        assert_eq!(game(&loot).loot_toast.unwrap().item,crate::case_toast::Item::Gun(id as u16));
        assert!(decode_checkpoint(&checkpoint(&game(&loot).run)).unwrap().spare_guns.contains(&Some(id as u16)));
    }
}

#[test]
fn apprentice_six_fire_through_real_early_forge_without_school_tool_or_mount() {
    use KeyCode::*;
    use sparkshaft::ranged_apprentice as apprentice;
    for id in apprentice::FIRST..apprentice::FIRST+apprentice::COUNT {
        let mut a=app();
        {
            let mut p=a.world_mut().resource_mut::<ArenaPlay>();
            p.home=false;p.options.auto_aim=false;
            assert!(p.town.hero.school.is_none());
            let found=(GUNS[id].unlock.max(6)..=10).any(|depth|{
                (1..96).any(|seed|{
                    p.run.resume_seeded(depth-1,0,1,seed);
                    p.run.forge_available()&&p.run.mode==Mode::Fork
                })
            });
            assert!(found,"first-sector reachable bench for {}",GUNS[id].name);
            (p.run.px,p.run.py)=p.run.bench_spot();
        }
        key(&mut a,KeyF);assert!(game(&a).run.bench_ui);
        key(&mut a,Digit6);key(&mut a,Enter);
        for _ in 0..GUNS.len(){
            if game(&a).run.atelier_sel==id{break;}
            key(&mut a,ArrowDown);
        }
        assert_eq!(game(&a).run.atelier_sel,id);
        key(&mut a,Enter);assert_eq!(game(&a).run.active_gun_id(),id);
        let restored=decode_checkpoint(&checkpoint(&game(&a).run)).unwrap();
        assert_eq!(restored.active_gun_id(),id);
        {
            let mut p=a.world_mut().resource_mut::<ArenaPlay>();
            p.run=restored;p.run.resume_seeded(1,0,1,116);
            (p.run.px,p.run.py)=(178.,125.);
            p.run.layout.cover.clear();p.run.props.clear();
            assert!(p.run.equipped_expedition_tool().is_none()&&!p.run.mech.mounted());
        }
        key(&mut a,ArrowRight);key(&mut a,KeyJ);
        assert_eq!(game(&a).run.attack_count,1);
        assert_eq!(game(&a).run.shots.len(),if id==apprentice::FIRST+2 {2}else{1}, "{}",GUNS[id].name);
    }
}
