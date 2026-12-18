// SPDX-License-Identifier: GPL-3.0-only
//! Deterministic two-weapon synergies. The arena owns hit validation, entity IDs,
//! and applying effects. This module never creates a hit or changes a weapon.

pub type Tick = u64;
pub type Target = u64;

/// A unique pair/encounter revision supplied by the caller. Delayed hits from a
/// previous equip state or room must retain the revision stamped at launch.
pub type Revision = u64;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WeaponClass {
    Melee,
    Ranged,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Verb {
    Mark,
    Volley,
    Parry,
    Push,
    Tempo,
    Link,
    Contact,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Verbs(u8);

impl Verbs {
    pub const EMPTY: Self = Self(0);
    pub const fn one(verb: Verb) -> Self {
        Self(1 << verb as u8)
    }
    pub const fn with(self, verb: Verb) -> Self {
        Self(self.0 | Self::one(verb).0)
    }
    pub const fn contains(self, verb: Verb) -> bool {
        self.0 & Self::one(verb).0 != 0
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WeaponTraits {
    pub class: WeaponClass,
    pub verbs: Verbs,
}
impl WeaponTraits {
    pub const fn new(class: WeaponClass, verbs: Verbs) -> Self {
        Self { class, verbs }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Role {
    Lead,
    Partner,
}
impl Role {
    const fn index(self) -> usize {
        match self {
            Self::Lead => 0,
            Self::Partner => 1,
        }
    }
    const fn opposite(self) -> Self {
        match self {
            Self::Lead => Self::Partner,
            Self::Partner => Self::Lead,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EventKind {
    /// Confirmed clean parry, not a held block or a button press.
    Parried,
    /// The player actually applied a mark to this target.
    MarkApplied,
    /// First real target hit by a volley; not every pellet.
    VolleyHit,
    /// The player displaced this target.
    Pushed,
    /// One normal hit was confirmed by either weapon.
    Hit,
    /// One normal hit was confirmed as part of a tempo or link skill; this is
    /// the alternate opener identity, not a second copy of the same base hit.
    TempoHit,
    LinkHit,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Origin {
    Weapon,
    /// Broadcasts derived from Proc (or any other passive proc) never arm or
    /// finish another pair effect. Emit these if the arena needs telemetry only.
    Proc,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CombatEvent {
    pub tick: Tick,
    /// Arena-local strictly increasing ID, one per actual accepted outcome
    /// (not per listener or FX). Can reset only when the revision increases.
    pub sequence: u64,
    pub revision: Revision,
    pub role: Role,
    pub kind: EventKind,
    pub target: Option<Target>,
    pub origin: Origin,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Effect {
    /// Apply a short interruption to the one confirmed target, never a boss stun
    /// that bypasses existing arena resistance.
    Stagger { ticks: u8 },
    /// One extra short range trace, no crit/proc chaining, same confirmed target.
    Echo { damage: u8 },
    /// One impulse that does not count as a weapon displacement event.
    Repulse { strength: u8 },
    /// Add a single capped damage increment to the confirmed hit, not a bullet.
    Cut { bonus: u8 },
    /// A short, nonstacking defensive stance for two distinct close impacts.
    Brace { ticks: u8 },
    /// Refund a little stamina after colliding in two distinct weapon modes.
    Recharge { amount: u8 },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FollowTarget {
    /// A confirmed hit on any target; used only after a defensive opener.
    Any,
    /// The follow-up must really land on the same surviving target.
    Same,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rule {
    pub title: &'static str,
    pub reason: &'static str,
    pub opener: Verb,
    pub partner: Verb,
    pub trigger: EventKind,
    pub target: FollowTarget,
    pub effect: Effect,
    pub window_ticks: u8,
    pub cooldown_ticks: u8,
}

const RIPOSTE: Rule = Rule {
    title: "Рипост вдвоём",
    reason: "Парирование открывает окно: удар второго клинка кратко сбивает противника.",
    opener: Verb::Parry,
    partner: Verb::Tempo,
    trigger: EventKind::Parried,
    target: FollowTarget::Any,
    effect: Effect::Stagger { ticks: 12 },
    window_ticks: 42,
    cooldown_ticks: 90,
};
const GRAPPLE: Rule = Rule {
    title: "Крюк и клин",
    reason: "Толчок готовит цель: сцепляющий клинок отбрасывает её ещё раз.",
    opener: Verb::Push,
    partner: Verb::Link,
    trigger: EventKind::Pushed,
    target: FollowTarget::Same,
    effect: Effect::Repulse { strength: 8 },
    window_ticks: 32,
    cooldown_ticks: 84,
};
const CROSSFIRE: Rule = Rule {
    title: "Перекрёстный след",
    reason: "Одно попадание градом пуль готовит цель: попадание второго оружия даёт слабое эхо.",
    opener: Verb::Volley,
    partner: Verb::Mark,
    trigger: EventKind::VolleyHit,
    target: FollowTarget::Same,
    effect: Effect::Echo { damage: 2 },
    window_ticks: 36,
    cooldown_ticks: 94,
};
const PINPOINT: Rule = Rule {
    title: "Нити трассировки",
    reason: "Метка первого оружия усиливает одно попадание сцепляющего выстрела по той же цели.",
    opener: Verb::Mark,
    partner: Verb::Link,
    trigger: EventKind::MarkApplied,
    target: FollowTarget::Same,
    effect: Effect::Cut { bonus: 2 },
    window_ticks: 44,
    cooldown_ticks: 88,
};
const RETURN_FIRE: Rule = Rule {
    title: "Ответная очередь",
    reason: "После парирования попадание оружия с градом пуль кратко сбивает противника.",
    opener: Verb::Parry,
    partner: Verb::Volley,
    trigger: EventKind::Parried,
    target: FollowTarget::Any,
    effect: Effect::Stagger { ticks: 10 },
    window_ticks: 40,
    cooldown_ticks: 90,
};
const DRIVE_ROUND: Rule = Rule {
    title: "Разгонная стяжка",
    reason: "Толкни врага и попади по нему сцепляющим выстрелом для дополнительного импульса.",
    opener: Verb::Push,
    partner: Verb::Link,
    trigger: EventKind::Pushed,
    target: FollowTarget::Same,
    effect: Effect::Repulse { strength: 7 },
    window_ticks: 34,
    cooldown_ticks: 86,
};
const RUNE_EDGE: Rule = Rule {
    title: "Рунный надрез",
    reason: "Отметь врага выстрелом: удар темпового клинка по нему добавит один надрез.",
    opener: Verb::Mark,
    partner: Verb::Tempo,
    trigger: EventKind::MarkApplied,
    target: FollowTarget::Same,
    effect: Effect::Cut { bonus: 3 },
    window_ticks: 43,
    cooldown_ticks: 90,
};
const DRUM_EDGE: Rule = Rule {
    title: "Барабанный шов",
    reason: "Одно попадание градом пуль готовит той же цели слабый дополнительный след сцепляющего клинка.",
    opener: Verb::Volley,
    partner: Verb::Link,
    trigger: EventKind::VolleyHit,
    target: FollowTarget::Same,
    effect: Effect::Echo { damage: 2 },
    window_ticks: 35,
    cooldown_ticks: 92,
};

/// First matching entry wins, independent of runtime input order. These are
/// class contracts, not individual weapon recipes.
pub const fn candidates(opener: WeaponClass, follow: WeaponClass) -> &'static [Rule] {
    use WeaponClass::*;
    match (opener, follow) {
        (Melee, Melee) => &[RIPOSTE, GRAPPLE],
        (Ranged, Ranged) => &[CROSSFIRE, PINPOINT],
        (Melee, Ranged) => &[RETURN_FIRE, DRIVE_ROUND],
        (Ranged, Melee) => &[RUNE_EDGE, DRUM_EDGE],
    }
}

/// A guarded, weaker route for otherwise disconnected equipment. The player
/// must reach the same live target with both actual weapons, not two projectiles
/// from the same volley. Specialized rules remain first.
fn basic_relay(from: WeaponClass, to: WeaponClass) -> Rule {
    let (title, reason, effect, window_ticks, cooldown_ticks) = match (from, to) {
        (WeaponClass::Melee, WeaponClass::Melee) => (
            "Смена хватки",
            "Два разных ближних удара по цели дают короткую защиту.",
            Effect::Brace { ticks: 10 },
            56,
            120,
        ),
        (WeaponClass::Ranged, WeaponClass::Ranged) => (
            "Реле залпа",
            "Попади по цели из двух разных стволов: одно слабое эхо.",
            Effect::Echo { damage: 1 },
            44,
            112,
        ),
        (WeaponClass::Melee, WeaponClass::Ranged) => (
            "Сбитый ритм",
            "За ударом вблизи следует выстрел по той же цели; стража не сбивает.",
            Effect::Stagger { ticks: 8 },
            48,
            112,
        ),
        (WeaponClass::Ranged, WeaponClass::Melee) => (
            "Второе дыхание",
            "После выстрела ударь ту же цель вблизи, чтобы вернуть силы.",
            Effect::Recharge { amount: 10 },
            53,
            118,
        ),
    };
    Rule {
        title,
        reason,
        opener: Verb::Contact,
        partner: Verb::Contact,
        trigger: EventKind::Hit,
        target: FollowTarget::Same,
        effect,
        window_ticks,
        cooldown_ticks,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Requirement {
    pub rule: Rule,
    pub missing_opener: bool,
    pub missing_partner: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PairPlan {
    traits: [WeaponTraits; 2],
    relay: bool,
    mark_ready: [bool; 2],
}
impl PairPlan {
    pub const fn new(lead: WeaponTraits, partner: WeaponTraits) -> Self {
        Self {
            traits: [lead, partner],
            relay: false,
            mark_ready: [true; 2],
        }
    }

    /// New game's ordinary hit relay is opt-in. The legacy specialized
    /// model remains a small, pure tool and preserves its original semantics.
    pub const fn with_universal_relay(mut self, mark_ready: [bool; 2]) -> Self {
        self.relay = true;
        self.mark_ready = mark_ready;
        self
    }

    /// Both directions are independently previewable. When no rule fits, the
    /// requirements explain precisely which of the two equipped traits is missing.
    pub fn requirements(self, opener: Role) -> impl Iterator<Item = Requirement> {
        let a = self.traits[opener.index()];
        let b = self.traits[opener.opposite().index()];
        let mark_ready = self.mark_ready[opener.index()];
        let extra = self.relay.then(|| Requirement {
            rule: basic_relay(a.class, b.class),
            missing_opener: false,
            missing_partner: false,
        });
        candidates(a.class, b.class)
            .iter()
            .copied()
            .map(move |rule| Requirement {
                rule,
                missing_opener: !a.verbs.contains(rule.opener)
                    || rule.trigger == EventKind::MarkApplied && !mark_ready,
                missing_partner: !b.verbs.contains(rule.partner),
            })
            .chain(extra)
    }

    pub fn ready(self, opener: Role) -> Option<Rule> {
        self.requirements(opener)
            .find(|r| !r.missing_opener && !r.missing_partner)
            .map(|r| r.rule)
    }
}

/// One consumable request, never a new combat event. Keep the target and timing
/// when translating it to arena effects so the preview remains accurate.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Proc {
    pub opener: Role,
    pub follow: Role,
    pub target: Target,
    pub effect: Effect,
    pub title: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Opportunity {
    opener: Role,
    rule: Rule,
    armed: Tick,
    expires: Tick,
    target: Option<Target>,
}

#[derive(Clone, Debug)]
pub struct State {
    plan: PairPlan,
    revision: Revision,
    opportunity: Option<Opportunity>,
    next_ready: Tick,
    last_tick: Tick,
    last_event: Option<u64>,
}
impl State {
    pub const fn new(plan: PairPlan, revision: Revision) -> Self {
        Self {
            plan,
            revision,
            opportunity: None,
            next_ready: 0,
            last_tick: 0,
            last_event: None,
        }
    }

    /// Swapping weapons drops the pending trigger, but never refreshes cooldown.
    /// old delayed projectiles are filtered by revision even if their roles match.
    pub fn reconfigure(&mut self, plan: PairPlan, revision: Revision) -> bool {
        if revision <= self.revision {
            return false;
        }
        self.plan = plan;
        self.revision = revision;
        self.opportunity = None;
        self.last_event = None;
        true
    }

    pub fn tick(&mut self, now: Tick) {
        if now < self.last_tick {
            return;
        }
        self.last_tick = now;
        if self.opportunity.is_some_and(|ready| now > ready.expires) {
            self.opportunity = None;
        }
    }

    pub fn opener_rule(&self, role: Role) -> Option<Rule> {
        self.plan.ready(role)
    }

    pub fn cooldown_remaining(&self) -> Tick {
        self.next_ready.saturating_sub(self.last_tick)
    }

    pub fn waiting(&self) -> Option<(Role, Rule, Option<Target>, Tick)> {
        self.opportunity.map(|o| {
            (
                o.opener,
                o.rule,
                o.target,
                o.expires.saturating_sub(self.last_tick),
            )
        })
    }

    pub fn observe(&mut self, event: CombatEvent) -> Option<Proc> {
        self.observe_if_applied(event, |_| true)
    }

    /// Commit the cooldown only after the consumer actually applies the effect.
    /// Rejected effects preserve the original window, but the weapon event ID
    /// is still spent; a duplicate callback cannot reattempt it.
    pub fn observe_if_applied(
        &mut self,
        event: CombatEvent,
        apply: impl FnOnce(Proc) -> bool,
    ) -> Option<Proc> {
        if event.origin != Origin::Weapon
            || event.revision != self.revision
            || event.tick < self.last_tick
            || self.last_event.is_some_and(|old| old >= event.sequence)
        {
            return None;
        }
        self.last_event = Some(event.sequence);
        self.tick(event.tick);
        if self.last_tick < self.next_ready {
            return None;
        }
        if let Some(open) = self.opportunity {
            let connects = matches!(
                event.kind,
                EventKind::Hit | EventKind::TempoHit | EventKind::LinkHit
            );
            if event.role == open.opener.opposite()
                && connects
                && event.tick > open.armed
                && (open.rule.target == FollowTarget::Any || event.target == open.target)
                && let Some(target) = event.target
            {
                let proc = Proc {
                    opener: open.opener,
                    follow: event.role,
                    target,
                    effect: open.rule.effect,
                    title: open.rule.title,
                };
                if !apply(proc) {
                    return None;
                }
                self.opportunity = None;
                self.next_ready = event
                    .tick
                    .saturating_add(Tick::from(open.rule.cooldown_ticks));
                return Some(proc);
            }
            // Neither hand can keep an existing window alive by repeating its opener.
            return None;
        }
        let rule = self.plan.ready(event.role)?;
        let opens = event.kind == rule.trigger
            || rule.opener == Verb::Contact
                && matches!(
                    event.kind,
                    EventKind::TempoHit
                        | EventKind::LinkHit
                        | EventKind::Pushed
                        | EventKind::MarkApplied
                        | EventKind::VolleyHit
                );
        if opens && (rule.target == FollowTarget::Any || event.target.is_some()) {
            self.opportunity = Some(Opportunity {
                opener: event.role,
                rule,
                armed: event.tick,
                expires: event.tick.saturating_add(Tick::from(rule.window_ticks)),
                target: event.target,
            });
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{EventKind::*, Origin::*, Role::*, Verb::*, WeaponClass::*, *};

    const ROOM: Revision = 6;
    const TARGET: Target = 255; // arena identity, not a position
    fn weapon(class: WeaponClass, verb: Verb) -> WeaponTraits {
        WeaponTraits::new(class, Verbs::one(verb))
    }
    fn event(
        tick: Tick,
        seq: u64,
        role: Role,
        kind: EventKind,
        target: Option<Target>,
    ) -> CombatEvent {
        CombatEvent {
            tick,
            sequence: seq,
            revision: ROOM,
            role,
            kind,
            target,
            origin: Weapon,
        }
    }
    fn open_and_finish(
        a: WeaponTraits,
        b: WeaponTraits,
        opener: Role,
        opening: EventKind,
        output: Effect,
    ) {
        let plan = PairPlan::new(a, b);
        let rule = plan.ready(opener).expect("fixture fits one rule");
        assert!(!rule.title.is_empty() && !rule.reason.is_empty());
        assert_eq!(rule.effect, output);
        let mut state = State::new(plan, ROOM);
        let opened = if rule.target == FollowTarget::Same {
            Some(TARGET)
        } else {
            None
        };
        assert_eq!(state.observe(event(10, 1, opener, opening, opened)), None);
        assert_eq!(state.waiting().unwrap().0, opener);
        let result = state
            .observe(event(12, 2, opener.opposite(), Hit, Some(TARGET)))
            .unwrap();
        assert_eq!(
            (result.effect, result.target, result.opener, result.follow),
            (output, TARGET, opener, opener.opposite())
        );
        assert_eq!(state.waiting(), None);
        assert_eq!(state.cooldown_remaining(), Tick::from(rule.cooldown_ticks));
    }

    #[test]
    fn two_melee_make_a_riposte_or_a_shove() {
        open_and_finish(
            weapon(Melee, Parry),
            weapon(Melee, Tempo),
            Lead,
            Parried,
            Effect::Stagger { ticks: 12 },
        );
        open_and_finish(
            weapon(Melee, Link),
            weapon(Melee, Push),
            Partner,
            Pushed,
            Effect::Repulse { strength: 8 },
        );
    }

    #[test]
    fn two_ranged_focus_the_same_target() {
        open_and_finish(
            weapon(Ranged, Volley),
            weapon(Ranged, Mark),
            Lead,
            VolleyHit,
            Effect::Echo { damage: 2 },
        );
        open_and_finish(
            weapon(Ranged, Link),
            weapon(Ranged, Mark),
            Partner,
            MarkApplied,
            Effect::Cut { bonus: 2 },
        );
    }

    #[test]
    fn cross_pair_works_in_both_gameplay_directions() {
        open_and_finish(
            weapon(Melee, Parry),
            weapon(Ranged, Volley),
            Lead,
            Parried,
            Effect::Stagger { ticks: 10 },
        );
        open_and_finish(
            weapon(Melee, Tempo),
            weapon(Ranged, Mark),
            Partner,
            MarkApplied,
            Effect::Cut { bonus: 3 },
        );
        open_and_finish(
            weapon(Melee, Push),
            weapon(Ranged, Link),
            Lead,
            Pushed,
            Effect::Repulse { strength: 7 },
        );
        open_and_finish(
            weapon(Melee, Link),
            weapon(Ranged, Volley),
            Partner,
            VolleyHit,
            Effect::Echo { damage: 2 },
        );
    }

    #[test]
    fn same_target_required_and_nothing_rearms_or_triggers_twice_in_a_tick() {
        let plan = PairPlan::new(weapon(Ranged, Mark), weapon(Melee, Tempo));
        let mut s = State::new(plan, ROOM);
        assert!(s.observe(event(8, 1, Lead, MarkApplied, None)).is_none());
        assert!(s.waiting().is_none());
        assert!(
            s.observe(event(10, 2, Lead, MarkApplied, Some(TARGET)))
                .is_none()
        );
        for (tick, seq, role, target) in [
            (10, 3, Partner, TARGET),
            (11, 4, Lead, TARGET),
            (12, 5, Partner, 999),
        ] {
            assert!(
                s.observe(event(tick, seq, role, Hit, Some(target)))
                    .is_none()
            );
        }
        let mut synthetic = event(15, 6, Partner, Hit, Some(TARGET));
        synthetic.origin = Proc;
        assert!(s.observe(synthetic).is_none());
        assert_eq!(s.waiting().unwrap().3, 41); // synthetic event does not advance the clock
        let real = event(16, 7, Partner, Hit, Some(TARGET));
        assert!(s.observe(real).is_some());
        assert!(s.observe(real).is_none());
        assert!(
            s.observe(event(17, 8, Lead, MarkApplied, Some(TARGET)))
                .is_none()
        );
        assert!(s.waiting().is_none());
        s.tick(106);
        assert_eq!(s.cooldown_remaining(), 0);
        assert!(
            s.observe(event(106, 9, Lead, MarkApplied, Some(TARGET)))
                .is_none()
        );
        assert!(s.waiting().is_some());
    }

    #[test]
    fn repeat_openers_do_not_extend_windows_and_old_hits_cannot_revive_them() {
        let plan = PairPlan::new(weapon(Ranged, Mark), weapon(Melee, Tempo));
        let mut s = State::new(plan, ROOM);
        s.observe(event(5, 1, Lead, MarkApplied, Some(TARGET)));
        s.observe(event(47, 2, Lead, MarkApplied, Some(TARGET)));
        assert_eq!(s.waiting().unwrap().3, 1);
        s.tick(49);
        assert_eq!(s.waiting(), None);
        assert!(
            s.observe(event(48, 3, Partner, Hit, Some(TARGET)))
                .is_none()
        );
        assert!(
            s.observe(event(50, 4, Partner, Hit, Some(TARGET)))
                .is_none()
        );
    }

    #[test]
    fn pair_revision_invalidates_stale_hits_but_cannot_refresh_cooldown() {
        let plan = PairPlan::new(weapon(Melee, Parry), weapon(Ranged, Volley));
        let mut s = State::new(plan, ROOM);
        s.observe(event(10, 1, Lead, Parried, None));
        assert!(s.reconfigure(plan, ROOM + 1));
        assert_eq!(s.waiting(), None);
        assert!(!s.reconfigure(plan, ROOM));
        assert!(
            s.observe(event(11, 2, Partner, Hit, Some(TARGET)))
                .is_none()
        );
        let on_current = |tick, seq, hand, kind, target| CombatEvent {
            revision: ROOM + 1,
            ..event(tick, seq, hand, kind, target)
        };
        s.observe(on_current(12, 1, Lead, Parried, None));
        assert!(
            s.observe(on_current(13, 2, Partner, Hit, Some(TARGET)))
                .is_some()
        );
        assert!(s.reconfigure(plan, ROOM + 2));
        assert_eq!(s.cooldown_remaining(), 90);
    }

    #[test]
    fn unmatched_pair_explains_missing_traits_and_priority_is_fixed() {
        let missing = PairPlan::new(weapon(Melee, Parry), weapon(Ranged, Mark));
        assert_eq!(missing.ready(Lead), None);
        let best = missing.requirements(Lead).next().unwrap();
        assert_eq!(
            (best.missing_opener, best.missing_partner, best.rule.partner),
            (false, true, Volley)
        );

        let multiple = PairPlan::new(
            WeaponTraits::new(Melee, Verbs::one(Push).with(Parry)),
            WeaponTraits::new(Ranged, Verbs::one(Link).with(Volley)),
        );
        assert_eq!(multiple.ready(Lead), Some(RETURN_FIRE));
    }
}

#[cfg(test)]
mod applied_tests {
    use super::*;

    #[test]
    fn rejected_application_preserves_window_without_replaying_the_same_event() {
        let plan = PairPlan::new(
            WeaponTraits::new(WeaponClass::Melee, Verbs::one(Verb::Parry)),
            WeaponTraits::new(WeaponClass::Ranged, Verbs::one(Verb::Volley)),
        );
        let mut s = State::new(plan, 1);
        let start = CombatEvent {
            tick: 3,
            sequence: 1,
            revision: 1,
            role: Role::Lead,
            kind: EventKind::Parried,
            target: None,
            origin: Origin::Weapon,
        };
        assert!(s.observe(start).is_none());
        let hit = CombatEvent {
            tick: 5,
            sequence: 2,
            role: Role::Partner,
            kind: EventKind::Hit,
            target: Some(0),
            ..start
        };
        assert!(s.observe_if_applied(hit, |_| false).is_none());
        assert_eq!(s.cooldown_remaining(), 0);
        assert_eq!(s.waiting().unwrap().3, 38);
        assert!(
            s.observe_if_applied(hit, |_| panic!("duplicate event reapplied"))
                .is_none()
        );
        let other = CombatEvent {
            tick: 6,
            sequence: 3,
            target: Some(1),
            ..hit
        };
        assert_eq!(
            s.observe_if_applied(other, |p| p.target == 1)
                .unwrap()
                .target,
            1
        );
        assert!(s.waiting().is_none());
    }
}
