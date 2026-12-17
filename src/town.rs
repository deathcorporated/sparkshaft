// SPDX-License-Identifier: GPL-3.0-only
//! Town NPC directory and the durable, campaign-independent wallet.

pub const SHOP_NAMES: [&str; 3] = ["АПТЕЧКА", "ПРУЖИНА РЫВКА", "ПОЛЕВАЯ КУХНЯ"];
pub const SHOP_DESC: [&str; 3] = [
    "V в шахте: лечит две отметки. При полном здоровье не тратится.",
    "Каждый ранг ускоряет восстановление выносливости.",
    "Лечит 1 HP через 6, 5 или 4 боя по рангу. Привалы не считаются.",
];
pub const CONTRACT_COUNT: usize = 6;
pub const MAX_RANK: u8 = 3;
pub const MAX_MEDKITS: u8 = 4;
pub const TOWN_START: (i32, i32) = (192, 119);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Npc {
    pub x: i32,
    pub y: i32,
    pub name: &'static str,
    pub role: &'static str,
    pub lines: &'static [&'static str],
}

/// NPC order is shared with the town interaction map.
pub const NPCS: [Npc; 9] = [
    Npc {
        x: 64,
        y: 83,
        name: "ФОМА",
        role: "СМОТРИТЕЛЬ ШЛЮЗА",
        lines: &[
            "Слышишь, как дышит подъёмник? Это шахта тебя узнала.",
            "Вернёшься к последнему шлюзу или начнёшь новую смену?",
        ],
    },
    Npc {
        x: 152,
        y: 85,
        name: "ЛАДА",
        role: "ЛАВОЧНИЦА",
        lines: &[
            "Проволока и бинты в одном ящике. Бинты бери справа.",
            "Аптечку забираешь с собой. Открывай, когда ранят.",
        ],
    },
    Npc {
        x: 233,
        y: 85,
        name: "ГРИГ",
        role: "МЕХАНИК",
        lines: &[
            "Ту пружину я снял с тормоза подъёмника. Не скажи Фоме.",
            "Рывок не станет длиннее, зато ты раньше переведёшь дух.",
        ],
    },
    Npc {
        x: 320,
        y: 82,
        name: "ТАИС",
        role: "ХОЗЯЙКА КУХНИ",
        lines: &[
            "Питьё в термосе горячее. Не путай его с маслёнкой.",
            "Полевой паёк лечит по дороге. С каждым рангом чаще.",
        ],
    },
    Npc {
        x: 65,
        y: 150,
        name: "ВЕРА",
        role: "ДИСПЕТЧЕР",
        lines: &[
            "Шесть заявок. Ни одной на простую работу, как назло.",
            "Контракты не трогают твою смену. За первый успех платим.",
        ],
    },
    Npc {
        x: 150,
        y: 154,
        name: "БОРТ",
        role: "ЗАВСКЛАДОМ",
        lines: &[
            "Жетоны выдаю за рубежи. Одну и ту же глубину дважды не считаю.",
            "Оплата за контракт идёт сразу в кошелёк. Без моей подписи.",
        ],
    },
    Npc {
        x: 235,
        y: 151,
        name: "СОНЯ",
        role: "КАРТОГРАФ",
        lines: &[
            "Красный шлюз пугает не зря. Там иногда оставляют реликвии.",
            "Прицелься вокруг укрытия. Наши тележки удар держат.",
        ],
    },
    Npc {
        x: 321,
        y: 151,
        name: "ЮН",
        role: "АРХИВАРИУС",
        lines: &[
            "Мелом не отмечай, сырость съест. Я запишу твои победы.",
            "Глянь, сколько заявок закрыто. Пустая строка ещё не поражение.",
        ],
    },
    Npc {
        x: 192,
        y: 126,
        name: "РУТА",
        role: "МАГ МЕДНОГО ПОСЁЛКА",
        lines: &[
            "Слышишь, как звенит медь под ногами? Шахта говорит на пяти языках.",
            "На пятом уровне выбери школу. В гримуаре десять страниц, в руке всего пять печатей.",
            "За столом чарам не научишься. Уроки проходят в забое, а не в тетради.",
        ],
    },
];

const CONTRACT_BITS: u8 = (1 << CONTRACT_COUNT) - 1;
const TOKEN_LIMIT: u16 = 9999;
const MAX_CONTRACT_REWARD: u16 = 500;
const MEDKIT_PRICE: u16 = 7;
const RANK_PRICES: [[u16; MAX_RANK as usize]; 2] = [[12, 24, 39], [12, 23, 38]];
const DEPTHS: [(usize, u16); 9] = [
    (2, 5),
    (6, 8),
    (12, 15),
    (18, 12),
    (24, 19),
    (30, 16),
    (36, 23),
    (42, 20),
    (48, 30),
];
const DEPTH_BITS: u16 = (1 << DEPTHS.len()) - 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    pub tokens: u16,
    /// Bitset of first-completion contract receipts.
    pub completed: u8,
    /// Dodge regeneration and healing upgrades respectively.
    pub ranks: [u8; 2],
    pub medkits: u8,
    depth_receipts: u16,
}
impl Default for Profile {
    fn default() -> Self {
        Self {
            tokens: 12,
            completed: 0,
            ranks: [0; 2],
            medkits: 0,
            depth_receipts: 0,
        }
    }
}

impl Profile {
    /// Returns the next price or None at the purchase cap.
    pub fn plot_depth(&self) -> usize {
        DEPTHS
            .iter()
            .enumerate()
            .filter(|(i, _)| self.depth_receipts & (1 << i) != 0)
            .map(|(_, (n, _))| *n)
            .max()
            .unwrap_or(0)
    }
    pub fn price(&self, item: usize) -> Option<u16> {
        match item {
            0 if self.medkits < MAX_MEDKITS => Some(MEDKIT_PRICE),
            1 | 2 => RANK_PRICES[item - 1]
                .get(usize::from(self.ranks[item - 1]))
                .copied(),
            _ => None,
        }
    }

    /// Does not spend anything on denial.
    pub fn buy(&mut self, item: usize) -> bool {
        let Some(cost) = self.price(item) else {
            return false;
        };
        let Some(left) = self.tokens.checked_sub(cost) else {
            return false;
        };
        self.tokens = left;
        match item {
            0 => self.medkits += 1,
            1 | 2 => self.ranks[item - 1] += 1,
            _ => unreachable!("price accepted an unknown item"),
        }
        true
    }

    pub fn consume_medkit(&mut self) -> bool {
        if let Some(after) = self.medkits.checked_sub(1) {
            self.medkits = after;
            true
        } else {
            false
        }
    }

    pub fn claim_contract(&mut self, ix: usize, reward: u16) -> bool {
        if ix >= CONTRACT_COUNT || !(1..=MAX_CONTRACT_REWARD).contains(&reward) {
            return false;
        }
        let bit = 1 << ix;
        if self.completed & bit != 0 {
            return false;
        }
        self.completed |= bit;
        self.credit(reward);
        true
    }

    /// Accepts the cleared room number in 1..=48, never the entered room.
    /// Paying earlier milestones as well allows existing saves to migrate when
    /// the first clear in this version occurs deep in a resumed campaign.
    pub fn claim_depth(&mut self, cleared: usize) -> bool {
        if !(1..=48).contains(&cleared) {
            return false;
        }
        let old = self.depth_receipts;
        for (i, (level, reward)) in DEPTHS.into_iter().enumerate() {
            if cleared >= level && self.depth_receipts & (1 << i) == 0 {
                self.depth_receipts |= 1 << i;
                self.credit(reward);
            }
        }
        self.depth_receipts != old
    }

    fn credit(&mut self, amount: u16) {
        self.tokens = self.tokens.saturating_add(amount).min(TOKEN_LIMIT);
    }

    pub fn encode(&self) -> String {
        format!(
            "sparkshaft-town-v1 {} {} {} {} {} {}\n",
            self.tokens,
            self.completed,
            self.ranks[0],
            self.ranks[1],
            self.medkits,
            self.depth_receipts,
        )
    }

    pub fn decode(text: &str) -> Option<Self> {
        if text.len() > 128 {
            return None;
        }
        let mut words = text.split_whitespace();
        if words.next()? != "sparkshaft-town-v1" {
            return None;
        }
        let p = Self {
            tokens: words.next()?.parse().ok()?,
            completed: words.next()?.parse().ok()?,
            ranks: [words.next()?.parse().ok()?, words.next()?.parse().ok()?],
            medkits: words.next()?.parse().ok()?,
            depth_receipts: words.next()?.parse().ok()?,
        };
        if words.next().is_some()
            || p.tokens > TOKEN_LIMIT
            || p.completed & !CONTRACT_BITS != 0
            || p.ranks.iter().any(|&r| r > MAX_RANK)
            || p.medkits > MAX_MEDKITS
            || p.depth_receipts & !DEPTH_BITS != 0
            || p.depth_receipts & p.depth_receipts.wrapping_add(1) != 0
        {
            return None;
        }
        Some(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nine_unique_in_town_people_have_two_distinct_lines() {
        assert_eq!(NPCS.len(), 9);
        assert_eq!(NPCS[8].name, "РУТА");
        for (i, npc) in NPCS.iter().enumerate() {
            assert!(npc.x > 20 && npc.x < 364 && npc.y > 44 && npc.y < 200);
            assert!(npc.lines.len() >= 2 && npc.lines[0] != npc.lines[1]);
            assert!(
                NPCS[..i]
                    .iter()
                    .all(|n| n.name != npc.name && n.role != npc.role)
            );
        }
    }

    #[test]
    fn contract_replay_and_old_depth_do_not_pay_twice() {
        let mut p = Profile::default();
        assert!(!p.claim_depth(1));
        assert!(p.claim_depth(12));
        assert_eq!(p.tokens, 12 + 5 + 8 + 15);
        assert!(p.claim_contract(0, 25));
        let frozen = p.clone();
        assert!(!p.claim_depth(6));
        assert!(!p.claim_depth(49));
        assert!(!p.claim_contract(0, 40));
        assert!(!p.claim_contract(1, 0));
        assert!(!p.claim_contract(6, 25));
        assert_eq!(p, frozen);
        assert_eq!(Profile::decode(&p.encode()), Some(p));
    }

    #[test]
    fn buys_and_uses_medkits_and_persists_permanent_upgrade() {
        let mut p = Profile::default();
        assert_eq!(p.price(0), Some(7));
        assert!(p.buy(0));
        assert!(!p.buy(0));
        assert_eq!(p.tokens, 5);
        assert!(p.consume_medkit());
        assert!(!p.consume_medkit());
        assert!(p.claim_contract(0, 70));
        for n in 1..=3 {
            assert!(p.buy(1));
            assert_eq!(p.ranks, [n, 0]);
        }
        assert_eq!(p.price(1), None);
        let frozen = p.clone();
        assert!(!p.buy(1) && !p.buy(3));
        assert_eq!(p, frozen);
        assert_eq!(Profile::decode(&p.encode()), Some(p));
    }

    #[test]
    fn malformed_save_is_rejected() {
        for invalid in [
            "sparkshaft-town-v0 123 0 0 0 0 0",
            "sparkshaft-town-v1 10001 0 0 0 0 0",
            "sparkshaft-town-v1 100 64 0 0 0 0",
            "sparkshaft-town-v1 100 0 4 0 0 0",
            "sparkshaft-town-v1 100 0 0 0 5 0",
            "sparkshaft-town-v1 100 0 0 0 0 2",
            "sparkshaft-town-v1 100 0 0 0 0 0 extra",
        ] {
            assert_eq!(Profile::decode(invalid), None);
        }
    }
}
