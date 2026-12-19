// SPDX-License-Identifier: GPL-3.0-only
//! A Windows-only, skippable Blender clip rendered in the actual game window.
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use std::{
    io::{Cursor, Read},
    ops::Range,
    path::Path,
    time::{Duration, Instant},
};

const WIDTH: u16 = 640;
const HEIGHT: u16 = 360;
const RGB_BYTES: usize = WIDTH as usize * HEIGHT as usize * 3;
const LIMIT: usize = 32 * 1024 * 1024;

#[derive(Resource)]
pub(super) struct Intro {
    stream: Vec<u8>,
    frames: Vec<Range<usize>>,
    fps: u16,
    entered: Instant,
    started: Option<Instant>,
    drawn: Option<usize>,
    texture: Option<Handle<Image>>,
    surface: Option<Entity>,
    #[cfg(feature = "sound")]
    sound: Option<Entity>,
    #[cfg(feature = "sound")]
    volume: f32,
}

fn index(stream: &[u8]) -> Option<(u16, Vec<Range<usize>>)> {
    if stream.get(..8)? != b"SPARKVID" {
        return None;
    }
    let fps = u16::from_le_bytes(stream.get(8..10)?.try_into().ok()?);
    let count = u16::from_le_bytes(stream.get(10..12)?.try_into().ok()?) as usize;
    if !(12..=30).contains(&fps) || !(1..=usize::from(fps) * 12).contains(&count) {
        return None;
    }
    let mut frames = Vec::with_capacity(count);
    let mut offset = 12usize;
    for _ in 0..count {
        let start = offset.checked_add(4)?;
        let len = u32::from_le_bytes(stream.get(offset..start)?.try_into().ok()?) as usize;
        if !(4..=256 * 1024).contains(&len) {
            return None;
        }
        let end = start.checked_add(len)?;
        stream.get(start..end)?;
        frames.push(start..end);
        offset = end;
    }
    (offset == stream.len()).then_some((fps, frames))
}

impl Intro {
    pub(super) fn open(assets: &Path, _volume: f32) -> Option<Self> {
        let file = std::fs::File::open(assets.join("intro/film.svf")).ok()?;
        let mut stream = Vec::new();
        file.take((LIMIT + 1) as u64).read_to_end(&mut stream).ok()?;
        if stream.len() > LIMIT {
            return None;
        }
        let (fps, frames) = index(&stream)?;
        Some(Self {
            stream,
            frames,
            fps,
            entered: Instant::now(),
            started: None,
            drawn: None,
            texture: None,
            surface: None,
            #[cfg(feature = "sound")]
            sound: None,
            #[cfg(feature = "sound")]
            volume: if assets.join("intro/sound.wav").is_file() { _volume } else { 0.0 },
        })
    }

    fn decode(&self, n: usize) -> Option<Vec<u8>> {
        let frame = self.stream.get(self.frames.get(n)?.clone())?;
        let mut decoder = jpeg_decoder::Decoder::new(Cursor::new(frame));
        decoder.set_max_decoding_buffer_size(RGB_BYTES);
        decoder.read_info().ok()?;
        let info = decoder.info()?;
        if (info.width, info.height, info.pixel_format)
            != (WIDTH, HEIGHT, jpeg_decoder::PixelFormat::RGB24)
        {
            return None;
        }
        let rgb = decoder.decode().ok()?;
        if rgb.len() != RGB_BYTES {
            return None;
        }
        let mut rgba = Vec::with_capacity(RGB_BYTES / 3 * 4);
        for c in rgb.chunks_exact(3) {
            rgba.extend_from_slice(&[c[0], c[1], c[2], 255]);
        }
        Some(rgba)
    }

    fn finish(&mut self, commands: &mut Commands) {
        if let Some(entity) = self.surface.take() {
            commands.entity(entity).despawn();
        }
        #[cfg(feature = "sound")]
        if let Some(entity) = self.sound.take() {
            commands.entity(entity).despawn();
        }
        commands.remove_resource::<Self>();
    }
}

pub(super) fn play(
    mut commands: Commands,
    intro: Option<ResMut<Intro>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut images: ResMut<Assets<Image>>,
    #[cfg(feature = "sound")] server: Res<AssetServer>,
) {
    let Some(mut intro) = intro else { return };
    let now = Instant::now();
    if [KeyCode::Escape, KeyCode::Enter, KeyCode::Space]
        .into_iter()
        .any(|k| keys.just_pressed(k))
    {
        intro.finish(&mut commands);
        return;
    }
    // Give the first gameplay window a few frames to come up before sound.
    if intro.started.is_none() && intro.entered.elapsed() < Duration::from_millis(250) {
        return;
    }
    let n = intro.started.map_or(0, |t| {
        (now.saturating_duration_since(t).as_secs_f64() * f64::from(intro.fps)) as usize
    });
    if n >= intro.frames.len() {
        intro.finish(&mut commands);
        return;
    }
    if intro.drawn == Some(n) {
        return;
    }
    let Some(pixels) = intro.decode(n) else {
        intro.finish(&mut commands);
        return;
    };
    if let Some(texture) = &intro.texture {
        if let Some(mut image) = images.get_mut(texture) {
            image.data = Some(pixels);
        }
    } else {
        let texture = images.add(Image::new(
            Extent3d {
                width: WIDTH.into(),
                height: HEIGHT.into(),
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            pixels,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        ));
        let surface = commands
            .spawn((
                Sprite {
                    custom_size: Some(Vec2::new(384., 216.)),
                    ..Sprite::from_image(texture.clone())
                },
                Transform::from_xyz(0., 0., 10.),
            ))
            .id();
        intro.surface = Some(surface);
        intro.texture = Some(texture);
        intro.started = Some(Instant::now());
        #[cfg(feature = "sound")]
        if intro.volume > 0. {
            use bevy::audio::{AudioPlayer, PlaybackSettings, Volume};
            intro.sound = Some(
                commands
                    .spawn((
                        AudioPlayer::new(server.load("intro/sound.wav")),
                        PlaybackSettings::ONCE.with_volume(Volume::Linear(intro.volume)),
                    ))
                    .id(),
            );
        }
    }
    intro.drawn = Some(n);
}
