// SPDX-License-Identifier: GPL-3.0-only
//! Persistent hero ranks and a bounded grimoire; all XP sources are receipted.

pub const MAX_LEVEL: u8 = 30;
pub const SCHOOL_COUNT: u8 = 5;
pub const SCHOOL_NAMES: [&str; 5] = ["НЕКРОМАНТИЯ", "ОГОНЬ", "ЛЁД", "ЯРОСТЬ", "ЛОВКОСТЬ"];
pub const SPELLS_PER_SCHOOL: u16 = 30;
pub const BAG_SIZE: usize = 10;
pub const SLOT_COUNT: usize = 5;
const COMPLETION_ROUTE: u8 = 1 << 6;
pub const TASK_LABELS: [&str; 6] = [
    "Закрой любой контракт",
    "Зачисти комнату «Перегрузка»",
    "Собери оружие на верстаке",
    "Победи стража основной шахты",
    "Победи стража в Зале семи",
    "Зачисти 12-й этаж бесконечного спуска",
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    pub xp: u64,
    pub tasks: u8,
    pub school: Option<u8>,
    pub bag: [Option<u16>; BAG_SIZE],
    pub slots: [Option<u16>; SLOT_COUNT],
    scrapped: u32,
    cleared: u64,
    contracts: u8,
    guardians: u8,
    endless: usize,
}

impl Progress {
    /// Each next level increases in marginal cost by 28 XP.
    pub fn threshold(level: u8) -> u64 {
        let n = u64::from(level.clamp(1, MAX_LEVEL) - 1);
        14 * n * n + 34 * n
    }

    pub fn level(&self) -> u8 {
        for next in 2..=MAX_LEVEL {
            if self.xp < Self::threshold(next) || next % 5 == 0 && !self.task_done(next / 5 - 1) {
                return next - 1;
            }
        }
        MAX_LEVEL
    }

    pub fn task_done(&self, idx: u8) -> bool {
        self.has_task_receipt(idx) || idx < 5 && self.tasks & COMPLETION_ROUTE != 0
    }

    fn has_task_receipt(&self, idx: u8) -> bool {
        idx < 6 && self.tasks & (1 << idx) != 0
    }

    /// The next milestone task even while XP toward prior levels is accruing.
    pub fn task_needed(&self) -> Option<&'static str> {
        let index = usize::from(self.level() / 5);
        TASK_LABELS
            .get(index)
            .copied()
            .filter(|_| !self.task_done(index as u8))
    }

    pub fn tier(&self) -> u8 {
        match self.level() {
            25..=30 => 3,
            15..=24 => 2,
            5..=14 => 1,
            _ => 0,
        }
    }

    pub fn choose_school(&mut self, school: u8) -> bool {
        if self.school.is_some() || school >= SCHOOL_COUNT || self.level() < 5 {
            return false;
        }
        self.school = Some(school);
        true
    }

    fn eligible(&self, id: u16) -> bool {
        id < u16::from(SCHOOL_COUNT) * SPELLS_PER_SCHOOL
            && self.school == Some((id / SPELLS_PER_SCHOOL) as u8)
            && (id % SPELLS_PER_SCHOOL / 10 + 1) <= u16::from(self.tier())
            && !self.is_scrapped(id)
    }

    pub fn is_scrapped(&self, id: u16) -> bool {
        id < u16::from(SCHOOL_COUNT) * SPELLS_PER_SCHOOL
            && self.school == Some((id / SPELLS_PER_SCHOOL) as u8)
            && self.scrapped & (1 << (id % SPELLS_PER_SCHOOL)) != 0
    }

    pub fn knows(&self, id: u16) -> bool {
        self.bag.contains(&Some(id))
    }

    pub fn can_learn(&self, id: u16) -> bool {
        self.eligible(id) && !self.knows(id) && self.bag.contains(&None)
    }

    pub fn learn(&mut self, id: u16) -> bool {
        if !self.can_learn(id) {
            return false;
        }
        *self
            .bag
            .iter_mut()
            .find(|p| p.is_none())
            .expect("bag has room") = Some(id);
        true
    }

    pub fn equip(&mut self, id: u16, slot: usize) -> bool {
        if slot >= SLOT_COUNT
            || !self.knows(id)
            || !self.eligible(id)
            || self.slots[slot] == Some(id)
        {
            return false;
        }
        // Move/swap an already prepared spell rather than duplicate it.
        if let Some(old) = self.slots.iter().position(|&s| s == Some(id)) {
            self.slots.swap(old, slot);
        } else {
            self.slots[slot] = Some(id);
        }
        true
    }

    pub fn clear_slot(&mut self, slot: usize) -> bool {
        self.slots.get_mut(slot).is_some_and(|s| s.take().is_some())
    }

    /// Salvage a known spell, or an available incoming spell when the bag is full.
    /// The copy is permanently crossed out: it cannot be learned or scrapped again.
    pub fn scrap(&mut self, id: u16) -> bool {
        if !self.eligible(id) || !self.knows(id) && self.bag.contains(&None) {
            return false;
        }
        for item in self.bag.iter_mut().chain(self.slots.iter_mut()) {
            if *item == Some(id) {
                *item = None;
            }
        }
        self.scrapped |= 1 << (id % SPELLS_PER_SCHOOL);
        self.add_xp(24 * u64::from(id % SPELLS_PER_SCHOOL / 10 + 1));
        true
    }

    fn add_xp(&mut self, gain: u64) {
        self.xp = self.xp.saturating_add(gain).min(Self::threshold(MAX_LEVEL));
    }

    fn grant_task(&mut self, idx: u8) -> bool {
        let fresh = !self.has_task_receipt(idx);
        self.tasks |= 1 << idx;
        fresh
    }

    /// Alternate route to mage mastery: finish the main campaign and all six
    /// town contracts. Lift XP to the level-25 floor once without marking any
    /// individual challenge as played. Older town saves can supply these
    /// proofs even if they predate hero receipts. Level 30 still needs endless.
    /// A separately proven forge craft backfills the normal forge receipt.
    pub fn recognize_completion(
        &mut self,
        finale: bool,
        contract_count: u32,
        crafted: bool,
    ) -> bool {
        let forge_backfilled = crafted && self.award_forge();
        if !finale || contract_count < 6 || self.tasks & COMPLETION_ROUTE != 0 {
            return forge_backfilled;
        }
        self.tasks |= COMPLETION_ROUTE;
        self.xp = self.xp.max(Self::threshold(25));
        true
    }

    /// A recorded encounter in the main mine, not XP from a contract or lesson.
    pub fn has_campaign_clear(&self) -> bool {
        self.campaign != 0
    }
    pub fn award_campaign(&mut self, depth: usize, elite: bool, boss: bool) -> bool {
        if !(1..=48).contains(&depth) {
            return false;
        }
        let bit = 1u64 << (depth - 1);
        let fresh = self.cleared & bit == 0;
        self.cleared |= bit;
        if fresh {
            self.add_xp(30 + depth as u64 + if elite { 18 } else { 0 } + if boss { 50 } else { 0 });
        }
        let elite_task = elite && self.grant_task(1);
        let boss_task = boss && self.grant_task(3);
        fresh || elite_task || boss_task
    }

    pub fn award_contract(&mut self, id: usize) -> bool {
        if id >= 6 || self.contracts & (1 << id) != 0 {
            return false;
        }
        self.contracts |= 1 << id;
        self.grant_task(0);
        self.add_xp(100 + id as u64 * 24);
        true
    }

    pub fn award_forge(&mut self) -> bool {
        if !self.grant_task(2) {
            return false;
        }
        self.add_xp(100);
        true
    }

    pub fn award_guardian(&mut self, id: usize) -> bool {
        if id >= 7 || self.guardians & (1 << id) != 0 {
            return false;
        }
        self.guardians |= 1 << id;
        self.grant_task(4);
        self.add_xp(300 + id as u64 * 32);
        true
    }

    pub fn award_endless(&mut self, depth: usize) -> bool {
        if depth <= self.endless {
            return false;
        }
        let delta = depth - self.endless;
        let boss_delta = depth / 6 - self.endless / 6;
        self.endless = depth;
        if depth >= 12 {
            self.grant_task(5);
        }
        self.add_xp(
            (delta as u64)
                .saturating_mul(108)
                .saturating_add((boss_delta as u64).saturating_mul(72)),
        );
        true
    }

    pub fn encode(&self) -> String {
        fn items(arr: &[Option<u16>]) -> String {
            arr.iter()
                .map(|&x| x.map_or_else(|| "-".into(), |n| n.to_string()))
                .collect::<Vec<_>>()
                .join(",")
        }
        format!(
            "hp1:{}:{}:{}:{}:{}:{:x}:{}:{}:{}:{}",
            self.xp,
            self.tasks,
            self.school.map_or_else(|| "-".into(), |x| x.to_string()),
            items(&self.bag),
            items(&self.slots),
            self.cleared,
            self.contracts,
            self.guardians,
            self.endless,
            self.scrapped
        )
    }

    pub fn decode(token: &str) -> Option<Self> {
        if token.len() > 256 {
            return None;
        }
        fn items<const N: usize>(raw: &str) -> Option<[Option<u16>; N]> {
            let mut out = [None; N];
            let mut input = raw.split(',');
            for v in &mut out {
                *v = match input.next()? {
                    "-" => None,
                    n => Some(n.parse().ok()?),
                };
            }
            if input.next().is_some() {
                return None;
            }
            Some(out)
        }
        let mut parts = token.split(':');
        if parts.next()? != "hp1" {
            return None;
        }
        let p = Self {
            xp: parts.next()?.parse().ok()?,
            tasks: parts.next()?.parse().ok()?,
            school: match parts.next()? {
                "-" => None,
                n => Some(n.parse().ok()?),
            },
            bag: items(parts.next()?)?,
            slots: items(parts.next()?)?,
            cleared: u64::from_str_radix(parts.next()?, 16).ok()?,
            contracts: parts.next()?.parse().ok()?,
            guardians: parts.next()?.parse().ok()?,
            endless: parts.next()?.parse().ok()?,
            scrapped: parts.next()?.parse().ok()?,
        };
        if parts.next().is_some()
            || p.xp > Self::threshold(MAX_LEVEL)
            || p.tasks & !(63 | COMPLETION_ROUTE) != 0
            || p.tasks & COMPLETION_ROUTE != 0 && p.xp < Self::threshold(25)
            || p.cleared >= 1u64 << 48
            || p.contracts >= 64
            || p.guardians >= 128
            || p.scrapped >= 1u32 << 30
            || (p.contracts > 0) != p.has_task_receipt(0)
            || (p.guardians > 0) != p.has_task_receipt(4)
            || (p.endless >= 12) != p.has_task_receipt(5)
            || p.school.is_some_and(|s| s >= SCHOOL_COUNT || p.level() < 5)
            || p.school.is_none() && p.scrapped != 0
        {
            return None;
        }
        let mut seen = 0u32;
        for id in p.bag.iter().flatten().copied() {
            if !p.eligible(id) {
                return None;
            }
            let bit = 1 << (id % SPELLS_PER_SCHOOL);
            if seen & bit != 0 {
                return None;
            }
            seen |= bit;
        }
        seen = 0;
        for id in p.slots.iter().flatten().copied() {
            if !p.knows(id) {
                return None;
            }
            let bit = 1 << (id % SPELLS_PER_SCHOOL);
            if seen & bit != 0 {
                return None;
            }
            seen |= bit;
        }
        Some(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thresholds_and_every_fifth_gate() {
        let mut p = Progress::default();
        for n in 3..=MAX_LEVEL {
            assert!(
                Progress::threshold(n) - Progress::threshold(n - 1)
                    > Progress::threshold(n - 1) - Progress::threshold(n - 2)
            );
        }
        // Bank all XP, then advance only by completing the corresponding trials.
        p.xp = Progress::threshold(MAX_LEVEL);
        assert_eq!(p.level(), 4);
        assert!(!p.choose_school(0));
        assert_eq!(p.task_needed(), Some(TASK_LABELS[0]));
        assert!(p.award_contract(0));
        assert_eq!(p.level(), 9);
        assert!(p.choose_school(1));
        assert!(!p.choose_school(2));
        assert!(p.award_campaign(2, true, false));
        assert_eq!(p.level(), 14);
        assert!(p.award_forge());
        assert_eq!(p.level(), 19);
        assert!(p.award_campaign(12, false, true));
        assert_eq!(p.level(), 24);
        assert!(p.award_guardian(0));
        assert_eq!(p.level(), 29);
        assert!(p.award_endless(11));
        assert_eq!(p.level(), 29);
        assert!(p.award_endless(12));
        assert_eq!(p.level(), 30);
        assert_eq!(p.xp, Progress::threshold(MAX_LEVEL));
        assert!(!p.award_campaign(2, true, false));
        assert!(!p.award_campaign(12, false, true));
        assert!(!p.award_forge());
        assert!(!p.award_contract(0));
        assert!(!p.award_guardian(0));
        assert!(!p.award_endless(12));
        assert_eq!(Progress::decode(&p.encode()), Some(p));
    }

    #[test]
    fn school_tiers_and_grimoire_with_replacement_and_salvage() {
        let mut p = Progress::default();
        p.xp = Progress::threshold(15);
        assert!(p.award_contract(0));
        assert!(p.award_campaign(2, true, false));
        assert_eq!(p.tier(), 1);
        assert!(p.choose_school(2));
        assert!(!p.learn(59)); // foreign
        assert!(!p.learn(70)); // tier II
        assert!(!p.scrap(60)); // no known spell or full bag
        for id in 60..70 {
            assert!(p.learn(id));
        }
        for slot in 0..SLOT_COUNT {
            assert!(p.equip(60 + slot as u16, slot));
        }
        assert!(p.equip(61, 0)); // swap prepared spells
        assert_eq!(p.slots[..2], [Some(61), Some(60)]);
        assert!(p.equip(69, 0)); // replace without unlearning
        assert!(p.knows(61));
        assert!(p.award_forge()); // opens tier II
        assert_eq!(p.tier(), 2);
        assert!(!p.learn(70)); // full
        let xp = p.xp;
        assert!(p.scrap(70)); // salvage an incoming scroll instead
        assert_eq!(p.xp, xp + 48);
        assert!(!p.scrap(70));
        assert!(p.scrap(69)); // frees the bag and its prepared slot
        assert_eq!(p.slots[0], None);
        assert!(p.learn(71));
        assert!(p.equip(71, 0));
        assert!(p.clear_slot(0));
        assert!(p.knows(71));
        assert!(!p.learn(69));
        assert!(!p.scrap(69));
        assert!(!p.learn(89)); // tier III locked
        assert_eq!(Progress::decode(&p.encode()), Some(p));
    }

    #[test]
    fn real_receipt_curve_reaches_max() {
        let mut p = Progress::default();
        for depth in 1..=8 {
            assert!(p.award_campaign(depth, depth == 2, false));
        }
        assert_eq!(p.level(), 4);
        assert!(p.award_contract(0));
        assert!(p.level() >= 5);
        assert!(p.choose_school(0));
        for id in 1..6 {
            assert!(p.award_contract(id));
        }
        for depth in 9..=48 {
            assert!(p.award_campaign(depth, false, depth % 12 == 0));
        }
        assert!(p.award_forge());
        for id in 0..7 {
            assert!(p.award_guardian(id));
        }
        assert!((20..30).contains(&p.level()));
        for depth in 1..=72 {
            assert!(p.award_endless(depth));
        }
        assert_eq!(p.level(), 30);
    }

    #[test]
    fn campaign_and_contracts_offer_mage_mastery_without_fake_receipts() {
        let mut p = Progress::decode(&Progress::default().encode()).unwrap();
        p.xp = Progress::threshold(24);
        assert!(!p.recognize_completion(true, 5, false));
        assert!(!p.recognize_completion(false, 6, false));
        assert!(p.recognize_completion(true, 6, false));
        assert_eq!(p.level(), 25);
        assert_eq!(p.tier(), 3);
        assert_eq!(p.tasks, COMPLETION_ROUTE);
        assert_eq!(p.task_needed(), Some(TASK_LABELS[5]));
        assert_eq!(Progress::decode(&p.encode()), Some(p.clone()));
        assert!(!p.recognize_completion(true, 6, false));
        assert_eq!(p.xp, Progress::threshold(25));
        assert!(p.recognize_completion(true, 6, true));
        assert!(p.has_task_receipt(2));
        assert!(!p.recognize_completion(true, 6, true));
        p.xp = Progress::threshold(MAX_LEVEL);
        assert!(p.award_endless(11));
        assert_eq!(p.level(), 29);
        assert!(p.award_endless(12));
        assert_eq!(p.level(), 30);
    }

    #[test]
    fn completion_route_fixes_a_level_24_save_without_overwriting_other_progress() {
        let mut p = Progress::default();
        p.xp = Progress::threshold(24);
        for id in 0..6 {
            assert!(p.award_contract(id));
        }
        p.award_campaign(2, true, true);
        p.award_forge();
        p.xp = Progress::threshold(24);
        assert!(p.choose_school(1));
        assert!(p.learn(30));
        assert!(p.equip(30, 0));
        assert_eq!(p.level(), 24);
        let mut p = Progress::decode(&p.encode()).unwrap();
        assert!(p.recognize_completion(true, 6, true));
        assert_eq!(p.level(), 25);
        assert_eq!(p.slots[0], Some(30));
        assert!(p.knows(30));
        assert!(p.award_guardian(0));
        assert!(p.has_task_receipt(4));
        assert_eq!(Progress::decode(&p.encode()), Some(p));
    }

    #[test]
    fn rejects_invalid_and_duplicate_persisted_slots() {
        let mut p = Progress::default();
        p.xp = Progress::threshold(5);
        p.award_contract(0);
        p.choose_school(0);
        p.learn(0);
        p.slots = [Some(0), Some(0), None, None, None];
        assert!(Progress::decode(&p.encode()).is_none());
        p.slots[1] = None;
        p.bag[1] = Some(30);
        assert!(Progress::decode(&p.encode()).is_none());
        assert_eq!(
            Progress::decode(&Progress::default().encode()),
            Some(Progress::default())
        );
    }
}
