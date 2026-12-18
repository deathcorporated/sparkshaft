// SPDX-License-Identifier: GPL-3.0-only
//! Transactional, versioned blueprint shelf used by independently authored D/E/F catalogs.
use super::{Debit, Run};
use std::path::{Path, PathBuf};
pub(super) trait Catalog: Copy + Eq + 'static {
    const ALL: &'static [Self];
    const ROWS: usize = 4;
    const FILE: &'static str;
    const HEADER: &'static str;
    const CREDIT: u16;
    const DISABLED: &'static str;
    fn code(self) -> u8;
    fn from_code(n: u8) -> Option<Self>;
    fn price(self) -> u16;
    fn depth(self) -> usize;
    fn equipment(r: &mut Run, id: Option<Self>);
    fn bit(self) -> u32 {
        1 << self.code()
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Ledger<T: Catalog> {
    proof: u32,
    schematic: u32,
    built: u32,
    selected: Option<T>,
    debts: [Option<Debit>; 16],
}
impl<T: Catalog> Default for Ledger<T> {
    fn default() -> Self {
        Self {
            proof: 0,
            schematic: 0,
            built: 0,
            selected: None,
            debts: [None; 16],
        }
    }
}
impl<T: Catalog> Ledger<T> {
    fn purse(&self) -> u16 {
        self.proof.count_ones() as u16 * T::CREDIT
            - T::ALL
                .iter()
                .copied()
                .filter(|id| self.schematic & id.bit() != 0)
                .map(|id| id.price())
                .sum::<u16>()
    }
    fn encode(&self) -> String {
        let mut out = format!(
            "{}\n{} {} {} {}\n",
            T::HEADER,
            self.proof,
            self.schematic,
            self.built,
            self.selected.map_or(255, |id| id.code())
        );
        for d in self.debts.into_iter().take(T::ROWS) {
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
        if lines.next()? != T::HEADER {
            return None;
        }
        let [proof, schematic, built, slot]: [u32; 4] = lines
            .next()?
            .split_ascii_whitespace()
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()
            .ok()?
            .try_into()
            .ok()?;
        let slot = u8::try_from(slot).ok()?;
        let defined = T::ALL.iter().fold(0, |bits, &id| bits | id.bit());
        let selected = if slot == 255 {
            None
        } else {
            Some(T::from_code(slot)?)
        };
        if proof & !defined != 0
            || schematic & !proof != 0
            || built & !schematic != 0
            || selected.is_some_and(|id| built & id.bit() == 0)
        {
            return None;
        }
        let mut s = Self {
            proof,
            schematic,
            built,
            selected,
            debts: [None; 16],
        };
        for i in 0..T::ROWS {
            let row = lines.next()?;
            let Some(id) = T::from_code(i as u8) else {
                if row != "-" {
                    return None;
                }
                continue;
            };
            if row == "-" {
                if built & id.bit() != 0 {
                    return None;
                }
            } else {
                if built & id.bit() == 0 {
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
                    || d.depth < id.depth()
                    || d.depth > sparkshaft::delve_layout::ROOM_COUNT
                    || !(1..=3).contains(&d.used)
                {
                    return None;
                }
                s.debts[id.code() as usize] = Some(d);
            }
        }
        (lines.next().is_none() && s.encode() == raw).then_some(s)
    }
}
pub(super) struct Shelf<T: Catalog> {
    pub(super) path: Option<PathBuf>,
    blocked: bool,
    ledger: Ledger<T>,
}
impl<T: Catalog> Default for Shelf<T> {
    fn default() -> Self {
        Self {
            path: None,
            blocked: false,
            ledger: Ledger::default(),
        }
    }
}
impl<T: Catalog> Shelf<T> {
    pub(super) fn load(anchor: Option<&Path>) -> Self {
        let path = anchor.map(|p| p.with_file_name(T::FILE));
        let ledger = match path.as_ref().map(std::fs::read_to_string).transpose() {
            Ok(Some(raw)) => Ledger::decode(&raw),
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => None,
            _ => Some(Ledger::default()),
        };
        Self {
            path,
            blocked: ledger.is_none(),
            ledger: ledger.unwrap_or_default(),
        }
    }
    fn commit(&mut self, next: Ledger<T>) -> Result<(), &'static str> {
        if self.blocked {
            return Err(T::DISABLED);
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
    pub(super) fn observe(&mut self, proof: impl Into<u32>) -> Result<(), &'static str> {
        if self.blocked {
            return Err(T::DISABLED);
        }
        let proof = proof.into() & T::ALL.iter().fold(0, |bits, &id| bits | id.bit());
        if proof & !self.ledger.proof == 0 {
            return Ok(());
        }
        let mut next = self.ledger.clone();
        next.proof |= proof;
        self.commit(next)
    }
    pub(super) fn purse(&self) -> u16 {
        self.ledger.purse()
    }
    pub(super) fn equipped(&self) -> bool {
        !self.blocked && self.ledger.selected.is_some()
    }
    pub(super) fn status(&self, id: T) -> &'static str {
        let bit = id.bit();
        if self.ledger.selected == Some(id) {
            "В КОМПЛЕКТЕ"
        } else if self.ledger.built & bit != 0 {
            "СОБРАНО"
        } else if self.ledger.schematic & bit != 0 {
            "ЧЕРТЁЖ"
        } else if self.ledger.proof & bit != 0 {
            "К ПОКУПКЕ"
        } else {
            "НЕТ ПЕЧАТИ"
        }
    }
    pub(super) fn apply(&self, r: &mut Run) {
        if !r.is_campaign() || self.blocked {
            T::equipment(r, None);
            return;
        }
        for d in self
            .ledger
            .debts
            .iter()
            .flatten()
            .filter(|d| d.seed == r.run_seed)
        {
            r.fusion.restore_wave_a_debit(d.depth, d.used);
        }
        T::equipment(r, self.ledger.selected);
    }
    pub(super) fn transact(
        &mut self,
        r: &mut Run,
        id: T,
        town: bool,
    ) -> Result<(&'static str, bool), &'static str> {
        if self.blocked {
            return Err(T::DISABLED);
        }
        let mut next = self.ledger.clone();
        let bit = id.bit();
        if town {
            let msg = if next.built & bit != 0 {
                next.selected = (next.selected != Some(id)).then_some(id);
                "КОМПЛЕКТ ОБНОВЛЁН"
            } else if next.schematic & bit != 0 {
                return Err("ЧЕРТЁЖ ЖДЁТ ЗАРЯД ВЕРСТАКА");
            } else if next.proof & bit == 0 {
                return Err("НУЖНА ИМЕННАЯ КВИТАНЦИЯ СТРАЖА");
            } else if next.purse() < id.price() {
                return Err("НЕ ХВАТАЕТ МАРОК");
            } else {
                next.schematic |= bit;
                "ЧЕРТЁЖ КУПЛЕН"
            };
            self.commit(next)?;
            return Ok((msg, false));
        }
        if next.schematic & bit == 0 {
            return Err("НЕТ ЧЕРТЕЖА");
        }
        if next.built & bit != 0 {
            return Err("УЖЕ СОБРАНО");
        }
        if r.earned_depth() < id.depth() {
            return Err("ВЕРСТАК СЛИШКОМ ВЫСОКО");
        }
        if !super::bench(r) {
            return Err("НУЖЕН СВОБОДНЫЙ ВЕРСТАК");
        }
        let mut fusion = r.fusion.clone();
        let paid =
            sparkshaft::delve::masterwork_c::fabricate(&mut fusion).map_err(|_| "ЗАРЯДОВ НЕТ")?;
        next.built |= bit;
        next.selected = Some(id);
        next.debts[id.code() as usize] = Some(Debit {
            seed: r.run_seed,
            depth: r.earned_depth(),
            used: 3 - paid.remaining,
        });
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
