// SPDX-License-Identifier: GPL-3.0-only
//! Physical arena gear. The numeric loot ID is preserved separately for old saves;
//! parked equipment additionally remembers its chassis, masterwork and donor models.

use super::Run;
use crate::{
    delve_forge::{FusedGun, Weapon},
    gun_catalog::{self, GUNS, GunId},
};

pub const HOTBAR_START: usize = 4;
pub const KIT_START: usize = 6;
pub const SLOT_COUNT: usize = 16;
const FRAMES: [Weapon; 3] = [Weapon::Impulse, Weapon::Fan, Weapon::Drill];
const UNSET_MASTER: u8 = 255;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ArenaStoredGun {
    pub gun: FusedGun,
    pub master: u8,
    pub model_ids: [GunId; 3],
}

impl ArenaStoredGun {
    fn plain(frame: Weapon, id: GunId, mut model_ids: [GunId; 3]) -> Self {
        model_ids[frame.index()] = id;
        Self {
            gun: FusedGun::plain(frame),
            master: UNSET_MASTER,
            model_ids,
        }
    }

    pub fn encode(self) -> String {
        format!(
            "{}.{}.{}.{}.{}.{}.{}",
            self.gun.weapon.index(),
            self.gun.patterns,
            self.gun.relics,
            self.master,
            self.model_ids[0],
            self.model_ids[1],
            self.model_ids[2]
        )
    }

    pub fn decode(token: &str, stored_id: Option<GunId>) -> Option<Option<Self>> {
        Self::decode_in_catalog(token, stored_id, GUNS.len())
    }

    pub fn decode_in_catalog(
        token: &str,
        stored_id: Option<GunId>,
        catalog_len: usize,
    ) -> Option<Option<Self>> {
        if token == "-" {
            return Some(None);
        }
        let mut p = token.split('.');
        let weapon = *FRAMES.get(p.next()?.parse::<usize>().ok()?)?;
        let patterns: u8 = p.next()?.parse().ok()?;
        let relics: u8 = p.next()?.parse().ok()?;
        let master: u8 = p.next()?.parse().ok()?;
        let mut model_ids = [0; 3];
        for id in &mut model_ids {
            *id = gun_catalog::parse_id(p.next()?, catalog_len)?;
        }
        if p.next().is_some()
            || patterns > 7
            || patterns & (1 << weapon.index()) == 0
            || relics > 7
            || (master != UNSET_MASTER
                && usize::from(master) >= crate::supercraft::MASTERWORKS.len())
            || Some(model_ids[weapon.index()]) != stored_id
        {
            return None;
        }
        Some(Some(Self {
            gun: FusedGun {
                weapon,
                patterns,
                relics,
            },
            master,
            model_ids,
        }))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArenaInventoryError {
    InvalidSlot,
    EmptySource,
    HotbarFull,
    BagFull,
    DestinationOccupied,
    LastWeapon,
    Incompatible,
    NoKitOrRank,
}

impl ArenaInventoryError {
    pub const fn notice(self) -> &'static str {
        match self {
            Self::InvalidSlot => "НУЖЕН СЛОТ В ДРУГОМ РЯДУ ОРУЖИЯ",
            Self::EmptySource => "СЛОТ ПУСТ",
            Self::HotbarFull => "НЕТ СВОБОДНОГО СЛОТА ОРУЖИЯ",
            Self::BagFull => "В СУМКЕ НЕТ МЕСТА",
            Self::DestinationOccupied => "СЛОТ ЗАНЯТ — ОБМЕНА НЕТ",
            Self::LastWeapon => "НЕЛЬЗЯ УБРАТЬ ПОСЛЕДНЕЕ ОРУЖИЕ",
            Self::Incompatible => "НЕТ СОВМЕСТИМОГО ШАССИ",
            Self::NoKitOrRank => "НЕТ МУФТЫ ИЛИ РАНГ ПОКА ЗАКРЫТ",
        }
    }
}

impl Run {
    pub fn equip_spare(&mut self, i: usize) -> bool {
        i < HOTBAR_START && self.bag_enter(i).is_ok()
    }

    pub fn bag_enter(&mut self, from: usize) -> Result<(), ArenaInventoryError> {
        use ArenaInventoryError::*;
        let to = match from {
            0..HOTBAR_START => {
                if self.spare_guns[from].is_none() {
                    return Err(EmptySource);
                }
                self.fusion
                    .slots
                    .iter()
                    .position(Option::is_none)
                    .map(|i| HOTBAR_START + i)
                    .ok_or(HotbarFull)?
            }
            HOTBAR_START..KIT_START => {
                self.can_stow(from - HOTBAR_START)?;
                self.spare_guns
                    .iter()
                    .position(Option::is_none)
                    .ok_or(BagFull)?
            }
            KIT_START..SLOT_COUNT => {
                return (self.apply_kit(from - KIT_START) > 0)
                    .then_some(())
                    .ok_or(NoKitOrRank);
            }
            _ => return Err(InvalidSlot),
        };
        self.bag_transfer(from, to)
    }

    /// Explicit drag destination. All fallible work comes before any mutation.
    pub fn bag_transfer(&mut self, from: usize, to: usize) -> Result<(), ArenaInventoryError> {
        use ArenaInventoryError::*;
        match (from, to) {
            (0..HOTBAR_START, HOTBAR_START..KIT_START) => {
                let id = self.spare_guns[from].ok_or(EmptySource)?;
                let dest = to - HOTBAR_START;
                if self.fusion.slots[dest].is_some() {
                    return Err(DestinationOccupied);
                }
                if let Some(stored) = self.spare_gun_meta[from] {
                    self.install_gear(dest, stored)?;
                } else {
                    self.install_plain(dest, id)?;
                }
                self.spare_guns[from] = None;
                self.spare_gun_meta[from] = None;
                Ok(())
            }
            (HOTBAR_START..KIT_START, 0..HOTBAR_START) => {
                let source = from - HOTBAR_START;
                let gun = self.can_stow(source)?;
                if self.spare_guns[to].is_some() {
                    return Err(DestinationOccupied);
                }
                let frame = gun.weapon.index();
                self.spare_guns[to] = Some(self.gun_ids[frame]);
                self.spare_gun_meta[to] = Some(ArenaStoredGun {
                    gun,
                    master: self.masterguns[frame],
                    model_ids: self.gun_ids,
                });
                self.fusion.slots[source] = None;
                self.masterguns[frame] = UNSET_MASTER;
                self.sync_weapon();
                Ok(())
            }
            _ => Err(InvalidSlot),
        }
    }

    fn can_stow(&self, source: usize) -> Result<FusedGun, ArenaInventoryError> {
        let gun = self.fusion.slots[source].ok_or(ArenaInventoryError::EmptySource)?;
        self.fusion.slots[1 - source]
            .is_some()
            .then_some(gun)
            .ok_or(ArenaInventoryError::LastWeapon)
    }

    fn install_plain(&mut self, dest: usize, id: GunId) -> Result<(), ArenaInventoryError> {
        let chassis = GUNS
            .get(usize::from(id))
            .ok_or(ArenaInventoryError::Incompatible)?
            .chassis;
        for k in 0..FRAMES.len() {
            let frame = FRAMES[(chassis + k) % FRAMES.len()];
            if self
                .install_gear(dest, ArenaStoredGun::plain(frame, id, self.gun_ids))
                .is_ok()
            {
                return Ok(());
            }
        }
        Err(ArenaInventoryError::Incompatible)
    }

    fn install_gear(
        &mut self,
        dest: usize,
        stored: ArenaStoredGun,
    ) -> Result<(), ArenaInventoryError> {
        let gun = stored.gun;
        let equipped = self.fusion.slots[1 - dest].ok_or(ArenaInventoryError::Incompatible)?;
        let conflicts_with_donor = (0..3).any(|i| {
            equipped.patterns & gun.patterns & (1 << i) != 0
                && self.gun_ids[i] != stored.model_ids[i]
        });
        let reserved = self
            .fusion
            .reserve()
            .is_some_and(|f| gun.patterns & (1 << f.index()) != 0);
        if equipped.weapon == gun.weapon
            || equipped.relics & gun.relics != 0
            || reserved
            || conflicts_with_donor
        {
            return Err(ArenaInventoryError::Incompatible);
        }
        for i in 0..3 {
            if gun.patterns & (1 << i) != 0 {
                self.gun_ids[i] = stored.model_ids[i];
            }
        }
        self.masterguns[gun.weapon.index()] = stored.master;
        self.fusion.slots[dest] = Some(gun);
        Ok(())
    }

    /// The safety crate cannot copy a chassis deliberately parked by the player.
    pub(super) fn restock_field_gun(&mut self) -> bool {
        if self.spare_gun_meta.iter().any(Option::is_some)
            && !self.fusion.reserve().is_some_and(|frame| {
                self.spare_gun_meta
                    .iter()
                    .flatten()
                    .all(|g| g.gun.patterns & (1 << frame.index()) == 0)
            })
        {
            return false;
        }
        if let Some(frame) = self.fusion.restock_empty() {
            self.masterguns[frame.index()] = UNSET_MASTER;
            true
        } else {
            false
        }
    }

    /// Forge-free pickup remains possible whenever room is available. An
    /// occupied weapon is never touched, nor are existing donor model IDs.
    pub fn place_found_gun(&mut self, id: GunId) -> bool {
        if GUNS.get(usize::from(id)).is_none() {
            return false;
        }
        if let Some(dest) = self.fusion.slots.iter().position(Option::is_none) {
            if self.install_plain(dest, id).is_ok() {
                return true;
            }
            // The original ready reserve is an alternative explicit chassis
            // source for case pickup, but never at the expense of parked guns.
            if self.spare_gun_meta.iter().all(Option::is_none)
                && let Some(frame) = self.fusion.reserve()
                && self.fusion.slots[1 - dest]
                    .is_some_and(|g| g.patterns & (1 << frame.index()) == 0)
                && self.fusion.restock_empty().is_some()
            {
                self.gun_ids[frame.index()] = id;
                self.masterguns[frame.index()] = UNSET_MASTER;
                return true;
            }
        }
        if let Some(i) = self.spare_guns.iter().position(Option::is_none) {
            self.spare_guns[i] = Some(id);
            self.spare_gun_meta[i] = None;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drag_and_keyboard_use_only_empty_slots_and_keep_the_last_weapon() {
        let mut r = Run::new();
        r.gun_ids[1] = 20;
        r.masterguns[1] = 2;
        r.spare_guns = [Some(4), None, None, None];
        let old = r.fusion.slots;
        assert_eq!(r.bag_enter(0), Err(ArenaInventoryError::HotbarFull));
        assert_eq!(
            r.bag_transfer(5, 0),
            Err(ArenaInventoryError::DestinationOccupied)
        );
        assert_eq!(r.fusion.slots, old);
        r.bag_enter(5).unwrap();
        assert_eq!(r.spare_guns[1], Some(20));
        assert_eq!(r.bag_transfer(4, 2), Err(ArenaInventoryError::LastWeapon));
        r.bag_transfer(1, 5).unwrap();
        assert_eq!(r.fusion.slots, old);
        assert_eq!(r.gun_ids[1], 20);
        assert_eq!(r.masterguns[1], 2);
        assert_eq!(r.spare_guns, [Some(4), None, None, None]);
    }

    #[test]
    fn full_bag_refuses_and_kit_rows_are_not_gun_destinations() {
        let mut r = Run::new();
        r.spare_guns = [Some(3), Some(4), Some(5), Some(6)];
        let old = (r.fusion.slots, r.spare_guns, r.spare_gun_meta);
        assert_eq!(r.bag_enter(5), Err(ArenaInventoryError::BagFull));
        assert_eq!(r.bag_transfer(4, 6), Err(ArenaInventoryError::InvalidSlot));
        assert_eq!(r.bag_enter(6), Err(ArenaInventoryError::NoKitOrRank));
        assert_eq!((r.fusion.slots, r.spare_guns, r.spare_gun_meta), old);
    }

    #[test]
    fn parked_hybrid_preserves_relics_and_model_ids_in_forge_codec() {
        use crate::delve_forge::{Fusion, Item};
        let mut r = Run::new();
        assert!(r.fusion.open(6, false, false));
        assert!(r.fusion.award_relic(Item::RingEtching));
        r.fusion.fuse_guns(1).unwrap();
        r.fusion.fuse_relic(1, Item::RingEtching).unwrap();
        r.fusion.claim_reserve(0).unwrap();
        r.fusion.leave();
        r.gun_ids = [14, 20, 21];
        r.masterguns[1] = 2;
        r.weapon = 1;
        let old = r.fusion.encode();
        r.bag_transfer(5, 3).unwrap();
        assert_eq!(r.weapon, 2);
        let packed = r.spare_gun_meta[3].unwrap();
        assert_eq!(
            ArenaStoredGun::decode(&packed.encode(), Some(20)),
            Some(Some(packed))
        );
        assert!(ArenaStoredGun::decode(&packed.encode(), Some(21)).is_none());
        assert!(Fusion::decode(&r.fusion.encode()).is_none());
        assert!(Fusion::decode_with_parked(&r.fusion.encode(), [packed.gun]).is_some());
        assert!(Fusion::decode_with_parked(&r.fusion.encode(), [packed.gun; 2]).is_none());
        r.gun_ids[0] = 4; // a newly chosen vacant model must not change the archive
        r.bag_enter(3).unwrap();
        assert_eq!(r.fusion.encode(), old);
        assert_eq!(r.gun_ids, [14, 20, 21]);
        assert_eq!(r.masterguns[1], 2);
    }

    #[test]
    fn a_shared_donor_with_a_different_model_refuses_without_swapping() {
        let mut r = Run::new();
        r.bag_transfer(5, 0).unwrap();
        // Impulse can have inherited the Fan pattern in a previous weld.
        r.fusion.slots[0].as_mut().unwrap().patterns |= 2;
        r.gun_ids[1] = 15;
        let old = (r.fusion.slots, r.spare_guns, r.spare_gun_meta, r.gun_ids);
        assert_eq!(r.bag_enter(0), Err(ArenaInventoryError::Incompatible));
        assert_eq!(
            (r.fusion.slots, r.spare_guns, r.spare_gun_meta, r.gun_ids),
            old
        );
    }
}
