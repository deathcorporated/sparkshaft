// SPDX-License-Identifier: GPL-3.0-only
use super::{Debit, Run};
use sparkshaft::delve::masterwork_d::{Cue, Id};
use std::path::{Path, PathBuf};
pub(super) const FILE: &str = "master-wave-d-v1.txt";
const CREDIT: u16 = 30;
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Ledger {
    proof: u8,
    schematic: u8,
    built: u8,
    selected: Option<Id>,
    debts: [Option<Debit>; 4],
}
impl Ledger {
    fn purse(&self) -> u16 {
        self.proof.count_ones() as u16 * CREDIT
            - Id::ALL
                .into_iter()
                .filter(|id| self.schematic & id.bit() != 0)
                .map(|id| id.spec().price)
                .sum::<u16>()
    }
    fn encode(&self) -> String {
        let mut out = format!(
            "sparkshaft-master-wave-d-v1\n{} {} {} {}\n",
            self.proof,
            self.schematic,
            self.built,
            self.selected.map_or(255, |id| id as u8)
        );
        for d in self.debts {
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
        if lines.next()? != "sparkshaft-master-wave-d-v1" {
            return None;
        }
        let [proof, schematic, built, slot]: [u8; 4] = lines
            .next()?
            .split_ascii_whitespace()
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()
            .ok()?
            .try_into()
            .ok()?;
        let selected = if slot == 255 {
            None
        } else {
            Some(Id::from_code(slot)?)
        };
        if proof > 15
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
            debts: [None; 4],
        };
        for id in Id::ALL {
            let row = lines.next()?;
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
                    || d.depth < id.spec().depth
                    || d.depth > sparkshaft::delve_layout::ROOM_COUNT
                    || !(1..=3).contains(&d.used)
                {
                    return None;
                }
                s.debts[id as usize] = Some(d);
            }
        }
        (lines.next().is_none() && s.encode() == raw).then_some(s)
    }
}
#[derive(Default)]
pub(super) struct Shelf {
    pub(super) path: Option<PathBuf>,
    blocked: bool,
    ledger: Ledger,
}
impl Shelf {
    pub(super) fn load(anchor: Option<&Path>) -> Self {
        let path = anchor.map(|p| p.with_file_name(FILE));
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
    fn commit(&mut self, next: Ledger) -> Result<(), &'static str> {
        if self.blocked {
            return Err("ЖУРНАЛ D НЕ ЧИТАЕТСЯ");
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
    pub(super) fn observe(&mut self, proof: u8) -> Result<(), &'static str> {
        if self.blocked {
            return Err("ЖУРНАЛ D НЕ ЧИТАЕТСЯ");
        }
        if proof & !self.ledger.proof == 0 {
            return Ok(());
        }
        let mut next = self.ledger.clone();
        next.proof |= proof & 15;
        self.commit(next)
    }
    pub(super) fn purse(&self) -> u16 {
        self.ledger.purse()
    }
    pub(super) fn equipped(&self) -> bool {
        !self.blocked && self.ledger.selected.is_some()
    }
    pub(super) fn status(&self, id: Id) -> &'static str {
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
            r.equip_workshop_d(None);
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
        r.equip_workshop_d(self.ledger.selected);
        if self.ledger.selected.is_some() {
            r.equip_workshop_c(None);
            // Deactivate B without editing its independent equipped preference.
            r.equip_wave_b(None, &Default::default());
        }
    }
    pub(super) fn transact(
        &mut self,
        r: &mut Run,
        id: Id,
        town: bool,
    ) -> Result<(&'static str, bool), &'static str> {
        if self.blocked {
            return Err("ЖУРНАЛ D НЕ ЧИТАЕТСЯ");
        }
        let mut next = self.ledger.clone();
        let bit = id.bit();
        let spec = id.spec();
        if town {
            let msg = if next.built & bit != 0 {
                next.selected = (next.selected != Some(id)).then_some(id);
                "КОМПЛЕКТ ОБНОВЛЁН"
            } else if next.schematic & bit != 0 {
                return Err("ЧЕРТЁЖ ЖДЁТ ЗАРЯД ВЕРСТАКА");
            } else if next.proof & bit == 0 {
                return Err("НУЖНА ИМЕННАЯ КВИТАНЦИЯ СТРАЖА");
            } else if next.purse() < spec.price {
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
        if r.earned_depth() < spec.depth {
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
        next.debts[id as usize] = Some(Debit {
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

pub(super) fn sigil(out: &mut [u8], id: Id, x: i32, y: i32) {
    use crate::font;
    let r = font::rect;
    let brass = 0xd7a368;
    let mint = 0x9edfd7;
    let coal = 0x15212d;
    r(out, x, y, 12, 11, coal);
    match id {
        Id::Coil => {
            for k in [2, 5, 8] {
                r(out, x + k, y + 2, 2, 7, brass);
            }
            r(out, x + 1, y + 4, 10, 2, mint);
        }
        Id::Wedge => {
            r(out, x + 1, y + 8, 10, 2, brass);
            r(out, x + 3, y + 6, 7, 2, brass);
            r(out, x + 5, y + 3, 4, 3, mint);
        }
        Id::Lantern => {
            r(out, x + 3, y + 2, 7, 7, brass);
            r(out, x + 5, y + 3, 3, 5, mint);
            r(out, x + 6, y + 1, 2, 1, mint);
        }
        Id::Delay => {
            r(out, x + 2, y + 2, 8, 7, brass);
            r(out, x + 3, y + 3, 6, 5, coal);
            r(out, x + 5, y + 3, 2, 4, mint);
            r(out, x + 6, y + 6, 2, 1, mint);
        }
    }
}
pub(super) fn combat(out: &mut [u8], r: &Run, bind: &str) {
    let Some(id) = r.workshop_d.selected() else {
        return;
    };
    use crate::{font, hi_canvas::Canvas};
    let mut c = Canvas::new(out);
    let p = |(x, y): (f32, f32)| ((x * 4.).round() as i32, (y * 4.).round() as i32);
    let mint = 0x9edfd7;
    let brass = 0xd39b6b;
    let hint = match r.workshop_d.cue() {
        Some(Cue::Aperture { at, normal, .. }) => {
            let (x, y) = p(at);
            let a = (-normal.1 * 34.) as i32;
            let b = (normal.0 * 34.) as i32;
            c.line(x + a, y + b, x - a, y - b, mint);
            for (u, v) in [(x + a, y + b), (x - a, y - b)] {
                c.rect(u - 3, v - 3, 7, 7, brass);
            }
            "ЛОВЛЮ СНАРЯД / СТОЙ"
        }
        Some(Cue::Captured { .. }) => {
            let (x, y) = p((r.px, r.py - 11.));
            c.poly(
                &[(x, y - 9), (x + 6, y - 1), (x, y + 9), (x - 6, y + 1)],
                mint,
            );
            "ВЫПУСТИТЬ ЗАРЯД"
        }
        Some(Cue::Wedge { at, .. }) => {
            let (x, y) = p(at);
            c.poly(
                &[
                    (x - 17, y + 9),
                    (x + 17, y + 9),
                    (x + 6, y - 11),
                    (x - 5, y - 11),
                ],
                brass,
            );
            c.line(x - 10, y + 4, x + 12, y + 4, mint);
            "ПЛИТА ЖДЁТ РЫВОК"
        }
        Some(Cue::Lamp { at, .. } | Cue::Committed { at, .. }) => {
            let (x, y) = p(at);
            c.rect(x - 9, y - 16, 18, 27, brass);
            c.rect(x - 6, y - 13, 12, 11, mint);
            c.line(x - 13, y + 10, x + 13, y + 10, brass);
            "ФОНАРЬ: ЛОЖНАЯ ЦЕЛЬ"
        }
        Some(Cue::DelayReady { target, .. }) => {
            if let Some(e) = r.enemies.get(target) {
                let (x, y) = p((e.x, e.y - 11.));
                c.rect(x - 9, y - 8, 18, 16, brass);
                c.rect(x - 6, y - 5, 12, 10, 0x15212d);
                c.line(x, y - 4, x, y + 1, mint);
                c.line(x, y + 1, x + 5, y + 2, mint);
            }
            "ЗАДЕРЖАТЬ ЗАМАХ"
        }
        None if r.workshop_d.cooldown() > 0 => "ПЕРЕЗАРЯДКА",
        None => id.spec().name,
    };
    font::rect(out, 9, 190, 154, 11, 0x202c34);
    font::label(out, &format!("{bind}: {hint}"), 14, 192, 1, 0xefd1a5);
}
