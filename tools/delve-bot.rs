// SPDX-License-Identifier: GPL-3.0-only
//! Shared deterministic keyboard bot for test and offscreen capture.

use crate::delve::{Input, Mode, Run};

const DIRECTIONS: [(i8, i8); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];

fn unit(dx: i8, dy: i8) -> (f32, f32) {
    let len = f32::hypot(dx as f32, dy as f32).max(1.0);
    (dx as f32 / len, dy as f32 / len)
}
fn block(g: &Run, x: f32, y: f32, pad: f32) -> bool {
    x < 17.0 + pad
        || x > 367.0 - pad
        || y < 58.0 + pad
        || y > 202.0 - pad
        || g.layout.cover.iter().any(|r| {
            x >= r.x as f32 - pad
                && x <= (r.x + r.w) as f32 + pad
                && y >= r.y as f32 - pad
                && y <= (r.y + r.h) as f32 + pad
        })
}

fn ray(g: &Run, px: f32, py: f32, dx: f32, dy: f32, limit: f32) -> f32 {
    let mut t = 5.0;
    while t < limit {
        if block(g, px + t * dx, py + t * dy, 0.0) {
            break;
        }
        t += 4.0;
    }
    t
}

fn score_aim(g: &Run, px: f32, py: f32, ax: i8, ay: i8) -> f32 {
    let (dx, dy) = unit(ax, ay);
    let extent = ray(g, px, py, dx, dy, 370.0);
    g.enemies
        .iter()
        .filter(|e| e.hp > 0)
        .fold(-200.0, |best, e| {
            let ex = e.x - px;
            let ey = e.y - py;
            let forward = dx * ex + dy * ey;
            let sideways = (dy * ex - dx * ey).abs();
            if forward < 0.0 || forward > extent + 4.0 {
                return best;
            }
            let radius = if e.kind >= 4 { 12.0 } else { 6.0 };
            let lining = if sideways < radius { 115.0 } else { 10.0 };
            best.max(lining - sideways * 2.8 - forward * 0.15)
        })
}

fn best_aim(g: &Run, px: f32, py: f32) -> (i8, i8, f32) {
    DIRECTIONS
        .iter()
        .map(|&(x, y)| (x, y, score_aim(g, px, py, x, y)))
        .max_by(|a, b| a.2.total_cmp(&b.2))
        .unwrap()
}

fn movement_score(g: &Run, dx: i8, dy: i8, phase: usize) -> f32 {
    let (ux, uy) = unit(dx, dy);
    let px = g.px + ux * 15.0;
    let py = g.py + uy * 15.0;
    if (dx != 0 || dy != 0) && block(g, px, py, 5.0) {
        return -10000.0;
    }
    let (_, _, aim) = best_aim(g, px, py);
    let (closest, windup_risk) =
        g.enemies
            .iter()
            .filter(|e| e.hp > 0)
            .fold((999.0_f32, 0.0), |(closest, risk), e| {
                let vx = px - e.x;
                let vy = py - e.y;
                let d = vx.hypot(vy);
                let dir = e.attack_dir;
                let ahead = vx * dir.0 + vy * dir.1;
                let cross = (vx * dir.1 - vy * dir.0).abs();
                let interval = if e.kind >= 4 { 95.0 } else { 63.0 };
                let danger = if e.windup > 0 && e.windup <= 17 && ahead >= 0.0 && ahead < interval {
                    (19.0 - cross).max(0.0) * 2.6
                } else {
                    0.0
                };
                (closest.min(d), risk + danger)
            });
    let shell = (closest - 77.0).abs();
    let near = (43.0 - closest).max(0.0) * 3.8;
    let edge = (px - 20.0).min(364.0 - px).min(py - 60.0).min(200.0 - py);
    let shot_risk = g
        .shots
        .iter()
        .filter(|s| s.hostile)
        .map(|s| {
            let mut danger = 0.0_f32;
            for t in [1.0_f32, 3.0, 6.0, 10.0] {
                let dist = (s.x + t * s.vx - px).hypot(s.y + t * s.vy - py);
                danger = danger.max((22.0 - dist).max(0.0) * 3.0);
            }
            danger
        })
        .sum::<f32>();
    let orbit = match phase % 4 {
        0 => ux,
        1 => uy,
        2 => -ux,
        _ => -uy,
    };
    0.39 * aim - 0.33 * shell - near - windup_risk - shot_risk + 0.14 * edge + 1.8 * orbit
}

fn clear_walk(g: &Run, from: (f32, f32), to: (f32, f32)) -> bool {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let steps = (dx.hypot(dy) / 5.0).ceil().max(1.0) as usize;
    (1..=steps).all(|n| {
        let t = n as f32 / steps as f32;
        !block(g, from.0 + dx * t, from.1 + dy * t, 5.0)
    })
}

/// Pick a reachable tile from which one of the eight keyboard aim directions
/// can hit an exposed target. Deliberately move around cover rather than orbit
/// indefinitely outside an enemy's aggro radius.
fn flank(g: &Run) -> Option<(i8, i8)> {
    let at = (g.px, g.py);
    let mut best: Option<(f32, (f32, f32))> = None;
    for e in g.enemies.iter().filter(|e| e.hp > 0) {
        for (ax, ay) in DIRECTIONS {
            let (dx, dy) = unit(ax, ay);
            for range in [22.0, 35.0, 52.0, 72.0, 96.0] {
                let goal = (e.x - dx * range, e.y - dy * range);
                if block(g, goal.0, goal.1, 7.0) || ray(g, goal.0, goal.1, dx, dy, range) < range {
                    continue;
                }
                let dist = (goal.0 - at.0).hypot(goal.1 - at.1);
                if dist < 2.0 {
                    continue;
                }
                let cost = dist + (range - 59.0).abs() * 0.43;
                if best.as_ref().is_some_and(|b| b.0 <= cost) {
                    continue;
                }
                if clear_walk(g, at, goal) {
                    best = Some((cost, goal));
                } else {
                    for r in &g.layout.cover {
                        for (x, y) in [
                            (r.x - 9, r.y - 9),
                            (r.x + r.w + 9, r.y - 9),
                            (r.x - 9, r.y + r.h + 9),
                            (r.x + r.w + 9, r.y + r.h + 9),
                        ] {
                            let via = (x as f32, y as f32);
                            let distance = (via.0 - at.0).hypot(via.1 - at.1);
                            if distance < 6.0 {
                                continue;
                            }
                            let metres = distance + (via.0 - goal.0).hypot(via.1 - goal.1) + 12.0;
                            if best.as_ref().is_some_and(|b| b.0 <= metres) {
                                continue;
                            }
                            if clear_walk(g, at, via) && clear_walk(g, via, goal) {
                                best = Some((metres, via));
                            }
                        }
                    }
                }
            }
        }
    }
    best.and_then(|(_, goal)| {
        let d = (goal.0 - at.0, goal.1 - at.1);
        DIRECTIONS
            .into_iter()
            .filter(|&(x, y)| {
                let (x, y) = unit(x, y);
                !block(g, at.0 + x * 3.0, at.1 + y * 3.0, 5.0)
            })
            .max_by(|&(x, y), &(u, v)| {
                let (x, y) = unit(x, y);
                let (u, v) = unit(u, v);
                (x * d.0 + y * d.1).total_cmp(&(u * d.0 + v * d.1))
            })
    })
}

pub fn combat(g: &Run, frame: usize, retries: usize) -> Input {
    let phase = frame / 133 + retries;
    let (mut dx, mut dy) = DIRECTIONS
        .iter()
        .copied()
        .chain([(0, 0)])
        .max_by(|a, b| {
            movement_score(g, a.0, a.1, phase).total_cmp(&movement_score(g, b.0, b.1, phase))
        })
        .unwrap();
    let (ax, ay, score) = best_aim(g, g.px, g.py);
    let nearby_attack = g.enemies.iter().any(|e| {
        e.hp > 0
            && (1..=8).contains(&e.windup)
            && (e.x - g.px).hypot(e.y - g.py) < if e.kind >= 4 { 96.0 } else { 56.0 }
    });
    let nearby_shot = g
        .shots
        .iter()
        .filter(|s| s.hostile)
        .any(|s| (s.x + 4.0 * s.vx - g.px).hypot(s.y + 4.0 * s.vy - g.py) < 19.0);
    if score < 23.0 && !nearby_attack && !nearby_shot {
        if let Some((x, y)) = flank(g) {
            (dx, dy) = (x, y);
        }
    }
    let dodge = g.stamina >= 35.0
        && g.dodge == 0
        && (dx != 0 || dy != 0)
        && (nearby_attack || nearby_shot || (frame % 256 == 37 && g.stamina > 80.0));
    Input {
        dx,
        dy,
        ax,
        ay,
        fire: true,
        dodge,
        ..Input::default()
    }
}

/// Produce an ordinary keyboard input; never changes the run directly.
pub fn autopilot(run: &Run, n: u32) -> Input {
    match run.mode {
        Mode::Fight => combat(run, n as usize, 0),
        Mode::Reward => {
            let slot = run.offers.iter().position(|o| o.is_some());
            Input {
                select: slot,
                confirm: true,
                ..Input::default()
            }
        }
        Mode::Fork => Input {
            select: Some(if run.room == 0 { 2 } else { 0 }),
            confirm: true,
            ..Input::default()
        },
        Mode::Pause => Input {
            escape: true,
            ..Input::default()
        },
        Mode::Transit => Input::default(),
        _ => Input {
            confirm: true,
            ..Input::default()
        },
    }
}
