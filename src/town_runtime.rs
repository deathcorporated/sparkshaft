// SPDX-License-Identifier: GPL-3.0-only
use sparkshaft::{
    town::{NPCS, Profile},
    town_contracts::CONTRACTS,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    None,
    Title,
    Resume,
    New,
    Contract(usize),
}

#[derive(Default, Debug, Clone, Copy)]
pub struct Keys {
    pub dx: i8,
    pub dy: i8,
    pub talk: bool,
    pub enter: bool,
    pub back: bool,
    pub select: Option<usize>,
    pub nav: i8,
    pub blueprints: bool,
}

pub struct Town {
    pub x: f32,
    pub y: f32,
    pub tick: u32,
    pub near: Option<usize>,
    pub dialog: Option<usize>,
    pub line: usize,
    pub contract_menu: bool,
    pub selected: usize,
    pub arsenal_menu: bool,
    pub arsenal_selected: usize,
    pub profile: Profile,
    pub master: sparkshaft::supercraft::MasterStock,
    pub master_built: u8,
    pub master_shop: bool,
    pub master_selected: usize,
    pub message: Option<&'static str>,
    pub resumable: bool,
    confirm_new: bool,
}
impl Default for Town {
    fn default() -> Self {
        Self {
            x: 192.,
            y: 180.,
            tick: 0,
            near: None,
            dialog: None,
            line: 0,
            contract_menu: false,
            selected: 0,
            arsenal_menu: false,
            arsenal_selected: 0,
            profile: Profile::default(),
            master: sparkshaft::supercraft::MasterStock::default(),
            master_built: 0,
            master_shop: false,
            master_selected: 0,
            message: None,
            resumable: false,
            confirm_new: false,
        }
    }
}
impl Town {
    pub fn reset_ui(&mut self, message: Option<&'static str>) {
        self.dialog = None;
        self.contract_menu = false;
        self.arsenal_menu = false;
        self.master_shop = false;
        self.message = message;
        self.confirm_new = false;
    }

    pub fn step(&mut self, k: Keys) -> Action {
        self.tick = self.tick.wrapping_add(1);
        if self.master_shop {
            if k.back {
                self.master_shop = false;
                self.message = None;
                return Action::None;
            }
            if let Some(i) = k.select.filter(|i| *i < 3) {
                self.master_selected = i;
                self.message = None;
            } else if k.nav != 0 {
                self.master_selected =
                    (self.master_selected as i32 + k.nav.signum() as i32).rem_euclid(3) as usize;
                self.message = None;
            }
            if k.enter {
                self.message = Some(
                    if self
                        .master
                        .buy(self.master_selected, &mut self.profile.tokens)
                    {
                        "ЧЕРТЁЖ КУПЛЕН"
                    } else {
                        "НЕ ХВАТАЕТ ЖЕТОНОВ ИЛИ ЧЕРТЁЖ УЖЕ ЕСТЬ"
                    },
                );
            }
            return Action::None;
        }
        if self.arsenal_menu {
            if k.back {
                self.arsenal_menu = false;
                return Action::None;
            }
            let delta = if k.nav != 0 {
                k.nav.signum() as i32
            } else if k.enter || k.talk {
                1
            } else {
                0
            };
            self.arsenal_selected = (self.arsenal_selected as i32 + delta)
                .rem_euclid(sparkshaft::gun_catalog::GUNS.len() as i32)
                as usize;
            return Action::None;
        }
        if self.contract_menu {
            if k.back {
                self.contract_menu = false;
                self.message = None;
                return Action::None;
            }
            if let Some(i) = k.select.filter(|i| *i < CONTRACTS.len()) {
                self.selected = i;
                self.message = None;
            } else if k.nav != 0 {
                self.selected = (self.selected as i32 + k.nav.signum() as i32)
                    .rem_euclid(CONTRACTS.len() as i32) as usize;
                self.message = None;
            }
            if k.enter {
                let c = &CONTRACTS[self.selected];
                if (self.profile.completed.count_ones() as usize) >= c.unlock {
                    return Action::Contract(self.selected);
                }
                self.message = Some("СНАЧАЛА ЗАКРОЙ РАННИЙ КОНТРАКТ");
            }
            return Action::None;
        }
        if let Some(n) = self.dialog {
            if n == 2 && k.blueprints {
                self.master_shop = true;
                self.master_selected = 0;
                self.message = None;
                return Action::None;
            }
            if k.back {
                self.reset_ui(None);
                return Action::None;
            }
            if k.talk {
                self.line = (self.line + 1) % NPCS[n].lines.len().max(1);
                self.message = None;
            }
            if n == 0 {
                match (k.select, k.enter, self.resumable) {
                    (Some(0), _, true) | (None, true, true) => return Action::Resume,
                    (Some(1), _, false) | (None, true, false) => return Action::New,
                    (Some(1), _, true) if self.confirm_new => return Action::New,
                    (Some(1), _, true) => {
                        self.confirm_new = true;
                        self.message = Some("ЕЩЁ РАЗ 2: ЗАМЕНИТЬ ТЕКУЩУЮ ВЫЛАЗКУ");
                    }
                    _ => {}
                }
            } else if k.enter {
                match n {
                    1..=3 => {
                        let bought = self.profile.buy(n - 1);
                        self.message = Some(if bought {
                            "КУПЛЕНО"
                        } else {
                            "НЕ ХВАТАЕТ ЖЕТОНОВ ИЛИ ДОСТИГНУТ ЛИМИТ"
                        });
                    }
                    4 | 5 => {
                        self.contract_menu = true;
                        self.selected = 0;
                        self.message = None;
                    }
                    7 => {
                        self.arsenal_menu = true;
                        self.message = None;
                    }
                    _ => self.line = (self.line + 1) % NPCS[n].lines.len().max(1),
                }
            }
            return Action::None;
        }
        if k.back {
            return Action::Title;
        }
        let (dx, dy) = (k.dx.signum() as f32, k.dy.signum() as f32);
        let speed = 2.15 / f32::hypot(dx, dy).max(1.);
        self.x = (self.x + dx * speed).clamp(23., 361.);
        self.y = (self.y + dy * speed).clamp(69., 188.);
        self.near = NPCS
            .iter()
            .enumerate()
            .map(|(i, n)| (i, (self.x - n.x as f32).hypot(self.y - n.y as f32)))
            .filter(|&(_, d)| d <= 23.)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i);
        if (k.enter || k.talk)
            && let Some(n) = self.near
        {
            self.dialog = Some(n);
            self.line = 0;
            self.message = None;
        }
        Action::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn talk_to_every_npc_and_buy_opening_medkit() {
        let mut h = Town::default();
        for (i, n) in NPCS.iter().enumerate() {
            h.reset_ui(None);
            h.x = n.x as f32;
            h.y = n.y as f32;
            h.step(Keys {
                talk: true,
                ..Default::default()
            });
            assert_eq!(h.dialog, Some(i));
            h.step(Keys {
                talk: true,
                ..Default::default()
            });
            assert_eq!(h.line, 1 % NPCS[i].lines.len());
        }
        h.dialog = Some(1);
        let before = h.profile.tokens;
        h.step(Keys {
            enter: true,
            ..Default::default()
        });
        assert!(h.profile.tokens < before);
        assert!(h.profile.medkits > 0);
    }
    #[test]
    fn gate_requires_explicit_second_new_press_and_board_gates_progress() {
        let mut h = Town {
            dialog: Some(0),
            resumable: true,
            ..Default::default()
        };
        let two = Keys {
            select: Some(1),
            ..Default::default()
        };
        assert_eq!(h.step(two), Action::None);
        assert_eq!(h.step(two), Action::New);
        h.dialog = Some(4);
        h.step(Keys {
            enter: true,
            ..Default::default()
        });
        assert!(h.contract_menu);
        assert_eq!(
            h.step(Keys {
                select: Some(5),
                enter: true,
                ..Default::default()
            }),
            Action::None
        );
        assert_eq!(
            h.step(Keys {
                select: Some(0),
                enter: true,
                ..Default::default()
            }),
            Action::Contract(0)
        );
    }
}
