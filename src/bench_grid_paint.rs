// SPDX-License-Identifier: GPL-3.0-only
use super::*;
use sparkshaft::delve::bench_grid::{BenchSource, SOURCES};
use sparkshaft::delve_forge::Item;
use sparkshaft::gun_catalog::GUNS;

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
fn cell(c: &mut Canvas, x: i32, y: i32, w: i32, text: &str, focus: bool, bright: bool) {
    c.r(x, y, w, 10, if focus { 0x50392e } else { 0x211a24 });
    c.r(x, y, w, 1, if focus { GOLD } else { 0x694e49 });
    c.fit(
        text,
        x + 3,
        y + 2,
        ((w - 6) / 6) as usize,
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
    c.center("МЕДНЫЙ ВЕРСТАК", 192, 47, 2, GOLD);
    c.t("СУМКА / СНАРЯЖЕНИЕ", 29, 65, 1, PAPER);
    c.t(
        &format!("ЗАРЯДЫ {}/3", r.fusion.remaining()),
        269,
        65,
        1,
        ICE,
    );
    for (i, source) in SOURCES.into_iter().enumerate() {
        let name = source_name(r, source);
        let label = if r.bench_draft.loaded.contains(&Some(source)) {
            "НА ВЕРСТАКЕ"
        } else {
            name.unwrap_or("—")
        };
        cell(
            c,
            29 + (i % 2) as i32 * 88,
            78 + (i / 2) as i32 * 14,
            84,
            label,
            r.bench_cursor == 7 + i,
            name.is_some() && !r.bench_draft.loaded.contains(&Some(source)),
        );
    }
    for (i, header) in ["ОСНОВА", "ДОНОР", "РЕЛИКВИЯ"].into_iter().enumerate() {
        let y = 79 + i as i32 * 15;
        c.t(header, 214, y + 3, 1, PAPER);
        let name = r.bench_draft.loaded[i].and_then(|s| source_name(r, s));
        cell(
            c,
            271,
            y,
            83,
            name.unwrap_or("ПУСТО"),
            r.bench_cursor == i,
            name.is_some(),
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
        214,
        152,
        140,
        "ПОДТВЕРДИТЬ  -1 ЗАРЯД",
        r.bench_cursor == 3,
        r.bench_preview().is_ok(),
    );
    cell(c, 29, 152, 84, "НОВАЯ ПУШКА", r.bench_cursor == 5, true);
    cell(c, 117, 152, 84, "СВЕРХКРАФТ", r.bench_cursor == 6, true);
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
