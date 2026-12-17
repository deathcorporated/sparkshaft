// SPDX-License-Identifier: GPL-3.0-only
use crate::{
    font,
    hi_canvas::{self, Canvas},
};
use sparkshaft::delve::{
    Run,
    guardian_trials::{
        DOOR_SIGN, DispatcherMenu, Finish, GuardianDesk, LOCKED_HINT, Status, TrialId,
    },
};

const AMBER: u32 = 0xffc789;
const PAPER: u32 = 0xf6e1c6;
const MUTED: u32 = 0xaca2b0;
const MINT: u32 = 0x8be2cb;
const IRON: u32 = 0x24212a;
const SHADOW: u32 = 0x15121a;

fn plate(out: &mut [u8], x: i32, y: i32, w: i32, h: i32) {
    let mut c = Canvas::new(out);
    c.rect(4 * x, 4 * y, 4 * w, 4 * h, 0x81563c);
    c.rect(4 * (x + 2), 4 * (y + 2), 4 * (w - 4), 4 * (h - 4), IRON);
    for a in [x + 5, x + w - 5] {
        for b in [y + 5, y + h - 5] {
            c.ellipse(4 * a, 4 * b, 5, 5, 0x9d765f);
        }
    }
}
fn label(out: &mut [u8], s: &str, x: i32, y: i32, col: u32) {
    font::label(out, s, x, y, 1, col);
}
pub(crate) fn desk_menu(out: &mut [u8], desk: GuardianDesk, menu: DispatcherMenu) {
    if !hi_canvas::is_native(out) {
        return;
    }
    plate(out, 35, 38, 314, 145);
    label(out, DOOR_SIGN, 49, 51, AMBER);
    for (i, id) in TrialId::ALL.into_iter().enumerate() {
        let y = 68 + i as i32 * 19;
        let selected = id == menu.selected();
        let mut c = Canvas::new(out);
        c.rect(
            49 * 4,
            y * 4,
            285 * 4,
            15 * 4,
            if selected { 0x4b3433 } else { SHADOW },
        );
        label(
            out,
            id.guardian().label(),
            56,
            y + 4,
            if selected { AMBER } else { PAPER },
        );
        if desk.alternate(id) {
            label(out, "МИРНО", 282, y + 4, MINT);
        } else if desk.claimed(id) {
            label(out, "ПРОЙДЕНО", 277, y + 4, MINT);
        }
    }
    label(
        out,
        if desk.unlocked() {
            "СТРЕЛКИ / ENTER ВХОД / ESC ГОРОД"
        } else {
            LOCKED_HINT
        },
        49,
        160,
        if desk.unlocked() { PAPER } else { MUTED },
    );
}
pub(crate) fn objective(out: &mut [u8], run: &Run) {
    if !hi_canvas::is_native(out) {
        return;
    }
    let Some(trial) = run.guardian_trial else {
        return;
    };
    match trial.status {
        Status::Fighting => {
            let desc = match trial.id {
                TrialId::Ground => "В ПЕРЕДЫШКУ: F У ЗАЗЕМЛИТЕЛЯ",
                TrialId::Echo => "F У ТРЁХ ПУЛЬТОВ ПО НОМЕРАМ",
                _ => "УКЛОНИСЬ И ОТВЕТЬ В ПЕРЕДЫШКУ",
            };
            plate(out, 78, 48, 228, 13);
            label(out, desc, 83, 51, PAPER);
            if matches!(trial.id, TrialId::Ground | TrialId::Echo) {
                let max = if trial.id == TrialId::Ground { 2 } else { 3 };
                label(out, &format!("{}/{}", trial.progress(), max), 282, 51, MINT);
            }
            for m in run.guardian_consoles() {
                let x = m.at.0 as i32;
                let y = m.at.1 as i32;
                let mut c = Canvas::new(out);
                c.ellipse(x * 4, y * 4, 26, 17, SHADOW);
                c.ellipse(
                    x * 4,
                    y * 4,
                    22,
                    13,
                    if m.lit { 0x386958 } else { 0x5e4c43 },
                );
                label(
                    out,
                    &format!("{}", m.order),
                    x - 2,
                    y - 4,
                    if m.lit { MINT } else { AMBER },
                );
                if (run.px - m.at.0).hypot(run.py - m.at.1) < 15. {
                    label(out, "F", x - 2, y - 14, PAPER);
                }
            }
        }
        Status::Result(finish) => {
            plate(out, 73, 78, 238, 59);
            let title = match finish {
                Finish::Grounded => "ЗВЕНО ЗАЗЕМЛЕНО",
                Finish::Restored => "ЖУРНАЛ ВОССТАНОВЛЕН",
                _ => "ИСПЫТАНИЕ ПРОЙДЕНО",
            };
            label(out, title, 89, 92, MINT);
            label(out, "ENTER: ВЕРНУТЬСЯ В ГОРОД", 89, 111, PAPER);
        }
        Status::ExitTown(_) => (),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn desk_panel_and_live_echo_instructions_render_distinct_opaque_shapes() {
        let mut desk = vec![0; hi_canvas::WIDTH * hi_canvas::HEIGHT * 4];
        let mut run_view = desk.clone();
        desk_menu(
            &mut desk,
            GuardianDesk::default(),
            DispatcherMenu::default(),
        );
        objective(&mut run_view, &Run::from_guardian_trial(TrialId::Echo));
        assert!(desk.chunks_exact(4).filter(|p| p[3] > 0).count() > 10000);
        assert!(run_view.chunks_exact(4).filter(|p| p[3] > 0).count() > 10000);
        assert_ne!(desk, run_view);
    }
}
