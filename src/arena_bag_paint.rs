// SPDX-License-Identifier: GPL-3.0-only
//! Original copper inventory layout with shared input and raster geometry.
use crate::font;
use sparkshaft::delve_build::{Build, Effect, RANKS};
#[path = "module_icon_art.rs"]
mod module_icon_art;

const W: usize = 384;
const H: usize = 216;
const INK: u32 = 0x111a26;
const DARK: u32 = 0x202c3b;
const BRASS: u32 = 0xc98950;
const GOLD: u32 = 0xefb46d;
const PAPER: u32 = 0xf2deb7;
const ICE: u32 = 0x88d7cf;
const MUTE: u32 = 0xb6b8bf;

struct Canvas<'a>(&'a mut [u8]);
impl Canvas<'_> {
    fn rect(&mut self, x: usize, y: usize, w: usize, h: usize, rgb: u32) {
        font::rect(self.0, x as i32, y as i32, w as i32, h as i32, rgb);
    }

    fn label(&mut self, x: usize, y: usize, txt: &str, scale: usize, color: u32) {
        font::label(self.0, txt, x as i32, y as i32, scale as i32, color);
    }

    fn plate(&mut self, x: usize, y: usize, w: usize, h: usize) {
        self.rect(x + 3, y + 3, w, h, INK);
        self.rect(x, y, w, h, BRASS);
        self.rect(x + 2, y + 2, w - 4, h - 4, INK);
        self.rect(x + 4, y + 4, w - 8, h - 8, DARK);
        font::brushed_face(
            self.0,
            x as i32 + 4,
            y as i32 + 4,
            w as i32 - 8,
            h as i32 - 8,
            DARK,
        );
        self.rect(x + 4, y + 4, w - 8, 1, GOLD);
        font::seam(
            self.0, x as i32, y as i32, w as i32, h as i32, GOLD, 0x593b35,
        );
        for dx in [6, w - 9] {
            for dy in [6, h - 9] {
                self.rect(x + dx, y + dy, 3, 3, BRASS);
                self.rect(x + dx + 1, y + dy, 1, 1, GOLD);
                font::bolt(self.0, (x + dx + 1) as i32, (y + dy + 1) as i32);
            }
        }
    }
}

use crate::inventory_icons::{self as art, Frame};
use crate::slot_grid::{Direction, Grid, SlotVisual};
use crate::ui_icons::Icon;

pub const BAG_RESERVE: Grid = Grid::new(34, 65, 2, 2, 23, 4);
pub const BAG_HOTBAR: Grid = Grid::new(115, 65, 2, 1, 23, 4);
pub const BAG_KITS: Grid = Grid::new(204, 65, 5, 2, 23, 4);
const BAG_GRIDS: [(usize, Grid); 3] = [(0, BAG_RESERVE), (4, BAG_HOTBAR), (6, BAG_KITS)];

pub fn hit(x: i32, y: i32) -> Option<usize> {
    BAG_GRIDS
        .into_iter()
        .find_map(|(start, grid)| grid.hit(x, y).map(|slot| start + slot))
}

pub fn navigate(selected: usize, dir: Direction) -> usize {
    let rect = |id: usize| {
        BAG_GRIDS
            .into_iter()
            .find_map(|(start, grid)| grid.rect(id.checked_sub(start)?))
    };
    let Some(from) = rect(selected) else {
        return 0;
    };
    let (x, y) = from.center();
    (0..16)
        .filter_map(|id| {
            let (nx, ny) = rect(id)?.center();
            let (major, minor) = match dir {
                Direction::Left => (x - nx, (y - ny).abs()),
                Direction::Right => (nx - x, (y - ny).abs()),
                Direction::Up => (y - ny, (x - nx).abs()),
                Direction::Down => (ny - y, (x - nx).abs()),
            };
            (major > 0).then_some((major + minor * 3, minor, id))
        })
        .min()
        .map_or(selected, |(_, _, id)| id)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct WeaponPortrait {
    base: usize,
    relics: u8,
    donors: [Option<usize>; 2],
}

fn weapon_portrait(r: &sparkshaft::delve::Run, slot: usize) -> Option<WeaponPortrait> {
    let (base, gear) = if slot < 4 {
        let raw = usize::from(r.spare_guns[slot]?);
        (raw, r.spare_gun_meta[slot].map(|m| (m.gun, m.model_ids)))
    } else {
        let hand = slot.checked_sub(4)?;
        let gun = r.fusion.slots.get(hand).copied().flatten()?;
        let models = r.equipped_models(hand)?;
        (usize::from(models[gun.weapon.index()]), Some((gun, models)))
    };
    let mut p = WeaponPortrait {
        base,
        relics: 0,
        donors: [None; 2],
    };
    if let Some((g, models)) = gear {
        p.relics = g.relics;
        let mut n = 0;
        for (frame, id) in models.into_iter().enumerate() {
            if frame != g.weapon.index()
                && g.patterns & (1 << frame) != 0
                && sparkshaft::gun_catalog::GUNS.get(id as usize).is_some()
            {
                p.donors[n] = Some(usize::from(id));
                n += 1;
            }
        }
    }
    Some(p)
}

fn focus_portrait(c: &mut Canvas<'_>, p: WeaponPortrait) -> bool {
    let donors = p.donors.iter().flatten().count();
    if donors == 0 {
        let frame = Frame {
            x: 279,
            y: 165,
            w: 72,
            h: 27,
        };
        c.rect(279, 165, 72, 27, INK);
        art::gun(c.0, p.base, frame, p.relics);
        return false;
    }
    let width = [0, 64, 43][donors];
    for (i, (id, label)) in std::iter::once(p.base)
        .chain(p.donors.into_iter().flatten())
        .zip(["БАЗА", "ДОН. I", "ДОН. II"])
        .enumerate()
    {
        let x = 221 + i as i32 * (width + 1);
        c.rect(x as usize, 165, width as usize, 27, INK);
        c.label(
            (x + 3) as usize,
            166,
            label,
            1,
            if i == 0 { ICE } else { GOLD },
        );
        art::gun(
            c.0,
            id,
            Frame {
                x: x + 1,
                y: 174,
                w: width - 2,
                h: 17,
            },
            if i == 0 { p.relics } else { 0 },
        );
    }
    true
}

fn available_ranks(r: &sparkshaft::delve::Run, family: usize) -> usize {
    use sparkshaft::delve::Mode;
    let depth = if r.mode == Mode::Fight && r.is_campaign() {
        r.room
    } else {
        r.earned_depth()
    };
    (family * RANKS..(family + 1) * RANKS)
        .filter(|&i| !r.build.owned[i] && Build::unlock_room(i).is_some_and(|gate| gate <= depth))
        .take(3)
        .count()
}

pub fn paint(
    out: &mut [u8],
    r: &sparkshaft::delve::Run,
    selected: usize,
    hovered: Option<usize>,
    dragging: Option<usize>,
    notice: Option<&str>,
) {
    paint_bound(out, r, selected, hovered, dragging, notice, None);
}

pub(super) fn paint_bound(
    out: &mut [u8],
    r: &sparkshaft::delve::Run,
    selected: usize,
    hovered: Option<usize>,
    dragging: Option<usize>,
    notice: Option<&str>,
    controls: Option<&crate::controls::Controls>,
) {
    if out.len() < W * H * 4 {
        return;
    }
    let mut c = Canvas(out);
    c.plate(13, 10, 358, 193);
    c.label(29, 28, "ИНВЕНТАРЬ ДОБЫЧИ", 2, GOLD);
    c.label(34, 52, "ЗАПАС", 1, GOLD);
    c.label(115, 52, "В РУКАХ", 1, GOLD);
    c.label(204, 52, &format!("МУФТЫ: {}", r.upgrade_kits), 1, GOLD);
    art::draw(
        c.0,
        Icon::UpgradeKit,
        Frame {
            x: 273,
            y: 45,
            w: 21,
            h: 18,
        },
        r.upgrade_kits == 0,
    );
    c.rect(188, 52, 1, 68, BRASS);
    c.rect(30, 121, 325, 1, BRASS);
    c.label(34, 126, "РЕЛИКВИИ", 1, GOLD);
    c.label(34, 137, "ВЕРСТАК", 1, MUTE);
    c.label(111, 137, "ГРИГ: СВЕРХКРАФТ", 1, MUTE);
    for ix in 0..7 {
        let (x, count) = if ix < 3 {
            (34 + 23 * ix as i32, (r.fusion.held_relics() >> ix) & 1)
        } else {
            (111 + 21 * (ix - 3) as i32, r.master_stock.relics[ix - 3])
        };
        art::draw(
            c.0,
            Icon::Relic(ix),
            Frame {
                x,
                y: 146,
                w: 12,
                h: 13,
            },
            count == 0,
        );
        c.label(
            (x + 12) as usize,
            150,
            &count.to_string(),
            1,
            if count == 0 { MUTE } else { PAPER },
        );
    }
    c.label(221, 124, "БОЕВЫЕ ЧАРЫ", 1, GOLD);
    let spells = Grid::new(218, 135, 5, 1, 22, 4);
    for (i, action) in crate::controls::SPELL_ACTIONS.into_iter().enumerate() {
        let key = crate::controls::quick_key(controls, action);
        let id = r.spellbook.and_then(|book| book[i]);
        let unlocked = r.spell_cost(i).is_some();
        crate::slot_grid::draw(
            c.0,
            spells,
            i,
            SlotVisual {
                occupied: unlocked,
                ..Default::default()
            },
        );
        let q = spells.rect(i).unwrap();
        if let Some(icon) = id
            .map(Icon::SpellId)
            .or_else(|| r.spellbook.is_none().then_some(Icon::Spell(i)))
        {
            art::draw(
                c.0,
                icon,
                Frame {
                    x: q.x + 2,
                    y: q.y + 1,
                    w: 18,
                    h: 15,
                },
                !unlocked,
            );
        }
        c.label(
            (q.x + if key.chars().count() == 1 { 2 } else { (q.w - 18) / 2 + 1 }) as usize,
            (q.y + 14) as usize,
            key,
            1,
            if unlocked { PAPER } else { MUTE },
        );
    }
    c.rect(30, 162, 325, 1, BRASS);
    let weapon = |id: usize| weapon_portrait(r, id);
    for (slot, model) in [r.melee_loadout, r.melee_secondary].into_iter().enumerate() {
        if let Some(tool) = model {
            let x = 115 + slot as i32 * 27;
            c.rect(x as usize, 92, 23, 23, INK);
            art::melee(
                c.0,
                tool,
                Frame {
                    x: x + 1,
                    y: 95,
                    w: 21,
                    h: 16,
                },
            );
        }
    }
    for (start, grid) in BAG_GRIDS {
        for i in 0..grid.cols * grid.rows {
            let id = start + i;
            let gun = if id < 6 { weapon(id) } else { None };
            let module = id.checked_sub(6).map(|family| {
                let rank = r.build.stats().level(Effect::ALL[family]);
                (
                    family,
                    rank,
                    r.upgrade_kits > 0 && available_ranks(r, family) > 0,
                )
            });
            crate::slot_grid::draw(
                c.0,
                grid,
                i,
                SlotVisual {
                    occupied: gun.is_some()
                        || module.is_some_and(|(_, rank, usable)| rank > 0 || usable),
                    selected: id == selected,
                    hovered: hovered == Some(id),
                    dragging: dragging == Some(id),
                },
            );
            let rect = grid.rect(i).unwrap();
            let inner = Frame {
                x: rect.x + 1,
                y: rect.y + 1,
                w: rect.w - 2,
                h: rect.h - 2,
            };
            if let Some(gun) = gun {
                art::gun(c.0, gun.base, inner, gun.relics);
                for i in 0..gun.donors.iter().flatten().count() {
                    c.rect(
                        (rect.x + 2) as usize + i * 3,
                        (rect.y + rect.h - 4) as usize,
                        2,
                        2,
                        GOLD,
                    );
                }
            } else if let Some((family, rank, usable)) = module {
                module_icon_art::draw(c.0, family, rect.x, rect.y, rank, usable);
            }
        }
    }
    let (name, help) = match selected {
        0..=5 => {
            let name = weapon(selected)
                .and_then(|p| sparkshaft::gun_catalog::GUNS.get(p.base))
                .map_or("ПУСТО", |g| g.name);
            let desc = if weapon(selected).is_none() {
                "Выберите занятый слот"
            } else if selected < 4 {
                "ENTER: взять оружие в руки"
            } else {
                "ENTER: убрать оружие в запас"
            };
            (name.to_string(), desc.to_string())
        }
        6..=15 => {
            let family = selected - 6;
            let effect = Effect::ALL[family];
            let rank = r.build.stats().level(effect);
            let levels = available_ranks(r, family);
            let help = if rank as usize >= RANKS {
                "ПРЕДЕЛ РАНГА / МУФТА НЕ РАСХОДУЕТСЯ".into()
            } else if levels == 0 {
                "СЛЕДУЮЩИЙ РАНГ ОТКРОЕТСЯ ГЛУБЖЕ".into()
            } else if r.upgrade_kits == 0 {
                "НЕТ МУФТ ДЛЯ ПОВЫШЕНИЯ РАНГА".into()
            } else {
                format!("ENTER: МУФТА: +{levels} К РАНГУ")
            };
            (format!("{} / РАНГ {rank}/{RANKS}", effect.title()), help)
        }
        _ => (String::new(), String::new()),
    };
    let selected_gun = weapon(selected);
    let hybrid = selected_gun.is_some_and(|p| focus_portrait(&mut c, p));
    c.label(30, 167, &name, 1, ICE);
    c.label(30, 178, &help, 1, PAPER);
    let donors = if hybrid {
        selected_gun.map(|p| {
            p.donors
                .into_iter()
                .flatten()
                .filter_map(|i| sparkshaft::gun_catalog::GUNS.get(i))
                .map(|g| g.name)
                .collect::<Vec<_>>()
                .join(" + ")
        })
    } else {
        None
    };
    let footer = notice
        .map(str::to_string)
        .or(donors)
        .unwrap_or_else(|| {
            use crate::controls::{Action, key_label};
            let choice = |action: Action| {
                key_label(controls.map_or_else(|| action.default_binding(), |map| map.binding(action)).primary)
            };
            format!("{} / ESC: НАЗАД   {} {} {} {} ВЫБОР",
                choice(Action::Bag),
                choice(Action::MenuLeft), choice(Action::MenuUp),
                choice(Action::MenuDown), choice(Action::MenuRight))
        });
    c.label(
        30,
        190,
        &footer
            .chars()
            .take(if hybrid { 30 } else { 41 })
            .collect::<String>(),
        1,
        MUTE,
    );
}

#[cfg(test)]
mod bag_tests {
    use super::*;
    #[test]
    fn inventory_footer_shows_actual_close_key_not_default_i() {
        use crate::controls::{Action, Controls};
        use bevy::input::keyboard::KeyCode;
        let run = sparkshaft::delve::Run::new();
        let mut a = vec![0; W * H * 4];
        let mut b = a.clone();
        let mut controls = Controls::default();
        controls.set(Action::Bag, Some(KeyCode::KeyP), None)
            .expect_err("the new default pair console owns P");
        controls.set(Action::Bag, Some(KeyCode::KeyZ), None).unwrap();
        paint(&mut a, &run, 0, None, None, None);
        paint_bound(&mut b, &run, 0, None, None, None, Some(&controls));
        assert_eq!(a[..189 * W * 4], b[..189 * W * 4]);
        assert_ne!(a[189 * W * 4..], b[189 * W * 4..]);
    }
    #[test]
    fn production_paint_shows_items_and_drag_without_changing_run() {
        let mut run = sparkshaft::delve::Run::new();
        run.spare_guns[0] = Some(5);
        run.upgrade_kits = 2;
        run.spellbook = Some([Some(0), None, None, None, None]);
        for (w, h, scale) in [(384, 216, 1), (1536, 864, 4)] {
            let mut normal = vec![0; w * h * 4];
            let mut dragging = normal.clone();
            paint(&mut normal, &run, 0, None, None, Some("Взято"));
            paint(&mut dragging, &run, 0, Some(0), Some(0), Some("Взято"));
            let sample = |buf: &[u8], x: usize, y: usize| -> [u8; 4] {
                let index = (y * scale * w + x * scale) * 4;
                buf[index..index + 4].try_into().unwrap()
            };
            assert_ne!(sample(&normal, 34, 65), sample(&dragging, 34, 65));
            assert_eq!(sample(&normal, 225, 138)[3], 255);
            assert_eq!(sample(&normal, 0, 0), [0; 4]);
        }
        assert_eq!(run.spare_guns[0], Some(5));
        assert_eq!(run.upgrade_kits, 2);
    }

    #[test]
    fn real_inventory_renders_full_models_and_separate_read_only_relic_stock() {
        use sparkshaft::{delve::Run, delve_forge::Item, gun_catalog::GUNS};
        let mut run = Run::new();
        run.spare_guns = [Some(0), Some(11), Some((GUNS.len() - 1) as _), Some(20)];
        run.upgrade_kits = 2;
        run.spellbook = Some([Some(0), Some(33), None, None, Some(129)]);
        run.melee_loadout = Some(sparkshaft::delve::melee::MeleeId::ALL[0]);
        run.melee_secondary = Some(sparkshaft::delve::melee::MeleeId::ALL[7]);
        assert!(run.fusion.award_relic(Item::RingEtching));
        run.master_stock.relics = [0, 2, 3, 1];
        for (w, h, scale) in [(384, 216, 1), (1536, 864, 4)] {
            let mut stock = vec![0; w * h * 4];
            let mut empty = stock.clone();
            paint(&mut stock, &run, 2, None, None, None);
            let old = run.master_stock.relics;
            run.master_stock.relics = [0; 4];
            paint(&mut empty, &run, 2, None, None, None);
            run.master_stock.relics = old;
            for y in 0..h {
                for x in 0..w {
                    let p = (y * w + x) * 4;
                    if stock[p..p + 4] != empty[p..p + 4] {
                        assert!((111 * scale..196 * scale).contains(&x));
                        assert!((146 * scale..159 * scale).contains(&y));
                    }
                }
            }
            assert_ne!(stock, empty);
            assert!(hit(140, 153).is_none());
            if scale == 4
                && let Some(path) = std::env::var_os("SPARK_INVENTORY_FRAME")
            {
                std::fs::write(path, stock).unwrap();
            }
        }
        assert_eq!(run.master_stock.relics, [0, 2, 3, 1]);
        assert_eq!(run.fusion.held_relics(), 1);
    }

    #[test]
    fn hybrid_portrait_uses_own_donors_in_both_hands_and_from_parked_snapshot() {
        use sparkshaft::{
            delve::Run,
            delve_forge::{FusedGun, Weapon},
            gun_catalog::GunId,
        };
        let mut r = Run::new();
        r.gun_ids = [0, 1, 2];
        let hybrid = FusedGun {
            weapon: Weapon::Impulse,
            patterns: 0b111,
            relics: 0,
        };
        r.fusion.slots = [
            Some(hybrid),
            Some(FusedGun {
                weapon: Weapon::Drill,
                patterns: 0b110,
                relics: 0,
            }),
        ];
        let pick = |chassis| {
            sparkshaft::gun_catalog::GUNS
                .iter()
                .enumerate()
                .filter(|(_, g)| g.chassis == chassis)
                .nth(1)
                .unwrap()
                .0 as GunId
        };
        let exact = [0, pick(1), pick(2)];
        r.equipped_gun_models = [Some(exact), Some([0, 1, 2])];
        assert_eq!(
            weapon_portrait(&r, 4).unwrap().donors,
            [Some(usize::from(exact[1])), Some(usize::from(exact[2]))]
        );
        assert_eq!(weapon_portrait(&r, 5).unwrap().donors, [Some(1), None]);
        let mut a = vec![0; crate::hi_canvas::WIDTH * crate::hi_canvas::HEIGHT * 4];
        let mut b = a.clone();
        paint(&mut a, &r, 4, None, None, None);
        r.equipped_gun_models[1] = Some([0, exact[1], 2]);
        paint(&mut b, &r, 4, None, None, None);
        let preview = |img: &[u8]| {
            (165 * 4..192 * 4)
                .flat_map(|y| {
                    let from = (y * crate::hi_canvas::WIDTH + 221 * 4) * 4;
                    &img[from..from + 132 * 16]
                })
                .copied()
                .collect::<Vec<_>>()
        };
        assert_eq!(
            preview(&a),
            preview(&b),
            "other hand cannot replace the selected donor model"
        );
        r.bag_enter(4).unwrap();
        assert_eq!(
            weapon_portrait(&r, 0).unwrap().donors,
            [Some(usize::from(exact[1])), Some(usize::from(exact[2]))]
        );
        paint(&mut b, &r, 0, None, None, None);
        assert_eq!(
            preview(&a),
            preview(&b),
            "same physical item keeps its portrait in spare storage"
        );
        if let Some(path) = std::env::var_os("SPARK_HYBRID_FRAME") {
            std::fs::write(path, b).unwrap();
        }
    }
    #[test]
    fn bag_hit_and_navigation_reach_all_three_groups() {
        for (start, grid) in BAG_GRIDS {
            for i in 0..grid.cols * grid.rows {
                let (x, y) = grid.rect(i).unwrap().center();
                assert_eq!(hit(x, y), Some(start + i));
            }
        }
        assert_eq!(hit(62, 90), None);
        assert_eq!(navigate(1, Direction::Right), 4);
        assert_eq!(navigate(5, Direction::Right), 6);
        assert_eq!(navigate(4, Direction::Left), 1);
        assert_eq!(navigate(14, Direction::Up), 9);
    }
}
