// SPDX-License-Identifier: GPL-3.0-only
//! The town's tool rack is an active-game selection, not a global preference.
//! Equipping it never consumes or replaces either item in the ranged hotbar.
use super::*;
use crate::{font, slot_grid::Direction};
use sparkshaft::delve::melee::MeleeId;

pub(super) const NAME: &str = "melee-kit-v1.txt";
const EMPTY: usize = MeleeId::ALL.len();
const PAPER: u32 = 0xf5dfb5;
const BRASS: u32 = 0xd8985e;
const FIELD: u32 = 0x263342;
const ICE: u32 = 0x9dead9;

#[derive(Default)]
pub(super) struct Depot {
    pub equipped: Option<MeleeId>,
    pub secondary: Option<MeleeId>,
    pub lane: usize,
    pub focus: Option<usize>,
    pub error: bool,
}

fn token(tool: Option<MeleeId>) -> String {
    tool.map_or_else(|| "-".to_string(), |v| (v as u16).to_string())
}
fn parse_slot(raw: &str) -> Option<Option<MeleeId>> {
    let tool = if raw == "-" {
        None
    } else {
        Some(MeleeId::from_index(raw.parse().ok()?)?)
    };
    (token(tool) == raw).then_some(tool)
}
fn encode(tools: [Option<MeleeId>; 2]) -> String {
    format!("m2:{}:{}\n", token(tools[0]), token(tools[1]))
}
fn decode(raw: &str) -> Option<[Option<MeleeId>; 2]> {
    let line = raw.strip_suffix('\n')?;
    if let Some(old) = line.strip_prefix("m1:") {
        return Some([parse_slot(old)?, None]);
    }
    let (first, second) = line.strip_prefix("m2:")?.split_once(':')?;
    let kit = [parse_slot(first)?, parse_slot(second)?];
    if kit[0].is_some() && kit[0] == kit[1] {
        return None;
    }
    (encode(kit) == raw).then_some(kit)
}

impl Depot {
    pub fn load(arena: Option<&std::path::Path>) -> Self {
        let Some(path) = arena.map(|s| s.with_file_name(NAME)) else {
            return Self::default();
        };
        match std::fs::read_to_string(path) {
            Ok(raw) => match decode(&raw) {
                Some([equipped, secondary]) => Self {
                    equipped,
                    secondary,
                    ..Default::default()
                },
                None => Self {
                    error: true,
                    ..Default::default()
                },
            },
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Self::default(),
            Err(err) => {
                warn!("Could not read tool rack: {err}");
                Self {
                    error: true,
                    ..Default::default()
                }
            }
        }
    }
    pub fn kits(&self) -> [Option<MeleeId>; 2] {
        [self.equipped, self.secondary]
    }
    pub fn close(&mut self) {
        self.focus = None;
    }
}

fn cell(n: usize) -> (i32, i32) {
    (43 + (n as i32 % 3) * 101, 54 + (n as i32 / 3) * 31)
}
fn hit(x: i32, y: i32) -> Option<usize> {
    (0..=EMPTY).find(|&n| {
        let (u, v) = cell(n);
        (u..u + 95).contains(&x) && (v..v + 26).contains(&y)
    })
}

pub(super) fn controls(
    p: &mut ArenaPlay,
    toggle: bool,
    cancel: bool,
    enter: bool,
    dir: Option<Direction>,
    switch_lane: bool,
    pointer: inventory_pointer::PointerFrame,
) -> bool {
    if let Some(mut focus) = p.melee_depot.focus {
        if toggle || cancel {
            p.melee_depot.close();
            return true;
        }
        if switch_lane {
            p.melee_depot.lane = 1 - p.melee_depot.lane.min(1);
            focus = p.melee_depot.kits()[p.melee_depot.lane].map_or(0, |tool| tool as usize);
        }
        let picked = if pointer.pressed {
            pointer.point.and_then(|(x, y)| hit(x, y))
        } else {
            None
        };
        if let Some(n) = picked {
            focus = n;
        }
        if let Some(direction) = dir {
            let (x, y) = (focus % 3, focus / 3);
            focus = match direction {
                Direction::Left => y * 3 + (x + 2) % 3,
                Direction::Right => y * 3 + (x + 1) % 3,
                Direction::Up => (y + 2) % 3 * 3 + x,
                Direction::Down => (y + 1) % 3 * 3 + x,
            };
        }
        p.melee_depot.focus = Some(focus);
        if enter {
            let tool = MeleeId::ALL.get(focus).copied();
            let before = p.melee_depot.kits();
            let mut after = before;
            let lane = p.melee_depot.lane.min(1);
            if tool.is_some() && after[1 - lane] == tool {
                after.swap(lane, 1 - lane);
            } else {
                after[lane] = tool;
            }
            if before != after || p.melee_depot.error {
                if let Some(file) = &p.file
                    && let Err(err) =
                        super::super::save_to(&file.with_file_name(NAME), &encode(after))
                {
                    warn!("Could not save tool rack: {err}");
                    p.melee_depot.error = true;
                    return true;
                }
                [p.melee_depot.equipped, p.melee_depot.secondary] = after;
                p.melee_depot.error = false;
                p.cues.push("forge-confirm");
            }
        }
        return true;
    }
    if toggle && p.story_page.is_none() && p.loadout_menu.is_none() && field_loadout::free_walk(p) {
        p.melee_depot.lane = 0;
        p.melee_depot.focus = Some(p.melee_depot.equipped.map_or(0, |v| v as usize));
        p.pulse = Input::default();
        p.home_pulse = TownKeys::default();
        p.lag = 0.;
        return true;
    }
    false
}

pub(super) fn paint(out: &mut [u8], p: &ArenaPlay) {
    let Some(focus) = p.melee_depot.focus else {
        if field_loadout::free_walk(p)
            && p.options.hints
            && p.loadout_menu.is_none()
            && p.story_page.is_none()
        {
            font::rect(out, 231, 38, 138, 11, 0x202d3a);
            font::label(
                out,
                &format!(
                    "{}: БЛИЖНИЙ БОЙ",
                    crate::controls::key_label(p.controls.binding(Bind::TownArmory).primary)
                ),
                239,
                40,
                1,
                PAPER,
            );
        }
        return;
    };
    for pixel in out.chunks_exact_mut(4) {
        for c in &mut pixel[..3] {
            *c /= 3;
        }
    }
    font::rect(out, 30, 19, 324, 184, 0xc18455);
    font::rect(out, 32, 21, 320, 180, 0x1d2936);
    font::brushed_face(out, 32, 21, 320, 180, 0x1d2936);
    font::seam(out, 30, 19, 324, 184, 0xe5b179, 0x533b3d);
    for (x, y) in [(36, 25), (348, 25), (36, 197), (348, 197)] {
        font::bolt(out, x, y);
    }
    font::label(out, "СТОЙКА ИНСТРУМЕНТОВ", 43, 29, 2, BRASS);
    font::label(out, "НЕ ЗАМЕНЯЕТ ДВА ОРУЖИЯ В РУКАХ", 44, 43, 1, PAPER);
    let lane_key = crate::controls::key_label(p.controls.binding(Bind::RackSlot).primary);
    font::label(
        out,
        &format!("{}: СЛОТ {}", lane_key, p.melee_depot.lane + 1),
        247,
        43,
        1,
        ICE,
    );
    let kits = p.melee_depot.kits();
    for n in 0..=EMPTY {
        let (x, y) = cell(n);
        let mark = MeleeId::ALL
            .get(n)
            .and_then(|tool| kits.iter().position(|v| *v == Some(*tool)));
        let picked = mark.is_some();
        let base = if n == focus { 0x634a42 } else { FIELD };
        font::rect(out, x, y, 95, 26, if n == focus { BRASS } else { 0x66535a });
        font::rect(out, x + 1, y + 1, 93, 24, base);
        if let Some(slot) = mark {
            let color = if slot == 0 { ICE } else { 0xddadc9 };
            font::rect(out, x + 2, y + 2, 2, 22, color);
            font::label(out, &(slot + 1).to_string(), x + 82, y + 3, 1, color);
        }
        if let Some(tool) = MeleeId::ALL.get(n).copied() {
            crate::melee_paint::draw(out, tool, ((x + 34) as f32, (y + 8) as f32), (1., 0.));
            let name: String = tool.spec().name.chars().take(14).collect();
            font::label(
                out,
                &name,
                x + 5,
                y + 17,
                1,
                if picked { ICE } else { PAPER },
            );
        } else {
            font::label(
                out,
                "УБРАТЬ ИНСТР.",
                x + 5,
                y + 10,
                1,
                if picked { ICE } else { PAPER },
            );
        }
    }
    let detail = if p.melee_depot.error {
        "НЕ УДАЛОСЬ ПРОЧИТАТЬ ИЛИ СОХРАНИТЬ СНАРЯЖЕНИЕ."
    } else {
        MeleeId::ALL
            .get(focus)
            .map_or("ОСТАВИТЬ ТОЛЬКО ДАЛЬНИЙ БОЙ.", |v| v.spec().hint)
    };
    font::label(
        out,
        detail,
        43,
        154,
        1,
        if p.melee_depot.error { 0xf08a79 } else { PAPER },
    );
    if let Some(tool) = MeleeId::ALL.get(focus).copied() {
        let info = format!(
            "ЗАМАХ {} КАДР. / ВЫНОСЛИВОСТЬ {}",
            tool.spec().windup,
            tool.spec().stamina as u8
        );
        font::label(out, &info, 43, 166, 1, ICE);
    }
    font::label(out, "ENTER: ВЗЯТЬ / ESC: НАЗАД", 43, 178, 1, PAPER);
    font::label(
        out,
        &format!(
            "{}: БЛИЖНИЙ БОЙ В ШАХТЕ",
            crate::controls::key_label(p.controls.binding(Bind::SwitchMelee).primary)
        ),
        43,
        189,
        1,
        BRASS,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loadout_codec_is_canonical_for_all_nine_slots() {
        for picked in MeleeId::ALL.into_iter().map(Some).chain([None]) {
            assert_eq!(decode(&encode([picked, None])), Some([picked, None]));
        }
        assert_eq!(decode("m1:1\n"), Some([Some(MeleeId::Damper), None]));
        assert_eq!(
            decode("m2:1:0\n"),
            Some([Some(MeleeId::Damper), Some(MeleeId::RushDrill)])
        );
        assert!(decode("m2:1:1\n").is_none());
        for junk in [
            "m1:08\n",
            "m1:8\n",
            "m1:+1\n",
            "m1:0",
            "m1:2\nextra\n",
            "m2:2\n",
        ] {
            assert!(decode(junk).is_none());
        }
    }
    #[test]
    fn one_cell_hit_at_each_center_and_none_in_gaps() {
        for i in 0..=EMPTY {
            let (x, y) = cell(i);
            assert_eq!(hit(x + 44, y + 11), Some(i));
            assert_eq!(hit(x + 98, y + 11), None);
        }
    }
}
