// SPDX-License-Identifier: GPL-3.0-only
use crate::{
    delve::{Input, Run},
    gun_catalog::GUNS,
};

impl Run {
    pub(crate) fn open_atelier(&mut self) {
        self.atelier = true;
        self.atelier_browser = Default::default();
        self.atelier_sel = (self.active_gun_id() + 1) % GUNS.len();
        self.bench_notice = 0;
    }

    pub(crate) fn master_step(&mut self, i: Input) {
        use crate::supercraft::MASTERWORKS;
        if i.forge || i.escape {
            self.master_menu = false;
            self.bench_notice = 0;
            return;
        }
        if let Some(idx) = i.select.filter(|i| *i < MASTERWORKS.len()) {
            self.master_sel = idx;
            self.bench_notice = 0;
        } else if i.nav != 0 {
            self.master_sel = (self.master_sel as i32 + i.nav.signum() as i32)
                .rem_euclid(MASTERWORKS.len() as i32) as usize;
            self.bench_notice = 0;
        }
        if i.weapon_shift != 0 {
            self.shift_weapon();
        }
        if !i.confirm {
            return;
        }
        if self.masterguns[self.weapon] as usize == self.master_sel {
            self.bench_notice = 5;
            return;
        }
        let mut stock = self.master_stock.clone();
        if self.master_built & (1 << self.master_sel) == 0
            && !stock.consume(self.master_sel, self.room + 1, &self.build)
        {
            self.bench_notice = 6;
            return;
        }
        if let Ok(outcome) = self.fusion.fabricate() {
            self.master_stock = stock;
            self.master_built |= 1 << self.master_sel;
            self.masterguns[self.weapon] = self.master_sel as u8;
            self.craft_count = self.craft_count.saturating_add(1);
            self.master_menu = false;
            self.bench_notice = 1;
            if outcome.blue_burst {
                self.bench_burst = 60;
            }
        }
    }

    pub fn atelier_browse(&mut self, nav: crate::blueprint_browser::Nav) {
        if !self.atelier {
            return;
        }
        if let Some(id) =
            self.atelier_browser
                .choose(&GUNS, self.room.saturating_add(1), self.atelier_sel, nav)
        {
            self.atelier_sel = id;
        }
        self.bench_notice = 0;
    }

    pub(crate) fn atelier_step(&mut self, i: Input) {
        if i.forge || i.escape {
            self.atelier = false;
            self.bench_notice = 0;
            return;
        }
        if i.weapon_shift != 0 {
            self.shift_weapon();
        }
        if i.nav != 0 {
            self.atelier_browse(crate::blueprint_browser::Nav::Row(i.nav.signum()));
        }
        if !i.confirm {
            return;
        }
        let id = self.atelier_sel;
        let Some(spec) = GUNS.get(id) else {
            return;
        };
        if !crate::blueprint_browser::visible_ids(
            self.atelier_browser,
            &GUNS,
            self.room.saturating_add(1),
        )
        .any(|visible| visible == id)
        {
            return;
        }
        if spec.unlock > self.room.saturating_add(1) {
            self.bench_notice = 4;
            return;
        }
        if id == self.active_gun_id() {
            self.bench_notice = 5;
            return;
        }
        if let Ok(outcome) = self.fusion.fabricate() {
            self.gun_ids[self.weapon] = id as crate::gun_catalog::GunId;
            self.craft_count = self.craft_count.saturating_add(1);
            self.bench_notice = 1;
            self.atelier = false;
            if outcome.blue_burst {
                self.bench_burst = 60;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{delve::Mode, delve_build::Build};
    #[test]
    fn locked_recipe_does_not_consume_fusion_and_success_changes_gun() {
        let mut r = Run::from_checkpoint(5, 0, Build::default(), 6).unwrap();
        assert_eq!(r.mode, Mode::Fork);
        assert!(r.fusion.open(6, false, false));
        r.open_atelier();
        r.atelier_sel = GUNS.iter().position(|g| g.unlock > 6).unwrap();
        r.atelier_step(Input {
            confirm: true,
            ..Default::default()
        });
        assert_eq!(r.bench_notice, 4);
        assert_eq!(r.fusion.remaining(), 3);
        assert_eq!(r.active_gun_id(), 0);
        r.atelier_sel = GUNS
            .iter()
            .enumerate()
            .find(|&(i, g)| i >= 3 && g.unlock <= 6)
            .unwrap()
            .0;
        let made = r.atelier_sel;
        r.atelier_step(Input {
            confirm: true,
            ..Default::default()
        });
        assert_eq!(r.fusion.remaining(), 2);
        assert_eq!(r.active_gun_id(), made);
        assert!(!r.atelier);
    }
    #[test]
    fn superforge_bought_blueprint_four_relics_and_two_unchanged_synergies() {
        use crate::delve_build::{CHIPS, Effect};
        use crate::supercraft::master_synergies;
        let mut b = Build::default();
        for (depth, fx) in [
            (1, Effect::Bounce),
            (2, Effect::Pulse),
            (3, Effect::Chain),
            (7, Effect::Mark),
        ] {
            let i = CHIPS
                .iter()
                .position(|c| c.effect == fx && c.tier == 1)
                .unwrap();
            assert!(b.take(i, depth));
        }
        assert_eq!(master_synergies(0, &b), [true, true]);
        let old = b.owned;
        let mut r = Run::from_checkpoint(17, 0, b, 6).unwrap(); // camp 18
        assert!(r.fusion.open(18, false, false));
        let mut coins = 12;
        assert!(r.master_stock.buy(0, &mut coins));
        r.master_sel = 0;
        r.master_step(Input {
            confirm: true,
            ..Default::default()
        });
        assert_eq!(r.fusion.remaining(), 3);
        for id in 0..4 {
            assert!(r.master_stock.grant_contract(id));
        }
        r.master_step(Input {
            confirm: true,
            ..Default::default()
        });
        assert_eq!(r.fusion.remaining(), 2);
        assert_eq!(r.masterguns[0], 0);
        assert_eq!(r.master_stock.relics, [0; 4]);
        assert_eq!(r.build.owned, old);
        assert_eq!(r.master_built, 1);
    }
}
