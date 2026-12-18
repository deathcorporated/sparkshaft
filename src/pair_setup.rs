// SPDX-License-Identifier: GPL-3.0-only
//! Readable pair selection in a stable room. An accepted choice belongs to
//! this campaign seed; the modal neither advances arena time nor handles loot.
use super::*;
use crate::{
    delve_paint::pair_panel::{self, PanelAction, PanelKeys, PanelState},
    font,
};
use sparkshaft::{
    delve::{
        melee::MeleeId,
        weapon_profiles::{PairError, WeaponUnit},
    },
    gun_catalog,
};

pub(super) const FILE_NAME: &str = "weapon-pair-v1.txt";

fn token(unit: WeaponUnit) -> String {
    match unit {
        WeaponUnit::Melee(id) => format!("m{}", id as u16),
        WeaponUnit::Ranged(id) => format!("g{id}"),
    }
}
fn parse(raw: &str) -> Option<WeaponUnit> {
    let (kind, id) = raw.split_at_checked(1)?;
    let item = match kind {
        "m" => WeaponUnit::Melee(MeleeId::from_index(id.parse().ok()?)?),
        "g" => WeaponUnit::Ranged(gun_catalog::parse_id(id, gun_catalog::GUNS.len())?),
        _ => return None,
    };
    (token(item) == raw).then_some(item)
}
fn encode(seed: u64, pair: [WeaponUnit; 2]) -> String {
    format!("pairs-v1 {seed} {} {}\n", token(pair[0]), token(pair[1]))
}
fn decode(raw: &str, seed: u64) -> Option<[WeaponUnit; 2]> {
    if raw.len() > 128 || seed == 0 {
        return None;
    }
    let mut p = raw.split_ascii_whitespace();
    if p.next()? != "pairs-v1" || p.next()?.parse::<u64>().ok()? != seed {
        return None;
    }
    let pair = [parse(p.next()?)?, parse(p.next()?)?];
    (pair[0] != pair[1] && encode(seed, pair) == raw).then_some(pair)
}
fn can_prepare(p: &ArenaPlay) -> bool {
    p.town.hero.has_campaign_clear() || p.town.profile.plot_depth() > 0
}

fn active_path(p: &ArenaPlay) -> Option<PathBuf> {
    (p.run.is_campaign() && p.run.run_seed != 0)
        .then(|| p.file.as_ref().map(|path| path.with_file_name(FILE_NAME)))
        .flatten()
}

pub(super) fn prepare(p: &mut ArenaPlay, resume: bool) {
    let unlocked = can_prepare(p);
    p.run.set_pair_unlocked(unlocked);
    if !unlocked || !resume {
        return;
    }
    if let Some(path) = active_path(p)
        && let Ok(file) = std::fs::File::open(path)
    {
        use std::io::Read;
        let mut raw = String::new();
        if file.take(129).read_to_string(&mut raw).is_ok()
            && let Some(pair) = decode(&raw, p.run.run_seed)
        {
            let _ = p.run.select_weapon_pair(pair);
        }
    }
}

fn safe(p: &ArenaPlay) -> bool {
    !p.home
        && p.run.mode == Mode::Fork
        && !p.run.bench_ui
        && !p.bag_open
        && !p.settings_open
        && p.difficulty_open.is_none()
        && p.story_battle.is_none()
        && p.story_page.is_none()
        && p.field_guide.is_none()
        && !p.loot_toast.as_ref().is_some_and(|v| v.visible(&p.run))
}

pub(super) fn controls(
    p: &mut ArenaPlay,
    toggle: bool,
    cancel: bool,
    enter: bool,
    row_step: i8,
    pointer: inventory_pointer::PointerFrame,
) -> bool {
    if !safe(p) {
        p.pair_menu = None;
        return false;
    }
    if let Some(mut panel) = p.pair_menu.take() {
        if pointer.pressed
            && let Some((x, y)) = pointer.point
        {
            panel.select_at(&p.run, x, y);
        }
        let path = active_path(p);
        let action = panel.input_with(
            &mut p.run,
            PanelKeys {
                row_step,
                confirm: enter,
                close: cancel || toggle,
            },
            |run, pair| {
                run.check_weapon_pair(pair)?;
                if let Some(file) = &path
                    && let Err(err) = super::super::save_to(file, &encode(run.run_seed, pair))
                {
                    warn!("Could not save weapon pair: {err}");
                    return Err(PairError::Storage);
                }
                run.select_weapon_pair(pair)
            },
        );
        if action != PanelAction::Leave {
            p.pair_menu = Some(panel);
        }
        if matches!(action, PanelAction::Applied(_)) {
            p.cues.push("forge-confirm");
        }
        p.pulse = Input::default();
        p.lag = 0.;
        return true;
    }
    if toggle {
        p.run.set_pair_unlocked(can_prepare(p));
        p.pair_menu = Some(PanelState::open(&p.run));
        p.pulse = Input::default();
        p.lag = 0.;
        return true;
    }
    false
}

pub(super) fn paint(out: &mut [u8], p: &ArenaPlay) {
    if !safe(p) {
        return;
    }
    if let Some(panel) = &p.pair_menu {
        pair_panel::paint(out, &p.run, panel);
    } else if p.options.hints && can_prepare(p) {
        let key = crate::controls::key_label(p.controls.binding(Bind::PairConsole).primary);
        font::rect(out, 235, 45, 139, 9, 0x1b2734);
        font::label(out, &format!("{key}: СТЕНД ПАР"), 242, 46, 1, 0x9edcd5);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selection_is_seeded_and_canonical() {
        let kit = [WeaponUnit::Melee(MeleeId::Damper), WeaponUnit::Ranged(35)];
        let raw = encode(177, kit);
        assert_eq!(decode(&raw, 177), Some(kit));
        assert!(decode(&raw, 176).is_none());
        let first_nonexistent = gun_catalog::GUNS.len();
        assert!(decode(&raw.replace("g35", &format!("g{first_nonexistent}")), 177).is_none());
        if first_nonexistent > 255 {
            assert_eq!(
                decode(&raw.replace("g35", "g255"), 177),
                Some([kit[0], WeaponUnit::Ranged(255)])
            );
        }
        assert!(decode(&raw.replace("m1", "m01"), 177).is_none());
        assert!(decode("pairs-v1 177 m1 m1\n", 177).is_none());
    }
}
