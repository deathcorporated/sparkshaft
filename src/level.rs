pub const SECTOR_LEN: usize = 12;
pub const ROOM_COUNT: usize = 4 * SECTOR_LEN;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyKind {
    Runner,
    Hopper,
    Turret,
    Wasp,
    Shield,
    Boss,
}

#[derive(Clone, Copy, Debug)]
pub struct Spawn {
    pub kind: EnemyKind,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug)]
pub struct Room {
    pub name: &'static str,
    pub sector: usize,
    pub platforms: Vec<Block>,
    pub hazards: Vec<Block>,
    pub enemies: Vec<Spawn>,
    pub spawn: (f32, f32),
    pub exit: (f32, f32),
}

use EnemyKind::{Boss, Hopper as H, Runner as R, Shield as S, Turret as T, Wasp as W};

// Gaps are ordered x intervals; ledges are (left x, top y, width).
// Enemies use center x and feet y, including stationary sentries.
type Layout = (
    &'static str,
    &'static [(u16, u16)],
    &'static [(u16, u16, u16)],
    &'static [(EnemyKind, u16, u16)],
);

#[rustfmt::skip]
const LAYOUTS: [Layout; ROOM_COUNT] = [
    // The intake introduces each basic threat on a generous ground route.
    ("ВПУСКНЫЕ ВОРОТА", &[], &[(91,48,53),(203,73,53),(286,42,45)], &[(R,145,16),(R,270,16)]),
    ("ЖИВОЙ РОВ", &[(126,161)], &[(75,44,37),(169,53,52),(258,75,47)], &[(H,88,16),(R,232,16),(T,282,75)]),
    ("ПЛОЩАДКА РЕЛЕ", &[(239,277)], &[(78,46,46),(151,75,53),(219,49,41),(284,70,43)], &[(T,101,46),(H,197,16),(R,313,16)]),
    ("СМОТРОВОЕ ОКНО", &[(91,121),(267,301)], &[(128,50,53),(199,82,56),(306,49,37)], &[(W,149,106),(W,270,115),(R,213,16)]),
    ("СТУПЕНИ РАЗРЫВА", &[(176,221)], &[(72,42,42),(118,69,44),(178,49,39),(239,69,48),(296,42,38)], &[(S,136,16),(T,264,69),(W,206,113),(H,322,16)]),
    ("РАЗВОДКА", &[(195,231)], &[(67,44,55),(134,72,48),(202,43,41),(272,64,55)], &[(R,108,16),(T,161,72),(R,301,16)]),
    ("НИЖНИЙ КОЛЛЕКТОР", &[(76,108),(245,283)], &[(81,46,43),(134,71,55),(229,46,52),(296,71,44)], &[(H,140,16),(W,212,101),(T,319,71)]),
    ("ЛОЖНЫЙ ТУПИК", &[], &[(71,46,87),(160,80,54),(242,47,83)], &[(T,123,46),(S,209,16),(H,289,16)]),
    ("КАНАТНЫЙ ЦЕХ", &[(149,193),(298,333)], &[(75,45,59),(147,61,55),(214,83,50),(281,47,50)], &[(W,169,112),(T,242,83),(R,270,16)]),
    ("КЛЕТЬ ПОДЪЁМНИКА", &[(92,124),(213,249)], &[(93,44,44),(157,72,65),(233,47,51),(300,70,42)], &[(R,148,16),(T,188,72),(S,295,16)]),
    ("ПРЕДПУСКОВОЙ ЗАЛ", &[(172,214)], &[(63,42,45),(115,68,42),(164,45,53),(232,72,44),(288,45,53)], &[(H,98,16),(S,254,16),(W,201,121),(T,312,45)]),
    ("ДРОБИЛЬЩИК", &[], &[(58,49,49),(277,49,49),(161,78,62)], &[(Boss,265,16)]),

    // Flooded greenhouse: shorter islands, mobile enemies, higher firing shelves.
    ("ПРОБЕГ ПО ТЕПЛИЦЕ", &[(61,91),(182,217)], &[(96,43,52),(168,70,63),(262,50,44)], &[(H,121,16),(W,226,123),(R,312,16)]),
    ("КОЛОДЦЫ СПОР", &[(112,157),(235,281)], &[(92,48,49),(166,78,53),(232,46,46),(298,69,38)], &[(W,119,111),(T,186,78),(H,302,16)]),
    ("ЛЕСТНИЦА КОРНЕЙ", &[(203,250)], &[(61,42,42),(111,68,34),(155,96,63),(218,54,38),(269,81,44),(315,53,29)], &[(R,133,16),(T,183,96),(W,265,137),(R,295,16)]),
    ("ПЕРЕКРЁСТОК ПЫЛЬЦЫ", &[(90,127),(274,312)], &[(129,49,40),(180,76,45),(237,52,40)], &[(T,150,49),(T,260,52),(W,212,116),(H,230,16)]),
    ("КРОНА", &[(135,186),(244,288)], &[(54,43,43),(106,69,46),(157,39,45),(206,80,40),(261,44,42),(304,75,34)], &[(S,112,16),(W,179,128),(W,274,124),(T,320,75)]),
    ("ОРОСИТЕЛЬНАЯ АРКА", &[(81,121),(226,272)], &[(84,43,48),(144,65,58),(224,45,51),(290,71,48)], &[(H,165,16),(W,246,117),(T,320,71)]),
    ("СЕМЕННОЙ БУНКЕР", &[(180,218)], &[(65,46,57),(127,73,55),(181,46,43),(229,73,56),(297,47,48)], &[(S,101,16),(T,251,73),(H,309,16)]),
    ("МОХОВОЙ КАСКАД", &[(102,142),(255,296)], &[(87,43,56),(153,69,42),(203,93,39),(256,46,45),(300,71,41)], &[(W,119,108),(T,222,93),(H,221,16),(R,319,16)]),
    ("ПАРНИК-ЛАБИРИНТ", &[(135,174),(215,254)], &[(60,43,51),(118,69,50),(174,44,43),(222,73,35),(271,48,65)], &[(T,144,69),(W,207,118),(S,293,16),(H,323,16)]),
    ("ГНЕЗДО ЛИАН", &[(76,107),(159,199),(267,307)], &[(82,43,43),(150,71,57),(220,93,37),(260,49,53),(309,73,33)], &[(H,129,16),(W,176,121),(W,270,127),(T,323,73)]),
    ("ЦВЕТУЩИЙ КАРАНТИН", &[(120,164),(237,275)], &[(62,44,44),(116,71,54),(177,97,48),(231,55,50),(295,77,45)], &[(S,90,16),(T,201,97),(H,210,16),(W,272,124)]),
    ("СТЕКЛЯННАЯ МАТКА", &[(170,214)], &[(65,49,41),(131,77,43),(175,47,38),(220,77,43),(287,49,36)], &[(Boss,259,119)]),

    // Refinery: alternating high/low cover and defended approaches.
    ("ШЛАКОВЫЙ ШЛЮЗ", &[(103,142),(231,272)], &[(57,44,43),(147,57,38),(189,84,38),(246,43,32),(303,69,37)], &[(S,174,16),(H,211,16),(T,321,69)]),
    ("ЗУБЬЯ ГОРНА", &[(77,121),(176,219),(276,319)], &[(87,43,35),(136,68,37),(185,47,43),(238,76,36),(287,42,35)], &[(T,154,68),(W,197,113),(S,245,16),(T,305,42)]),
    ("ГАЛЕРЕЯ МОЛОТОВ", &[(146,197)], &[(64,48,60),(128,76,41),(187,45,38),(220,72,48),(291,50,57)], &[(S,109,16),(W,182,117),(T,243,72),(S,304,16)]),
    ("УГОЛЬНЫЙ ЗИГЗАГ", &[(108,152),(269,312)], &[(102,43,38),(153,69,37),(199,97,46),(241,62,47),(305,40,37)], &[(R,81,16),(H,171,16),(T,226,97),(W,281,118),(S,335,16)]),
    ("ПАСТЬ ПЕЧИ", &[(117,159),(208,254),(296,334)], &[(53,45,41),(106,73,48),(170,46,40),(222,68,34),(258,43,36),(298,71,35)], &[(S,90,16),(T,130,73),(W,233,128),(T,278,43),(H,350,16)]),
    ("КОНВЕЙЕР ШЛАКА", &[(92,134),(194,238),(292,330)], &[(88,44,46),(143,69,43),(195,44,45),(250,75,37),(297,50,42)], &[(S,159,16),(W,219,121),(T,267,75),(H,351,16)]),
    ("ЗАПАСНОЙ КОВШ", &[(150,198)], &[(59,45,48),(110,70,46),(160,94,43),(205,69,42),(258,44,71)], &[(S,93,16),(T,182,94),(W,257,122),(H,295,16)]),
    ("ТЯГОВЫЙ КОЛОДЕЦ", &[(102,147),(252,300)], &[(86,45,54),(153,72,42),(204,98,39),(256,49,49),(311,73,36)], &[(T,111,45),(S,183,16),(W,239,135),(T,331,73)]),
    ("АНКЕРНЫЕ ЦЕПИ", &[(78,117),(168,207),(267,303)], &[(73,43,51),(132,69,40),(178,45,41),(227,72,41),(275,47,39),(318,73,33)], &[(H,146,16),(T,247,72),(S,244,16),(W,288,124),(T,334,73)]),
    ("ГОРЯЧИЙ ОТСТОЙНИК", &[(128,174),(204,246)], &[(64,45,52),(120,72,48),(176,45,34),(216,71,45),(276,48,59)], &[(S,94,16),(T,143,72),(W,228,123),(H,300,16),(S,331,16)]),
    ("БРОНЕВОЙ ШЛЮЗ", &[(96,132),(170,216),(277,323)], &[(82,45,47),(141,69,40),(192,48,40),(238,76,45),(295,49,51)], &[(S,151,16),(T,160,69),(W,215,132),(S,252,16),(T,320,49)]),
    ("ШЛАКОВЫЙ ДВИГАТЕЛЬ", &[(96,132),(251,287)], &[(83,46,48),(161,69,62),(258,46,48)], &[(Boss,209,16)]),

    // Summit: tighter landings and mixed squads, with safe staging at both doors.
    ("ЛИВНЁВКА", &[(97,143),(243,286)], &[(56,40,35),(127,65,41),(181,88,42),(237,50,37),(284,74,50)], &[(W,127,116),(S,171,16),(H,216,16),(T,311,74)]),
    ("ДУГОВАЯ РЕШЁТКА", &[(65,104),(169,216),(277,317)], &[(73,49,37),(124,73,42),(181,45,36),(224,76,42),(280,49,37)], &[(R,132,16),(W,178,126),(T,248,76),(W,295,119),(S,348,16)]),
    ("АВАРИЙНЫЙ ПОДЪЁМ", &[(137,181),(201,234),(283,324)], &[(53,46,44),(105,73,43),(158,99,44),(215,71,40),(261,44,44),(316,68,40)], &[(T,125,73),(W,193,145),(W,252,116),(S,260,16),(T,335,68)]),
    ("ТЁМНЫЙ МОСТ", &[(82,125),(144,189),(243,289)], &[(68,45,41),(117,71,38),(164,45,38),(211,71,41),(260,49,43),(317,76,36)], &[(R,56,16),(S,216,16),(T,139,71),(W,248,128),(T,334,76)]),
    ("ПОСЛЕДНИЙ ЗАТВОР", &[(120,167),(210,255),(288,331)], &[(61,45,43),(110,73,43),(166,47,39),(220,72,38),(260,45,39),(313,69,40)], &[(S,94,16),(T,130,73),(W,214,124),(H,274,16),(T,335,69),(S,354,16)]),
    ("СЕТКА ГРОМООТВОДОВ", &[(83,122),(156,201),(264,308)], &[(78,46,46),(129,72,39),(178,45,43),(225,74,40),(271,49,46),(322,74,32)], &[(W,137,123),(S,233,16),(T,245,74),(H,330,16),(T,337,74)]),
    ("МАЧТА СВЯЗИ", &[(114,157),(224,269)], &[(66,44,45),(116,67,44),(168,93,47),(230,68,43),(282,44,59)], &[(T,136,67),(W,200,138),(W,269,118),(S,301,16),(H,331,16)]),
    ("ПЕРЕХВАТЧИК", &[(132,176),(196,235),(281,324)], &[(69,45,48),(124,73,45),(178,49,46),(221,78,40),(263,48,49),(320,76,36)], &[(S,103,16),(T,145,73),(W,233,130),(S,268,16),(T,341,76)]),
    ("РАЗРЯДНАЯ ШАХТА", &[(71,112),(175,214),(248,290)], &[(75,45,48),(129,74,43),(178,49,43),(220,82,42),(274,51,47),(324,77,30)], &[(H,139,16),(T,150,74),(W,248,129),(T,300,51),(S,319,16)]),
    ("ИСКРОВОЙ УЗЕЛ", &[(99,147),(211,257),(296,336)], &[(63,47,44),(113,76,44),(165,100,46),(226,73,42),(270,46,40),(320,76,33)], &[(S,81,16),(T,185,100),(W,245,132),(H,277,16),(T,337,76),(S,352,16)]),
    ("ПОДСТАНЦИЯ БУРИ", &[(86,129),(159,203),(270,313)], &[(83,44,49),(130,70,41),(180,46,41),(225,77,48),(279,49,41),(323,78,32)], &[(T,150,70),(S,144,16),(W,206,133),(T,254,77),(S,249,16),(H,341,16)]),
    ("ГРОЗОВОЕ ЯДРО", &[(79,119),(269,309)], &[(65,48,61),(133,76,48),(175,104,34),(203,76,48),(258,48,61)], &[(Boss,243,116)]),
];

pub fn room(index: usize) -> Room {
    let (name, gaps, ledges, enemies) = LAYOUTS[index];
    let mut platforms = Vec::with_capacity(gaps.len() + 1 + ledges.len());
    let mut hazards = Vec::with_capacity(gaps.len());
    let mut left = 0;
    for &(a, b) in gaps {
        platforms.push(Block {
            x: left as f32,
            y: 0.0,
            w: (a - left) as f32,
            h: 16.0,
        });
        hazards.push(Block {
            x: a as f32 + 2.0,
            y: 0.0,
            w: (b - a) as f32 - 4.0,
            h: 9.0,
        });
        left = b;
    }
    platforms.push(Block {
        x: left as f32,
        y: 0.0,
        w: (384 - left) as f32,
        h: 16.0,
    });
    platforms.extend(ledges.iter().map(|&(x, top, w)| Block {
        x: x as f32,
        y: top as f32 - 8.0,
        w: w as f32,
        h: 8.0,
    }));
    let enemies = enemies
        .iter()
        .map(|&(kind, x, y)| Spawn {
            kind,
            x: x as f32,
            y: y as f32,
        })
        .collect();
    Room {
        name,
        sector: index / SECTOR_LEN,
        platforms,
        hazards,
        enemies,
        spawn: (20.0, 16.0),
        exit: (364.0, 16.0),
    }
}

/// Route 0 uses the standard room. Pressure (1) reverses the assault angles
/// without changing doors. Cache (2) trades the normal floor plan for the
/// next eligible layout in the sector and adds an aerial guard.
pub fn routed_room(index: usize, route: usize) -> Room {
    let local = index % SECTOR_LEN;
    if index == 0 || local == SECTOR_LEN - 1 {
        return room(index);
    }
    match route {
        1 => {
            let mut r = room(index);
            for b in r.platforms.iter_mut().chain(&mut r.hazards) {
                b.x = 384.0 - (b.x + b.w);
            }
            // Keep the new entry pocket free of floor rushers. Moving these
            // only within their reflected floor island preserves their footing.
            for s in &mut r.enemies {
                s.x = 384.0 - s.x;
                if s.y == 16.0 && s.kind != W && s.x < 52.0 {
                    let end = r
                        .platforms
                        .iter()
                        .find(|b| b.x == 0.0 && b.y == 0.0)
                        .map_or(52.0, |b| b.w);
                    s.x = 52.0_f32.min(end - 8.0).max(s.x);
                }
            }
            r.platforms
                .sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
            r.hazards.sort_by(|a, b| a.x.total_cmp(&b.x));
            r
        }
        2 => {
            let start = index - local;
            let next = if local == SECTOR_LEN - 2 {
                1
            } else {
                local + 1
            };
            let mut r = room(start + next);
            r.enemies.push(Spawn {
                kind: W,
                x: 192.0,
                y: 157.0,
            });
            r
        }
        _ => room(index),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn all_routes_keep_safe_doors_and_sector_bosses() {
        for i in 0..ROOM_COUNT {
            let standard = room(i);
            let fixed = i == 0 || i % SECTOR_LEN == SECTOR_LEN - 1;
            for route in 0..=2 {
                let r = routed_room(i, route);
                assert_eq!(r.sector, standard.sector);
                assert_eq!((r.spawn, r.exit), (standard.spawn, standard.exit));
                assert_eq!(
                    r.enemies.iter().filter(|e| e.kind == Boss).count(),
                    usize::from(i % SECTOR_LEN == SECTOR_LEN - 1)
                );
                for (x, y) in [r.spawn, r.exit] {
                    assert!(
                        r.platforms
                            .iter()
                            .any(|b| b.x <= x - 8.0 && b.x + b.w >= x + 8.0 && b.y + b.h == y)
                    );
                    assert!(!r.platforms.iter().any(|b| b.x < x + 8.0
                        && b.x + b.w > x - 8.0
                        && b.y < y + 20.0
                        && b.y + b.h > y));
                    assert!(
                        !r.hazards
                            .iter()
                            .any(|b| b.x < x + 8.0 && b.x + b.w > x - 8.0)
                    );
                    if (x, y) == r.spawn {
                        assert!(
                            !r.enemies
                                .iter()
                                .any(|e| (e.x - x).abs() < 18.0 && (e.y - y).abs() < 20.0)
                        );
                    }
                }
                for e in &r.enemies {
                    if !matches!(e.kind, W | Boss) {
                        assert!(
                            r.platforms
                                .iter()
                                .any(|b| b.x <= e.x && b.x + b.w >= e.x && b.y + b.h == e.y),
                            "{}: {e:?}",
                            r.name
                        );
                    }
                }
                if route == 0 || fixed {
                    assert_eq!(r.name, standard.name);
                    assert_eq!(r.platforms, standard.platforms);
                    assert_eq!(r.hazards, standard.hazards);
                    assert!(
                        r.enemies
                            .iter()
                            .map(|e| (e.kind, e.x, e.y))
                            .eq(standard.enemies.iter().map(|e| (e.kind, e.x, e.y)))
                    );
                } else {
                    assert!(standard.platforms.iter().any(|b| !r.platforms.contains(b)));
                    if route == 1 {
                        assert_eq!(r.enemies.len(), standard.enemies.len());
                        assert!(
                            r.enemies
                                .iter()
                                .zip(&standard.enemies)
                                .any(|(a, b)| a.x != b.x)
                        );
                    } else {
                        assert_ne!(r.name, standard.name);
                        assert_eq!(r.enemies.last().unwrap().kind, W);
                    }
                }
            }
        }
    }

    #[test]
    fn authored_rooms_have_safe_endpoints_and_ground_routes() {
        let mut names = HashSet::new();
        let mut patterns = HashSet::new();
        let mut bosses = 0;
        for i in 0..ROOM_COUNT {
            let r = room(i);
            assert!(names.insert(r.name));
            assert!(patterns.insert(LAYOUTS[i].2));
            assert_eq!(r.sector, i / SECTOR_LEN);
            let inside = |(x, y): (f32, f32)| x >= 10.0 && x <= 374.0 && y >= 16.0 && y <= 168.0;
            assert!(inside(r.spawn) && inside(r.exit));
            for s in &r.enemies {
                assert!(inside((s.x, s.y)), "{}: {s:?}", r.name);
                if s.kind != W && s.kind != Boss {
                    assert!(
                        r.platforms
                            .iter()
                            .any(|b| s.x >= b.x && s.x <= b.x + b.w && s.y == b.y + b.h),
                        "{}: {s:?}",
                        r.name
                    );
                }
            }
            let n = r.enemies.iter().filter(|s| s.kind == Boss).count();
            assert_eq!(n, usize::from(i % SECTOR_LEN == SECTOR_LEN - 1));
            bosses += n;
            for b in r.platforms.iter().chain(&r.hazards) {
                assert!(b.x >= 0.0 && b.y >= 0.0 && b.w > 0.0 && b.h > 0.0);
                assert!(b.x + b.w <= 384.0 && b.y + b.h < 192.0);
            }
            let floor: Vec<_> = r.platforms.iter().filter(|b| b.y == 0.0).collect();
            assert_eq!(floor[0].x, 0.0);
            assert_eq!(floor.last().unwrap().x + floor.last().unwrap().w, 384.0);
            for (p, h) in floor.windows(2).zip(&r.hazards) {
                let edge = p[0].x + p[0].w;
                assert!((25.0..55.0).contains(&(p[1].x - edge)));
                assert!(p[0].w >= 18.0 && p[1].w >= 18.0);
                assert!(h.x > edge && h.x + h.w < p[1].x);
            }
        }
        assert_eq!(bosses, 4);
    }
}
