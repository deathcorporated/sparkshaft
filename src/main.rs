use sparkshaft::delve;
mod arena_bag_paint;
mod bestiary_paint;
mod case_toast;
mod controls;
mod controls_paint;
#[path = "../tools/delve-bot.rs"]
mod delve_bot;
mod delve_paint;
mod delve_runtime;
mod extra_guardians_paint;
mod feedback_menu;
mod field_guide;
mod font;
mod forge_bench_art;
mod forge_visual;
mod grimoire_paint;
mod guardian_programs_paint;
mod guardian_trials_paint;
mod guardian_wave_b_paint;
mod guardian_wave_c_paint;
mod gun_texture;
mod hi_actors;
mod hi_canvas;
mod hi_environment;
#[cfg(test)]
mod inventory_art_audit;
mod inventory_icons;
mod melee_paint;
mod options_paint;
mod paint;
mod pixel;
mod save_slots;
mod slot_grid;
mod steam_chrome;
mod story_act_paint;
mod story_portrait_art;
mod supercraft_wave_a_paint;
mod supercraft_wave_b_paint;
mod town_paint;
mod town_runtime;
mod ui_icons;
use bevy::{
    app::ScheduleRunnerPlugin,
    asset::{AssetPlugin, RenderAssetUsages},
    camera::{RenderTarget, ScalingMode},
    prelude::*,
    render::{
        render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages},
        view::screenshot::{Screenshot, save_to_disk},
    },
    window::{ExitCondition, WindowResolution},
    winit::WinitPlugin,
};
use sparkshaft::{
    campaign::Profile,
    game::{Game, Keys, Mode, Save},
};
use std::{path::PathBuf, time::Duration};

#[derive(Resource)]
struct Play {
    g: Game,
    tick: u32,
    stage: u8,
    stamp: u32,
    smoke: bool,
    path: Option<PathBuf>,
    profile_path: Option<PathBuf>,
}
#[derive(Resource)]
struct Screen {
    art: paint::ArtCache,
    texture: Handle<Image>,
    target: Option<Handle<Image>>,
}

fn data_root() -> Option<PathBuf> {
    #[cfg(windows)]
    let dir = std::env::var_os("LOCALAPPDATA")
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("USERPROFILE")
                .filter(|p| !p.is_empty())
                .map(|p| PathBuf::from(p).join("AppData").join("Local"))
        })?;
    #[cfg(not(windows))]
    let dir = std::env::var_os("XDG_DATA_HOME")
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .filter(|p| !p.is_empty())
                .map(|p| PathBuf::from(p).join(".local/share"))
        })?;
    Some(dir.join("sparkshaft"))
}
fn save_to(path: &std::path::Path, s: &str) -> std::io::Result<()> {
    use std::{fs, io::Write};
    let parent = path.parent().unwrap_or_else(|| std::path::Path::new("."));
    fs::create_dir_all(parent)?;
    let tmp = path.with_extension(format!("tmp-{}", std::process::id()));
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)?;
    let ok = f.write_all(s.as_bytes()).and_then(|_| f.sync_all());
    drop(f);
    let ok = ok.and_then(|_| fs::rename(&tmp, path));
    if ok.is_err() {
        let _ = fs::remove_file(tmp);
    }
    ok
}
fn load_classic(
    base: Option<&std::path::Path>,
) -> std::io::Result<(Option<PathBuf>, Option<Save>, Profile)> {
    let path = base
        .map(save_slots::active)
        .transpose()?
        .map(|d| d.join(save_slots::CLASSIC));
    let save = path.as_ref().and_then(|p| {
        let src = match std::fs::read_to_string(p) {
            Ok(raw) => Some(raw),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                std::fs::read_to_string(p.with_file_name("checkpoint-v1.txt")).ok()
            }
            _ => None,
        };
        src.and_then(|s| Save::decode(&s))
    });
    let profile_path = path.as_ref().map(|p| p.with_file_name("profile-v1.txt"));
    let profile = profile_path
        .as_ref()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| Profile::decode(&s))
        .unwrap_or_default();
    Ok((path, save, profile))
}
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if !args
        .iter()
        .any(|a| a == "--classic" || a == "--render-smoke")
    {
        return delve_runtime::run(&args);
    }
    let smoke = std::env::args().any(|a| a == "--render-smoke");
    if std::env::args().any(|a| a == "--help") {
        println!(
            "Искрошахта  /  SPACE прыжок  J огонь  Q/E оружие  SHIFT рывок  M звук.\n--render-smoke: автопроверка игрового маршрута и рендера."
        );
        return;
    }
    let wd = std::env::current_dir().unwrap_or_default();
    let candidate = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("assets")));
    let assets = candidate
        .filter(|p| p.join("audio").is_dir())
        .unwrap_or_else(|| wd.join("assets"));
    let base = data_root().filter(|_| !smoke);
    let (path, save, profile) = load_classic(base.as_deref()).unwrap_or_else(|e| {
        eprintln!("Не удалось прочитать активный профиль: {e}");
        std::process::exit(1);
    });
    let profile_path = path.as_ref().map(|p| p.with_file_name("profile-v1.txt"));
    let mut game = Game::new(save);
    game.import_profile(profile);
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
                    title: "Искрошахта / Искры вместо таблиц".into(),
                    resolution: WindowResolution::new(1152, 648),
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
                1. / 60.,
            )));
    } else {
        app.add_plugins(plugins);
        app.add_systems(Update, delve_runtime::choose_pixel_window);
    }
    app.insert_resource(Play {
        g: game,
        tick: 0,
        stage: 0,
        stamp: 0,
        smoke,
        path,
        profile_path,
    })
    .add_systems(Startup, setup)
    .add_systems(Update, (tick, compose).chain());
    #[cfg(feature = "sound")]
    app.add_systems(Update, audio.after(tick));
    app.run();
}
fn setup(mut cmd: Commands, mut images: ResMut<Assets<Image>>, play: Res<Play>) {
    let texture = images.add(Image::new_fill(
        Extent3d {
            width: hi_canvas::WIDTH as u32,
            height: hi_canvas::HEIGHT as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0, 0, 0, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    ));
    cmd.spawn(Sprite {
        image: texture.clone(),
        custom_size: Some(Vec2::new(384., 216.)),
        ..default()
    });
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
        let mut i = Image::new_target_texture(
            hi_canvas::WIDTH as u32,
            hi_canvas::HEIGHT as u32,
            TextureFormat::Rgba8UnormSrgb,
            None,
        );
        i.texture_descriptor.usage |= TextureUsages::COPY_SRC;
        let h = images.add(i);
        cmd.entity(camera)
            .insert(RenderTarget::Image(h.clone().into()));
        Some(h)
    } else {
        None
    };
    cmd.insert_resource(Screen {
        art: paint::ArtCache::new(),
        texture,
        target,
    });
}
fn keymap(k: &ButtonInput<KeyCode>) -> Keys {
    use KeyCode::*;
    let a = k.any_pressed([ArrowLeft, KeyA]);
    let d = k.any_pressed([ArrowRight, KeyD]);
    let u = k.any_pressed([ArrowUp, KeyW]);
    let b = k.any_pressed([ArrowDown, KeyS]);
    let m = k.any_just_pressed([ArrowUp, KeyW, ArrowLeft, KeyA]) as i8;
    let n = k.any_just_pressed([ArrowDown, KeyS, ArrowRight, KeyD, Tab]) as i8;
    Keys {
        dir: d as i8 - a as i8,
        up: u,
        down: b,
        jump: k.any_just_pressed([Space, KeyZ, KeyK]),
        jump_hold: k.any_pressed([Space, KeyZ, KeyK]),
        fire: k.any_pressed([KeyJ, KeyX, ControlLeft]),
        dash: k.any_just_pressed([ShiftLeft, ShiftRight, KeyC]),
        next: k.any_just_pressed([KeyE, KeyL]) as i8 - k.any_just_pressed([KeyQ, KeyI]) as i8,
        accept: k.any_just_pressed([Enter, NumpadEnter, Space]),
        back: k.just_pressed(Escape),
        select: [Digit1, Digit2, Digit3]
            .into_iter()
            .position(|key| k.just_pressed(key)),
        menu: n - m,
        mute: k.just_pressed(KeyM),
    }
}
fn tick(
    mut p: ResMut<Play>,
    t: Res<Time>,
    k: Res<ButtonInput<KeyCode>>,
    mut done: MessageWriter<AppExit>,
) {
    p.tick += 1;
    let n = p.tick;
    if p.smoke {
        if n > 570 {
            panic!("render smoke stalled at {:?}, stage {}", p.g.mode, p.stage)
        }
        let progress = match p.stage {
            0 if n >= 30 => Some(1),
            1 if p.g.mode == Mode::Reward => Some(2),
            2 if n - p.stamp >= 34 => Some(3),
            3 if p.g.mode == Mode::Fork => Some(4),
            4 if n - p.stamp >= 35 => Some(5),
            5 if p.g.mode == Mode::Play && p.g.ix == 1 => Some(6),
            6 if n - p.stamp >= 42 => Some(7),
            7 if n - p.stamp >= 25 => Some(8),
            8 if n - p.stamp >= 25 => {
                assert_eq!(p.g.mode, Mode::Play);
                assert_eq!(p.g.route, 2);
                assert!(p.g.mods[0][0].is_some());
                println!(
                    "Sparkshaft render smoke: first combat, module, three-way fork, cache route, shutter, room 2, jump, pause and resume."
                );
                done.write(AppExit::Success);
                return;
            }
            _ => None,
        };
        let transition = progress.is_some();
        if let Some(i) = progress {
            p.stage = i;
            p.stamp = n;
        }
        let keys = match p.stage {
            1 if transition => Keys {
                accept: true,
                ..default()
            },
            1 => Keys {
                dir: 1,
                fire: true,
                ..default()
            },
            3 if transition => Keys {
                accept: true,
                ..default()
            },
            3 => Keys {
                dir: 1,
                up: true,
                ..default()
            },
            5 if transition => Keys {
                select: Some(2),
                ..default()
            },
            6 => Keys {
                dir: 1,
                jump: n - p.stamp == 4,
                jump_hold: n - p.stamp > 3 && n - p.stamp < 28,
                fire: true,
                ..default()
            },
            7 | 8 if transition => Keys {
                back: true,
                ..default()
            },
            _ => Keys::default(),
        };
        p.g.step(1. / 60., keys);
    } else {
        if p.g.mode == Mode::Title && k.just_pressed(KeyCode::Escape) {
            done.write(AppExit::Success);
            return;
        }
        let mut keys = keymap(&k);
        let dt = t.delta_secs().min(0.05);
        let steps = ((dt * 120.).ceil() as usize).clamp(1, 6);
        let mut cues = Vec::new();
        for _ in 0..steps {
            p.g.step(dt / steps as f32, keys);
            cues.append(&mut p.g.cues);
            keys.jump = false;
            keys.dash = false;
            keys.next = 0;
            keys.accept = false;
            keys.back = false;
            keys.select = None;
            keys.menu = 0;
            keys.mute = false;
        }
        p.g.cues = cues;
        if p.g.write_save {
            p.g.write_save = false;
            if let Some(path) = &p.path
                && let Err(e) = save_to(path, &p.g.checkpoint.encode())
            {
                warn!("Could not save checkpoint: {e}");
            }
        }
        if p.g.write_profile {
            p.g.write_profile = false;
            if let Some(path) = &p.profile_path
                && let Err(e) = save_to(path, &p.g.profile().encode())
            {
                warn!("Could not save workshop profile: {e}");
            }
        }
    }
}
fn compose(mut cmd: Commands, p: Res<Play>, s: Res<Screen>, mut assets: ResMut<Assets<Image>>) {
    if let Some(mut i) = assets.get_mut(&s.texture)
        && let Some(data) = i.data.as_mut()
    {
        paint::draw(data, &p.g, &s.art);
    }
    if let Some(out) = &s.target {
        let d = p.tick - p.stamp;
        let file = match (p.stage, p.tick, d) {
            (0, 25, _) => Some("spark-title.png"),
            (1, _, 31) => Some("spark-combat.png"),
            (2, _, 18) => Some("spark-workbench.png"),
            (4, _, 18) => Some("spark-fork.png"),
            (5, _, 11) => Some("spark-transit.png"),
            (6, _, 20) => Some("spark-jump.png"),
            (7, _, 13) => Some("spark-pause.png"),
            _ => None,
        };
        if let Some(file) = file {
            cmd.spawn(Screenshot::image(out.clone()))
                .observe(save_to_disk(file));
        }
    }
}
#[cfg(feature = "sound")]
#[derive(Component)]
struct Track;
#[cfg(feature = "sound")]
fn audio(
    mut cmd: Commands,
    p: Res<Play>,
    server: Res<AssetServer>,
    tracks: Query<Entity, With<Track>>,
) {
    use bevy::audio::{AudioPlayer, PlaybackSettings, Volume};
    use sparkshaft::game::Cue;
    if p.smoke {
        return;
    }
    if p.g.muted {
        for e in &tracks {
            cmd.entity(e).despawn();
        }
        return;
    }
    if tracks.is_empty() {
        cmd.spawn((
            Track,
            AudioPlayer::new(server.load("audio/music.wav")),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(0.60)),
        ));
    }
    for cue in p.g.cues.iter().take(7) {
        let key = match cue {
            Cue::Jump => "jump",
            Cue::Dash => "dash",
            Cue::Shot(w) => [
                "shot0", "shot1", "shot2", "shot3", "shot4", "shot5", "shot6", "shot7", "shot8",
                "shot9", "shot10", "shot11",
            ][*w],
            Cue::Pop => "pop",
            Cue::Hit => "hit",
            Cue::Upgrade => "upgrade",
            Cue::Exit => "exit",
            Cue::Boss => "boss",
        };
        cmd.spawn((
            AudioPlayer::new(server.load(format!("audio/{key}.wav"))),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.53)),
        ));
    }
}
