// SPDX-License-Identifier: GPL-3.0-only
//! One selected perk for a new expedition; preparing a different kit cannot
//! alter a resumed checkpoint or reimburse that expedition's used charge.
use super::*;
use crate::feedback_menu::ToolRow;
use sparkshaft::delve::mech::Mech;

pub(super) fn available(progress: DifficultyProgress, id: u8) -> bool {
    id == 0 || progress.cleared(id)
}

pub(super) fn prepare(run: &mut Run, id: u8, progress: DifficultyProgress) {
    let id = if available(progress, id) { id } else { 0 };
    run.mech = if id == 1 {
        Mech::Available
    } else {
        Mech::Spent
    };
    run.equip_expedition_tool(Tool::for_tier(id));
}

pub(super) fn free_walk(p: &ArenaPlay) -> bool {
    let t = &p.town;
    p.home
        && t.dialog.is_none()
        && !t.contract_menu
        && !t.arsenal_menu
        && !t.artifact_menu
        && !t.trial_menu
        && !t.master_shop
        && !t.magic_menu
        && !t.academy_menu
        && !t.whistle_page
}

pub(super) fn controls(p: &mut ArenaPlay, keys: &ButtonInput<KeyCode>, enter: bool) -> bool {
    use KeyCode::*;
    if let Some(selection) = &mut p.loadout_menu {
        if keys.any_just_pressed([Escape, KeyG]) {
            p.loadout_menu = None;
            p.town.message = None;
            return true;
        }
        let dx = keys.any_just_pressed([ArrowRight, KeyD]) as i16
            - keys.any_just_pressed([ArrowLeft, KeyA]) as i16;
        let dy = keys.any_just_pressed([ArrowDown, KeyS]) as i16
            - keys.any_just_pressed([ArrowUp, KeyW]) as i16;
        *selection = (*selection as i16 + dx * 5 + dy).rem_euclid(10) as usize;
        let id = *selection as u8;
        if enter && available(p.difficulty_progress, id) && id != p.loadout {
            p.loadout = id;
            p.cues.push("forge-confirm");
            save_town(p);
        }
        return true;
    }
    if free_walk(p) && keys.just_pressed(KeyG) {
        p.loadout_menu = Some(usize::from(p.loadout));
        p.home_pulse = TownKeys::default();
        p.lag = 0.;
        return true;
    }
    false
}

fn rows(progress: DifficultyProgress) -> [ToolRow; 10] {
    std::array::from_fn(|id| {
        let unlocked = available(progress, id as u8);
        let (title, detail) = match id {
            0 => (
                "Базовый набор",
                "Без дополнительного инструмента. Всё старое оружие и магия на месте.",
            ),
            1 => (
                "Рудоход",
                "Паркуется после первой зачистки. G — сесть. Пробел — ударная волна. Семь единиц брони.",
            ),
            _ => {
                let tool = Tool::for_tier(id as u8).expect("known equipment tier");
                (tool.title(), tool.description())
            }
        };
        ToolRow {
            title,
            detail: if unlocked { detail } else { requirements(id) },
            unlocked,
        }
    })
}
fn requirements(id: usize) -> &'static str {
    match id {
        1 => "Рудоход: пройди всю основную шахту на сложности 1.",
        2 => "Сигнальная обманка: пройди всю основную шахту на сложности 2.",
        3 => "Морозный заряд: пройди всю основную шахту на сложности 3.",
        4 => "Переносной щит: пройди всю основную шахту на сложности 4.",
        5 => "Обратный поток: пройди всю основную шахту на сложности 5.",
        6 => "Импульсный тормоз: пройди всю основную шахту на сложности 6.",
        7 => "Скоба стяжки: пройди всю основную шахту на сложности 7.",
        8 => "Искровая ловушка: пройди всю основную шахту на сложности 8.",
        _ => "Громовой фронт: пройди всю основную шахту на сложности 9.",
    }
}

pub(super) fn paint(out: &mut [u8], p: &ArenaPlay) {
    if let Some(selection) = p.loadout_menu {
        crate::feedback_menu::tools(
            out,
            selection,
            usize::from(p.loadout),
            &rows(p.difficulty_progress),
        );
    } else if free_walk(p) && p.options.hints {
        crate::feedback_menu::tools_hint(out);
    } else if p.run.mode == Mode::Won
        && !p.home
        && let Some(tier) = p.last_permit
    {
        let label = format!("ДОПУСК {tier}: НОВОЕ СНАРЯЖЕНИЕ В ПОСЁЛКЕ");
        crate::font::rect(out, 53, 56, 278, 13, 0x1c2a34);
        crate::font::label(out, &label, 64, 59, 1, 0xe6b982);
    }
}
