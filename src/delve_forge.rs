// SPDX-License-Identifier: GPL-3.0-only

//! Experimental forge state. It emits additive requests; combat owns simulation,
//! collision, visuals and input. This module does not write save files.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Weapon {
    Impulse,
    Fan,
    Drill,
}
impl Weapon {
    pub const fn index(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Item {
    Wire,
    Glass,
    Core,
    Lens,
    Coil,
    Relay,
    Reflector,
    Tagger,
    Trigger,
    RingEtching,
    MarkSeal,
    SpellSpark,
}
impl Item {
    const fn index(self) -> usize {
        self as usize
    }
    const fn is_attachment(self) -> bool {
        matches!(self, Self::Reflector | Self::Tagger | Self::Trigger)
    }
    const fn is_relic(self) -> bool {
        matches!(self, Self::RingEtching | Self::MarkSeal | Self::SpellSpark)
    }
    const fn unique(self) -> bool {
        self.is_attachment() || self.is_relic()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Recipe {
    pub output: Item,
    pub ingredients: &'static [(Item, u8)],
    /// One-based cleared chamber count.
    pub depth: usize,
}

use Item::*;
pub const RECIPES: [Recipe; 6] = [
    Recipe {
        output: Lens,
        ingredients: &[(Wire, 1), (Glass, 1)],
        depth: 2,
    },
    Recipe {
        output: Reflector,
        ingredients: &[(Lens, 1), (Core, 1)],
        depth: 6,
    },
    Recipe {
        output: Coil,
        ingredients: &[(Wire, 2), (Glass, 1)],
        depth: 12,
    },
    Recipe {
        output: Tagger,
        ingredients: &[(Coil, 1), (Core, 1)],
        depth: 18,
    },
    Recipe {
        output: Relay,
        ingredients: &[(Lens, 1), (Coil, 1)],
        depth: 26,
    },
    Recipe {
        output: Trigger,
        ingredients: &[(Relay, 1), (Core, 2)],
        depth: 38,
    },
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mounts {
    pub attachment: Option<Item>,
    pub relic: Option<Item>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    NotAtBench,
    InvalidRoom,
    AlreadyCleared,
    NoRecipe,
    TooShallow,
    MissingIngredients,
    AlreadyOwned,
    NotOwned,
    AlreadyMounted,
    IncorrectSocket,
    NotCarried,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Loot {
    pub wire: u8,
    pub glass: u8,
    pub core: u8,
    pub relic: Option<Item>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    WallBounce,
    ChainArc { marked_target_in_reach: bool },
    SpellCast,
    Shot,
}
/// These events describe more effects, not new base shot profiles. Consumers
/// must not feed synthetic shots back through events recursively.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Proc {
    ExtraPulse,
    ExtraMarkedJump,
    DelayedEcho,
}

/// Standalone requests, applied in addition to the base weapon and run chips.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Passives {
    pub extra_bounces: u8,
    pub mark_on_hit: bool,
    pub shorten_spell_recovery: bool,
    pub widen_pulse: bool,
    pub extend_marks: bool,
    pub replenish_stamina_after_spell: bool,
}

const ROOM_COUNT: usize = 48;
const ECHO_WINDOW_TICKS: u64 = 120;

#[derive(Clone, Debug)]
pub struct Forge {
    inventory: [u8; 12],
    rooms: u64,
    depth: usize,
    bench: bool,
    hand: [Weapon; 2],
    mounts: [Mounts; 3],
    echo_until: [Option<u64>; 3],
}
impl Default for Forge {
    fn default() -> Self {
        Self {
            inventory: [0; 12],
            rooms: 0,
            depth: 0,
            bench: false,
            hand: [Weapon::Impulse, Weapon::Fan],
            mounts: [Mounts::default(); 3],
            echo_until: [None; 3],
        }
    }
}

impl Forge {
    pub fn depth(&self) -> usize {
        self.depth
    }
    pub fn inventory(&self, item: Item) -> u8 {
        self.inventory[item.index()]
    }
    pub fn carried(&self) -> [Weapon; 2] {
        self.hand
    }
    pub fn mounts(&self, weapon: Weapon) -> Mounts {
        self.mounts[weapon.index()]
    }
    pub fn passives(&self, weapon: Weapon) -> Passives {
        if !self.hand.contains(&weapon) {
            return Passives::default();
        }
        let m = self.mounts[weapon.index()];
        Passives {
            extra_bounces: u8::from(m.attachment == Some(Reflector)),
            mark_on_hit: m.attachment == Some(Tagger),
            shorten_spell_recovery: m.attachment == Some(Trigger),
            widen_pulse: m.relic == Some(RingEtching),
            extend_marks: m.relic == Some(MarkSeal),
            replenish_stamina_after_spell: m.relic == Some(SpellSpark),
        }
    }
    pub fn set_bench(&mut self, open: bool) {
        self.bench = open;
        if open {
            self.echo_until.fill(None);
        }
    }
    fn require_bench(&self) -> Result<(), Error> {
        if self.bench {
            Ok(())
        } else {
            Err(Error::NotAtBench)
        }
    }
    /// Reward exact chamber once per run, even if it is replayed via another
    /// route. Standard route and camps can never fail for lack of random loot.
    pub fn room_reward(&mut self, depth: usize, elite: bool, boss: bool) -> Result<Loot, Error> {
        if !(1..=ROOM_COUNT).contains(&depth) {
            return Err(Error::InvalidRoom);
        }
        let bit = 1u64 << (depth - 1);
        if self.rooms & bit != 0 {
            return Err(Error::AlreadyCleared);
        }
        self.rooms |= bit;
        self.depth = self.depth.max(depth);
        let loot = Loot {
            wire: 1 + u8::from(depth % 4 == 0),
            glass: 1 + u8::from(elite),
            core: u8::from(depth % 4 == 0 || elite || boss),
            relic: if elite || boss {
                [(12, RingEtching), (24, MarkSeal), (36, SpellSpark)]
                    .into_iter()
                    .find(|&(minimum, item)| depth >= minimum && self.inventory(item) == 0)
                    .map(|(_, item)| item)
            } else {
                None
            },
        };
        for (item, count) in [(Wire, loot.wire), (Glass, loot.glass), (Core, loot.core)] {
            self.inventory[item.index()] += count;
        }
        if let Some(item) = loot.relic {
            self.inventory[item.index()] = 1;
        }
        Ok(loot)
    }
    /// Demand all ingredients before mutation. Intermediate parts can be
    /// made again; unique equipment cannot be crafted twice.
    pub fn craft(&mut self, target: Item) -> Result<(), Error> {
        self.require_bench()?;
        let recipe = RECIPES
            .iter()
            .find(|r| r.output == target)
            .ok_or(Error::NoRecipe)?;
        if self.depth < recipe.depth {
            return Err(Error::TooShallow);
        }
        if recipe.output.unique() && self.inventory(target) != 0 {
            return Err(Error::AlreadyOwned);
        }
        if recipe
            .ingredients
            .iter()
            .any(|&(item, n)| self.inventory(item) < n)
        {
            return Err(Error::MissingIngredients);
        }
        for &(item, n) in recipe.ingredients {
            self.inventory[item.index()] -= n;
        }
        self.inventory[target.index()] += 1;
        Ok(())
    }
    /// Swap a carried gun for the one kept at camp. Mounts stay on the gun.
    pub fn swap(&mut self, carried: Weapon, reserve: Weapon) -> Result<(), Error> {
        self.require_bench()?;
        let at = self
            .hand
            .iter()
            .position(|&w| w == carried)
            .ok_or(Error::NotCarried)?;
        if self.hand.contains(&reserve) {
            return Err(Error::AlreadyMounted);
        }
        self.hand[at] = reserve;
        Ok(())
    }
    /// Mounting is reversible and inventory-owned. A part mounted on one
    /// gun must be unmounted before reuse, and replacing returns no cost.
    pub fn mount(&mut self, weapon: Weapon, item: Item) -> Result<(), Error> {
        self.require_bench()?;
        let attachment = item.is_attachment();
        if !attachment && !item.is_relic() {
            return Err(Error::IncorrectSocket);
        }
        if self.inventory(item) == 0 {
            return Err(Error::NotOwned);
        }
        if self.mounts.iter().enumerate().any(|(i, m)| {
            i != weapon.index() && (m.attachment == Some(item) || m.relic == Some(item))
        }) {
            return Err(Error::AlreadyMounted);
        }
        let m = &mut self.mounts[weapon.index()];
        if attachment {
            m.attachment = Some(item);
        } else {
            m.relic = Some(item);
        }
        Ok(())
    }
    pub fn unmount(&mut self, weapon: Weapon, relic: bool) -> Result<Option<Item>, Error> {
        self.require_bench()?;
        let m = &mut self.mounts[weapon.index()];
        Ok(if relic {
            m.relic.take()
        } else {
            m.attachment.take()
        })
    }
    /// tick is simulation time; synthetic shots must not call this method.
    pub fn event(&mut self, weapon: Weapon, event: Event, tick: u64) -> Option<Proc> {
        if self.bench || !self.hand.contains(&weapon) {
            return None;
        }
        let m = self.mounts[weapon.index()];
        match (m.attachment, m.relic, event) {
            (Some(Reflector), Some(RingEtching), Event::WallBounce) => Some(Proc::ExtraPulse),
            (
                Some(Tagger),
                Some(MarkSeal),
                Event::ChainArc {
                    marked_target_in_reach: true,
                },
            ) => Some(Proc::ExtraMarkedJump),
            (Some(Trigger), Some(SpellSpark), Event::SpellCast) => {
                self.echo_until[weapon.index()] = Some(tick.saturating_add(ECHO_WINDOW_TICKS));
                None
            }
            (Some(Trigger), Some(SpellSpark), Event::Shot) => self.echo_until[weapon.index()]
                .take()
                .filter(|&deadline| tick <= deadline)
                .map(|_| Proc::DelayedEcho),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn assert_same_inventory(a: &Forge, b: &Forge) {
        assert_eq!(a.inventory, b.inventory);
    }

    #[test]
    fn rejects_without_spending_and_never_awards_replayed_rooms() {
        let mut f = Forge::default();
        assert_eq!(f.craft(Lens), Err(Error::NotAtBench));
        f.set_bench(true);
        assert_eq!(f.craft(Glass), Err(Error::NoRecipe));
        assert_eq!(f.craft(Lens), Err(Error::TooShallow));
        assert_eq!(f.room_reward(49, false, false), Err(Error::InvalidRoom));
        f.room_reward(2, false, false).unwrap();
        let before = f.clone();
        assert_eq!(f.room_reward(2, true, true), Err(Error::AlreadyCleared));
        assert_same_inventory(&f, &before);
        f.craft(Lens).unwrap();
        let before = f.clone();
        assert_eq!(f.craft(Lens), Err(Error::MissingIngredients));
        assert_same_inventory(&f, &before);
    }

    #[test]
    fn all_three_chains_are_buildable_without_first_class_drop_rng() {
        use Weapon::*;
        let mut f = Forge::default();
        for n in 1..=40 {
            f.room_reward(n, false, n % 12 == 0).unwrap();
        }
        assert_eq!(f.carried(), [Impulse, Fan]);
        f.set_bench(true);
        for recipe in [Lens, Reflector, Coil, Tagger, Lens, Coil, Relay, Trigger] {
            f.craft(recipe).unwrap();
        }
        let before = f.clone();
        assert_eq!(f.craft(Trigger), Err(Error::AlreadyOwned));
        assert_same_inventory(&f, &before);
        assert_eq!(f.mount(Impulse, Coil), Err(Error::IncorrectSocket));
        for (gun, part, relic) in [
            (Impulse, Reflector, RingEtching),
            (Fan, Tagger, MarkSeal),
            (Drill, Trigger, SpellSpark),
        ] {
            f.mount(gun, part).unwrap();
            f.mount(gun, relic).unwrap();
        }
        assert_eq!(f.mount(Fan, Reflector), Err(Error::AlreadyMounted));
        assert_eq!(f.passives(Impulse).extra_bounces, 1);
        assert!(f.passives(Impulse).widen_pulse);
        assert!(f.passives(Fan).mark_on_hit && f.passives(Fan).extend_marks);
        assert_eq!(f.passives(Drill), Passives::default()); // camp storage does not apply
        assert_eq!(f.unmount(Impulse, true), Ok(Some(RingEtching)));
        assert_eq!(f.passives(Impulse).extra_bounces, 1);
        assert!(!f.passives(Impulse).widen_pulse);
        f.mount(Impulse, RingEtching).unwrap();
        f.set_bench(false);
        assert_eq!(
            f.event(Impulse, Event::WallBounce, 0),
            Some(Proc::ExtraPulse)
        );
        assert_eq!(
            f.event(
                Fan,
                Event::ChainArc {
                    marked_target_in_reach: false
                },
                0
            ),
            None
        );
        assert_eq!(
            f.event(
                Fan,
                Event::ChainArc {
                    marked_target_in_reach: true
                },
                0
            ),
            Some(Proc::ExtraMarkedJump)
        );
        assert_eq!(f.event(Drill, Event::SpellCast, 0), None); // stored gun
        assert_eq!(f.swap(Impulse, Drill), Err(Error::NotAtBench));
        f.set_bench(true);
        f.swap(Impulse, Drill).unwrap();
        f.set_bench(false);
        assert_eq!(f.event(Impulse, Event::WallBounce, 1), None); // stored gun
        assert_eq!(f.event(Drill, Event::Shot, 1), None);
        f.event(Drill, Event::SpellCast, 2);
        assert_eq!(f.event(Drill, Event::Shot, 3), Some(Proc::DelayedEcho));
        assert_eq!(f.event(Drill, Event::Shot, 4), None);
        f.event(Drill, Event::SpellCast, 5);
        assert_eq!(f.event(Drill, Event::Shot, 126), None);
        assert_eq!(f.mounts(Impulse).attachment, Some(Reflector)); // retained in storage
    }
}

/// Number of successful fusions allowed at each eligible station, per run.
pub const FUSIONS_PER_BENCH: u8 = 3;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FusedGun {
    /// Primary frame for sight, shot cadence and visual readout.
    pub weapon: Weapon,
    /// Union of donor and primary base patterns; the primary is always present.
    pub patterns: u8,
    /// Fused relics: ring / seal / spark, in low bits.
    pub relics: u8,
}
impl FusedGun {
    pub const fn plain(weapon: Weapon) -> Self {
        Self {
            weapon,
            patterns: 1 << weapon.index(),
            relics: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FusionError {
    NotPlain,
    NoBench,
    Spent,
    Slot,
    MissingGun,
    Occupied,
    NoReserve,
    NotRelic,
    MissingRelic,
    AlreadyFused,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FusionOutcome {
    pub remaining: u8,
    /// True exactly once: after the third successful fusion at this room.
    pub blue_burst: bool,
}

#[derive(Clone, Debug)]
pub struct Fusion {
    pub slots: [Option<FusedGun>; 2],
    reserve: Option<Weapon>,
    relics_found: u8,
    relics_held: u8,
    spent: [u8; ROOM_COUNT],
    current: Option<usize>,
}
impl Default for Fusion {
    fn default() -> Self {
        Self {
            slots: [
                Some(FusedGun::plain(Weapon::Impulse)),
                Some(FusedGun::plain(Weapon::Fan)),
            ],
            reserve: Some(Weapon::Drill),
            relics_found: 0,
            relics_held: 0,
            spent: [0; ROOM_COUNT],
            current: None,
        }
    }
}
impl Fusion {
    /// Depth is one-based. Boss tables grant relics; the camp or rare elite
    /// bench opens only after a clear. Calling this again cannot restore uses.
    pub fn qualifies(room: usize, elite: bool, boss: bool) -> bool {
        (1..=ROOM_COUNT).contains(&room)
            && !boss
            && ([6, 18, 30, 42].contains(&room) || (elite && room % 4 == 2))
    }

    pub fn open(&mut self, room: usize, elite: bool, boss: bool) -> bool {
        self.current = Self::qualifies(room, elite, boss).then(|| room - 1);
        self.current.is_some()
    }

    pub fn leave(&mut self) {
        self.current = None;
    }

    pub fn remaining(&self) -> u8 {
        self.current
            .map_or(0, |i| FUSIONS_PER_BENCH - self.spent[i])
    }

    pub fn bench_open(&self) -> bool {
        self.current.is_some()
    }

    pub fn reserve(&self) -> Option<Weapon> {
        self.reserve
    }

    pub fn held_relics(&self) -> u8 {
        self.relics_held
    }

    pub fn restore_wave_a_debit(&mut self, room: usize, paid: u8) {
        if let Some(index) = room.checked_sub(1)
            && let Some(spent) = self.spent.get_mut(index)
        {
            *spent = (*spent).max(paid.min(FUSIONS_PER_BENCH));
        }
    }
    pub fn spent_at(&self, room: usize) -> Option<u8> {
        room.checked_sub(1).and_then(|i| self.spent.get(i)).copied()
    }

    pub(crate) fn relic_bit(item: Item) -> Option<u8> {
        match item {
            RingEtching => Some(1),
            MarkSeal => Some(2),
            SpellSpark => Some(4),
            _ => None,
        }
    }

    pub(crate) fn consume_reserve(&mut self) {
        self.reserve = None;
    }
    pub(crate) fn consume_held_relic(&mut self, item: Item) {
        if let Some(bit) = Self::relic_bit(item) {
            self.relics_held &= !bit;
        }
    }

    /// Relics cannot be awarded again once fused. Consumer calls this on an
    /// eligible reward, independently of whether that room provides a bench.
    pub fn award_relic(&mut self, item: Item) -> bool {
        let Some(bit) = Self::relic_bit(item) else {
            return false;
        };
        if self.relics_found & bit != 0 {
            return false;
        }
        self.relics_found |= bit;
        self.relics_held |= bit;
        true
    }

    fn available(&self) -> Result<usize, FusionError> {
        let i = self.current.ok_or(FusionError::NoBench)?;
        if self.spent[i] >= FUSIONS_PER_BENCH {
            return Err(FusionError::Spent);
        }
        Ok(i)
    }

    fn consume_use(&mut self, i: usize) -> FusionOutcome {
        self.spent[i] += 1;
        FusionOutcome {
            remaining: FUSIONS_PER_BENCH - self.spent[i],
            blue_burst: self.spent[i] == FUSIONS_PER_BENCH,
        }
    }

    /// Combine actual distinct gun frames. The donor disappears into the
    /// primary and its slot remains empty until the player retrieves a spare.
    pub fn fuse_guns(&mut self, keep: usize) -> Result<FusionOutcome, FusionError> {
        let bench = self.available()?;
        if keep >= self.slots.len() {
            return Err(FusionError::Slot);
        }
        let mut a = self.slots[keep].ok_or(FusionError::MissingGun)?;
        let b = self.slots[1 - keep].ok_or(FusionError::MissingGun)?;
        if a.weapon == b.weapon || b.patterns & !a.patterns == 0 && b.relics & !a.relics == 0 {
            return Err(FusionError::AlreadyFused);
        }
        a.patterns |= b.patterns;
        a.relics |= b.relics;
        self.slots[keep] = Some(a);
        self.slots[1 - keep] = None;
        Ok(self.consume_use(bench))
    }

    pub fn fuse_relic(&mut self, slot: usize, relic: Item) -> Result<FusionOutcome, FusionError> {
        let bench = self.available()?;
        let bit = Self::relic_bit(relic).ok_or(FusionError::NotRelic)?;
        let mut a = self
            .slots
            .get(slot)
            .ok_or(FusionError::Slot)?
            .ok_or(FusionError::MissingGun)?;
        if a.relics & bit != 0 {
            return Err(FusionError::AlreadyFused);
        }
        if self.relics_held & bit == 0 {
            return Err(FusionError::MissingRelic);
        }
        a.relics |= bit;
        self.slots[slot] = Some(a);
        self.relics_held &= !bit;
        Ok(self.consume_use(bench))
    }

    /// Trade a plain equipped gun for the plain reserve without consuming a
    /// weld charge. Modified guns cannot be parked in a plain reserve slot.
    pub fn swap_plain_reserve(&mut self, slot: usize) -> Result<(), FusionError> {
        self.available()?;
        let dest = self.slots.get_mut(slot).ok_or(FusionError::Slot)?;
        let gun = dest.ok_or(FusionError::MissingGun)?;
        if gun != FusedGun::plain(gun.weapon) {
            return Err(FusionError::NotPlain);
        }
        let incoming = self.reserve.ok_or(FusionError::NoReserve)?;
        self.reserve = Some(gun.weapon);
        *dest = Some(FusedGun::plain(incoming));
        Ok(())
    }

    pub(crate) fn fabricate(&mut self) -> Result<FusionOutcome, FusionError> {
        let bench = self.available()?;
        Ok(self.consume_use(bench))
    }
    /// Retrieving an unfused reserve gun is not a fusion. Can happen only at
    /// a working bench and only once; never remints consumed donor frames.
    pub fn claim_reserve(&mut self, slot: usize) -> Result<(), FusionError> {
        self.available()?;
        let dest = self.slots.get_mut(slot).ok_or(FusionError::Slot)?;
        if dest.is_some() {
            return Err(FusionError::Occupied);
        }
        let weapon = self.reserve.take().ok_or(FusionError::NoReserve)?;
        *dest = Some(FusedGun::plain(weapon));
        Ok(())
    }

    /// Claim a plain spare from a cleared room. Nothing is replaced and no
    /// crafting charge or relic is spent. A physical replacement can share a
    /// pattern the surviving gun already inherited, but not its primary frame.
    pub fn restock_empty(&mut self) -> Option<Weapon> {
        let empty = self.slots.iter().position(Option::is_none)?;
        let primary = self.slots[1 - empty]?.weapon;
        let weapon = match self.reserve {
            Some(weapon) if weapon == primary => return None,
            Some(weapon) => weapon,
            None => match primary {
                Weapon::Impulse => Weapon::Fan,
                Weapon::Fan => Weapon::Drill,
                Weapon::Drill => Weapon::Impulse,
            },
        };
        self.reserve = None;
        self.slots[empty] = Some(FusedGun::plain(weapon));
        Some(weapon)
    }
}

#[cfg(test)]
mod fusion_tests {
    use super::*;
    #[test]
    fn bench_is_conditional_and_exactly_three_successes_trigger_burst() {
        let mut f = Fusion::default();
        assert!(!f.open(0, false, false));
        assert!(!f.open(1, false, false));
        assert!(!f.open(2, false, false));
        assert!(f.open(2, true, false));
        assert_eq!(f.fuse_relic(0, RingEtching), Err(FusionError::MissingRelic));
        assert_eq!(f.fuse_guns(2), Err(FusionError::Slot));
        assert_eq!(f.remaining(), 3);
        assert!(f.award_relic(RingEtching));
        assert_eq!(
            f.fuse_guns(0),
            Ok(FusionOutcome {
                remaining: 2,
                blue_burst: false
            })
        );
        assert_eq!(
            f.slots[0],
            Some(FusedGun {
                weapon: Weapon::Impulse,
                patterns: 3,
                relics: 0
            })
        );
        assert_eq!(f.slots[1], None);
        assert_eq!(f.fuse_guns(0), Err(FusionError::MissingGun));
        assert_eq!(
            f.fuse_relic(0, RingEtching),
            Ok(FusionOutcome {
                remaining: 1,
                blue_burst: false
            })
        );
        assert_eq!(f.held_relics(), 0);
        assert!(!f.award_relic(RingEtching));
        f.claim_reserve(1).unwrap();
        assert_eq!(
            f.fuse_guns(1),
            Ok(FusionOutcome {
                remaining: 0,
                blue_burst: true
            })
        );
        assert_eq!(
            f.slots[1],
            Some(FusedGun {
                weapon: Weapon::Drill,
                patterns: 7,
                relics: 1
            })
        );
        assert_eq!(f.fuse_guns(1), Err(FusionError::Spent));
        f.leave();
        assert_eq!(f.fuse_guns(1), Err(FusionError::NoBench));
        assert!(f.open(2, true, false));
        assert_eq!(f.remaining(), 0);
        assert!(f.open(6, false, false));
        assert_eq!(f.remaining(), 3);
        assert_eq!(f.claim_reserve(0), Err(FusionError::NoReserve));
    }
}

impl Fusion {
    /// Compact whitespace-free checkpoint token. Open rooms are restored by
    /// the game; usage counters are never reconstructed from UI state.
    pub fn encode(&self) -> String {
        let w = |v: Option<FusedGun>| {
            v.map_or_else(
                || "-".into(),
                |g| format!("{}.{}.{}", g.weapon.index(), g.patterns, g.relics),
            )
        };
        let reserve = self
            .reserve
            .map_or_else(|| "-".into(), |w| w.index().to_string());
        let spent: String = self.spent.iter().map(|n| char::from(b'0' + *n)).collect();
        // f1 remains readable for old checkpoints. Overlapping patterns can
        // only be written with f2, which still forbids duplicate primaries.
        let version = match self.slots {
            [Some(a), Some(b)] if a.patterns & b.patterns != 0 => "f2",
            _ => "f1",
        };
        format!(
            "{version}:{}:{}:{}:{}:{}:{}",
            w(self.slots[0]),
            w(self.slots[1]),
            reserve,
            self.relics_found,
            self.relics_held,
            spent
        )
    }

    pub fn decode(token: &str) -> Option<Self> {
        Self::decode_with_parked(token, std::iter::empty())
    }

    pub fn decode_with_parked(
        token: &str,
        parked: impl IntoIterator<Item = FusedGun>,
    ) -> Option<Self> {
        Self::decode_wire(token, parked, false)
    }

    /// This wire version belongs to v9 only. Each gun owns its own virtual
    /// donor bins, while primary selector frames and physical relics stay unique.
    pub fn encode_independent(&self) -> String {
        let legacy = self.encode();
        format!("f3:{}", &legacy[3..])
    }

    pub fn decode_independent(
        token: &str,
        parked: impl IntoIterator<Item = FusedGun>,
    ) -> Option<Self> {
        Self::decode_wire(token, parked, true)
    }

    fn decode_wire(
        token: &str,
        parked: impl IntoIterator<Item = FusedGun>,
        independent: bool,
    ) -> Option<Self> {
        let mut p = token.split(':');
        let shared_patterns = match (p.next()?, independent) {
            ("f1", false) => false,
            ("f2", false) | ("f3", true) => true,
            _ => return None,
        };
        fn weapon(n: &str) -> Option<Weapon> {
            match n {
                "0" => Some(Weapon::Impulse),
                "1" => Some(Weapon::Fan),
                "2" => Some(Weapon::Drill),
                _ => None,
            }
        }
        fn gun(n: &str) -> Option<Option<FusedGun>> {
            if n == "-" {
                return Some(None);
            }
            let mut s = n.split('.');
            let weapon = weapon(s.next()?)?;
            let patterns: u8 = s.next()?.parse().ok()?;
            let relics: u8 = s.next()?.parse().ok()?;
            if s.next().is_some()
                || patterns > 7
                || patterns & (1 << weapon.index()) == 0
                || relics > 7
            {
                return None;
            }
            Some(Some(FusedGun {
                weapon,
                patterns,
                relics,
            }))
        }
        let slots = [gun(p.next()?)?, gun(p.next()?)?];
        let reserve = match p.next()? {
            "-" => None,
            s => Some(weapon(s)?),
        };
        let relics_found: u8 = p.next()?.parse().ok()?;
        let relics_held: u8 = p.next()?.parse().ok()?;
        let raw = p.next()?;
        if raw.len() != ROOM_COUNT
            || p.next().is_some()
            || relics_found > 7
            || relics_held > 7
            || slots.iter().all(Option::is_none)
        {
            return None;
        }
        let mut spent = [0; ROOM_COUNT];
        for (i, b) in raw.bytes().enumerate() {
            if !(b'0'..=b'3').contains(&b) || (b != b'0' && !Self::qualifies(i + 1, true, false)) {
                return None;
            }
            spent[i] = b - b'0';
        }
        let stored = reserve.map_or(0, |w| 1 << w.index());
        let mut guns = stored;
        let mut primaries = stored;
        let mut relics = relics_held;
        for g in slots.iter().flatten() {
            let primary = 1 << g.weapon.index();
            if primaries & primary != 0
                || (!independent && stored & g.patterns != 0)
                || (!shared_patterns && guns & g.patterns != 0)
                || relics & g.relics != 0
            {
                return None;
            }
            primaries |= primary;
            guns |= g.patterns;
            relics |= g.relics;
        }
        for g in parked {
            if relics & g.relics != 0 {
                return None;
            }
            guns |= g.patterns;
            relics |= g.relics;
        }
        if (!independent && guns != 7) || relics != relics_found {
            return None;
        }
        Some(Self {
            slots,
            reserve,
            relics_found,
            relics_held,
            spent,
            current: None,
        })
    }
}

#[cfg(test)]
mod fusion_save_tests {
    use super::*;

    #[test]
    fn room_spare_preserves_hybrid_and_inventories_after_reload() {
        let mut f = Fusion::default();
        let initial_save = f.encode();
        assert_eq!(f.restock_empty(), None);
        assert_eq!(f.encode(), initial_save); // full slots do not spend the reserve

        assert!(f.open(2, true, false));
        assert!(f.award_relic(RingEtching));
        assert!(f.award_relic(MarkSeal));
        f.fuse_guns(0).unwrap();
        f.leave();
        assert_eq!(f.restock_empty(), Some(Weapon::Drill)); // no bench required
        assert_eq!(f.reserve(), None);
        assert!(f.open(2, true, false));
        f.fuse_guns(0).unwrap();
        f.fuse_relic(0, RingEtching).unwrap();
        let hybrid = f.slots[0];
        assert_eq!(hybrid.unwrap().patterns, 7);
        assert!(f.encode().starts_with("f1:"));

        let mut loaded = Fusion::decode(&f.encode()).unwrap();
        assert_eq!(loaded.restock_empty(), Some(Weapon::Fan));
        assert_eq!(loaded.slots, [hybrid, Some(FusedGun::plain(Weapon::Fan))]);
        assert_eq!(loaded.held_relics(), 2);
        assert_eq!(loaded.spent_at(2), Some(3));
        let with_spare = loaded.encode();
        assert!(with_spare.starts_with("f2:"));
        assert!(Fusion::decode(&with_spare.replacen("f2:", "f1:", 1)).is_none());
        assert!(Fusion::decode(&with_spare.replace(":1.2.0:", ":0.3.0:")).is_none());
        assert!(Fusion::decode(&with_spare.replace(":1.2.0:", ":1.2.1:")).is_none());
        let mut loaded = Fusion::decode(&with_spare).unwrap();
        assert_eq!(loaded.restock_empty(), None);
        assert_eq!(loaded.encode(), with_spare);

        assert!(loaded.open(6, false, false));
        assert_eq!(loaded.fuse_guns(0), Err(FusionError::AlreadyFused));
        assert_eq!(loaded.encode(), with_spare);
        loaded.fuse_relic(1, MarkSeal).unwrap();
        loaded.fuse_guns(0).unwrap(); // same pattern, but a new relic effect
        assert_eq!(loaded.slots[0].unwrap().relics, 3);
        assert_eq!(loaded.restock_empty(), Some(Weapon::Fan));
    }

    #[test]
    fn shared_pattern_does_not_prevent_a_new_donor_pattern() {
        let mut f = Fusion::default();
        assert!(f.open(6, false, false));
        f.fuse_guns(0).unwrap();
        f.claim_reserve(1).unwrap();
        f.fuse_guns(0).unwrap();
        assert_eq!(f.restock_empty(), Some(Weapon::Fan));
        f.fuse_guns(1).unwrap(); // Fan lacks the Impulse and Drill patterns.
        assert_eq!(
            f.slots,
            [
                None,
                Some(FusedGun {
                    weapon: Weapon::Fan,
                    patterns: 7,
                    relics: 0,
                }),
            ]
        );
        assert_eq!(f.restock_empty(), Some(Weapon::Drill)); // fills left, not right
        assert_eq!(Fusion::decode(&f.encode()).unwrap().slots, f.slots);
    }

    #[test]
    fn spent_bench_stays_spent_after_checkpoint() {
        let mut f = Fusion::default();
        assert!(f.open(2, true, false));
        f.award_relic(RingEtching);
        f.fuse_guns(0).unwrap();
        f.fuse_relic(0, RingEtching).unwrap();
        f.claim_reserve(1).unwrap();
        f.fuse_guns(1).unwrap();
        let token = f.encode();
        let mut loaded = Fusion::decode(&token).unwrap();
        assert_eq!(loaded.encode(), token);
        assert!(!loaded.bench_open());
        assert!(loaded.open(2, true, false));
        assert_eq!(loaded.remaining(), 0);
        assert_eq!(loaded.slots, f.slots);
        assert_eq!(loaded.fuse_guns(1), Err(FusionError::Spent));
        assert!(Fusion::decode(&token.replace("2.7.1", "2.1.1")).is_none());
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WeaponPreset {
    pub frame: usize,
    pub patterns: u8,
    pub relics: u8,
    pub name: &'static str,
    pub desc: &'static str,
}

macro_rules! presets {
    ($(($frame:literal, $patterns:literal, $profile:literal; $plain:literal, $ring:literal, $seal:literal, $spark:literal)),+ $(,)?) => {
        [
            $(
                WeaponPreset {frame:$frame,patterns:$patterns,relics:0,name:$plain,desc:$profile},
                WeaponPreset {frame:$frame,patterns:$patterns,relics:1,name:$ring,desc:concat!($profile," Реликвия кольца добавляет пульс.")},
                WeaponPreset {frame:$frame,patterns:$patterns,relics:2,name:$seal,desc:concat!($profile," Клеймо метит поражённую цель.")},
                WeaponPreset {frame:$frame,patterns:$patterns,relics:4,name:$spark,desc:concat!($profile," Искра даёт эхо после чар.")},
            )+
        ]
    };
}

/// Three frames × four possible donor sets × four single/no-relic variants.
/// Multi-relic builds remain playable but are not counted as presets.
pub const WEAPON_PRESETS: [WeaponPreset; 48] = presets![
    (0, 1, "Быстрый одиночный импульс."; "Импульс", "Импульс Кольца", "Импульс Клейма", "Импульс Искры"),
    (0, 3, "Импульс с боковыми лучами Веера."; "Всполох", "Всполох Кольца", "Всполох Клейма", "Всполох Искры"),
    (0, 5, "Импульс с пробивающим лучом Бура."; "Шило", "Шило Кольца", "Шило Клейма", "Шило Искры"),
    (0, 7, "Быстрый импульс с веером и пробойным лучом."; "Трещотка", "Трещотка Кольца", "Трещотка Клейма", "Трещотка Искры"),
    (1, 2, "Широкий веер ближнего боя."; "Веер", "Веер Кольца", "Веер Клейма", "Веер Искры"),
    (1, 3, "Веер с добавочным прямым импульсом."; "Метель", "Метель Кольца", "Метель Клейма", "Метель Искры"),
    (1, 6, "Веер с пробивающим лучом Бура."; "Гребень", "Гребень Кольца", "Гребень Клейма", "Гребень Искры"),
    (1, 7, "Широкий залп, импульс и пробивающий луч."; "Шквал", "Шквал Кольца", "Шквал Клейма", "Шквал Искры"),
    (2, 4, "Медленный пробивающий луч."; "Бур", "Бур Кольца", "Бур Клейма", "Бур Искры"),
    (2, 5, "Пробивающий луч с прямым импульсом."; "Шпиндель", "Шпиндель Кольца", "Шпиндель Клейма", "Шпиндель Искры"),
    (2, 6, "Пробивающий луч с боковыми лучами Веера."; "Распорка", "Распорка Кольца", "Распорка Клейма", "Распорка Искры"),
    (2, 7, "Тяжёлый луч с прямым импульсом и веером."; "Пролом", "Пролом Кольца", "Пролом Клейма", "Пролом Искры"),
];

#[cfg(test)]
mod preset_tests {
    use super::*;
    use std::collections::{HashSet, VecDeque};

    #[test]
    fn catalog_has_48_named_distinct_reachable_presets() {
        let distinct: HashSet<_> = WEAPON_PRESETS
            .iter()
            .map(|w| (w.frame, w.patterns, w.relics))
            .collect();
        assert_eq!(distinct.len(), 48);
        assert_eq!(
            WEAPON_PRESETS
                .iter()
                .map(|w| w.name)
                .collect::<HashSet<_>>()
                .len(),
            48
        );
        let mut f = Fusion::default();
        for relic in [RingEtching, MarkSeal, SpellSpark] {
            assert!(f.award_relic(relic));
        }
        assert!(f.open(42, false, false));
        let mut queue = VecDeque::from([f]);
        let mut seen = HashSet::new();
        let mut reached = HashSet::new();
        while let Some(f) = queue.pop_front() {
            let token = f.encode();
            if !seen.insert(token.clone()) {
                continue;
            }
            assert_eq!(Fusion::decode(&token).unwrap().encode(), token);
            for w in f.slots.iter().flatten() {
                reached.insert((w.weapon.index(), w.patterns, w.relics));
            }
            let mut next = f.clone();
            if next.restock_empty().is_some() {
                queue.push_back(next);
            }
            for slot in 0..2 {
                let mut next = f.clone();
                if next.fuse_guns(slot).is_ok() {
                    queue.push_back(next);
                }
                let mut next = f.clone();
                if next.claim_reserve(slot).is_ok() {
                    queue.push_back(next);
                }
                let mut next = f.clone();
                if next.swap_plain_reserve(slot).is_ok() {
                    queue.push_back(next);
                }
                for relic in [RingEtching, MarkSeal, SpellSpark] {
                    let mut next = f.clone();
                    if next.fuse_relic(slot, relic).is_ok() {
                        queue.push_back(next);
                    }
                }
            }
        }
        let missing: Vec<_> = distinct.difference(&reached).collect();
        assert!(missing.is_empty(), "unreachable presets: {missing:?}");
    }
}
