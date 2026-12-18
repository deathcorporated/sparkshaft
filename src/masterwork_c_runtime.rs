// SPDX-License-Identifier: GPL-3.0-only
//! Wave C maintains its own active-profile ledger. Dispatcher proofs—not
//! opening the panel—provide each material. Save and bench debit commit together.
use super::{ArenaPlay, Bind, Controls, Input, Mode, Run, TownKeys};
use bevy::prelude::{ButtonInput, KeyCode};
use sparkshaft::delve::masterwork_c::{Id, PROOF_BASE, Trace};
use std::path::{Path, PathBuf};

pub(super) const FILE: &str = "master-wave-c-v1.txt";
const CREDIT: u16 = 20;
const PANEL: &str = "СХЕМЫ МАСТЕРСКОЙ C";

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

#[derive(Default)]
pub(super) struct Session {
    path: Option<PathBuf>,
    ledger: Ledger,
    blocked: bool,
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
    }

    pub fn close(&mut self) {
        self.page = None;
        self.armed = false;
    }

    pub fn open(&self) -> bool {
        self.page.is_some()
    }

    fn action(&mut self, r: &mut Run) {
        let id = Id::ALL[self.cursor];
        let bit = id.bit();
        let mut next = self.ledger.clone();
        if self.blocked {
            self.notice = Some("ЖУРНАЛ C НЕ ЧИТАЕТСЯ");
            return;
        }
        if self.page == Some(Page::Town) {
            if next.made & bit != 0 {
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
        text(out, PANEL, 37, 52, PAPER);
        text(out, &format!("МАРКИ {}", s.ledger.purse()), 263, 52, TEAL);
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
        text(out, "СТРЕЛКИ: ВЫБОР / ESC: НАЗАД", 37, 184, PAPER);
    } else if town(p) || bench(&p.run) && !p.home {
        text(
            out,
            &format!("{}: МАСТЕРСКАЯ C", name(key(&p.controls))),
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
        let root = std::env::temp_dir().join(format!("spark-workshop-c-{}", std::process::id()));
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
}
