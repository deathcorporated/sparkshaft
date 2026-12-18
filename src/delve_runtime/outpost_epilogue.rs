// SPDX-License-Identifier: GPL-3.0-only
//! The same mark survives on two sides of a ruined signal circuit.
use super::{ArenaPlay, Bind, Recipient, Roster, guardian_desk_runtime};
use crate::{font, hi_canvas};
use std::{io::ErrorKind, path::Path};

const FILE: &str = "outpost-epilogue-v1.txt";
const BOARD: &str = "sparkshaft-outpost-epilogue-v1\nboard\n";
const BENCH: &str = "sparkshaft-outpost-epilogue-v1\nbench\n";
const SPOT: (f32, f32) = (192., 151.);

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum Circuit {
    #[default]
    Board,
    Bench,
    Unreadable,
}
impl Circuit {
    pub(super) fn load(path: Option<&Path>) -> Self {
        let Some(path) = path else { return Self::Board };
        match std::fs::read_to_string(path.with_file_name(FILE)) {
            Ok(s) if s == BOARD => Self::Board,
            Ok(s) if s == BENCH => Self::Bench,
            Err(e) if e.kind() == ErrorKind::NotFound => Self::Board,
            _ => Self::Unreadable,
        }
    }
}
fn visible(p: &ArenaPlay) -> Option<Recipient> {
    if p.story_exp.outpost_done
        && let Roster::Warned(_, receiver) = p.roster
        && guardian_desk_runtime::free_town(p)
    {
        return Some(receiver);
    }
    None
}
fn close(p: &ArenaPlay) -> bool {
    (p.town.x - SPOT.0).hypot(p.town.y - SPOT.1) <= 12.
}

pub(super) fn talk(p: &mut ArenaPlay) -> bool {
    let Some(receiver) = visible(p).filter(|_| close(p)) else {
        return false;
    };
    let (next, payload) = match p.outpost_epilogue {
        Circuit::Board => (Circuit::Bench, BENCH),
        Circuit::Bench => (Circuit::Board, BOARD),
        Circuit::Unreadable => {
            p.town.message = Some("ПЛОМБА НЕ ЧИТАЕТСЯ. ПОЛОЖЕНИЕ НЕ ИЗМЕНЕНО.");
            return true;
        }
    };
    if p.file
        .as_ref()
        .is_some_and(|path| super::super::save_to(&path.with_file_name(FILE), payload).is_err())
    {
        p.town.message = Some("РЫЧАГ ЗАКЛИНИЛО. ПОПРОБУЙ ЕЩЁ.");
        return true;
    }
    p.outpost_epilogue = next;
    p.town.message = Some(match (receiver, next) {
        (Recipient::Sonya, Circuit::Board) => "СОНЯ: СЕГОДНЯ ПО ЭТОЙ ЛИНИИ ВЕРНУЛИСЬ ТРОЕ.",
        (Recipient::Sonya, Circuit::Bench) => "СОНЯ: ПОСЛЕДНЮЮ ЧЁРТОЧКУ Я ТАК И НЕ СТЁРЛА.",
        (Recipient::Foma, Circuit::Board) => "ФОМА: ДРУГИМ СКАЖИ ИДТИ ПО ВЕРХНЕЙ ВЕТКЕ.",
        (Recipient::Foma, Circuit::Bench) => "ФОМА: ЗДЕСЬ Я ЖДАЛ ТЕБЯ ДО САМОГО УТРА.",
        (_, Circuit::Unreadable) => unreachable!(),
    });
    true
}

fn mark(c: &mut hi_canvas::Canvas<'_>, receiver: Recipient, x: i32, y: i32, color: u32) {
    // Sonya makes a forked survey tick. Foma scores two perpendicular gates.
    c.line(x - 4, y + 4, x + 4, y - 4, color);
    if receiver == Recipient::Sonya {
        c.line(x, y, x + 6, y + 4, color);
    } else {
        c.line(x - 5, y - 3, x + 4, y + 4, color);
        c.rect(x - 5, y + 5, 10, 1, color);
    }
}

pub(super) fn paint(out: &mut [u8], p: &ArenaPlay) {
    let Some(receiver) = visible(p) else { return };
    if !hi_canvas::is_native(out) {
        return;
    }
    let mut c = hi_canvas::Canvas::new(out);
    let (x, y) = (SPOT.0 as i32 * 4, SPOT.1 as i32 * 4);
    c.ellipse(x, y + 21, 33, 5, 0x211b23);
    c.rect(x - 20, y - 13, 40, 31, 0x32232b);
    c.rect(x - 18, y - 13, 36, 26, 0xb78152);
    c.rect(x - 15, y - 10, 30, 21, 0x40333b);
    c.line(x - 12, y + 6, x + 10, y - 9, 0x6c4a40);
    mark(&mut c, receiver, x + 7, y - 5, 0xffd29b);
    let board = x - 107;
    let bench = x + 107;
    // Both objects remain in place; the switched light exposes their marks.
    c.rect(board - 19, y - 9, 38, 24, 0x49353b);
    c.rect(bench - 22, y + 1, 44, 8, 0x614234);
    c.rect(bench - 19, y + 9, 4, 9, 0x55352d);
    c.rect(bench + 15, y + 9, 4, 9, 0x55352d);
    if p.outpost_epilogue != Circuit::Unreadable {
        let side = if p.outpost_epilogue == Circuit::Board {
            -1
        } else {
            1
        };
        let lit = x + side * 107;
        c.line(x + side * 16, y + 14, lit, y + 17, 0xe1a267);
        c.ellipse(lit, y + 5, 34, 15, 0x765345);
        c.ellipse(lit, y + 4, 24, 10, 0xc58b61);
        if side < 0 {
            c.rect(board - 18, y - 8, 36, 22, 0x503d3d);
            c.line(board - 14, y + 8, board + 12, y - 3, 0xffd59c);
            c.line(board - 12, y - 3, board + 3, y + 6, 0x8c6354);
            for u in [board - 9, board - 3, board + 3] {
                c.rect(u, y - 5, 2, 4, 0xffead2);
            }
            mark(&mut c, receiver, board + 9, y + 4, 0xffd29b);
        } else {
            c.rect(bench - 20, y + 1, 40, 7, 0xa66b47);
            c.rect(bench - 10, y - 5, 20, 10, 0xffd29b);
            c.line(bench - 7, y - 1, bench, y - 1, 0x6b413e);
            c.line(bench - 7, y + 2, bench - 2, y + 2, 0x6b413e);
            mark(&mut c, receiver, bench + 5, y - 1, 0x6b413e);
        }
        c.line(x, y + 8, x + side * 9, y - 3, 0xffead2);
    }
    if close(p) {
        let key = crate::controls::key_label(p.controls.binding(Bind::TownTalk).primary);
        font::label(
            out,
            &format!("{key}: ПЕРЕКИНУТЬ СВЕТ"),
            145,
            178,
            1,
            0xffdfaa,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::delve_runtime::{load_play, set_relay, set_roster, set_story, update};
    use bevy::prelude::*;
    use sparkshaft::{
        story_act::{Act, Choice, Relay, Witness},
        story_expeditions::Episode,
    };
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    #[test]
    fn keyboard_town_plate_has_reversible_actual_light_without_touching_v_or_campaign() {
        let root = std::env::temp_dir().join(format!(
            "sparkshaft-epilogue-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir(&root).unwrap();
        let mut p = load_play(&[], Some(root.clone())).unwrap();
        assert!(set_story(&mut p, Act::Resolved(Choice::KeepIt)));
        assert!(set_relay(&mut p, Relay::Reported));
        assert!(set_roster(
            &mut p,
            Roster::Warned(Witness::Lamp, Recipient::Sonya)
        ));
        crate::save_to(&root.join(Episode::Echo.file()), Episode::Echo.encode()).unwrap();
        p = load_play(&[], Some(root.clone())).unwrap();
        p.home = true;
        assert!(!p.story_exp.outpost_done);
        assert!(visible(&p).is_none());
        assert!(!root.join(FILE).exists());
        // Only the genuine, profile-local V receipt makes the scene visible.
        crate::save_to(
            &root.join(Episode::Outpost.file()),
            Episode::Outpost.encode(),
        )
        .unwrap();
        p = load_play(&[], Some(root.clone())).unwrap();
        p.home = true;
        let key = p.controls.binding(Bind::TownTalk).primary;
        let up = p.controls.binding(Bind::MoveUp).primary;
        let mut app = App::new();
        app.add_plugins(bevy::time::TimePlugin);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::from_nanos(16_666_667),
        ));
        app.insert_resource(ButtonInput::<KeyCode>::default());
        app.insert_resource(p);
        app.add_message::<AppExit>();
        app.add_systems(Update, update);
        fn keys(app: &mut App, key: Option<KeyCode>) {
            let mut b = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            b.reset_all();
            if let Some(k) = key {
                b.press(k);
            }
            app.update();
        }
        let campaign = super::super::checkpoint(&app.world().resource::<ArenaPlay>().run);
        keys(&mut app, Some(key));
        assert!(!root.join(FILE).exists());
        for _ in 0..35 {
            if close(app.world().resource::<ArenaPlay>()) {
                break;
            }
            keys(&mut app, Some(up));
        }
        assert!(close(app.world().resource::<ArenaPlay>()));
        let frame = |p: &ArenaPlay| {
            let mut out = vec![0; hi_canvas::WIDTH * hi_canvas::HEIGHT * 4];
            crate::town_paint::paint(&mut out, &p.town);
            paint(&mut out, p);
            out
        };
        let old = frame(app.world().resource::<ArenaPlay>());
        keys(&mut app, Some(key));
        let p = app.world().resource::<ArenaPlay>();
        assert_eq!(p.outpost_epilogue, Circuit::Bench);
        assert!(p.town.message.unwrap().starts_with("СОНЯ:"));
        let bench = frame(p);
        for x in [661, 875] {
            let area = |f: &[u8]| {
                (595..615)
                    .flat_map(|y| {
                        let from = (y * hi_canvas::WIDTH + x - 22) * 4;
                        &f[from..from + 44 * 4]
                    })
                    .copied()
                    .collect::<Vec<_>>()
            };
            assert_ne!(
                area(&old),
                area(&bench),
                "lamp fixture {x} changed, not just the subtitle"
            );
        }
        assert_eq!(std::fs::read_to_string(root.join(FILE)).unwrap(), BENCH);
        let reloaded = load_play(&[], Some(root.clone())).unwrap();
        assert_eq!(reloaded.outpost_epilogue, Circuit::Bench);
        keys(&mut app, None);
        keys(&mut app, Some(key));
        let p = app.world().resource::<ArenaPlay>();
        assert_eq!(p.outpost_epilogue, Circuit::Board);
        assert_eq!(std::fs::read_to_string(root.join(FILE)).unwrap(), BOARD);
        assert_eq!(
            std::fs::read_to_string(root.join(Episode::Outpost.file())).unwrap(),
            Episode::Outpost.encode()
        );
        assert_eq!(super::super::checkpoint(&p.run), campaign);
        assert_eq!(p.town.descent.unlocked, reloaded.town.descent.unlocked);
        if let Some(dir) = std::env::var_os("SPARK_EPILOGUE_FRAME_DIR") {
            let dir = std::path::PathBuf::from(dir);
            std::fs::write(dir.join("outpost-board.rgba"), old).unwrap();
            std::fs::write(dir.join("outpost-bench.rgba"), bench).unwrap();
        }
        std::fs::write(root.join(FILE), "malformed").unwrap();
        let mut p = load_play(&[], Some(root.clone())).unwrap();
        p.home = true;
        (p.town.x, p.town.y) = SPOT;
        assert!(talk(&mut p));
        assert_eq!(p.outpost_epilogue, Circuit::Unreadable);
        assert_eq!(
            std::fs::read_to_string(root.join(FILE)).unwrap(),
            "malformed"
        );
        std::fs::remove_dir_all(root).unwrap();
    }
}

#[cfg(test)]
#[path = "outpost_independent_qa.rs"]
mod outpost_independent_qa;
