// SPDX-License-Identifier: GPL-3.0-only
//! Hero gear is stored independently of gun relics and the current expedition.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Artifact {
    pub name: &'static str,
    pub desc: &'static str,
}

pub const ARTIFACTS: [Artifact; 6] = [
    Artifact {
        name: "Предохранитель",
        desc: "Поглощает первое попадание в каждой комнате.",
    },
    Artifact {
        name: "Метёлка",
        desc: "Рывок сметает вражеские снаряды рядом с героем.",
    },
    Artifact {
        name: "Фонарь",
        desc: "При входе помечает ближайшего врага.",
    },
    Artifact {
        name: "Термос",
        desc: "После зачистки элитной комнаты восстанавливает 1 HP.",
    },
    Artifact {
        name: "Маховик",
        desc: "Возвращает часть выносливости после применения спелла.",
    },
    Artifact {
        name: "Двойное дно",
        desc: "Первый выстрел после смены оружия добавляет боковое эхо.",
    },
];

const ALL: u8 = (1 << ARTIFACTS.len()) - 1;
const PRICES: [u16; 4] = [5, 8, 12, 16];
/// Unlock the next tier by either the campaign depth or the contract count.
const GATES: [(usize, u32); 4] = [(0, 0), (12, 1), (24, 3), (36, 5)];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HeroBonuses {
    pub hp: u8,
    /// Flat value added to stamina recovery per tick.
    pub regen: f32,
    /// Flat value added to ordinary (non-dodge) movement speed.
    pub speed: f32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inventory {
    pub owned: u8,
    pub worn: [Option<usize>; 2],
    pub tiers: [u8; ARTIFACTS.len()],
}

impl Default for Inventory {
    fn default() -> Self {
        Self {
            owned: 1,
            worn: [Some(0), None],
            tiers: [1, 0, 0, 0, 0, 0],
        }
    }
}

impl Inventory {
    pub fn owns(&self, index: usize) -> bool {
        index < ARTIFACTS.len() && self.owned & (1 << index) != 0
    }

    /// Equipping in the other slot is denied; unequip before moving an item.
    /// Repeating an already completed action returns false without changes.
    pub fn equip(&mut self, index: usize, slot: usize) -> bool {
        if slot >= self.worn.len() || !self.owns(index) || self.active(index) {
            return false;
        }
        self.worn[slot] = Some(index);
        true
    }

    pub fn unequip(&mut self, slot: usize) -> bool {
        self.worn.get_mut(slot).and_then(Option::take).is_some()
    }

    pub fn active(&self, index: usize) -> bool {
        self.owns(index) && self.worn.contains(&Some(index))
    }

    pub fn rank(&self, index: usize) -> u8 {
        if self.owns(index) {
            self.tiers[index]
        } else {
            0
        }
    }

    pub fn price(&self, index: usize) -> Option<u16> {
        self.rank(index)
            .checked_sub(1)
            .and_then(|i| PRICES.get(usize::from(i)).copied())
    }

    /// The current next-tier requirement as (campaign depth, contract count).
    pub fn requirement(&self, index: usize) -> Option<(usize, u32)> {
        self.rank(index)
            .checked_sub(1)
            .and_then(|i| GATES.get(usize::from(i)).copied())
    }

    pub fn can_upgrade(&self, index: usize, depth: usize, contracts: u32) -> bool {
        self.requirement(index)
            .is_some_and(|(d, c)| depth >= d || contracts >= c)
    }

    pub fn upgrade(
        &mut self,
        index: usize,
        tokens: &mut u16,
        depth: usize,
        contracts: u32,
    ) -> bool {
        let Some(cost) = self.price(index) else {
            return false;
        };
        if !self.can_upgrade(index, depth, contracts) {
            return false;
        }
        let Some(balance) = tokens.checked_sub(cost) else {
            return false;
        };
        *tokens = balance;
        self.tiers[index] += 1;
        true
    }

    pub fn signature(&self, index: usize) -> bool {
        self.active(index) && self.rank(index) == 5
    }

    pub fn bonuses(&self) -> HeroBonuses {
        let mut b = HeroBonuses::default();
        for index in 0..ARTIFACTS.len() {
            if !self.active(index) {
                continue;
            }
            // Rank V adds the signature; its rank IV stats carry over unchanged.
            let tier = self.rank(index).min(4);
            let scale = f32::from(tier);
            match index {
                0 | 3 => {
                    b.hp += tier / 2;
                    b.regen += 0.03 * scale;
                }
                1 => b.regen += 0.10 * scale,
                2 => b.speed += 0.10 * scale,
                4 => b.regen += 0.12 * scale,
                5 => b.speed += 0.12 * scale,
                _ => unreachable!(),
            }
        }
        b.hp = b.hp.min(4);
        b.regen = b.regen.min(0.9);
        b.speed = b.speed.min(0.8);
        b
    }

    fn grant(&mut self, index: usize) -> bool {
        let bit = 1 << index;
        let new = self.owned & bit == 0;
        if new {
            self.owned |= bit;
            self.tiers[index] = 1;
        }
        new
    }

    /// First four contract types each map to one distinct artifact.
    /// Calling this after a replay never creates a second copy.
    pub fn grant_contract(&mut self, index: usize) -> bool {
        index < 4 && self.grant(index + 1)
    }

    /// The main route also offers the flywheel and double bottom.
    /// Thresholds keep rewards available when resuming an older save.
    pub fn grant_depth(&mut self, depth: usize) -> bool {
        let mut changed = false;
        if depth >= 24 {
            changed |= self.grant(4);
        }
        if depth >= 48 {
            changed |= self.grant(5);
        }
        changed
    }

    /// A single token, suitable as one line in the town profile.
    pub fn encode(&self) -> String {
        let slot = |a: Option<usize>| a.map_or_else(|| "-".into(), |i| i.to_string());
        let tiers: String = self
            .tiers
            .iter()
            .map(|rank| char::from(b'0' + rank))
            .collect();
        format!(
            "a2:{}:{}:{}:{}",
            self.owned,
            slot(self.worn[0]),
            slot(self.worn[1]),
            tiers
        )
    }

    pub fn decode(token: &str) -> Option<Self> {
        if token.len() > 32 {
            return None;
        }
        let mut fields = token.trim().split(':');
        let version = fields.next()?;
        if !matches!(version, "a1" | "a2") {
            return None;
        }
        let owned = fields.next()?.parse::<u8>().ok()?;
        if owned & !ALL != 0 || owned & 1 == 0 {
            return None;
        }
        let mut inv = Self {
            owned,
            worn: [None; 2],
            tiers: [0; ARTIFACTS.len()],
        };
        for slot in 0..inv.worn.len() {
            let item = fields.next()?;
            if item != "-" && !inv.equip(item.parse().ok()?, slot) {
                return None;
            }
        }
        if version == "a2" {
            let tiers = fields.next()?;
            if tiers.len() != ARTIFACTS.len() {
                return None;
            }
            for (i, digit) in tiers.bytes().enumerate() {
                if !(b'0'..=b'5').contains(&digit) || inv.owns(i) != (digit != b'0') {
                    return None;
                }
                inv.tiers[i] = digit - b'0';
            }
        } else {
            for i in 0..ARTIFACTS.len() {
                inv.tiers[i] = u8::from(inv.owns(i));
            }
        }
        fields.next().is_none().then_some(inv)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exactly_two_slots_and_no_duplicate_equipment() {
        let mut bag = Inventory::default();
        assert!(bag.active(0));
        assert!(bag.grant_contract(0));
        assert!(bag.grant_contract(1));
        assert!(bag.equip(1, 1));
        let snapshot = bag.clone();
        assert!(!bag.equip(1, 0));
        assert!(!bag.equip(3, 0));
        assert!(!bag.equip(2, 2));
        assert!(!bag.equip(usize::MAX, 1));
        assert_eq!(bag, snapshot);
        assert!(bag.unequip(1));
        assert!(bag.equip(2, 1));
        assert_eq!(bag.worn, [Some(0), Some(2)]);
        assert!(bag.owns(1));
        assert!(!bag.active(1));
    }

    #[test]
    fn threshold_and_contract_rewards_are_idempotent() {
        let mut bag = Inventory::default();
        assert!(!bag.grant_depth(23));
        assert!(bag.grant_depth(24));
        assert!(!bag.grant_depth(25));
        assert!(bag.grant_depth(48));
        assert!(!bag.grant_depth(usize::MAX));
        for n in 0..4 {
            assert_eq!(bag.grant_contract(n), n != 3);
            assert!(!bag.grant_contract(n));
        }
        assert!(!bag.grant_contract(usize::MAX));
        assert_eq!(bag.owned, ALL);
        assert_eq!(bag.worn, [Some(0), None]);

        let mut migrated = Inventory::default();
        assert!(migrated.grant_depth(48));
        assert!(migrated.owns(4) && migrated.owns(5));
    }

    #[test]
    fn save_round_trips_and_rejects_bad_slots() {
        let mut bag = Inventory::default();
        bag.grant_contract(2);
        bag.equip(3, 1);
        assert_eq!(Inventory::decode(&bag.encode()), Some(bag));
        for s in [
            "a2:1:0:-",
            "a2:1:0:-:000000",
            "a2:1:0:-:110000",
            "a2:1:0:-:600000",
            "a2:1:0:-:10000",
            "a2:3:0:1:100000",
            "a1:0:-:-",
            "a1:65:0:-",
            "a1:1:0:0",
            "a1:1:0:1",
            "a1:1:0:6",
            "a1:1:0",
            "a1:1:0:-:garbage",
            "a1:1:0:-1",
        ] {
            assert!(Inventory::decode(s).is_none(), "{s}");
        }
    }
    #[test]
    fn upgrading_charges_on_success_only_and_rank_five_enables_signature() {
        let mut bag = Inventory::default();
        let mut tokens = 4;
        assert!(!bag.upgrade(0, &mut tokens, 0, 0));
        assert_eq!(tokens, 4);
        tokens = 50;
        assert_eq!(bag.rank(0), 1);
        assert!(bag.upgrade(0, &mut tokens, 0, 0));
        assert_eq!(bag.bonuses().hp, 1);
        assert_eq!(tokens, 45);
        assert!(!bag.upgrade(0, &mut tokens, 11, 0));
        assert!(!bag.upgrade(1, &mut tokens, 48, 6));
        assert_eq!(tokens, 45);
        assert!(bag.upgrade(0, &mut tokens, 0, 1));
        assert!(bag.upgrade(0, &mut tokens, 24, 1));
        assert_eq!(tokens, 25);
        assert!(!bag.signature(0));
        assert!(!bag.upgrade(0, &mut tokens, 35, 4));
        let base = bag.bonuses();
        assert_eq!(base.hp, 2);
        assert!(bag.upgrade(0, &mut tokens, 35, 5));
        assert_eq!(bag.bonuses(), base);
        assert!(bag.signature(0));
        assert_eq!(tokens, 9);
        assert!(!bag.upgrade(0, &mut tokens, 48, 6));
        assert_eq!(Inventory::decode(&bag.encode()), Some(bag.clone()));
        assert!(bag.unequip(0));
        assert!(!bag.signature(0));
        assert_eq!(bag.bonuses(), HeroBonuses::default());
    }

    #[test]
    fn migration_assigns_rank_one_without_awarding_other_artifacts() {
        let bag = Inventory::decode("a1:5:0:2").unwrap();
        assert_eq!(bag.tiers, [1, 0, 1, 0, 0, 0]);
        assert_eq!(bag.worn, [Some(0), Some(2)]);
        assert!(!bag.signature(0));
        assert!(bag.encode().starts_with("a2:"));
        assert!((bag.bonuses().speed - 0.1).abs() < 0.0001);
    }
}
