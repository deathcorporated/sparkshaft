// SPDX-License-Identifier: GPL-3.0-only
use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Door {
    pub x: f32,
    pub y: f32,
    pub color: u32,
    pub label: &'static str,
    pub route: u8,
}

fn mixed(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}
impl Run {
    fn room_random(&self, n: usize, salt: u64) -> u64 {
        mixed(
            self.run_seed
                .wrapping_add((n as u64).wrapping_mul(0x9e3779b97f4a7c15))
                .wrapping_add(salt),
        )
    }
    fn special_at(&self, n: usize) -> u8 {
        if self.run_seed == 0 || !self.is_campaign() || n >= ROOM_COUNT {
            return 0;
        }
        if n % 12 == 11 {
            return 4;
        }
        if n % 12 == 5 {
            return 2;
        }
        if n < 3 {
            return 0;
        }
        let r = self.room_random(n, 11) % 100;
        if r < 24 && n % 4 == 1 {
            2
        } else if (24..36).contains(&r) {
            1
        } else {
            0
        }
    }
    pub fn bench_spot(&self) -> (f32, f32) {
        (288., 172.)
    }
    pub fn case_spot(&self) -> (f32, f32) {
        (192., 98.)
    }
    pub fn crate_spot(&self) -> (f32, f32) {
        for p in [
            (96., 179.),
            (105., 190.),
            (284., 184.),
            (149., 172.),
            (226., 172.),
        ] {
            if !inside_cover(&self.layout.cover, p.0, p.1, 10.) {
                return p;
            }
        }
        (192., 181.)
    }
    pub fn room_doors(&self) -> Vec<Door> {
        let n = self.room + 1;
        let special = self.special_at(n);
        let boss = self.endless_floor > 0 && self.endless_floor.saturating_add(1) % 6 == 0;
        let d = |x, color, label, route| Door {
            x,
            y: 66.,
            color,
            label,
            route,
        };
        match special {
            1 => return vec![d(192., 0xe9bc5a, "ЗАЛ С КЕЙСОМ", 0)],
            2 => return vec![d(192., 0xd48455, "МАСТЕРСКАЯ", 0)],
            4 => return vec![d(192., 0xe45a62, "БОСС", 0)],
            _ if boss => return vec![d(192., 0xe45a62, "СТРАЖ СПУСКА", 0)],
            _ => {}
        }
        let mut v = vec![
            d(62., 0x78cad4, "ШТОЛЬНЯ", 0),
            d(151., 0xd77657, "ПЕРЕГРУЗКА", 1),
            d(241., 0xeac564, "ТАЙНИК", 2),
        ];
        if self.is_campaign() && n >= 3 && n < ROOM_COUNT && self.room_random(n, 29) % 100 < 36 {
            v.push(d(330., 0xd79cfa, "РАДУЖНЫЙ ПРОХОД", 3));
        }
        v
    }
    pub fn nearest_door(&self) -> Option<Door> {
        self.room_doors()
            .into_iter()
            .map(|d| (d, dist2(self.px - d.x, self.py - d.y)))
            .filter(|&(d, n)| {
                n <= 28. * 28. && line_clear(&self.layout.cover, (self.px, self.py), (d.x, d.y))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(d, _)| d)
    }
    pub(super) fn feedback_layout(&mut self, n: usize, route: u8, mut layout: Layout) -> Layout {
        self.special_room = self.special_at(n);
        if self.special_room == 4 {
            self.special_room = 0;
        }
        self.side_event = 255;
        self.contour = Default::default();
        if self.special_room == 0 && self.is_campaign() && self.run_seed != 0 && route == 3 {
            self.side_event = (self.room_random(n, 57) % 12) as u8;
            self.special_room = 3;
            if let Some(l) = crate::side_rooms::layout(self.side_event as usize, layout.zone) {
                layout = l;
            }
        }
        if matches!(self.special_room, 1 | 2) {
            layout.title = if self.special_room == 1 {
                "ЗАЛ С КЕЙСОМ"
            } else {
                "МЕДНАЯ МАСТЕРСКАЯ"
            };
            layout.spawn.clear();
            layout.cover.clear();
            layout.rest = true;
        }
        layout
    }
    pub(super) fn field_step(&mut self, i: Input) {
        let (dx, dy) = unit(i.dx.signum() as f32, i.dy.signum() as f32);
        move_body(
            &self.layout.cover,
            &mut self.px,
            &mut self.py,
            dx * 2.35,
            dy * 2.35,
            PLAYER_R,
        );
        if i.forge
            && self.side_event == side_contour::EVENT
            && let Some(panel) = side_contour::Contour::near(self.px, self.py)
        {
            self.contour.press(
                panel,
                side_contour::Contour::order(self.run_seed, self.room),
            );
            return;
        }
        let near = |p: (f32, f32)| dist2(self.px - p.0, self.py - p.1) < 28. * 28.;
        if i.forge
            && self.forge_available()
            && near(self.bench_spot())
            && self.fusion.open(self.room + 1, true, self.layout.boss)
        {
            self.bench_ui = true;
            self.bench_cursor = 7;
            self.bench_draft = Default::default();
            self.bench_notice = 0;
            return;
        }
        if self.has_case()
            && !self.case_taken
            && near(self.case_spot())
            && (i.forge || i.loot_scrap)
        {
            self.case_action = if i.loot_scrap { 2 } else { 1 };
            return;
        }
        if i.forge
            && self.fusion.slots.iter().any(Option::is_none)
            && near(self.crate_spot())
            && self.fusion.restock_empty().is_some()
        {
            self.field_notice = 1;
            return;
        }
        if i.confirm
            && let Some(d) = self.nearest_door()
        {
            self.next_route = d.route;
            self.transit = TRANSIT;
            self.mode = Mode::Transit;
        }
    }
    pub fn has_case(&self) -> bool {
        self.special_room == 1 || self.special_room == 3 && self.layout.rest
    }
    pub fn chest_roll(&self) -> (u8, u64) {
        let rng = self.room_random(self.room, 719);
        if self.special_room == 3 {
            let bonus = crate::side_rooms::EVENTS
                .get(self.side_event as usize)
                .map_or(0, |e| e.bonus);
            if bonus != 0 {
                return (
                    match bonus {
                        1 => 4,
                        2 => 3,
                        _ => 5,
                    },
                    rng,
                );
            }
        }
        (
            match rng % 100 {
                0 => 2,
                1..=42 => 1,
                43..=54 => 3,
                _ => 0,
            },
            rng,
        )
    }
    pub fn apply_kit(&mut self, family: usize) -> usize {
        if self.upgrade_kits == 0 || family >= crate::delve_build::FAMILY_COUNT {
            return 0;
        }
        use crate::delve_build::RANKS;
        let mut count = 0;
        for chip in family * RANKS..(family + 1) * RANKS {
            if count == 3 {
                break;
            }
            if !self.build.owned[chip]
                && Build::unlock_room(chip).is_some_and(|gate| {
                    gate <= if self.mode == Mode::Fight && self.is_campaign() {
                        self.room
                    } else {
                        self.earned_depth()
                    }
                })
            {
                self.build.owned[chip] = true;
                count += 1;
            }
        }
        if count > 0 {
            self.upgrade_kits -= 1;
        }
        count
    }
    pub fn equip_spare(&mut self, i: usize) -> bool {
        let Some(id) = self.spare_guns.get(i).copied().flatten() else {
            return false;
        };
        let active = self.weapon.min(2);
        self.spare_guns[i] = Some(self.gun_ids[active]);
        self.gun_ids[active] = id;
        true
    }
    pub fn place_found_gun(&mut self, id: u8) -> bool {
        if self.fusion.slots.iter().any(Option::is_none)
            && let Some(frame) = self.fusion.restock_empty()
        {
            self.gun_ids[frame.index()] = id;
            return true;
        }
        if let Some(slot) = self.spare_guns.iter_mut().find(|s| s.is_none()) {
            *slot = Some(id);
            true
        } else {
            false
        }
    }
    pub fn resume_seeded(&mut self, n: usize, route: u8, difficulty: u8, seed: u64) {
        self.difficulty = difficulty.clamp(1, 9);
        self.run_seed = seed;
        self.enter(n, route);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seeded_rooms_recognize_boss_workshop_case_and_all_events() {
        let mut r = Run::new();
        let mut seen = [false; 12];
        let mut chest_seen = false;
        for seed in 1..220 {
            r.run_seed = seed;
            for n in 3..47 {
                r.room = n - 1;
                let list = r.room_doors();
                if n % 12 == 11 {
                    assert_eq!(list.len(), 1);
                    assert_eq!(list[0].label, "БОСС");
                }
                if n % 12 == 5 {
                    assert_eq!(list.len(), 1);
                    assert_eq!(list[0].label, "МАСТЕРСКАЯ");
                }
                if list.len() == 1 && list[0].label == "ЗАЛ С КЕЙСОМ" {
                    chest_seen = true;
                    let level = r.feedback_layout(n, 0, room(n, 0));
                    assert!(level.spawn.is_empty());
                }
                if list.len() == 4 {
                    let level = r.feedback_layout(n, 3, room(n, 0));
                    seen[r.side_event as usize] = true;
                    assert_eq!(
                        level.rest,
                        crate::side_rooms::EVENTS[r.side_event as usize].peaceful
                    );
                }
            }
        }
        assert!(seen.into_iter().all(|v| v) && chest_seen);
    }

    #[test]
    fn physical_restock_and_door_are_not_remote_menu_actions() {
        let mut r = Run::new();
        r.resume_seeded(5, 0, 1, 13);
        assert!(r.forge_available() && r.enemies.is_empty());
        r.step(Input {
            forge: true,
            ..Default::default()
        });
        assert!(!r.bench_ui);
        (r.px, r.py) = r.bench_spot();
        r.step(Input {
            forge: true,
            ..Default::default()
        });
        assert!(r.bench_ui);
        r.step(Input {
            forge: true,
            ..Default::default()
        });
        r.step(Input {
            confirm: true,
            ..Default::default()
        });
        assert_eq!(r.mode, Mode::Fork);
        let d = r.room_doors()[0];
        (r.px, r.py) = (d.x, d.y);
        r.step(Input {
            confirm: true,
            ..Default::default()
        });
        assert_eq!(r.mode, Mode::Transit);
    }
}

#[cfg(test)]
mod contour_test {
    use super::*;
    #[test]
    fn real_input_calibrates_optional_contour_and_reentry_resets() {
        let mut r = Run::new();
        let seed = (1..1000)
            .find(|&s| {
                r.resume_seeded(7, 3, 1, s);
                r.side_event == side_contour::EVENT
            })
            .unwrap();
        let order = side_contour::Contour::order(seed, 7);
        let exits = r.room_doors();
        let original_chest = r.chest_roll();
        let push = |r: &mut Run, n: usize| {
            let (x, y) = side_contour::PANELS[n];
            assert!(!inside_cover(&r.layout.cover, x as f32, y as f32, PLAYER_R));
            (r.px, r.py) = (x as f32, y as f32);
            r.step(Input {
                forge: true,
                ..Default::default()
            });
        };
        push(&mut r, order[1]);
        assert!(r.contour.fault);
        for n in order {
            push(&mut r, n);
        }
        assert_eq!(r.contour.progress, 3);
        assert_eq!(r.chest_roll(), original_chest);
        assert_eq!(r.room_doors(), exits);
        r.resume_seeded(7, 3, 1, seed);
        assert_eq!(r.contour, Default::default());
    }
}
