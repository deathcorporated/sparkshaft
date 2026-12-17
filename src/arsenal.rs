//! Fictional mining tools and their two sockets. All speeds are pixels per second.
#[derive(Clone, Copy, Debug)]
pub struct Weapon {
    pub name: &'static str,
    pub desc: &'static str,
    pub color: [u8; 3],
    pub unlock: usize,
}

pub const WEAPON_COUNT: usize = 12;

pub const WEAPONS: &[Weapon] = &[
    Weapon {
        name: "Искромёт",
        desc: "Частые прямые искры",
        color: [255, 207, 97],
        unlock: 0,
    },
    Weapon {
        name: "Осколочник",
        desc: "Веер из пяти осколков",
        color: [255, 135, 105],
        unlock: 1,
    },
    Weapon {
        name: "Жилокол",
        desc: "Игла проходит сквозь ряд целей",
        color: [109, 232, 247],
        unlock: 2,
    },
    Weapon {
        name: "Бликодиск",
        desc: "Прыгает от стен и возвращается",
        color: [123, 241, 161],
        unlock: 4,
    },
    Weapon {
        name: "Шлаковик",
        desc: "Бросает взрывную каплю по дуге",
        color: [255, 110, 150],
        unlock: 6,
    },
    Weapon {
        name: "Капкан",
        desc: "Оставляет взрывную метку в точке падения",
        color: [204, 158, 255],
        unlock: 8,
    },
    Weapon {
        name: "Светляк",
        desc: "Крейсерская искра доворачивает к цели",
        color: [160, 185, 255],
        unlock: 10,
    },
    Weapon {
        name: "Камертон",
        desc: "Две волны: одна выше, другая ниже",
        color: [240, 244, 139],
        unlock: 12,
    },
    Weapon {
        name: "Двуполяр",
        desc: "Сдвоенный луч: дуги уходят вверх и вниз",
        color: [137, 219, 255],
        unlock: 16,
    },
    Weapon {
        name: "Грозосбор",
        desc: "Две искры-проводника и третий, ударный импульс",
        color: [255, 227, 128],
        unlock: 20,
    },
    Weapon {
        name: "Сотовик",
        desc: "Рой из трёх искр и метка между ними",
        color: [255, 171, 211],
        unlock: 25,
    },
    Weapon {
        name: "Кузнеэхо",
        desc: "Тяжёлое кольцо отражается и возвращается",
        color: [193, 176, 255],
        unlock: 30,
    },
];

#[derive(Clone, Copy, Debug)]
pub struct Mod {
    pub name: &'static str,
    pub desc: &'static str,
}

const fn m(name: &'static str, desc: &'static str) -> Mod {
    Mod { name, desc }
}

/// Slot zero accepts indexes 0 and 1; slot one accepts indexes 2 and 3.
pub const MODS: &[[Mod; 4]] = &[
    [
        m("Развилка", "Две лёгкие искры веером"),
        m("Кромка", "Одна искра пробивает цель"),
        m("Частотник", "Быстрее залпы, короче полёт"),
        m("Послесвет", "Каждый третий выстрел взрывается, залпы реже"),
    ],
    [
        m("Раструб", "Широкий веер из семи осколков, меньше дальность"),
        m("Стык", "Три крупных осколка узким веером"),
        m("Крошево", "Медленные осколки рикошетят"),
        m("Подхват", "Быстрее залпы и осколки, но короче полёт"),
    ],
    [
        m("Перепуск", "Две узкие иглы, меньше пробитий"),
        m("Моножила", "Пробивает больше целей, но летит медленнее"),
        m("Срез", "Меньше времени между залпами, меньше пробитий"),
        m("Метка", "Отводит иглу к цели, но снижает скорость"),
    ],
    [
        m("Жесть", "Больше отскоков, без возврата"),
        m("Петля", "Нет отскоков, зато дольше крутится и возвращается"),
        m("Сателлит", "Второй маленький диск, длиннее пауза"),
        m("Кайма", "Диск шире, но живёт меньше"),
    ],
    [
        m("Шлакобой", "Один отскок, круче дуга"),
        m("Пологий ход", "Дальше бросок, меньше взрыв"),
        m("Искросев", "Два лёгких броска, дольше пауза"),
        m("Тлён", "Капля остаётся там, где упала"),
    ],
    [
        m("Горсть", "Две короткие метки с малыми взрывами"),
        m("Дальноброс", "Метка улетает дальше, но живёт меньше"),
        m("Сеть", "Метки держатся дольше, но ставятся реже"),
        m("Порог", "Больше взрыв, меньше время на ловушку"),
    ],
    [
        m("Жужжание", "Две мелкие искры, слабее самонаведение"),
        m("Усики", "Сильнее доворачивает, летит медленнее"),
        m("Шлейф", "Искра взрывается, залпы реже"),
        m("Линька", "Искра пробивает цель, но живёт меньше"),
    ],
    [
        m("Унисон", "Волны летят ближе к линии прицела"),
        m("Разлад", "Волны расходятся ещё сильнее"),
        m("Трезвучие", "Третья волна по центру, реже залпы"),
        m("Отзвук", "Волны рикошетят, но короче живут"),
    ],
    [
        m("Зенит", "Обе дуги идут вверх"),
        m("Забой", "Обе дуги идут вниз"),
        m(
            "Жильный кант",
            "Дуги проходят сквозь две цели, но летят меньше",
        ),
        m("Гул", "Вместо пробития дуги дают два малых взрыва"),
    ],
    [
        m("Перехват", "Искры-проводники доворачивают к целям"),
        m("Разводка", "Проводники идут парой, удар слабее"),
        m("Накопитель", "Больше взрыв, длиннее пауза между импульсами"),
        m("Полушаг", "Удар каждый второй раз, но слабее"),
    ],
    [
        m("Посадка", "Две метки, две искры"),
        m("Вылет", "Пять искр без метки, но они слабее"),
        m(
            "Тихий улей",
            "Дольше живут метки и искры, но летят медленнее",
        ),
        m("Жало", "Искры пробивают цель, метки дают меньший взрыв"),
    ],
    [
        m("Грань", "Больше отскоков, без возврата"),
        m(
            "Обруч",
            "Кольцо держится дольше и проходит сквозь цели, без отскоков",
        ),
        m(
            "Окалина",
            "Кольцо взрывается, но становится меньше и медленнее",
        ),
        m("Подковка", "Второе лёгкое эхо, больше пауза"),
    ],
];

#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub vx: f32,
    pub vy: f32,
    pub gravity: f32,
    pub ttl: f32,
    pub damage: i32,
    pub pierce: u8,
    pub bounce: u8,
    pub radius: f32,
    pub blast: f32,
    pub homing: f32,
    pub mine: bool,
    pub returning: bool,
}

impl Shot {
    fn new(speed: f32, ttl: f32, damage: i32, radius: f32) -> Self {
        Self {
            vx: speed,
            vy: 0.,
            gravity: 0.,
            ttl,
            damage,
            pierce: 0,
            bounce: 0,
            radius,
            blast: 0.,
            homing: 0.,
            mine: false,
            returning: false,
        }
    }
}

fn slots(mods: [Option<usize>; 2]) -> (Option<usize>, Option<usize>) {
    (
        mods[0].filter(|&n| n < 2),
        mods[1].filter(|&n| (2..4).contains(&n)),
    )
}

pub fn cooldown(weapon: usize, mods: [Option<usize>; 2]) -> f32 {
    let weapon = weapon.min(WEAPONS.len() - 1);
    let base = [
        0.19, 0.53, 0.40, 0.48, 0.64, 0.68, 0.39, 0.34, 0.53, 0.28, 0.75, 0.70,
    ][weapon];
    let factor = match (weapon, slots(mods).1) {
        (0 | 2, Some(2)) => 0.76,
        (1, Some(3)) => 0.76,
        (0, Some(3)) | (3..=7, Some(2)) => 1.24,
        (9, Some(2)) => 1.24,
        (11, Some(3)) => 1.30,
        _ => 1.,
    };
    base * factor
}

pub fn volley(
    weapon: usize,
    mods: [Option<usize>; 2],
    aim: (f32, f32),
    sequence: u32,
) -> Vec<Shot> {
    let weapon = weapon.min(WEAPONS.len() - 1);
    let (a, b) = slots(mods);
    if weapon >= 8 {
        return advanced_volley(weapon, a, b, aim, sequence);
    }
    let mut angles: &[f32] = &[0.];
    let mut shot = match weapon {
        0 => Shot::new(305., 0.78, 3, 2.),
        1 => {
            angles = &[-0.38, -0.19, 0., 0.19, 0.38];
            Shot::new(265., 0.37, 2, 2.)
        }
        2 => Shot {
            pierce: 2,
            ..Shot::new(360., 0.78, 5, 2.)
        },
        3 => Shot {
            bounce: 2,
            returning: true,
            ..Shot::new(215., 1.22, 4, 5.)
        },
        4 => Shot {
            blast: 27.,
            gravity: 330.,
            ..Shot::new(180., 1.20, 6, 4.)
        },
        5 => Shot {
            blast: 25.,
            gravity: 315.,
            mine: true,
            ..Shot::new(122., 3.60, 6, 4.)
        },
        6 => Shot {
            homing: 260.,
            ..Shot::new(143., 1.52, 4, 3.)
        },
        _ => {
            angles = &[-0.17, 0.17];
            Shot::new(242., 0.77, 3, 3.)
        }
    };
    match (weapon, a) {
        (0, Some(0)) => {
            angles = &[-0.12, 0.12];
            shot.damage = 2;
        }
        (0, Some(1)) => {
            shot.pierce = 1;
            shot.damage = 2;
        }
        (1, Some(0)) => {
            angles = &[-0.56, -0.37, -0.18, 0., 0.18, 0.37, 0.56];
            shot.ttl = 0.29;
        }
        (1, Some(1)) => {
            angles = &[-0.13, 0., 0.13];
            shot.radius = 3.5;
            shot.damage = 3;
        }
        (2, Some(0)) => {
            angles = &[-0.08, 0.08];
            shot.pierce = 1;
            shot.damage = 3;
        }
        (2, Some(1)) => {
            shot.pierce = 4;
            shot.vx = 270.;
        }
        (3, Some(0)) => {
            shot.bounce = 5;
            shot.returning = false;
        }
        (3, Some(1)) => {
            shot.bounce = 0;
            shot.ttl = 1.72;
        }
        (4, Some(0)) => {
            shot.bounce = 1;
            shot.gravity = 440.;
        }
        (4, Some(1)) => {
            shot.vx = 235.;
            shot.gravity = 215.;
            shot.blast = 19.;
        }
        (5, Some(0)) => {
            angles = &[-0.35, 0.24];
            shot.vx = 98.;
            shot.blast = 17.;
            shot.damage = 4;
        }
        (5, Some(1)) => {
            shot.vx = 185.;
            shot.ttl = 2.7;
        }
        (6, Some(0)) => {
            angles = &[-0.25, 0.25];
            shot.homing = 155.;
            shot.damage = 3;
            shot.radius = 2.;
        }
        (6, Some(1)) => {
            shot.homing = 430.;
            shot.vx = 120.;
        }
        (7, Some(0)) => {
            angles = &[-0.045, 0.045];
        }
        (7, Some(1)) => {
            angles = &[-0.35, 0.35];
        }
        _ => {}
    }
    match (weapon, b) {
        (0, Some(2)) => shot.ttl *= 0.66,
        (0, Some(3)) if sequence % 3 == 2 => shot.blast = 18.,
        (1, Some(2)) => {
            shot.vx *= 0.76;
            shot.ttl *= 1.28;
            shot.bounce = 1;
        }
        (1, Some(3)) => {
            shot.vx *= 1.17;
            shot.ttl *= 0.68;
        }
        (2, Some(2)) => shot.pierce = shot.pierce.saturating_sub(1),
        (2, Some(3)) => {
            shot.vx *= 0.75;
            shot.homing = 190.;
        }
        (3, Some(3)) => {
            shot.radius = 8.;
            shot.ttl *= 0.72;
        }
        (4, Some(2)) => {
            angles = &[-0.22, 0.22];
            shot.radius = 3.;
            shot.blast *= 0.72;
            shot.damage = 4;
        }
        (4, Some(3)) => {
            shot.mine = true;
            shot.ttl = 2.6;
            shot.bounce = 0;
        }
        (5, Some(2)) => shot.ttl *= 1.52,
        (5, Some(3)) => {
            shot.ttl *= 0.63;
            shot.blast += 12.;
        }
        (6, Some(2)) => shot.blast = 21.,
        (6, Some(3)) => {
            shot.pierce = 1;
            shot.ttl *= 0.69;
        }
        (7, Some(3)) => {
            shot.bounce = 2;
            shot.ttl *= 0.66;
        }
        _ => {}
    }

    let angle = if aim.0.is_finite() && aim.1.is_finite() && aim != (0., 0.) {
        aim.1.atan2(aim.0)
    } else {
        0.
    };
    // Compensate gravity for forward throws (screen/world up is positive Y).
    let toss = if shot.gravity > 0. && aim.1.abs() < 0.35 {
        0.30
    } else {
        0.
    };
    let build = |mut s: Shot, offset: f32| {
        let (sin, cos) = (angle + offset).sin_cos();
        (s.vx, s.vy) = (s.vx * cos, s.vx * sin + s.vx * toss);
        s
    };
    let mut result: Vec<_> = angles.iter().map(|&off| build(shot, off)).collect();
    if (weapon, b) == (3, Some(2)) {
        result.push(build(
            Shot {
                radius: 3.,
                damage: 2,
                ..shot
            },
            0.23,
        ));
    } else if (weapon, b) == (7, Some(2)) {
        result.push(build(
            Shot {
                radius: 2.,
                damage: 2,
                ..shot
            },
            0.,
        ));
    }
    result
}

fn advanced_volley(
    weapon: usize,
    a: Option<usize>,
    b: Option<usize>,
    aim: (f32, f32),
    sequence: u32,
) -> Vec<Shot> {
    let angle = if aim.0.is_finite() && aim.1.is_finite() && aim != (0., 0.) {
        aim.1.atan2(aim.0)
    } else {
        0.
    };
    let build = |mut shot: Shot, offset: f32| {
        let (sin, cos) = (angle + offset).sin_cos();
        (shot.vx, shot.vy) = (shot.vx * cos, shot.vx * sin);
        shot
    };
    match weapon {
        8 => {
            let mut beam = Shot {
                pierce: 1,
                ..Shot::new(220., 0.73, 4, 3.)
            };
            if b == Some(2) {
                beam.pierce = 2;
                beam.ttl *= 0.72;
            } else if b == Some(3) {
                beam.pierce = 0;
                beam.blast = 14.;
            }
            let up = Shot {
                gravity: -285.,
                ..beam
            };
            let down = Shot {
                gravity: 285.,
                ..beam
            };
            match a {
                Some(0) => vec![build(up, -0.07), build(up, 0.24)],
                Some(1) => vec![build(down, -0.24), build(down, 0.07)],
                _ => vec![build(down, -0.10), build(up, 0.10)],
            }
        }
        9 => {
            let quick = b == Some(3);
            let cycle = if quick { 2 } else { 3 };
            if sequence % cycle == cycle - 1 {
                let damage = if quick || a == Some(1) { 6 } else { 9 };
                let blast = if b == Some(2) {
                    35.
                } else if quick {
                    18.
                } else {
                    26.
                };
                vec![build(
                    Shot {
                        blast,
                        ..Shot::new(195., 0.79, damage, 6.)
                    },
                    0.,
                )]
            } else {
                let mut spark = Shot::new(310., 0.72, 3, 2.);
                match a {
                    Some(0) => {
                        spark.homing = 215.;
                        vec![build(spark, 0.)]
                    }
                    Some(1) => {
                        spark.damage = 2;
                        vec![build(spark, -0.13), build(spark, 0.13)]
                    }
                    _ => vec![build(spark, 0.)],
                }
            }
        }
        10 => {
            let mut spark = Shot {
                homing: 170.,
                ..Shot::new(155., 1.21, 3, 2.5)
            };
            let mut marker = Shot {
                mine: true,
                gravity: 250.,
                blast: 22.,
                ..Shot::new(110., 2.9, 5, 3.)
            };
            if b == Some(2) {
                spark.vx *= 0.75;
                marker.vx *= 0.78;
                spark.ttl *= 1.32;
                marker.ttl *= 1.32;
            } else if b == Some(3) {
                spark.pierce = 1;
                marker.blast = 14.;
            }
            match a {
                Some(0) => vec![
                    build(spark, -0.34),
                    build(spark, 0.34),
                    build(marker, 0.14),
                    build(marker, 0.32),
                ],
                Some(1) => {
                    spark.damage = 2;
                    [-0.48, -0.24, 0., 0.24, 0.48]
                        .into_iter()
                        .map(|x| build(spark, x))
                        .collect()
                }
                _ => vec![
                    build(spark, -0.32),
                    build(spark, 0.),
                    build(spark, 0.32),
                    build(marker, 0.28),
                ],
            }
        }
        _ => {
            let mut ring = Shot {
                bounce: 1,
                returning: true,
                pierce: 1,
                ..Shot::new(180., 1.35, 7, 7.)
            };
            match a {
                Some(0) => {
                    ring.bounce = 4;
                    ring.returning = false;
                }
                Some(1) => {
                    ring.bounce = 0;
                    ring.pierce = 3;
                    ring.ttl = 1.75;
                }
                _ => {}
            }
            if b == Some(2) {
                ring.blast = 23.;
                ring.radius = 5.;
                ring.vx *= 0.78;
            }
            let mut echo = vec![build(ring, 0.)];
            if b == Some(3) {
                echo.push(build(
                    Shot {
                        damage: 3,
                        radius: 3.5,
                        pierce: 0,
                        ..ring
                    },
                    0.28,
                ));
            }
            echo
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unlocks_and_all_loadouts_are_valid() {
        assert_eq!(WEAPONS.len(), WEAPON_COUNT);
        assert_eq!(WEAPONS.len(), MODS.len());
        assert_eq!(WEAPONS[0].unlock, 0);
        assert!(WEAPONS.windows(2).all(|p| p[0].unlock < p[1].unlock));
        assert_eq!(WEAPONS[WEAPON_COUNT - 1].unlock, 30);
        for w in 0..WEAPONS.len() {
            for a in [None, Some(0), Some(1)] {
                for b in [None, Some(2), Some(3)] {
                    for aim in [(1., 0.), (-1., 0.), (0., 1.), (0., -1.)] {
                        let shots = volley(w, [a, b], aim, 2);
                        assert!(!shots.is_empty());
                        assert!(shots.into_iter().all(|s| s.vx.is_finite()
                            && s.vy.is_finite()
                            && s.ttl > 0.
                            && s.damage > 0));
                        assert!(cooldown(w, [a, b]) > 0.);
                    }
                }
            }
        }
    }

    #[test]
    fn advanced_instruments_have_distinct_patterns_and_working_sockets() {
        let v = |w, a, b, step| volley(w, [a, b], (1., 0.), step);
        let base = |w| v(w, None, None, 0);
        let polar = base(8);
        assert!(polar[0].gravity > 0. && polar[1].gravity < 0.);
        assert!(
            v(8, Some(0), Some(2), 0)
                .iter()
                .all(|s| s.gravity < 0. && s.pierce == 2 && s.ttl < polar[0].ttl)
        );
        assert!(
            v(8, Some(1), Some(3), 0)
                .iter()
                .all(|s| s.gravity > 0. && s.blast > 0. && s.pierce == 0)
        );

        assert_eq!(base(9)[0].blast, 0.);
        assert_eq!(v(9, None, None, 1)[0].blast, 0.);
        assert!(v(9, Some(0), None, 0)[0].homing > 0.);
        assert_eq!(v(9, Some(1), None, 0).len(), 2);
        let burst = v(9, None, None, 2)[0];
        assert!(v(9, None, Some(2), 2)[0].blast > burst.blast);
        let quick = v(9, None, Some(3), 1)[0];
        assert!(quick.blast > 0. && quick.blast < burst.blast);

        let swarm = base(10);
        assert_eq!(swarm.iter().filter(|s| s.homing > 0.).count(), 3);
        assert_eq!(swarm.iter().filter(|s| s.mine).count(), 1);
        assert_eq!(v(10, Some(0), None, 0).iter().filter(|s| s.mine).count(), 2);
        assert!(
            v(10, Some(1), Some(3), 0)
                .iter()
                .all(|s| !s.mine && s.pierce == 1)
        );
        assert!(v(10, None, Some(2), 0).last().unwrap().ttl > swarm.last().unwrap().ttl);

        let ring = base(11)[0];
        assert!(ring.returning && ring.pierce > 0 && ring.bounce > 0);
        let facets = v(11, Some(0), Some(2), 0)[0];
        assert!(!facets.returning && facets.bounce > ring.bounce && facets.blast > 0.);
        let looped = v(11, Some(1), Some(3), 0);
        assert!(looped[0].returning && looped[0].pierce > ring.pierce && looped[0].bounce == 0);
        assert!(looped[1].damage < looped[0].damage);
        assert!(cooldown(11, [None, Some(3)]) > cooldown(11, [None; 2]));
    }

    #[test]
    fn projectile_mechanics_and_mod_composition() {
        assert_eq!(volley(1, [None; 2], (1., 0.), 0).len(), 5);
        assert_eq!(volley(2, [None; 2], (1., 0.), 0)[0].pierce, 2);
        assert!(volley(3, [None; 2], (1., 0.), 0)[0].returning);
        assert!(volley(4, [None; 2], (-1., 0.), 0)[0].blast > 0.);
        assert!(volley(5, [None; 2], (1., 0.), 0)[0].mine);
        assert!(volley(6, [None; 2], (1., 0.), 0)[0].homing > 0.);
        let shots = volley(7, [Some(1), Some(2)], (1., 0.), 0);
        assert_eq!(shots.len(), 3);
        assert!(shots[0].vy < -60. && shots[1].vy > 60.);
        assert_eq!(volley(0, [Some(1), Some(3)], (1., 0.), 1)[0].blast, 0.);
        assert!(volley(0, [Some(1), Some(3)], (1., 0.), 2)[0].blast > 0.);
        assert!(volley(0, [Some(3), Some(1)], (1., 0.), 2)[0].pierce == 0);
    }
}
