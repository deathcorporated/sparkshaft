// SPDX-License-Identifier: GPL-3.0-only
use crate::font;
use sparkshaft::delve::{Run, ranged_threadwork::CueKind};

/// Static under reduced effects; the strokes correspond to physical geometry.
pub(super) fn show(out: &mut [u8], r: &Run) {
    for c in r.threadwork_cues() {
        let color = match c.kind {
            CueKind::LiveThread => 0xe5b6c7,
            CueKind::LinkedNeedles => 0xbcebd1,
            CueKind::Anchored => 0xefd083,
            CueKind::Reeling => 0xc4ade3,
            CueKind::Comb => 0x8cdeda,
        };
        let dx = c.to.0 - c.from.0;
        let dy = c.to.1 - c.from.1;
        let n = (dx.hypot(dy).ceil() as i32).clamp(1, 250);
        for j in (0..=n).step_by(4) {
            let t = j as f32 / n as f32;
            let x = (c.from.0 + t * dx).round() as i32;
            let y = (c.from.1 + t * dy).round() as i32;
            if !(17..367).contains(&x)
                || !(53..203).contains(&y)
                || r.layout
                    .cover
                    .iter()
                    .any(|p| x >= p.x && x < p.x + p.w && y >= p.y && y < p.y + p.h)
            {
                continue;
            }
            if let Some((cx, cy)) = c.teeth_from {
                let (dx, dy) = (x as f32 - cx, y as f32 - cy);
                let length = dx.hypot(dy).ceil().max(1.) as i32;
                if (0..=length).any(|i| {
                    let t = i as f32 / length as f32;
                    let (px, py) = (cx + dx * t, cy + dy * t);
                    r.layout.cover.iter().any(|p| {
                        px >= p.x as f32
                            && px < (p.x + p.w) as f32
                            && py >= p.y as f32
                            && py < (p.y + p.h) as f32
                    })
                }) {
                    continue;
                }
            }
            font::rect(out, x - 1, y, 2, 1, color);
        }
        if c.kind == CueKind::Anchored {
            let (x, y) = (c.to.0.round() as i32, c.to.1.round() as i32);
            font::rect(out, x - 5, y - 5, 3, 2, color);
            font::rect(out, x - 5, y + 4, 3, 2, color);
            font::rect(out, x + 3, y - 5, 3, 2, color);
            font::rect(out, x + 3, y + 4, 3, 2, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sparkshaft::{
        delve::{Input, Mode, ranged_threadwork},
        delve_forge::{FusedGun, Weapon},
        delve_layout::Rect,
    };

    #[test]
    fn actual_threadwork_anchor_composer_paints_the_clipped_reduced_path() {
        let mut r = Run::default();
        r.resume_seeded(0, 0, 1, 118);
        r.mode = Mode::Fight;
        r.auto_aim = false;
        r.layout.cover = vec![Rect {
            x: 219,
            y: 143,
            w: 9,
            h: 14,
        }];
        r.props.clear();
        r.px = 190.;
        r.py = 150.;
        r.gun_ids[2] = (ranged_threadwork::FIRST + 6) as u16;
        r.fusion.slots = [Some(FusedGun::plain(Weapon::Drill)), None];
        r.weapon = 2;
        r.step(Input {
            ax: 1,
            fire: true,
            ..Default::default()
        });
        for _ in 0..12 {
            if r.threadwork_cues().any(|c| c.kind == CueKind::Anchored) {
                break;
            }
            r.step(Input::default());
        }
        let c = r
            .threadwork_cues()
            .find(|c| c.kind == CueKind::Anchored)
            .unwrap();
        let mut out = vec![0; 1536 * 864 * 4];
        super::super::paint_adjusted(&mut out, &r, true);
        let (x, y) = (c.to.0.round() as i32, c.to.1.round() as i32);
        let p = (((y - 5) * 4 * 1536 + (x - 5) * 4) * 4) as usize;
        assert_eq!(out[p..p + 4], [0xef, 0xd0, 0x83, 0xff]);
        if let Some(path) = std::env::var_os("SPARK_THREADWORK_NATIVE") {
            std::fs::write(path, out).unwrap();
        }
    }
}
