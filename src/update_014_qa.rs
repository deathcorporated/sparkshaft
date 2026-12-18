// SPDX-License-Identifier: GPL-3.0-only
//! Disposable profiles and actual Bevy Update key events, never synthetic UI APIs.
use super::*;
use crate::controls::{Action, Controls, FILE_NAME};
use KeyCode::*;
use sparkshaft::delve::{melee::MeleeId, weapon_profiles::WeaponUnit};
use std::{
    fs,
    path::Path,
    sync::atomic::{AtomicU64, Ordering},
};

const PAIR_FILE: &str = "weapon-pair-v1.txt";
const OLD_CONTROLS: &str = include_str!("controls_013_bag_p.fixture");
const MM: [WeaponUnit; 2] = [
    WeaponUnit::Melee(MeleeId::Damper),
    WeaponUnit::Melee(MeleeId::RushDrill),
];
struct Data(PathBuf);
impl Data {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "sparkshaft-014-test-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn active(&self) -> PathBuf {
        let id = format!("{:056x}", 1);
        let slot = self.0.join("profiles-v1").join(&id);
        fs::create_dir_all(&slot).unwrap();
        fs::write(self.0.join("active-game-v1.txt"), format!("{id}\n")).unwrap();
        slot
    }
}
impl Drop for Data {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn app(root: &Path) -> App {
    let mut a = App::new();
    a.init_resource::<Time>()
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(load_play(&[], Some(root.to_owned())).unwrap())
        .add_systems(Update, update);
    a
}
fn play(app: &App) -> &ArenaPlay {
    app.world().resource::<ArenaPlay>()
}
fn tap(app: &mut App, key: Option<KeyCode>) {
    let mut keys = ButtonInput::default();
    if let Some(key) = key {
        keys.press(key);
    }
    app.world_mut().insert_resource(keys);
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_micros(16_667));
    app.update();
}
fn key(app: &mut App, k: KeyCode) {
    tap(app, Some(k));
}
fn rack_focus(app: &mut App, goal: usize) {
    for _ in 0..5 {
        let focus = play(app).melee_depot.focus.expect("rack open");
        if focus == goal {
            return;
        }
        key(app, if focus / 3 != goal / 3 { KeyW } else { KeyA });
    }
    assert_eq!(play(app).melee_depot.focus, Some(goal));
}
fn foma(app: &mut App) {
    let mut p = app.world_mut().resource_mut::<ArenaPlay>();
    p.town.reset_ui(None);
    (p.town.x, p.town.y) = (NPCS[0].x as f32, NPCS[0].y as f32);
    (p.town.near, p.town.dialog) = (Some(0), Some(0));
}

#[test]
fn real_two_tool_keyboard_route_and_pairs_persist_only_for_the_current_seed() {
    let data = Data::new();
    let slot = data.active();
    let kit = slot.join("melee-kit-v1.txt");
    fs::write(&kit, "m1:1\n").unwrap();
    let story = StoryAct::Resolved(StoryChoice::KeepIt).encode();
    fs::write(slot.join(STORY_FILE), &story).unwrap();

    let mut game = app(&data.0);
    key(&mut game, Enter);
    assert!(play(&game).home);
    assert_eq!(play(&game).melee_depot.equipped, Some(MeleeId::Damper));
    key(&mut game, KeyL);
    key(&mut game, Tab);
    rack_focus(&mut game, MeleeId::RushDrill as usize);
    let stash = slot.join("qa-original-kit.txt");
    fs::rename(&kit, &stash).unwrap();
    fs::create_dir(&kit).unwrap();
    key(&mut game, Enter);
    assert!(play(&game).melee_depot.error && kit.is_dir());
    assert_eq!(fs::read_to_string(&stash).unwrap(), "m1:1\n");
    fs::remove_dir(&kit).unwrap();
    fs::rename(&stash, &kit).unwrap();
    key(&mut game, Enter);
    assert_eq!(fs::read_to_string(&kit).unwrap(), "m2:1:0\n");

    // Selecting a tool already in the other lane exchanges places, not copies.
    rack_focus(&mut game, MeleeId::Damper as usize);
    key(&mut game, Enter);
    assert_eq!(fs::read_to_string(&kit).unwrap(), "m2:0:1\n");
    rack_focus(&mut game, MeleeId::RushDrill as usize);
    key(&mut game, Enter);
    assert_eq!(fs::read_to_string(&kit).unwrap(), "m2:1:0\n");
    key(&mut game, Escape);
    assert!(play(&game).melee_depot.focus.is_none());
    assert_eq!(fs::read_to_string(slot.join(STORY_FILE)).unwrap(), story);

    foma(&mut game);
    key(&mut game, Enter);
    assert!(play(&game).difficulty_open.is_some());
    key(&mut game, Enter);
    let run = &play(&game).run;
    assert_eq!(
        (run.melee_loadout, run.melee_secondary),
        (Some(MeleeId::Damper), Some(MeleeId::RushDrill))
    );
    let guns = run.fusion.slots;
    assert_eq!(guns.iter().flatten().count(), 2);
    key(&mut game, KeyY);
    assert_eq!(play(&game).run.active_melee_tool(), Some(MeleeId::Damper));
    key(&mut game, Tab);
    assert_eq!(
        play(&game).run.active_melee_tool(),
        Some(MeleeId::RushDrill)
    );
    key(&mut game, KeyR);
    assert_eq!(play(&game).run.active_melee_tool(), Some(MeleeId::Damper));
    key(&mut game, KeyY);
    assert_eq!(play(&game).run.active_melee_tool(), None);
    assert_eq!(play(&game).run.fusion.slots, guns);

    // Deterministic target fixture; production Update performs normal first clear.
    for e in &mut game.world_mut().resource_mut::<ArenaPlay>().run.enemies {
        e.hp = 0;
    }
    tap(&mut game, None);
    if play(&game).run.mode == Mode::Reward {
        key(&mut game, Enter);
    }
    let p = play(&game);
    assert_eq!(p.run.mode, Mode::Fork);
    assert!(p.town.hero.has_campaign_clear());
    assert_eq!(p.run.equipped_pair_units().len(), 4);
    let seed = p.run.run_seed;
    let cp = slot.join(crate::save_slots::ARENA);
    let unchanged = fs::read(&cp).unwrap();
    let pairs = slot.join(PAIR_FILE);
    key(&mut game, KeyP);
    assert!(play(&game).run.weapon_pair_unlocked());
    let before_tick = play(&game).run.tick;
    for k in [
        ArrowDown, ArrowDown, ArrowDown, ArrowDown, ArrowDown, ArrowUp, ArrowDown,
    ] {
        key(&mut game, k);
    }
    assert_eq!(play(&game).run.tick, before_tick);
    assert!(!pairs.exists());

    fs::create_dir(&pairs).unwrap();
    key(&mut game, Enter);
    assert_eq!(play(&game).run.selected_weapon_pair(), None);
    assert!(pairs.is_dir());
    assert_eq!(fs::read(&cp).unwrap(), unchanged);
    assert_eq!(fs::read_to_string(slot.join(STORY_FILE)).unwrap(), story);
    fs::remove_dir(&pairs).unwrap();
    key(&mut game, Enter);
    assert_eq!(play(&game).run.selected_weapon_pair(), Some(MM));
    let saved = fs::read(&pairs).unwrap();
    assert_eq!(saved, format!("pairs-v1 {seed} m1 m0\n").as_bytes());
    assert!(!data.0.join(PAIR_FILE).exists());
    key(&mut game, Escape);

    let mut restarted = app(&data.0);
    key(&mut restarted, Enter);
    assert_eq!(play(&restarted).run.run_seed, seed);
    assert_eq!(play(&restarted).run.selected_weapon_pair(), Some(MM));
    assert_eq!(
        play(&restarted).story,
        StoryAct::Resolved(StoryChoice::KeepIt)
    );
    assert_eq!(
        play(&restarted).run.melee_secondary,
        Some(MeleeId::RushDrill)
    );

    let mut other = Run::new();
    other.resume_seeded(0, 0, 1, seed.wrapping_add(1));
    other.mode = Mode::Fork;
    fs::write(&cp, checkpoint(&other)).unwrap();
    let mut changed = app(&data.0);
    key(&mut changed, Enter);
    assert_ne!(play(&changed).run.run_seed, seed);
    assert_eq!(play(&changed).run.selected_weapon_pair(), None);
    assert_eq!(fs::read(&pairs).unwrap(), saved);
}

#[test]
fn old_v013_p_bag_stays_owned_by_inventory_and_pair_gets_a_free_keyboard_fallback() {
    let data = Data::new();
    fs::write(data.0.join(FILE_NAME), OLD_CONTROLS).unwrap();
    let controls = Controls::load(&data.0).expect("old canonical controls must migrate");
    assert_eq!(controls.binding(Action::Bag).primary, KeyP);
    let pair = controls.binding(Action::PairConsole);
    assert_ne!(pair.primary, KeyP);
    assert_ne!(pair.secondary, Some(KeyP));
    let mut game = app(&data.0);
    {
        let mut p = game.world_mut().resource_mut::<ArenaPlay>();
        p.run.resume_seeded(0, 0, 1, 123);
        p.run.mode = Mode::Fork;
        p.town.profile.claim_depth(2);
        p.run.set_pair_unlocked(true);
    }
    key(&mut game, KeyP);
    assert!(play(&game).bag_open);
    key(&mut game, Escape);
    let before = play(&game).run.tick;
    key(&mut game, pair.primary);
    assert!(!play(&game).bag_open);
    key(&mut game, ArrowDown);
    assert_eq!(play(&game).run.tick, before);
    assert_eq!(
        fs::read_to_string(data.0.join(FILE_NAME)).unwrap(),
        OLD_CONTROLS
    );
}

#[test]
fn story_continuity_uses_real_town_dialog_and_recorded_act_receipts() {
    use sparkshaft::story_act::Witness;
    let data = Data::new();
    let slot = data.active();
    for recipient in [Recipient::Foma, Recipient::Sonya] {
        fs::write(slot.join(STORY_FILE), StoryAct::Resolved(StoryChoice::KeepIt).encode()).unwrap();
        fs::write(slot.join(ACT_TWO_FILE), Relay::Reported.encode()).unwrap();
        fs::write(slot.join(ACT_THREE_FILE), Roster::Warned(Witness::Lamp, recipient).encode()).unwrap();
        for episode in [Episode::Echo, Episode::Outpost] {
            if slot.join(episode.file()).is_file() {
                fs::remove_file(slot.join(episode.file())).unwrap();
            }
        }
        let mut snapshots = std::collections::HashSet::new();
        for stage in 0..3 {
            // Fixture the genuine receipt through the same writer as victory,
            // then reload it. This is not a replay of the already proven battles.
            if stage > 0 {
                let mut game = app(&data.0);
                let mut p = game.world_mut().resource_mut::<ArenaPlay>();
                assert!(complete_battle(&mut p, if stage == 1 { Episode::Echo } else { Episode::Outpost }));
            }
            let mut game = app(&data.0);
            let mut images = Assets::<Image>::default();
            let mut image = Image::default();
            image.data = Some(vec![0; 1536 * 864 * 4]);
            let texture = images.add(image);
            game.insert_resource(images).insert_resource(Display { texture: texture.clone(), target: None });
            game.add_systems(Update, compose.after(update));
            let town_talk_key = play(&game).controls.binding(Bind::TownTalk).primary;
            assert_eq!(play(&game).story_exp.echo_done, stage >= 1);
            assert_eq!(play(&game).story_exp.outpost_done, stage == 2);
            for (index, speaker) in [(0, Recipient::Foma), (6, Recipient::Sonya)] {
                {
                    let mut p = game.world_mut().resource_mut::<ArenaPlay>();
                    p.home = true;
                    (p.town.x, p.town.y) = (NPCS[index].x as f32, NPCS[index].y as f32);
                    (p.town.near, p.town.dialog) = (Some(index), Some(index));
                }
                let before = checkpoint(&play(&game).run);
                key(&mut game, town_talk_key);
                assert_eq!(play(&game).story_page, Some(StoryPage::RosterTown(speaker)));
                let assets = game.world().resource::<Assets<Image>>();
                let frame = assets.get(&texture).unwrap().data.as_ref().unwrap();
                let body: Vec<_> = (400..530).flat_map(|y| {
                    frame[(y*1536+208)*4..(y*1536+1360)*4].iter().copied()
                }).collect();
                assert!(snapshots.insert(body), "same body for {recipient:?}/{speaker:?}/{stage}");
                if stage == 2 && recipient == Recipient::Sonya
                    && let Some(dir) = std::env::var_os("SPARK_CONTINUITY_FRAMES")
                {
                    fs::write(PathBuf::from(dir).join(format!("continuity-{index}.rgba")), frame).unwrap();
                }
                key(&mut game, Escape);
                assert!(play(&game).story_page.is_none());
                assert_eq!(checkpoint(&play(&game).run), before);
                assert_eq!(play(&game).roster, Roster::Warned(Witness::Lamp, recipient));
            }
            assert_eq!(slot.join(Episode::Echo.file()).exists(), stage >= 1);
            assert_eq!(slot.join(Episode::Outpost.file()).exists(), stage == 2);
        }
    }
}

#[test]
fn story_posts_show_and_accept_the_current_modes_remapped_key() {
    use sparkshaft::story_act::{Device, STATION};
    for (mode, wrong, right) in [(Mode::Reward, KeyT, KeyU), (Mode::Fork, KeyU, KeyT)] {
        for relay_post in [false, true] {
            let data = Data::new();
            let mut game = app(&data.0);
            let mut images = Assets::<Image>::default();
            let mut image = Image::default();
            image.data = Some(vec![0; 1536 * 864 * 4]);
            let texture = images.add(image);
            game.insert_resource(images).insert_resource(Display { texture: texture.clone(), target: None });
            game.add_systems(Update, compose.after(update));
            {
                let mut p = game.world_mut().resource_mut::<ArenaPlay>();
                p.home = false;
                p.controls.set(Action::Interact, Some(KeyU), None).unwrap();
                p.controls.set(Action::ForkInteract, Some(KeyT), None).unwrap();
                p.run.resume_seeded(0, 0, 1, 0);
                p.run.mode = mode;
                p.run.special_room = 0;
                p.run.side_event = u8::MAX;
                let (x, y) = if relay_post {
                    p.story = StoryAct::Resolved(StoryChoice::KeepIt);
                    p.relay = Relay::Seeking;
                    Relay::spot(StoryChoice::KeepIt, Device::Exciter)
                } else {
                    p.story = StoryAct::Searching;
                    STATION
                };
                (p.run.px, p.run.py) = (x as f32, y as f32);
            }
            key(&mut game, wrong);
            assert!(play(&game).story_page.is_none(), "unrelated {wrong:?} captured in {mode:?}");
            let images = game.world().resource::<Assets<Image>>();
            let pixels = images.get(&texture).unwrap().data.as_ref().unwrap();
            let tint = [0xac, 0xc9, 0xcb, 255];
            let key_mask = |pixels: &[u8]| (520..548).flat_map(|y| {
                (208..232).map(move |x| {
                    let i = (y * 1536 + x) * 4;
                    pixels[i..i + 4] == tint
                })
            }).collect::<Vec<_>>();
            let mut reference = vec![0; pixels.len()];
            crate::font::label(&mut reference, crate::controls::key_label(right), 52, 130, 1, 0xacc9cb);
            let expected = key_mask(&reference);
            assert!(expected.iter().any(|b| *b));
            assert_eq!(key_mask(pixels), expected, "{mode:?} relay={relay_post}");
            if let Some(path) = std::env::var_os("SPARK_STORY_REMAP_FRAMES") {
                fs::write(PathBuf::from(path).join(format!("story-remap-{mode:?}-{relay_post}.rgba")), pixels).unwrap();
            }
            key(&mut game, right);
            assert_eq!(play(&game).story_page, Some(if relay_post {
                StoryPage::RelayDevice(Device::Exciter)
            } else {
                StoryPage::Signal
            }));
        }
    }
}
