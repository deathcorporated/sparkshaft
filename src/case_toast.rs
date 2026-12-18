// SPDX-License-Identifier: GPL-3.0-only
//! A room-local visual receipt for the outcome of interacting with a cache.
use crate::{
    controls::{Action, Controls, quick_key},
    font,
    ui_icons::{self, Icon},
};
use sparkshaft::delve::{Mode, Run};
use std::time::{Duration, Instant};

const READ_TIME: Duration = Duration::from_secs(5);
const REEL_TIME: Duration = Duration::from_millis(1120);
const REEL_HOLD: Duration = Duration::from_millis(220);
const REEL_STEP: i32 = 36;
const WINNER: i32 = 16;
const CARD_W: i32 = 220;
const CARD_H: i32 = 39;
const CARD_Y: i32 = 157;
const PAPER: u32 = 0xffeed3;
const ICE: u32 = 0x8ce9e7;
const RED: u32 = 0xff9484;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Item {
    Spell(u16),
    Gun(sparkshaft::gun_catalog::GunId),
    Blueprint(usize),
    Coupler,
    Health(u8),
    Tokens(u16),
    Experience(u64),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Received,
    Full,
    WriteFailed,
    Scrapped(u64),
    Exchanged(u16),
    Known,
    NoEffect,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Room(usize, u8, u64);
impl Room {
    fn of(run: &Run) -> Self {
        Self(run.room, run.route, run.run_seed)
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Toast {
    pub item: Item,
    pub outcome: Outcome,
    room: Room,
    created: Instant,
    revealed: bool,
}
impl Toast {
    pub fn new(run: &Run, item: Item, outcome: Outcome, reduced: bool) -> Self {
        Self {
            item,
            outcome,
            room: Room::of(run),
            created: Instant::now(),
            revealed: reduced,
        }
    }

    pub fn current(&self, run: &Run) -> bool {
        self.room == Room::of(run)
            && run.has_case()
            && self.created.elapsed()
                < READ_TIME
                    + if self.revealed {
                        Duration::ZERO
                    } else {
                        REEL_TIME + REEL_HOLD
                    }
    }

    pub fn skip(&mut self, run: &Run, reduced: bool) -> bool {
        if reduced
            || !self.visible(run)
            || self.revealed
            || self.created.elapsed() >= REEL_TIME + REEL_HOLD
        {
            return false;
        }
        self.revealed = true;
        self.created = Instant::now();
        true
    }

    pub fn visible(&self, run: &Run) -> bool {
        self.current(run) && matches!(run.mode, Mode::Fight | Mode::Fork)
    }
}

impl Item {
    fn icon(self) -> Icon {
        match self {
            Self::Spell(id) => Icon::SpellId(id),
            Self::Gun(id) => Icon::Gun(usize::from(id)),
            Self::Blueprint(_) => Icon::Blueprint,
            Self::Coupler => Icon::UpgradeKit,
            Self::Experience(_) => Icon::Stamina,
            Self::Health(_) => Icon::Supplies,
            Self::Tokens(_) => Icon::Coin,
        }
    }

    fn name(self) -> String {
        match self {
            Self::Spell(id) => sparkshaft::magic_catalog::spell(id)
                .map_or("Заклинание", |s| s.name)
                .into(),
            Self::Gun(id) => sparkshaft::gun_catalog::GUNS
                .get(usize::from(id))
                .map_or("Оружие", |g| g.name)
                .into(),
            Self::Blueprint(id) => sparkshaft::supercraft::MASTERWORKS
                .get(id)
                .map_or("Чертёж", |g| g.name)
                .into(),
            Self::Coupler => "Муфта усиления".into(),
            Self::Health(0) => "Аптечка".into(),
            Self::Health(n) => format!("Аптечка: +{n} ОЗ"),
            Self::Tokens(0) => "Пакет жетонов".into(),
            Self::Tokens(n) => format!("Жетоны: +{n}"),
            Self::Experience(0) => "Пакет опыта".into(),
            Self::Experience(n) => format!("Опыт: +{n} XP"),
        }
    }

    fn rarity(self) -> (&'static str, u32, u32) {
        use sparkshaft::magic_catalog::spell;
        match self {
            Self::Blueprint(_) => ("ЛЕГЕНД.", 0xffca79, 0x5a392d),
            Self::Spell(id) if spell(id).is_some_and(|s| s.tier == 3) => {
                ("ЭПИЧ.", 0xe9a9f3, 0x4d3258)
            }
            Self::Spell(id) if spell(id).is_some_and(|s| s.tier == 2) => {
                ("РЕДКОЕ", 0x9acaee, 0x233d61)
            }
            Self::Coupler => ("РЕДКОЕ", 0x9acaee, 0x233d61),
            Self::Spell(_) | Self::Gun(_) => ("НЕОБЫЧ.", 0xa2e1b4, 0x294638),
            _ => ("ОБЫЧНОЕ", 0xc3ced8, 0x303f4b),
        }
    }

    fn category(self) -> &'static str {
        match self {
            Self::Spell(_) => "ЗАКЛИНАНИЕ",
            Self::Gun(_) => "ОРУЖИЕ",
            Self::Blueprint(_) => "ЧЕРТЁЖ",
            Self::Coupler => "УЛУЧШЕНИЕ",
            Self::Health(_) => "ЛЕЧЕНИЕ",
            Self::Tokens(_) => "ПРИПАСЫ",
            Self::Experience(_) => "КОМПЕНСАЦИЯ",
        }
    }
}

fn caption(item: Item, outcome: Outcome, controls: Option<&Controls>) -> String {
    let bag = quick_key(controls, Action::Bag);
    let scrap = quick_key(controls, Action::ForkScrap);
    match (item, outcome) {
        (_, Outcome::WriteFailed) => {
            let retry = quick_key(controls, Action::ForkInteract);
            format!("НЕ СОХРАНЕНО · {retry} ПОВТОРИТЬ")
        }
        (Item::Spell(_), Outcome::Full) => format!("ГРИМУАР ПОЛОН: {scrap} РАЗОБРАТЬ"),
        (Item::Gun(_) | Item::Coupler, Outcome::Full) => format!("ИНВ. ПОЛОН · {bag} ОТКРЫТЬ"),
        (_, Outcome::Full) => "НЕ ВЗЯТО: ИНВЕНТАРЬ ПОЛОН".into(),
        (_, Outcome::Scrapped(xp)) => format!("РАЗОБРАНО: +{xp} XP"),
        (_, Outcome::Exchanged(n)) => format!("ОБМЕНЯНО: +{n} ЖЕТОНОВ"),
        (Item::Spell(_), Outcome::Known) => format!("УЖЕ ИЗУЧЕНО: {scrap} РАЗОБРАТЬ"),
        (Item::Blueprint(_), Outcome::Known) => format!("УЖЕ ЕСТЬ: {scrap} ОБМЕНЯТЬ"),
        (_, Outcome::Known) => "НЕ ВЗЯТО: УЖЕ ЕСТЬ".into(),
        (Item::Gun(_), Outcome::Received) => format!("ВЗЯТО · {bag} ИНВЕНТАРЬ"),
        (Item::Coupler, Outcome::Received) => format!("ВЗЯТО · {bag} ПРИМЕНИТЬ"),
        (Item::Spell(_), Outcome::Received) => "ПОЛУЧЕНО · В ГРИМУАРЕ".into(),
        (Item::Blueprint(_), Outcome::Received) => "ЧЕРТЁЖ ДОБАВЛЕН".into(),
        (Item::Health(_), Outcome::NoEffect) => "ЗДОРОВЬЕ УЖЕ ПОЛНОЕ".into(),
        (Item::Tokens(_), Outcome::NoEffect) => "НЕ ВЗЯТО: ЛИМИТ ЖЕТОНОВ".into(),
        (Item::Experience(_), Outcome::NoEffect) => "ЛИМИТ ОПЫТА".into(),
        (Item::Spell(_), Outcome::NoEffect) => "НЕ ВЗЯТО: ЛИМИТ ОПЫТА".into(),
        (_, Outcome::NoEffect) => "НЕ ПОЛУЧЕНО".into(),
        _ => "ДОБЫЧА ПОЛУЧЕНА".into(),
    }
}

fn card_origin(run: &Run) -> (i32, i32) {
    // All campaign exit doors and subtitles are at the north wall. Leave the
    // south combat bar (y=201+) untouched; prefer the empty corner by default.
    let x = if run.py >= (CARD_Y - 10) as f32 && run.px > 192. {
        10
    } else {
        154
    };
    (x, CARD_Y)
}

fn reel_left(center: i32, tile: i32, elapsed: Duration) -> i32 {
    let progress = (elapsed.as_secs_f32() / REEL_TIME.as_secs_f32()).min(1.0);
    let ease = 1.0 - (1.0 - progress).powi(3);
    let shifted = (ease * (WINNER * REEL_STEP) as f32).round() as i32;
    center - 16 + tile * REEL_STEP - shifted
}

fn reel(out: &mut [u8], x: i32, y: i32, toast: &Toast, skip: &str) {
    let elapsed = toast.created.elapsed();
    let center = x + CARD_W / 2;
    let sample = [
        Item::Tokens(3),
        Item::Gun(6),
        Item::Health(2),
        Item::Spell(95),
        Item::Coupler,
        Item::Gun(26),
        Item::Spell(7),
        Item::Experience(35),
    ];
    for i in -3..=WINNER + 3 {
        let left = reel_left(center, i, elapsed);
        if left <= x + 3 || left + 32 >= x + CARD_W - 3 {
            continue;
        }
        let item = if i == WINNER {
            toast.item
        } else {
            sample[i.rem_euclid(sample.len() as i32) as usize]
        };
        let (_, hue, plate) = item.rarity();
        font::rect(out, left, y + 3, 32, 32, plate);
        font::seam(out, left, y + 3, 32, 32, hue, 0x233442);
        ui_icons::draw(out, item.icon(), left + 2, y + 5, 4, false);
        if i == WINNER && elapsed >= REEL_TIME {
            font::rect(out, left + 2, y + 3, 28, 1, PAPER);
            font::rect(out, left + 2, y + 34, 28, 1, PAPER);
        }
    }
    let hint = format!("{skip} ПРОПУСТИТЬ");
    let width = (hint.chars().count() as i32 * 6 + 10).max(82);
    font::rect(out, x + CARD_W - width, y - 10, width, 10, 0x182634);
    font::label(out, &hint, x + CARD_W - width + 4, y - 9, 1, PAPER);
    font::rect(out, center - 1, y + 1, 3, 4, PAPER);
    font::rect(out, center - 1, y + CARD_H - 5, 3, 4, PAPER);
}

pub fn paint(out: &mut [u8], run: &Run, toast: &Toast, reduced: bool) {
    paint_bound(out, run, toast, reduced, None);
}
pub fn paint_bound(out: &mut [u8], run: &Run, toast: &Toast, reduced: bool, controls: Option<&Controls>) {
    if !toast.visible(run) || out.len() < 384 * 216 * 4 {
        return;
    }
    let (x, y) = card_origin(run);
    let status_col = if matches!(
        toast.outcome,
        Outcome::Full | Outcome::WriteFailed | Outcome::NoEffect | Outcome::Known
    ) {
        RED
    } else {
        ICE
    };
    let (rarity, tint, icon_bg) = toast.item.rarity();
    font::rect(out, x + 2, y + 2, CARD_W, CARD_H, 0x10151e);
    font::rect(out, x, y, CARD_W, CARD_H, tint);
    font::rect(out, x + 1, y + 1, CARD_W - 2, CARD_H - 2, 0x17222f);
    font::rect(out, x + 3, y + 3, CARD_W - 6, CARD_H - 6, 0x202c3b);
    font::brushed_face(out, x + 3, y + 3, CARD_W - 6, CARD_H - 6, 0x202c3b);
    font::seam(out, x, y, CARD_W, CARD_H, 0xe7b286, 0x6a483d);
    if !reduced && !toast.revealed && toast.created.elapsed() < REEL_TIME + REEL_HOLD {
        let action = if run.bench_ui { Action::BenchInteract } else if run.mode == Mode::Fork {
            Action::ForkInteract
        } else { Action::Interact };
        reel(out, x, y, toast, quick_key(controls, action));
        return;
    }
    font::rect(out, x + 5, y + 4, 32, 31, icon_bg);
    font::seam(out, x + 5, y + 4, 32, 31, tint, 0x344653);
    ui_icons::draw(out, toast.item.icon(), x + 7, y + 6, 4, false);
    font::label(
        out,
        &format!("{} · {rarity}", toast.item.category()),
        x + 41,
        y + 5,
        1,
        tint,
    );
    let name = toast.item.name();
    font::label(out, &name, x + 41, y + 16, 1, PAPER);
    font::label(
        out,
        &caption(toast.item, toast.outcome, controls),
        x + 41,
        y + 27,
        1,
        status_col,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn winning_reel_tile_lands_under_the_pointer_and_stays_there() {
        let center = 200;
        assert!(reel_left(center, WINNER, Duration::ZERO) > center);
        assert_eq!(reel_left(center, WINNER, REEL_TIME) + 16, center);
        assert_eq!(
            reel_left(center, WINNER, REEL_TIME + REEL_HOLD) + 16,
            center
        );
    }

    #[test]
    fn native_card_has_color_and_never_touches_doors_or_bottom_hud() {
        let mut r = Run::new();
        let seed = (1..1000)
            .find(|&seed| {
                r.resume_seeded(7, 0, 1, seed);
                r.has_case()
            })
            .unwrap();
        r.resume_seeded(7, 0, 1, seed);
        let receipt = Toast::new(&r, Item::Spell(1), Outcome::Full, true);
        let mut out = vec![0; 1536 * 864 * 4];
        paint(&mut out, &r, &receipt, true);
        let stride = 1536 * 4;
        assert!(
            out[(CARD_Y as usize * 4) * stride..(201 * 4) * stride]
                .iter()
                .any(|&v| v != 0)
        );
        assert!(
            out[..(CARD_Y as usize * 4) * stride]
                .iter()
                .all(|&v| v == 0)
        );
        assert!(out[(201 * 4) * stride..].iter().all(|&v| v == 0));
        assert!(caption(receipt.item, receipt.outcome, None).contains("ПОЛОН"));
        r.room += 1;
        assert!(!receipt.visible(&r));
        r.room -= 1;
        let expired = Toast {
            created: Instant::now() - READ_TIME - REEL_TIME,
            ..receipt
        };
        assert!(!expired.visible(&r));
    }
}
