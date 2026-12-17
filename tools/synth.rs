// Original deterministic Sparkshaft sound kit. Run from the repository root.
use std::{fs, io::{self, Write}, f64::consts::TAU};
const SR: f64 = 22050.;
fn sin(phase: f64) -> f64 { (phase * TAU).sin() }
fn chip(p: f64) -> f64 { (sin(p) + 0.30*sin(3.*p) + 0.14*sin(5.*p) + 0.07*sin(7.*p))/1.51 }
fn note(n: i32) -> f64 { 440.*2f64.powf((n-69) as f64/12.) }
fn env(t: f64,d: f64) -> f64 { (t/0.004).min(1.) * (1.-t/d).max(0.).powf(1.7) }
fn noise(state: &mut u32) -> f64 {
    *state ^= *state << 13; *state ^= *state >> 17; *state ^= *state << 5;
    (*state as f64)/(u32::MAX as f64)*2.-1.
}
fn render(d: f64, mut func: impl FnMut(f64) -> f64) -> Vec<f64> {
    (0..(d*SR).round() as usize).map(|i| func(i as f64/SR)).collect()
}
fn sweep(d:f64, a:f64, b:f64, g:f64, grit:f64, seed:u32) -> Vec<f64> {
    let (mut r,mut lp) = (seed,0.);
    render(d, |t| {
        let n=noise(&mut r); lp+=0.19*(n-lp);
        let phase=a*t+(b-a)*t*t/(2.*d);
        g*env(t,d)*((1.-grit)*(0.79*chip(phase)+0.21*sin(phase*0.51)) + grit*lp*1.7)
    })
}
fn wav(name: &str, data: &[f64]) -> io::Result<()> {
    let mut f=io::BufWriter::new(fs::File::create(format!("assets/audio/{name}.wav"))?);
    let len=data.len() as u32*2;
    f.write_all(b"RIFF")?; f.write_all(&(36+len).to_le_bytes())?;
    f.write_all(b"WAVEfmt \x10\0\0\0\x01\0\x01\0")?;
    f.write_all(&(SR as u32).to_le_bytes())?;
    f.write_all(&((SR as u32)*2).to_le_bytes())?;
    f.write_all(b"\x02\0\x10\0data")?;
    f.write_all(&len.to_le_bytes())?;
    for &v in data { f.write_all(&((v.clamp(-1.,1.)*i16::MAX as f64).round() as i16).to_le_bytes())?; }
    f.flush()
}
fn add(buf: &mut [f64], time: f64, data: &[f64]) {
    let j=(time*SR).round() as usize;
    let len=buf.len();
    for (i,&v) in data.iter().enumerate() { buf[(j+i)%len]+=v; }
}
fn tone(n:i32, d:f64, amp:f64, shape:f64) -> Vec<f64> {
    render(d, |t| {
        let p=note(n)*t;
        env(t,d)*amp*(shape*chip(p)+(1.-shape)*sin(p)+0.14*sin(2.*p))
    })
}
fn music() -> Vec<f64> {
    // 8 bars, 120 BPM. Tails wrap by sample rather than being truncated.
    let mut out=vec![0.;(16.*SR) as usize];
    let (mut r,mut lp)=(0x51fab138,0.);
    for bar in 0..8 {
        let root=[38,38,34,36,38,41,34,33][bar];
        for step in 0..16 {
            let at=bar as f64*2.+step as f64*0.125;
            if [0,6,8,11].contains(&step) || (bar%2==1 && step==14) {
                add(&mut out,at,&render(0.18, |t| {
                    0.13*env(t,0.18)*(sin(47.*t+2.7*(1.-(-t*48.).exp()))+0.15*sin(115.*t))
                }));
            }
            if [4,12].contains(&step) {
                add(&mut out,at,&render(0.14, |t| {
                    let n=noise(&mut r); lp+=0.28*(n-lp);
                    env(t,0.14)*(0.078*(n-lp)+0.032*sin(152.*t+0.55*(1.-(-70.*t).exp())))
                }));
            }
            if [2,3,6,10,14,15].contains(&step) {
                let d=if step==14 {0.10} else {0.047};
                add(&mut out,at+if step%2==1 {0.012} else {0.},&render(d, |t| {
                    let n=noise(&mut r); lp+=0.54*(n-lp);
                    env(t,d)*(0.049*(n-lp)+0.018*sin(4613.*t))
                }));
            }
            if [0,3,6,7,9,10,13,15].contains(&step) {
                let off=match step {6=>12,7=>7,10=>7,15=>if bar==7 {4} else {12},_=>0};
                add(&mut out,at,&tone(root+off,if step==0 {0.29} else {0.16},0.104,0.47));
            }
        }
        let riff:[[(usize,i32);5];8]=[
            [(0,69),(3,72),(7,74),(10,77),(13,74)],
            [(1,69),(6,67),(8,65),(11,67),(14,72)],
            [(0,70),(3,74),(7,77),(11,81),(14,77)],
            [(0,76),(3,74),(8,72),(11,67),(14,64)],
            [(0,69),(3,72),(7,74),(10,81),(13,77)],
            [(1,77),(4,84),(7,81),(11,79),(14,77)],
            [(0,74),(3,77),(7,81),(10,84),(13,82)],
            [(0,81),(3,76),(7,73),(11,69),(15,67)],
        ];
        for (step,pitch) in riff[bar] {
            let at=bar as f64*2.+step as f64*0.125;
            add(&mut out,at,&tone(pitch,0.21,0.068,0.61));
            add(&mut out,at+0.1875,&tone(pitch,0.19,0.026,0.26));
            if [0,7,11].contains(&step) {
                add(&mut out,at,&tone(pitch-12,0.37,0.026,0.21));
            }
        }
    }
    out
}
fn arpeggio(notes:&[i32],step: f64, tail:f64, amp:f64) -> Vec<f64> {
    let mut out=vec![0.;((step*(notes.len()-1) as f64+tail+0.06)*SR).round() as usize];
    for (i,&n) in notes.iter().enumerate() {
        let at=i as f64*step;
        add(&mut out,at,&tone(n,if i+1==notes.len() {tail} else {step*1.52},amp,0.76));
        add(&mut out,at+0.054,&tone(n-12,step*1.45,0.047,0.36));
    }
    out
}
fn main() -> io::Result<()> {
    fs::create_dir_all("assets/audio")?;
    wav("jump",&sweep(0.18,225.,720.,0.46,0.07,71))?;
    wav("dash",&sweep(0.24,450.,91.,0.64,0.54,629))?;
    for (i,f) in [365.,438.,398.,493.,349.,415.,466.,383.].into_iter().enumerate() {
        wav(&format!("shot{i}"),&sweep(0.080+0.004*(i%3) as f64,f,85.,0.59,0.28,17239+193*i as u32))?;
    }
    for (offset,recipe) in [(0,(0.14,510.,180.,0.46,0.12)),(1,(0.105,685.,128.,0.48,0.39)),
        (2,(0.20,245.,590.,0.42,0.34)),(3,(0.19,412.,73.,0.47,0.23))] {
        let (d,a,b,g,grit)=recipe;
        wav(&format!("shot{}",offset+8),&sweep(d,a,b,g,grit,92413+offset*283))?;
    }
    wav("pop",&sweep(0.17,256.,49.,0.61,0.57,5687))?;
    wav("hit",&sweep(0.23,177.,37.,0.76,0.66,87253))?;
    wav("upgrade",&arpeggio(&[65,69,72,77],0.060,0.19,0.36))?;
    wav("exit",&arpeggio(&[62,69,74,77,81],0.091,0.25,0.34))?;
    wav("boss",&arpeggio(&[50,57,62,69,74,77,81,86],0.105,0.38,0.44))?;
    wav("music",&music())?;
    Ok(())
}
