// SPDX-License-Identifier: GPL-3.0-only
use crate::font;
use sparkshaft::delve::{Run, ranged_clearance::Mark};
pub(super) fn show(out: &mut [u8], r: &Run) {
    for cue in r.clearance_cues() {
        let tone = match cue.mark {
            Mark::Notch => 0xd2cdf2,
            Mark::Arc => 0xb4e7ce,
            Mark::Stroke => 0xf9d69e,
            Mark::Tail => 0xf4b3a7,
        };
        if cue.mark == Mark::Notch {
            let (x, y) = (cue.a.0.round() as i32, cue.a.1.round() as i32);
            for (dx, dy) in [(-10, -9), (8, -9), (-10, 8), (8, 8)] {
                font::rect(out, x + dx, y + dy, 3, 2, tone);
            }
            continue;
        }
        let (dx, dy) = (cue.b.0 - cue.a.0, cue.b.1 - cue.a.1);
        let n = (dx.hypot(dy).ceil() as i32).clamp(1, 90);
        for i in (0..=n).step_by(3) {
            let t = i as f32 / n as f32;
            let (x, y) = (
                (cue.a.0 + dx * t).round() as i32,
                (cue.a.1 + dy * t).round() as i32,
            );
            if !(17..367).contains(&x)
                || !(53..203).contains(&y)
                || r.layout
                    .cover
                    .iter()
                    .any(|p| x >= p.x && x < p.x + p.w && y >= p.y && y < p.y + p.h)
            {
                continue;
            }
            font::rect(out, x, y, 2, 1, tone);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sparkshaft::{
        delve::{Input, Mode},
        delve_forge::{FusedGun, Weapon},
        gun_catalog::{CLEARANCE_FIRST, GUNS},
    };

    #[test]
    fn actual_clearance_hit_draws_static_native_notch() {
        let mut r = Run::default();
        r.resume_seeded(0, 0, 1, 2939);
        r.mode = Mode::Fight;
        r.auto_aim = false;
        r.layout.cover.clear();
        r.props.clear();
        r.enemies.truncate(1);
        let foe = &mut r.enemies[0];
        (foe.x, foe.y) = (231., 150.);
        foe.hp = 90;
        foe.max_hp = 90;
        (r.px, r.py) = (190., 150.);
        let w = GUNS[CLEARANCE_FIRST].chassis;
        r.gun_ids[w] = CLEARANCE_FIRST as u16;
        r.weapon = w;
        r.fusion.slots = [
            Some(FusedGun::plain(
                [Weapon::Impulse, Weapon::Fan, Weapon::Drill][w],
            )),
            None,
        ];
        r.step(Input {
            ax: 1,
            fire: true,
            ..Default::default()
        });
        for _ in 0..24 {
            if r.clearance_cues().any(|c| c.mark == Mark::Notch) {
                break;
            }
            r.step(Input::default());
        }
        let c = r.clearance_cues().find(|c| c.mark == Mark::Notch).unwrap();
        let mut out = vec![0; 1536 * 864 * 4];
        super::super::paint_adjusted(&mut out, &r, true);
        let (x, y) = (c.a.0.round() as i32 - 10, c.a.1.round() as i32 - 9);
        let p = ((y * 4 * 1536 + x * 4) * 4) as usize;
        assert_eq!(out[p..p + 4], [0xd2, 0xcd, 0xf2, 255]);
        if let Some(path) = std::env::var_os("SPARK_CLEARANCE_NATIVE") {
            std::fs::write(path, out).unwrap();
        }
    }
}
