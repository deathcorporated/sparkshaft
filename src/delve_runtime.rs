// SPDX-License-Identifier: GPL-3.0-only
use crate::delve_paint;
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
    delve::{Input, Mode, Run},
    delve_build::Build,
};
use std::path::PathBuf;
use std::time::Duration;

#[derive(Resource)]
struct ArenaPlay {
    run: Run,
    file: Option<PathBuf>,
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

fn decode_checkpoint(src: &str) -> Option<Run> {
    use sparkshaft::delve_build::RANKS;
    if src.len() > 1024 {
        return None;
    }
    let mut parts = src.split_whitespace();
    let v2 = match parts.next()? {
        "sparkshaft-arena-1" => false,
        "sparkshaft-arena-2" => true,
        _ => return None,
    };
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
        "sparkshaft-arena-2 {} {} {} {} {} {} {} {}\n",
        run.room,
        run.route,
        run.hp,
        run.weapon,
        run.spells_unlocked,
        bits,
        run.fusion.encode(),
        u8::from(run.mode == Mode::Fork)
    )
}

pub fn run(args: &[String]) {
    if args.iter().any(|a| a == "--help") {
        println!(
            "Искрошахта · Подземные узлы\nWASD движение | стрелки прицел | J огонь | Space рывок | Tab/R оружие | Q E 1 2 3 способности\nEnter продолжить | N новая смена | 1–3 выбор в меню | Esc пауза | M звук | F верстак где доступен\n--classic: платформенный режим 0.2 | --arena-render-smoke: автопрогон арен"
        );
        return;
    }
    let smoke = args.iter().any(|a| a == "--arena-render-smoke");
    let file = if smoke {
        None
    } else {
        super::save_path().map(|p| p.with_file_name("arena-checkpoint-v2.txt"))
    };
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
) {
    p.shot = None;
    p.cues.clear();
    if p.smoke {
        smoke(&mut p, &mut exit);
        return;
    }
    use KeyCode::*;
    let enter = keys.any_just_pressed([Enter, NumpadEnter]);
    if p.run.mode == Mode::Title {
        if keys.just_pressed(Escape) {
            exit.write(AppExit::Success);
            return;
        }
        if enter
            && let Some(run) = p.file.as_deref().and_then(|path| {
                load_checkpoint(path).or_else(|| {
                    if path.exists() {
                        None
                    } else {
                        load_checkpoint(&path.with_file_name("arena-checkpoint-v1.txt"))
                    }
                })
            })
        {
            p.run = run;
            return;
        }
    }
    if keys.just_pressed(KeyM) {
        p.muted = !p.muted;
    }
    p.pulse.confirm |= enter || (p.run.mode == Mode::Title && keys.just_pressed(KeyN));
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
    } else if let Some(i) = [Digit1, Digit2, Digit3, Digit4, Digit5]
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
        p.run.step(i);
        if p.run.hp < old_hp {
            p.cues.push("forge-hit");
        }
        if old_dodge == 0 && p.run.dodge > 0 {
            p.cues.push("forge-dash");
        }
        if p.run.attack_count != old_fire {
            let cue = ["forge-impulse", "forge-fan", "forge-drill"][p.run.weapon.min(2)];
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
    if (p.run.room != previous_room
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
    if p.run.mode == Mode::Fork
        && p.run.bench_ui
        && (p.run.craft_count, p.run.fusion.reserve()) != previous_forge
        && let Some(file) = &p.file
        && let Err(err) = super::save_to(file, &checkpoint(&p.run))
    {
        warn!("Could not save forged equipment: {err}");
    }
    if p.run.mode == Mode::Won
        && previous_mode != Mode::Won
        && let Some(file) = &p.file
        && let Err(err) = std::fs::remove_file(file)
        && err.kind() != std::io::ErrorKind::NotFound
    {
        warn!("Could not close arena checkpoint: {err}");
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
        delve_paint::paint(out, &p.run);
    }
    if let (Some(file), Some(target)) = (p.shot, &s.target) {
        cmd.spawn(Screenshot::image(target.clone()))
            .observe(save_to_disk(file));
    }
}

#[cfg(feature = "sound")]
#[derive(Component)]
struct Ambient;
#[cfg(feature = "sound")]
fn sound(
    mut cmd: Commands,
    p: Res<ArenaPlay>,
    server: Res<AssetServer>,
    ambient: Query<Entity, With<Ambient>>,
) {
    use bevy::audio::{AudioPlayer, PlaybackSettings, Volume};
    if p.smoke {
        return;
    }
    if p.muted {
        for e in &ambient {
            cmd.entity(e).despawn();
        }
        return;
    }
    if ambient.is_empty() {
        cmd.spawn((
            Ambient,
            AudioPlayer::new(server.load("audio/music.wav")),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(0.30)),
        ));
    }
    for s in p.cues.iter().take(7) {
        cmd.spawn((
            AudioPlayer::new(server.load(format!("audio/{s}.wav"))),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.46)),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arena_checkpoint_roundtrips_and_rejects_bad_data() {
        let mut b = Build::default();
        for n in 1..=4 {
            let chip = b.offers(n, 1)[0].unwrap();
            assert!(b.take(chip, n));
        }
        let mut r = Run::from_checkpoint(4, 1, b, 5).unwrap();
        r.weapon = 1;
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
        assert!(decode_checkpoint(&s.replacen("4 1 5 1 1", "4 1 5 3 1", 1)).is_none());
        assert!(decode_checkpoint(&s.replacen("4 1 5 1 1", "47 1 5 2 32", 1)).is_none());
        assert!(decode_checkpoint("sparkshaft-v2 1 4 legacy").is_none());
    }
}
