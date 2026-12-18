// SPDX-License-Identifier: GPL-3.0-only
//! Receipts for the B drawer are separate from A/C and the vanilla bank.
use super::{Debit, Run};
use sparkshaft::delve::supercraft_wave_b::{Award, Error, Id, Stock};
use std::path::{Path, PathBuf};

pub(super) const FILE: &str = "master-wave-b-v1.txt";
const CREDIT: u16 = 32;
pub(super) const PROOFS: [u8; 4] = [14, 15, 16, 17];
#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct Ledger {
    proofs: u8,
    selected: Option<Id>,
    stock: Stock,
    bills: [Option<Debit>; 4],
}
impl Ledger {
    fn purse(&self) -> u16 {
        self.proofs.count_ones() as u16 * CREDIT
            - Id::ALL
                .into_iter()
                .filter(|&id| self.stock.bought(id))
                .map(|id| id.spec().price)
                .sum::<u16>()
    }
    fn encode(&self) -> String {
        let mut out = format!(
            "sparkshaft-master-wave-b-v1\n{} {} {}\n",
            self.proofs,
            self.selected.map_or(255, |id| id as u8),
            self.stock.encode()
        );
        for d in self.bills {
            if let Some(d) = d {
                out.push_str(&format!("{},{},{}\n", d.seed, d.depth, d.used));
            } else {
                out.push_str("-\n");
            }
        }
        out
    }
    fn decode(raw: &str) -> Option<Self> {
        let mut lines = raw.lines();
        if lines.next()? != "sparkshaft-master-wave-b-v1" {
            return None;
        }
        let [proofs, selected, stock]: [&str; 3] = lines
            .next()?
            .split_ascii_whitespace()
            .collect::<Vec<_>>()
            .try_into()
            .ok()?;
        let proofs: u8 = proofs.parse().ok()?;
        let code: u8 = selected.parse().ok()?;
        let selected = if code == 255 {
            None
        } else {
            Some(Id::ALL.into_iter().find(|id| *id as u8 == code)?)
        };
        let stock = Stock::decode(stock)?;
        let mut out = Self {
            proofs,
            selected,
            stock,
            bills: [None; 4],
        };
        if proofs > 15
            || Id::ALL
                .into_iter()
                .any(|id| out.stock.bought(id) && proofs & id.bit() == 0)
            || selected.is_some_and(|id| !out.stock.owns(id))
        {
            return None;
        }
        // Roundtrip authenticates that material sets are exactly backed by the recorded proofs.
        let mut check = Stock::default();
        for (i, id) in Id::ALL.into_iter().enumerate() {
            if proofs & id.bit() != 0 {
                check.grant(Award::DispatcherBoss(4 + i as u8));
            }
            let row = lines.next()?;
            if row == "-" {
                if out.stock.owns(id) {
                    return None;
                }
                continue;
            }
            if !out.stock.owns(id) {
                return None;
            }
            let [seed, depth, used]: [&str; 3] =
                row.split(',').collect::<Vec<_>>().try_into().ok()?;
            let d = Debit {
                seed: seed.parse().ok()?,
                depth: depth.parse().ok()?,
                used: used.parse().ok()?,
            };
            if d.seed == 0
                || d.depth < id.spec().depth
                || d.depth > sparkshaft::delve_layout::ROOM_COUNT
                || !(1..=3).contains(&d.used)
            {
                return None;
            }
            out.bills[i] = Some(d);
        }
        if lines.next().is_some()
            || out.encode() != raw
            || check
                .materials()
                .into_iter()
                .zip(out.stock.materials())
                .any(|(expected, recorded)| {
                    expected != recorded + out.bills.iter().flatten().count() as u8
                })
        {
            return None;
        }
        let expected_receipts = check.encode().rsplit(':').next()?.parse::<u8>().ok()?;
        let actual_receipts = out.stock.encode().rsplit(':').next()?.parse::<u8>().ok()?;
        (expected_receipts == actual_receipts).then_some(out)
    }
}
#[derive(Default)]
pub(super) struct Shelf {
    pub(super) path: Option<PathBuf>,
    ledger: Ledger,
    blocked: bool,
}
impl Shelf {
    pub(super) fn load(anchor: Option<&Path>) -> Self {
        let path = anchor.map(|p| p.with_file_name(FILE));
        let ledger = match path.as_ref().map(std::fs::read_to_string).transpose() {
            Ok(Some(s)) => Ledger::decode(&s),
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => None,
            _ => Some(Ledger::default()),
        };
        Self {
            path,
            blocked: ledger.is_none(),
            ledger: ledger.unwrap_or_default(),
        }
    }
    fn commit(&mut self, next: Ledger) -> Result<(), &'static str> {
        if self.blocked {
            return Err("ЖУРНАЛ B НЕ ЧИТАЕТСЯ");
        }
        if self
            .path
            .as_ref()
            .is_some_and(|p| crate::save_to(p, &next.encode()).is_err())
        {
            return Err("ЗАПИСЬ НЕ УДАЛАСЬ / НИЧЕГО НЕ СПИСАНО");
        }
        self.ledger = next;
        Ok(())
    }
    pub(super) fn observe(&mut self, proofs: u8) -> Result<(), &'static str> {
        if self.blocked {
            return Err("ЖУРНАЛ B НЕ ЧИТАЕТСЯ");
        }
        if proofs & !self.ledger.proofs == 0 {
            return Ok(());
        }
        let mut next = self.ledger.clone();
        for (i, id) in Id::ALL.into_iter().enumerate() {
            if proofs & id.bit() != 0 {
                next.stock.grant(Award::DispatcherBoss(4 + i as u8));
            }
        }
        next.proofs |= proofs;
        self.commit(next)
    }
    pub(super) fn equipped(&self) -> bool {
        !self.blocked && self.ledger.selected.is_some()
    }
    pub(super) fn apply(&self, r: &mut Run) {
        let active = !self.blocked && r.is_campaign();
        if active {
            for d in self
                .ledger
                .bills
                .iter()
                .flatten()
                .filter(|d| d.seed == r.run_seed)
            {
                r.fusion.restore_wave_a_debit(d.depth, d.used);
            }
        }
        let selected = if active { self.ledger.selected } else { None };
        r.equip_wave_b(selected, &self.ledger.stock);
        if selected.is_some() {
            r.equip_workshop_c(None);
        }
    }
    pub(super) fn purse(&self) -> u16 {
        self.ledger.purse()
    }
    pub(super) fn status(&self, id: Id) -> &'static str {
        if self.ledger.selected == Some(id) {
            "В КОМПЛЕКТЕ"
        } else if self.ledger.stock.owns(id) {
            "СОБРАНО"
        } else if self.ledger.stock.bought(id) {
            "ЧЕРТЁЖ"
        } else if self.ledger.proofs & id.bit() != 0 {
            "К ПОКУПКЕ"
        } else {
            "НЕТ ПЕЧАТИ"
        }
    }
    pub(super) fn transact(
        &mut self,
        r: &mut Run,
        id: Id,
        town: bool,
    ) -> Result<(&'static str, bool), &'static str> {
        if self.blocked {
            return Err("ЖУРНАЛ B НЕ ЧИТАЕТСЯ");
        }
        let mut next = self.ledger.clone();
        if town {
            let msg = if next.stock.owns(id) {
                next.selected = (next.selected != Some(id)).then_some(id);
                "КОМПЛЕКТ ОБНОВЛЁН"
            } else if next.stock.bought(id) {
                return Err("ЧЕРТЁЖ ЖДЁТ ЗАРЯД ВЕРСТАКА");
            } else if next.proofs & id.bit() == 0 {
                return Err("НУЖНА ИМЕННАЯ КВИТАНЦИЯ СТРАЖА");
            } else if !next.stock.buy(id, &mut self.purse()) {
                return Err("НЕ ХВАТАЕТ МАРОК");
            } else {
                "ЧЕРТЁЖ КУПЛЕН"
            };
            self.commit(next)?;
            return Ok((msg, false));
        }
        if !super::bench(r) {
            return Err("НУЖЕН СВОБОДНЫЙ ВЕРСТАК");
        }
        let mut fusion = r.fusion.clone();
        let paid = next
            .stock
            .craft(id, r.earned_depth(), &r.build, &mut fusion)
            .map_err(|e| match e {
                Error::Blueprint => "НЕТ ЧЕРТЕЖА",
                Error::Duplicate => "УЖЕ СОБРАНО",
                Error::Depth => "ВЕРСТАК СЛИШКОМ ВЫСОКО",
                Error::Material => "НЕ ХВАТАЕТ НАБОРА МАТЕРИАЛОВ",
                Error::Pairs => "НУЖНЫ ОБЕ УКАЗАННЫЕ ПАРЫ МОДУЛЕЙ",
                Error::Bench => "ЗАРЯДОВ НЕТ",
            })?;
        next.bills[id as usize - 4] = Some(Debit {
            seed: r.run_seed,
            depth: r.earned_depth(),
            used: 3 - paid.remaining,
        });
        next.selected = Some(id);
        self.commit(next)?;
        r.fusion = fusion;
        r.craft_count = r.craft_count.saturating_add(1);
        self.apply(r);
        if paid.blue_burst {
            r.bench_burst = 60;
        }
        Ok(("СОБРАНО / ОДИН ЗАРЯД ВЕРСТАКА", paid.blue_burst))
    }
}
