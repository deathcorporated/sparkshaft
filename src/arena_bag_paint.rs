// SPDX-License-Identifier: GPL-3.0-only
//! Original copper inventory layout with shared input and raster geometry.
use crate::font;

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

use crate::slot_grid::{Direction, Grid, SlotVisual};
use crate::ui_icons::{self, Icon};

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

pub fn paint(
    out: &mut [u8],
    r: &sparkshaft::delve::Run,
    selected: usize,
    hovered: Option<usize>,
    dragging: Option<usize>,
    notice: Option<&str>,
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
    c.rect(188, 52, 1, 68, BRASS);
    c.rect(30, 121, 325, 1, BRASS);
    c.label(34, 129, "БОЕВЫЕ ЧАРЫ", 1, GOLD);
    c.label(34, 143, "МЕНЯЮТСЯ В ГОРОДЕ", 1, MUTE);
    let spells = Grid::new(174, 127, 5, 1, 19, 5);
    for (i, key) in ["Q", "E", "1", "2", "3"].iter().enumerate() {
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
        let rect = spells.rect(i).unwrap();
        let (x, y) = rect.center();
        if let Some(icon) = id
            .map(Icon::SpellId)
            .or_else(|| r.spellbook.is_none().then_some(Icon::Spell(i)))
        {
            ui_icons::draw(c.0, icon, x - 3, y - 4, 1, !unlocked);
        }
        c.label(
            (rect.x + 2) as usize,
            (rect.y + 10) as usize,
            key,
            1,
            if unlocked { PAPER } else { MUTE },
        );
    }
    c.rect(30, 152, 325, 1, BRASS);
    let weapon = |id: usize| {
        if id < 4 {
            r.spare_guns[id]
        } else {
            r.fusion.slots[id - 4].map(|gun| r.gun_ids[gun.weapon.index()])
        }
    };
    for (start, grid) in BAG_GRIDS {
        for i in 0..grid.cols * grid.rows {
            let id = start + i;
            let gun = if id < 6 { weapon(id) } else { None };
            let usable = id >= 6 && r.upgrade_kits > 0;
            crate::slot_grid::draw(
                c.0,
                grid,
                i,
                SlotVisual {
                    occupied: gun.is_some() || usable,
                    selected: id == selected,
                    hovered: hovered == Some(id),
                    dragging: dragging == Some(id),
                },
            );
            let rect = grid.rect(i).unwrap();
            let (x, y) = rect.center();
            if let Some(gun) = gun {
                ui_icons::draw(c.0, Icon::Gun(gun as usize), x - 7, y - 7, 2, false);
            } else if id >= 6 {
                ui_icons::draw(c.0, Icon::UpgradeKit, x - 7, y - 7, 2, !usable);
                c.label(
                    (rect.x + 2) as usize,
                    (rect.y + 2) as usize,
                    &format!("{}", i + 1),
                    1,
                    if usable { PAPER } else { MUTE },
                );
            }
        }
    }
    let (name, help) = match selected {
        0..=5 => {
            let name = weapon(selected)
                .and_then(|id| sparkshaft::gun_catalog::GUNS.get(id as usize))
                .map_or("ПУСТО", |g| g.name);
            let desc = if weapon(selected).is_none() {
                "Выберите занятый слот"
            } else if selected < 4 {
                "ENTER: взять оружие в руки"
            } else {
                "ENTER: убрать оружие в запас"
            };
            (name, desc)
        }
        6..=15 => (
            sparkshaft::delve_build::Effect::ALL[selected - 6].title(),
            "ENTER: применить муфту (до +3 рангов)",
        ),
        _ => ("", ""),
    };
    c.label(30, 157, name, 1, ICE);
    c.label(30, 168, help, 1, PAPER);
    if let Some(notice) = notice {
        c.label(
            30,
            179,
            &notice.chars().take(52).collect::<String>(),
            1,
            GOLD,
        );
    }
    c.label(30, 190, "WASD / СТРЕЛКИ: ВЫБОР   I / ESC: НАЗАД", 1, MUTE);
}

#[cfg(test)]
mod bag_tests {
    use super::*;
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
            assert_eq!(sample(&normal, 180, 138)[3], 255);
            assert_eq!(sample(&normal, 0, 0), [0; 4]);
        }
        assert_eq!(run.spare_guns[0], Some(5));
        assert_eq!(run.upgrade_kits, 2);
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
