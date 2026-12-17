// SPDX-License-Identifier: GPL-3.0-only
//! Keyboard settings controller and native copper renderer. Caller owns opening
//! and must short-circuit gameplay inputs while the menu owns keyboard focus.
use crate::{
    controls::{Action, ChangeError, Controls, key_label},
    font,
};
use bevy::prelude::{ButtonInput, KeyCode};
use std::path::Path;

const VISIBLE: usize = 10;
#[derive(Default)]
pub struct ControlsMenu {
    pub selected: usize,
    pub column: usize,
    pub capturing: bool,
    pub restoring: bool,
    pub notice: Option<String>,
}
impl ControlsMenu {
    /// Return true only when the menu should close. Editing is transactional:
    /// validation and disk persistence both happen before live controls change.
    pub fn update(
        &mut self,
        keys: &ButtonInput<KeyCode>,
        bindings: &mut Controls,
        dir: Option<&Path>,
    ) -> bool {
        use KeyCode::*;
        self.selected = self.selected.min(Action::ALL.len() - 1);
        self.column = self.column.min(1);
        if Controls::cancel(keys) {
            if self.capturing || self.restoring {
                self.capturing = false;
                self.restoring = false;
                self.notice = None;
                return false;
            }
            return true;
        }
        if self.restoring {
            if Controls::confirm(keys) {
                if self.commit(bindings, Controls::default(), dir) {
                    self.restoring = false;
                }
            }
            return false;
        }
        if self.capturing {
            let mut pressed = keys.get_just_pressed().copied();
            if let Some(key) = pressed.next() {
                if pressed.next().is_some() {
                    self.notice = Some("Нажмите только одну клавишу".to_owned());
                } else if key == F10 {
                    self.notice = Some("F10 оставлена для настроек и сброса".to_owned());
                } else if self.edit(bindings, dir, Some(key)) {
                    self.capturing = false;
                }
            }
            return false;
        }
        if keys.just_pressed(F10) {
            self.restoring = true;
            self.notice = None;
            return false;
        }
        let dy = keys.any_just_pressed([ArrowDown, KeyS]) as isize
            - keys.any_just_pressed([ArrowUp, KeyW]) as isize;
        let dx = keys.any_just_pressed([ArrowRight, KeyD]) as isize
            - keys.any_just_pressed([ArrowLeft, KeyA]) as isize;
        if dy != 0 || dx != 0 {
            self.selected = self
                .selected
                .saturating_add_signed(dy)
                .min(Action::ALL.len() - 1);
            self.column = self.column.saturating_add_signed(dx).min(1);
            self.notice = None;
            return false;
        }
        if keys.any_just_pressed([Delete, Backspace]) {
            self.edit(bindings, dir, None);
        } else if Controls::confirm(keys) {
            self.capturing = true;
            self.notice = None;
        }
        false
    }
    fn edit(&mut self, bindings: &mut Controls, dir: Option<&Path>, new: Option<KeyCode>) -> bool {
        let action = Action::ALL[self.selected];
        let old = bindings.binding(action);
        let (primary, secondary) = if self.column == 0 {
            (new, old.secondary)
        } else {
            (Some(old.primary), new)
        };
        let mut next = bindings.clone();
        if let Err(err) = next.set(action, primary, secondary) {
            self.notice = Some(match err {
                ChangeError::Conflict(other) => format!("Уже используется: {}", other.label()),
                other => other.to_string(),
            });
            return false;
        }
        let applied = self.commit(bindings, next, dir);
        if applied && primary.is_none() && secondary.is_some() {
            self.column = 0;
        }
        applied
    }
    fn commit(&mut self, bindings: &mut Controls, next: Controls, dir: Option<&Path>) -> bool {
        if let Some(dir) = dir {
            if next.save(dir).is_err() {
                self.notice = Some("Не удалось сохранить. Клавиши не изменены.".to_owned());
                return false;
            }
            self.notice = Some("Сохранено".to_owned());
        } else {
            self.notice = Some("Применено до выхода из игры".to_owned());
        }
        *bindings = next;
        true
    }
}

const INK: u32 = 0x141b24;
const SLATE: u32 = 0x213040;
const COPPER: u32 = 0xa5714e;
const GOLD: u32 = 0xffca82;
const PAPER: u32 = 0xf0dfbd;
const MUTE: u32 = 0xb6c2cb;
const ICE: u32 = 0x92ded1;
const RED: u32 = 0xffab93;

fn rect(out: &mut [u8], x: i32, y: i32, w: i32, h: i32, c: u32) {
    font::rect(out, x, y, w, h, c);
}
fn label(out: &mut [u8], x: i32, y: i32, text: &str, color: u32) {
    font::label(out, text, x, y, 1, color);
}
fn clip(text: &str, n: usize) -> String {
    if text.chars().count() <= n {
        text.to_owned()
    } else {
        let mut out = text.chars().take(n.saturating_sub(2)).collect::<String>();
        out.push_str("..");
        out
    }
}
fn first_row(index: usize) -> usize {
    index
        .saturating_sub(VISIBLE / 2)
        .min(Action::ALL.len().saturating_sub(VISIBLE))
}

pub fn paint(out: &mut [u8], menu: &ControlsMenu, bindings: &Controls) {
    if out.len() < 384 * 216 * 4 {
        return;
    }
    rect(out, 13, 8, 358, 199, INK);
    rect(out, 14, 8, 356, 196, COPPER);
    rect(out, 16, 10, 352, 192, SLATE);
    font::brushed_face(out, 16, 10, 352, 192, SLATE);
    font::seam(out, 14, 8, 356, 196, GOLD, 0x583a32);
    for x in [19, 364] {
        for y in [13, 199] {
            font::bolt(out, x, y);
        }
    }
    font::label(out, "УПРАВЛЕНИЕ", 25, 17, 2, GOLD);
    let selected = menu.selected.min(Action::ALL.len() - 1);
    label(
        out,
        303,
        20,
        &format!("{}/{}", selected + 1, Action::ALL.len()),
        MUTE,
    );
    label(out, 25, 38, "ДЕЙСТВИЕ", GOLD);
    label(out, 221, 38, "ОСНОВНАЯ", GOLD);
    label(out, 293, 38, "ЗАПАСНАЯ", GOLD);
    rect(out, 25, 48, 331, 1, COPPER);
    let start = first_row(selected);
    for (offset, &action) in Action::ALL.iter().skip(start).take(VISIBLE).enumerate() {
        let i = start + offset;
        let y = 51 + offset as i32 * 10;
        let is_current = i == selected;
        rect(
            out,
            25,
            y,
            330,
            9,
            if is_current {
                0x3d4a5a
            } else if offset % 2 == 0 {
                0x1c2937
            } else {
                SLATE
            },
        );
        if is_current {
            rect(out, 25, y, 2, 9, ICE);
        }
        label(
            out,
            31,
            y + 1,
            &clip(action.label(), 30),
            if is_current { ICE } else { PAPER },
        );
        let binding = bindings.binding(action);
        for (column, key) in [Some(binding.primary), binding.secondary]
            .into_iter()
            .enumerate()
        {
            let x = 217 + 72 * column as i32;
            let cell = is_current && menu.column == column;
            rect(out, x, y, 66, 9, if cell { COPPER } else { INK });
            rect(out, x + 1, y + 1, 64, 7, if cell { 0x394856 } else { INK });
            let value = if cell && menu.capturing {
                "..."
            } else {
                key.map(key_label).unwrap_or("-")
            };
            label(out, x + 5, y + 1, value, if cell { ICE } else { PAPER });
        }
    }
    rect(out, 25, 152, 331, 1, COPPER);
    if menu.restoring {
        label(out, 25, 158, "СБРОСИТЬ ВСЕ КЛАВИШИ?", GOLD);
        label(out, 25, 171, "ENTER: СБРОСИТЬ   ESC: ОТМЕНА", ICE);
    } else if menu.capturing {
        label(out, 25, 158, "НАЖМИТЕ НОВУЮ КЛАВИШУ", GOLD);
        label(out, 25, 171, "ESC: ОТМЕНИТЬ НАЗНАЧЕНИЕ", ICE);
    } else {
        label(
            out,
            25,
            158,
            "СТРЕЛКИ / WASD: ВЫБОР   ENTER: НАЗНАЧИТЬ",
            PAPER,
        );
        label(out, 25, 171, "DEL: УБРАТЬ   F10: СБРОС   ESC: НАЗАД", PAPER);
    }
    if let Some(notice) = &menu.notice {
        label(
            out,
            25,
            185,
            &clip(notice, 53),
            if menu.capturing || menu.restoring {
                RED
            } else {
                ICE
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use KeyCode::*;
    fn press(
        menu: &mut ControlsMenu,
        controls: &mut Controls,
        key: KeyCode,
        dir: Option<&Path>,
    ) -> bool {
        let mut keys = ButtonInput::default();
        keys.press(key);
        menu.update(&keys, controls, dir)
    }
    #[test]
    fn selection_capture_conflict_remove_reset_and_safe_exit() {
        let mut menu = ControlsMenu {
            selected: Action::Fire as usize,
            ..Default::default()
        };
        let mut config = Controls::default();
        assert!(!press(&mut menu, &mut config, ArrowRight, None));
        assert_eq!(menu.column, 1);
        press(&mut menu, &mut config, Enter, None);
        assert!(menu.capturing);
        press(&mut menu, &mut config, KeyW, None);
        assert!(menu.capturing && menu.notice.is_some());
        assert_eq!(config.binding(Action::Fire).secondary, Some(KeyX));
        press(&mut menu, &mut config, Escape, None);
        assert!(!menu.capturing);
        press(&mut menu, &mut config, Enter, None);
        press(&mut menu, &mut config, KeyT, None);
        assert!(!menu.capturing);
        assert_eq!(config.binding(Action::Fire).secondary, Some(KeyT));
        press(&mut menu, &mut config, Delete, None);
        assert!(config.binding(Action::Fire).secondary.is_none());
        press(&mut menu, &mut config, F10, None);
        assert!(menu.restoring);
        press(&mut menu, &mut config, Escape, None);
        assert!(config.binding(Action::Fire).secondary.is_none());
        press(&mut menu, &mut config, F10, None);
        press(&mut menu, &mut config, Enter, None);
        assert_eq!(config.binding(Action::Fire), Action::Fire.default_binding());
        assert!(press(&mut menu, &mut config, Escape, None));
    }
    #[test]
    fn disk_failure_preserves_live_controls_and_capture() {
        let dir = std::env::temp_dir().join(format!(
            "spark-control-menu-dir-as-file-{}",
            std::process::id()
        ));
        std::fs::write(&dir, "not a directory").unwrap();
        let mut menu = ControlsMenu {
            selected: Action::Fire as usize,
            ..Default::default()
        };
        let mut controls = Controls::default();
        press(&mut menu, &mut controls, Enter, Some(&dir));
        press(&mut menu, &mut controls, KeyZ, Some(&dir));
        assert!(menu.capturing);
        assert_eq!(
            controls.binding(Action::Fire),
            Action::Fire.default_binding()
        );
        assert!(menu.notice.unwrap().contains("не изменены"));
        std::fs::remove_file(dir).unwrap();
    }
    #[test]
    fn native_and_low_density_layout_keep_menu_inside_the_frame() {
        assert_eq!(first_row(0), 0);
        assert_eq!(
            first_row(Action::ALL.len() - 1) + VISIBLE,
            Action::ALL.len()
        );
        for (w, h, scale) in [(384, 216, 1), (1536, 864, 4)] {
            let mut out = vec![0; w * h * 4];
            paint(&mut out, &ControlsMenu::default(), &Controls::default());
            let pixel = |x: usize, y: usize| out[(y * scale * w + x * scale) * 4 + 3];
            assert_eq!(pixel(0, 0), 0);
            assert_eq!(pixel(355, 190), 255);
            assert_eq!(pixel(380, 190), 0);
            assert_eq!(pixel(355, 211), 0);
        }
    }
}
