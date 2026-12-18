// SPDX-License-Identifier: GPL-3.0-only
//! Account-wide blueprints and ancient relics for the three masterworks.
//! Ordinary mounted relics are not consumed here. A build's synergy chips
//! remain equipped; the recipes merely require both working combinations.

use crate::delve_build::{Build, Effect};
use Effect::*;

pub const RELIC_NAMES: [&str; 4] = [
    "Синий осколок",
    "Старая заводь",
    "Медное зерно",
    "Ядро стража",
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MasterSpec {
    pub name: &'static str,
    pub desc: &'static str,
    pub need: &'static str,
    pub price: u16,
    /// Number of the room that must already be cleared.
    pub depth: usize,
}

pub const MASTERWORKS: [MasterSpec; 3] = [
    MasterSpec {
        name: "Перехватчик",
        desc: "Ловит вражеские снаряды и посылает их обратно.",
        need: "Рикошет + Импульс; Дуга + Метка",
        price: 12,
        depth: 18,
    },
    MasterSpec {
        name: "Кузня эха",
        desc: "После рывка стреляет из оставленного следа.",
        need: "Фаза + Импульс; Рикошет + Развилка",
        price: 19,
        depth: 26,
    },
    MasterSpec {
        name: "Сердце шахты",
        desc: "Создаёт гравитационный узел и стягивает врагов.",
        need: "Дуга + Метка; Рикошет + Осколки",
        price: 27,
        depth: 38,
    },
];

const CONDITIONS: [[(Effect, Effect); 2]; 3] = [
    [(Bounce, Pulse), (Chain, Mark)],
    [(Phase, Pulse), (Bounce, Split)],
    [(Chain, Mark), (Bounce, Shard)],
];

pub fn master_synergies(id: usize, build: &Build) -> [bool; 2] {
    let Some(pairs) = CONDITIONS.get(id) else {
        return [false; 2];
    };
    let stats = build.stats();
    pairs.map(|(a, b)| stats.level(a) > 0 && stats.level(b) > 0)
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MasterStock {
    pub recipes: u8,
    pub relics: [u8; 4],
    contract_receipts: u8,
    boss_receipts: u8,
}

impl MasterStock {
    /// Receipt status is distinct from token payout and from current stock.
    pub fn contract_relics_claimed(&self, id: usize) -> bool {
        id < 6 && self.contract_receipts & (1 << id) != 0
    }

    pub fn bought(&self, id: usize) -> bool {
        id < MASTERWORKS.len() && self.recipes & (1 << id) != 0
    }

    pub fn buy(&mut self, id: usize, tokens: &mut u16) -> bool {
        let Some(spec) = MASTERWORKS.get(id) else {
            return false;
        };
        if self.bought(id) {
            return false;
        }
        let Some(balance) = tokens.checked_sub(spec.price) else {
            return false;
        };
        *tokens = balance;
        self.recipes |= 1 << id;
        true
    }

    /// The caller confirms the contract was actually cleared. The stock
    /// itself makes replays and profile migration idempotent.
    pub fn grant_contract(&mut self, id: usize) -> bool {
        if !matches!(id, 0..=3 | 5) || self.contract_receipts & (1 << id) != 0 {
            return false;
        }
        self.contract_receipts |= 1 << id;
        if id == 5 {
            for stock in &mut self.relics {
                *stock = stock.saturating_add(1).min(3);
            }
        } else {
            self.relics[id] = self.relics[id].saturating_add(1).min(3);
        }
        true
    }

    pub fn grant_boss(&mut self, depth: usize) -> bool {
        let Some(id) = [12, 24, 36, 48].iter().position(|&n| n == depth) else {
            return false;
        };
        if self.boss_receipts & (1 << id) != 0 {
            return false;
        }
        self.boss_receipts |= 1 << id;
        self.relics[id] = self.relics[id].saturating_add(1).min(3);
        true
    }

    /// Depth is expedition progress, not the town's lifetime best.
    pub fn can_craft(&self, id: usize, depth: usize, build: &Build) -> bool {
        self.bought(id)
            && depth >= MASTERWORKS[id].depth
            && self.relics.iter().all(|&n| n != 0)
            && master_synergies(id, build) == [true; 2]
    }

    pub fn consume(&mut self, id: usize, depth: usize, build: &Build) -> bool {
        if !self.can_craft(id, depth, build) {
            return false;
        }
        for stock in &mut self.relics {
            *stock -= 1;
        }
        true
    }

    /// Single whitespace-free token for embedding beside a town profile.
    pub fn encode(&self) -> String {
        format!(
            "m1:{}:{}:{}:{}{}{}{}",
            self.recipes,
            self.contract_receipts,
            self.boss_receipts,
            self.relics[0],
            self.relics[1],
            self.relics[2],
            self.relics[3]
        )
    }

    pub fn decode(token: &str) -> Option<Self> {
        let mut parts = token.split(':');
        if parts.next()? != "m1" {
            return None;
        }
        let recipes: u8 = parts.next()?.parse().ok()?;
        let contract_receipts: u8 = parts.next()?.parse().ok()?;
        let boss_receipts: u8 = parts.next()?.parse().ok()?;
        let raw = parts.next()?.as_bytes();
        if recipes > 0b111
            || contract_receipts & !0b10_1111 != 0
            || boss_receipts > 0b1111
            || raw.len() != 4
            || parts.next().is_some()
        {
            return None;
        }
        let mut relics = [0; 4];
        let mut spent = None;
        for (i, &byte) in raw.iter().enumerate() {
            if !(b'0'..=b'3').contains(&byte) {
                return None;
            }
            let earned = (contract_receipts >> i & 1)
                + (contract_receipts >> 5 & 1)
                + (boss_receipts >> i & 1);
            let stock = byte - b'0';
            let used = earned.checked_sub(stock)?;
            // Each successful craft spends exactly one of each relic.
            if spent.is_some_and(|prev| prev != used) {
                return None;
            }
            spent = Some(used);
            relics[i] = stock;
        }
        if spent.is_some_and(|n| n != 0) && recipes == 0 {
            return None;
        }
        Some(Self {
            recipes,
            relics,
            contract_receipts,
            boss_receipts,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::delve_build::RANKS;

    fn select(build: &mut Build, e: Effect) {
        build.owned[e as usize * RANKS] = true;
    }

    #[test]
    fn buys_once_and_failed_crafts_do_not_spend() {
        let mut stock = MasterStock::default();
        let mut wallet = 11;
        assert!(!stock.buy(0, &mut wallet));
        assert_eq!(wallet, 11);
        wallet += 1;
        assert!(stock.buy(0, &mut wallet));
        assert_eq!(wallet, 0);
        wallet = 45;
        assert!(!stock.buy(0, &mut wallet));
        assert!(!stock.buy(99, &mut wallet));
        assert_eq!(wallet, 45);

        for id in 0..4 {
            assert!(stock.grant_contract(id));
            assert!(!stock.grant_contract(id));
        }
        let mut build = Build::default();
        select(&mut build, Bounce);
        select(&mut build, Pulse);
        assert_eq!(master_synergies(0, &build), [true, false]);
        assert!(!stock.consume(0, 18, &build));
        select(&mut build, Chain);
        select(&mut build, Mark);
        assert!(!stock.consume(0, 17, &build));
        assert!(!stock.consume(99, 99, &build));
        assert_eq!(stock.relics, [1; 4]);
        let before = build.owned;
        assert!(stock.consume(0, 18, &build));
        assert_eq!(build.owned, before);
        assert_eq!(stock.relics, [0; 4]);
        assert!(!stock.consume(0, 18, &build));
    }

    #[test]
    fn all_three_work_and_save_with_independent_receipts() {
        let mut stock = MasterStock::default();
        let mut wallet = 58;
        for id in 0..3 {
            assert!(stock.buy(id, &mut wallet));
        }
        assert_eq!(wallet, 0);
        for id in [0, 1, 2, 3, 5] {
            assert!(stock.grant_contract(id));
        }
        assert!(!stock.grant_contract(4));
        for n in [12, 24, 36, 48] {
            assert!(stock.grant_boss(n));
        }
        assert!(!stock.grant_boss(23));
        assert_eq!(stock.relics, [3; 4]);
        let mut build = Build::default();
        for effect in Effect::ALL {
            select(&mut build, effect);
        }
        for (id, spec) in MASTERWORKS.into_iter().enumerate() {
            assert!(stock.consume(id, spec.depth, &build));
        }
        assert_eq!(stock.relics, [0; 4]);
        let mut resumed = MasterStock::decode(&stock.encode()).unwrap();
        assert_eq!(resumed, stock);
        assert!(!resumed.grant_contract(5));
        assert!(!resumed.grant_boss(48));

        for bad in [
            "m1:8:47:15:3333",
            "m1:7:47:15:4444",
            "m1:7:0:0:0001",
            "m1:7:47:15:0001",
            "m1:0:47:15:0000",
            "m1:7:47:15:0000:extra",
            "m1:7:16:15:1111",
        ] {
            assert!(MasterStock::decode(bad).is_none(), "{bad}");
        }
    }
}
