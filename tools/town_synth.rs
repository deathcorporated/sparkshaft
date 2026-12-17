// SPDX-License-Identifier: GPL-3.0-only
//! Original town audio. Render: rustc --edition 2024 -O tools/town_synth.rs
//! Then run ./town_synth assets/audio from the repository root.
use std::{f64::consts::TAU, fs, io, path::Path};

const RATE: usize = 32_000;

fn hz(midi: i32) -> f64 {
    440.0 * 2f64.powf((midi as f64 - 69.) / 12.)
}

fn fade(at: f64, duration: f64, attack: f64, release: f64) -> f64 {
    let a = (at / attack).clamp(0., 1.);
    let r = ((duration - at) / release).clamp(0., 1.);
    let smooth = |v: f64| v * v * (3. - 2. * v);
    smooth(a) * smooth(r)
}

#[derive(Clone, Copy)]
enum Voice {
    Copper,
    Mallet,
    Pad,
    Tick,
}

fn add(buf: &mut [f64], start: f64, length: f64, midi: i32, level: f64, voice: Voice) {
    let start = (start * RATE as f64).round() as usize;
    let count = (length * RATE as f64).round() as usize;
    let pitch = hz(midi);
    let tau = TAU * pitch;
    let len = buf.len();
    let mut rand = 0xffb0d8a4u32 ^ start as u32;
    let mut filtered = 0.;
    for i in 0..count {
        let t = i as f64 / RATE as f64;
        let p = tau * t;
        let wave = match voice {
            Voice::Copper => {
                let body = p.sin() * (-t / 0.26).exp();
                let ring = (p * 2.37).sin() * (-t / 0.12).exp() * 0.21;
                let shimmer = (p * 3.03).sin() * (-t / 0.054).exp() * 0.11;
                (body + ring + shimmer) * fade(t, length, 0.009, 0.07)
            }
            Voice::Mallet => {
                let body = p.sin() * (-t / 0.27).exp();
                let over = (p * 2.0).sin() * (-t / 0.097).exp() * 0.32;
                (body + over) * fade(t, length, 0.012, 0.1)
            }
            Voice::Pad => {
                let phase = 0.09 * (TAU * 0.65 * t).sin();
                let timbre = (p + phase).sin() + 0.14 * (2. * p - 0.4).sin();
                timbre * fade(t, length, 0.48, 0.53)
            }
            Voice::Tick => {
                rand ^= rand << 13;
                rand ^= rand >> 17;
                rand ^= rand << 5;
                let noise = rand as f64 / (u32::MAX as f64) * 2. - 1.;
                filtered = 0.12 * noise + 0.88 * filtered;
                (0.32 * p.sin() + 0.68 * filtered)
                    * (-t / 0.032).exp()
                    * fade(t, length, 0.007, 0.03)
            }
        };
        buf[(start + i) % len] += level * wave;
    }
}

fn loop_audio() -> Vec<f64> {
    let beat = 0.825;
    let mut signal = vec![0.; (beat * 16. * RATE as f64).round() as usize];
    let length = signal.len() as f64;
    // Integer cycles only: the boiler bed has the same phase across the seam.
    for (i, sample) in signal.iter_mut().enumerate() {
        let p = TAU * i as f64 / length;
        let pulse = 0.8 + 0.2 * (p * 4.).cos();
        *sample = pulse * (0.014 * (p * 718.).sin() + 0.005 * (p * 1441.).sin());
    }
    for (bar, notes) in [
        [45, 52, 60, 67],
        [48, 55, 59, 64],
        [40, 55, 59, 62],
        [50, 57, 60, 64],
    ]
    .into_iter()
    .enumerate()
    {
        let base = bar as f64 * 4. * beat;
        add(&mut signal, base, 3.67, notes[0], 0.059, Voice::Pad);
        for (i, note) in notes[1..].iter().enumerate() {
            add(
                &mut signal,
                base + i as f64 * 0.105,
                3.62,
                *note,
                0.022,
                Voice::Pad,
            );
        }
        add(
            &mut signal,
            base + 0.1,
            0.67,
            notes[0] + 12,
            0.058,
            Voice::Mallet,
        );
        add(
            &mut signal,
            base + 2.4 * beat,
            0.49,
            notes[1],
            0.035,
            Voice::Mallet,
        );
        for j in [0.7, 2.7] {
            add(&mut signal, base + j * beat, 0.12, 62, 0.048, Voice::Tick);
        }
    }
    for (beat_pos, note, velocity) in [
        (1.0, 72, 0.100),
        (1.75, 76, 0.065),
        (3.23, 71, 0.073),
        (4.72, 67, 0.088),
        (5.7, 72, 0.079),
        (7.2, 76, 0.070),
        (8.85, 74, 0.087),
        (10.13, 71, 0.083),
        (11.4, 67, 0.064),
        (12.74, 69, 0.088),
        (13.7, 74, 0.077),
        (15.62, 76, 0.055),
    ] {
        add(
            &mut signal,
            beat_pos * beat,
            1.22,
            note,
            velocity,
            Voice::Copper,
        );
    }
    signal
}

fn effects() -> [(&'static str, Vec<f64>); 3] {
    let mut buy = vec![0.; RATE * 39 / 100];
    add(&mut buy, 0.0, 0.19, 85, 0.26, Voice::Copper);
    add(&mut buy, 0.066, 0.27, 91, 0.24, Voice::Copper);
    let mut win = vec![0.; RATE * 86 / 100];
    for (at, note, level) in [
        (0., 72, 0.26),
        (0.10, 76, 0.22),
        (0.20, 79, 0.21),
        (0.26, 84, 0.16),
    ] {
        add(&mut win, at, 0.59, note, level, Voice::Mallet);
    }
    add(&mut win, 0.19, 0.63, 60, 0.085, Voice::Pad);
    let mut talk = vec![0.; RATE * 16 / 100];
    add(&mut talk, 0., 0.15, 75, 0.17, Voice::Mallet);
    [
        ("town-buy.wav", buy),
        ("town-win.wav", win),
        ("town-talk.wav", talk),
    ]
}

fn write(path: &Path, samples: &[f64]) -> io::Result<()> {
    use std::io::Write;
    let max = samples.iter().fold(0f64, |peak, s| peak.max(s.abs()));
    assert!(max < 0.9, "{} peak {max:.3}", path.display());
    let mut out = io::BufWriter::new(fs::File::create(path)?);
    let bytes = (samples.len() * 2) as u32;
    out.write_all(b"RIFF")?;
    out.write_all(&(36 + bytes).to_le_bytes())?;
    out.write_all(b"WAVEfmt ")?;
    out.write_all(&16u32.to_le_bytes())?;
    out.write_all(&1u16.to_le_bytes())?; // PCM format
    out.write_all(&1u16.to_le_bytes())?; // mono
    out.write_all(&(RATE as u32).to_le_bytes())?;
    out.write_all(&(RATE as u32 * 2).to_le_bytes())?;
    out.write_all(&2u16.to_le_bytes())?;
    out.write_all(&16u16.to_le_bytes())?;
    out.write_all(b"data")?;
    out.write_all(&bytes.to_le_bytes())?;
    for sample in samples {
        out.write_all(&((sample * f64::from(i16::MAX)).round() as i16).to_le_bytes())?;
    }
    out.flush()?;
    println!(
        "{} {:.3}s peak {:.1} dBFS",
        path.display(),
        samples.len() as f64 / RATE as f64,
        20. * max.log10()
    );
    Ok(())
}

fn main() -> io::Result<()> {
    let dir = std::env::args_os()
        .nth(1)
        .unwrap_or_else(|| "assets/audio".into());
    let dir = Path::new(&dir);
    fs::create_dir_all(dir)?;
    let audio = loop_audio();
    let seam = (audio[0] - audio[audio.len() - 1]).abs();
    let typical = audio.windows(2).map(|p| (p[1] - p[0]).abs()).sum::<f64>() / audio.len() as f64;
    assert!(
        seam < typical * 4.0,
        "abrupt loop seam: {seam} vs {typical}"
    );
    println!("Loop boundary delta {seam:.6}; mean neighbouring-sample delta {typical:.6}");
    write(&dir.join("town-loop.wav"), &audio)?;
    for (name, samples) in effects() {
        assert_eq!(samples[0], 0.);
        assert_eq!(*samples.last().unwrap(), 0.);
        write(&dir.join(name), &samples)?;
    }
    Ok(())
}
