// SPDX-License-Identifier: GPL-3.0-only
use crate::font;
use sparkshaft::delve::{Run, ranged_signal::CueKind};

pub(super) fn show(out: &mut [u8], r: &Run) {
    let Some(c) = r.ranged_signal_cue() else {
        return;
    };
    let (ink, txt) = match c.kind {
        CueKind::Brace => (0xe8aa72, "РЫВОК СНЯТ"),
        CueKind::Retreat => (0xc3a9e4, "ОТХОД"),
        CueKind::Gate => (0xa4e3d4, "СТВОР"),
        CueKind::Feint => (0xf1a080, "ОТКЛИК"),
        CueKind::Net => (0xa4e3d4, "СЕТЬ"),
        CueKind::Reappear => (0xa9dbe9, "ВЫХОД ИЗ ТЕНИ"),
        CueKind::Cross => (0xe8be84, "ДВА РИТМА"),
        CueKind::Lesson => (0xd2edbd, "НАМЕРЕНИЕ"),
    };
    let (x, y) = (c.at.0.round() as i32, c.at.1.round() as i32);
    for (dx, dy) in [(-11, -12), (-11, 11), (9, -12), (9, 11)] {
        font::rect(out, x + dx, y + dy, 3, 2, ink);
    }
    if let Some((dx, dy)) = c.heading {
        for n in (13..44).step_by(4) {
            let tx = (c.at.0 + dx * n as f32).round() as i32;
            let ty = (c.at.1 + dy * n as f32).round() as i32;
            if !(17..367).contains(&tx)
                || !(54..202).contains(&ty)
                || r.layout
                    .cover
                    .iter()
                    .any(|p| tx >= p.x && tx < p.x + p.w && ty >= p.y && ty < p.y + p.h)
            {
                break;
            }
            font::rect(out, tx, ty, 2, 2, ink);
        }
    }
    if r.ui_hints {
        let px = (x - 8).clamp(18, 300);
        font::label(out, txt, px, (y - 22).clamp(54, 188), 1, ink);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sparkshaft::{
        delve::{Input, Mode, ranged_signal},
        delve_forge::{FusedGun, Weapon},
    };

    #[test]
    fn reduced_native_composer_keeps_the_real_lesson_cue() {
        let mut scene = None;
        'rooms: for room in 0..10 {
            for seed in 1..12 {
                let mut r = Run::default();
                r.resume_seeded(room, 0, 1, seed);
                if r.mode != Mode::Fight {
                    continue;
                }
                let Some(ix) = r.enemies.iter().position(|e| e.kind == 1) else {
                    continue;
                };
                // Keep a normal spawned shooter with its real cooldown.
                let foe = r.enemies.swap_remove(ix);
                r.enemies.clear();
                r.enemies.push(foe);
                r.layout.cover.clear();
                r.props.clear();
                r.px = 190.;
                r.py = 150.;
                r.enemies[0].x = 225.;
                r.enemies[0].y = 150.;
                r.gun_ids[2] = ranged_signal::LAST as u16;
                r.fusion.slots = [Some(FusedGun::plain(Weapon::Drill)), None];
                r.weapon = 2;
                r.auto_aim = false;
                r.step(Input {
                    ax: 1,
                    fire: true,
                    ..Default::default()
                });
                for _ in 0..32 {
                    if r.ranged_signal_cue().is_some_and(|c| c.heading.is_some()) {
                        scene = Some(r);
                        break 'rooms;
                    }
                    r.step(Input::default());
                }
            }
        }
        let r = scene.expect("a live seeded normal shooter naturally starts a tell");
        let c = r.ranged_signal_cue().unwrap();
        assert_eq!(c.heading, Some(r.enemies[0].attack_dir));
        let mut native = vec![0; 1536 * 864 * 4];
        super::super::paint_adjusted(&mut native, &r, true);
        let matches = |x: i32, y: i32| {
            let i = ((y * 4 * 1536 + x * 4) * 4) as usize;
            native[i..i + 4] == [0xd2, 0xed, 0xbd, 0xff]
        };
        let x = c.at.0.round() as i32;
        let y = c.at.1.round() as i32;
        assert!(
            matches(x - 11, y - 12) || matches(x + 9, y - 12),
            "reduced effects keeps the essential mark"
        );
        if let Some(path) = std::env::var_os("SPARK_NATIVE_SIGNAL_CUE") {
            std::fs::write(path, native).unwrap();
        }
    }
}
