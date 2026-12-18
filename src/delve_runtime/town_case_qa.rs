// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use crate::case_toast::Outcome;
use KeyCode::*;
use sparkshaft::{
    hero_progress::Progress as Hero,
    town_case_receipts::{CaseKey, CaseReceipts},
};
use std::{
    fs,
    path::Path,
    sync::atomic::{AtomicUsize, Ordering},
};

struct Qa(PathBuf);
impl Qa {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "spark-town-case-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        Self(root)
    }

    fn fixture(&self, item: CaseReward, old: bool) {
        let mut p = load_play(&[], Some(self.0.clone())).unwrap();
        p.town.profile.tokens = 119;
        assert!(p.town.profile.claim_contract(0, 1));
        assert!(p.town.hero.award_contract(0));
        p.town.hero.xp = Hero::threshold(5);
        assert!(p.town.hero.choose_school(0));
        save_town(&mut p);
        let options = sparkshaft::options::Options {
            reduced: true,
            ..Default::default()
        };
        fs::write(self.0.join("options-v1.txt"), options.encode()).unwrap();
        let mut keys = Controls::default();
        keys.set(Bind::ForkInteract, Some(KeyU), None).unwrap();
        fs::write(self.0.join("controls-v1.txt"), keys.encode()).unwrap();
        p.run.resume_seeded(7, 0, 1, 11);
        assert!(p.run.has_case());
        p.run.field_crate_taken = !old;
        p.run.pending_case = Some(item);
        let s = checkpoint(&p.run);
        assert!(s.starts_with(if old {
            "sparkshaft-arena-8 "
        } else {
            "sparkshaft-arena-9 "
        }));
        let file = self.0.join(if old {
            "arena-checkpoint-v8.txt"
        } else {
            crate::save_slots::ARENA
        });
        fs::write(file, s).unwrap();
    }

    fn app(&self) -> App {
        let mut a = App::new();
        a.init_resource::<Time>()
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(load_play(&[], Some(self.0.clone())).unwrap())
            .add_systems(Update, update);
        a
    }
}
impl Drop for Qa {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn tap(a: &mut App, k: KeyCode) {
    let mut keys = ButtonInput::default();
    keys.press(k);
    a.world_mut().insert_resource(keys);
    a.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_micros(16_667));
    a.update();
}
fn near(a: &mut App) {
    let mut p = a.world_mut().resource_mut::<ArenaPlay>();
    assert!(p.run.has_case() && p.run.mode == Mode::Fork);
    (p.run.px, p.run.py) = p.run.case_spot();
}
fn play(a: &App) -> &ArenaPlay {
    a.world().resource::<ArenaPlay>()
}
fn block(path: &Path) -> PathBuf {
    let tmp = path.with_extension(format!("tmp-{}", std::process::id()));
    fs::write(&tmp, "synthetic create_new failure").unwrap();
    tmp
}
fn wallet(p: &ArenaPlay) -> (u16, u64, bool, u8) {
    (
        p.town.profile.tokens,
        p.town.hero.xp,
        p.town.hero.knows(1),
        p.town.master.recipes,
    )
}
fn key() -> CaseKey {
    CaseKey::new(11, 1, 7, 0).unwrap()
}

const REWARDS: [CaseReward; 4] = [
    CaseReward::Tokens(3),
    CaseReward::Experience(35),
    CaseReward::Spell(1),
    CaseReward::Blueprint(1),
];

fn with_reward(mut wallet: (u16, u64, bool, u8), item: CaseReward) -> (u16, u64, bool, u8) {
    match item {
        CaseReward::Tokens(3) => wallet.0 += 3,
        CaseReward::Experience(35) => wallet.1 += 35,
        CaseReward::Spell(1) => wallet.2 = true,
        CaseReward::Blueprint(1) => wallet.3 |= 1 << 1,
        _ => unreachable!(),
    }
    wallet
}

#[test]
fn town_failure_preserves_all_four_fixed_rewards_then_real_retry_and_reload_grant_once() {
    for item in REWARDS {
        let q = Qa::new();
        q.fixture(item, false);
        let file = q.0.join(crate::save_slots::TOWN);
        let baseline = fs::read(&file).unwrap();
        let mut a = q.app();
        tap(&mut a, Enter);
        near(&mut a);
        let before = wallet(play(&a));
        let existing_master = play(&a).run.master_stock.clone();
        let blocked = block(&file);
        tap(&mut a, KeyU);
        assert_eq!(play(&a).loot_toast.unwrap().outcome, Outcome::WriteFailed);
        assert_eq!(wallet(play(&a)), before);
        assert_eq!(play(&a).run.master_stock, existing_master);
        assert_eq!(play(&a).run.pending_case, Some(item));
        assert!(!play(&a).run.case_taken && !play(&a).cues.contains(&"upgrade"));
        assert!(play(&a).case_receipts.is_empty());
        assert_eq!(fs::read(&file).unwrap(), baseline);
        fs::remove_file(blocked).unwrap();

        tap(&mut a, KeyU);
        assert_eq!(play(&a).loot_toast.unwrap().outcome, Outcome::Received);
        let expected = with_reward(before, item);
        assert_eq!(wallet(play(&a)), expected);
        assert!(play(&a).run.case_taken);
        if item == CaseReward::Blueprint(1) {
            assert_eq!(play(&a).run.master_stock.recipes, expected.3);
        }
        assert!(
            play(&a).case_receipts.is_empty(),
            "confirmed arena write allows compaction"
        );
        let committed = fs::read(&file).unwrap();
        let row = std::str::from_utf8(&committed)
            .unwrap()
            .lines()
            .last()
            .unwrap();
        assert!(
            CaseReceipts::decode(row).unwrap().contains(key()),
            "commit includes authoritative receipt"
        );

        let mut reload = q.app();
        tap(&mut reload, Enter);
        near(&mut reload);
        tap(&mut reload, KeyU);
        assert_eq!(wallet(play(&reload)), expected);
        assert!(play(&reload).run.case_taken && play(&reload).run.pending_case.is_none());
        assert_eq!(fs::read(&file).unwrap(), committed);
    }
}

#[test]
fn arena_failure_uses_durable_town_key_even_via_v8_then_reconciles_and_compacts() {
    let other_seed = CaseKey::new(12, 1, 7, 0).unwrap();
    let other_difficulty = CaseKey::new(11, 2, 7, 0).unwrap();
    let unrelated = [other_seed, other_difficulty];

    for item in REWARDS {
        let q = Qa::new();
        q.fixture(item, true);
        let v8 = q.0.join("arena-checkpoint-v8.txt");
        let old = fs::read(&v8).unwrap();
        let canonical = q.0.join(crate::save_slots::ARENA);
        let town = q.0.join(crate::save_slots::TOWN);
        let mut fixture = load_play(&[], Some(q.0.clone())).unwrap();
        for other in unrelated {
            assert!(fixture.case_receipts.insert(other));
        }
        save_town(&mut fixture);
        let town_before = fs::read(&town).unwrap();
        let blocked = block(&canonical);

        let mut a = q.app();
        tap(&mut a, Enter);
        near(&mut a);
        assert!(
            !play(&a).run.case_taken,
            "nonmatching seed or difficulty cannot settle this case"
        );
        assert_eq!(play(&a).run.pending_case, Some(item));
        assert!(!play(&a).case_receipts.contains(key()));
        assert!(
            unrelated
                .iter()
                .all(|&other| play(&a).case_receipts.contains(other))
        );
        assert_eq!(fs::read(&town).unwrap(), town_before);
        let expected = with_reward(wallet(play(&a)), item);

        tap(&mut a, KeyU);
        assert_eq!(play(&a).loot_toast.unwrap().outcome, Outcome::Received);
        assert_eq!(
            wallet(play(&a)),
            expected,
            "failed arena write for {item:?}"
        );
        assert!(play(&a).run.case_taken && play(&a).case_receipts.contains(key()));
        assert!(
            unrelated
                .iter()
                .all(|&other| play(&a).case_receipts.contains(other))
        );
        assert!(!canonical.exists());
        let town_committed = fs::read(&town).unwrap();
        assert_ne!(town_before, town_committed);
        let row = std::str::from_utf8(&town_committed)
            .unwrap()
            .lines()
            .last()
            .unwrap();
        let receipts = CaseReceipts::decode(row).unwrap();
        assert!(receipts.contains(key()));
        assert!(unrelated.iter().all(|&other| receipts.contains(other)));

        let mut reload = q.app();
        tap(&mut reload, Enter);
        near(&mut reload);
        tap(&mut reload, KeyU);
        assert_eq!(
            wallet(play(&reload)),
            expected,
            "repeat Continue/U for {item:?}"
        );
        assert!(play(&reload).run.case_taken && play(&reload).case_receipts.contains(key()));
        assert!(
            unrelated
                .iter()
                .all(|&other| play(&reload).case_receipts.contains(other))
        );
        assert!(!play(&reload).cues.contains(&"upgrade"));
        assert!(!canonical.exists());
        assert_eq!(fs::read(&town).unwrap(), town_committed);
        assert_eq!(fs::read(&v8).unwrap(), old);

        fs::remove_file(blocked).unwrap();
        let mut restored = q.app();
        tap(&mut restored, Enter);
        assert_eq!(
            wallet(play(&restored)),
            expected,
            "recovered canonical save for {item:?}"
        );
        assert!(play(&restored).run.case_taken && play(&restored).run.pending_case.is_none());
        assert!(play(&restored).case_receipts.is_empty());
        assert!(resume_checkpoint(&canonical).unwrap().case_taken);
        assert_eq!(fs::read(&v8).unwrap(), old);
        assert_eq!(fs::read(&town).unwrap(), town_committed);
        save_town(&mut restored.world_mut().resource_mut::<ArenaPlay>());
        assert!(
            !fs::read_to_string(&town)
                .unwrap()
                .contains("case-receipts-v1")
        );
    }
}

#[test]
fn fresh_generation_retires_the_old_receipt_and_malformed_or_unreadable_never_default() {
    let q = Qa::new();
    q.fixture(CaseReward::Tokens(3), true);
    let canonical = q.0.join(crate::save_slots::ARENA);
    let blocked = block(&canonical);
    let mut a = q.app();
    tap(&mut a, Enter);
    near(&mut a);
    tap(&mut a, KeyU);
    let town = q.0.join(crate::save_slots::TOWN);
    let old_town = fs::read(&town).unwrap();
    fs::remove_file(blocked).unwrap();

    for malformed in [
        "case-receipts-v1 011:1:7:0\n",
        "case-receipts-v2 11:1:7:0\n",
        "case-receipts-v1 11:1:7:0\r\n",
    ] {
        let raw = std::str::from_utf8(&old_town).unwrap();
        let prefix = raw.split_once("case-receipts-v1 ").unwrap().0;
        let bad = format!("{prefix}{malformed}");
        fs::write(&town, &bad).unwrap();
        let Err(e) = load_play(&[], Some(q.0.clone())) else {
            panic!("invalid receipt was accepted")
        };
        assert_eq!(e.kind(), std::io::ErrorKind::InvalidData);
        assert_eq!(fs::read_to_string(&town).unwrap(), bad);
    }
    fs::remove_file(&town).unwrap();
    fs::create_dir(&town).unwrap();
    assert!(load_play(&[], Some(q.0.clone())).is_err());
    fs::remove_dir(&town).unwrap();
    fs::write(&town, &old_town).unwrap();

    let mut replacement = q.app();
    for k in [KeyN, Enter, Enter] {
        tap(&mut replacement, k);
    }
    let active = crate::save_slots::active(&q.0).unwrap();
    assert_ne!(active, q.0);
    assert!(play(&replacement).case_receipts.is_empty());
    assert_eq!(
        play(&replacement).town.profile.tokens,
        Town::default().profile.tokens
    );
    assert_eq!(fs::read(&town).unwrap(), old_town);
    assert!(!active.join(crate::save_slots::TOWN).exists());
    let mut resumed = q.app();
    tap(&mut resumed, Enter);
    assert_eq!(play(&resumed).run.room, 0);
    assert!(play(&resumed).case_receipts.is_empty());
    assert_eq!(fs::read(&town).unwrap(), old_town);
}
