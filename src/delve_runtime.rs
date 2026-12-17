// SPDX-License-Identifier: GPL-3.0-only
use crate::{
    delve_paint, town_paint,
    town_runtime::{Action as TownAction, Keys as TownKeys, Town},
};
use bevy::{
    app::ScheduleRunnerPlugin,
    asset::{AssetPlugin, RenderAssetUsages},
    camera::{RenderTarget, ScalingMode},
    prelude::*,
    render::{
        render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages},
        view::screenshot::{Screenshot, save_to_disk},
    },
    window::{ExitCondition, MonitorSelection, PrimaryWindow, WindowMode, WindowResolution},
    winit::WinitPlugin,
};
use sparkshaft::{
    delve::{Input, Mode, Run},
    delve_build::Build,
};
use sparkshaft::{
    town::{NPCS, Profile as TownProfile},
    town_contracts::CONTRACTS,
};
use std::path::PathBuf;
use std::time::Duration;

#[derive(Resource)]
struct ArenaPlay {
    run: Run,
    file: Option<PathBuf>,
    profile_file: Option<PathBuf>,
    town: Town,
    home: bool,
    home_pulse: TownKeys,
    payout: bool,
    options: sparkshaft::options::Options,
    settings_file: Option<PathBuf>,
    settings_open: bool,
    settings_selected: usize,
    aim_smoke: bool,
    grimoire_smoke: bool,
    town_smoke: bool,
    descent_smoke: bool,
    smoke: bool,
    stage: u8,
    hold: u8,
    frame: u32,
    shot: Option<&'static str>,
    cues: Vec<&'static str>,
    muted: bool,
    lag: f64,
    pulse: Input,
}
#[derive(Resource)]
struct Display {
    texture: Handle<Image>,
    target: Option<Handle<Image>>,
}

fn load_checkpoint(path: &std::path::Path) -> Option<Run> {
    decode_checkpoint(&std::fs::read_to_string(path).ok()?)
}

fn resume_checkpoint(path: &std::path::Path) -> Option<Run> {
    if !matches!(path.try_exists(), Ok(false)) {
        return load_checkpoint(path);
    }
    ["arena-checkpoint-v2.txt", "arena-checkpoint-v1.txt"]
        .into_iter()
        .find_map(|prev| load_checkpoint(&path.with_file_name(prev)))
}
fn home(p: &mut ArenaPlay, message: Option<&'static str>) {
    p.home = true;
    p.town.reset_ui(message);
    p.town.resumable = p.file.as_deref().and_then(resume_checkpoint).is_some();
    p.home_pulse = TownKeys::default();
    p.pulse = Input::default();
    p.lag = 0.;
}
fn save_town(p: &mut ArenaPlay) {
    let body = format!(
        "{}{}\n{}\n{}\n{}\n{}\n{}\n",
        p.town.profile.encode(),
        p.town.master.encode(),
        p.town.master_built,
        p.town.descent.encode(),
        p.town.artifacts.encode(),
        p.town.hero.encode(),
        p.town.academy.encode()
    );
    if let Some(path) = &p.profile_file
        && let Err(err) = super::save_to(path, &body)
    {
        p.town.message = Some("НЕ УДАЛОСЬ СОХРАНИТЬ ГОРОДОК");
        warn!("Could not save town profile: {err}");
    }
}
fn apply_town(p: &mut ArenaPlay, act: TownAction) {
    match act {
        TownAction::None => return,
        TownAction::Title => {
            p.home = false;
            p.run = Run::new();
            return;
        }
        TownAction::Resume => {
            if let Some(r) = p.file.as_deref().and_then(resume_checkpoint) {
                p.run = r;
            } else {
                p.town.resumable = false;
                p.town.message = Some("ВЫЛАЗКА НЕ НАЙДЕНА");
                return;
            }
        }
        TownAction::New => {
            p.run = Run::new();
            p.run.step(Input {
                confirm: true,
                ..default()
            });
        }
        TownAction::Contract(index) => {
            if let Some(r) = Run::from_contract(index) {
                p.run = r;
            } else {
                return;
            }
        }
        TownAction::Trial(n) => {
            if !p.town.descent.unlocked {
                return;
            }
            if let Some(r) = Run::from_trial(n) {
                p.run = r;
            } else {
                return;
            }
        }
        TownAction::Lesson(n) => {
            if !p.town.academy.can_start(n, p.town.hero.level())
                || p.town.hero.school.is_none()
                || p.town.hero.slots.iter().all(Option::is_none)
            {
                return;
            }
            if let Some(run) = Run::from_trial(n + 7) {
                p.run = run;
            } else {
                return;
            }
        }
        TownAction::Endless => {
            if !p.town.descent.unlocked {
                return;
            }
            p.run = Run::from_endless();
        }
    }
    p.home = false;
    p.payout = false;
    p.pulse = Input::default();
    p.lag = 0.;
    if p.run.is_campaign() || p.run.endless_floor > 0 {
        [p.run.hub_dodge, p.run.hub_medic] = p.town.profile.ranks;
        p.run.master_stock = p.town.master.clone();
        p.run.master_built = p.town.master_built;
        p.run.equip_hero(p.town.artifacts.clone());
        if matches!(act, TownAction::New | TownAction::Endless) {
            p.run.hp = p.run.max_hp();
            p.run.entry_hp = p.run.hp;
        }
        if act == TownAction::New
            && let Some(file) = &p.file
            && let Err(err) = super::save_to(file, &checkpoint(&p.run))
        {
            warn!("Could not save new expedition: {err}");
        }
    }
    let prepared = if p.town.hero.level() >= 5 && p.town.hero.school.is_some() {
        p.town.hero.slots
    } else {
        [None; 5]
    };
    p.run.auto_aim = p.options.auto_aim;
    p.run.set_spellbook(prepared);
    p.run.magic_mastery = p.town.academy.mastery();
    p.cues.push("exit");
}

fn reward_after_tick(p: &mut ArenaPlay, before: Mode) -> bool {
    if before != Mode::Fight || !matches!(p.run.mode, Mode::Reward | Mode::Fork | Mode::Won) {
        return false;
    }
    if let Some(id) = p.run.contract {
        if p.run.mode == Mode::Won {
            p.payout = p.town.profile.claim_contract(id, CONTRACTS[id].reward);
            let relic = p.town.master.grant_contract(id);
            let artifact = p.town.artifacts.grant_contract(id);
            let xp = p.town.hero.award_contract(id);
            if p.payout || relic || artifact || xp {
                p.cues.push("town-win");
                return true;
            }
        }
        return false;
    }
    if let Some(id) = p.run.trial {
        if p.run.mode != Mode::Won {
            return false;
        }
        if id >= 7 {
            let lesson = id - 7;
            if p.town.academy.claim(lesson) {
                let cap = sparkshaft::hero_progress::Progress::threshold(30);
                p.town.hero.xp = p
                    .town
                    .hero
                    .xp
                    .saturating_add(sparkshaft::academy::LESSONS[lesson].reward)
                    .min(cap);
                p.payout = true;
                p.cues.push("town-win");
                return true;
            }
        } else if p.town.hero.award_guardian(id) {
            p.payout = true;
            p.cues.push("town-win");
            return true;
        }
        return false;
    }
    if p.run.endless_floor > 0 {
        let xp = p.town.hero.award_endless(p.run.endless_floor);
        if p.town.descent.record(p.run.endless_floor) || xp {
            p.cues.push("town-buy");
            return true;
        }
        return false;
    }
    let depth = p.run.room + 1;
    let xp = p
        .town
        .hero
        .award_campaign(depth, p.run.route == 1, p.run.layout.boss);
    let finale = p.run.mode == Mode::Won && p.town.descent.unlock();
    let artifact = p.town.artifacts.grant_depth(depth);
    let tokens = p.town.profile.claim_depth(depth);
    let relic = p.run.layout.boss && p.town.master.grant_boss(depth);
    if relic {
        p.run.master_stock = p.town.master.clone();
    }
    if tokens || relic {
        p.cues.push("town-buy");
    }
    tokens || relic || finale || artifact || xp
}

fn decode_checkpoint(src: &str) -> Option<Run> {
    use sparkshaft::delve_build::RANKS;
    if src.len() > 1024 {
        return None;
    }
    let mut parts = src.split_whitespace();
    let v = match parts.next()? {
        "sparkshaft-arena-1" => 1,
        "sparkshaft-arena-2" => 2,
        "sparkshaft-arena-3" => 3,
        _ => return None,
    };
    let v2 = v >= 2;
    let room: usize = parts.next()?.parse().ok()?;
    let route = parts.next()?.parse().ok()?;
    let hp = parts.next()?.parse().ok()?;
    let weapon: usize = parts.next()?.parse().ok()?;
    let spells: u8 = parts.next()?.parse().ok()?;
    if weapon >= 3 || spells >= (1 << 5) {
        return None;
    }
    let mut build = Build::default();
    let mask = parts.next()?;
    if mask.len() != build.owned.len() {
        return None;
    }
    let forge = if v2 {
        Some(sparkshaft::delve_forge::Fusion::decode(parts.next()?)?)
    } else {
        None
    };
    let post_clear = if v2 {
        match parts.next()? {
            "1" => true,
            "0" => false,
            _ => return None,
        }
    } else {
        false
    };
    let mut gun_ids = [0, 1, 2];
    if v >= 3 {
        for id in &mut gun_ids {
            *id = parts.next()?.parse().ok()?;
            if *id as usize >= sparkshaft::gun_catalog::GUNS.len() {
                return None;
            }
        }
    }
    let mut masters = [255; 3];
    if v >= 3 {
        for id in &mut masters {
            *id = parts.next()?.parse().ok()?;
            if *id >= 3 && *id != 255 {
                return None;
            }
        }
    }
    if parts.next().is_some() {
        return None;
    }
    for (flag, n) in build.owned.iter_mut().zip(mask.bytes()) {
        *flag = match n {
            b'1' => true,
            b'0' => false,
            _ => return None,
        };
    }
    let earned_depth = room + usize::from(post_clear);
    if build.owned_count() > earned_depth
        || build.owned.iter().enumerate().any(|(i, b)| {
            *b && (Build::unlock_room(i).is_none_or(|gate| gate > earned_depth)
                || (i % RANKS != 0 && !build.owned[i - 1]))
        })
    {
        return None;
    }
    let mut run = Run::from_checkpoint(room, route, build, hp)?;
    if let Some(forge) = forge {
        run.fusion = forge;
    }
    if post_clear {
        run.enemies.clear();
        run.mode = Mode::Fork;
    }
    run.weapon = if run
        .fusion
        .slots
        .iter()
        .flatten()
        .any(|g| g.weapon.index() == weapon)
    {
        weapon
    } else {
        run.fusion.slots.iter().flatten().next()?.weapon.index()
    };
    run.spells_unlocked = spells;
    run.gun_ids = gun_ids;
    run.masterguns = masters;
    Some(run)
}

fn checkpoint(run: &Run) -> String {
    let bits: String = run
        .build
        .owned
        .iter()
        .map(|b| if *b { '1' } else { '0' })
        .collect();
    format!(
        "sparkshaft-arena-3 {} {} {} {} {} {} {} {} {} {} {} {} {} {}\n",
        run.room,
        run.route,
        run.hp,
        run.weapon,
        run.spells_unlocked,
        bits,
        run.fusion.encode(),
        u8::from(run.mode == Mode::Fork),
        run.gun_ids[0],
        run.gun_ids[1],
        run.gun_ids[2],
        run.masterguns[0],
        run.masterguns[1],
        run.masterguns[2]
    )
}

fn window_mode(fullscreen: bool) -> WindowMode {
    if fullscreen {
        WindowMode::BorderlessFullscreen(MonitorSelection::Current)
    } else {
        WindowMode::Windowed
    }
}
fn settings_keys(
    opts: &mut sparkshaft::options::Options,
    row: &mut usize,
    nav: i8,
    adjust: i8,
    enter: bool,
) -> bool {
    let before = *opts;
    if nav != 0 {
        *row = (*row as i32 + nav.signum() as i32)
            .rem_euclid((sparkshaft::options::Options::ROWS + 1) as i32) as usize;
    }
    if enter && *row == sparkshaft::options::Options::ROWS {
        *opts = Default::default();
    } else if adjust != 0 {
        opts.adjust(*row, adjust);
    } else if enter && matches!(*row, 2..=4) {
        opts.adjust(*row, 1);
    }
    *opts != before
}
fn settings_update(
    p: &mut ArenaPlay,
    keys: &ButtonInput<KeyCode>,
    windows: &mut Query<&mut Window, With<PrimaryWindow>>,
) {
    use KeyCode::*;
    let nav = keys.any_just_pressed([ArrowDown, KeyS]) as i8
        - keys.any_just_pressed([ArrowUp, KeyW]) as i8;
    let adjust = keys.any_just_pressed([ArrowRight, KeyD]) as i8
        - keys.any_just_pressed([ArrowLeft, KeyA]) as i8;
    let enter = keys.any_just_pressed([Enter, NumpadEnter]);
    let old_full = p.options.fullscreen;
    if settings_keys(&mut p.options, &mut p.settings_selected, nav, adjust, enter) {
        p.run.auto_aim = p.options.auto_aim;
        if !p.run.auto_aim {
            p.run.aim_target = None;
        }
        if old_full != p.options.fullscreen
            && let Ok(mut window) = windows.single_mut()
        {
            window.mode = window_mode(p.options.fullscreen);
        }
        if let Some(path) = &p.settings_file
            && let Err(err) = super::save_to(path, &p.options.encode())
        {
            warn!("Could not save options: {err}");
        }
    }
}

pub fn run(args: &[String]) {
    if args.iter().any(|a| a == "--help") {
        println!(
            "Искрошахта · Подземные узлы\nWASD движение | стрелки прицел | J огонь с автоприцелом | Space рывок | Tab/R оружие | Q E 1 2 3 способности\nEnter в город | F говорить / верстак | V аптечка | H домой из паузы | M звук\n--classic: платформенный режим 0.2 | --arena-render-smoke / --town-render-smoke / --descent-render-smoke: автопрогон"
        );
        return;
    }
    let town_smoke = args.iter().any(|a| a == "--town-render-smoke");
    let descent_smoke = args.iter().any(|a| a == "--descent-render-smoke");
    let grimoire_smoke = args.iter().any(|a| a == "--grimoire-render-smoke");
    let aim_smoke = args.iter().any(|a| a == "--aim-render-smoke");
    let smoke = aim_smoke
        || town_smoke
        || descent_smoke
        || grimoire_smoke
        || args.iter().any(|a| a == "--arena-render-smoke");
    let file = if smoke {
        None
    } else {
        super::save_path().map(|p| p.with_file_name("arena-checkpoint-v3.txt"))
    };
    let profile_file = file
        .as_ref()
        .map(|p| p.with_file_name("town-profile-v1.txt"));
    let mut town = Town::default();
    if let Some(body) = profile_file
        .as_deref()
        .and_then(|path| std::fs::read_to_string(path).ok())
    {
        let mut lines = body.lines();
        if let Some(p) = lines.next().and_then(TownProfile::decode) {
            town.profile = p;
        }
        if let Some(stock) = lines
            .next()
            .and_then(sparkshaft::supercraft::MasterStock::decode)
        {
            town.master = stock;
        }
        town.master_built =
            lines.next().and_then(|s| s.parse::<u8>().ok()).unwrap_or(0) & town.master.recipes;
        if let Some(p) = lines
            .next()
            .and_then(sparkshaft::endless::EndlessProfile::decode)
        {
            town.descent = p;
        }
        if let Some(inv) = lines
            .next()
            .and_then(sparkshaft::artifacts::Inventory::decode)
        {
            town.artifacts = inv;
        }
        if let Some(hero) = lines
            .next()
            .and_then(sparkshaft::hero_progress::Progress::decode)
        {
            town.hero = hero;
        } else {
            // Credit achievements already proven by an older town save.
            for depth in 1..=town.profile.plot_depth() {
                town.hero.award_campaign(depth, false, depth % 12 == 0);
            }
            for i in 0..6 {
                if town.profile.completed & (1 << i) != 0 {
                    town.hero.award_contract(i);
                }
            }
            if town.descent.best > 0 {
                town.hero.award_endless(town.descent.best);
            }
        }
        if let Some(a) = lines
            .next()
            .and_then(sparkshaft::academy::MageProgress::decode)
        {
            town.academy = a;
        }
    }
    let settings_file = file.as_ref().map(|p| p.with_file_name("options-v1.txt"));
    let options = settings_file
        .as_ref()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|s| sparkshaft::options::Options::decode(s.trim_end_matches(['\r', '\n'])))
        .unwrap_or_default();
    let assets = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("assets")))
        .filter(|p| p.join("audio").is_dir())
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_default().join("assets"));
    let plugins = DefaultPlugins
        .set(AssetPlugin {
            file_path: assets.to_string_lossy().into_owned(),
            ..default()
        })
        .set(ImagePlugin::default_nearest())
        .set(WindowPlugin {
            primary_window: if smoke {
                None
            } else {
                Some(Window {
                    title: "Искрошахта / Подземные узлы".into(),
                    resolution: WindowResolution::new(1152, 648),
                    mode: window_mode(options.fullscreen),
                    resizable: false,
                    ..default()
                })
            },
            exit_condition: if smoke {
                ExitCondition::DontExit
            } else {
                ExitCondition::OnAllClosed
            },
            ..default()
        });
    let mut app = App::new();
    if smoke {
        app.add_plugins(plugins.disable::<WinitPlugin>())
            .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::from_secs_f32(
                1.0 / 60.0,
            )));
    } else {
        app.add_plugins(plugins);
    }
    app.insert_resource(ArenaPlay {
        run: Run::new(),
        file,
        profile_file,
        town,
        home: town_smoke || grimoire_smoke,
        options,
        settings_file,
        settings_open: false,
        settings_selected: 0,
        grimoire_smoke,
        aim_smoke,
        home_pulse: TownKeys::default(),
        payout: false,
        town_smoke,
        descent_smoke,
        smoke,
        stage: 0,
        hold: 0,
        frame: 0,
        shot: None,
        cues: Vec::new(),
        muted: false,
        lag: 0.,
        pulse: Input::default(),
    })
    .add_systems(Startup, setup)
    .add_systems(Update, (update, compose).chain());
    #[cfg(feature = "sound")]
    app.add_systems(Update, sound.after(update));
    app.run();
}

fn setup(mut cmd: Commands, mut images: ResMut<Assets<Image>>, play: Res<ArenaPlay>) {
    let texture = images.add(Image::new_fill(
        Extent3d {
            width: 384,
            height: 216,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0, 0, 0, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    ));
    cmd.spawn(Sprite::from_image(texture.clone()));
    let camera = cmd
        .spawn((
            Camera2d,
            Projection::Orthographic(OrthographicProjection {
                scaling_mode: ScalingMode::Fixed {
                    width: 384.,
                    height: 216.,
                },
                ..OrthographicProjection::default_2d()
            }),
        ))
        .id();
    let target = if play.smoke {
        let mut i = Image::new_target_texture(1152, 648, TextureFormat::Rgba8UnormSrgb, None);
        i.texture_descriptor.usage |= TextureUsages::COPY_SRC;
        let h = images.add(i);
        cmd.entity(camera)
            .insert(RenderTarget::Image(h.clone().into()));
        Some(h)
    } else {
        None
    };
    cmd.insert_resource(Display { texture, target });
}

fn update(
    mut p: ResMut<ArenaPlay>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut exit: MessageWriter<AppExit>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    p.shot = None;
    p.cues.clear();
    if p.smoke {
        if p.aim_smoke {
            smoke_aim(&mut p, &mut exit);
        } else if p.grimoire_smoke {
            smoke_grimoire(&mut p, &mut exit);
        } else if p.town_smoke {
            smoke_town(&mut p, &mut exit);
        } else if p.descent_smoke {
            smoke_descent(&mut p, &mut exit);
        } else {
            smoke(&mut p, &mut exit);
        }
        return;
    }
    use KeyCode::*;
    let enter = keys.any_just_pressed([Enter, NumpadEnter]);
    let toggle = keys.any_just_pressed([KeyO, F10]);
    if toggle || p.settings_open && keys.just_pressed(Escape) {
        p.settings_open = !p.settings_open;
        p.lag = 0.;
        p.home_pulse = TownKeys::default();
        p.pulse = Input::default();
        return;
    }
    if p.settings_open {
        let q = &mut *p;
        settings_update(q, &keys, &mut windows);
        return;
    }
    if keys.just_pressed(KeyM) {
        p.muted = !p.muted;
    }
    p.run.auto_aim = p.options.auto_aim;
    if p.home {
        let before = p.town.profile.clone();
        let before_dialog = p.town.dialog;
        let before_master = p.town.master.clone();
        let before_artifacts = p.town.artifacts.clone();
        let before_hero = p.town.hero.clone();
        p.home_pulse.enter |= enter;
        p.home_pulse.talk |= keys.just_pressed(KeyF);
        p.home_pulse.blueprints |= keys.just_pressed(KeyG);
        p.home_pulse.magic |= keys.just_pressed(KeyB);
        p.home_pulse.magic_clear |= keys.just_pressed(KeyC);
        let page_pos = keys.just_pressed(ArrowRight) || keys.just_pressed(KeyD);
        let page_neg = keys.just_pressed(ArrowLeft) || keys.just_pressed(KeyA);
        if page_pos || page_neg {
            p.home_pulse.magic_page = page_pos as i8 - page_neg as i8;
        }
        p.home_pulse.inventory |= keys.just_pressed(KeyI);
        p.home_pulse.artifact_tab |= keys.just_pressed(Tab);
        p.home_pulse.artifact_remove |= keys.just_pressed(KeyX);
        p.home_pulse.artifact_upgrade |= keys.just_pressed(KeyU);
        p.home_pulse.back |= keys.just_pressed(Escape);
        if let Some(i) = [Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7]
            .into_iter()
            .position(|k| keys.just_pressed(k))
        {
            p.home_pulse.select = Some(i);
        }
        let menu_back = keys.any_just_pressed([ArrowLeft, ArrowUp, KeyW, KeyA]);
        let menu_next = keys.any_just_pressed([ArrowRight, ArrowDown, KeyS, KeyD]);
        if menu_back || menu_next {
            p.home_pulse.nav = menu_next as i8 - menu_back as i8;
        }
        let movement = |p, m| keys.any_pressed(p) as i8 - keys.any_pressed(m) as i8;
        p.lag += time.delta_secs_f64().min(0.10);
        while p.lag >= 1. / 60. && p.home {
            p.lag -= 1. / 60.;
            let mut k = std::mem::take(&mut p.home_pulse);
            k.dx = movement([ArrowRight, KeyD], [ArrowLeft, KeyA]);
            k.dy = movement([ArrowDown, KeyS], [ArrowUp, KeyW]);
            let act = p.town.step(k);
            apply_town(&mut p, act);
        }
        if p.town.dialog != before_dialog && p.town.dialog.is_some() {
            p.cues.push("town-talk");
        }
        if p.town.hero != before_hero
            || p.town.profile != before
            || p.town.master != before_master
            || p.town.artifacts != before_artifacts
        {
            p.cues.push("town-buy");
            save_town(&mut p);
        }
        return;
    }
    if p.run.mode == Mode::Title {
        if keys.just_pressed(Escape) {
            exit.write(AppExit::Success);
            return;
        }
        if enter || keys.just_pressed(KeyN) {
            home(&mut p, None);
        }
        return;
    }
    if p.run.mode == Mode::Won
        && p.run.is_campaign()
        && p.town.descent.unlocked
        && keys.just_pressed(Digit3)
    {
        p.run.start_endless();
        p.pulse = Input::default();
        p.lag = 0.;
        return;
    }
    if (matches!(p.run.mode, Mode::Pause | Mode::Dead | Mode::Won) && keys.just_pressed(KeyH))
        || (p.run.mode == Mode::Won && (enter || keys.just_pressed(Escape)))
        || (p.run.mode == Mode::Dead && keys.just_pressed(Escape))
    {
        let message = if p.run.trial.is_some_and(|n| n >= 7) && p.run.mode == Mode::Won {
            Some(if p.payout {
                "УРОК ЗАЧТЁН. МАСТЕРСТВО ВЫРОСЛО."
            } else {
                "УРОК ПОВТОРЁН. НАГРАДА УЖЕ ПОЛУЧЕНА."
            })
        } else if p.run.trial.is_some() && p.run.mode == Mode::Won {
            Some("СТРАЖ ПОВЕРЖЕН")
        } else if p.run.is_campaign() && p.run.mode == Mode::Won {
            Some("СВЕТ ВЕРНУЛСЯ. БЕСКОНЕЧНЫЙ СПУСК ОТКРЫТ.")
        } else if p.run.contract.is_some() && p.run.mode == Mode::Won {
            Some(if p.payout {
                "КОНТРАКТ ЗАКРЫТ. НАГРАДА В КОШЕЛЬКЕ."
            } else {
                "КОНТРАКТ ПОВТОРЁН. НАГРАДА УЖЕ ПОЛУЧЕНА."
            })
        } else {
            None
        };
        home(&mut p, message);
        return;
    }
    if keys.just_pressed(KeyV)
        && p.run.mode == Mode::Fight
        && p.run.is_campaign()
        && p.run.hp < p.run.max_hp()
        && p.town.profile.consume_medkit()
    {
        p.run.hp = (p.run.hp + 2).min(p.run.max_hp());
        p.run.entry_hp = p.run.hp;
        p.cues.push("town-buy");
        save_town(&mut p);
        if let Some(file) = &p.file
            && let Err(err) = super::save_to(file, &checkpoint(&p.run))
        {
            warn!("Could not save health after medkit: {err}");
        }
    }
    p.pulse.confirm |= enter;
    p.pulse.dodge |= keys.any_just_pressed([Space, ShiftLeft, ShiftRight]);
    p.pulse.escape |= keys.just_pressed(Escape);
    if keys.just_pressed(KeyF) {
        p.pulse.forge = true;
    }
    if p.run.bench_ui && keys.any_just_pressed([Tab, KeyR]) {
        p.pulse.weapon_shift = 1;
    }
    if p.run.mode == Mode::Fight {
        if let Some(index) = [KeyQ, KeyE, Digit1, Digit2, Digit3]
            .into_iter()
            .position(|k| keys.just_pressed(k))
        {
            p.pulse.spell = Some(index);
        }
        if keys.any_just_pressed([Tab, KeyR]) {
            p.pulse.weapon_shift = 1;
        }
    } else if let Some(i) = [Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7]
        .into_iter()
        .position(|k| keys.just_pressed(k))
    {
        p.pulse.select = Some(i);
    }
    let menu_back = keys.any_just_pressed([ArrowLeft, ArrowUp, KeyW, KeyA]);
    let menu_next = keys.any_just_pressed([ArrowRight, ArrowDown, KeyD, KeyS, Tab]);
    if menu_back || menu_next {
        p.pulse.nav = menu_next as i8 - menu_back as i8;
    }
    let axis = |plus, minus| keys.pressed(plus) as i8 - keys.pressed(minus) as i8;
    let previous_room = p.run.room;
    let previous_route = p.run.route;
    let previous_mode = p.run.mode;
    let previous_forge = (p.run.craft_count, p.run.fusion.reserve());
    let mut town_dirty = false;
    p.lag += time.delta_secs_f64().min(0.10);
    while p.lag >= 1.0 / 60.0 {
        p.lag -= 1.0 / 60.0;
        let mut i = std::mem::take(&mut p.pulse);
        i.dx = axis(KeyD, KeyA);
        i.dy = axis(KeyS, KeyW);
        i.ax = axis(ArrowRight, ArrowLeft);
        i.ay = axis(ArrowDown, ArrowUp);
        i.fire = keys.any_pressed([KeyJ, KeyX, ControlLeft]);
        let old_hp = p.run.hp;
        let old_craft = p.run.craft_count;
        let old_burst = p.run.bench_burst;
        let old_dodge = p.run.dodge;
        let old_fire = p.run.attack_count;
        let old_kills = p.run.kills;
        let old_spell_cd = p.run.spell_cooldown;
        let old_spells = p.run.spells_unlocked;
        let old_total = p.run.build.owned.iter().filter(|b| **b).count();
        let before = p.run.mode;
        p.run.step(i);
        town_dirty |= reward_after_tick(&mut p, before);
        if p.run.hp < old_hp {
            p.cues.push("forge-hit");
        }
        if old_dodge == 0 && p.run.dodge > 0 {
            p.cues.push("forge-dash");
        }
        if p.run.attack_count != old_fire {
            let cue = ["forge-impulse", "forge-fan", "forge-drill"]
                [sparkshaft::gun_catalog::GUNS[p.run.active_gun_id()].chassis];
            p.cues.push(cue);
        }
        if old_kills < p.run.kills {
            p.cues.push("pop");
        }
        if p.run
            .spell_cooldown
            .iter()
            .zip(old_spell_cd)
            .any(|(&n, o)| n > o)
        {
            p.cues.push("forge-cast");
        }
        if old_spells != p.run.spells_unlocked {
            p.cues.push("upgrade");
        }
        if old_craft != p.run.craft_count {
            town_dirty |= p.town.hero.award_forge();
        }
        if old_craft != p.run.craft_count && p.run.bench_burst == 0 {
            p.cues.push("forge-confirm");
        }
        if old_burst > 35 && p.run.bench_burst == 35 {
            p.cues.push("forge-shatter");
        }
        if old_total < p.run.build.owned.iter().filter(|b| **b).count() {
            p.cues.push("upgrade");
        }
    }
    if p.run.is_campaign()
        && (p.run.master_stock != p.town.master || p.run.master_built != p.town.master_built)
    {
        p.town.master = p.run.master_stock.clone();
        p.town.master_built = p.run.master_built;
        town_dirty = true;
    }
    if town_dirty {
        save_town(&mut p);
    }
    if p.run.is_campaign()
        && (p.run.room != previous_room
            || p.run.route != previous_route
            || matches!(previous_mode, Mode::Title))
        && matches!(p.run.mode, Mode::Fight | Mode::Fork)
    {
        p.cues.push("exit");
        if let Some(file) = &p.file
            && let Err(err) = super::save_to(file, &checkpoint(&p.run))
        {
            warn!("Could not save arena checkpoint: {err}");
        }
    }
    if p.run.is_campaign()
        && p.run.mode == Mode::Fork
        && p.run.bench_ui
        && (p.run.craft_count, p.run.fusion.reserve()) != previous_forge
        && let Some(file) = &p.file
        && let Err(err) = super::save_to(file, &checkpoint(&p.run))
    {
        warn!("Could not save forged equipment: {err}");
    }
    if p.run.is_campaign()
        && p.run.mode == Mode::Won
        && previous_mode != Mode::Won
        && let Some(file) = &p.file
        && let Err(err) = super::save_to(file, "sparkshaft-expedition-complete\n")
    {
        warn!("Could not close arena checkpoint: {err}");
    }
}

fn town_toward(h: &Town, n: usize) -> TownKeys {
    let who = &NPCS[n];
    if h.near == Some(n) {
        return TownKeys {
            talk: true,
            ..default()
        };
    }
    let dx = who.x as f32 - h.x;
    let dy = who.y as f32 - h.y;
    TownKeys {
        dx: if dx.abs() > 3. { dx.signum() as i8 } else { 0 },
        dy: if dy.abs() > 3. { dy.signum() as i8 } else { 0 },
        ..default()
    }
}

fn smoke_town(p: &mut ArenaPlay, exit: &mut MessageWriter<AppExit>) {
    if p.hold > 0 {
        p.hold -= 1;
        return;
    }
    for _ in 0..10 {
        p.frame += 1;
        assert!(
            p.frame < 6000 && p.run.mode != Mode::Dead,
            "Town smoke stalled at {}",
            p.stage
        );
        let shot = match p.stage {
            0 => Some("spark-town-square.png"),
            1 if p.town.dialog == Some(1) => Some("spark-town-trader.png"),
            2 if p.town.profile.medkits == 1 => Some("spark-town-purchase.png"),
            3 if p.town.contract_menu => Some("spark-town-contracts.png"),
            4 if p.run.contract == Some(0) && p.run.mode == Mode::Fight => {
                Some("spark-town-quest.png")
            }
            5 if p.run.mode == Mode::Won && p.payout => Some("spark-town-victory.png"),
            6 if p.home => Some("spark-town-prize.png"),
            7 if p.town.arsenal_menu => Some("spark-town-arsenal.png"),
            8 if p.town.master_shop => Some("spark-town-blueprints.png"),
            9 if p.town.master.bought(0) => Some("spark-town-blueprint-purchase.png"),
            10 if p.town.artifact_menu => Some("spark-town-artifacts.png"),
            11 => {
                let mut reloaded = TownProfile::decode(&p.town.profile.encode()).unwrap();
                assert_eq!(reloaded.tokens, 1);
                assert_eq!(reloaded.medkits, 1);
                assert!(!reloaded.claim_contract(0, CONTRACTS[0].reward));
                println!(
                    "Town render: walk to trader, buy medkit, open board, clear arena, return with prize, browse weapon archive."
                );
                exit.write(AppExit::Success);
                return;
            }
            _ => None,
        };
        if let Some(name) = shot {
            p.stage += 1;
            p.hold = 12;
            p.shot = Some(name);
            return;
        }
        let tk = match p.stage {
            1 => town_toward(&p.town, 1),
            2 => TownKeys {
                enter: true,
                ..default()
            },
            3 => match p.town.dialog {
                Some(4) => TownKeys {
                    enter: true,
                    ..default()
                },
                Some(_) => TownKeys {
                    back: true,
                    ..default()
                },
                None => town_toward(&p.town, 4),
            },
            4 => TownKeys {
                select: Some(0),
                enter: true,
                ..default()
            },
            5 => {
                let just_before = p.run.mode;
                let keys = crate::delve_bot::autopilot(&p.run, p.frame);
                p.run.step(keys);
                reward_after_tick(p, just_before);
                continue;
            }
            6 => {
                home(p, Some("КОНТРАКТ ЗАКРЫТ. НАГРАДА В КОШЕЛЬКЕ."));
                continue;
            }
            7 => match p.town.dialog {
                Some(7) => TownKeys {
                    enter: true,
                    ..default()
                },
                Some(_) => TownKeys {
                    back: true,
                    ..default()
                },
                None => town_toward(&p.town, 7),
            },
            8 if p.town.arsenal_menu => TownKeys {
                back: true,
                ..default()
            },
            8 => match p.town.dialog {
                Some(2) => TownKeys {
                    blueprints: true,
                    ..default()
                },
                Some(_) => TownKeys {
                    back: true,
                    ..default()
                },
                None => town_toward(&p.town, 2),
            },
            9 => TownKeys {
                select: Some(0),
                enter: true,
                ..default()
            },
            10 => TownKeys {
                inventory: true,
                ..default()
            },
            _ => TownKeys::default(),
        };
        let act = p.town.step(tk);
        apply_town(p, act);
    }
}

fn smoke_aim(p: &mut ArenaPlay, exit: &mut MessageWriter<AppExit>) {
    if p.hold > 0 {
        p.hold -= 1;
        return;
    }
    p.frame += 1;
    assert!(p.frame < 240, "Arena auto-aim smoke stalled");
    if p.frame <= 22 {
        return;
    }
    match p.stage {
        0 => {
            p.run.auto_aim = true;
            p.run.step(Input {
                confirm: true,
                ..default()
            });
            p.stage = 1;
        }
        1 => {
            p.run.step(Input {
                fire: true,
                ..default()
            });
            if let Some(target) = p.run.aim_target {
                assert!(p.run.enemies[target].hp > 0);
                assert!(p.run.shots.iter().any(|s| !s.hostile));
                p.shot = Some("spark-aim-locked.png");
                p.hold = 15;
                p.stage = 2;
            }
        }
        2 => {
            p.run.step(Input {
                fire: true,
                ax: 1,
                ..default()
            });
            assert!(p.run.aim_target.is_none());
            assert_eq!(p.run.aim, (1., 0.));
            p.shot = Some("spark-aim-manual.png");
            p.hold = 15;
            p.stage = 3;
        }
        3 => {
            p.run.auto_aim = false;
            p.run.step(Input {
                fire: true,
                ..default()
            });
            assert!(p.run.aim_target.is_none());
            assert_eq!(p.run.aim, (1., 0.));
            println!(
                "Arena auto aim: real shot without arrows, selected enemy, arrow override and disabled mode."
            );
            exit.write(AppExit::Success);
        }
        _ => unreachable!(),
    }
}

fn smoke_grimoire(p: &mut ArenaPlay, exit: &mut MessageWriter<AppExit>) {
    if p.hold > 0 {
        p.hold -= 1;
        return;
    }
    for _ in 0..10 {
        p.frame += 1;
        assert!(
            p.frame < 6000 && p.run.mode != Mode::Dead,
            "Grimoire smoke stopped at {}",
            p.stage
        );
        let shot = match p.stage {
            0 if p.settings_open => Some("spark-grimoire-settings.png"),
            1 if p.options.music != 30 && p.options.reduced && p.options.fullscreen => {
                Some("spark-grimoire-settings-changed.png")
            }
            2 if p.town.magic_menu && p.town.hero.level() < 5 => Some("spark-grimoire-locked.png"),
            3 if p.town.hero.level() == 5 && p.town.hero.school.is_none() => {
                Some("spark-grimoire-schools.png")
            }
            4 if p.town.hero.slots[0] == Some(30) => Some("spark-grimoire-book.png"),
            5 if p.town.academy_menu => Some("spark-grimoire-lessons.png"),
            6 if p.run.trial == Some(7) && p.run.spell_cooldown[0] > 0 => {
                Some("spark-grimoire-cast.png")
            }
            7 if p.run.mode == Mode::Won && p.town.academy.mastery() == 1 => {
                Some("spark-grimoire-passed.png")
            }
            8 if p.home => Some("spark-grimoire-reward.png"),
            9 => {
                let mut restored =
                    sparkshaft::academy::MageProgress::decode(&p.town.academy.encode()).unwrap();
                assert_eq!(restored.mastery(), 1);
                assert!(!restored.claim(0));
                assert_eq!(p.town.hero.school, Some(1));
                println!(
                    "Settings adjusted, grimoire locked until 5, school and spell prepared, actual cast and lesson win, one-time reward verified."
                );
                exit.write(AppExit::Success);
                return;
            }
            _ => None,
        };
        if let Some(name) = shot {
            p.stage += 1;
            p.hold = 12;
            p.shot = Some(name);
            return;
        }
        let keys = match p.stage {
            0 => {
                p.settings_open = true;
                continue;
            }
            1 => {
                p.settings_selected = 0;
                settings_keys(&mut p.options, &mut p.settings_selected, 0, 1, false);
                p.settings_selected = 2;
                settings_keys(&mut p.options, &mut p.settings_selected, 0, 0, true);
                p.settings_selected = 3;
                settings_keys(&mut p.options, &mut p.settings_selected, 0, 0, true);
                assert_eq!(
                    sparkshaft::options::Options::decode(&p.options.encode()),
                    Some(p.options)
                );
                continue;
            }
            2 => {
                p.settings_open = false;
                TownKeys {
                    magic: true,
                    ..default()
                }
            }
            3 => {
                // Capture a known level-5 profile via the actual receipt functions.
                for n in 1..=9 {
                    p.town.hero.award_campaign(n, false, false);
                }
                p.town.hero.award_contract(0);
                continue;
            }
            4 => {
                if p.town.hero.school.is_none() && p.town.magic_selected != 1 {
                    TownKeys {
                        select: Some(1),
                        enter: true,
                        ..default()
                    }
                } else {
                    TownKeys {
                        enter: true,
                        ..default()
                    }
                }
            }
            5 if p.town.magic_menu => TownKeys {
                back: true,
                ..default()
            },
            5 if p.town.dialog == Some(8) => TownKeys {
                blueprints: true,
                ..default()
            },
            5 => town_toward(&p.town, 8),
            6 if p.home => TownKeys {
                select: Some(0),
                enter: true,
                ..default()
            },
            6 => {
                p.run.step(Input {
                    spell: Some(0),
                    ..default()
                });
                continue;
            }
            7 => {
                let prev = p.run.mode;
                let mut k = crate::delve_bot::autopilot(&p.run, p.frame);
                if p.run.spell_cooldown[0] == 0 && p.frame % 19 == 0 {
                    k.spell = Some(0);
                }
                p.run.step(k);
                reward_after_tick(p, prev);
                continue;
            }
            8 => {
                home(p, Some("УРОК ЗАЧТЁН. МАСТЕРСТВО ВЫРОСЛО."));
                continue;
            }
            _ => TownKeys::default(),
        };
        let act = p.town.step(keys);
        apply_town(p, act);
    }
}

fn smoke_descent(p: &mut ArenaPlay, exit: &mut MessageWriter<AppExit>) {
    if p.hold > 0 {
        p.hold -= 1;
        return;
    }
    if p.frame == 0 {
        // Begin at a supplied campaign checkpoint, then finish the actual fight.
        // No victory or relic state is injected.
        let mut b = Build::default();
        for n in 1..=34 {
            if let Some(chip) = b.offers(n, 0)[0] {
                b.take(chip, n);
            }
        }
        let mut run = Run::from_checkpoint(47, 0, b, 6).unwrap();
        run.spells_unlocked = 31;
        p.run = run;
    }
    for _ in 0..15 {
        p.frame += 1;
        assert!(
            p.frame < 16000,
            "Descent smoke stalled at {} / {:?}",
            p.run.endless_floor,
            p.run.mode
        );
        let shot = match p.stage {
            0 if p.run.mode == Mode::Won && p.town.descent.unlocked => {
                Some("spark-descent-finale.png")
            }
            1 if p.run.endless_floor == 1 && p.run.mode == Mode::Fight => {
                Some("spark-descent-floor.png")
            }
            2 if p.run.endless_floor == 6
                && p.run.enemies.iter().any(|e| e.kind == 55 && e.windup > 0) =>
            {
                Some("spark-descent-boss.png")
            }
            3 if p.run.endless_floor >= 7 => {
                let mut restored =
                    sparkshaft::endless::EndlessProfile::decode(&p.town.descent.encode()).unwrap();
                assert!(restored.unlocked && restored.best >= 6);
                assert!(!restored.record(2));
                println!(
                    "Descent render: actual final fight, postgame unlock, six replayed floors plus first guardian, preserved high score."
                );
                exit.write(AppExit::Success);
                return;
            }
            _ => None,
        };
        if let Some(f) = shot {
            p.stage += 1;
            p.hold = 12;
            p.shot = Some(f);
            return;
        }
        if p.stage == 1 && p.run.mode == Mode::Won {
            p.run.start_endless();
        } else {
            let prev = p.run.mode;
            p.run.step(crate::delve_bot::autopilot(&p.run, p.frame));
            reward_after_tick(p, prev);
        }
    }
}

// This shares the integration harness's legal Input-only controls.
fn smoke(p: &mut ArenaPlay, exit: &mut MessageWriter<AppExit>) {
    if p.hold > 0 {
        p.hold -= 1;
        return;
    }
    for _ in 0..12 {
        p.frame += 1;
        assert!(
            p.frame <= 7200 && p.run.mode != Mode::Dead,
            "Arena render stalled at {:?}, room {}, capture stage {}",
            p.run.mode,
            p.run.room + 1,
            p.stage
        );
        let now = p.run.mode;
        let (want, file) = match p.stage {
            0 => (now == Mode::Title, "spark-arena-title.png"),
            1 => (
                now == Mode::Fight && p.run.shots.iter().any(|s| !s.hostile),
                "spark-arena-combat.png",
            ),
            2 => (now == Mode::Reward, "spark-arena-draft.png"),
            3 => (now == Mode::Fork, "spark-arena-fork.png"),
            4 => (
                now == Mode::Transit && p.run.transit > 7 && p.run.transit < 19,
                "spark-arena-transit.png",
            ),
            5 => (
                now == Mode::Fight && p.run.room == 1,
                "spark-arena-arrival.png",
            ),
            6 => (
                now == Mode::Fork
                    && p.run.room >= 1
                    && p.run.build.owned.iter().filter(|b| **b).count() >= 2,
                "spark-arena-stacked.png",
            ),
            7 => (
                p.run.bench_ui && p.run.fusion.remaining() == 3,
                "spark-arena-forge.png",
            ),
            8 => (p.run.bench_burst == 46, "spark-arena-charge.png"),
            9 => (p.run.bench_burst == 25, "spark-arena-burst.png"),
            10 => (
                p.run.bench_ui && p.run.craft_count == 3 && p.run.bench_burst == 0,
                "spark-arena-wreck.png",
            ),
            11 => (
                now == Mode::Fight && p.run.spell_cooldown[0] > 0 && p.run.attack_count > 0,
                "spark-arena-spell.png",
            ),
            12 => (now == Mode::Pause, "spark-arena-pause.png"),
            _ => {
                println!(
                    "Forge render: elite clear, invalid craft free, three successful fusions, charge and blue burst, carried blend and spell, pause."
                );
                exit.write(AppExit::Success);
                return;
            }
        };
        if want {
            p.stage += 1;
            p.hold = 12;
            p.shot = Some(file);
            return;
        }
        let i = if p.stage == 12 {
            Input {
                escape: true,
                ..default()
            }
        } else if (7..=10).contains(&p.stage) {
            if !p.run.bench_ui {
                Input {
                    forge: true,
                    ..default()
                }
            } else if p.run.bench_burst > 0 {
                Input::default()
            } else {
                let active = p.run.active_gun().unwrap();
                let step = match (
                    p.run.craft_count,
                    p.run.bench_notice,
                    p.run.fusion.reserve(),
                ) {
                    (0, 0, _) => Some(3), // Invalid: room 2 does not award SpellSpark.
                    (0, 2, _) => {
                        assert_eq!(p.run.fusion.remaining(), 3);
                        Some(0)
                    }
                    (1, _, _) => {
                        assert_eq!(active.patterns, 3);
                        Some(1)
                    }
                    (2, _, Some(_)) => Some(4), // Retrieve a donor without charging the bench.
                    (2, _, None) => {
                        assert_eq!(p.run.fusion.remaining(), 1);
                        Some(0)
                    }
                    _ => None,
                };
                Input {
                    select: step,
                    confirm: step.is_some(),
                    ..default()
                }
            }
        } else if p.stage == 11 && p.run.bench_ui {
            assert_eq!(p.run.active_gun().unwrap().patterns, 7);
            assert_eq!(p.run.active_gun().unwrap().relics, 1);
            Input {
                forge: true,
                ..default()
            }
        } else if p.stage == 11 && now == Mode::Fight {
            assert_ne!(p.run.spells_unlocked & 1, 0);
            Input {
                spell: Some(0),
                fire: true,
                ..default()
            }
        } else if now == Mode::Fork && p.run.room == 0 {
            Input {
                select: Some(1),
                confirm: true,
                ..default()
            }
        } else {
            crate::delve_bot::autopilot(&p.run, p.frame)
        };
        p.run.step(i);
    }
}

fn compose(
    mut cmd: Commands,
    p: Res<ArenaPlay>,
    s: Res<Display>,
    mut images: ResMut<Assets<Image>>,
) {
    if let Some(mut img) = images.get_mut(&s.texture)
        && let Some(out) = img.data.as_mut()
    {
        use crate::steam_chrome::{Panel, decorate};
        let panel = if p.settings_open {
            crate::options_paint::paint(out, &p.options, p.settings_selected);
            Panel::Settings
        } else if p.home {
            town_paint::paint(out, &p.town);
            if p.town.magic_menu {
                Panel::Grimoire
            } else {
                Panel::Town
            }
        } else {
            delve_paint::paint_adjusted(out, &p.run, p.options.reduced);
            Panel::Arena
        };
        decorate(
            out,
            panel,
            if p.home { p.town.tick } else { p.run.tick },
            p.options.reduced,
        );
    }
    if let (Some(file), Some(target)) = (p.shot, &s.target) {
        cmd.spawn(Screenshot::image(target.clone()))
            .observe(save_to_disk(file));
    }
}

#[cfg(feature = "sound")]
#[derive(Component)]
struct Ambient(bool);
#[cfg(feature = "sound")]
#[derive(Component)]
struct FxVolume;
#[cfg(feature = "sound")]
fn sound(
    mut cmd: Commands,
    p: Res<ArenaPlay>,
    server: Res<AssetServer>,
    ambient: Query<(Entity, &Ambient)>,
    mut live: Query<
        (&mut bevy::audio::AudioSink, Has<Ambient>),
        Or<(With<Ambient>, With<FxVolume>)>,
    >,
) {
    use bevy::audio::{AudioPlayer, AudioSinkPlayback, PlaybackSettings, Volume};
    if p.smoke {
        return;
    }
    let music = if p.muted {
        0.0
    } else {
        f32::from(p.options.music) / 100.
    };
    let fx = if p.muted {
        0.0
    } else {
        f32::from(p.options.effects) / 100.
    };
    for (mut sink, is_music) in &mut live {
        let volume = Volume::Linear(if is_music { music } else { fx });
        if sink.volume() != volume {
            sink.set_volume(volume);
        }
    }
    let mut has_track = false;
    for (e, a) in &ambient {
        if a.0 == p.home {
            has_track = true;
        } else {
            cmd.entity(e).despawn();
        }
    }
    if !has_track {
        cmd.spawn((
            Ambient(p.home),
            AudioPlayer::new(server.load(if p.home {
                "audio/town-loop.wav"
            } else {
                "audio/music.wav"
            })),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(music)),
        ));
    }
    if fx <= 0. {
        return;
    }
    for s in p.cues.iter().take(7) {
        cmd.spawn((
            FxVolume,
            AudioPlayer::new(server.load(format!("audio/{s}.wav"))),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(fx)),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_inputs_change_each_actual_option_and_reset() {
        let mut opts = sparkshaft::options::Options::default();
        let initial = opts;
        let mut row = 0;
        assert!(settings_keys(&mut opts, &mut row, 0, -1, false));
        assert_eq!(opts.music, 20);
        assert!(settings_keys(&mut opts, &mut row, 1, 1, false));
        assert_eq!(opts.effects, 56);
        assert!(settings_keys(&mut opts, &mut row, 1, 0, true));
        assert_eq!(
            window_mode(opts.fullscreen),
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        );
        assert!(settings_keys(&mut opts, &mut row, 1, 0, true));
        assert!(opts.reduced);
        assert_eq!(
            sparkshaft::options::Options::decode(&opts.encode()),
            Some(opts)
        );
        assert!(settings_keys(&mut opts, &mut row, 1, 0, true));
        assert!(!opts.auto_aim);
        assert!(settings_keys(&mut opts, &mut row, 1, 0, true));
        assert_eq!(opts, initial);
        assert_eq!(window_mode(opts.fullscreen), WindowMode::Windowed);
    }

    #[test]
    fn arena_checkpoint_roundtrips_and_rejects_bad_data() {
        let mut b = Build::default();
        for n in 1..=4 {
            let chip = b.offers(n, 1)[0].unwrap();
            assert!(b.take(chip, n));
        }
        let mut r = Run::from_checkpoint(4, 1, b, 5).unwrap();
        r.weapon = 1;
        r.gun_ids[1] = 7;
        r.spells_unlocked = 1;
        let s = checkpoint(&r);
        let read = decode_checkpoint(&s).unwrap();
        assert_eq!(
            (
                read.room,
                read.route,
                read.hp,
                read.weapon,
                read.spells_unlocked
            ),
            (4, 1, 5, 1, 1)
        );
        assert_eq!(read.build.owned, r.build.owned);
        assert_eq!(read.gun_ids, r.gun_ids);
        assert!(decode_checkpoint(&s.replacen("4 1 5 1 1", "4 1 5 3 1", 1)).is_none());
        assert!(decode_checkpoint(&s.replacen("4 1 5 1 1", "47 1 5 2 32", 1)).is_none());
        assert!(decode_checkpoint("sparkshaft-v2 1 4 legacy").is_none());
    }
}
