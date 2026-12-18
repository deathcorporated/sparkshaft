// SPDX-License-Identifier: GPL-3.0-only
//! Run-local grimoire effects. Catalog spells compose two independent
//! primitives; the original Five Seals remain only for the legacy harness.
use super::*;
use crate::magic_catalog::{Effect as Magic, spell};

#[derive(Clone, Copy, Default)]
struct Ailment {
    burn: u16,
    next_burn: u16,
    chill: u16,
    frozen: u16,
    exposed: u16,
}

pub(super) struct ActiveMagic {
    ailments: [Ailment; 64],
    pub(super) haste: u16,
    pub(super) frenzy: u16,
    pub(super) long_dash: u16,
    pub(super) ward: u16,
}
impl Default for ActiveMagic {
    fn default() -> Self {
        Self {
            ailments: [Ailment::default(); 64],
            haste: 0,
            frenzy: 0,
            long_dash: 0,
            ward: 0,
        }
    }
}
impl ActiveMagic {
    pub(super) fn enemy_waits(&self, n: usize, tick: u32) -> bool {
        self.ailments.get(n).is_some_and(|a| {
            a.frozen != 0 || (a.chill != 0 && (tick.wrapping_add(n as u32)) % 2 == 0)
        })
    }
    pub(super) fn frozen_for_tool(&self, n: usize) -> bool {
        self.ailments.get(n).is_some_and(|a| a.frozen > 0)
    }
    pub(super) fn shatter_frost(&mut self, n: usize, chill_normal_foe: bool) {
        if let Some(a) = self.ailments.get_mut(n) {
            a.frozen = 0;
            if chill_normal_foe {
                a.chill = a.chill.max(15);
            }
        }
    }
    pub(super) fn can_relay_ember(&self, source: usize, target: usize) -> bool {
        source != target
            && matches!((self.ailments.get(source),self.ailments.get(target)),(Some(a),Some(b)) if a.burn>0 && b.burn==0)
    }
    pub(super) fn relay_ember(&mut self, source: usize, target: usize) {
        if !self.can_relay_ember(source, target) {
            return;
        }
        let duration = std::mem::take(&mut self.ailments[source].burn);
        let next = std::mem::take(&mut self.ailments[source].next_burn);
        self.ailments[target].burn = duration;
        self.ailments[target].next_burn = next;
    }
    pub(super) fn conduit_cold(&self, n:usize) -> u16 {
        self.ailments.get(n).map_or(0, |a| a.chill.max(a.frozen))
    }
    pub(super) fn aux_chill(&mut self,n:usize,ticks:u16) {
        if let Some(a)=self.ailments.get_mut(n) {a.chill=a.chill.max(ticks);}
    }
    pub(super) fn aux_close_exposure(&mut self,n:usize) {
        if let Some(a)=self.ailments.get_mut(n) {a.exposed=0;}
    }
    pub(super) fn reserve_coal(&mut self, n: usize) -> Option<u16> {
        let a = self.ailments.get_mut(n)?;
        if a.burn < 9 {
            return None;
        }
        a.next_burn = 0;
        Some(std::mem::take(&mut a.burn))
    }
    pub(super) fn reapply_coal(&mut self, n: usize, ticks: u16, kind: u8) {
        if let Some(a) = self.ailments.get_mut(n).filter(|a| ticks > a.burn) {
            if a.burn == 0 {
                a.next_burn = burn_interval(kind);
            }
            a.burn = ticks;
        }
    }
    pub(super) fn reserve_ice(&mut self, n: usize) -> Option<u16> {
        let ailment = self.ailments.get_mut(n)?;
        (ailment.frozen >= 8).then(|| std::mem::take(&mut ailment.frozen))
    }
    pub(super) fn exposed(&self, n: usize) -> bool {
        self.ailments.get(n).is_some_and(|a| a.exposed > 0)
    }
}
impl Run {
    /// Snapshot five selections from the account-validated spellbook.
    /// No slot requires a particular school; duplicate IDs cannot bypass cooldown.
    pub fn set_spellbook(&mut self, mut slots: [Option<u16>; 5]) {
        for slot in 0..slots.len() {
            if slots[slot]
                .is_some_and(|id| spell(id).is_none() || slots[..slot].contains(&Some(id)))
            {
                slots[slot] = None;
            }
        }
        let previous = self.spellbook;
        self.spellbook = Some(slots);
        self.spells_unlocked = 0;
        for (i, id) in slots.into_iter().enumerate() {
            if id.is_some() {
                self.spells_unlocked |= 1 << i;
            }
            if previous.and_then(|p| p[i]) != id {
                self.spell_cooldown[i] = 0;
            }
        }
        self.last_spell_reward = None;
    }

    pub fn spell_cost(&self, slot: usize) -> Option<f32> {
        match self.spellbook {
            Some(book) => {
                Some(self.discount_spell(spell(book.get(slot).copied().flatten()?)?.cost))
            }
            None => SPELL_COST
                .get(slot)
                .copied()
                .filter(|_| self.spells_unlocked & (1 << slot) != 0),
        }
    }

    pub fn spell_max_cooldown(&self, slot: usize) -> Option<u16> {
        match self.spellbook {
            Some(book) => {
                Some(self.discount_cooldown(spell(book.get(slot).copied().flatten()?)?.cooldown))
            }
            None => SPELL_COOLDOWNS
                .get(slot)
                .copied()
                .filter(|_| self.spells_unlocked & (1 << slot) != 0),
        }
    }

    fn discount_spell(&self, cost: f32) -> f32 {
        if self.magic_mastery >= 1 {
            cost * 0.92
        } else {
            cost
        }
    }
    fn discount_cooldown(&self, cd: u16) -> u16 {
        if self.magic_mastery >= 3 {
            (u32::from(cd) * 88).div_ceil(100) as u16
        } else {
            cd
        }
    }

    pub(super) fn book_cast(&mut self, slot: usize, s: Stats) {
        let Some(id) = self.spellbook.and_then(|b| b.get(slot).copied().flatten()) else {
            return;
        };
        let Some(spec) = spell(id) else {
            return;
        };
        let cost = self.discount_spell(spec.cost);
        if self.spell_cooldown[slot] > 0 || self.stamina < cost {
            return;
        }
        let reach = self.spell_assist_reach(slot);
        let o = (self.px, self.py);
        let lock = self
            .aim_target
            .filter(|&n| reach > 0. && self.assist_distance(n, reach).is_some())
            .map(|n| (self.enemies[n].x, self.enemies[n].y));
        let gun_aim = self.aim;
        self.aim = lock.map_or(self.aim_manual, |(x, y)| unit(x - o.0, y - o.1));
        self.stamina -= cost;
        self.stamina_delay = self.stamina_delay.max(38);
        self.spell_cooldown[slot] = self.discount_cooldown(spec.cooldown);
        let radius = spec.radius * if self.magic_mastery >= 2 { 1.15 } else { 1. };
        let power = f32::from(spec.potency);
        let target = self.magic_focus(radius, lock);
        let seal = self.workshop_j_spell([spec.primary, spec.secondary]);
        let mut reacted = false;
        for fx in [spec.primary, spec.secondary] {
            let aimed = self.aim;
            if fx == Magic::Blink {
                self.aim = self.aim_manual;
            }
            let at = (self.px, self.py);
            let focus = if super::masterwork_j::targeted(fx) {
                seal.unwrap_or(target)
            } else {
                target
            };
            let hp_before = self.hp;
            let drain = if !reacted && fx == Magic::Drain
                && self.shots.iter().any(|p| !p.hostile && p.motion == Motion::ConNextDrain && p.age > 2)
            {
                self.next_drain_before(focus, radius)
            } else { Vec::new() };
            self.magic_effect(fx, at, focus, radius, power, s);
            if !reacted {
                reacted = self.conduit_paid(fx, if fx == Magic::Frenzy { at } else { focus }, radius)
                    || self.next_conduit_paid(fx, at, focus, radius, hp_before, &drain);
            }
            self.aim = aimed;
        }
        self.aim = gun_aim;
    }

    fn magic_focus(&self, r: f32, lock: Option<(f32, f32)>) -> (f32, f32) {
        let (x, y) = (self.px, self.py);
        let mut target = (x, y);
        // Keep a placed effect on this side of a wall, not in it. Aimed
        // range is distinct from the area radius and capped at a room's scale.
        let limit = lock.map_or(f32::INFINITY, |(tx, ty)| (tx - x).hypot(ty - y));
        for n in 1..=12 {
            let d = (n as f32 * (r * 0.095).clamp(2.5, 6.0)).min(limit);
            let xy = (x + self.aim.0 * d, y + self.aim.1 * d);
            if blocked(&self.layout.cover, xy.0, xy.1, 2.)
                || !line_clear(&self.layout.cover, target, xy)
            {
                break;
            }
            target = xy;
            if d == limit {
                break;
            }
        }
        target
    }

    fn magic_targets(&self, o: (f32, f32), r: f32) -> Vec<usize> {
        self.enemies
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                e.hp > 0
                    && dist2(e.x - o.0, e.y - o.1) < r * r
                    && line_clear(&self.layout.cover, o, (e.x, e.y))
            })
            .map(|(i, _)| i)
            .collect()
    }

    fn magic_effect(
        &mut self,
        f: Magic,
        o: (f32, f32),
        t: (f32, f32),
        radius: f32,
        power: f32,
        s: Stats,
    ) {
        let r = radius.clamp(16., 105.);
        let p = power.clamp(1., 16.);
        let ticks = (28. + p * 10.).round() as u16;
        let hurt = (1. + p / 5.).floor() as i16;
        match f {
            Magic::None => {}
            Magic::Burst => {
                for n in self.magic_targets(t, r) {
                    let e = &self.enemies[n];
                    let core = !guardian(e.kind) && dist2(e.x - t.0, e.y - t.1) < (r * 0.5).powi(2);
                    self.damage(n, hurt + 1 + i16::from(core));
                }
                self.effect(t.0, t.1, r, 20, 4);
            }
            Magic::Burn | Magic::Chill | Magic::Freeze | Magic::Mark => {
                let targets = self.magic_targets(t, r);
                for n in targets {
                    if n >= self.magic.ailments.len() {
                        continue;
                    }
                    let e = &mut self.enemies[n];
                    let a = &mut self.magic.ailments[n];
                    match f {
                        Magic::Burn => {
                            if a.burn == 0 {
                                a.next_burn = burn_interval(e.kind);
                            }
                            a.burn = a.burn.max(ticks + 32);
                        }
                        Magic::Chill => a.chill = a.chill.max(ticks + 15),
                        Magic::Freeze => {
                            let time = if guardian(e.kind) {
                                (p + 3.) as u16
                            } else {
                                (7. + p * 2.7).max(20.) as u16
                            };
                            a.frozen = a.frozen.max(time);
                        }
                        Magic::Mark => {
                            e.marked = e.marked.max(ticks + 55);
                            a.exposed = a.exposed.max(ticks + 30);
                        }
                        _ => {}
                    }
                    if f == Magic::Burn {
                        self.damage(n, hurt);
                    }
                }
                self.effect(
                    t.0,
                    t.1,
                    r,
                    21,
                    match f {
                        Magic::Burn => 4,
                        Magic::Mark => 2,
                        _ => 0,
                    },
                );
            }
            Magic::Drain => {
                let targets = self.magic_targets(t, r);
                let mut hit = 0;
                for n in targets {
                    let before = self.enemies[n].hp;
                    self.damage(n, hurt);
                    if self.enemies[n].hp < before {
                        hit += 1;
                    }
                }
                if hit > 0 {
                    self.hp = self
                        .hp
                        .saturating_add(if p >= 9. && hit >= 2 { 2 } else { 1 })
                        .min(self.max_hp());
                }
                self.effect(t.0, t.1, r, 19, 2);
            }
            Magic::Ward => {
                self.magic.ward = self.magic.ward.max(ticks);
                self.effect(o.0, o.1, 18., 22, 5);
            }
            Magic::Push | Magic::Pull => {
                let center = if f == Magic::Pull { t } else { o };
                for n in self.magic_targets(center, r) {
                    let e = &mut self.enemies[n];
                    let mut d = unit(e.x - center.0, e.y - center.1);
                    if f == Magic::Pull {
                        d = (-d.0, -d.1);
                    }
                    let er = e.radius();
                    let steps = (3. + p).min(12.) as usize;
                    let force = if guardian(e.kind) { 0.72 } else { 2.35 };
                    for _ in 0..steps {
                        if f == Magic::Pull
                            && dist2(e.x - center.0, e.y - center.1) <= force * force
                        {
                            break;
                        }
                        move_body(
                            &self.layout.cover,
                            &mut e.x,
                            &mut e.y,
                            d.0 * force,
                            d.1 * force,
                            er,
                        );
                    }
                }
                self.effect(
                    center.0,
                    center.1,
                    r,
                    19,
                    if f == Magic::Pull { 7 } else { 1 },
                );
            }
            Magic::Blink => {
                let mut xy = o;
                let stride = (2.0 + p * 0.27).min(6.);
                for _ in 0..(r / stride).round() as usize {
                    let dest = (xy.0 + self.aim.0 * stride, xy.1 + self.aim.1 * stride);
                    if blocked(&self.layout.cover, dest.0, dest.1, PLAYER_R) {
                        break;
                    }
                    xy = dest;
                }
                self.px = xy.0;
                self.py = xy.1;
                self.invuln = self.invuln.max((8. + p) as u16);
                self.effect(o.0, o.1, 15., 23, 6);
                self.effect(xy.0, xy.1, 15., 23, 6);
            }
            Magic::Dash => {
                self.magic.long_dash = self.magic.long_dash.max(ticks + 65);
                self.stamina = self.stamina.max((30. + p * 2.).min(60.));
                self.effect(o.0, o.1, 16., 24, 3);
            }
            Magic::Echo => {
                let count = (2. + p / 2.).min(8.) as usize;
                for n in 0..count {
                    let angle = (n as f32 - (count as f32 - 1.) / 2.) * 0.20;
                    self.friendly(
                        o.0,
                        o.1,
                        rotate(self.aim, angle),
                        s,
                        true,
                        true,
                        self.weapon,
                    );
                }
                self.effect(o.0, o.1, 19., 23, 6);
            }
            Magic::Frenzy => {
                self.magic.frenzy = self.magic.frenzy.max(ticks + 25);
                self.shot_cd = self.shot_cd.min(4);
                self.effect(o.0, o.1, 17., 24, 4);
            }
            Magic::Reflect | Magic::Cleanse => {
                let mut incoming = Vec::new();
                let cap = (4. + p).clamp(4., 15.) as usize;
                self.shots.retain(|shot| {
                    let take = shot.hostile
                        && (f == Magic::Cleanse || incoming.len() < cap)
                        && dist2(shot.x - o.0, shot.y - o.1) < r * r
                        && line_clear(&self.layout.cover, o, (shot.x, shot.y));
                    if take && f == Magic::Reflect {
                        incoming.push((shot.x, shot.y, unit(-shot.vx, -shot.vy)));
                    }
                    !take
                });
                for (x, y, d) in incoming {
                    self.friendly(
                        x,
                        y,
                        if d == (0., 0.) { self.aim } else { d },
                        s,
                        true,
                        false,
                        self.weapon,
                    );
                }
                self.effect(o.0, o.1, r, 21, 5);
            }
            Magic::Mend => {
                self.hp = self
                    .hp
                    .saturating_add(if p >= 8. { 2 } else { 1 })
                    .min(self.max_hp());
                self.effect(o.0, o.1, 16., 23, 2);
            }
            Magic::Haste => {
                self.magic.haste = self.magic.haste.max(ticks + 35);
                self.effect(o.0, o.1, 18., 19, 3);
            }
        }
    }

    pub(super) fn advance_magic(&mut self) {
        self.magic.ward = self.magic.ward.saturating_sub(1);
        self.magic.frenzy = self.magic.frenzy.saturating_sub(1);
        self.magic.haste = self.magic.haste.saturating_sub(1);
        self.magic.long_dash = self.magic.long_dash.saturating_sub(1);
        for n in 0..self.enemies.len().min(self.magic.ailments.len()) {
            let a = &mut self.magic.ailments[n];
            a.burn = a.burn.saturating_sub(1);
            a.chill = a.chill.saturating_sub(1);
            if a.frozen == 1 && !guardian(self.enemies[n].kind) {
                a.chill = a.chill.max(15);
            }
            a.frozen = a.frozen.saturating_sub(1);
            a.exposed = a.exposed.saturating_sub(1);
            if a.burn > 0 {
                a.next_burn = a.next_burn.saturating_sub(1);
                if a.next_burn == 0 && self.enemies[n].hp > 0 {
                    let e = &self.enemies[n];
                    a.next_burn = burn_interval(e.kind);
                    self.effect(e.x, e.y, 8., 14, 4);
                    self.damage(n, 1);
                }
            }
        }
    }
}

fn burn_interval(kind: u8) -> u16 {
    if guardian(kind) { 24 } else { 18 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::magic_catalog::{SPELLS, SPELLS_PER_SCHOOL};

    fn ready() -> Run {
        let mut r = Run::new();
        r.enter(0, 0);
        r.layout.cover.clear();
        r.enemies.truncate(1);
        r.enemies[0].x = 192.;
        r.enemies[0].y = 149.;
        r.enemies[0].hp = 50;
        r.px = 192.;
        r.py = 190.;
        r.stamina_delay = 20;
        r
    }

    fn set(r: &mut Run, id: usize) -> usize {
        let slot = id % SPELLS_PER_SCHOOL % 5;
        let mut book = [None; 5];
        book[slot] = Some(id as u16);
        r.set_spellbook(book);
        slot
    }

    #[test]
    fn all_150_catalog_records_execute_through_run_input() {
        for (i, s) in SPELLS.iter().enumerate() {
            let mut r = ready();
            let slot = set(&mut r, i);
            r.step(Input {
                spell: Some(slot),
                ..Input::default()
            });
            assert_eq!(r.spell_cooldown[slot], s.cooldown, "{}", s.name);
            if s.primary != Magic::Dash && s.secondary != Magic::Dash {
                assert!((r.stamina - (100. - s.cost)).abs() < 0.01, "{}", s.name);
            }
            assert!(!r.effects.is_empty(), "{}", s.name);
            let remaining = r.stamina;
            r.step(Input {
                spell: Some(slot),
                ..Input::default()
            });
            assert_eq!(r.stamina, remaining);
        }
    }

    #[test]
    fn empty_wrong_and_failed_casts_never_use_legacy_and_gate_is_preserved() {
        let mut r = ready();
        r.set_spellbook([Some(30), Some(30), Some(65535), None, None]);
        assert_eq!(r.spellbook, Some([Some(30), None, None, None, None]));
        r.set_spellbook([None; 5]);
        r.spells_unlocked = 31; // stale v0.6 data cannot bypass grimoire locks
        r.step(Input {
            spell: Some(0),
            ..Input::default()
        });
        assert_eq!(r.stamina, 100.);
        assert_eq!(r.spell_cooldown, [0; 5]);
        r.spells_unlocked = 0;
        r.layout.boss = true;
        r.grant_spell();
        assert_eq!(r.spells_unlocked, 0);
        let mut trial = Run::from_trial(7).unwrap();
        trial.magic_mastery = 3;
        let slot = set(&mut trial, 0);
        trial.mode = Mode::Dead;
        trial.step(Input {
            confirm: true,
            ..Input::default()
        });
        assert_eq!(trial.magic_mastery, 3);
        assert_eq!(trial.spellbook, Some([Some(0), None, None, None, None]));
        let base = SPELLS[0];
        assert!((trial.spell_cost(slot).unwrap() - base.cost * 0.92).abs() < 0.001);
        assert_eq!(
            trial.spell_max_cooldown(slot),
            Some((u32::from(base.cooldown) * 88).div_ceil(100) as u16)
        );
        trial.stamina_delay = 50;
        trial.stamina = 0.;
        trial.step(Input {
            spell: Some(slot),
            ..Input::default()
        });
        assert_eq!(trial.spell_cooldown[slot], 0);
        assert_eq!(trial.stamina, 0.);
    }

    #[test]
    fn burst_rewards_centering_without_damaging_through_walls() {
        let mut run = ready();
        for x in [224., 158.] {
            run.enemies.push(Enemy {
                x,
                y: 149.,
                hp: 50,
                max_hp: 50,
                kind: 0,
                windup: 0,
                recovery: 0,
                attack_dir: (0., 0.),
                marked: 0,
                cooldown: 0,
                lunge: 0,
            });
        }
        run.layout.cover.push(Rect {
            x: 170,
            y: 132,
            w: 5,
            h: 35,
        });
        let center = (192., 149.);
        run.magic_effect(Magic::Burst, center, center, 42., 1., run.build.stats());
        assert_eq!(
            run.enemies.iter().map(|e| e.hp).collect::<Vec<_>>(),
            [47, 48, 50]
        );
    }

    #[test]
    fn burn_refresh_cannot_reset_periodic_damage() {
        let mut run = ready();
        let center = (192., 149.);
        let stats = run.build.stats();
        run.magic_effect(Magic::Burn, center, center, 24., 1., stats);
        assert_eq!(run.enemies[0].hp, 49);
        for _ in 0..10 {
            run.advance_magic();
        }
        run.magic_effect(Magic::Burn, center, center, 24., 1., stats);
        for _ in 0..7 {
            run.advance_magic();
        }
        assert_eq!(run.enemies[0].hp, 48);
        run.advance_magic();
        assert_eq!(run.enemies[0].hp, 47);
    }

    #[test]
    fn normal_freeze_leaves_chill_when_thawing() {
        let mut run = ready();
        let center = (192., 149.);
        run.magic_effect(Magic::Freeze, center, center, 24., 1., run.build.stats());
        assert_eq!(run.magic.ailments[0].frozen, 20);
        for _ in 0..20 {
            run.advance_magic();
        }
        assert_eq!(run.magic.ailments[0].frozen, 0);
        assert_eq!(run.magic.ailments[0].chill, 15);
    }

    #[test]
    fn multiplicative_school_primitives_act_on_different_systems() {
        let find = |e: Magic| {
            SPELLS
                .iter()
                .position(|s| s.primary == e && s.secondary == Magic::None)
                .or_else(|| SPELLS.iter().position(|s| s.primary == e))
                .expect("primitive represented")
        };
        let mut damage = ready();
        let slot = set(&mut damage, find(Magic::Burst));
        damage.step(Input {
            spell: Some(slot),
            ..Input::default()
        });
        assert!(damage.enemies[0].hp < 50);

        let mut burn = ready();
        let slot = set(&mut burn, find(Magic::Burn));
        burn.step(Input {
            spell: Some(slot),
            ..Input::default()
        });
        assert!(burn.magic.ailments[0].burn > 30);
        let after = burn.enemies[0].hp;
        for _ in 0..24 {
            burn.step(Input::default());
        }
        assert!(burn.enemies[0].hp < after);

        let mut frozen = ready();
        let slot = set(&mut frozen, find(Magic::Freeze));
        frozen.enemies[0].windup = 18;
        frozen.step(Input {
            spell: Some(slot),
            ..Input::default()
        });
        assert_eq!(frozen.enemies[0].windup, 18);
        assert!(frozen.magic.ailments[0].frozen > 0);

        let mut agile = ready();
        let slot = set(&mut agile, find(Magic::Blink));
        agile.step(Input {
            spell: Some(slot),
            ..Input::default()
        });
        assert!(agile.py < 172.);
        assert!(agile.invuln > 0);
    }
}
