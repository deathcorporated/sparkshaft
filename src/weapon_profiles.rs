// SPDX-License-Identifier: GPL-3.0-only
//! Profiles and adapter from confirmed hits to the pure synergy core.
use super::{Run, guardian, melee::MeleeId};
use super::{line_clear, move_body, unit};
use crate::{
    gun_catalog::{GUNS, GunId, Motion},
    synergy::{
        CombatEvent, Effect, EventKind, Origin, PairPlan, Proc, Requirement, Role, State, Verb,
        Verbs, WeaponClass, WeaponTraits,
    },
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WeaponUnit {
    Ranged(GunId),
    Melee(MeleeId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WeaponProfile {
    pub unit: WeaponUnit,
    pub name: &'static str,
    pub traits: WeaponTraits,
    pub mark_needs_module: bool,
}
pub fn profile(unit: WeaponUnit) -> Option<WeaponProfile> {
    use {MeleeId::*, Verb::*};
    let (name, class, verbs, mark_needs_module) = match unit {
        WeaponUnit::Melee(id) => (
            id.spec().name,
            WeaponClass::Melee,
            match id {
                RushDrill | Flywheel | Quencher => Verbs::one(Tempo),
                Damper => Verbs::one(Parry).with(Tempo),
                ChainHook | Clamp => Verbs::one(Link),
                Ram => Verbs::one(Push),
                FanTooth => Verbs::one(Volley).with(Tempo),
                GroundAnchor | EaveSpear | TwinVice => Verbs::one(Link),
                RetreatStake | EchoAnvil | RatchetLoop => Verbs::one(Tempo),
                MirrorStamp => Verbs::one(Parry),
                CounterLever => Verbs::one(Push),
                FerrulePin | BracketJaw | OrbitCutter => Verbs::one(Tempo),
                CableWinch | SootSpreader | BaffleRake | RivetDismantler => Verbs::one(Link),
                BoilerBrake => Verbs::one(Push),
                TallyBlade | Tailcomb | TorqueSling | DodgeCleaver => Verbs::one(Tempo),
                AxialComb | SafetyFork | HallmarkCompass | VentWick => Verbs::one(Link),
                MarkFerry | GroundPlate | ShotTurner | PortFitter => Verbs::one(Link),
                SnapTether | CorridorGauge | CrownShear => Verbs::one(Tempo),
                ChainPress => Verbs::one(Push),
                TripwireFork | ReturnReel | FootCounter | ShotLens | VoltmeterSeal => {
                    Verbs::one(Link)
                }
                RivetDrum | GuardianMeter => Verbs::one(Tempo),
                ManaDynamo | FalseNeedle | DashDynamo | PairTribunal => Verbs::EMPTY,
                WardRoot | TwinForging => Verbs::one(Tempo),
                SwapCam | SpringJaw | FuseTong | VentLoom | CoverLatch | CrownCounter => {
                    Verbs::EMPTY
                }

                FinishGauge | ColdChisel | KnockoutSeal => Verbs::one(Tempo),
                CrossBrace => Verbs::one(Link),
                BackstopPiston => Verbs::one(Push),
                CorpseCradle => Verbs::one(Parry),
                PropSkates | ReversalSpanner => Verbs::EMPTY,

                ClockLoom | RelicGasket | LongBell | PressureRule => Verbs::one(Tempo),
                EmberWick => Verbs::one(Link),
                WardScribe => Verbs::one(Mark),
                VentRail | ScrapFuse => Verbs::EMPTY,
                FluxVaner => Verbs::one(Parry),
                AftershockProbe | KillAbacus => Verbs::one(Tempo),
                GearLedger => Verbs::one(Link),
                AfterglowClamp => Verbs::one(Push),
            },
            false,
        ),
        WeaponUnit::Ranged(id) => {
            let spec = GUNS.get(usize::from(id))?;
            let search = spec
                .pattern
                .iter()
                .any(|r| matches!(r.motion, Motion::Seek | Motion::Ghost));
            let mark = search || spec.pattern.len() == 1;
            let mut verbs = Verbs::EMPTY;
            if mark {
                verbs = verbs.with(Mark);
            }
            if spec.pattern.len() >= 2 {
                verbs = verbs.with(Volley);
            }
            if search
                || spec.pattern.iter().any(|r| {
                    matches!(
                        r.motion,
                        Motion::Return
                            | Motion::Swerve
                            | Motion::Dogleg
                            | Motion::Skim
                            | Motion::Guide
                            | Motion::Relay
                            | Motion::Seam
                            | Motion::Arc
                            | Motion::Glance
                            | Motion::Traverse
                            | Motion::Shadow
                            | Motion::Leash
                            | Motion::Wye
                            | Motion::VentCall
                            | Motion::Unison
                            | Motion::Countervoice
                    )
                })
            {
                verbs = verbs.with(Link);
            }
            let needs_module = !spec
                .pattern
                .iter()
                .any(|ray| ray.motion == Motion::RecoveryMark);
            (spec.name, WeaponClass::Ranged, verbs, mark && needs_module)
        }
    };
    Some(WeaponProfile {
        unit,
        name,
        traits: WeaponTraits::new(class, verbs),
        mark_needs_module,
    })
}
fn plan(pair: [WeaponUnit; 2]) -> Option<PairPlan> {
    Some(PairPlan::new(
        profile(pair[0])?.traits,
        profile(pair[1])?.traits,
    ))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PairError {
    Locked,
    MissingUnit,
    DuplicateUnit,
    Incompatible,
    Storage,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PairDirection {
    pub lead: WeaponProfile,
    pub follow: WeaponProfile,
    pub role: Role,
    pub rule: Requirement,
    pub missing_mark_module: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PairReceipt {
    pub tick: u64,
    pub units: [WeaponUnit; 2],
    pub proc: Proc,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Stamp {
    role: Role,
    revision: u64,
    attack: u32,
}

#[derive(Default)]
pub(super) struct BattlePairs {
    unlocked: bool,
    selected: Option<[WeaponUnit; 2]>,
    state: Option<State>,
    configured: Option<PairPlan>,
    revision: u64,
    tick: u64,
    sequence: u64,
    volley: [Option<u32>; 2],
    receipt: Option<PairReceipt>,
}
impl BattlePairs {
    fn configure(&mut self, p: PairPlan) {
        self.configured = Some(p);
        self.revision = self.revision.saturating_add(1);
        self.volley = [None; 2];
        self.receipt = None;
        if let Some(s) = &mut self.state {
            s.reconfigure(p, self.revision);
        } else {
            self.state = Some(State::new(p, self.revision));
        }
    }
}

impl Run {
    pub fn set_pair_unlocked(&mut self, unlocked: bool) {
        self.battle_pairs.unlocked = unlocked;
        if !unlocked {
            self.battle_pairs.selected = None;
            self.battle_pairs.receipt = None;
        }
    }
    pub fn weapon_pair_unlocked(&self) -> bool {
        self.battle_pairs.unlocked
    }
    pub fn active_melee_tool(&self) -> Option<MeleeId> {
        if !self.melee_active || self.mech.mounted() {
            None
        } else if self.melee_second_selected {
            self.melee_secondary.or(self.melee_loadout)
        } else {
            self.melee_loadout.or(self.melee_secondary)
        }
    }
    fn carries(&self, unit: WeaponUnit) -> bool {
        match unit {
            WeaponUnit::Melee(id) => [self.melee_loadout, self.melee_secondary].contains(&Some(id)),
            WeaponUnit::Ranged(id) => {
                GUNS.get(usize::from(id)).is_some()
                    && self
                        .fusion
                        .slots
                        .iter()
                        .flatten()
                        .any(|g| self.gun_ids[g.weapon.index()] == id)
            }
        }
    }
    pub fn equipped_pair_units(&self) -> Vec<WeaponUnit> {
        let guns = self
            .fusion
            .slots
            .iter()
            .flatten()
            .map(|g| WeaponUnit::Ranged(self.gun_ids[g.weapon.index()]));
        let melee = [self.melee_loadout, self.melee_secondary]
            .into_iter()
            .flatten()
            .map(WeaponUnit::Melee);
        let mut result = Vec::with_capacity(4);
        for item in guns.chain(melee) {
            if self.carries(item) && !result.contains(&item) {
                result.push(item);
            }
        }
        result
    }
    fn mark_ready(&self, profile: WeaponProfile) -> bool {
        if !profile.mark_needs_module
            || self.build.owned
                [crate::delve_build::Effect::Mark as usize * crate::delve_build::RANKS]
        {
            return true;
        }
        let WeaponUnit::Ranged(model) = profile.unit else {
            return false;
        };
        self.fusion
            .slots
            .iter()
            .flatten()
            .any(|g| self.gun_ids[g.weapon.index()] == model && g.relics & 2 != 0)
    }
    fn plan_in_run(&self, pair: [WeaponUnit; 2]) -> Option<PairPlan> {
        let p = plan(pair)?;
        Some(p.with_universal_relay([
            self.mark_ready(profile(pair[0])?),
            self.mark_ready(profile(pair[1])?),
        ]))
    }
    pub fn preview_weapon_pair(&self, pair: [WeaponUnit; 2]) -> Option<Vec<PairDirection>> {
        let p = self.plan_in_run(pair)?;
        let a = profile(pair[0])?;
        let b = profile(pair[1])?;
        let mut results = Vec::with_capacity(4);
        for (role, lead, follow) in [(Role::Lead, a, b), (Role::Partner, b, a)] {
            for rule in p.requirements(role) {
                results.push(PairDirection {
                    lead,
                    follow,
                    role,
                    rule,
                    missing_mark_module: lead.mark_needs_module
                        && rule.rule.trigger == EventKind::MarkApplied
                        && !self.mark_ready(lead),
                });
            }
        }
        Some(results)
    }
    pub fn selected_weapon_pair(&self) -> Option<[WeaponUnit; 2]> {
        let pair = self.battle_pairs.selected?;
        (self.weapon_pair_unlocked() && pair.into_iter().all(|u| self.carries(u))).then_some(pair)
    }
    fn eligible_pair_plan(&self, pair: [WeaponUnit; 2]) -> Result<PairPlan, PairError> {
        if !self.weapon_pair_unlocked() {
            return Err(PairError::Locked);
        }
        if pair[0] == pair[1] {
            return Err(PairError::DuplicateUnit);
        }
        if !pair.into_iter().all(|u| self.carries(u)) {
            return Err(PairError::MissingUnit);
        }
        let p = self.plan_in_run(pair).ok_or(PairError::MissingUnit)?;
        if p.ready(Role::Lead).is_none() && p.ready(Role::Partner).is_none() {
            return Err(PairError::Incompatible);
        }
        Ok(p)
    }
    pub fn check_weapon_pair(&self, pair: [WeaponUnit; 2]) -> Result<(), PairError> {
        self.eligible_pair_plan(pair).map(|_| ())
    }
    pub fn select_weapon_pair(&mut self, pair: [WeaponUnit; 2]) -> Result<(), PairError> {
        let p = self.eligible_pair_plan(pair)?;
        if Some(pair) != self.battle_pairs.selected || self.battle_pairs.configured != Some(p) {
            self.battle_pairs.selected = Some(pair);
            self.battle_pairs.configure(p);
        }
        Ok(())
    }
    pub fn cycle_weapon_pair(&mut self) -> Result<(), PairError> {
        if !self.weapon_pair_unlocked() {
            return Err(PairError::Locked);
        }
        let units = self.equipped_pair_units();
        let mut choices = Vec::with_capacity(6);
        for (i, &a) in units.iter().enumerate() {
            for &b in &units[i + 1..] {
                if let Some(p) = self.plan_in_run([a, b])
                    && (p.ready(Role::Lead).is_some() || p.ready(Role::Partner).is_some())
                {
                    choices.push([a, b]);
                }
            }
        }
        if choices.is_empty() {
            return Err(PairError::Incompatible);
        }
        let old = self.selected_weapon_pair();
        let i = choices
            .iter()
            .position(|&v| Some(v) == old)
            .map_or(0, |n| (n + 1) % choices.len());
        self.select_weapon_pair(choices[i])
    }
    pub fn weapon_pair_receipt(&self) -> Option<PairReceipt> {
        self.selected_weapon_pair()?;
        self.battle_pairs.receipt
    }
    pub(super) fn recent_weapon_pair(&self, within: u64) -> Option<PairReceipt> {
        self.weapon_pair_receipt()
            .filter(|r| self.battle_pairs.tick.saturating_sub(r.tick) <= within)
    }
    pub fn weapon_pair_cooldown(&self) -> u64 {
        self.battle_pairs
            .state
            .as_ref()
            .map_or(0, State::cooldown_remaining)
    }
    pub fn weapon_pair_pending(&self) -> Option<(Role, crate::synergy::Rule, Option<u64>, u64)> {
        self.selected_weapon_pair()?;
        self.battle_pairs.state.as_ref()?.waiting()
    }
    pub(super) fn pair_room(&mut self) {
        if let Some(p) = self
            .selected_weapon_pair()
            .and_then(|pair| self.plan_in_run(pair))
        {
            self.battle_pairs.configure(p);
        } else {
            self.battle_pairs.selected = None;
            self.battle_pairs.receipt = None;
        }
    }
    pub(super) fn pair_tick(&mut self) {
        self.battle_pairs.tick = self.battle_pairs.tick.saturating_add(1);
        if let Some(s) = &mut self.battle_pairs.state {
            s.tick(self.battle_pairs.tick);
        }
        if let Some(pair) = self.selected_weapon_pair() {
            // A module or socket can change the opener while both tools stay
            // equipped. Reconfigure stamps without resetting the cooldown.
            if let Some(p) = self.plan_in_run(pair)
                && self.battle_pairs.configured != Some(p)
            {
                self.battle_pairs.configure(p);
            }
        } else if self.battle_pairs.selected.is_some() {
            self.battle_pairs.selected = None;
            self.battle_pairs.receipt = None;
        }
    }
    pub(super) fn pair_stamp(&self, unit: WeaponUnit) -> Option<Stamp> {
        let pair = self.selected_weapon_pair()?;
        let role = if pair[0] == unit {
            Role::Lead
        } else if pair[1] == unit {
            Role::Partner
        } else {
            return None;
        };
        Some(Stamp {
            role,
            revision: self.battle_pairs.revision,
            attack: self.attack_count,
        })
    }
    pub(super) fn ranged_pair_hit(&mut self, stamp: Stamp, n: usize, applied_mark: bool) {
        if self.selected_weapon_pair().is_none() {
            return;
        }
        if stamp.revision != self.battle_pairs.revision || !self.pair_visible(n) {
            return;
        }
        let r = usize::from(stamp.role == Role::Partner);
        let ready = self
            .battle_pairs
            .state
            .as_ref()
            .and_then(|s| s.opener_rule(stamp.role));
        let kind = match ready.map(|r| r.trigger) {
            Some(EventKind::MarkApplied) if applied_mark => EventKind::MarkApplied,
            Some(EventKind::VolleyHit) if self.battle_pairs.volley[r] != Some(stamp.attack) => {
                self.battle_pairs.volley[r] = Some(stamp.attack);
                EventKind::VolleyHit
            }
            _ => EventKind::Hit,
        };
        self.pair_event(stamp, kind, Some(n));
    }
    fn pair_visible(&self, n: usize) -> bool {
        self.enemies.get(n).is_some_and(|e| {
            e.hp > 0 && line_clear(&self.layout.cover, (self.px, self.py), (e.x, e.y))
        })
    }
    pub(super) fn pair_event(&mut self, stamp: Stamp, mut kind: EventKind, n: Option<usize>) {
        let Some(units) = self.selected_weapon_pair() else {
            return;
        };
        if stamp.revision != self.battle_pairs.revision || n.is_some_and(|i| !self.pair_visible(i))
        {
            return;
        }
        if self
            .weapon_pair_pending()
            .is_some_and(|(r, _, _, _)| r != stamp.role)
            && matches!(
                kind,
                EventKind::Pushed | EventKind::MarkApplied | EventKind::VolleyHit
            )
        {
            kind = EventKind::Hit;
        }
        self.battle_pairs.sequence = self.battle_pairs.sequence.saturating_add(1);
        let Some(mut state) = self.battle_pairs.state.take() else {
            return;
        };
        let event = CombatEvent {
            tick: self.battle_pairs.tick,
            sequence: self.battle_pairs.sequence,
            revision: stamp.revision,
            role: stamp.role,
            kind,
            target: n.map(|i| i as u64),
            origin: Origin::Weapon,
        };
        let applied = state.observe_if_applied(event, |proc| self.apply_pair(proc));
        self.battle_pairs.state = Some(state);
        if let Some(proc) = applied {
            self.battle_pairs.receipt = Some(PairReceipt {
                tick: event.tick,
                units,
                proc,
            });
        }
    }
    fn apply_pair(&mut self, proc: Proc) -> bool {
        let Ok(n) = usize::try_from(proc.target) else {
            return false;
        };
        let Some(e) = self.enemies.get_mut(n) else {
            return false;
        };
        if e.hp <= 0 {
            return false;
        }
        let pos = (e.x, e.y);
        let applied = match proc.effect {
            Effect::Stagger { ticks } if !guardian(e.kind) => {
                let changed = e.windup > 0 || e.recovery < u16::from(ticks);
                e.windup = 0;
                e.recovery = e.recovery.max(u16::from(ticks));
                changed
            }
            Effect::Repulse { strength } if !guardian(e.kind) => {
                let d = unit(e.x - self.px, e.y - self.py);
                let radius = e.radius();
                for _ in 0..strength.min(8) {
                    move_body(&self.layout.cover, &mut e.x, &mut e.y, d.0, d.1, radius);
                }
                pos != (e.x, e.y)
            }
            Effect::Echo { damage } | Effect::Cut { bonus: damage } => {
                let hp = e.hp;
                self.damage_raw(n, i16::from(damage));
                self.enemies[n].hp < hp
            }
            Effect::Brace { ticks } => {
                let raised = u16::from(ticks).max(self.invuln);
                let changed = raised > self.invuln;
                self.invuln = raised;
                changed
            }
            Effect::Recharge { amount } => {
                let old = self.stamina;
                self.stamina = (old + f32::from(amount)).min(super::STAMINA);
                self.stamina > old
            }
            _ => false,
        };
        if applied {
            let (x, y) = match proc.effect {
                Effect::Brace { .. } | Effect::Recharge { .. } => (self.px, self.py),
                _ => pos,
            };
            self.effect(x, y, 10., 15, 5);
        }
        applied
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        delve::{Enemy, Input, Mode},
        delve_build::{Effect as Mod, RANKS},
        delve_layout::Rect,
    };

    fn duel() -> Run {
        let mut r = Run::new();
        r.mode = Mode::Fight;
        r.px = 170.;
        r.py = 116.;
        r.auto_aim = false;
        r.layout.cover.clear();
        r.props.clear();
        r.enemies = vec![Enemy {
            x: 194.,
            y: 116.,
            kind: 0,
            hp: 100,
            max_hp: 100,
            attack_dir: (0., 0.),
            windup: 400,
            recovery: 0,
            marked: 0,
            cooldown: 0,
            lunge: 0,
        }];
        r
    }
    fn step(r: &mut Run, n: usize) {
        for _ in 0..n {
            r.step(Input::default());
        }
    }
    fn fire(r: &mut Run) {
        r.step(Input {
            ax: 1,
            fire: true,
            ..Input::default()
        });
    }
    fn toggle(r: &mut Run) {
        r.step(Input {
            melee_toggle: true,
            ..Input::default()
        });
    }
    fn swap(r: &mut Run) {
        r.step(Input {
            weapon_shift: 1,
            ..Input::default()
        });
    }
    fn setup(r: &mut Run, a: WeaponUnit, b: WeaponUnit) {
        r.set_pair_unlocked(true);
        r.select_weapon_pair([a, b]).unwrap();
    }
    fn parry(r: &mut Run) {
        toggle(r);
        fire(r);
        step(r, 3);
        r.friendly(
            r.px + 22.,
            r.py,
            (-1., 0.),
            r.build.stats(),
            false,
            false,
            0,
        );
        r.shots.last_mut().unwrap().hostile = true;
        step(r, 1);
        assert!(!r.shots.iter().any(|p| p.hostile));
        assert!(r.weapon_pair_pending().is_some());
    }

    #[test]
    fn ranged_ranged_real_volley_then_swap_and_hit_awards_only_one_echo() {
        let mut r = duel();
        setup(&mut r, WeaponUnit::Ranged(1), WeaponUnit::Ranged(0));
        swap(&mut r);
        fire(&mut r);
        step(&mut r, 7);
        assert!(r.weapon_pair_pending().is_some());
        assert_eq!(r.weapon_pair_receipt(), None);
        swap(&mut r);
        step(&mut r, 12);
        let hp = r.enemies[0].hp;
        fire(&mut r);
        step(&mut r, 6);
        let receipt = r.weapon_pair_receipt().unwrap();
        assert_eq!(receipt.proc.effect, Effect::Echo { damage: 2 });
        assert_eq!(r.enemies[0].hp, hp - 3);
        assert_eq!(r.weapon_pair_pending(), None);
        assert!(r.weapon_pair_cooldown() > 0);
        step(&mut r, 16);
        swap(&mut r);
        fire(&mut r);
        step(&mut r, 6);
        assert_eq!(r.weapon_pair_receipt(), Some(receipt));
        assert_eq!(r.weapon_pair_pending(), None);
    }

    #[test]
    fn melee_melee_real_parry_then_other_melee_strike_interrupts() {
        let mut r = duel();
        r.melee_loadout = Some(MeleeId::Damper);
        r.melee_secondary = Some(MeleeId::RushDrill);
        setup(
            &mut r,
            WeaponUnit::Melee(MeleeId::Damper),
            WeaponUnit::Melee(MeleeId::RushDrill),
        );
        parry(&mut r);
        swap(&mut r);
        step(&mut r, 25);
        assert_eq!(r.active_melee_tool(), Some(MeleeId::RushDrill));
        fire(&mut r);
        step(&mut r, 7);
        assert_eq!(
            r.weapon_pair_receipt().unwrap().proc.effect,
            Effect::Stagger { ticks: 12 }
        );
        assert_eq!(r.enemies[0].windup, 0);
    }

    #[test]
    fn melee_to_ranged_parry_then_real_volley_uses_pair_role_not_active_weapon() {
        let mut r = duel();
        r.melee_loadout = Some(MeleeId::Damper);
        setup(
            &mut r,
            WeaponUnit::Melee(MeleeId::Damper),
            WeaponUnit::Ranged(1),
        );
        parry(&mut r);
        toggle(&mut r);
        swap(&mut r);
        fire(&mut r);
        step(&mut r, 6);
        assert_eq!(
            r.weapon_pair_receipt().unwrap().proc.effect,
            Effect::Stagger { ticks: 10 }
        );
    }

    #[test]
    fn ranged_to_melee_marks_an_enemy_then_applies_one_real_cut() {
        let mut r = duel();
        r.melee_loadout = Some(MeleeId::RushDrill);
        setup(
            &mut r,
            WeaponUnit::Ranged(0),
            WeaponUnit::Melee(MeleeId::RushDrill),
        );
        assert!(
            r.preview_weapon_pair(r.selected_weapon_pair().unwrap())
                .unwrap()[0]
                .missing_mark_module
        );
        r.build.owned[Mod::Mark as usize * RANKS] = true;
        fire(&mut r);
        step(&mut r, 5);
        assert!(r.enemies[0].marked > 0 && r.weapon_pair_pending().is_some());
        let hp = r.enemies[0].hp;
        toggle(&mut r);
        fire(&mut r);
        step(&mut r, 7);
        assert_eq!(
            r.weapon_pair_receipt().unwrap().proc.effect,
            Effect::Cut { bonus: 3 }
        );
        assert_eq!(r.enemies[0].hp, hp - 6);
    }

    #[test]
    fn innate_recovery_mark_then_a_melee_hit_applies_cut_without_a_module() {
        let mut r = duel();
        r.gun_ids[0] = 73;
        r.melee_loadout = Some(MeleeId::RushDrill);
        r.enemies[0].windup = 0;
        r.enemies[0].recovery = 75;
        setup(
            &mut r,
            WeaponUnit::Ranged(73),
            WeaponUnit::Melee(MeleeId::RushDrill),
        );
        assert!(!r.build.stats().mark);
        fire(&mut r);
        step(&mut r, 6);
        assert!(r.enemies[0].marked > 0);
        assert_eq!(
            r.weapon_pair_pending().unwrap().1.trigger,
            EventKind::MarkApplied
        );
        toggle(&mut r);
        fire(&mut r);
        step(&mut r, 8);
        assert_eq!(
            r.weapon_pair_receipt().unwrap().proc.effect,
            Effect::Cut { bonus: 3 }
        );
    }

    #[test]
    fn confirmed_ghost_hit_behind_cover_never_opens_a_pair() {
        let mut r = duel();
        r.melee_loadout = Some(MeleeId::RushDrill);
        r.gun_ids[0] = 10;
        setup(
            &mut r,
            WeaponUnit::Ranged(10),
            WeaponUnit::Melee(MeleeId::RushDrill),
        );
        r.build.owned[Mod::Mark as usize * RANKS] = true;
        r.layout.cover.push(Rect {
            x: 180,
            y: 104,
            w: 6,
            h: 24,
        });
        fire(&mut r);
        step(&mut r, 6);
        assert!(r.enemies[0].hp < 100);
        assert!(r.enemies[0].marked > 0);
        assert_eq!(r.weapon_pair_pending(), None);
        assert_eq!(r.weapon_pair_receipt(), None);
    }

    #[test]
    fn locked_or_unequipped_pair_and_proc_echo_never_publish() {
        let mut r = duel();
        let roster = [WeaponUnit::Ranged(1), WeaponUnit::Ranged(0)];
        assert_eq!(r.select_weapon_pair(roster), Err(PairError::Locked));
        swap(&mut r);
        fire(&mut r);
        step(&mut r, 7);
        assert_eq!(r.weapon_pair_pending(), None);
        r.set_pair_unlocked(true);
        assert_eq!(r.selected_weapon_pair(), None);
        assert_eq!(
            r.select_weapon_pair([roster[0], WeaponUnit::Melee(MeleeId::RushDrill)]),
            Err(PairError::MissingUnit)
        );
        r.select_weapon_pair(roster).unwrap();
        r.gun_ids[0] = 2;
        step(&mut r, 18);
        fire(&mut r);
        step(&mut r, 8);
        assert_eq!(r.selected_weapon_pair(), None);
        assert_eq!(r.weapon_pair_receipt(), None);
    }

    #[test]
    fn guardian_noop_preserves_parry_until_a_real_stagger_on_a_living_enemy() {
        let mut r = duel();
        r.enemies[0].kind = 4;
        r.melee_loadout = Some(MeleeId::Damper);
        setup(
            &mut r,
            WeaponUnit::Melee(MeleeId::Damper),
            WeaponUnit::Ranged(1),
        );
        parry(&mut r);
        toggle(&mut r);
        swap(&mut r);
        fire(&mut r);
        step(&mut r, 6);
        assert!(r.enemies[0].hp < 100 && r.enemies[0].windup > 0);
        assert_eq!(r.weapon_pair_receipt(), None);
        assert!(r.weapon_pair_pending().is_some());
        assert_eq!(r.weapon_pair_cooldown(), 0);
        r.enemies[0].x = 290.;
        r.enemies[0].y = 160.;
        let foe = duel().enemies.remove(0);
        r.enemies.push(foe);
        step(&mut r, 14);
        fire(&mut r);
        step(&mut r, 6);
        let result = r
            .weapon_pair_receipt()
            .expect("another live target accepts the stagger");
        assert_eq!(
            (result.proc.target, result.proc.effect),
            (1, Effect::Stagger { ticks: 10 })
        );
        assert_eq!(r.enemies[1].windup, 0);
        assert!(r.weapon_pair_pending().is_none());
    }

    #[test]
    fn guardian_still_takes_unblocked_echo_damage() {
        let mut r = duel();
        r.enemies[0].kind = 4;
        setup(&mut r, WeaponUnit::Ranged(1), WeaponUnit::Ranged(0));
        swap(&mut r);
        fire(&mut r);
        step(&mut r, 7);
        swap(&mut r);
        step(&mut r, 12);
        let hp = r.enemies[0].hp;
        fire(&mut r);
        step(&mut r, 6);
        assert_eq!(r.enemies[0].hp, hp - 3);
        assert_eq!(
            r.weapon_pair_receipt().unwrap().proc.effect,
            Effect::Echo { damage: 2 }
        );
    }

    #[test]
    fn a_lethal_followup_does_not_announce_a_proc_on_a_dead_target() {
        let mut r = duel();
        let mut spare = duel().enemies.remove(0);
        spare.x = 300.;
        spare.y = 170.;
        r.enemies.push(spare);
        setup(&mut r, WeaponUnit::Ranged(1), WeaponUnit::Ranged(0));
        swap(&mut r);
        fire(&mut r);
        step(&mut r, 7);
        swap(&mut r);
        step(&mut r, 12);
        r.enemies[0].hp = 1;
        fire(&mut r);
        step(&mut r, 6);
        assert_eq!(r.enemies[0].hp, 0);
        assert_eq!(r.weapon_pair_receipt(), None);
        assert_eq!(r.weapon_pair_cooldown(), 0);
        assert!(r.weapon_pair_pending().is_some()); // lost target, no transfer to another enemy
    }

    #[test]
    fn a_real_ghost_followup_behind_cover_has_no_receipt_and_does_not_spend_window() {
        let mut r = duel();
        r.gun_ids[1] = 10;
        r.build.owned[Mod::Mark as usize * RANKS] = true;
        setup(&mut r, WeaponUnit::Ranged(0), WeaponUnit::Ranged(10));
        fire(&mut r);
        step(&mut r, 5);
        assert!(r.weapon_pair_pending().is_some());
        r.layout.cover.push(Rect {
            x: 183,
            y: 100,
            w: 5,
            h: 35,
        });
        swap(&mut r);
        step(&mut r, 9);
        let hp = r.enemies[0].hp;
        fire(&mut r);
        step(&mut r, 6);
        assert!(r.enemies[0].hp < hp);
        assert_eq!(r.weapon_pair_receipt(), None);
        assert_eq!(r.weapon_pair_cooldown(), 0);
        assert!(r.weapon_pair_pending().is_some());
    }

    #[test]
    fn equal_traits_in_another_hotbar_slot_do_not_adopt_stale_volley() {
        let mut r = duel();
        assert_eq!(
            profile(WeaponUnit::Ranged(4)).unwrap().traits,
            profile(WeaponUnit::Ranged(1)).unwrap().traits
        );
        r.gun_ids[1] = 4;
        setup(&mut r, WeaponUnit::Ranged(4), WeaponUnit::Ranged(0));
        swap(&mut r);
        fire(&mut r);
        assert!(!r.queued_rays.is_empty());
        r.gun_ids[0] = 1;
        r.gun_ids[1] = 0;
        r.select_weapon_pair([WeaponUnit::Ranged(1), WeaponUnit::Ranged(0)])
            .unwrap();
        let hp = r.enemies[0].hp;
        step(&mut r, 18);
        assert!(r.enemies[0].hp < hp); // both real stale bullets still hit normally
        assert_eq!(r.weapon_pair_pending(), None);
        assert_eq!(r.weapon_pair_receipt(), None);
        swap(&mut r);
        fire(&mut r);
        step(&mut r, 8);
        assert!(r.weapon_pair_pending().is_some()); // current loadout can open a fresh real window
    }
}

#[cfg(test)]
#[path = "universal_pair_0141_qa.rs"]
mod universal_pair_0141_qa;

#[cfg(test)]
#[path = "pair_catalog_0141_qa.rs"]
mod pair_catalog_0141_qa;
