// SPDX-License-Identifier: GPL-3.0-only
//! Wave C maintains its own active-profile ledger. Dispatcher proofs—not
//! opening the panel—provide each material. Save and bench debit commit together.
use super::{ArenaPlay, Bind, Controls, Input, Mode, Run, TownKeys};
use bevy::prelude::{ButtonInput, KeyCode};
use sparkshaft::delve::masterwork_c::{Id, PROOF_BASE, Trace};
use std::path::{Path, PathBuf};

pub(super) const FILE: &str = "master-wave-c-v1.txt";
const CREDIT: u16 = 20;
#[path = "masterwork_b_runtime.rs"]
mod sheet_b;
#[path = "masterwork_d_runtime.rs"]
mod sheet_d;
#[path = "masterwork_e_runtime.rs"]
mod sheet_e;
#[path = "masterwork_f_runtime.rs"]
mod sheet_f;
use sparkshaft::delve::masterwork_f::Id as IdF;
#[path = "masterwork_late_runtime.rs"]
mod late;
#[path = "masterwork_shelf.rs"]
mod shelf_kernel;
use shelf_kernel::Catalog;
use sparkshaft::delve::masterwork_d::Id as IdD;
use sparkshaft::delve::masterwork_e::Id as IdE;
use sparkshaft::delve::supercraft_wave_b::Id as IdB;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Debit {
    seed: u64,
    depth: usize,
    used: u8,
}

#[derive(Clone, Default, Debug, Eq, PartialEq)]
struct Ledger {
    proofs: u8,
    bought: u8,
    made: u8,
    selected: Option<Id>,
    bills: [Option<Debit>; 4],
}

impl Ledger {
    fn price(&self) -> u16 {
        Id::ALL
            .into_iter()
            .filter(|id| self.bought & id.bit() != 0)
            .map(|id| id.spec().price)
            .sum()
    }
    fn purse(&self) -> u16 {
        (self.proofs.count_ones() as u16 * CREDIT).saturating_sub(self.price())
    }
    fn encode(&self) -> String {
        let mut s = format!(
            "sparkshaft-master-wave-c-v1\n{} {} {} {}\n",
            self.proofs,
            self.bought,
            self.made,
            self.selected.map_or(255, |id| id as u8)
        );
        for d in self.bills {
            if let Some(d) = d {
                s.push_str(&format!("{},{},{}\n", d.seed, d.depth, d.used));
            } else {
                s.push_str("-\n");
            }
        }
        s
    }
    fn decode(raw: &str) -> Option<Self> {
        let mut lines = raw.lines();
        if lines.next()? != "sparkshaft-master-wave-c-v1" {
            return None;
        }
        let h = lines
            .next()?
            .split_ascii_whitespace()
            .map(str::parse::<u8>)
            .collect::<Result<Vec<_>, _>>()
            .ok()?;
        let [proofs, bought, made, slot]: [u8; 4] = h.try_into().ok()?;
        let selected = if slot == 255 {
            None
        } else {
            Some(Id::from_code(slot)?)
        };
        if proofs & !15 != 0
            || bought & !proofs != 0
            || made & !bought != 0
            || selected.is_some_and(|id| made & id.bit() == 0)
        {
            return None;
        }
        let mut s = Self {
            proofs,
            bought,
            made,
            selected,
            bills: [None; 4],
        };
        if s.price() > proofs.count_ones() as u16 * CREDIT {
            return None;
        }
        for id in Id::ALL {
            let row = lines.next()?;
            if row == "-" {
                if made & id.bit() != 0 {
                    return None;
                }
                continue;
            }
            if made & id.bit() == 0 {
                return None;
            }
            let mut fields = row.split(',');
            let d = Debit {
                seed: fields.next()?.parse().ok()?,
                depth: fields.next()?.parse().ok()?,
                used: fields.next()?.parse().ok()?,
            };
            if fields.next().is_some()
                || d.seed == 0
                || d.depth < id.spec().depth
                || d.depth > sparkshaft::delve_layout::ROOM_COUNT
                || !(1..=3).contains(&d.used)
            {
                return None;
            }
            s.bills[id as usize] = Some(d);
        }
        if lines.next().is_some() || s.encode() != raw {
            return None;
        }
        Some(s)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Town,
    Bench,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Sheet {
    #[default]
    C,
    B,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
}
impl Sheet {
    const ALL: [Self; 9] = [
        Self::C,
        Self::B,
        Self::D,
        Self::E,
        Self::F,
        Self::G,
        Self::H,
        Self::I,
        Self::J,
    ];
    fn step(self, delta: i32) -> Self {
        Self::ALL[(self as i32 + delta).rem_euclid(Self::ALL.len() as i32) as usize]
    }
    fn title(self) -> String {
        let c = match self {
            Self::C => 'C',
            Self::B => 'B',
            Self::D => 'D',
            Self::E => 'E',
            Self::F => 'F',
            Self::G => 'G',
            Self::H => 'H',
            Self::I => 'I',
            Self::J => 'J',
        };
        format!(
            "СХЕМЫ / ЛИСТ {c}  {}/{}",
            self as usize + 1,
            Self::ALL.len()
        )
    }
    fn late(self) -> Option<[late::Id; 4]> {
        match self {
            Self::G => Some(late::SHEET_G),
            Self::H => Some(late::SHEET_H),
            Self::I => Some(late::SHEET_I),
            Self::J => Some(late::SHEET_J),
            _ => None,
        }
    }
}

#[derive(Default)]
pub(super) struct Session {
    path: Option<PathBuf>,
    ledger: Ledger,
    blocked: bool,
    sheet_b: sheet_b::Shelf,
    sheet_d: sheet_d::Shelf,
    sheet_e: sheet_e::Shelf,
    sheet_f: sheet_f::Shelf,
    late: late::Shelf,
    sheet: Sheet,
    page: Option<Page>,
    cursor: usize,
    armed: bool,
    notice: Option<&'static str>,
}

impl Session {
    pub fn load(anchor: Option<&Path>) -> Self {
        let path = anchor.map(|p| p.with_file_name(FILE));
        let raw = path.as_ref().map(std::fs::read_to_string).transpose();
        let data = match raw {
            Ok(Some(raw)) => Ledger::decode(&raw),
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => None,
            _ => Some(Ledger::default()),
        };
        Self {
            path,
            blocked: data.is_none(),
            ledger: data.unwrap_or_default(),
            sheet_b: sheet_b::Shelf::load(anchor),
            sheet_d: sheet_d::Shelf::load(anchor),
            sheet_e: sheet_e::Shelf::load(anchor),
            sheet_f: sheet_f::Shelf::load(anchor),
            late: late::Shelf::load(anchor),
            ..Self::default()
        }
    }

    fn commit(&mut self, next: Ledger) -> bool {
        if self.blocked
            || self
                .path
                .as_ref()
                .is_some_and(|p| crate::save_to(p, &next.encode()).is_err())
        {
            self.notice = Some("ЗАПИСЬ НЕ УДАЛАСЬ / НИЧЕГО НЕ СПИСАНО");
            return false;
        }
        self.ledger = next;
        true
    }

    fn observe(&mut self, bits: u8) -> bool {
        if bits & !self.ledger.proofs == 0 {
            return true;
        }
        let mut changed = self.ledger.clone();
        changed.proofs |= bits & 15;
        self.commit(changed)
    }

    pub fn apply(&self, r: &mut Run) {
        if !r.is_campaign() || self.blocked {
            self.sheet_b.apply(r);
            self.sheet_d.apply(r);
            self.sheet_e.apply(r);
            self.sheet_f.apply(r);
            self.late.apply(r);
            return;
        }
        for d in self
            .ledger
            .bills
            .into_iter()
            .flatten()
            .filter(|d| d.seed == r.run_seed)
        {
            r.fusion.restore_wave_a_debit(d.depth, d.used);
        }
        r.equip_workshop_c(self.ledger.selected);
        self.sheet_b.apply(r);
        self.sheet_d.apply(r);
        self.sheet_e.apply(r);
        self.sheet_f.apply(r);
        self.late.apply(r);
    }

    pub fn close(&mut self) {
        self.page = None;
        self.armed = false;
    }

    pub fn open(&self) -> bool {
        self.page.is_some()
    }

    fn finish_action(&mut self, result: Result<(&'static str, bool), &'static str>) {
        self.notice = Some(match result {
            Ok((msg, burst)) => {
                if burst {
                    self.close();
                }
                msg
            }
            Err(msg) => msg,
        });
    }
    fn action(&mut self, r: &mut Run) {
        if let Some(ids) = self.sheet.late() {
            let result = self
                .late
                .transact(r, ids[self.cursor], self.page == Some(Page::Town));
            self.finish_action(result);
            return;
        }
        let late_selected = self.late.equipped();
        if self.sheet == Sheet::F {
            let id = IdF::ALL[self.cursor];
            if self.page == Some(Page::Town)
                && late_selected
                && matches!(self.sheet_f.status(id), "СОБРАНО" | "В КОМПЛЕКТЕ")
            {
                self.notice = Some("СНАЧАЛА СНИМИ ПОЗДНИЙ КОМПЛЕКТ");
                return;
            }
            let result = self.sheet_f.transact(r, id, self.page == Some(Page::Town));
            self.finish_action(result);
            self.late.apply(r);
            return;
        }
        if self.sheet == Sheet::E {
            let id = IdE::ALL[self.cursor];
            if self.page == Some(Page::Town)
                && (self.sheet_f.equipped() || late_selected)
                && matches!(self.sheet_e.status(id), "СОБРАНО" | "В КОМПЛЕКТЕ")
            {
                self.notice = Some(if late_selected {
                    "СНАЧАЛА СНИМИ ПОЗДНИЙ КОМПЛЕКТ"
                } else {
                    "СНАЧАЛА СНИМИ КОМПЛЕКТ F"
                });
                return;
            }
            let result = self.sheet_e.transact(r, id, self.page == Some(Page::Town));
            self.finish_action(result);
            self.sheet_f.apply(r);
            self.late.apply(r);
            return;
        }
        if self.sheet == Sheet::D {
            let id = IdD::ALL[self.cursor];
            if self.page == Some(Page::Town)
                && (self.sheet_e.equipped() || self.sheet_f.equipped() || late_selected)
                && matches!(self.sheet_d.status(id), "СОБРАНО" | "В КОМПЛЕКТЕ")
            {
                self.notice = Some(if late_selected {
                    "СНАЧАЛА СНИМИ ПОЗДНИЙ КОМПЛЕКТ"
                } else if self.sheet_f.equipped() {
                    "СНАЧАЛА СНИМИ КОМПЛЕКТ F"
                } else {
                    "СНАЧАЛА СНИМИ КОМПЛЕКТ E"
                });
                return;
            }
            let result = self.sheet_d.transact(r, id, self.page == Some(Page::Town));
            self.finish_action(result);
            self.sheet_e.apply(r);
            self.sheet_f.apply(r);
            self.late.apply(r);
            return;
        }
        if self.sheet == Sheet::B {
            let id = IdB::ALL[self.cursor];
            if self.page == Some(Page::Town)
                && (self.sheet_d.equipped()
                    || self.sheet_e.equipped()
                    || self.sheet_f.equipped()
                    || late_selected)
                && matches!(self.sheet_b.status(id), "СОБРАНО" | "В КОМПЛЕКТЕ")
            {
                self.notice = Some(if late_selected {
                    "СНАЧАЛА СНИМИ ПОЗДНИЙ КОМПЛЕКТ"
                } else if self.sheet_f.equipped() {
                    "СНАЧАЛА СНИМИ КОМПЛЕКТ F"
                } else if self.sheet_e.equipped() {
                    "СНАЧАЛА СНИМИ КОМПЛЕКТ E"
                } else {
                    "СНАЧАЛА СНИМИ КОМПЛЕКТ D"
                });
                return;
            }
            let attempt = self.sheet_b.transact(r, id, self.page == Some(Page::Town));
            self.finish_action(attempt);
            self.sheet_d.apply(r);
            self.sheet_e.apply(r);
            self.sheet_f.apply(r);
            self.late.apply(r);
            return;
        }
        let id = Id::ALL[self.cursor];
        let bit = id.bit();
        let mut next = self.ledger.clone();
        if self.blocked {
            self.notice = Some("ЖУРНАЛ C НЕ ЧИТАЕТСЯ");
            return;
        }
        if self.page == Some(Page::Town) {
            if next.made & bit != 0 {
                if late_selected {
                    self.notice = Some("СНАЧАЛА СНИМИ ПОЗДНИЙ КОМПЛЕКТ");
                    return;
                }
                if self.sheet_f.equipped() {
                    self.notice = Some("СНАЧАЛА СНИМИ КОМПЛЕКТ F");
                    return;
                }
                if self.sheet_e.equipped() {
                    self.notice = Some("СНАЧАЛА СНИМИ КОМПЛЕКТ E");
                    return;
                }
                if self.sheet_d.equipped() {
                    self.notice = Some("СНАЧАЛА СНИМИ КОМПЛЕКТ D");
                    return;
                }
                if self.sheet_b.equipped() {
                    self.notice = Some("СНАЧАЛА СНИМИ КОМПЛЕКТ B");
                    return;
                }
                next.selected = (next.selected != Some(id)).then_some(id);
                if self.commit(next) {
                    self.notice = Some("КОМПЛЕКТ ОБНОВЛЁН");
                }
            } else if next.bought & bit != 0 {
                self.notice = Some("ЧЕРТЁЖ ЖДЁТ ЗАРЯД ВЕРСТАКА");
            } else if next.proofs & bit == 0 {
                self.notice = Some("НУЖНА ИМЕННАЯ КВИТАНЦИЯ СТРАЖА");
            } else if next.purse() < id.spec().price {
                self.notice = Some("НЕ ХВАТАЕТ МАРОК");
            } else {
                next.bought |= bit;
                if self.commit(next) {
                    self.notice = Some("ЧЕРТЁЖ КУПЛЕН");
                }
            }
            return;
        }
        if next.made & bit != 0 {
            self.notice = Some("УЖЕ СОБРАНО");
            return;
        }
        if next.bought & bit == 0 || next.proofs & bit == 0 {
            self.notice = Some("НЕТ ЧЕРТЕЖА ИЛИ КВИТАНЦИИ");
            return;
        }
        if r.earned_depth() < id.spec().depth {
            self.notice = Some("ВЕРСТАК СЛИШКОМ ВЫСОКО");
            return;
        }
        if !bench(r) {
            self.notice = Some("НУЖЕН СВОБОДНЫЙ ВЕРСТАК");
            return;
        }
        let mut fusion = r.fusion.clone();
        let Some(paid) = try_bench(&mut fusion) else {
            self.notice = Some("ЗАРЯДОВ НЕТ");
            return;
        };
        next.made |= bit;
        next.selected = Some(id);
        next.bills[id as usize] = Some(Debit {
            seed: r.run_seed,
            depth: r.earned_depth(),
            used: 3 - paid.remaining,
        });
        if self.commit(next) {
            r.fusion = fusion;
            r.craft_count = r.craft_count.saturating_add(1);
            self.apply(r);
            if paid.blue_burst {
                r.bench_burst = 60;
                self.close();
            }
            self.notice = Some("СОБРАНО / ОДИН ЗАРЯД ВЕРСТАКА");
        }
    }
}

fn try_bench(
    fusion: &mut sparkshaft::delve_forge::Fusion,
) -> Option<sparkshaft::delve_forge::FusionOutcome> {
    sparkshaft::delve::masterwork_c::fabricate(fusion).ok()
}

fn bench(r: &Run) -> bool {
    r.run_seed != 0
        && r.is_campaign()
        && r.bench_ui
        && !r.master_menu
        && !r.atelier
        && r.bench_burst == 0
        && !r.bench_draft.loaded.iter().any(Option::is_some)
}
fn town(p: &ArenaPlay) -> bool {
    p.home
        && super::guardian_desk_runtime::free_town(p)
        && p.town.dialog.is_none()
        && (p.town.x - 233.).hypot(p.town.y - 85.) <= 32.
}
fn key(controls: &Controls) -> KeyCode {
    use KeyCode::*;
    [F8, F11, Insert, ScrollLock]
        .into_iter()
        .find(|&k| {
            k != super::guardian_desk_runtime::town_toggle(controls)
                && !Bind::ALL.iter().any(|&a| {
                    let b = controls.binding(a);
                    b.primary == k || b.secondary == Some(k)
                })
        })
        .unwrap_or(ScrollLock)
}
fn name(key: KeyCode) -> &'static str {
    match key {
        KeyCode::Insert => "INS",
        KeyCode::ScrollLock => "SCRLK",
        _ => crate::controls::key_label(key),
    }
}

pub(super) fn route(p: &mut ArenaPlay, keys: &ButtonInput<KeyCode>, enter: bool) -> bool {
    let toggle = keys.just_pressed(key(&p.controls));
    if p.master_c.open() {
        let s = &mut p.master_c;
        if toggle || Controls::cancel(keys) {
            s.close();
            p.lag = 0.;
            return true;
        }
        let input = p.controls.snapshot(keys);
        let tabs = i32::from(input.hit(Bind::MenuRight)) - i32::from(input.hit(Bind::MenuLeft));
        if tabs != 0 {
            s.sheet = s.sheet.step(tabs);
            s.cursor = 0;
            s.armed = false;
            s.notice = None;
            return true;
        }
        let delta = i32::from(input.hit(Bind::MenuDown)) - i32::from(input.hit(Bind::MenuUp));
        if delta != 0 {
            s.cursor = (s.cursor as i32 + delta).rem_euclid(4) as usize;
            s.armed = false;
            s.notice = None;
        }
        if enter {
            if s.armed {
                s.armed = false;
                s.action(&mut p.run);
            } else {
                s.armed = true;
                s.notice = Some("ENTER: ПОДТВЕРДИТЬ / ESC: ОТМЕНИТЬ");
            }
        }
        return true;
    }
    if !toggle
        || p.settings_open
        || p.field_guide.is_some()
        || p.story_page.is_some()
        || p.story_battle.is_some()
        || p.bag_open
        || p.pair_menu.is_some()
    {
        return false;
    }
    let page = if town(p) {
        Page::Town
    } else if !p.home && bench(&p.run) {
        Page::Bench
    } else {
        return false;
    };
    let proofs = Id::ALL.into_iter().fold(0, |bits, id| {
        bits | if p.guardian_desk.proof(PROOF_BASE + id as u8) {
            id.bit()
        } else {
            0
        }
    });
    let s = &mut p.master_c;
    s.page = Some(page);
    s.armed = false;
    s.notice = None;
    s.observe(proofs);
    let b = sheet_b::PROOFS
        .into_iter()
        .enumerate()
        .fold(0, |bits, (n, id)| {
            if p.guardian_desk.proof(id) {
                bits | (1 << n)
            } else {
                bits
            }
        });
    if let Err(e) = s.sheet_b.observe(b)
        && s.sheet == Sheet::B
    {
        s.notice = Some(e);
    }
    let d = IdD::ALL
        .into_iter()
        .filter(|id| p.guardian_desk.proof(id.spec().proof))
        .fold(0, |bits, id| bits | id.bit());
    if let Err(e) = s.sheet_d.observe(d)
        && s.sheet == Sheet::D
    {
        s.notice = Some(e);
    }
    let e = IdE::ALL
        .into_iter()
        .filter(|id| p.guardian_desk.proof(id.spec().proof))
        .fold(0, |bits, id| bits | id.bit());
    if let Err(msg) = s.sheet_e.observe(e)
        && s.sheet == Sheet::E
    {
        s.notice = Some(msg);
    }
    let f = IdF::ALL
        .into_iter()
        .filter(|id| p.guardian_desk.proof(id.spec().proof))
        .fold(0, |bits, id| bits | id.bit());
    if let Err(msg) = s.sheet_f.observe(f)
        && s.sheet == Sheet::F
    {
        s.notice = Some(msg);
    }
    let late_bits = <late::Id as Catalog>::ALL
        .iter()
        .filter(|id| p.guardian_desk.proof(id.spec().4))
        .fold(0, |bits, &id| bits | id.bit());
    if let Err(msg) = s.late.observe(late_bits)
        && s.sheet.late().is_some()
    {
        s.notice = Some(msg);
    }
    p.lag = 0.;
    p.pulse = Input::default();
    p.home_pulse = TownKeys::default();
    p.mouse_armed = false;
    true
}

pub(super) fn paint(out: &mut [u8], p: &ArenaPlay) {
    use crate::font;
    const TEAL: u32 = 0x9de2d4;
    const PAPER: u32 = 0xf5ddb7;
    const BRASS: u32 = 0xd4a374;
    let r = font::rect;
    let text = |o: &mut [u8], s: &str, x, y, col| font::label(o, s, x, y, 1, col);
    let s = &p.master_c;
    if let Some(page) = s.page {
        for px in out.chunks_exact_mut(4) {
            for c in &mut px[..3] {
                *c /= 3;
            }
        }
        r(out, 24, 44, 336, 152, 0x26303b);
        font::seam(out, 24, 44, 336, 152, BRASS, 0x684d43);
        text(out, &s.sheet.title(), 37, 52, PAPER);
        let marks = match s.sheet {
            Sheet::C => s.ledger.purse(),
            Sheet::B => s.sheet_b.purse(),
            Sheet::D => s.sheet_d.purse(),
            Sheet::E => s.sheet_e.purse(),
            Sheet::F => s.sheet_f.purse(),
            Sheet::G | Sheet::H | Sheet::I | Sheet::J => s.late.purse(),
        };
        text(out, &format!("МАРКИ {marks}"), 263, 52, TEAL);
        if matches!(s.sheet, Sheet::D | Sheet::E | Sheet::F) || s.sheet.late().is_some() {
            let mut rows = [("", "", 0); 4];
            let spec;
            if s.sheet == Sheet::D {
                for (n, id) in IdD::ALL.into_iter().enumerate() {
                    rows[n] = (id.spec().name, s.sheet_d.status(id), id.spec().price);
                }
                let d = IdD::ALL[s.cursor].spec();
                spec = (d.desc, d.depth, d.proof);
            } else if s.sheet == Sheet::E {
                for (n, id) in IdE::ALL.into_iter().enumerate() {
                    rows[n] = (id.spec().name, s.sheet_e.status(id), id.spec().price);
                }
                let e = IdE::ALL[s.cursor].spec();
                spec = (e.desc, e.depth, e.proof);
            } else if let Some(ids) = s.sheet.late() {
                for (n, id) in ids.into_iter().enumerate() {
                    let (name, _, price, ..) = id.spec();
                    rows[n] = (name, s.late.status(id), price);
                }
                let (_, desc, _, depth, proof) = ids[s.cursor].spec();
                spec = (desc, depth, proof);
            } else {
                for (n, id) in IdF::ALL.into_iter().enumerate() {
                    rows[n] = (id.spec().name, s.sheet_f.status(id), id.spec().price);
                }
                let f = IdF::ALL[s.cursor].spec();
                spec = (f.desc, f.depth, f.proof);
            }
            for (n, (name, status, price)) in rows.into_iter().enumerate() {
                let y = 66 + n as i32 * 17;
                r(
                    out,
                    35,
                    y,
                    312,
                    15,
                    if n == s.cursor { 0x4c4946 } else { 0x303743 },
                );
                if s.sheet == Sheet::D {
                    sheet_d::sigil(out, IdD::ALL[n], 40, y + 2);
                } else if s.sheet == Sheet::E {
                    sheet_e::sigil(out, IdE::ALL[n], 40, y + 2);
                } else if let Some(ids) = s.sheet.late() {
                    late::sigil(out, ids[n], 40, y + 2);
                } else {
                    sheet_f::sigil(out, IdF::ALL[n], 40, y + 2);
                }
                text(
                    out,
                    name,
                    56,
                    y + 4,
                    if n == s.cursor { PAPER } else { BRASS },
                );
                text(out, status, 223, y + 4, TEAL);
                text(out, &format!("{price:02}"), 325, y + 4, BRASS);
            }
            let (desc, depth, proof) = spec;
            let guard = sparkshaft::delve::guardian_programs::program(u16::from(proof))
                .map_or("СТРАЖ АРХИВА", |g| g.title);
            text(out, &format!("{guard} / РУБЕЖ {depth}"), 37, 136, TEAL);
            text(out, desc, 37, 152, PAPER);
            text(
                out,
                s.notice.unwrap_or(if page == Page::Town {
                    "ENTER: ЧЕРТЁЖ / КОМПЛЕКТ"
                } else {
                    "ENTER: СОБРАТЬ / 1 ЗАРЯД"
                }),
                37,
                171,
                BRASS,
            );
            text(out, "ВЛЕВО / ВПРАВО: ЛИСТ  /  ESC: НАЗАД", 37, 184, PAPER);
            return;
        }
        if s.sheet == Sheet::B {
            for (i, id) in IdB::ALL.into_iter().enumerate() {
                let y = 66 + i as i32 * 17;
                r(
                    out,
                    35,
                    y,
                    312,
                    15,
                    if s.cursor == i { 0x4c4946 } else { 0x303743 },
                );
                crate::supercraft_wave_b_paint::sigil(out, id, (45., y as f32 + 7.));
                text(
                    out,
                    id.spec().name,
                    56,
                    y + 4,
                    if s.cursor == i { PAPER } else { BRASS },
                );
                text(out, s.sheet_b.status(id), 223, y + 4, TEAL);
                text(out, &format!("{:02}", id.spec().price), 325, y + 4, BRASS);
            }
            let spec = IdB::ALL[s.cursor].spec();
            let guard = sparkshaft::delve::guardian_programs::PROGRAMS
                .iter()
                .find(|g| g.key == u16::from(sheet_b::PROOFS[s.cursor]))
                .map_or("СТРАЖ", |g| g.title);
            text(
                out,
                &format!("{guard} / РУБЕЖ {}", spec.depth),
                37,
                136,
                TEAL,
            );
            let [(a, b), (c, d)] = spec.pairs;
            let pair = format!(
                "{} + {}  /  {} + {}",
                a.title(),
                b.title(),
                c.title(),
                d.title()
            )
            .to_uppercase();
            text(out, &pair, 37, 147, PAPER);
            text(out, spec.desc, 37, 158, PAPER);
            text(
                out,
                s.notice.unwrap_or(if page == Page::Town {
                    "ENTER: ЧЕРТЁЖ / КОМПЛЕКТ"
                } else {
                    "ENTER: 4 ДЕТАЛИ И 1 ЗАРЯД"
                }),
                37,
                172,
                BRASS,
            );
            text(out, "ВЛЕВО / ВПРАВО: ЛИСТ  /  ESC: НАЗАД", 37, 184, PAPER);
            return;
        }
        for (i, id) in Id::ALL.into_iter().enumerate() {
            let y = 66 + i as i32 * 17;
            r(
                out,
                35,
                y,
                312,
                15,
                if s.cursor == i { 0x4c4946 } else { 0x303743 },
            );
            sigil(out, id, 41, y + 3);
            text(
                out,
                id.spec().title,
                56,
                y + 4,
                if s.cursor == i { PAPER } else { BRASS },
            );
            let status = if s.ledger.selected == Some(id) {
                "В КОМПЛЕКТЕ"
            } else if s.ledger.made & id.bit() != 0 {
                "СОБРАНО"
            } else if s.ledger.bought & id.bit() != 0 {
                "ЧЕРТЁЖ"
            } else if s.ledger.proofs & id.bit() != 0 {
                "К ПОКУПКЕ"
            } else {
                "НЕТ ПЕЧАТИ"
            };
            text(out, status, 223, y + 4, TEAL);
            text(out, &format!("{:02}", id.spec().price), 325, y + 4, BRASS);
        }
        let d = Id::ALL[s.cursor].spec();
        text(out, d.hint, 37, 137, PAPER);
        let guardian = sparkshaft::delve::guardian_wave_c::GuardianC::from_index(d.proof)
            .map_or("СТРАЖ", |g| g.plan().title);
        text(
            out,
            &format!("{guardian}: РУБЕЖ {} / 1 ЗАРЯД", d.depth),
            37,
            151,
            TEAL,
        );
        text(
            out,
            s.notice.unwrap_or(if s.blocked {
                "ЖУРНАЛ C НЕ ЧИТАЕТСЯ"
            } else if page == Page::Town {
                "ENTER: ЧЕРТЁЖ / КОМПЛЕКТ"
            } else {
                "ENTER: СОБРАТЬ / ESC: НАЗАД"
            }),
            37,
            171,
            BRASS,
        );
        text(out, "ВЛЕВО / ВПРАВО: ЛИСТ  /  ESC: НАЗАД", 37, 184, PAPER);
    } else if town(p) || bench(&p.run) && !p.home {
        text(
            out,
            &format!("{}: МАСТЕРСКАЯ", name(key(&p.controls))),
            241,
            41,
            PAPER,
        );
    }
}

fn sigil(out: &mut [u8], id: Id, x: i32, y: i32) {
    use crate::font;
    let r = font::rect;
    let ice = 0x9ce1d4;
    let brass = 0xe5ae75;
    r(out, x, y, 10, 9, 0x172b32);
    match id {
        Id::Cable => {
            r(out, x + 1, y + 1, 2, 7, brass);
            r(out, x + 7, y + 1, 2, 7, brass);
            r(out, x + 2, y + 4, 6, 2, ice);
        }
        Id::Differential => {
            r(out, x + 2, y + 1, 2, 6, ice);
            r(out, x + 3, y + 5, 6, 2, ice);
            r(out, x + 7, y + 3, 2, 6, brass);
        }
        Id::Lens => {
            r(out, x + 2, y + 1, 6, 7, brass);
            r(out, x + 4, y + 2, 2, 5, ice);
        }
        Id::Rail => {
            r(out, x + 1, y + 1, 2, 7, ice);
            r(out, x + 7, y + 1, 2, 7, ice);
            for v in [2, 5] {
                r(out, x + 2, y + v, 6, 1, brass);
            }
        }
    }
}

pub(super) fn combat(out: &mut [u8], p: &ArenaPlay) {
    if p.home || p.run.mode != Mode::Fight || p.story_battle.is_some() || p.master_c.open() {
        return;
    }
    if late::Id::from_run(&p.run).is_some() {
        let bind = crate::controls::key_label(p.controls.binding(Bind::Interact).primary);
        late::combat(out, &p.run, bind);
        return;
    }
    if p.run.workshop_f.selected().is_some() {
        let bind = crate::controls::key_label(p.controls.binding(Bind::Interact).primary);
        sheet_f::combat(out, &p.run, bind);
        return;
    }
    if p.run.workshop_e.selected().is_some() {
        let bind = crate::controls::key_label(p.controls.binding(Bind::Interact).primary);
        sheet_e::combat(out, &p.run, bind);
        return;
    }
    if p.run.workshop_d.selected().is_some() {
        let bind = crate::controls::key_label(p.controls.binding(Bind::Interact).primary);
        sheet_d::combat(out, &p.run, bind);
        return;
    }
    if let Some(b) = p.run.wave_b.active() {
        use crate::font;
        if let Some(cue) = p.run.wave_b.cue() {
            crate::supercraft_wave_b_paint::cue(out, cue, (p.run.px, p.run.py));
        }
        font::rect(out, 9, 190, 154, 11, 0x202c34);
        font::label(out, b.spec().name, 14, 192, 1, 0xefd1a5);
        return;
    }
    use crate::{font, hi_canvas::Canvas};
    let field = p.run.workshop_c;
    let Some(id) = field.selected else {
        return;
    };
    if let Some(trace) = field.trace {
        let mut c = Canvas::new(out);
        let pt = |(x, y): (f32, f32)| ((x * 4.).round() as i32, (y * 4.).round() as i32);
        let ice = 0x88d7d4;
        let copper = 0xd5a374;
        let dot = |canvas: &mut Canvas<'_>, p: (i32, i32)| {
            canvas.rect(p.0 - 8, p.1 - 6, 16, 12, 0x17232f);
            canvas.line(p.0 - 8, p.1 - 6, p.0 + 7, p.1 - 6, copper);
            canvas.line(p.0 - 8, p.1 + 5, p.0 + 7, p.1 + 5, copper);
            canvas.rect(p.0 - 2, p.1 - 3, 4, 6, ice);
        };
        match trace {
            Trace::Anchor { a } => dot(&mut c, pt(a)),
            Trace::Cable { a, b } => {
                let (a, b) = (pt(a), pt(b));
                c.line(a.0, a.1, b.0, b.1, ice);
                dot(&mut c, a);
                dot(&mut c, b);
            }
            Trace::Lens { at, direction } | Trace::Pivot { at, direction } => {
                let (x, y) = pt(at);
                let (tx, ty) = pt((at.0 + direction.0 * 16., at.1 + direction.1 * 16.));
                c.line(x, y, tx, ty, ice);
                dot(&mut c, (x, y));
                c.rect(tx - 2, ty - 2, 5, 5, copper);
            }
            Trace::Rail { a, b, .. } => {
                let (a, b) = (pt(a), pt(b));
                for dy in [-2, 2] {
                    c.line(a.0, a.1 + dy, b.0, b.1 + dy, ice);
                }
                dot(&mut c, a);
                dot(&mut c, b);
            }
        }
    }
    let bind = crate::controls::key_label(p.controls.binding(Bind::Interact).primary);
    let text = if field.cooldown > 0 {
        format!("{} / ОТДЫХ", id.spec().title)
    } else {
        let sub = match field.trace {
            Some(Trace::Anchor { .. }) => "ВТОРОЙ КОНЕЦ",
            Some(Trace::Cable { .. }) => "ЖДЁТ СНАРЯД",
            Some(Trace::Lens { .. }) => "ЖДЁТ СВОЙ ЗАЛП",
            Some(Trace::Rail { .. }) => "ШАГ ПО РЕЙКЕ",
            _ => id.spec().title,
        };
        format!("{bind}: {sub}")
    };
    font::rect(out, 9, 190, 154, 11, 0x202c34);
    font::label(out, &text, 14, 192, 1, 0xefd1a5);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::*;
    use std::time::Duration;

    fn tap(a: &mut App, key: KeyCode) {
        press(a, &[key]);
        press(a, &[]);
    }
    fn press(a: &mut App, keys: &[KeyCode]) {
        let mut b = a.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        b.reset_all();
        for &k in keys {
            b.press(k);
        }
        a.update();
    }
    fn p(a: &App) -> &ArenaPlay {
        a.world().resource::<ArenaPlay>()
    }
    fn forged(a: &App, id: Id) -> bool {
        p(a).master_c.ledger.made & id.bit() != 0
    }

    #[test]
    fn bevy_wins_all_four_proofs_then_pays_once_and_recovers_the_bench_debit() {
        use KeyCode::*;
        let root = std::env::temp_dir().join(format!(
            "spark-workshop-c-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&root).unwrap();
        let mut state = super::super::load_play(&[], Some(root.clone())).unwrap();
        state.town.hero.award_campaign(1, false, false);
        super::super::save_town(&mut state);
        state = super::super::load_play(&[], Some(root.clone())).unwrap();
        state.home = true;
        let wallet = state.town.profile.clone();
        let desk_key = super::super::guardian_desk_runtime::town_toggle(&state.controls);
        let workshop_key = key(&state.controls);
        let mut a = App::new();
        a.add_plugins(bevy::time::TimePlugin)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_nanos(16_666_667),
            ))
            .insert_resource(ButtonInput::<KeyCode>::default())
            .insert_resource(state)
            .add_message::<AppExit>()
            .add_systems(Update, super::super::update);

        for (row, id) in Id::ALL.into_iter().enumerate() {
            tap(&mut a, desk_key);
            if row == 0 {
                // Travel from A to C by name order, not by wrapping back
                // from A: there are now additional archive pages after C.
                tap(&mut a, ArrowRight);
                tap(&mut a, ArrowRight);
                tap(&mut a, ArrowDown);
            }
            tap(&mut a, ArrowDown);
            tap(&mut a, NumpadEnter);
            {
                let mut p = a.world_mut().resource_mut::<ArenaPlay>();
                let r = p.guardian_desk.fixture_arena_mut();
                let expected = r.guardian_wave_c_trial.unwrap().id as u8;
                assert_eq!(expected, id.spec().proof);
                r.invuln = 300;
                r.enemies[0].hp = 1;
                (r.enemies[0].x, r.enemies[0].y) = (192., 132.);
            }
            for _ in 0..180 {
                press(&mut a, &[KeyJ, ArrowUp]);
                if p(&a).guardian_desk.proof(id.spec().proof) {
                    break;
                }
            }
            assert!(p(&a).guardian_desk.proof(id.spec().proof));
            tap(&mut a, NumpadEnter);
            assert!(p(&a).guardian_desk.arena().is_none());
        }
        {
            let mut p = a.world_mut().resource_mut::<ArenaPlay>();
            (p.town.x, p.town.y) = (233., 85.);
        }
        tap(&mut a, workshop_key);
        assert_eq!(p(&a).master_c.ledger.purse(), 80);
        let before = p(&a).master_c.ledger.clone();
        tap(&mut a, NumpadEnter);
        tap(&mut a, Escape);
        assert_eq!(p(&a).master_c.ledger, before);
        tap(&mut a, workshop_key);
        for n in 0..4 {
            if n != 0 {
                tap(&mut a, ArrowDown);
            }
            tap(&mut a, NumpadEnter);
            tap(&mut a, NumpadEnter);
        }
        assert_eq!(p(&a).master_c.ledger.purse(), 10);
        assert_eq!(p(&a).master_c.ledger.bought, 15);
        assert!(p(&a).town.profile == wallet);
        // A complete real menu frame after purchases, without old bench UI occlusion.
        let mut frame = vec![0; crate::hi_canvas::WIDTH * crate::hi_canvas::HEIGHT * 4];
        paint(&mut frame, p(&a));
        assert!(
            frame
                .chunks_exact(4)
                .any(|px| px == [0xf5, 0xdd, 0xb7, 255])
        );
        if let Some(dir) = std::env::var_os("SPARK_MASTERWORK_C_FRAME_DIR") {
            std::fs::write(PathBuf::from(dir).join("masterwork-c-market.rgba"), frame).unwrap();
        }
        tap(&mut a, Escape);

        let denied = root.join("cannot-replace-dir");
        std::fs::create_dir(&denied).unwrap();
        for (n, id) in Id::ALL.into_iter().enumerate() {
            let depth = if n == 3 { 42 } else { 30 };
            {
                let mut p = a.world_mut().resource_mut::<ArenaPlay>();
                p.home = false;
                p.run.resume_seeded(depth - 1, 0, 1, 951);
                p.run.mode = Mode::Fork;
                p.run.bench_ui = true;
                assert!(p.run.fusion.open(depth, false, false));
                let r = &mut *p;
                r.master_c.apply(&mut r.run);
            }
            let charge = p(&a).run.fusion.remaining();
            tap(&mut a, workshop_key);
            while p(&a).master_c.cursor != n {
                tap(&mut a, ArrowDown);
            }
            if n == 0 {
                a.world_mut().resource_mut::<ArenaPlay>().master_c.path = Some(denied.clone());
                tap(&mut a, NumpadEnter);
                tap(&mut a, NumpadEnter);
                assert_eq!(p(&a).run.fusion.remaining(), charge);
                assert!(!forged(&a, id));
                a.world_mut().resource_mut::<ArenaPlay>().master_c.path = Some(root.join(FILE));
            }
            tap(&mut a, NumpadEnter);
            tap(&mut a, NumpadEnter);
            assert!(forged(&a, id));
            assert_eq!(p(&a).run.fusion.remaining(), charge - 1);
            assert_eq!(p(&a).run.workshop_c.selected, Some(id));
            if p(&a).master_c.open() {
                tap(&mut a, Escape);
            }
        }
        let loaded = Session::load(Some(&root.join(crate::save_slots::ARENA)));
        assert_eq!(loaded.ledger.made, 15);
        assert_eq!(loaded.ledger.proofs, 15);
        let current = p(&a).master_c.ledger.encode();
        assert!(Ledger::decode(&current.replace(" 15 15 ", " 0 15 ")).is_none());
        let mut resumed = Run::new();
        resumed.resume_seeded(29, 0, 1, 951);
        assert!(resumed.fusion.open(30, false, false));
        loaded.apply(&mut resumed);
        assert_eq!(resumed.fusion.remaining(), 0);
        assert_eq!(resumed.workshop_c.selected, Some(Id::Rail));
        let mut new = Run::new();
        new.resume_seeded(29, 0, 1, 952);
        assert!(new.fusion.open(30, false, false));
        loaded.apply(&mut new);
        assert_eq!(new.fusion.remaining(), 3);
        {
            let mut p = a.world_mut().resource_mut::<ArenaPlay>();
            p.run.resume_seeded(0, 0, 1, 952);
            p.run.layout.cover.clear();
            p.run.props.clear();
            (p.run.px, p.run.py) = (136., 119.);
            let p = &mut *p;
            p.master_c.apply(&mut p.run);
        }
        press(&mut a, &[KeyF, ArrowRight]);
        assert!(matches!(
            p(&a).run.workshop_c.trace,
            Some(Trace::Rail { .. })
        ));
        let mut floor = vec![0; crate::hi_canvas::WIDTH * crate::hi_canvas::HEIGHT * 4];
        super::super::delve_paint::paint_adjusted(&mut floor, &p(&a).run, false);
        combat(&mut floor, p(&a));
        assert!(
            floor
                .chunks_exact(4)
                .any(|px| px == [0x88, 0xd7, 0xd4, 255])
        );
        if let Some(dir) = std::env::var_os("SPARK_MASTERWORK_C_FRAME_DIR") {
            std::fs::write(
                PathBuf::from(dir).join("masterwork-c-live-rail.rgba"),
                floor,
            )
            .unwrap();
        }
        {
            let mut p = a.world_mut().resource_mut::<ArenaPlay>();
            super::super::start_full_game(&mut p).unwrap();
            assert_eq!(p.master_c.ledger, Ledger::default());
        }
        assert!(
            root.join(FILE).is_file(),
            "the previous profile is untouched"
        );
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn bevy_archive_victories_buy_and_forge_b_shared_page_rollback() {
        use KeyCode::*;
        let root = std::env::temp_dir().join(format!(
            "spark-workshop-b-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&root).unwrap();
        let mut initial = super::super::load_play(&[], Some(root.clone())).unwrap();
        initial.town.hero.award_campaign(1, false, false);
        super::super::save_town(&mut initial);
        initial = super::super::load_play(&[], Some(root.clone())).unwrap();
        initial.home = true;
        let wallet = initial.town.profile.clone();
        let desk_key = super::super::guardian_desk_runtime::town_toggle(&initial.controls);
        let workshop_key = key(&initial.controls);
        let mut a = App::new();
        a.add_plugins(bevy::time::TimePlugin)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_nanos(16_666_667),
            ))
            .insert_resource(ButtonInput::<KeyCode>::default())
            .insert_resource(initial)
            .add_message::<AppExit>()
            .add_systems(Update, super::super::update);
        for (row, proof) in sheet_b::PROOFS.into_iter().enumerate() {
            tap(&mut a, desk_key);
            if row == 0 {
                tap(&mut a, ArrowLeft);
            }
            if row > 0 {
                tap(&mut a, ArrowDown);
            }
            tap(&mut a, NumpadEnter);
            {
                let mut state = a.world_mut().resource_mut::<ArenaPlay>();
                let r = state.guardian_desk.fixture_arena_mut();
                assert_eq!(r.guardian_program.unwrap().key, u16::from(proof));
                r.invuln = 300;
                r.enemies[0].hp = 1;
                (r.enemies[0].x, r.enemies[0].y) = (192., 132.);
            }
            for _ in 0..180 {
                press(&mut a, &[KeyJ, ArrowUp]);
                if p(&a).guardian_desk.proof(proof) {
                    break;
                }
            }
            assert!(p(&a).guardian_desk.proof(proof), "proof {proof}");
            tap(&mut a, NumpadEnter);
        }
        let mut painted = vec![0; crate::hi_canvas::WIDTH * crate::hi_canvas::HEIGHT * 4];
        {
            let mut state = a.world_mut().resource_mut::<ArenaPlay>();
            (state.town.x, state.town.y) = (233., 85.);
        }
        tap(&mut a, workshop_key);
        assert!(p(&a).master_c.sheet == Sheet::C);
        tap(&mut a, ArrowRight);
        assert!(p(&a).master_c.sheet == Sheet::B);
        let purse = p(&a).master_c.sheet_b.purse();
        assert_eq!(purse, 128);
        tap(&mut a, NumpadEnter);
        tap(&mut a, Escape);
        assert_eq!(p(&a).master_c.sheet_b.purse(), purse);
        tap(&mut a, workshop_key);
        for n in 0..4 {
            if n > 0 {
                tap(&mut a, ArrowDown);
            }
            tap(&mut a, NumpadEnter);
            tap(&mut a, NumpadEnter);
            assert_eq!(p(&a).master_c.sheet_b.status(IdB::ALL[n]), "ЧЕРТЁЖ");
        }
        assert_eq!(p(&a).master_c.sheet_b.purse(), 33);
        assert_eq!(p(&a).town.profile, wallet);
        paint(&mut painted, p(&a));
        assert!(
            painted
                .chunks_exact(4)
                .any(|px| px == [0xf5, 0xdd, 0xb7, 255])
        );
        if let Some(dir) = std::env::var_os("SPARK_MASTERWORK_B_FRAME_DIR") {
            std::fs::write(PathBuf::from(dir).join("masterwork-b-market.rgba"), painted).unwrap();
        }
        tap(&mut a, Escape);
        let denied = root.join("cannot-replace-directory");
        std::fs::create_dir(&denied).unwrap();
        for (n, id) in IdB::ALL.into_iter().enumerate() {
            let depth = if n < 3 { 30 } else { 42 };
            {
                let mut state = a.world_mut().resource_mut::<ArenaPlay>();
                state.home = false;
                state.run.resume_seeded(depth - 1, 0, 1, 789);
                state.run.build = Default::default();
                state.run.mode = Mode::Fork;
                state.run.bench_ui = true;
                assert!(state.run.fusion.open(depth, false, false));
                let state = &mut *state;
                state.master_c.apply(&mut state.run);
            }
            let old = p(&a).run.fusion.remaining();
            tap(&mut a, workshop_key);
            for _ in 0..4 {
                if p(&a).master_c.cursor == n {
                    break;
                }
                tap(&mut a, ArrowDown);
            }
            // Absence of live module synergies never spends a workstation charge.
            tap(&mut a, NumpadEnter);
            tap(&mut a, NumpadEnter);
            assert_eq!(p(&a).run.fusion.remaining(), old);
            assert_eq!(p(&a).master_c.sheet_b.status(id), "ЧЕРТЁЖ");
            {
                let mut state = a.world_mut().resource_mut::<ArenaPlay>();
                for (x, y) in id.spec().pairs {
                    state.run.build.owned[x as usize * sparkshaft::delve_build::RANKS] = true;
                    state.run.build.owned[y as usize * sparkshaft::delve_build::RANKS] = true;
                }
                if n == 0 {
                    state.master_c.sheet_b.path = Some(denied.clone());
                }
            }
            if n == 0 {
                tap(&mut a, NumpadEnter);
                tap(&mut a, NumpadEnter);
                assert_eq!(p(&a).run.fusion.remaining(), old);
                assert_eq!(p(&a).master_c.sheet_b.status(id), "ЧЕРТЁЖ");
                a.world_mut()
                    .resource_mut::<ArenaPlay>()
                    .master_c
                    .sheet_b
                    .path = Some(root.join(sheet_b::FILE));
            }
            tap(&mut a, NumpadEnter);
            tap(&mut a, NumpadEnter);
            assert_eq!(p(&a).run.fusion.remaining(), old - 1);
            assert_eq!(p(&a).run.wave_b.active(), Some(id));
            if p(&a).master_c.open() {
                tap(&mut a, Escape);
            }
        }
        let reload = Session::load(Some(&root.join(crate::save_slots::ARENA)));
        assert_eq!(reload.sheet_b.purse(), 33);
        let mut fresh = Run::new();
        fresh.resume_seeded(29, 0, 1, 789);
        assert!(fresh.fusion.open(30, false, false));
        reload.apply(&mut fresh);
        assert_eq!(fresh.fusion.remaining(), 0);
        assert_eq!(fresh.wave_b.active(), Some(IdB::PairDynamo));
        {
            let mut state = a.world_mut().resource_mut::<ArenaPlay>();
            super::super::start_full_game(&mut state).unwrap();
            assert_eq!(state.master_c.sheet_b.purse(), 0);
            assert!(!state.master_c.sheet_b.equipped());
        }
        assert!(root.join(sheet_b::FILE).is_file());
        std::fs::remove_dir_all(root).unwrap();
    }
}

#[cfg(test)]
#[path = "masterwork_d_acceptance.rs"]
mod acceptance_d;

#[cfg(test)]
#[path = "masterwork_e_acceptance.rs"]
mod acceptance_e;

#[cfg(test)]
#[path = "masterwork_f_acceptance.rs"]
mod acceptance_f;

#[cfg(test)]
#[path = "masterwork_g_acceptance.rs"]
mod acceptance_g;

#[cfg(test)]
#[path = "masterwork_h_acceptance.rs"]
mod acceptance_h;

#[cfg(test)]
#[path = "masterwork_i_acceptance.rs"]
mod acceptance_i;

#[cfg(test)]
#[path = "masterwork_j_acceptance.rs"]
mod acceptance_j;
