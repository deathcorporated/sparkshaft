// SPDX-License-Identifier: GPL-3.0-only
//! Independent accessibility options. This modal has no gameplay actions.
use super::arena_accessibility::{self, OverlayState};
use super::*;
use crate::font;
use sparkshaft::options::Options;

#[derive(Default)]
pub(super) struct Menu {
    selected: usize,
    save_error: bool,
}

pub(super) fn available(p: &ArenaPlay) -> bool {
    p.settings_open
}

pub(super) fn take_frame(
    p: &mut ArenaPlay,
    keys: &ButtonInput<KeyCode>,
    pointer: inventory_pointer::PointerFrame,
) -> bool {
    if p.accessibility_menu.is_some() && !available(p) {
        p.accessibility_menu = None;
        return false;
    }
    let Some(menu) = p.accessibility_menu.as_mut() else {
        return false;
    };
    if Controls::cancel(keys) {
        p.accessibility_menu = None;
        return true;
    }
    let v = i8::from(p.controls.just(keys, Bind::MenuDown))
        - i8::from(p.controls.just(keys, Bind::MenuUp));
    if v != 0 {
        menu.selected = 1 - menu.selected;
        menu.save_error = false;
        return true;
    }
    let mut activate = Controls::confirm(keys)
        || p.controls.just(keys, Bind::MenuLeft)
        || p.controls.just(keys, Bind::MenuRight);
    if pointer.pressed
        && let Some((x, y)) = pointer.point
        && (31..353).contains(&x)
    {
        if let Some(i) = [62, 109]
            .into_iter()
            .position(|top| (top..top + 41).contains(&y))
        {
            menu.selected = i;
            activate = true;
        }
    }
    if activate {
        let mut next = p.options;
        if menu.selected == 0 {
            next.high_contrast = !next.high_contrast;
        } else {
            next.battle_hints = !next.battle_hints;
        }
        if let Some(path) = &p.settings_file
            && let Err(err) = super::super::save_to(path, &next.encode())
        {
            menu.save_error = true;
            warn!("Could not save accessibility options: {err}");
            return true;
        }
        p.options = next;
        menu.save_error = false;
    }
    true
}

pub(super) fn enter_mouse(pointer: inventory_pointer::PointerFrame) -> bool {
    pointer.pressed
        && pointer
            .point
            .is_some_and(|(x, y)| (251..353).contains(&x) && (177..192).contains(&y))
}

pub(super) fn paint_arena(out: &mut [u8], p: &ArenaPlay) {
    if p.pair_menu.is_some()
        || p.story_battle.is_some()
        || p.home
        || p.settings_open
        || p.bag_open
        || p.difficulty_open.is_some()
        || p.story_page.is_some()
        || p.field_guide.is_some()
        || p.training_yard.is_some()
        || p.run.bench_ui
        || p.run.master_menu
        || p.run.atelier
        || p.loot_toast
            .as_ref()
            .is_some_and(|toast| toast.visible(&p.run))
    {
        return;
    }
    let pair_owns_hint_strip = p.run.mode == Mode::Fight && p.run.selected_weapon_pair().is_some();
    arena_accessibility::paint_overlay(
        out,
        &p.run,
        OverlayState {
            high_contrast: p.options.high_contrast,
            hints: p.options.battle_hints && !pair_owns_hint_strip,
        },
        &p.controls,
    );
    // The true game pair indicators (including the target's gold notch)
    // belong above the optional contrast overlay. Redraw only when needed.
    if pair_owns_hint_strip && p.options.high_contrast {
        crate::delve_paint::paint_pair_cues(out, &p.run);
    }
}

const GOLD: u32 = 0xf5cb93;
const ICE: u32 = 0xabeee0;
const PAPER: u32 = 0xffedcf;
const DIM: u32 = 0xc7cbd0;
fn r(out: &mut [u8], x: i32, y: i32, w: i32, h: i32, color: u32) {
    font::rect(out, x, y, w, h, color);
}
fn t(out: &mut [u8], x: i32, y: i32, s: &str, scale: i32, color: u32) {
    font::label(out, s, x, y, scale, color);
}

pub(super) fn paint(out: &mut [u8], menu: &Menu, options: &Options) {
    if out.len() < 384 * 216 * 4 {
        return;
    }
    r(out, 13, 8, 358, 200, 0xaa7855);
    r(out, 15, 10, 354, 196, 0x17222e);
    font::brushed_face(out, 15, 10, 354, 196, 0x17222e);
    font::seam(out, 13, 8, 358, 200, GOLD, 0x68473c);
    t(out, 28, 20, "ДОСТУПНОСТЬ", 2, GOLD);
    t(out, 29, 42, "ПОДСКАЗКИ НЕ МЕНЯЮТ ПРАВИЛА ИГРЫ", 1, DIM);
    for (i, (title, d1, d2, on)) in [
        (
            "КОНТРАСТ",
            "УГРОЗЫ И ДВЕРИ ОТЛИЧАЮТСЯ ФОРМОЙ.",
            "МЕТКИ НЕ МИГАЮТ И НЕ ПОКАЗЫВАЮТ УРОН.",
            options.high_contrast,
        ),
        (
            "КЛАВИШИ В БОЮ",
            "ПОД ИНДИКАТОРАМИ: ОГОНЬ, РЫВОК, СУМКА.",
            "УСТУПАЕТ МЕСТО ИНДИКАТОРУ ПАРЫ.",
            options.battle_hints,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 62 + i as i32 * 47;
        let active = menu.selected == i;
        r(
            out,
            31,
            y,
            322,
            41,
            if active { 0x405360 } else { 0x253746 },
        );
        font::seam(
            out,
            31,
            y,
            322,
            41,
            if active { ICE } else { 0x95634a },
            0x15212a,
        );
        if active {
            r(out, 32, y + 2, 2, 37, ICE)
        }
        t(out, 43, y + 4, title, 2, if active { PAPER } else { GOLD });
        t(out, 43, y + 21, d1, 1, PAPER);
        t(out, 43, y + 31, d2, 1, DIM);
        r(
            out,
            298,
            y + 5,
            43,
            12,
            if on { 0x304f4d } else { 0x18242f },
        );
        t(
            out,
            302,
            y + 7,
            if on { "ВКЛ" } else { "ВЫКЛ" },
            1,
            if on { ICE } else { DIM },
        );
    }
    r(out, 31, 158, 322, 1, 0x95634a);
    t(out, 31, 167, "ENTER: ПЕРЕКЛЮЧИТЬ   ESC: НАЗАД", 1, PAPER);
    t(
        out,
        31,
        183,
        if menu.save_error {
            "НЕ СОХРАНИЛОСЬ. ЗНАЧЕНИЯ НЕ ИЗМЕНЕНЫ."
        } else {
            "МЯГКИЕ ВСПЫШКИ НАСТРАИВАЮТСЯ ОТДЕЛЬНО."
        },
        1,
        if menu.save_error { 0xffad98 } else { DIM },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use KeyCode::*;
    fn frame(app: &mut App, key: KeyCode) {
        let mut keys = ButtonInput::default();
        keys.press(key);
        app.insert_resource(keys);
        app.update();
    }
    #[test]
    fn access_modal_actual_entry_saves_each_switch_hides_overlay_and_keeps_resize() {
        let root = std::env::temp_dir().join(format!("spark-a11y-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let old = "o4:17:54:0:1:0:0:1:0:3";
        std::fs::write(root.join("options-v1.txt"), old).unwrap();
        let mut keymap = Controls::default();
        keymap
            .set(Bind::PairConsole, Some(KeyCode::KeyN), None)
            .unwrap();
        keymap.set(Bind::Bag, Some(KeyCode::KeyP), None).unwrap();
        keymap.set(Bind::MenuUp, Some(KeyCode::KeyZ), None).unwrap();
        keymap.save(&root).unwrap();
        let original_keymap = std::fs::read(root.join(crate::controls::FILE_NAME)).unwrap();
        let mut play = load_play(&[], Some(root.clone())).unwrap();
        play.run.resume_seeded(1, 0, 1, 9);
        play.run.enemies[0].windup = 20;
        play.run.enemies[0].attack_dir = (1., 0.2);
        let controls = play.controls.encode();
        assert!(!play.options.high_contrast && !play.options.battle_hints);
        let mut app = App::new();
        app.insert_resource(play)
            .insert_resource(Time::<()>::default())
            .add_systems(Update, update);
        let window = app
            .world_mut()
            .spawn((Window::default(), PrimaryWindow))
            .id();
        frame(&mut app, KeyO);
        frame(&mut app, KeyZ); // Remapped MenuUp wraps to the accessible options button.
        frame(&mut app, Enter);
        frame(&mut app, Enter);
        {
            let p = app.world().resource::<ArenaPlay>();
            assert!(p.options.high_contrast && !p.options.battle_hints);
        }
        frame(&mut app, ArrowDown);
        frame(&mut app, Enter);
        {
            let p = app.world().resource::<ArenaPlay>();
            assert!(p.options.high_contrast && p.options.battle_hints && p.options.reduced);
            let mut scratch = vec![2; crate::hi_canvas::WIDTH * crate::hi_canvas::HEIGHT * 4];
            paint_arena(&mut scratch, p);
            assert!(scratch.iter().all(|&byte| byte == 2));
            paint(
                &mut scratch,
                p.accessibility_menu.as_ref().unwrap(),
                &p.options,
            );
            assert_ne!(scratch, vec![2; scratch.len()]);
        }
        if let Some(dir) = std::env::var_os("SPARK_A11Y_TEST_FRAMES") {
            let p = app.world().resource::<ArenaPlay>();
            let mut frame = vec![0; crate::hi_canvas::WIDTH * crate::hi_canvas::HEIGHT * 4];
            paint(
                &mut frame,
                p.accessibility_menu.as_ref().unwrap(),
                &p.options,
            );
            std::fs::write(
                std::path::PathBuf::from(dir).join("access-menu.rgba"),
                frame,
            )
            .unwrap();
        }
        frame(&mut app, Escape);
        assert!(app.world().resource::<ArenaPlay>().settings_open);
        assert!(
            app.world()
                .resource::<ArenaPlay>()
                .accessibility_menu
                .is_none()
        );
        for _ in 0..9 {
            frame(&mut app, ArrowDown);
        }
        frame(&mut app, ArrowLeft);
        {
            let w = app.world().get::<Window>(window).unwrap();
            assert_eq!(
                (
                    w.resolution.physical_width(),
                    w.resolution.physical_height()
                ),
                (768, 432)
            );
        }
        frame(&mut app, ArrowRight);
        {
            let w = app.world().get::<Window>(window).unwrap();
            assert_eq!(
                (
                    w.resolution.physical_width(),
                    w.resolution.physical_height()
                ),
                (1152, 648)
            );
        }
        // The lower button is reachable through the configured navigation.
        for _ in 0..3 {
            frame(&mut app, ArrowDown);
        }
        frame(&mut app, Enter);
        assert!(
            app.world()
                .resource::<ArenaPlay>()
                .accessibility_menu
                .is_some()
        );
        frame(&mut app, Escape);
        frame(&mut app, Escape);
        {
            let p = app.world().resource::<ArenaPlay>();
            let w = crate::hi_canvas::WIDTH;
            let h = crate::hi_canvas::HEIGHT;
            let mut base = vec![0; w * h * 4];
            crate::delve_paint::paint_adjusted(&mut base, &p.run, p.options.reduced);
            let mut overlay = base.clone();
            paint_arena(&mut overlay, p);
            let y = |logical: usize| logical * 4 * w * 4;
            assert_eq!(&base[..y(45)], &overlay[..y(45)]);
            assert_ne!(&base[y(45)..y(55)], &overlay[y(45)..y(55)]);
            assert_eq!(&base[y(204)..], &overlay[y(204)..]);
            if let Some(dir) = std::env::var_os("SPARK_A11Y_TEST_FRAMES") {
                std::fs::write(
                    std::path::PathBuf::from(dir).join("access-arena.rgba"),
                    overlay,
                )
                .unwrap();
            }
        }
        let p = app.world().resource::<ArenaPlay>();
        let persisted = load_play(&[], Some(root.clone())).unwrap();
        assert_eq!(persisted.options, p.options);
        assert_eq!(persisted.controls.encode(), controls);
        assert_eq!(persisted.options.music, 17);
        assert_eq!(persisted.options.effects, 54);
        // Block the atomic temporary creation: live preferences and old on-disk
        // preferences/bindings must survive a save error.
        let options_path = root.join("options-v1.txt");
        let before = std::fs::read(&options_path).unwrap();
        let before_opts = p.options;
        let blocked = options_path.with_extension(format!("tmp-{}", std::process::id()));
        std::fs::write(&blocked, b"leave this file alone").unwrap();
        frame(&mut app, KeyO);
        frame(&mut app, Enter); // Focus remains on the accessibility button.
        frame(&mut app, Enter);
        let p = app.world().resource::<ArenaPlay>();
        assert!(p.accessibility_menu.as_ref().unwrap().save_error);
        assert_eq!(p.options, before_opts);
        assert_eq!(before, std::fs::read(&options_path).unwrap());
        assert_eq!(p.controls.encode(), controls);
        assert_eq!(
            std::fs::read(root.join(crate::controls::FILE_NAME)).unwrap(),
            original_keymap
        );
        assert_eq!(std::fs::read(blocked).unwrap(), b"leave this file alone");
        std::fs::remove_dir_all(root).unwrap();
    }
}
