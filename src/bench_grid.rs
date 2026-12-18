// SPDX-License-Identifier: GPL-3.0-only
//! A draft reserves existing storage cells. Only confirm writes to inventory.
use super::*;
use crate::delve_forge::Weapon;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BenchSource {
    Equipped(usize),
    Reserve,
    Spare(usize),
    Relic(Item),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BenchSocket {
    Base = 0,
    Donor = 1,
    Relic = 2,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct BenchDraft {
    pub loaded: [Option<BenchSource>; 3],
    target: Option<BenchSocket>,
}
impl BenchDraft {
    pub fn target_index(&self) -> Option<usize> {
        self.target.map(|socket| socket as usize)
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BenchPreview {
    pub gun: FusedGun,
    pub gun_id: usize,
    pub donor_id: Option<usize>,
    model_ids: [crate::gun_catalog::GunId; 3],
}

pub const SOURCES: [BenchSource; 10] = [
    BenchSource::Equipped(0),
    BenchSource::Equipped(1),
    BenchSource::Reserve,
    BenchSource::Relic(Item::RingEtching),
    BenchSource::Relic(Item::MarkSeal),
    BenchSource::Relic(Item::SpellSpark),
    BenchSource::Spare(0),
    BenchSource::Spare(1),
    BenchSource::Spare(2),
    BenchSource::Spare(3),
];

fn chassis(n: usize) -> Option<Weapon> {
    [Weapon::Impulse, Weapon::Fan, Weapon::Drill]
        .get(n)
        .copied()
}

impl Run {
    pub fn bench_gun_source(&self, source: BenchSource) -> Option<(FusedGun, usize)> {
        match source {
            BenchSource::Equipped(i) => {
                let gun = self.fusion.slots.get(i).copied().flatten()?;
                Some((gun, usize::from(self.gun_ids[gun.weapon.index()])))
            }
            BenchSource::Reserve => {
                let w = self.fusion.reserve()?;
                Some((FusedGun::plain(w), w.index()))
            }
            BenchSource::Spare(i) => {
                let id = usize::from(self.spare_guns.get(i).copied().flatten()?);
                let gun = self
                    .spare_gun_meta
                    .get(i)?
                    .map(|meta| meta.gun)
                    .unwrap_or(FusedGun::plain(chassis(GUNS.get(id)?.chassis)?));
                Some((gun, id))
            }
            BenchSource::Relic(_) => None,
        }
    }

    fn bench_source_models(
        &self,
        src: BenchSource,
    ) -> Option<(FusedGun, usize, [crate::gun_catalog::GunId; 3])> {
        let (gun, id) = self.bench_gun_source(src)?;
        let mut models = match src {
            BenchSource::Equipped(i) => self.equipped_models(i)?,
            BenchSource::Spare(i) => self.spare_gun_meta[i].map_or([0, 1, 2], |g| g.model_ids),
            _ => [0, 1, 2],
        };
        models[gun.weapon.index()] = crate::gun_catalog::GunId::try_from(id).ok()?;
        Some((gun, id, models))
    }

    pub fn bench_source_relic(&self, source: BenchSource) -> Option<Item> {
        let BenchSource::Relic(item) = source else {
            return None;
        };
        let bit = Fusion::relic_bit(item)?;
        (self.fusion.held_relics() & bit != 0).then_some(item)
    }

    pub fn bench_transfer(
        &mut self,
        src: BenchSource,
        dst: BenchSocket,
    ) -> Result<(), FusionError> {
        if !self.bench_ui || !self.fusion.bench_open() {
            return Err(FusionError::NoBench);
        }
        if self.bench_draft.loaded[dst as usize].is_some()
            || self.bench_draft.loaded.contains(&Some(src))
        {
            return Err(FusionError::Occupied);
        }
        match dst {
            BenchSocket::Base
                if !matches!(src, BenchSource::Equipped(_) | BenchSource::Spare(_)) =>
            {
                return Err(FusionError::MissingGun);
            }
            BenchSocket::Base | BenchSocket::Donor if self.bench_gun_source(src).is_none() => {
                return Err(FusionError::MissingGun);
            }
            BenchSocket::Relic if self.bench_source_relic(src).is_none() => {
                return Err(FusionError::MissingRelic);
            }
            _ => (),
        }
        self.bench_draft.loaded[dst as usize] = Some(src);
        self.bench_draft.target = None;
        Ok(())
    }

    pub fn bench_unload(&mut self, socket: BenchSocket) -> Option<BenchSource> {
        self.bench_draft.loaded[socket as usize].take()
    }

    pub fn bench_preview(&self) -> Result<BenchPreview, FusionError> {
        if !self.bench_ui || !self.fusion.bench_open() {
            return Err(FusionError::NoBench);
        }
        if self.fusion.remaining() == 0 {
            return Err(FusionError::Spent);
        }
        let [base, donor, relic] = self.bench_draft.loaded;
        let base = base.ok_or(FusionError::MissingGun)?;
        let (mut gun, gun_id, mut model_ids) = self
            .bench_source_models(base)
            .ok_or(FusionError::MissingGun)?;
        if donor.is_some() == relic.is_some() {
            return Err(FusionError::Slot);
        }
        let mut donor_id = None;
        if let Some(src) = donor {
            let (b, id, donor_models) = self
                .bench_source_models(src)
                .ok_or(FusionError::MissingGun)?;
            // A bag result is storable without touching shared active model IDs,
            // but do not let the weld remove the last equipped gun.
            if matches!(base, BenchSource::Spare(_))
                && matches!(src, BenchSource::Equipped(_))
                && self.fusion.slots.iter().flatten().count() <= 1
            {
                return Err(FusionError::Occupied);
            }
            let mut gained = false;
            for (d, &id) in donor_models.iter().enumerate() {
                if b.patterns & (1 << d) == 0
                    || model_ids
                        .iter()
                        .enumerate()
                        .any(|(i, &model)| gun.patterns & (1 << i) != 0 && model == id)
                {
                    continue;
                }
                let slot = std::iter::once(d)
                    .chain(0..3)
                    .find(|&slot| gun.patterns & (1 << slot) == 0)
                    .ok_or(FusionError::Occupied)?;
                gun.patterns |= 1 << slot;
                model_ids[slot] = id;
                gained = true;
            }
            if !gained && b.relics & !gun.relics == 0 {
                return Err(FusionError::AlreadyFused);
            }
            gun.relics |= b.relics;
            donor_id = Some(id);
        } else if let Some(src) = relic {
            let item = self
                .bench_source_relic(src)
                .ok_or(FusionError::MissingRelic)?;
            let bit = Fusion::relic_bit(item).ok_or(FusionError::NotRelic)?;
            if gun.relics & bit != 0 {
                return Err(FusionError::AlreadyFused);
            }
            gun.relics |= bit;
        }
        Ok(BenchPreview {
            gun,
            gun_id,
            donor_id,
            model_ids,
        })
    }

    pub fn bench_commit(&mut self) -> Result<(), FusionError> {
        let preview = self.bench_preview()?;
        let [Some(base), donor, relic] = self.bench_draft.loaded else {
            return Err(FusionError::MissingGun);
        };
        let consumed_relic = relic.and_then(|s| self.bench_source_relic(s));
        let outcome = self.fusion.fabricate()?;
        match donor {
            Some(BenchSource::Equipped(i)) => {
                if let Some(item) = self.fusion.slots[i].take() {
                    self.masterguns[item.weapon.index()] = u8::MAX;
                }
                self.equipped_gun_models[i] = None;
            }
            Some(BenchSource::Reserve) => self.fusion.consume_reserve(),
            Some(BenchSource::Spare(i)) => {
                self.spare_guns[i] = None;
                self.spare_gun_meta[i] = None;
            }
            _ => (),
        }
        if let Some(item) = consumed_relic {
            self.fusion.consume_held_relic(item);
        }
        match base {
            BenchSource::Equipped(i) => {
                self.fusion.slots[i] = Some(preview.gun);
                self.equipped_gun_models[i] = Some(preview.model_ids);
            }
            BenchSource::Spare(i) => {
                let master = self.spare_gun_meta[i].map_or(u8::MAX, |g| g.master);
                self.spare_gun_meta[i] = Some(super::inventory_arena::ArenaStoredGun {
                    gun: preview.gun,
                    master,
                    model_ids: preview.model_ids,
                });
            }
            _ => unreachable!("only usable bases enter the draft"),
        }
        self.bench_draft = BenchDraft::default();
        self.craft_count = self.craft_count.saturating_add(1);
        self.sync_weapon();
        if outcome.blue_burst {
            self.bench_burst = 60;
        }
        Ok(())
    }

    pub(super) fn bench_grid_step(&mut self, input: Input) {
        const FOCUS: [usize; 16] = [7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 0, 1, 2, 3, 5, 6];
        if let Some(n) = input.select.filter(|n| FOCUS.contains(n)) {
            self.bench_cursor = n;
        } else if input.nav != 0 {
            let index = FOCUS
                .iter()
                .position(|&n| n == self.bench_cursor)
                .unwrap_or(0) as i8;
            self.bench_cursor =
                FOCUS[(index + input.nav.signum()).rem_euclid(FOCUS.len() as i8) as usize];
        }
        if !input.confirm {
            return;
        }
        self.bench_notice = 0;
        match self.bench_cursor {
            0..=2 => {
                let socket =
                    [BenchSocket::Base, BenchSocket::Donor, BenchSocket::Relic][self.bench_cursor];
                self.bench_unload(socket);
                self.bench_draft.target = Some(socket);
            }
            3 => self.bench_notice = if self.bench_commit().is_ok() { 1 } else { 3 },
            5 => {
                self.bench_draft = Default::default();
                self.open_atelier();
            }
            6 => {
                self.bench_draft = Default::default();
                self.master_menu = true;
                self.master_sel = 0;
            }
            7..=16 => {
                let source = SOURCES[self.bench_cursor - 7];
                let destination = self.bench_draft.target.unwrap_or_else(|| match source {
                    BenchSource::Relic(_) => BenchSocket::Relic,
                    BenchSource::Equipped(_) | BenchSource::Spare(_)
                        if self.bench_draft.loaded[0].is_none() =>
                    {
                        BenchSocket::Base
                    }
                    _ => BenchSocket::Donor,
                });
                if self.bench_transfer(source, destination).is_err() {
                    self.bench_notice = 3;
                }
            }
            _ => (),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opened() -> Run {
        let mut run = Run::new();
        run.run_seed = 1;
        run.mode = Mode::Fork;
        assert!(run.fusion.open(6, false, false));
        run.bench_ui = true;
        run.bench_cursor = 7;
        run
    }
    fn key(r: &mut Run, index: usize) {
        r.step(Input {
            select: Some(index),
            confirm: true,
            ..Input::default()
        });
    }

    #[test]
    fn enter_reserves_previews_then_commits_once_with_full_bag() {
        let mut r = opened();
        r.spare_guns = [Some(3), Some(4), Some(6), Some(9)];
        let original = r.fusion.slots;
        key(&mut r, 7);
        key(&mut r, 8);
        assert_eq!(r.fusion.slots, original);
        assert_eq!(r.fusion.remaining(), 3);
        assert_eq!(r.bench_preview().unwrap().gun.patterns, 3);
        key(&mut r, 3);
        assert_eq!(r.fusion.remaining(), 2);
        assert_eq!(r.fusion.slots[0].unwrap().patterns, 3);
        assert_eq!(r.fusion.slots[1], None);
        assert_eq!(r.spare_guns, [Some(3), Some(4), Some(6), Some(9)]);
        key(&mut r, 3);
        assert_eq!(r.fusion.remaining(), 2);
    }

    #[test]
    fn withdraw_and_escape_never_overflow_or_consume_actual_gear() {
        let mut r = opened();
        r.spare_guns.fill(Some(3));
        r.fusion.award_relic(Item::RingEtching);
        let initial = r.fusion.encode();
        key(&mut r, 7);
        key(&mut r, 10);
        assert_eq!(r.bench_preview().unwrap().gun.relics, 1);
        key(&mut r, 2);
        assert!(r.bench_preview().is_err());
        key(&mut r, 10);
        r.step(Input {
            escape: true,
            ..Input::default()
        });
        assert_eq!(r.fusion.encode(), initial);
        assert_eq!(r.spare_guns, [Some(3); 4]);
        assert_eq!(r.bench_draft.loaded, [None; 3]);
    }

    #[test]
    fn identical_model_and_overfilled_recipe_do_not_spend_a_charge() {
        let mut r = opened();
        // Same model and no new socket cannot improve a base. A different
        // model sharing its authored chassis is now an independent pattern.
        r.spare_guns[0] = Some(0);
        r.fusion.award_relic(Item::RingEtching);
        key(&mut r, 7);
        key(&mut r, 13);
        assert_eq!(r.bench_preview(), Err(FusionError::AlreadyFused));
        key(&mut r, 3);
        assert_eq!(r.spare_guns[0], Some(0));
        key(&mut r, 1);
        key(&mut r, 8);
        key(&mut r, 10);
        assert_eq!(r.bench_preview(), Err(FusionError::Slot));
        key(&mut r, 3);
        assert_eq!(r.fusion.remaining(), 3);
        assert_eq!(r.fusion.held_relics(), 1);
    }
}

#[cfg(test)]
mod stored_tests {
    use super::*;
    #[test]
    fn parked_hybrid_donor_transfers_every_model_and_relic_once() {
        let mut r = Run::new();
        r.run_seed = 1;
        assert!(r.fusion.open(6, false, false));
        r.fusion.award_relic(Item::RingEtching);
        r.fusion.fuse_guns(1).unwrap();
        r.fusion.fuse_relic(1, Item::RingEtching).unwrap();
        r.fusion.claim_reserve(0).unwrap();
        r.gun_ids = [14, 20, 21];
        r.bag_transfer(5, 3).unwrap();
        r.gun_ids[0] = 0; // parked donor owns the old pattern snapshot
        r.bench_ui = true;
        r.bench_transfer(BenchSource::Equipped(0), BenchSocket::Base)
            .unwrap();
        r.bench_transfer(BenchSource::Spare(3), BenchSocket::Donor)
            .unwrap();
        let result = r.bench_preview().unwrap();
        assert_eq!(
            (result.gun.patterns, result.gun.relics, result.model_ids),
            (7, 1, [14, 20, 21])
        );
        r.bench_commit().unwrap();
        assert_eq!(r.fusion.slots[0], Some(result.gun));
        assert_eq!(r.equipped_models(0), Some([14, 20, 21]));
        assert_eq!(r.spare_guns[3], None);
        assert_eq!(r.spare_gun_meta[3], None);
        assert_eq!(r.fusion.remaining(), 0);
    }
    #[test]
    fn bag_base_welds_without_replacing_active_or_using_an_extra_bag_cell() {
        let mut r = Run::new();
        r.run_seed = 1;
        r.fusion.open(6, false, false);
        r.fusion.award_relic(Item::RingEtching);
        r.spare_guns = [Some(3); 4];
        r.bench_ui = true;
        let active = r.fusion.slots;
        r.bench_transfer(BenchSource::Spare(0), BenchSocket::Base)
            .unwrap();
        r.bench_transfer(BenchSource::Relic(Item::RingEtching), BenchSocket::Relic)
            .unwrap();
        r.bench_commit().unwrap();
        assert_eq!(r.fusion.slots, active);
        assert_eq!(r.spare_guns, [Some(3); 4]);
        assert_eq!(r.spare_gun_meta[0].unwrap().gun.relics, 1);
        assert_eq!(r.spare_gun_meta[0].unwrap().model_ids[0], 3);
        assert_eq!(r.fusion.held_relics(), 0);
    }
}
