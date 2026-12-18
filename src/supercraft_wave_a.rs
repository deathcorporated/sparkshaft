// SPDX-License-Identifier: GPL-3.0-only
//! Optional Wave-A forge recipes and paid combat profiles; no save registration.
use super::*;
use crate::delve_build::Effect as Chip;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecipeId {
    Discharger,
    Interferometer,
    ReturnPress,
    Pendulum,
}
impl RecipeId {
    pub const ALL: [Self; 4] = [
        Self::Discharger,
        Self::Interferometer,
        Self::ReturnPress,
        Self::Pendulum,
    ];
    pub fn spec(self) -> &'static Recipe {
        &RECIPES[self as usize]
    }
    fn bit(self) -> u8 {
        1 << (self as u8)
    }
}
pub const MATERIALS: [&str; 4] = ["ЖИЛА УЗЛА", "МЕДНЫЙ ПЛОМБИР", "РЕЛЕ ПРЕССА", "КОЛЬЦО ЭХА"];
#[derive(Clone, Copy)]
pub struct Recipe {
    pub title: &'static str,
    pub prompt: &'static str,
    pub depth: usize,
    pub price: u16,
    pub pairs: [(Chip, Chip); 2],
}

pub const RECIPES: [Recipe; 4] = [
    Recipe {
        title: "РАЗРЯДНИК",
        prompt: "ПАРИРОВАНИЕ ЗАРЯЖАЕТ СИНИЙ КУПОЛ",
        depth: 18,
        price: 15,
        pairs: [(Chip::Bounce, Chip::Pulse), (Chip::Phase, Chip::Mark)],
    },
    Recipe {
        title: "ИНТЕРФЕРОМЕТР",
        prompt: "ПРОБОЙ МЕТКИ ПЕРЕНОСИТ ЕЁ НА ДАЛЬНЮЮ ЦЕЛЬ",
        depth: 24,
        price: 18,
        pairs: [(Chip::Chain, Chip::Mark), (Chip::Pierce, Chip::Split)],
    },
    Recipe {
        title: "ОБРАТНЫЙ ПРЕСС",
        prompt: "ДВА ТОЛЧКА ВЗРЫВАЮТ СТАРУЮ ТОЧКУ",
        depth: 30,
        price: 23,
        pairs: [(Chip::Pulse, Chip::Shard), (Chip::Chain, Chip::Bounce)],
    },
    Recipe {
        title: "ЗВЕНЯЩИЙ МАЯТНИК",
        prompt: "БЛИЖНИЙ УДАР И ДАЛЬНИЙ ОТВЕТ БУДЯТ ЭХО",
        depth: 36,
        price: 27,
        pairs: [(Chip::Phase, Chip::Split), (Chip::Mark, Chip::Shard)],
    },
];

/// Own receipts/material bank: no writes to old masterwork stock, relics or
/// inventory. A future UI awards real boss receipts, never calls it on entry.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WaveStock {
    purchased: u8,
    crafted: u8,
    receipts: u8,
    used: u8,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Blueprint,
    Depth,
    Materials,
    Synergies,
    Duplicate,
    Bench,
}
impl WaveStock {
    pub fn receipt_mask(&self) -> u8 {
        self.receipts
    }
    pub fn has_recipe(&self, id: RecipeId) -> bool {
        self.purchased & id.bit() != 0
    }
    pub fn owns(&self, id: RecipeId) -> bool {
        self.crafted & id.bit() != 0
    }
    pub fn materials(&self) -> [u8; 4] {
        let full_sets = (self.receipts >> 4).count_ones() as u8;
        std::array::from_fn(|i| (((self.receipts >> i) & 1) + full_sets).saturating_sub(self.used))
    }
    pub fn buy(&mut self, id: RecipeId, tokens: &mut u16) -> bool {
        if self.has_recipe(id) {
            return false;
        }
        let Some(balance) = tokens.checked_sub(id.spec().price) else {
            return false;
        };
        *tokens = balance;
        self.purchased |= id.bit();
        true
    }
    /// Milestones 0..=3 grant one material each; 4..=7 grant a complete
    /// set. Once-only receipts allow all four shapes but no endless farming.
    pub fn grant_clear(&mut self, milestone: u8) -> bool {
        if milestone >= 8 || self.receipts & (1 << milestone) != 0 {
            return false;
        }
        self.receipts |= 1 << milestone;
        true
    }
    pub fn check(&self, id: RecipeId, depth: usize, build: &Build) -> Result<(), Error> {
        if !self.has_recipe(id) {
            return Err(Error::Blueprint);
        }
        if self.owns(id) {
            return Err(Error::Duplicate);
        }
        let recipe = id.spec();
        if depth < recipe.depth {
            return Err(Error::Depth);
        }
        if self.materials().contains(&0) {
            return Err(Error::Materials);
        }
        let stats = build.stats();
        if recipe
            .pairs
            .iter()
            .any(|&(a, b)| stats.level(a) == 0 || stats.level(b) == 0)
        {
            return Err(Error::Synergies);
        }
        Ok(())
    }
    /// Witness gets updated only after the bench accepts one paid charge.
    pub fn craft(
        &mut self,
        id: RecipeId,
        depth: usize,
        build: &Build,
        bench: &mut Fusion,
    ) -> Result<crate::delve_forge::FusionOutcome, Error> {
        self.check(id, depth, build)?;
        let outcome = bench.fabricate().map_err(|_| Error::Bench)?;
        self.used += 1;
        self.crafted |= id.bit();
        Ok(outcome)
    }
    pub fn encode(&self) -> String {
        format!(
            "wa1:{}:{}:{}:{}",
            self.purchased, self.crafted, self.receipts, self.used
        )
    }
    pub fn decode(raw: &str) -> Option<Self> {
        let [tag, purchased, crafted, receipts, used]: [&str; 5] =
            raw.split(':').take(6).collect::<Vec<_>>().try_into().ok()?;
        if tag != "wa1" {
            return None;
        }
        let stock = Self {
            purchased: purchased.parse().ok()?,
            crafted: crafted.parse().ok()?,
            receipts: receipts.parse().ok()?,
            used: used.parse().ok()?,
        };
        if stock.purchased & !15 != 0
            || stock.crafted & !stock.purchased != 0
            || stock.used != stock.crafted.count_ones() as u8
            || stock.used
                > u8::from(stock.receipts & 15 == 15) + (stock.receipts >> 4).count_ones() as u8
        {
            return None;
        }
        Some(stock)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Signal {
    Parried,
    /// Capture marked state before the ordinary hit. This event does not
    /// apply the old shot twice, and synthetic supercraft hits are never fed back.
    PiercedMark {
        target: usize,
    },
    /// Position of the displaced enemy BEFORE the confirmed movement.
    Pushed {
        target: usize,
        from: (i32, i32),
    },
    MeleeLanded {
        target: usize,
    },
    RangedLanded {
        target: usize,
    },
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    pub id: RecipeId,
    pub point: (f32, f32),
    pub ticks: u8,
    pub radius: f32,
}
#[derive(Default)]
pub struct WaveCombat {
    active: Option<RecipeId>,
    cooldown: u8,
    arm: Option<Cue>,
    charges: u8,
    target: Option<usize>,
}
impl WaveCombat {
    pub fn active(&self) -> Option<RecipeId> {
        self.active
    }
    pub fn cue(&self) -> Option<Cue> {
        self.arm
    }
    pub fn charges(&self) -> u8 {
        self.charges
    }
}

impl Run {
    /// Legitimate loadout change only; selecting again cannot reset recovery.
    /// Call on selection changes; normal weapons and stats remain intact.
    pub fn equip_wave_a(&mut self, id: Option<RecipeId>, stock: &WaveStock) -> bool {
        if id.is_some_and(|id| !stock.owns(id)) {
            return false;
        }
        if self.wave_a.active != id {
            self.wave_a.active = id;
            self.wave_a.arm = None;
            self.wave_a.target = None;
            self.wave_a.charges = 0;
        }
        true
    }

    /// Call from the actual fight adapter only for confirmed non-synthetic events.
    pub fn wave_a_signal(&mut self, event: Signal) {
        if self.mode != Mode::Fight || self.wave_a.cooldown > 0 {
            return;
        }
        let Some(id) = self.wave_a.active else {
            return;
        };
        match (id, event) {
            (RecipeId::Discharger, Signal::Parried) if self.wave_a.arm.is_none() => {
                // Short grounded ring, during which the next damage
                // hit is canceled (cannot bank across rooms or chain at no cost).
                self.wave_a.arm = Some(Cue {
                    id,
                    point: (self.px, self.py),
                    ticks: 20,
                    radius: 19.,
                });
                self.wave_a.cooldown = 98;
            }
            (RecipeId::Interferometer, Signal::PiercedMark { target }) => {
                let Some(src) = self.enemies.get(target).filter(|e| e.marked > 0) else {
                    return;
                };
                let origin = (src.x, src.y);
                let next = self
                    .enemies
                    .iter()
                    .enumerate()
                    .filter(|(i, e)| {
                        *i != target
                            && e.hp > 0
                            && e.marked == 0
                            && dist2(e.x - origin.0, e.y - origin.1) <= 100. * 100.
                            && line_clear(&self.layout.cover, origin, (e.x, e.y))
                    })
                    .max_by(|(_, a), (_, b)| {
                        dist2(a.x - origin.0, a.y - origin.1)
                            .total_cmp(&dist2(b.x - origin.0, b.y - origin.1))
                    })
                    .map(|(i, _)| i);
                if let Some(n) = next {
                    let retained = self.enemies[target].marked.max(80);
                    self.enemies[target].marked = 0;
                    self.enemies[n].marked = retained;
                    let p = (self.enemies[n].x, self.enemies[n].y);
                    self.effect(p.0, p.1, 14., 20, 2);
                    self.wave_a.arm = Some(Cue {
                        id,
                        point: p,
                        ticks: 30,
                        radius: 14.,
                    });
                    self.wave_a.cooldown = 78;
                }
            }
            (RecipeId::ReturnPress, Signal::Pushed { target, from })
                if self.wave_a.arm.is_none() =>
            {
                if self.enemies.get(target).is_none_or(|e| e.hp <= 0) {
                    return;
                }
                self.wave_a.charges += 1;
                if self.wave_a.charges == 2 {
                    self.wave_a.charges = 0;
                    self.wave_a.arm = Some(Cue {
                        id,
                        point: (from.0 as f32, from.1 as f32),
                        ticks: 14,
                        radius: 29.,
                    });
                    self.wave_a.target = Some(target);
                    self.wave_a.cooldown = 96;
                }
            }
            (RecipeId::Pendulum, Signal::MeleeLanded { target }) if self.wave_a.arm.is_none() => {
                let Some(e) = self.enemies.get(target) else {
                    return;
                };
                self.wave_a.arm = Some(Cue {
                    id,
                    point: (e.x, e.y),
                    ticks: 38,
                    radius: 21.,
                });
                self.wave_a.target = Some(target);
            }
            (RecipeId::Pendulum, Signal::RangedLanded { target })
                if self.wave_a.target != Some(target) && self.wave_a.cooldown == 0 =>
            {
                if let Some(arm) = &mut self.wave_a.arm {
                    arm.ticks = 11;
                    self.wave_a.cooldown = 104;
                }
            }
            _ => (),
        }
    }
    /// Trap/field update after walking. Paint the armed location independently.
    pub fn wave_a_tick(&mut self) {
        if self.mode != Mode::Fight {
            return;
        }
        self.wave_a.cooldown = self.wave_a.cooldown.saturating_sub(1);
        if let Some(mut cue) = self.wave_a.arm.take() {
            cue.ticks = cue.ticks.saturating_sub(1);
            if cue.ticks > 0 {
                self.wave_a.arm = Some(cue);
            } else {
                if cue.id == RecipeId::ReturnPress
                    || cue.id == RecipeId::Pendulum && self.wave_a.cooldown > 0
                {
                    let exclude = if cue.id == RecipeId::ReturnPress {
                        self.wave_a.target
                    } else {
                        None
                    };
                    self.area(cue.point.0, cue.point.1, cue.radius, 3, exclude);
                }
                self.wave_a.target = None;
            }
        }
    }
    pub(super) fn wave_a_guard(&mut self) -> bool {
        if self
            .wave_a
            .arm
            .is_some_and(|cue| cue.id == RecipeId::Discharger)
        {
            self.wave_a.arm = None;
            self.effect(self.px, self.py, 19., 18, 5);
            true
        } else {
            false
        }
    }
    pub(super) fn wave_a_enter(&mut self) {
        self.wave_a.arm = None;
        self.wave_a.target = None;
        self.wave_a.charges = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::delve_build::RANKS;
    fn build(id: RecipeId) -> Build {
        let mut b = Build::default();
        for (a, c) in id.spec().pairs {
            b.owned[a as usize * RANKS] = true;
            b.owned[c as usize * RANKS] = true;
        }
        b
    }
    fn enemy(x: f32) -> Enemy {
        Enemy {
            x,
            y: 120.,
            hp: 40,
            max_hp: 40,
            kind: 0,
            windup: 0,
            recovery: 999,
            attack_dir: (0., 0.),
            marked: 0,
            cooldown: 0,
            lunge: 0,
        }
    }
    fn arena(id: RecipeId) -> Run {
        let mut r = Run::new();
        r.enter(1, 0);
        r.enemies = vec![enemy(170.), enemy(194.), enemy(258.)];
        r.layout.cover.clear();
        r.props.clear();
        r.hero_guard_ready = false;
        let mut s = WaveStock::default();
        s.buy(id, &mut 100);
        s.grant_clear(4);
        assert!(r.fusion.open(6, false, false));
        s.craft(id, 48, &build(id), &mut r.fusion).unwrap();
        assert!(r.equip_wave_a(Some(id), &s));
        r
    }
    fn advance(r: &mut Run, n: usize) {
        for _ in 0..n {
            r.step(Input::default());
        }
    }
    #[test]
    fn stock_preserves_old_masterworks_and_each_recipe_has_an_affordable_path() {
        let mut s = WaveStock::default();
        let mut f = Fusion::default();
        let old = crate::supercraft::MasterStock::default();
        let baseline = old.encode();
        let mut tokens = 200;
        for receipt in 4..=7 {
            assert!(s.grant_clear(receipt));
            assert!(!s.grant_clear(receipt));
        }
        for (id, room) in RecipeId::ALL.into_iter().zip([6, 18, 30, 42]) {
            assert!(s.buy(id, &mut tokens));
            f.open(room, false, false);
            let snapshot = s.clone();
            assert_eq!(s.craft(id, 0, &build(id), &mut f), Err(Error::Depth));
            assert_eq!(
                s.craft(id, 48, &Build::default(), &mut f),
                Err(Error::Synergies)
            );
            assert_eq!(
                s.craft(id, 48, &build(id), &mut Fusion::default()),
                Err(Error::Bench)
            );
            assert_eq!(s, snapshot);
            assert_eq!(f.remaining(), 3);
            s.craft(id, 48, &build(id), &mut f).unwrap();
            assert_eq!(s.craft(id, 48, &build(id), &mut f), Err(Error::Duplicate));
            assert_eq!(WaveStock::decode(&s.encode()), Some(s.clone()));
            assert_eq!(f.remaining(), 2);
        }
        assert_eq!(s.materials(), [0; 4]);
        assert_eq!(old.encode(), baseline);
        assert_eq!(WaveStock::decode("wa1:15:15:4:4"), None);
    }
    #[test]
    fn discharger_soaks_exactly_one_real_hit() {
        let mut r = arena(RecipeId::Discharger);
        r.wave_a_signal(Signal::Parried);
        r.hurt();
        assert_eq!(r.hp, HP);
        advance(&mut r, 22);
        r.wave_a_signal(Signal::Parried);
        r.hurt();
        assert_eq!(r.hp, HP - 1);
    }
    #[test]
    fn mark_transfer_selects_farthest_visible_with_no_repeated_damage() {
        let mut r = arena(RecipeId::Interferometer);
        r.enemies[0].marked = 75;
        r.layout.cover.push(Rect {
            x: 227,
            y: 106,
            w: 4,
            h: 32,
        });
        r.wave_a_signal(Signal::PiercedMark { target: 0 });
        assert_eq!(
            (
                r.enemies[0].marked,
                r.enemies[1].marked,
                r.enemies[2].marked
            ),
            (0, 80, 0)
        );
        assert_eq!((r.enemies[0].hp, r.enemies[1].hp), (40, 40));
    }
    #[test]
    fn press_requires_two_pushes_and_cannot_damage_same_donor() {
        let mut r = arena(RecipeId::ReturnPress);
        r.wave_a_signal(Signal::Pushed {
            target: 0,
            from: (180, 120),
        });
        assert!(r.wave_a.cue().is_none());
        r.wave_a_signal(Signal::Pushed {
            target: 0,
            from: (180, 120),
        });
        advance(&mut r, 13);
        assert_eq!(r.enemies[1].hp, 40);
        advance(&mut r, 1);
        assert_eq!((r.enemies[0].hp, r.enemies[1].hp), (40, 37));
    }
    #[test]
    fn pendulum_needs_a_second_enemy_for_the_ranged_reply() {
        let mut r = arena(RecipeId::Pendulum);
        r.wave_a_signal(Signal::MeleeLanded { target: 0 });
        r.wave_a_signal(Signal::RangedLanded { target: 0 });
        advance(&mut r, 38);
        assert_eq!(r.enemies[0].hp, 40);
        r.wave_a_signal(Signal::MeleeLanded { target: 0 });
        r.wave_a_signal(Signal::RangedLanded { target: 2 });
        advance(&mut r, 11);
        assert_eq!((r.enemies[0].hp, r.enemies[2].hp), (37, 40));
    }
}

#[cfg(test)]
mod confirmed_combat {
    use super::*;
    use crate::{delve::melee::MeleeId, delve_build::RANKS, delve_forge::Weapon};
    fn build(id: RecipeId) -> Build {
        let mut b = Build::default();
        for (a, c) in id.spec().pairs {
            b.owned[a as usize * RANKS] = true;
            b.owned[c as usize * RANKS] = true;
        }
        b
    }
    fn enemy(x: f32, y: f32) -> Enemy {
        Enemy {
            x,
            y,
            hp: 40,
            max_hp: 40,
            kind: 0,
            windup: 0,
            recovery: 999,
            attack_dir: (0., 0.),
            marked: 0,
            cooldown: 999,
            lunge: 0,
        }
    }
    fn pilot(id: RecipeId) -> Run {
        let mut r = Run::new();
        r.enter(1, 0);
        r.layout.cover.clear();
        r.props.clear();
        r.px = 180.;
        r.py = 125.;
        r.enemies = vec![enemy(336., 184.)];
        r.hero_guard_ready = false;
        let mut stock = WaveStock::default();
        stock.buy(id, &mut 100);
        stock.grant_clear(4);
        r.fusion.open(6, false, false);
        stock.craft(id, 48, &build(id), &mut r.fusion).unwrap();
        assert!(r.equip_wave_a(Some(id), &stock));
        r
    }
    #[test]
    fn held_melee_damper_parry_activates_and_consumes_one_guard() {
        let mut r = pilot(RecipeId::Discharger);
        r.melee_loadout = Some(MeleeId::Damper);
        r.melee_active = true;
        r.friendly(
            215.,
            125.,
            (-1., 0.),
            Build::default().stats(),
            false,
            false,
            0,
        );
        r.shots.last_mut().unwrap().hostile = true;
        r.step(Input {
            ax: 1,
            fire: true,
            ..Input::default()
        });
        for _ in 0..7 {
            r.step(Input::default());
        }
        assert!(r.wave_a.cue().is_some());
        assert!(r.shots.is_empty());
        r.hurt();
        assert_eq!(r.hp, HP);
        assert!(r.wave_a.cue().is_none());
    }
    #[test]
    fn genuine_drill_impact_moves_existing_mark_into_far_target() {
        let mut r = pilot(RecipeId::Interferometer);
        r.enemies = vec![enemy(205., 125.), enemy(252., 147.)];
        r.enemies[0].marked = 100;
        r.fusion.slots[0] = Some(FusedGun::plain(Weapon::Drill));
        r.weapon = Weapon::Drill.index();
        for _ in 0..22 {
            r.step(Input {
                ax: 1,
                fire: true,
                ..Input::default()
            });
        }
        assert!(r.enemies[0].hp < 40);
        assert!(r.enemies[1].marked > 0);
        assert_eq!(r.enemies[0].marked, 0);
    }
}

#[cfg(test)]
mod pair_coexistence {
    use super::*;
    use crate::{
        delve::melee::MeleeId, delve::weapon_profiles::WeaponUnit, delve_build::RANKS,
        synergy::Effect,
    };
    #[test]
    fn one_actual_parry_arms_one_craft_guard_and_one_pair_then_no_repeat() {
        let mut r = Run::new();
        r.mode = Mode::Fight;
        r.px = 170.;
        r.py = 116.;
        r.auto_aim = false;
        r.layout.cover.clear();
        r.props.clear();
        r.hero_guard_ready = false;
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
        r.melee_loadout = Some(MeleeId::Damper);
        r.set_pair_unlocked(true);
        assert!(
            r.select_weapon_pair([WeaponUnit::Melee(MeleeId::Damper), WeaponUnit::Ranged(1)])
                .is_ok()
        );
        let id = RecipeId::Discharger;
        let mut b = Build::default();
        for (a, c) in id.spec().pairs {
            b.owned[a as usize * RANKS] = true;
            b.owned[c as usize * RANKS] = true;
        }
        let mut stock = WaveStock::default();
        stock.buy(id, &mut 100);
        stock.grant_clear(4);
        r.fusion.open(6, false, false);
        stock.craft(id, 48, &b, &mut r.fusion).unwrap();
        assert!(r.equip_wave_a(Some(id), &stock));
        r.step(Input {
            melee_toggle: true,
            ..Input::default()
        });
        r.step(Input {
            ax: 1,
            fire: true,
            ..Input::default()
        });
        for _ in 0..3 {
            r.step(Input::default());
        }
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
        r.step(Input::default());
        assert!(r.wave_a.cue().is_some() && r.weapon_pair_pending().is_some());
        assert_eq!(r.weapon_pair_receipt(), None);
        r.hurt();
        assert_eq!(r.hp, HP);
        assert!(r.wave_a.cue().is_none());
        r.step(Input {
            melee_toggle: true,
            ..Input::default()
        });
        r.step(Input {
            weapon_shift: 1,
            ..Input::default()
        });
        r.step(Input {
            ax: 1,
            fire: true,
            ..Input::default()
        });
        for _ in 0..8 {
            r.step(Input::default());
        }
        let once = r.weapon_pair_receipt().unwrap();
        assert_eq!(once.proc.effect, Effect::Stagger { ticks: 10 });
        for _ in 0..30 {
            r.step(Input {
                ax: 1,
                fire: true,
                ..Input::default()
            });
        }
        assert_eq!(r.weapon_pair_receipt(), Some(once));
        assert!(r.wave_a.cue().is_none());
    }
}
