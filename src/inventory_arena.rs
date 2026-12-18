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
            Self::Incompatible => "НЕ УДАЛОСЬ ПРОЧИТАТЬ ПУШКУ. ОНА ОСТАЛАСЬ НА МЕСТЕ.",
            Self::NoKitOrRank => "НЕТ МУФТЫ ИЛИ РАНГ ПОКА ЗАКРЫТ",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FieldCrate {
    Hidden,
    Ready(GunId),
    InBag,
    Full,
    Taken,
}

#[derive(Clone, Debug)]
pub struct InventorySnapshot {
    fusion: crate::delve_forge::Fusion,
    gun_ids: [GunId; 3],
    masterguns: [u8; 3],
    spare_guns: [Option<GunId>; 4],
    spare_gun_meta: [Option<ArenaStoredGun>; 4],
    equipped_gun_models: [Option<[GunId; 3]>; 2],
    weapon: usize,
    upgrade_kits: u8,
    build: crate::delve_build::Build,
    field_crate_taken: bool,
}

impl Run {
    pub fn inventory_snapshot(&self) -> InventorySnapshot {
        InventorySnapshot {
            fusion: self.fusion.clone(),
            gun_ids: self.gun_ids,
            masterguns: self.masterguns,
            spare_guns: self.spare_guns,
            spare_gun_meta: self.spare_gun_meta,
            equipped_gun_models: self.equipped_gun_models,
            weapon: self.weapon,
            upgrade_kits: self.upgrade_kits,
            build: self.build.clone(),
            field_crate_taken: self.field_crate_taken,
        }
    }
    pub fn restore_inventory(&mut self, saved: InventorySnapshot) {
        self.fusion = saved.fusion;
        self.gun_ids = saved.gun_ids;
        self.masterguns = saved.masterguns;
        self.spare_guns = saved.spare_guns;
        self.spare_gun_meta = saved.spare_gun_meta;
        self.equipped_gun_models = saved.equipped_gun_models;
        self.weapon = saved.weapon;
        self.upgrade_kits = saved.upgrade_kits;
        self.build = saved.build;
        self.field_crate_taken = saved.field_crate_taken;
    }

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
                    model_ids: self
                        .equipped_models(source)
                        .expect("occupied physical slot"),
                });
                self.fusion.slots[source] = None;
                self.equipped_gun_models[source] = None;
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

    /// Resolve a weapon's own patterns by physical slot. The primary still
    /// follows the frame index used by the hotbar and standard atelier.
    pub fn equipped_models(&self, slot: usize) -> Option<[GunId; 3]> {
        let gun = self.fusion.slots.get(slot).copied().flatten()?;
        let mut models = self.equipped_gun_models[slot].unwrap_or(self.gun_ids);
        models[gun.weapon.index()] = self.gun_ids[gun.weapon.index()];
        Some(models)
    }

    fn install_plain(&mut self, dest: usize, id: GunId) -> Result<(), ArenaInventoryError> {
        let frame = *FRAMES
            .get(
                GUNS.get(usize::from(id))
                    .ok_or(ArenaInventoryError::Incompatible)?
                    .chassis,
            )
            .ok_or(ArenaInventoryError::Incompatible)?;
        self.install_gear(dest, ArenaStoredGun::plain(frame, id, self.gun_ids))
    }

    fn install_gear(
        &mut self,
        dest: usize,
        stored: ArenaStoredGun,
    ) -> Result<(), ArenaInventoryError> {
        self.install_gear_inner(dest, stored, false)
    }

    fn install_gear_inner(
        &mut self,
        dest: usize,
        mut stored: ArenaStoredGun,
        taking_reserve: bool,
    ) -> Result<(), ArenaInventoryError> {
        use ArenaInventoryError::*;
        if self.fusion.slots.get(dest).ok_or(InvalidSlot)?.is_some() {
            return Err(DestinationOccupied);
        }
        let other = 1 - dest;
        let previous = self.fusion.slots[other];
        if (0..FRAMES.len()).any(|i| {
            stored.gun.patterns & (1 << i) != 0
                && GUNS.get(usize::from(stored.model_ids[i])).is_none()
        }) || previous.is_some_and(|gun| gun.relics & stored.gun.relics != 0)
        {
            return Err(Incompatible);
        }
        // A physical selector must be distinct from the other hand and from
        // an unpaid reserve. Donor positions belong to each weapon, not here.
        let old = stored.gun.weapon.index();
        let frame = (0..FRAMES.len())
            .map(|step| FRAMES[(old + step) % FRAMES.len()])
            .find(|f| {
                previous.is_none_or(|g| g.weapon != *f)
                    && (taking_reserve || self.fusion.reserve() != Some(*f))
            })
            .ok_or(Incompatible)?;
        let new = frame.index();
        if old != new {
            let old_bit = (stored.gun.patterns >> old) & 1;
            let new_bit = (stored.gun.patterns >> new) & 1;
            stored.gun.patterns = (stored.gun.patterns & !((1 << old) | (1 << new)))
                | (old_bit << new)
                | (new_bit << old);
            stored.model_ids.swap(old, new);
            stored.gun.weapon = frame;
        }
        // Freeze the other weapon before changing a globally indexed primary:
        // in old saves that index may also be one of its donor patterns.
        self.equipped_gun_models[other] = self.equipped_models(other);
        self.gun_ids[new] = stored.model_ids[new];
        self.masterguns[new] = stored.master;
        self.fusion.slots[dest] = Some(stored.gun);
        self.equipped_gun_models[dest] = Some(stored.model_ids);
        if taking_reserve {
            self.fusion.consume_reserve();
        }
        self.sync_weapon();
        Ok(())
    }

    /// Possible actions on the actual bronze crate, distinct from the blue
    /// cache's fixed loot. The label and interaction read this same result.
    pub fn field_crate_offer(&self) -> FieldCrate {
        if self.field_crate_taken {
            return FieldCrate::Taken;
        }
        let empty = self.fusion.slots.iter().any(Option::is_none);
        let reserve = self.fusion.reserve();
        if reserve.is_none() && !empty {
            return FieldCrate::Hidden;
        }
        // An existing parked gun is the reserve of record; the crate must not
        // mint a duplicate of it after the built-in reserve has been collected.
        if reserve.is_none() && self.spare_guns.iter().any(Option::is_some) {
            return FieldCrate::InBag;
        }
        let fallback = reserve.unwrap_or_else(|| {
            let base = self.active_gun().map_or(self.weapon, |g| g.weapon.index());
            FRAMES[(base + 1) % FRAMES.len()]
        });
        let id = self
            .spatial_refill_offer()
            .unwrap_or(fallback.index() as GunId);
        if !empty && self.spare_guns.iter().all(Option::is_some) {
            FieldCrate::Full
        } else {
            FieldCrate::Ready(id)
        }
    }

    pub(super) fn take_field_crate(&mut self) -> u8 {
        match self.field_crate_offer() {
            FieldCrate::InBag => 3,
            FieldCrate::Full => 4,
            FieldCrate::Taken => 5,
            FieldCrate::Hidden => 0,
            FieldCrate::Ready(id) => {
                let reserve = self.fusion.reserve();
                let preferred = reserve.unwrap_or(FRAMES[GUNS[usize::from(id)].chassis]);
                let stored = ArenaStoredGun::plain(preferred, id, self.gun_ids);
                if let Some(empty) = self.fusion.slots.iter().position(Option::is_none) {
                    if self
                        .install_gear_inner(empty, stored, reserve.is_some())
                        .is_err()
                    {
                        return 4;
                    }
                    self.field_crate_taken = true;
                    1
                } else if let Some(slot) = self.spare_guns.iter().position(Option::is_none) {
                    self.spare_guns[slot] = Some(id);
                    self.spare_gun_meta[slot] = Some(stored);
                    self.fusion.consume_reserve();
                    self.field_crate_taken = true;
                    2
                } else {
                    4
                }
            }
        }
    }

    /// The blue cache never spends the separate bronze reserve. A sealed
    /// case can keep its exact model until either hand or bag has space.
    pub fn place_found_gun(&mut self, id: GunId) -> bool {
        if GUNS.get(usize::from(id)).is_none() {
            return false;
        }
        if let Some(dest) = self.fusion.slots.iter().position(Option::is_none)
            && self.install_plain(dest, id).is_ok()
        {
            return true;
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
        assert_eq!(r.equipped_models(1), Some([14, 20, 21]));
        assert_eq!(r.masterguns[1], 2);
    }

    #[test]
    fn two_equipped_weapons_can_share_a_frame_index_without_sharing_its_model() {
        let mut r = Run::new();
        r.bag_transfer(5, 0).unwrap();
        r.fusion.slots[0].as_mut().unwrap().patterns |= 2;
        r.gun_ids[1] = 15;
        r.bag_enter(0).unwrap();
        assert_eq!(r.spare_guns[0], None);
        assert_eq!(r.equipped_models(0), Some([0, 15, 2]));
        assert_eq!(r.equipped_models(1), Some([0, 1, 2]));
        assert_eq!(r.gun_ids[1], 1);
        assert_eq!(r.fusion.reserve(), Some(Weapon::Drill));
        r.bag_enter(5).unwrap();
        assert_eq!(r.spare_guns[0], Some(1));
        assert_eq!(r.equipped_models(0), Some([0, 15, 2]));
    }

    #[test]
    fn same_authored_chassis_can_equipment_rebase_even_after_a_full_hybrid() {
        let mut r = Run::new();
        assert!(r.fusion.open(6, false, false));
        r.fusion.fuse_guns(0).unwrap();
        r.fusion.claim_reserve(1).unwrap();
        r.fusion.fuse_guns(0).unwrap();
        r.gun_ids = [14, 20, 21];
        r.spare_guns[0] = Some(6);
        r.bag_enter(0).unwrap();
        assert_eq!(r.fusion.slots[0].unwrap().patterns, 7);
        assert_eq!(r.equipped_models(0), Some([14, 20, 21]));
        let second = r.fusion.slots[1].unwrap();
        assert_ne!(second.weapon, r.fusion.slots[0].unwrap().weapon);
        assert_eq!(r.gun_ids[second.weapon.index()], 6);
        assert_eq!(r.spare_guns[0], None);
    }

    #[test]
    fn bronze_crate_never_consumes_reserve_when_full_and_can_stash_once() {
        let mut r = Run::new();
        r.spare_guns = [Some(3), Some(4), Some(5), Some(6)];
        assert_eq!(r.field_crate_offer(), FieldCrate::Full);
        assert_eq!(r.take_field_crate(), 4);
        assert_eq!(r.fusion.reserve(), Some(Weapon::Drill));
        assert!(!r.field_crate_taken);
        r.spare_guns[0] = None;
        assert_eq!(r.take_field_crate(), 2);
        assert_eq!(r.spare_guns[0], Some(2));
        assert_eq!(r.fusion.reserve(), None);
        assert_eq!(r.take_field_crate(), 5);
        assert_eq!(r.spare_guns, [Some(2), Some(4), Some(5), Some(6)]);
    }
}
