// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use sparkshaft::delve::bench_grid::{BenchSource, SOURCES};
use sparkshaft::delve_forge::Item;
use sparkshaft::gun_catalog::GUNS;

use crate::inventory_icons::{self as art, Frame};
use crate::slot_grid::{Direction, SlotRect};
use crate::ui_icons::Icon;

const HEADING_Y: i32 = 49;
const CELLS: [usize; 16] = [0, 1, 2, 3, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];

fn cell_rect(index: usize) -> Option<SlotRect> {
    let (x, y, w) = match index {
        0..=2 => (271, 79 + (index as i32) * 15, 83),
        3 => (214, 152, 140),
        5 => (29, 152, 84),
        6 => (117, 152, 84),
        7..=16 => {
            let i = (index - 7) as i32;
            (29 + (i % 2) * 88, 78 + (i / 2) * 14, 84)
        }
        _ => return None,
    };
    Some(SlotRect { x, y, w, h: 10 })
}

pub(crate) fn hit(x: i32, y: i32) -> Option<usize> {
    CELLS.into_iter().find(|i| {
        cell_rect(*i).is_some_and(|r| x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h)
    })
}

pub(crate) fn navigate(current: usize, direction: Direction) -> usize {
    let Some(origin) = cell_rect(current) else {
        return 7;
    };
    let (x, y) = origin.center();
    CELLS
        .into_iter()
        .filter_map(|i| {
            let (a, b) = cell_rect(i)?.center();
            let (dx, dy) = (a - x, b - y);
            let (forward, cross) = match direction {
                Direction::Left => (-dx, dy),
                Direction::Right => (dx, dy),
                Direction::Up => (-dy, dx),
                Direction::Down => (dy, dx),
            };
            (forward > 0).then_some((4 * cross.abs() + forward, i))
        })
        .min()
        .map_or(current, |(_, i)| i)
}

fn icon(r: &Run, source: BenchSource) -> Option<(Icon, u8)> {
    match source {
        BenchSource::Relic(_) => Some((
            Icon::Relic(match r.bench_source_relic(source)? {
                Item::RingEtching => 0,
                Item::MarkSeal => 1,
                Item::SpellSpark => 2,
                _ => return None,
            }),
            0,
        )),
        _ => {
            let (gun, id) = r.bench_gun_source(source)?;
            Some((Icon::Gun(id), gun.relics))
        }
    }
}

fn source_name(r: &Run, source: BenchSource) -> Option<&'static str> {
    match source {
        BenchSource::Relic(_) => Some(match r.bench_source_relic(source)? {
            Item::RingEtching => "КОЛЬЦО",
            Item::MarkSeal => "ПЕЧАТЬ",
            Item::SpellSpark => "ИСКРА",
            _ => return None,
        }),
        _ => GUNS.get(r.bench_gun_source(source)?.1).map(|g| g.name),
    }
}
fn cell(
    c: &mut Canvas,
    index: usize,
    text: &str,
    focus: bool,
    bright: bool,
    badge: Option<(Icon, u8)>,
) {
    let SlotRect { x, y, w, h } = cell_rect(index).unwrap();
    c.r(x, y, w, h, if focus { 0x50392e } else { 0x211a24 });
    c.r(x, y, w, 1, if focus { GOLD } else { 0x694e49 });
    let pad = if let Some((badge, relics)) = badge {
        c.r(x + 2, y + 1, 16, 8, 0x100e19);
        let area = Frame {
            x: x + 2,
            y: y + 1,
            w: 16,
            h: 8,
        };
        if let Icon::Gun(id) = badge {
            art::gun(c.0, id, area, relics);
        } else {
            art::draw(c.0, badge, area, false);
        }
        20
    } else {
        3
    };
    c.fit(
        text,
        x + pad,
        y + 2,
        ((w - pad - 2) / 6) as usize,
        if focus {
            GOLD
        } else if bright {
            PAPER
        } else {
            MUTE
        },
    );
}
pub(super) fn draw(c: &mut Canvas, r: &Run) {
    c.dim();
    c.plate(18, 38, 348, 161, GOLD);
    c.center("МЕДНЫЙ ВЕРСТАК", 192, HEADING_Y, 2, GOLD);
    c.t("СУМКА / СНАРЯЖЕНИЕ", 29, 65, 1, PAPER);
    c.t(
        &format!("ЗАРЯДЫ {}/3", r.fusion.remaining()),
        269,
        65,
        1,
        ICE,
    );
    for (i, source) in SOURCES.into_iter().enumerate() {
        let reserved = r.bench_draft.loaded.contains(&Some(source));
        let name = (!reserved).then(|| source_name(r, source)).flatten();
        cell(
            c,
            7 + i,
            name.unwrap_or(""),
            r.bench_cursor == 7 + i,
            name.is_some(),
            (!reserved).then(|| icon(r, source)).flatten(),
        );
    }
    for (i, header) in ["ОСНОВА", "ДОНОР", "РЕЛИКВИЯ"].into_iter().enumerate() {
        let y = 79 + i as i32 * 15;
        c.t(header, 214, y + 3, 1, PAPER);
        let src = r.bench_draft.loaded[i];
        let name = src.and_then(|s| source_name(r, s));
        cell(
            c,
            i,
            name.unwrap_or(""),
            r.bench_cursor == i || r.bench_draft.target_index() == Some(i),
            name.is_some(),
            src.and_then(|s| icon(r, s)),
        );
    }
    if let Ok(result) = r.bench_preview() {
        let donor = result
            .donor_id
            .and_then(|i| GUNS.get(i))
            .map_or("+ РЕЛИКВИЯ", |g| g.name);
        let base = GUNS.get(result.gun_id).map_or("?", |g| g.name);
        c.fit(&format!("{base} / {donor}"), 215, 127, 22, ICE);
        c.t(
            &format!(
                "УЗОРЫ {} / МЕТКИ {}",
                result.gun.patterns.count_ones(),
                result.gun.relics.count_ones()
            ),
            215,
            139,
            1,
            ICE,
        );
    } else {
        c.t("ОСНОВА + ОДНА ДЕТАЛЬ", 215, 128, 1, MUTE);
    }
    cell(
        c,
        3,
        "СОБРАТЬ -1 ЗАРЯД",
        r.bench_cursor == 3,
        r.bench_preview().is_ok(),
        r.bench_preview()
            .ok()
            .map(|b| (Icon::Gun(b.gun_id), b.gun.relics)),
    );
    cell(
        c,
        5,
        "НОВАЯ ПУШ.",
        r.bench_cursor == 5,
        true,
        Some((Icon::Blueprint, 0)),
    );
    cell(
        c,
        6,
        "СВЕРХКРАФТ",
        r.bench_cursor == 6,
        true,
        Some((Icon::Blueprint, 0)),
    );
    c.center(
        match r.bench_notice {
            1 => "СОБРАНО",
            3 => "НЕСОВМЕСТИМО. ЗАРЯД НЕ ПОТРАЧЕН.",
            _ => "ENTER ПОЛОЖИТЬ / ЗАБРАТЬ. ESC НАЗАД.",
        },
        192,
        178,
        1,
        if r.bench_notice == 3 { RED } else { PAPER },
    );
}

#[cfg(test)]
mod heading_tests {
    use super::*;

    #[test]
    fn bench_heading_keeps_clear_rows_between_shortcut_and_column_labels() {
        for density in [1, 4] {
            let (w, h) = (384 * density, 216 * density);
            let mut pixels = vec![0; w * h * 4];
            let mut vertical_bounds = |draw: &dyn Fn(&mut [u8])| {
                pixels.fill(0);
                draw(&mut pixels);
                let occupied = |row: usize| {
                    pixels[row * w * 4..(row + 1) * w * 4]
                        .chunks_exact(4)
                        .any(|p| p[3] != 0)
                };
                (
                    (0..h).find(|&y| occupied(y)).unwrap(),
                    (0..h).rfind(|&y| occupied(y)).unwrap(),
                )
            };

            let (_, shortcut_bottom) = vertical_bounds(&|out| {
                crate::font::label(out, "F8: МАСТЕРСКАЯ", 241, 41, 1, PAPER);
            });
            let (heading_top, heading_bottom) = vertical_bounds(&|out| {
                Canvas(out).center("МЕДНЫЙ ВЕРСТАК", 192, HEADING_Y, 2, GOLD);
            });
            let (column_top, _) = vertical_bounds(&|out| {
                Canvas(out).t("СУМКА / СНАРЯЖЕНИЕ", 29, 65, 1, PAPER);
            });

            assert!(shortcut_bottom + density < heading_top);
            assert!(heading_bottom + density < column_top);
        }
    }
}
