// SPDX-License-Identifier: GPL-3.0-only
//! Original stylized sounds for the forge preview. No imported waveform data.
//! rustc --edition 2024 tools/forge_synth.rs -O -o /tmp/forge-synth
//! /tmp/forge-synth assets/audio
use std::{env, f32::consts::TAU, fs, io, path::Path};

const SR: u32 = 48_000;
const LIMIT: f32 = 0.53;
type Voice = fn(f32, f32) -> f32;

fn curve(t: f32, span: f32, attack: f32, tail: f32) -> f32 {
    if !(0.0..span).contains(&t) {
        return 0.;
    }
    let a = (t / attack).clamp(0., 1.);
    let r = ((span - t) / tail).clamp(0., 1.);
    (a * a * (3. - 2. * a)) * (r * r * (3. - 2. * r))
}
fn sweep(t: f32, f: f32, slope: f32) -> f32 {
    (TAU * (f * t + 0.5 * slope * t * t)).sin()
}
fn puff(t: f32, n: f32, span: f32) -> f32 {
    n * curve(t, span, 0.004, span * 0.72) * (-t * 18.).exp()
}
fn ping(t: f32, f: f32, span: f32) -> f32 {
    curve(t, span, 0.005, span * 0.78)
        * (sweep(t, f, -24.) + 0.16 * sweep(t, 2.004 * f, -14.))
        * (-7. * t).exp()
}
fn impulse(t: f32, n: f32) -> f32 {
    let a = curve(t, 0.127, 0.0035, 0.099);
    a * (-10. * t).exp() * (0.73 * sweep(t, 382., -2100.) + 0.19 * sweep(t, 765., -4150.))
        + 0.11 * puff(t, n, 0.060)
}
fn fan(t: f32, n: f32) -> f32 {
    let mut x = 0.;
    for (i, start) in [0., 0.016, 0.030].into_iter().enumerate() {
        let q = t - start;
        let f = [520., 648., 785.][i];
        x += 0.42
            * curve(q, 0.112, 0.006, 0.090)
            * (-14. * q.max(0.)).exp()
            * (sweep(q, f, -2400.) + 0.14 * sweep(q, 2. * f, -4100.));
    }
    x + 0.10 * puff(t, n, 0.108)
}
fn drill(t: f32, n: f32) -> f32 {
    let a = curve(t, 0.178, 0.007, 0.120);
    let s = sweep(t, 33., -56.);
    a * (0.50 * sweep(t, 158., -535.) + 0.24 * sweep(t, 317., -1060.)) * (0.76 + 0.22 * s)
        + 0.12 * puff(t, n, 0.143)
        + 0.17 * ping(t - 0.064, 540., 0.100)
}
fn hit(t: f32, n: f32) -> f32 {
    0.69 * curve(t, 0.086, 0.0025, 0.072) * sweep(t, 192., -980.)
        + 0.34 * puff(t, n, 0.073)
        + 0.21 * ping(t - 0.009, 594., 0.085)
}
fn dash(t: f32, n: f32) -> f32 {
    let a = curve(t, 0.195, 0.025, 0.129);
    a * (0.48 * sweep(t, 163., 1190.) + 0.21 * sweep(t, 279., 1110.) + 0.24 * n)
}
fn cast(t: f32, n: f32) -> f32 {
    0.40 * ping(t, 426., 0.248)
        + 0.28 * ping(t - 0.041, 638., 0.278)
        + 0.21 * ping(t - 0.070, 859., 0.249)
        + 0.11 * puff(t, n, 0.170)
}
fn confirm(t: f32, n: f32) -> f32 {
    0.34 * ping(t, 440., 0.21)
        + 0.30 * ping(t - 0.045, 660., 0.22)
        + 0.28 * ping(t - 0.090, 880., 0.22)
        + 0.13 * puff(t, n, 0.060)
}
fn shatter(t: f32, n: f32) -> f32 {
    let fracture = 0.43 * puff(t, n, 0.156) + 0.20 * puff(t - 0.085, n, 0.15);
    let body = 0.37 * curve(t, 0.164, 0.004, 0.129) * sweep(t, 148., -590.);
    let ice = [
        (0.019, 593., 0.28, 0.36),
        (0.053, 841., 0.31, 0.25),
        (0.092, 1146., 0.27, 0.19),
        (0.148, 1393., 0.26, 0.13),
        (0.217, 1019., 0.32, 0.16),
        (0.268, 1550., 0.30, 0.10),
    ]
    .into_iter()
    .map(|(del, f, span, vol)| vol * ping(t - del, f, span))
    .sum::<f32>();
    body + fracture + ice
}

fn write(path: &Path, duration: f32, target: f32, voice: Voice) -> io::Result<()> {
    let size = (duration * SR as f32).round() as usize;
    let mut sig = Vec::<f32>::with_capacity(size);
    let mut seed = 0xb782_5f21u32;
    let (mut low, mut high, mut dc) = (0., 0., 0.);
    for i in 0..size {
        let t = i as f32 / SR as f32;
        // A soft filtered transient, independently generated for each sound.
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let r = ((seed >> 8) as f32 / 8_388_608.) - 1.;
        low += 0.058 * (r - low);
        high += 0.17 * (r - high);
        let x = voice(t, (high - low) * 2.3);
        dc += 0.0014 * (x - dc);
        sig.push((x - dc) * curve(t, duration - 0.002, 0.004, 0.018));
    }
    let peak = sig.iter().map(|s| s.abs()).fold(0., f32::max);
    assert!(peak > 0.01 && peak.is_finite());
    let gain = target.min(LIMIT) / peak;
    let bytes = (2 * size) as u32;
    let mut wav = Vec::with_capacity(bytes as usize + 44);
    wav.extend(b"RIFF");
    wav.extend((36 + bytes).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend(1u16.to_le_bytes()); // PCM
    wav.extend(1u16.to_le_bytes()); // mono
    wav.extend(SR.to_le_bytes());
    wav.extend((SR * 2).to_le_bytes());
    wav.extend(2u16.to_le_bytes());
    wav.extend(16u16.to_le_bytes());
    wav.extend(b"data");
    wav.extend(bytes.to_le_bytes());
    for x in sig {
        wav.extend(((x * gain * 32767.).round() as i16).to_le_bytes());
    }
    fs::write(path, wav)
}
fn main() -> io::Result<()> {
    let dir = env::args().nth(1).unwrap_or_else(|| "assets/audio".into());
    let dir = Path::new(&dir);
    fs::create_dir_all(dir)?;
    let sounds: [(&str, f32, f32, Voice); 8] = [
        ("impulse", 0.151, 0.38, impulse),
        ("fan", 0.164, 0.36, fan),
        ("drill", 0.199, 0.40, drill),
        ("hit", 0.117, 0.36, hit),
        ("dash", 0.221, 0.30, dash),
        ("cast", 0.353, 0.40, cast),
        ("confirm", 0.331, 0.39, confirm),
        ("shatter", 0.593, 0.51, shatter),
    ];
    for (tag, dur, gain, f) in sounds {
        write(&dir.join(format!("forge-{tag}.wav")), dur, gain, f)?;
    }
    Ok(())
}
