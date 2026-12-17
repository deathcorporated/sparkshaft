// Fixed-step real movement search, excluding combat. Every node is a snapshot
// of the game's player physics, restored before trying another input sequence.
#![allow(dead_code)]
#[path = "../src/arsenal.rs"]
mod arsenal;
#[path = "../src/campaign.rs"]
mod campaign;
#[path = "../src/game.rs"]
mod game;
#[path = "../src/level.rs"]
mod level;

use game::{Game, Keys, Mode};
use std::collections::HashSet;

fn main() {
    for index in 0..level::ROOM_COUNT {
        for route in 0..=2 {
            let mut g = Game::new(None);
            g.step(
                1. / 120.,
                Keys {
                    accept: true,
                    ..Default::default()
                },
            );
            g.room = level::routed_room(index, route);
            // Keep the fight pending without letting it affect the player.
            g.enemies.truncate(1);
            g.enemies[0].hp = 1;
            g.enemies[0].kind = level::EnemyKind::Wasp;
            g.enemies[0].y = 100_000.;
            let (start_x, start_y) = g.room.spawn;
            let (exit_x, exit_y) = g.room.exit;
            let hazards = g.room.hazards.clone();
            g.p.x = start_x;
            g.p.y = start_y;
            g.p.ground = true;
            let mut states = vec![g.p];
            let mut reached = false;
            let mut furthest = start_x;
            'search: for _ in 0..125 {
                let mut unique = HashSet::new();
                let mut next = Vec::new();
                for s in states {
                    for (dir, jump, kick) in [
                        (1, false, false),
                        (1, true, false),
                        (1, false, true),
                        (0, false, false),
                        (0, true, false),
                        (-1, false, false),
                        (-1, true, false),
                    ] {
                        g.p = s;
                        assert_eq!(g.mode, Mode::Play);
                        // No movement errors may consume HP or reset the player.
                        g.p.inv = 0.;
                        let mut valid = true;
                        for n in 0..6 {
                            g.step(
                                1. / 120.,
                                Keys {
                                    dir,
                                    jump: jump && n == 0,
                                    jump_hold: true,
                                    dash: kick && n == 0,
                                    ..Default::default()
                                },
                            );
                            if g.p.hp != s.hp
                                || g.p.y < -7.
                                || hazards.iter().any(|b| {
                                    g.p.x + 5. > b.x
                                        && g.p.x - 5. < b.x + b.w
                                        && g.p.y < b.y + b.h
                                        && g.p.y + 12. > b.y
                                })
                            {
                                valid = false;
                                break;
                            }
                        }
                        if !valid {
                            continue;
                        }
                        furthest = furthest.max(g.p.x);
                        if (g.p.x - exit_x).abs() < 15. && (g.p.y - exit_y).abs() < 20. {
                            reached = true;
                            break 'search;
                        }
                        let key = (
                            (g.p.x / 3.).round() as i32,
                            (g.p.y / 3.).round() as i32,
                            (g.p.vx / 24.).round() as i32,
                            (g.p.vy / 24.).round() as i32,
                            g.p.ground,
                            g.p.dash > 0.,
                        );
                        if unique.insert(key) {
                            next.push(g.p);
                        }
                    }
                }
                next.sort_by(|a, b| b.x.total_cmp(&a.x));
                next.truncate(55);
                states = next;
            }
            assert!(
                reached,
                "no movement path: room {index}, route {route}, {} (furthest x={furthest})",
                g.room.name
            );
        }
    }
    println!(
        "Actual movement reached the exit in {} room-route combinations (combat excluded).",
        3 * level::ROOM_COUNT
    );
}
