// SPDX-License-Identifier: GPL-3.0-only
//! The town's tool rack is an active-game selection, not a global preference.
//! Equipping it never consumes or replaces either item in the ranged hotbar.
use super::*;
use crate::{font, slot_grid::Direction};
use sparkshaft::delve::melee::MeleeId;

pub(super) const NAME: &str = "melee-kit-v1.txt";
const EMPTY: usize = MeleeId::ALL.len();
const TOOLS_PER_PAGE: usize = 8;
const PAGES: usize = EMPTY.div_ceil(TOOLS_PER_PAGE);
const PAPER: u32 = 0xf5dfb5;
const BRASS: u32 = 0xd8985e;
const FIELD: u32 = 0x263342;
const ICE: u32 = 0x9dead9;

#[derive(Default)]
pub(super) struct Depot {
    pub equipped: Option<MeleeId>,
    pub secondary: Option<MeleeId>,
    pub lane: usize,
    pub page: usize,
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
        let first = parse_slot(old)?;
        return first
            .is_none_or(|id| (id as usize) < TOOLS_PER_PAGE)
            .then_some([first, None]);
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
fn page_item(page: usize, local: usize) -> Option<usize> {
    if page >= PAGES {
        return None;
    }
    if local == TOOLS_PER_PAGE {
        return Some(EMPTY);
    }
    let n = page * TOOLS_PER_PAGE + local;
    (local < TOOLS_PER_PAGE && n < EMPTY).then_some(n)
}
fn local_id(focus: usize) -> usize {
    if focus == EMPTY {
        TOOLS_PER_PAGE
    } else {
        focus % TOOLS_PER_PAGE
    }
}
fn hit(page: usize, x: i32, y: i32) -> Option<usize> {
    (0..=TOOLS_PER_PAGE).find_map(|local| {
        let (u, v) = cell(local);
        ((u..u + 95).contains(&x) && (v..v + 26).contains(&y))
            .then(|| page_item(page, local))
            .flatten()
    })
}
fn change_page(page: &mut usize, focus: usize, step: i8) -> usize {
    let candidate = page
        .saturating_add_signed(isize::from(step))
        .min(PAGES.saturating_sub(1));
    if *page == candidate {
        return focus;
    }
    *page = candidate;
    page_item(*page, local_id(focus)).unwrap_or(*page * TOOLS_PER_PAGE)
}

fn move_focus(page: &mut usize, focus: usize, direction: Direction) -> usize {
    let local = local_id(focus);
    let (x, y) = (local % 3, local / 3);
    if direction == Direction::Right && x == 2 && *page + 1 < PAGES {
        *page += 1;
        return page_item(*page, y * 3).unwrap_or(*page * TOOLS_PER_PAGE);
    }
    if direction == Direction::Left && x == 0 && *page > 0 {
        *page -= 1;
        return page_item(*page, y * 3 + 2).unwrap_or(*page * TOOLS_PER_PAGE);
    }
    let next = match direction {
        Direction::Left => y * 3 + (x + 2) % 3,
        Direction::Right => y * 3 + (x + 1) % 3,
        Direction::Up => (y + 2) % 3 * 3 + x,
        Direction::Down => (y + 1) % 3 * 3 + x,
    };
    page_item(*page, next).unwrap_or(focus)
}

// Keep the old internal entry point for the original pair smoke.
pub(super) fn controls(
    p: &mut ArenaPlay,
    toggle: bool,
    cancel: bool,
    enter: bool,
    dir: Option<Direction>,
    switch_lane: bool,
    pointer: inventory_pointer::PointerFrame,
) -> bool {
    controls_paged(p, toggle, cancel, enter, dir, switch_lane, 0, pointer)
}

pub(super) fn controls_paged(
    p: &mut ArenaPlay,
    toggle: bool,
    cancel: bool,
    enter: bool,
    dir: Option<Direction>,
    switch_lane: bool,
    page_step: i8,
    pointer: inventory_pointer::PointerFrame,
) -> bool {
    if let Some(mut focus) = p.melee_depot.focus {
        if toggle || cancel {
            p.melee_depot.close();
            return true;
        }
        if switch_lane {
            p.melee_depot.lane = 1 - p.melee_depot.lane.min(1);
            if let Some(tool) = p.melee_depot.kits()[p.melee_depot.lane] {
                focus = tool as usize;
                p.melee_depot.page = focus / TOOLS_PER_PAGE;
            } else {
                focus = p.melee_depot.page * TOOLS_PER_PAGE;
            }
        }
        let page_click = if pointer.pressed {
            pointer
                .point
                .filter(|(_, y)| (163..177).contains(y))
                .map_or(0, |(x, _)| {
                    if (265..284).contains(&x) {
                        -1
                    } else if (323..342).contains(&x) {
                        1
                    } else {
                        0
                    }
                })
        } else {
            0
        };
        let page_step = page_step.signum().saturating_add(page_click).signum();
        if page_step != 0 {
            focus = change_page(&mut p.melee_depot.page, focus, page_step);
        } else if pointer.pressed
            && let Some(n) = pointer
                .point
                .and_then(|(x, y)| hit(p.melee_depot.page, x, y))
        {
            focus = n;
        } else if let Some(direction) = dir {
            focus = move_focus(&mut p.melee_depot.page, focus, direction);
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
        let choice = p.melee_depot.equipped.map_or(0, |v| v as usize);
        p.melee_depot.page = choice / TOOLS_PER_PAGE;
        p.melee_depot.focus = Some(choice);
        p.pulse = Input::default();
        p.home_pulse = TownKeys::default();
        p.lag = 0.;
        return true;
    }
    false
}

fn tile_name(tool: MeleeId) -> String {
    use MeleeId::*;
    let text = match tool {
        EaveSpear => "ОГЛОБЛЯ",
        MirrorStamp => "ЗЕРК. ШТАМП",
        EchoAnvil => "НАКОВАЛЬНЯ",
        CounterLever => "ИЗН. РЫЧАГ",
        FerrulePin => "ШТИФТ-КЛЕЙМО",
        BracketJaw => "КЛЕЩИ",
        CableWinch => "ЛЕБЁДКА",
        SootSpreader => "РАСПЫЛИТЕЛЬ",
        BaffleRake => "ГРЕБЁНКА",
        OrbitCutter => "ДВА КОЛЬЦА",
        RivetDismantler => "КЛЮЧ ЗАКЛЁПОК",
        TallyBlade => "СЧЁТЧИК",
        Tailcomb => "ХВОСТ. ГРЕБЕНЬ",
        AxialComb => "ОСЬ-КОМБАЙН",
        SafetyFork => "ВИЛКА",
        TorqueSling => "ПРУЖИН. КОСА",
        HallmarkCompass => "УГЛ. ЦИРКУЛЬ",
        DodgeCleaver => "ТЕСАК",
        VentWick => "ПАРОВ. ФИТИЛЬ",
        MarkFerry => "ПЕРЕНОС МЕТКИ",
        GroundPlate => "ЗАЗЕМЛ. ПЛИТА",
        SnapTether => "СТОПОР",
        ShotTurner => "ПОВОР. ГРАНЬ",
        CorridorGauge => "РАСПОР. МЕРКА",
        CrownShear => "СТРАЖ. НОЖНИЦЫ",
        PortFitter => "ПЕРЕСТ. ГНЕЗДО",
        ChainPress => "ЦЕПНОЙ ПРЕСС",
        TripwireFork => "РАСТЯЖКА",
        RivetDrum => "БАРАБАН",
        FluxVaner => "ФЛЮГЕР",
        ReturnReel => "КАТУШКА",
        FootCounter => "ШАГ. СЧЁТЧИК",
        GuardianMeter => "СЧЁТЧИК БОЯ",
        ShotLens => "ЛИНЗА МЕТКИ",
        VoltmeterSeal => "ВОЛЬТМЕТР",
        ManaDynamo => "ДИНАМО ЧАР",
        GearLedger => "КНИГА ЗАЛПОВ",
        AfterglowClamp => "ЗАЖИМ ОТДАЧИ",
        FalseNeedle => "ИГЛА-ОБМАНКА",
        AftershockProbe => "ЩУП ЭХА",
        DashDynamo => "ЯКОРЬ РЫВКА",
        PairTribunal => "ГЕРБ СВЯЗКИ",
        KillAbacus => "СЧЁТЫ",
        WardRoot => "КУПОЛ",
        SwapCam => "КУЛАЧОК",
        SpringJaw => "ПРУЖИНА",
        FuseTong => "ЩИПЦЫ",
        VentLoom => "ПАРОКЛАПАН",
        CoverLatch => "ЗАЩЁЛКА",
        TwinForging => "ДВЕ НАКОВАЛЬНИ",
        CrownCounter => "УПОР ФАЗЫ",
        BackstopPiston => "ПОРШЕНЬ",
        CrossBrace => "СКОБА",
        FinishGauge => "КАЛИБР",
        ColdChisel => "ЗУБИЛО",
        PropSkates => "САЛАЗКИ",
        ReversalSpanner => "РЕВЕРС",
        CorpseCradle => "ПОДСТАВКА",
        KnockoutSeal => "ПЕЧАТЬ",
        ClockLoom => "СТАНОК",
        EmberWick => "ФИТИЛЬ ТЛЕНИЯ",
        RelicGasket => "ПРОКЛАДКА",
        VentRail => "ПАР. ПОЛОЗЬЯ",
        LongBell => "КОЛОКОЛ",
        WardScribe => "ЛИНОВКА",
        PressureRule => "РАСПОРКА",
        ScrapFuse => "ЧАСЫ ФИТИЛЯ",

        _ => tool.spec().name,
    };
    if text.chars().count() <= 14 {
        text.to_owned()
    } else {
        text.chars().take(12).chain(['.', '.']).collect()
    }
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
    for local in 0..=TOOLS_PER_PAGE {
        let (x, y) = cell(local);
        let Some(n) = page_item(p.melee_depot.page, local) else {
            continue;
        };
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
            crate::inventory_icons::melee(
                out,
                tool,
                crate::inventory_icons::Frame {
                    x: x + 34,
                    y: y + 1,
                    w: 24,
                    h: 16,
                },
            );
            let name = tile_name(tool);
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
    if let Some(tool) = MeleeId::ALL.get(focus) {
        font::label(out, tool.spec().name, 43, 145, 1, ICE);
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
    font::rect(out, 265, 163, 77, 14, 0x263e49);
    font::label(
        out,
        "←",
        271,
        167,
        1,
        if p.melee_depot.page > 0 {
            ICE
        } else {
            0xaeb8c3
        },
    );
    font::label(
        out,
        &format!("{}/{}", p.melee_depot.page + 1, PAGES),
        286,
        167,
        1,
        PAPER,
    );
    font::label(
        out,
        "→",
        329,
        167,
        1,
        if p.melee_depot.page + 1 < PAGES {
            ICE
        } else {
            0xaeb8c3
        },
    );
    font::label(out, "ENTER: ВЗЯТЬ / ESC: НАЗАД", 43, 178, 1, PAPER);
    font::label(out, "PGUP/PGDN: ЛИСТ", 244, 178, 1, PAPER);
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
    fn final_rack_page_equips_other_slot_and_bell_strikes_back() {
        use KeyCode::*;
        fn frame(app: &mut App, pressed: impl IntoIterator<Item = KeyCode>) {
            let mut keys = ButtonInput::default();
            for key in pressed {
                keys.press(key);
            }
            app.insert_resource(keys);
            app.update();
        }
        let mut p = load_play(&[], None).unwrap();
        home(&mut p, None);
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_secs_f32(1. / 60.));
        let mut app = App::new();
        app.insert_resource(p)
            .insert_resource(time)
            .add_systems(Update, update);
        frame(&mut app, [KeyL]);
        frame(&mut app, [Enter]);
        frame(&mut app, [Tab]);
        for _ in 0..9 {
            frame(&mut app, [PageDown]);
        }
        frame(&mut app, [ArrowRight]);
        frame(&mut app, [ArrowDown]);
        let p = app.world().resource::<ArenaPlay>();
        assert_eq!((p.melee_depot.page, p.melee_depot.focus), (9, Some(76)));
        assert_eq!(MeleeId::ALL.len(), 80);
        if let Some(dir) = std::env::var_os("SPARK_MELEE_J_TEST_FRAMES") {
            let mut pixels = vec![0; 1536 * 864 * 4];
            paint(&mut pixels, p);
            std::fs::write(std::path::PathBuf::from(dir).join("rack-j.rgba"), pixels).unwrap();
        }
        frame(&mut app, [Enter]);
        frame(&mut app, [Escape]);
        assert_eq!(
            app.world().resource::<ArenaPlay>().melee_depot.kits(),
            [Some(MeleeId::RushDrill), Some(MeleeId::LongBell)]
        );
        {
            let mut p = app.world_mut().resource_mut::<ArenaPlay>();
            p.run.resume_seeded(0, 0, 1, 7);
            enter_run(&mut p, TownAction::New, false);
            let r = &mut p.run;
            r.enemies.truncate(1);
            r.layout.cover.clear();
            r.px = 180.;
            r.py = 125.;
            let e = &mut r.enemies[0];
            e.kind = 0;
            e.x = 160.;
            e.y = 125.;
            e.hp = 40;
            e.max_hp = 40;
            e.recovery = 200;
        }
        frame(&mut app, [KeyY]);
        frame(&mut app, [Tab]);
        assert_eq!(
            app.world().resource::<ArenaPlay>().run.selected_melee(),
            Some(MeleeId::LongBell)
        );
        frame(&mut app, [ArrowRight, KeyJ]);
        {
            let p = app.world().resource::<ArenaPlay>();
            assert_eq!(p.run.melee.pose().unwrap().aim, (-1., -0.));
            if let Some(dir) = std::env::var_os("SPARK_MELEE_J_TEST_FRAMES") {
                let mut pixels = vec![0; 1536 * 864 * 4];
                crate::delve_paint::paint(&mut pixels, &p.run);
                std::fs::write(std::path::PathBuf::from(dir).join("bell-j.rgba"), pixels).unwrap();
            }
        }
        for _ in 0..9 {
            frame(&mut app, []);
        }
        assert_eq!(app.world().resource::<ArenaPlay>().run.enemies[0].hp, 37);
    }

    #[test]
    fn ninth_rack_page_piston_compresses_enemy_into_real_cover() {
        use KeyCode::*;
        use sparkshaft::delve_layout::Rect;
        fn frame(app: &mut App, pressed: impl IntoIterator<Item = KeyCode>) {
            let mut keys = ButtonInput::default();
            for key in pressed {
                keys.press(key);
            }
            app.insert_resource(keys);
            app.update();
        }
        let mut p = load_play(&[], None).unwrap();
        home(&mut p, None);
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_secs_f32(1. / 60.));
        let mut app = App::new();
        app.insert_resource(p)
            .insert_resource(time)
            .add_systems(Update, update);
        frame(&mut app, [KeyL]);
        for _ in 0..8 {
            frame(&mut app, [PageDown]);
        }
        let p = app.world().resource::<ArenaPlay>();
        assert_eq!((p.melee_depot.page, p.melee_depot.focus), (8, Some(64)));
        if let Some(dir) = std::env::var_os("SPARK_MELEE_I_TEST_FRAMES") {
            let mut pixels = vec![0; 1536 * 864 * 4];
            paint(&mut pixels, p);
            std::fs::write(std::path::PathBuf::from(dir).join("rack-i.rgba"), pixels).unwrap();
        }
        frame(&mut app, [Enter]);
        frame(&mut app, [Escape]);
        {
            let mut p = app.world_mut().resource_mut::<ArenaPlay>();
            p.run.resume_seeded(0, 0, 1, 7);
            enter_run(&mut p, TownAction::New, false);
            let r = &mut p.run;
            r.enemies.truncate(1);
            r.layout.cover = vec![Rect {
                x: 216,
                y: 108,
                w: 10,
                h: 36,
            }];
            r.px = 180.;
            r.py = 125.;
            let e = &mut r.enemies[0];
            e.kind = 0;
            e.x = 207.;
            e.y = 125.;
            e.hp = 40;
            e.max_hp = 40;
            e.recovery = 180;
        }
        frame(&mut app, [KeyY]);
        frame(&mut app, [ArrowRight, KeyJ]);
        for _ in 0..11 {
            frame(&mut app, []);
        }
        let p = app.world().resource::<ArenaPlay>();
        assert_eq!(p.run.enemies[0].hp, 36);
        assert!(p.run.enemies[0].x < 213.);
        if let Some(dir) = std::env::var_os("SPARK_MELEE_I_TEST_FRAMES") {
            let mut pixels = vec![0; 1536 * 864 * 4];
            crate::delve_paint::paint(&mut pixels, &p.run);
            std::fs::write(std::path::PathBuf::from(dir).join("piston-i.rgba"), pixels).unwrap();
        }
    }

    #[test]
    fn eighth_page_ward_waits_for_a_live_guarded_attack() {
        use KeyCode::*;
        fn frame(app: &mut App, pressed: impl IntoIterator<Item = KeyCode>) {
            let mut keys = ButtonInput::default();
            for key in pressed {
                keys.press(key);
            }
            app.insert_resource(keys);
            app.update();
        }
        let mut p = load_play(&[], None).unwrap();
        home(&mut p, None);
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_secs_f32(1. / 60.));
        let mut app = App::new();
        app.insert_resource(p)
            .insert_resource(time)
            .add_systems(Update, update);
        frame(&mut app, [KeyL]);
        for _ in 0..7 {
            frame(&mut app, [PageDown]);
        }
        let p = app.world().resource::<ArenaPlay>();
        assert_eq!((p.melee_depot.page, p.melee_depot.focus), (7, Some(56)));
        if let Some(dir) = std::env::var_os("SPARK_MELEE_H_TEST_FRAMES") {
            let mut pixels = vec![0; 1536 * 864 * 4];
            paint(&mut pixels, p);
            std::fs::write(std::path::PathBuf::from(dir).join("rack-h.rgba"), pixels).unwrap();
        }
        frame(&mut app, [Enter]);
        frame(&mut app, [Escape]);
        let previous_health = {
            let mut p = app.world_mut().resource_mut::<ArenaPlay>();
            p.run.resume_seeded(0, 0, 1, 7);
            enter_run(&mut p, TownAction::New, false);
            let r = &mut p.run;
            r.enemies.truncate(1);
            r.layout.cover.clear();
            r.px = 180.;
            r.py = 125.;
            let e = &mut r.enemies[0];
            e.kind = 0;
            e.x = 195.;
            e.y = 125.;
            e.hp = 40;
            e.max_hp = 40;
            e.recovery = 200;
            r.hero_guard_ready = true;
            r.hp
        };
        frame(&mut app, [KeyY]);
        frame(&mut app, [ArrowRight, KeyJ]);
        for _ in 0..10 {
            frame(&mut app, []);
        }
        {
            let p = app.world().resource::<ArenaPlay>();
            assert_eq!(p.run.melee_wave_f_field().unwrap().id, MeleeId::WardRoot);
            assert_eq!(p.run.enemies[0].hp, 40);
            if let Some(dir) = std::env::var_os("SPARK_MELEE_H_TEST_FRAMES") {
                let mut pixels = vec![0; 1536 * 864 * 4];
                crate::delve_paint::paint(&mut pixels, &p.run);
                std::fs::write(std::path::PathBuf::from(dir).join("ward-h.rgba"), pixels).unwrap();
            }
        }
        {
            let mut p = app.world_mut().resource_mut::<ArenaPlay>();
            let e = &mut p.run.enemies[0];
            e.windup = 1;
            e.attack_dir = (-1., 0.);
        }
        frame(&mut app, []);
        frame(&mut app, []);
        let p = app.world().resource::<ArenaPlay>();
        assert!(!p.run.hero_guard_ready);
        assert_eq!(p.run.hp, previous_health);
        assert_eq!(p.run.enemies[0].hp, 38);
        assert!(p.run.melee_wave_f_field().is_none());
    }

    #[test]
    fn seventh_page_ledger_reacts_to_actual_ranged_fire() {
        use KeyCode::*;
        fn frame(app: &mut App, pressed: impl IntoIterator<Item = KeyCode>) {
            let mut keys = ButtonInput::default();
            for key in pressed {
                keys.press(key);
            }
            app.insert_resource(keys);
            app.update();
        }
        let mut p = load_play(&[], None).unwrap();
        home(&mut p, None);
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_secs_f32(1. / 60.));
        let mut app = App::new();
        app.insert_resource(p)
            .insert_resource(time)
            .add_systems(Update, update);
        frame(&mut app, [KeyL]);
        for _ in 0..6 {
            frame(&mut app, [PageDown]);
        }
        frame(&mut app, [ArrowRight]);
        let p = app.world().resource::<ArenaPlay>();
        assert_eq!((p.melee_depot.page, p.melee_depot.focus), (6, Some(49)));
        if let Some(dir) = std::env::var_os("SPARK_MELEE_G_TEST_FRAMES") {
            let mut pixels = vec![0; 1536 * 864 * 4];
            paint(&mut pixels, p);
            std::fs::write(std::path::PathBuf::from(dir).join("rack-g.rgba"), pixels).unwrap();
        }
        frame(&mut app, [Enter]);
        frame(&mut app, [Escape]);
        {
            let mut p = app.world_mut().resource_mut::<ArenaPlay>();
            p.run.resume_seeded(0, 0, 1, 7);
            enter_run(&mut p, TownAction::New, false);
            let r = &mut p.run;
            r.enemies.truncate(1);
            r.layout.cover.clear();
            r.px = 180.;
            r.py = 125.;
            let e = &mut r.enemies[0];
            e.x = 199.;
            e.y = 125.;
            e.hp = 40;
            e.max_hp = 40;
            e.recovery = 160;
        }
        frame(&mut app, [KeyY]);
        frame(&mut app, [ArrowRight, KeyJ]);
        for _ in 0..11 {
            frame(&mut app, []);
        }
        let p = app.world().resource::<ArenaPlay>();
        assert_eq!(p.run.melee_wave_f_field().unwrap().id, MeleeId::GearLedger);
        assert_eq!(p.run.enemies[0].hp, 40);
        if let Some(dir) = std::env::var_os("SPARK_MELEE_G_TEST_FRAMES") {
            let mut pixels = vec![0; 1536 * 864 * 4];
            crate::delve_paint::paint(&mut pixels, &p.run);
            std::fs::write(std::path::PathBuf::from(dir).join("ledger-g.rgba"), pixels).unwrap();
        }
        frame(&mut app, [KeyY]);
        frame(&mut app, [ArrowDown, KeyJ]);
        frame(&mut app, []);
        let p = app.world().resource::<ArenaPlay>();
        assert_eq!(p.run.enemies[0].hp, 38);
        assert!(p.run.melee_wave_f_field().is_none());
    }

    #[test]
    fn sixth_rack_page_places_live_wire_that_trips_an_enemy() {
        use KeyCode::*;
        fn frame(app: &mut App, pressed: impl IntoIterator<Item = KeyCode>) {
            let mut keys = ButtonInput::default();
            for key in pressed {
                keys.press(key);
            }
            app.insert_resource(keys);
            app.update();
        }
        let mut p = load_play(&[], None).unwrap();
        home(&mut p, None);
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_secs_f32(1. / 60.));
        let mut app = App::new();
        app.insert_resource(p)
            .insert_resource(time)
            .add_systems(Update, update);
        frame(&mut app, [KeyL]);
        for _ in 0..5 {
            frame(&mut app, [PageDown]);
        }
        let p = app.world().resource::<ArenaPlay>();
        assert_eq!((p.melee_depot.page, p.melee_depot.focus), (5, Some(40)));
        if let Some(dir) = std::env::var_os("SPARK_MELEE_F_TEST_FRAMES") {
            let mut f = vec![0; 1536 * 864 * 4];
            paint(&mut f, p);
            std::fs::write(std::path::PathBuf::from(dir).join("rack-f.rgba"), f).unwrap();
        }
        frame(&mut app, [Enter]);
        frame(&mut app, [Escape]);
        {
            let mut p = app.world_mut().resource_mut::<ArenaPlay>();
            p.run.resume_seeded(0, 0, 1, 7);
            enter_run(&mut p, TownAction::New, false);
            let r = &mut p.run;
            r.enemies.truncate(1);
            r.layout.cover.clear();
            r.px = 180.;
            r.py = 125.;
            let e = &mut r.enemies[0];
            e.x = 190.;
            e.y = 125.;
            e.hp = 40;
            e.max_hp = 40;
            e.recovery = 160;
        }
        frame(&mut app, [KeyY]);
        frame(&mut app, [ArrowRight, KeyJ]);
        for _ in 0..10 {
            frame(&mut app, []);
        }
        {
            let p = app.world().resource::<ArenaPlay>();
            assert_eq!(
                p.run.melee_wave_f_field().unwrap().id,
                MeleeId::TripwireFork
            );
            if let Some(dir) = std::env::var_os("SPARK_MELEE_F_TEST_FRAMES") {
                let mut f = vec![0; 1536 * 864 * 4];
                crate::delve_paint::paint(&mut f, &p.run);
                std::fs::write(std::path::PathBuf::from(dir).join("wire-f.rgba"), f).unwrap();
            }
        }
        app.world_mut().resource_mut::<ArenaPlay>().run.enemies[0].x = 202.;
        frame(&mut app, []);
        let r = &app.world().resource::<ArenaPlay>().run;
        assert_eq!(r.enemies[0].hp, 38);
        assert!(r.melee_wave_f_field().is_none());
    }

    #[test]
    fn fifth_rack_page_moves_a_real_mark_after_user_equips_it() {
        use KeyCode::*;
        fn frame(app: &mut App, pressed: impl IntoIterator<Item = KeyCode>) {
            let mut keys = ButtonInput::default();
            for key in pressed {
                keys.press(key);
            }
            app.insert_resource(keys);
            app.update();
        }
        let mut p = load_play(&[], None).unwrap();
        home(&mut p, None);
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_secs_f32(1. / 60.));
        let mut app = App::new();
        app.insert_resource(p)
            .insert_resource(time)
            .add_systems(Update, update);
        frame(&mut app, [KeyL]);
        for _ in 0..4 {
            frame(&mut app, [PageDown]);
        }
        let p = app.world().resource::<ArenaPlay>();
        assert_eq!((p.melee_depot.page, p.melee_depot.focus), (4, Some(32)));
        if let Some(dir) = std::env::var_os("SPARK_MELEE_E_TEST_FRAMES") {
            let mut f = vec![0; 1536 * 864 * 4];
            paint(&mut f, p);
            std::fs::write(std::path::PathBuf::from(dir).join("rack-e.rgba"), f).unwrap();
        }
        frame(&mut app, [Enter]);
        frame(&mut app, [Escape]);
        {
            let mut p = app.world_mut().resource_mut::<ArenaPlay>();
            p.run.resume_seeded(0, 0, 1, 7);
            enter_run(&mut p, TownAction::New, false);
            let r = &mut p.run;
            assert!(r.enemies.len() >= 2);
            r.enemies.truncate(2);
            r.layout.cover.clear();
            r.px = 180.;
            r.py = 125.;
            for (i, e) in r.enemies.iter_mut().enumerate() {
                e.x = 203. + 10. * i as f32;
                e.y = 125. + 6. * i as f32;
                e.hp = 40;
                e.max_hp = 40;
                e.recovery = 160;
            }
            r.enemies[0].marked = 80;
        }
        frame(&mut app, [KeyY]);
        frame(&mut app, [ArrowRight, KeyJ]);
        {
            let p = app.world().resource::<ArenaPlay>();
            assert_eq!(p.run.selected_melee(), Some(MeleeId::MarkFerry));
            let cue = p.run.melee_wave_e_cue().unwrap();
            assert!(cue.ready);
            assert_eq!(cue.origin, (203., 125.));
            assert_eq!(cue.point, Some((213., 131.)));
        }
        for _ in 0..10 {
            frame(&mut app, []);
        }
        let r = &app.world().resource::<ArenaPlay>().run;
        assert_eq!(r.enemies[0].marked, 0);
        assert!(r.enemies[1].marked > 0);
        assert_eq!(r.enemies[1].hp, 38);
    }

    #[test]
    fn fourth_rack_page_tally_blade_really_prefers_the_wounded() {
        use KeyCode::*;
        fn frame(app: &mut App, pressed: impl IntoIterator<Item = KeyCode>) {
            let mut keys = ButtonInput::default();
            for key in pressed {
                keys.press(key);
            }
            app.insert_resource(keys);
            app.update();
        }
        let mut p = load_play(&[], None).unwrap();
        home(&mut p, None);
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_secs_f32(1. / 60.));
        let mut app = App::new();
        app.insert_resource(p)
            .insert_resource(time)
            .add_systems(Update, update);
        frame(&mut app, [KeyL]);
        for _ in 0..3 {
            frame(&mut app, [PageDown]);
        }
        {
            let p = app.world().resource::<ArenaPlay>();
            assert_eq!((p.melee_depot.page, p.melee_depot.focus), (3, Some(24)));
            if let Some(dir) = std::env::var_os("SPARK_MELEE_D_TEST_FRAMES") {
                let mut f = vec![0; 1536 * 864 * 4];
                paint(&mut f, p);
                std::fs::write(std::path::PathBuf::from(dir).join("rack-d.rgba"), f).unwrap();
            }
        }
        frame(&mut app, [Enter]);
        frame(&mut app, [Escape]);
        {
            let mut p = app.world_mut().resource_mut::<ArenaPlay>();
            p.run.resume_seeded(0, 0, 1, 7);
            enter_run(&mut p, TownAction::New, false);
            p.run.layout.cover.clear();
            p.run.enemies.truncate(1);
            p.run.px = 180.;
            p.run.py = 125.;
            let e = &mut p.run.enemies[0];
            e.x = 206.;
            e.y = 125.;
            e.hp = 12;
            e.max_hp = 40;
            e.recovery = 160;
        }
        frame(&mut app, [KeyY]);
        frame(&mut app, [ArrowRight, KeyJ]);
        {
            let p = app.world().resource::<ArenaPlay>();
            assert_eq!(p.run.selected_melee(), Some(MeleeId::TallyBlade));
            assert_eq!(p.run.melee_wave_d_cue().unwrap().point, Some((206., 125.)));
        }
        for _ in 0..13 {
            frame(&mut app, []);
        }
        assert_eq!(app.world().resource::<ArenaPlay>().run.enemies[0].hp, 7);
    }

    #[test]
    fn third_rack_page_reaches_id_23_then_lights_a_real_fuse_in_game() {
        use KeyCode::*;
        use sparkshaft::delve::Prop;
        fn frame(app: &mut App, pressed: impl IntoIterator<Item = KeyCode>) {
            let mut keys = ButtonInput::default();
            for key in pressed {
                keys.press(key);
            }
            app.insert_resource(keys);
            app.update();
        }
        let mut p = load_play(&[], None).unwrap();
        home(&mut p, None);
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_secs_f32(1. / 60.));
        let mut app = App::new();
        app.insert_resource(p)
            .insert_resource(time)
            .add_systems(Update, update);
        frame(&mut app, [KeyL]);
        frame(&mut app, [PageDown]);
        frame(&mut app, [PageDown]);
        frame(&mut app, [ArrowDown]);
        frame(&mut app, [ArrowDown]);
        frame(&mut app, [ArrowRight]);
        let p = app.world().resource::<ArenaPlay>();
        assert_eq!((p.melee_depot.page, p.melee_depot.focus), (2, Some(23)));
        assert!(
            MeleeId::ALL
                .iter()
                .all(|&id| tile_name(id).chars().count() <= 14)
        );
        if let Some(dir) = std::env::var_os("SPARK_MELEE_C_TEST_FRAMES") {
            let mut f = vec![0; 1536 * 864 * 4];
            paint(&mut f, p);
            std::fs::write(std::path::PathBuf::from(dir).join("rack-c.rgba"), f).unwrap();
        }
        frame(&mut app, [Enter]);
        assert_eq!(
            app.world().resource::<ArenaPlay>().melee_depot.equipped,
            Some(MeleeId::RivetDismantler)
        );
        frame(&mut app, [Escape]);
        {
            let mut p = app.world_mut().resource_mut::<ArenaPlay>();
            p.run.resume_seeded(0, 0, 1, 7);
            enter_run(&mut p, TownAction::New, false);
            p.run.layout.cover.clear();
            p.run.px = 180.;
            p.run.py = 125.;
            p.run.props = vec![Prop {
                x: 207.,
                y: 125.,
                kind: 0,
                fuse: 0,
                spent: false,
            }];
        }
        frame(&mut app, [KeyY]);
        frame(&mut app, [ArrowRight, KeyJ]);
        {
            let p = app.world().resource::<ArenaPlay>();
            let cue = p.run.melee_wave_c_cue().unwrap();
            assert_eq!(cue.point, Some((207., 125.)));
            if let Some(dir) = std::env::var_os("SPARK_MELEE_C_TEST_FRAMES") {
                let mut f = vec![0; 1536 * 864 * 4];
                crate::delve_paint::paint(&mut f, &p.run);
                std::fs::write(std::path::PathBuf::from(dir).join("cue-c.rgba"), f).unwrap();
            }
        }
        for _ in 0..12 {
            frame(&mut app, []);
        }
        assert!(app.world().resource::<ArenaPlay>().run.props[0].fuse > 0);
    }
    #[test]
    fn actual_bevy_rack_pages_equips_and_uses_new_tool_without_replacing_guns() {
        use KeyCode::*;
        use sparkshaft::delve_layout::Rect;
        fn frame(app: &mut App, keys: impl IntoIterator<Item = KeyCode>) {
            let mut input = ButtonInput::default();
            for key in keys {
                input.press(key);
            }
            app.insert_resource(input);
            app.update();
        }
        let root = std::env::temp_dir().join(format!("spark-melee-b-rack-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let checkpoint_path = root.join("arena-checkpoint-v8.txt");
        std::fs::write(&checkpoint_path, b"unchanged test sentinel").unwrap();
        let mut p = load_play(&[], None).unwrap();
        home(&mut p, None);
        p.file = Some(checkpoint_path.clone());
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_secs_f32(1. / 60.));
        let mut app = App::new();
        app.insert_resource(p)
            .insert_resource(time)
            .add_systems(Update, update);
        frame(&mut app, [KeyL]);
        frame(&mut app, [PageDown]);
        {
            let play = app.world().resource::<ArenaPlay>();
            assert_eq!(play.melee_depot.page, 1);
            assert_eq!(play.melee_depot.focus, Some(8));
            let mut frame = vec![0; 1536 * 864 * 4];
            paint(&mut frame, play);
            assert_ne!(frame[(90 * 4 * 1536 + 45 * 4) * 4 + 3], 0);
            if let Some(dir) = std::env::var_os("SPARK_MELEE_B_TEST_FRAMES") {
                std::fs::write(std::path::PathBuf::from(dir).join("rack-b.rgba"), frame).unwrap();
            }
        }
        frame(&mut app, [Enter]);
        frame(&mut app, [Tab]); // Existing remappable lane action.
        frame(&mut app, [ArrowRight]);
        frame(&mut app, [Enter]);
        assert_eq!(
            std::fs::read_to_string(root.join(NAME)).unwrap(),
            "m2:8:9\n"
        );
        assert_eq!(
            std::fs::read(&checkpoint_path).unwrap(),
            b"unchanged test sentinel"
        );
        let reloaded = Depot::load(Some(&checkpoint_path));
        assert_eq!(
            reloaded.kits(),
            [Some(MeleeId::GroundAnchor), Some(MeleeId::EaveSpear)]
        );
        frame(&mut app, [Escape]);
        let guns = {
            let mut p = app.world_mut().resource_mut::<ArenaPlay>();
            p.run.resume_seeded(0, 0, 1, 7);
            enter_run(&mut p, TownAction::New, false);
            p.run.px = 180.0;
            p.run.py = 125.0;
            p.run.layout.cover = vec![Rect {
                x: 201,
                y: 106,
                w: 9,
                h: 38,
            }];
            p.run.gun_ids
        };
        frame(&mut app, [KeyY]);
        assert_eq!(
            app.world().resource::<ArenaPlay>().run.selected_melee(),
            Some(MeleeId::GroundAnchor)
        );
        frame(&mut app, [ArrowRight, KeyJ]);
        {
            let p = app.world().resource::<ArenaPlay>();
            let cue = p
                .run
                .melee_wave_b_cue()
                .expect("Y→J creates actual anchored windup pose");
            assert!(cue.ready);
            assert_eq!(p.run.gun_ids, guns);
            let mut frame = vec![0; 1536 * 864 * 4];
            crate::delve_paint::paint(&mut frame, &p.run);
            if let Some(dir) = std::env::var_os("SPARK_MELEE_B_TEST_FRAMES") {
                std::fs::write(std::path::PathBuf::from(dir).join("cue-b.rgba"), frame).unwrap();
            }
        }
        frame(&mut app, [Tab]);
        assert_eq!(
            app.world().resource::<ArenaPlay>().run.selected_melee(),
            Some(MeleeId::EaveSpear)
        );
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn loadout_codec_is_canonical_for_all_items() {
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
        for page in 0..PAGES {
            for i in 0..=TOOLS_PER_PAGE {
                let (x, y) = cell(i);
                assert_eq!(hit(page, x + 44, y + 11), page_item(page, i));
                assert_eq!(hit(page, x + 98, y + 11), None);
            }
        }
        let mut page = 0;
        assert_eq!(
            move_focus(&mut page, 2, Direction::Right),
            MeleeId::GroundAnchor as usize
        );
        assert_eq!(page, 1);
        assert_eq!(move_focus(&mut page, 8, Direction::Left), 2);
        assert_eq!(page, 0);
    }
}
