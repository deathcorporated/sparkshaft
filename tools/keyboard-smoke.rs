// Fixed-step game-core input smoke. Does not launch Bevy or send real key events.
#![allow(dead_code)]
#[path = "../src/arsenal.rs"]
mod arsenal;
#[path = "../src/campaign.rs"]
mod campaign;
#[path = "../src/game.rs"]
mod game;
#[path = "../src/level.rs"]
mod level;

use game::{Game, Keys, Mode, Reward, Save};

fn first_fork() -> Game {
    let mut game = Game::new(None);
    let dt = 1. / 120.;
    game.step(
        dt,
        Keys {
            accept: true,
            ..Default::default()
        },
    );
    assert_eq!(game.mode, Mode::Play);

    for n in 0..1800 {
        game.step(
            dt,
            Keys {
                fire: true,
                dir: if n < 400 { 1 } else { 0 },
                ..Default::default()
            },
        );
        if game.mode == Mode::Reward {
            println!("Reward at input frame {n}; remaining HP: {}", game.p.hp);
            break;
        }
    }
    assert_eq!(game.mode, Mode::Reward);
    game.step(
        dt,
        Keys {
            accept: true,
            ..Default::default()
        },
    );
    assert!(game.gate);

    for _ in 0..500 {
        game.step(
            dt,
            Keys {
                dir: 1,
                up: true,
                ..Default::default()
            },
        );
        if game.mode == Mode::Fork {
            break;
        }
    }
    assert_eq!(game.mode, Mode::Fork);
    assert_eq!(game.forks, [0, 1, 2]);
    game
}

fn enter_route(mut g: Game, n: usize) -> Game {
    let dt = 1. / 120.;
    g.step(
        dt,
        Keys {
            select: Some(n),
            ..Default::default()
        },
    );
    assert_eq!(g.mode, Mode::Transit);
    assert_eq!(g.ix, 0);
    for _ in 0..15 {
        g.step(
            dt,
            Keys {
                accept: true,
                up: true,
                ..Default::default()
            },
        );
    }
    assert_eq!((g.mode, g.ix), (Mode::Transit, 0));
    for _ in 0..50 {
        g.step(
            dt,
            Keys {
                accept: true,
                up: true,
                ..Default::default()
            },
        );
    }
    assert_eq!((g.mode, g.ix, g.route), (Mode::Transit, 1, n));
    for _ in 0..10 {
        if g.mode != Mode::Transit {
            break;
        }
        g.step(
            dt,
            Keys {
                accept: true,
                up: true,
                ..Default::default()
            },
        );
    }
    assert_eq!((g.mode, g.ix, g.route), (Mode::Play, 1, n));
    assert_eq!(g.room.name, level::routed_room(1, n).name);
    g
}

fn main() {
    let dt = 1. / 120.;
    let mut game = enter_route(first_fork(), 0);

    game.step(
        dt,
        Keys {
            jump: true,
            jump_hold: true,
            dir: 1,
            fire: true,
            ..Default::default()
        },
    );
    game.step(
        dt,
        Keys {
            back: true,
            ..Default::default()
        },
    );
    assert_eq!(game.mode, Mode::Pause);
    game.step(
        dt,
        Keys {
            back: true,
            ..Default::default()
        },
    );
    assert_eq!(game.mode, Mode::Play);
    let mut pressure = enter_route(first_fork(), 1);
    pressure.enemies.clear(); // isolate wave/reward state from combat timing
    pressure.step(dt, Keys::default());
    assert_eq!(pressure.mode, Mode::Play);
    assert!(!pressure.gate);
    for _ in 0..100 {
        pressure.step(dt, Keys::default());
    }
    assert!(pressure.alive() > 0);
    assert_eq!(pressure.wave, 1);
    pressure.enemies.clear();
    pressure.step(dt, Keys::default());
    assert_eq!(pressure.mode, Mode::Reward);

    let mut cache = enter_route(first_fork(), 2);
    cache.enemies.clear(); // isolate relic reward
    cache.step(dt, Keys::default());
    let index = cache
        .reward
        .iter()
        .position(|r| matches!(r, Reward::Relic(_)))
        .unwrap();
    let Reward::Relic(relic) = cache.reward[index] else {
        unreachable!()
    };
    cache.step(
        dt,
        Keys {
            select: Some(index),
            ..Default::default()
        },
    );
    assert_eq!(cache.relics, 1 << relic);
    assert!(cache.gate);

    // Place the earned state at the cleared boss door; no campaign combat skipped
    // above is represented as a playtest.
    cache.ix = level::SECTOR_LEN - 1;
    cache.room = level::room(cache.ix);
    (cache.p.x, cache.p.y) = cache.room.exit;
    cache.p.vx = 0.;
    cache.p.vy = 0.;
    cache.step(
        dt,
        Keys {
            up: true,
            ..Default::default()
        },
    );
    assert_eq!(cache.mode, Mode::Transit);
    assert!(!cache.write_save);
    for _ in 0..100 {
        if cache.mode != Mode::Transit {
            break;
        }
        cache.step(dt, Keys::default());
    }
    assert_eq!(cache.mode, Mode::Play);
    assert!(cache.write_save);
    assert_eq!(cache.ix, level::SECTOR_LEN);
    let s = Save::decode(&cache.checkpoint.encode()).expect("new checkpoint");
    let mut resumed = Game::new(Some(s));
    resumed.step(
        dt,
        Keys {
            select: Some(1),
            ..Default::default()
        },
    );
    assert_eq!(
        (resumed.mode, resumed.ix, resumed.relics),
        (Mode::Play, level::SECTOR_LEN, 1 << relic)
    );

    let mut armory = Game::new(None);
    armory.import_profile(campaign::Profile {
        bank: 14,
        ..Default::default()
    });
    armory.step(
        dt,
        Keys {
            select: Some(2),
            ..Default::default()
        },
    );
    assert_eq!(armory.mode, Mode::Armory);
    armory.step(
        dt,
        Keys {
            menu: -1,
            accept: true,
            ..Default::default()
        },
    );
    assert!(armory.write_profile);
    let profile = campaign::Profile::decode(&armory.profile().encode()).expect("purchased profile");
    assert_eq!((profile.bank, profile.starter), (0, 5));
    let mut fresh = Game::new(None);
    fresh.import_profile(profile);
    fresh.step(
        dt,
        Keys {
            accept: true,
            ..Default::default()
        },
    );
    assert_eq!(
        (fresh.mode, fresh.ix, fresh.weapon, fresh.relics),
        (Mode::Play, 0, 11, 0)
    );

    for n in [0, 6, 12, 18] {
        let w = if n == 0 { 0 } else { 4 };
        let legacy =
            format!("sparkshaft-v1 {n} 3 {w} 0 2 -1 -1 -1 -1 -1 -1 -1 -1 -1 -1 -1 -1 -1 -1\n");
        let s = Save::decode(&legacy).expect("old checkpoint");
        assert_eq!(s.next, n * 2);
        assert!(s.mods[8..].iter().all(|m| *m == [None; 2]));
        let modern = s.encode();
        assert!(modern.starts_with("sparkshaft-v2 "));
        let mut reloaded = Game::new(Some(Save::decode(&modern).expect("migrated checkpoint")));
        reloaded.step(
            dt,
            Keys {
                select: Some(1),
                ..Default::default()
            },
        );
        assert_eq!(
            (reloaded.mode, reloaded.ix, reloaded.weapon),
            (Mode::Play, n * 2, w)
        );
        assert_eq!(reloaded.perks, 3);
        assert_eq!(reloaded.mods[0], [Some(0), Some(2)]);
    }
    println!(
        "Core smoke: combat/reward, every first fork, timed transit, pause, second wave, cache relic, sector checkpoint, armory restart, and four functional legacy checkpoint migrations."
    );
}
