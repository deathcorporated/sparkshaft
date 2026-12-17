// SPDX-License-Identifier: GPL-3.0-only
//! Exercises actual Bevy bindings, campaign transition and real save paths in a
//! disposable root. Seeded boss encounters are deterministic fixtures, not playthroughs.
use super::*;
use sparkshaft::difficulty_progress::DifficultyProgress;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

struct Data(PathBuf);
impl Data {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "sparkshaft-tier-qa-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Data {
    fn drop(&mut self) {
        if let Err(err) = fs::remove_dir_all(&self.0) {
            eprintln!("Could not remove isolated test fixture: {err}");
        }
    }
}

fn app(root: &Path) -> App {
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(load_play(&[], Some(root.to_owned())).unwrap())
        .add_systems(Update, update);
    app
}

fn key(app: &mut App, key: Option<KeyCode>) {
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

fn play(app: &App) -> &ArenaPlay {
    app.world().resource::<ArenaPlay>()
}

fn stage(app: &mut App, room: usize, tier: u8) {
    let mut p = app.world_mut().resource_mut::<ArenaPlay>();
    p.home = false;
    p.run = Run::new();
    p.run.resume_seeded(room, 0, tier, 192);
    assert!(p.run.is_campaign());
    p.run.enemies.clear();
    assert_eq!(p.run.mode, Mode::Fight);
}

fn progress(app: &App) -> DifficultyProgress {
    play(app).difficulty_progress
}

#[test]
fn fresh_selector_keeps_tier_one_despite_locked_buttons_then_starts_at_one() {
    let root = Data::new();
    let mut app = app(&root.0);
    assert_eq!(progress(&app).highest_unlocked(), 1);
    key(&mut app, Some(KeyCode::KeyN));
    key(&mut app, Some(KeyCode::Digit9));
    key(&mut app, Some(KeyCode::ArrowRight));
    assert_eq!(play(&app).difficulty_choice, 1);
    key(&mut app, Some(KeyCode::Enter));
    assert!(play(&app).difficulty_confirm);
    key(&mut app, Some(KeyCode::Enter));
    assert_eq!(play(&app).run.difficulty, 1);
    assert_eq!(progress(&app).highest_unlocked(), 1);
}

#[test]
fn no_unlock_for_first_boss_death_trials_contracts_or_endless() {
    let root = Data::new();
    let mut app = app(&root.0);
    assert_eq!(progress(&app).highest_unlocked(), 1);

    stage(&mut app, 11, 1);
    key(&mut app, None);
    assert_ne!(play(&app).run.mode, Mode::Won);
    assert_eq!(progress(&app).highest_unlocked(), 1);

    stage(&mut app, 47, 1);
    app.world_mut().resource_mut::<ArenaPlay>().run.hp = 0;
    key(&mut app, None);
    assert_eq!(play(&app).run.mode, Mode::Dead);
    assert_eq!(progress(&app).highest_unlocked(), 1);

    for (contract, trial, endless) in [(Some(0), None, 0), (None, Some(0), 0), (None, None, 1)] {
        stage(&mut app, 47, 1);
        {
            let mut p = app.world_mut().resource_mut::<ArenaPlay>();
            p.run.contract = contract;
            p.run.trial = trial;
            p.run.endless_floor = endless;
        }
        key(&mut app, None);
        assert_eq!(progress(&app).highest_unlocked(), 1);
        assert!(!progress(&app).cleared(1));
    }
}

#[test]
fn confirmed_finale_unlocks_only_next_tier_and_survives_reload() {
    let root = Data::new();
    let mut app = app(&root.0);
    stage(&mut app, 47, 1);
    key(&mut app, None);
    assert_eq!(play(&app).run.mode, Mode::Won);
    assert!(progress(&app).cleared(1));
    assert_eq!(progress(&app).highest_unlocked(), 2);
    assert!(!progress(&app).unlocked(3));
    key(&mut app, None);
    assert_eq!(progress(&app).highest_unlocked(), 2);
    stage(&mut app, 47, 1);
    key(&mut app, None);
    assert_eq!(
        progress(&app).highest_unlocked(),
        2,
        "replay must be idempotent"
    );
    let mut reopened = self::app(&root.0);
    assert!(progress(&reopened).cleared(1));
    assert_eq!(progress(&reopened).highest_unlocked(), 2);
    stage(&mut reopened, 47, 2);
    key(&mut reopened, None);
    assert!(progress(&reopened).cleared(2));
    assert_eq!(progress(&reopened).highest_unlocked(), 3);
    assert!(!progress(&reopened).unlocked(4));
}

#[test]
fn legacy_high_checkpoint_resumes_without_unlock_and_new_game_retires_it() {
    let root = Data::new();
    let mut old = Run::new();
    assert!((1..1000).any(|seed| {
        old.resume_seeded(9, 0, 8, seed);
        old.has_case()
    }));
    old.pending_case = Some(CaseReward::Spell(12));
    let old_text = previous_checkpoint(&old);
    let classic = sparkshaft::game::Save {
        next: 12,
        ..default()
    }
    .encode();
    let classic_file = root.0.join(crate::save_slots::CLASSIC);
    fs::write(&classic_file, &classic).unwrap();
    let old_save = root.0.join("arena-checkpoint-v5.txt");
    fs::write(&old_save, &old_text).unwrap();
    let options_file = root.0.join("options-v1.txt");
    let mut options = sparkshaft::options::Options::default();
    options.adjust(0, 1);
    fs::write(&options_file, options.encode()).unwrap();
    let options_before = fs::read(&options_file).unwrap();
    let mut app = app(&root.0);
    assert_eq!(progress(&app).highest_unlocked(), 1);
    assert!(play(&app).title_resumable);
    key(&mut app, Some(KeyCode::Enter));
    assert_eq!(play(&app).run.difficulty, 8);
    assert_eq!(play(&app).run.room, 9);
    assert_eq!(play(&app).run.pending_case, Some(CaseReward::Spell(12)));
    assert_eq!(play(&app).run.mech, sparkshaft::delve::mech::Mech::Spent);
    assert!(play(&app).run.equipped_expedition_tool().is_none());
    assert_eq!(
        crate::load_classic(Some(&root.0)).unwrap().1.unwrap().next,
        12
    );
    assert!(!progress(&app).cleared(8));
    assert_eq!(progress(&app).highest_unlocked(), 1);

    let mut reset = self::app(&root.0);
    key(&mut reset, Some(KeyCode::KeyN));
    key(&mut reset, Some(KeyCode::Enter));
    key(&mut reset, Some(KeyCode::Escape));
    assert_eq!(fs::read_to_string(&old_save).unwrap(), old_text);
    key(&mut reset, Some(KeyCode::KeyN));
    key(&mut reset, Some(KeyCode::Digit8));
    key(&mut reset, Some(KeyCode::Enter));
    key(&mut reset, Some(KeyCode::Enter));
    assert_eq!(play(&reset).run.difficulty, 1);
    assert_eq!(progress(&reset).highest_unlocked(), 1);
    assert_eq!(fs::read(&options_file).unwrap(), options_before);
    assert_eq!(fs::read_to_string(&old_save).unwrap(), old_text);
    assert_ne!(crate::save_slots::active(&root.0).unwrap(), root.0);
    assert_eq!(fs::read_to_string(&classic_file).unwrap(), classic);
    assert!(crate::load_classic(Some(&root.0)).unwrap().1.is_none());
}

fn previous_checkpoint(run: &Run) -> String {
    // v0.9.1 and v0.10.0 both stored checkpoint V5 with exactly 23 values;
    // preserve that historical prefix and deliberately omit new extensions.
    let current = checkpoint(run);
    let mut values: Vec<&str> = current.split_whitespace().skip(1).take(23).collect();
    for old_slot in &mut values[18..22] {
        if *old_slot == "-" {
            *old_slot = "255";
        }
    }
    assert_eq!(values.len(), 23);
    format!("sparkshaft-arena-5 {}\n", values.join(" "))
}

#[test]
fn legacy_finale_bridges_only_tier_two_without_a_medal_and_invalid_state_fails_closed() {
    let root = Data::new();
    let mut old = Town::default();
    // An old depth-47 account is not a completion and may not create the bridge.
    old.profile.claim_depth(47);
    let old_text = |old: &Town| {
        format!(
            "{}{}\n{}\n{}\n{}\n{}\n{}\n",
            old.profile.encode(),
            old.master.encode(),
            old.master_built,
            old.descent.encode(),
            old.artifacts.encode(),
            old.hero.encode(),
            old.academy.encode()
        )
    };
    let save = root.0.join(crate::save_slots::TOWN);
    fs::write(&save, old_text(&old)).unwrap();
    assert_eq!(progress(&app(&root.0)).highest_unlocked(), 1);
    old.profile.claim_depth(48);
    assert!(old.descent.unlock());
    let completed = old_text(&old);
    fs::write(&save, &completed).unwrap();
    let bridged = progress(&app(&root.0));
    assert_eq!(bridged.highest_unlocked(), 2);
    for tier in 1..=9 {
        assert!(
            !bridged.cleared(tier),
            "legacy evidence is not a tier medal"
        );
    }

    fs::write(&save, format!("{completed}dp1 1ff nonsense\n")).unwrap();
    assert_eq!(progress(&app(&root.0)).highest_unlocked(), 1);
}

#[test]
fn g_prioritizes_parked_mech_then_uses_one_gadget_charge_in_combat() {
    use sparkshaft::expedition_tools::Tool;
    let root = Data::new();
    let mut app = app(&root.0);
    stage(&mut app, 0, 2);
    app.world_mut().resource_mut::<ArenaPlay>().run.mech = sparkshaft::delve::mech::Mech::Available;
    key(&mut app, None);
    if play(&app).run.mode == Mode::Reward {
        key(&mut app, Some(KeyCode::Enter));
    }
    assert_eq!(play(&app).run.mode, Mode::Fork);
    let (x, y) = play(&app)
        .run
        .mech
        .parked_at()
        .expect("first victory offers a mech");
    {
        let mut p = app.world_mut().resource_mut::<ArenaPlay>();
        (p.run.px, p.run.py) = (x, y);
        p.run.equip_expedition_tool(Some(Tool::Decoy));
    }
    key(&mut app, Some(KeyCode::KeyG));
    assert!(play(&app).run.mech.mounted());
    assert!(!play(&app).run.tool_used());
    let armor = play(&app).run.mech.armor();
    let health = play(&app).run.hp;
    for _ in 0..1_200 {
        key(&mut app, None);
    }
    assert_eq!(play(&app).run.mech.armor(), armor, "no idle armor timer");
    assert!(play(&app).run.mech.mounted());
    assert_eq!(play(&app).run.hp, health);

    key(&mut app, Some(KeyCode::KeyG));
    assert!(!play(&app).run.mech.mounted());
    assert_eq!(play(&app).run.mech.armor(), armor);
    assert!(!play(&app).run.tool_used());
    key(&mut app, Some(KeyCode::KeyG));
    assert!(play(&app).run.mech.mounted());

    // The next seeded room leaves the mounted state intact and contains enemies.
    {
        let mut p = app.world_mut().resource_mut::<ArenaPlay>();
        p.run.resume_seeded(1, 0, 2, 192);
    }
    assert_eq!(play(&app).run.mode, Mode::Fight);
    assert!(play(&app).run.enemies.iter().any(|e| e.hp > 0));
    let attacks = play(&app).run.attack_count;
    key(&mut app, Some(KeyCode::KeyJ));
    assert_eq!(play(&app).run.attack_count, attacks + 1);
    key(&mut app, Some(KeyCode::KeyG));
    assert!(play(&app).run.mech.mounted());
    let field = play(&app)
        .run
        .expedition_field()
        .expect("G uses the tool now");
    assert_eq!(field.tool, Tool::Decoy);
    assert!(play(&app).run.tool_used());
    key(&mut app, Some(KeyCode::KeyG));
    let later = play(&app)
        .run
        .expedition_field()
        .expect("tool field still active");
    assert!(
        later.ticks < field.ticks,
        "second G cannot renew the charge"
    );
    let saved_armor = play(&app).run.mech.armor();
    let saved_gun = play(&app).run.active_gun_id();
    let decoded = decode_checkpoint(&checkpoint(&play(&app).run)).expect("live checkpoint");
    assert!(decoded.mech.mounted());
    assert_eq!(decoded.mech.armor(), saved_armor);
    assert_eq!(decoded.active_gun_id(), saved_gun);
    assert_eq!(decoded.equipped_expedition_tool(), Some(Tool::Decoy));
    assert!(
        decoded.tool_used(),
        "reload must not refill the current room's charge"
    );
}
