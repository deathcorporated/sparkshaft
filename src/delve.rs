use crate::delve_forge::{FusedGun, Fusion, FusionError, Item};
// SPDX-License-Identifier: GPL-3.0-only
use crate::{
    delve_build::{Build, Stats},
    delve_layout::{Layout, ROOM_COUNT, Rect, room},
};

pub const HP: u8 = 6;
pub const WEAPON_NAMES: [&str; 3] = ["Импульс", "Веер", "Бур"];
pub const SPELL_NAMES: [&str; 5] = ["Отбой", "Маяк", "Призма", "Стяжка", "Перезапуск"];
pub const SPELL_COOLDOWNS: [u16; 5] = [165, 225, 270, 330, 420];
pub const SPELL_COST: [f32; 5] = [28., 23., 34., 40., 44.];
pub const SPELL_DESC: [&str; 5] = [
    "Волна стирает пули",
    "Метит и пробивает",
    "Шесть лучей с отскоком",
    "Стягивает и сбивает замах",
    "Лечит и замедляет пули",
];
pub const STAMINA: f32 = 100.0;
pub const TRANSIT: u16 = 30;
const X: (f32, f32) = (16., 368.);
const Y: (f32, f32) = (57., 203.);
const PLAYER_R: f32 = 6.;
const MAX_SHOTS: usize = 180;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Title,
    Fight,
    Reward,
    Fork,
    Transit,
    Pause,
    Dead,
    Won,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    pub dx: i8,
    pub dy: i8,
    pub ax: i8,
    pub ay: i8,
    pub fire: bool,
    pub dodge: bool,
    pub confirm: bool,
    pub escape: bool,
    pub select: Option<usize>,
    pub nav: i8,
    pub weapon_shift: i8,
    pub forge: bool,
    pub spell: Option<usize>,
}

pub struct Enemy {
    pub x: f32,
    pub y: f32,
    pub hp: i16,
    pub max_hp: i16,
    pub kind: u8,
    pub windup: u16,
    pub recovery: u16,
    pub attack_dir: (f32, f32),
    pub marked: u16,
    cooldown: u16,
    lunge: u8,
}
impl Enemy {
    fn radius(&self) -> f32 {
        if self.kind >= 4 { 12. } else { 7. }
    }
}

pub struct Shot {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub hostile: bool,
    pub bounced: bool,
    pub ghost: bool,
    age: u16,
    bounce: u8,
    pierce: u8,
    damage: i16,
    hit_mask: u64,
    subshot: bool,
    charge: bool,
    frame: usize,
}

pub struct Effect {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub ttl: u16,
    /// 0 spark, 1 pulse, 2 link, 3 dodge, 4 overload.
    pub kind: u8,
}

pub struct Run {
    pub room: usize,
    pub route: u8,
    pub layout: Layout,
    pub mode: Mode,
    pub px: f32,
    pub py: f32,
    pub hp: u8,
    pub stamina: f32,
    pub tick: u32,
    pub dodge: u16,
    pub invuln: u16,
    pub aim: (f32, f32),
    pub enemies: Vec<Enemy>,
    pub shots: Vec<Shot>,
    pub effects: Vec<Effect>,
    pub build: Build,
    pub offers: [Option<usize>; 3],
    pub selected: usize,
    pub transit: u16,
    pub kills: u32,
    pub attack_count: u32,
    pub weapon: usize,
    pub fusion: Fusion,
    pub bench_ui: bool,
    pub bench_cursor: usize,
    pub bench_burst: u8,
    pub bench_notice: u8,
    pub craft_count: u32,
    pub recoil: u8,
    pub trail: [(f32, f32); 4],
    relic_spell_spark: bool,
    pub spells_unlocked: u8,
    pub spell_cooldown: [u16; 5],
    pub last_spell_reward: Option<usize>,
    pub synergies: u32,
    pub entry_hp: u8,
    pub next_route: u8,
    dodge_dir: (f32, f32),
    stamina_delay: u16,
    shot_cd: u16,
    echo: Option<(u8, (f32, f32), usize)>,
    paused: Mode,
}
impl Default for Run {
    fn default() -> Self {
        Self::new()
    }
}
impl Run {
    pub fn new() -> Self {
        Self {
            room: 0,
            route: 0,
            layout: room(0, 0),
            mode: Mode::Title,
            px: 192.,
            py: 180.,
            hp: HP,
            stamina: STAMINA,
            tick: 0,
            dodge: 0,
            invuln: 0,
            aim: (0., -1.),
            enemies: vec![],
            shots: vec![],
            effects: vec![],
            build: Build::default(),
            offers: [None; 3],
            selected: 0,
            transit: 0,
            kills: 0,
            attack_count: 0,
            weapon: 0,
            fusion: Fusion::default(),
            bench_ui: false,
            bench_cursor: 0,
            bench_burst: 0,
            bench_notice: 0,
            craft_count: 0,
            recoil: 0,
            trail: [(192., 180.); 4],
            relic_spell_spark: false,
            spells_unlocked: 0,
            spell_cooldown: [0; 5],
            last_spell_reward: None,
            synergies: 0,
            entry_hp: HP,
            next_route: 0,
            dodge_dir: (0., -1.),
            stamina_delay: 0,
            shot_cd: 0,
            echo: None,
            paused: Mode::Fight,
        }
    }

    pub fn from_checkpoint(room: usize, route: u8, build: Build, hp: u8) -> Option<Self> {
        if room >= ROOM_COUNT || route > 2 || !(1..=HP).contains(&hp) {
            return None;
        }
        let mut run = Self::new();
        run.build = build;
        run.hp = hp;
        run.enter(room, route);
        Some(run)
    }

    fn enter(&mut self, n: usize, route: u8) {
        self.room = n;
        self.layout = room(n, route);
        self.route = if self.layout.boss || self.layout.rest {
            0
        } else {
            route
        };
        self.px = 192.;
        self.py = 180.;
        self.aim = (0., -1.);
        self.dodge = 0;
        self.invuln = 0;
        self.shot_cd = 0;
        self.stamina = STAMINA;
        self.stamina_delay = 0;
        self.echo = None;
        self.relic_spell_spark = false;
        self.fusion.leave();
        self.bench_ui = false;
        self.bench_burst = 0;
        self.bench_notice = 0;
        self.recoil = 0;
        self.trail = [(self.px, self.py); 4];
        self.last_spell_reward = None;
        self.offers = [None; 3];
        self.enemies = self
            .layout
            .spawn
            .iter()
            .enumerate()
            .map(|(i, &(x, y, kind))| {
                let zone = self.layout.zone.min(3) as i16;
                let hp = match kind {
                    0 => 2 + zone,
                    1 => 2 + zone,
                    2 => 3 + zone,
                    3 => 4 + zone,
                    _ => 18 + zone * 8,
                };
                Enemy {
                    x: x as f32,
                    y: y as f32,
                    hp,
                    max_hp: hp,
                    kind,
                    windup: 0,
                    recovery: 0,
                    attack_dir: (0., 1.),
                    marked: 0,
                    cooldown: 18 + (i as u16 % 9) * 11,
                    lunge: 0,
                }
            })
            .collect();
        self.shots.clear();
        self.effects.clear();
        if self.layout.rest {
            self.hp = HP;
            self.spell_cooldown = [0; 5];
            self.mode = Mode::Fork;
            self.selected = 0;
        } else {
            self.mode = Mode::Fight;
        }
        self.entry_hp = self.hp;
    }

    pub fn step(&mut self, i: Input) {
        self.tick = self.tick.wrapping_add(1);
        match self.mode {
            Mode::Title => {
                if i.confirm {
                    self.enter(0, 0);
                }
            }
            Mode::Fight => {
                if i.escape {
                    self.paused = Mode::Fight;
                    self.mode = Mode::Pause;
                    return;
                }
                self.fight(i);
                if self.hp == 0 {
                    self.mode = Mode::Dead;
                } else if self.enemies.iter().all(|e| e.hp <= 0) {
                    self.shots.clear();
                    self.echo = None;
                    self.grant_spell();
                    self.grant_forge_relic();
                    if self.room + 1 == ROOM_COUNT {
                        self.mode = Mode::Won;
                    } else {
                        // Early on decisions come quickly, then rooms without a module
                        // teach the player to use the current build under different pressure.
                        let cleared = self.room + 1;
                        self.offers = if cleared <= 2
                            || cleared % 3 != 0
                            || self.route == 2
                            || self.layout.boss
                        {
                            self.build.offers(cleared, self.route)
                        } else {
                            [None; 3]
                        };
                        self.selected = self.offers.iter().position(Option::is_some).unwrap_or(0);
                        self.mode = if self.offers.iter().any(Option::is_some) {
                            Mode::Reward
                        } else {
                            Mode::Fork
                        };
                    }
                }
            }
            Mode::Reward => {
                if i.escape {
                    self.paused = Mode::Reward;
                    self.mode = Mode::Pause;
                    return;
                }
                self.cycle(i, true);
                if i.confirm
                    && let Some(chip) = self.offers[self.selected]
                    && self.build.take(chip, self.room + 1)
                {
                    self.mode = Mode::Fork;
                    self.offers = [None; 3];
                    self.selected = 0;
                }
            }
            Mode::Fork => {
                if self.bench_ui {
                    self.bench_step(i);
                    return;
                }
                if i.forge
                    && self
                        .fusion
                        .open(self.room + 1, self.route == 1, self.layout.boss)
                {
                    self.bench_ui = true;
                    self.bench_cursor = 0;
                    self.bench_notice = 0;
                    return;
                }
                if i.escape {
                    self.paused = Mode::Fork;
                    self.mode = Mode::Pause;
                    return;
                }
                self.cycle(i, false);
                if i.confirm {
                    self.next_route = self.selected as u8;
                    self.transit = TRANSIT;
                    self.mode = Mode::Transit;
                }
            }
            Mode::Transit => {
                self.transit = self.transit.saturating_sub(1);
                if self.transit == 0 {
                    self.enter(self.room + 1, self.next_route);
                }
            }
            Mode::Pause => {
                if i.escape || i.confirm {
                    self.mode = self.paused;
                }
            }
            Mode::Dead => {
                if i.confirm {
                    self.hp = self.entry_hp.max(3);
                    self.enter(self.room, self.route);
                } else if i.escape {
                    self.restart();
                }
            }
            Mode::Won => {
                if i.confirm || i.escape {
                    self.restart();
                }
            }
        }
        if self.mode != Mode::Pause {
            self.effects.retain_mut(|fx| {
                fx.ttl = fx.ttl.saturating_sub(1);
                fx.ttl > 0
            });
        }
    }

    fn restart(&mut self) {
        *self = Self::new();
    }

    fn cycle(&mut self, i: Input, reward: bool) {
        if let Some(n) = i
            .select
            .filter(|&n| n < 3 && (!reward || self.offers[n].is_some()))
        {
            self.selected = n;
        } else if i.nav != 0 {
            let delta = if i.nav > 0 { 1 } else { -1 };
            for _ in 0..3 {
                self.selected = (self.selected as i32 + delta).rem_euclid(3) as usize;
                if !reward || self.offers[self.selected].is_some() {
                    break;
                }
            }
        }
    }

    pub fn forge_available(&self) -> bool {
        Fusion::qualifies(self.room + 1, self.route == 1, self.layout.boss)
    }

    pub fn active_gun(&self) -> Option<FusedGun> {
        self.fusion
            .slots
            .iter()
            .flatten()
            .copied()
            .find(|g| g.weapon.index() == self.weapon)
    }

    fn shift_weapon(&mut self) {
        let [a, b] = self.fusion.slots;
        self.weapon = match (a, b) {
            (Some(a), Some(b)) => {
                if a.weapon.index() == self.weapon {
                    b.weapon.index()
                } else {
                    a.weapon.index()
                }
            }
            (Some(g), None) | (None, Some(g)) => g.weapon.index(),
            _ => 0,
        };
    }

    fn sync_weapon(&mut self) {
        if self.active_gun().is_none() {
            self.shift_weapon();
        }
    }

    fn grant_forge_relic(&mut self) {
        let placed = self.room + 1;
        if !(self.layout.boss || self.route == 1 && placed >= 2) {
            return;
        }
        for (gate, relic) in [
            (2, Item::RingEtching),
            (16, Item::MarkSeal),
            (29, Item::SpellSpark),
        ] {
            if placed >= gate && self.fusion.award_relic(relic) {
                break;
            }
        }
    }

    fn bench_step(&mut self, i: Input) {
        if self.bench_burst > 0 {
            self.bench_burst -= 1;
            return;
        }
        if i.forge || i.escape {
            self.bench_ui = false;
            self.fusion.leave();
            return;
        }
        if self.fusion.remaining() == 0 {
            if i.confirm {
                self.bench_ui = false;
                self.fusion.leave();
            }
            return;
        }
        if i.weapon_shift != 0 {
            self.shift_weapon();
        }
        if let Some(n) = i.select.filter(|n| *n < 5) {
            self.bench_cursor = n;
        } else if i.nav != 0 {
            self.bench_cursor = (self.bench_cursor as i8 + i.nav.signum()).rem_euclid(5) as usize;
        }
        if !i.confirm {
            return;
        }
        let slot = self
            .fusion
            .slots
            .iter()
            .position(|g| g.is_some_and(|g| g.weapon.index() == self.weapon))
            .unwrap_or(0);
        let result = match self.bench_cursor {
            0 => self.fusion.fuse_guns(slot),
            1 => self.fusion.fuse_relic(slot, Item::RingEtching),
            2 => self.fusion.fuse_relic(slot, Item::MarkSeal),
            3 => self.fusion.fuse_relic(slot, Item::SpellSpark),
            _ => {
                let free = self.fusion.slots.iter().position(Option::is_none);
                self.bench_notice = if free.is_some_and(|n| self.fusion.claim_reserve(n).is_ok()) {
                    1
                } else {
                    3
                };
                return;
            }
        };
        match result {
            Ok(outcome) => {
                self.craft_count = self.craft_count.saturating_add(1);
                self.bench_notice = 1;
                self.sync_weapon();
                if outcome.blue_burst {
                    self.bench_burst = 60;
                }
            }
            Err(FusionError::MissingRelic) => self.bench_notice = 2,
            Err(_) => self.bench_notice = 3,
        }
    }

    fn grant_spell(&mut self) {
        let n = self.spells_unlocked.count_ones() as usize;
        if n < SPELL_NAMES.len()
            && (self.layout.boss || self.route == 1)
            && self.room + 1 >= [2, 8, 16, 25, 36][n]
        {
            if let Some(slot) =
                (0..SPELL_NAMES.len()).find(|&n| self.spells_unlocked & (1 << n) == 0)
            {
                self.spells_unlocked |= 1 << slot;
                self.last_spell_reward = Some(slot);
            }
        }
    }

    fn cast(&mut self, slot: usize, s: Stats) {
        if slot >= SPELL_NAMES.len()
            || self.spells_unlocked & (1 << slot) == 0
            || self.spell_cooldown[slot] > 0
            || self.stamina < SPELL_COST[slot]
        {
            return;
        }
        self.stamina -= SPELL_COST[slot];
        self.stamina_delay = self.stamina_delay.max(38);
        self.spell_cooldown[slot] = SPELL_COOLDOWNS[slot];
        let (x, y) = (self.px, self.py);
        match slot {
            0 => {
                let r = 47. + f32::from(s.level(crate::delve_build::Effect::Pulse)) * 5.;
                self.area(x, y, r, 1, None);
                self.shots
                    .retain(|p| !p.hostile || dist2(p.x - x, p.y - y) > r * r);
                if s.pulse {
                    self.synergies += 1;
                }
            }
            1 => {
                let mut nearest = None;
                for (i, e) in self.enemies.iter_mut().enumerate() {
                    let d = dist2(e.x - x, e.y - y);
                    if e.hp <= 0
                        || d > 128. * 128.
                        || !line_clear(&self.layout.cover, (x, y), (e.x, e.y))
                    {
                        continue;
                    }
                    e.marked = e.marked.max(160);
                    if nearest.is_none_or(|(_, best)| d < best) {
                        nearest = Some((i, d));
                    }
                }
                let aim = nearest
                    .map(|(i, _)| unit(self.enemies[i].x - x, self.enemies[i].y - y))
                    .unwrap_or(self.aim);
                let mut beam = s;
                beam.pierce = beam.pierce.saturating_add(2);
                self.friendly(x, y, aim, beam, false, false, 2);
                self.effect(x, y, 16., 24, 2);
            }
            2 => {
                let mut prism = s;
                prism.bounce = prism.bounce.saturating_add(2);
                for i in 0..6 {
                    self.friendly(
                        x,
                        y,
                        rotate(self.aim, (i as f32 - 2.5) * 0.46),
                        prism,
                        false,
                        false,
                        self.weapon,
                    );
                }
                self.effect(x, y, 23., 24, 4);
                if s.pulse || s.bounce > 0 {
                    self.synergies += 1;
                }
            }
            3 => {
                let g = (x + self.aim.0 * 38., y + self.aim.1 * 38.);
                self.effect(g.0, g.1, 52., 29, 2);
                for e in &mut self.enemies {
                    if e.hp <= 0
                        || dist2(e.x - g.0, e.y - g.1) > 71. * 71.
                        || !line_clear(&self.layout.cover, (x, y), (e.x, e.y))
                    {
                        continue;
                    }
                    if e.kind < 4 {
                        let toward = unit(g.0 - e.x, g.1 - e.y);
                        let r = e.radius();
                        for _ in 0..7 {
                            move_body(
                                &self.layout.cover,
                                &mut e.x,
                                &mut e.y,
                                toward.0 * 3.,
                                toward.1 * 3.,
                                r,
                            );
                        }
                        e.windup = 0;
                        e.lunge = 0;
                        e.recovery = e.recovery.max(32);
                    }
                    if s.mark {
                        e.marked = e.marked.max(100);
                    }
                }
            }
            _ => {
                self.hp = (self.hp + 1).min(HP);
                self.invuln = self.invuln.max(28);
                for p in &mut self.shots {
                    if p.hostile {
                        p.vx *= 0.62;
                        p.vy *= 0.62;
                    }
                }
                self.effect(x, y, 42., 29, 3);
            }
        }
    }

    fn fight(&mut self, i: Input) {
        use crate::delve_build::Effect as Mod;
        if i.weapon_shift != 0 {
            self.shift_weapon();
        }
        self.recoil = self.recoil.saturating_sub(1);
        self.trail.rotate_right(1);
        self.trail[0] = (self.px, self.py);
        let mut s = self.build.stats();
        let gun = self.active_gun();
        let relics = gun.map_or(0, |g| g.relics);
        if relics & 1 != 0 {
            s.bounce = s.bounce.max(1);
            s.pulse = true;
        }
        if relics & 2 != 0 {
            s.mark = true;
            s.chain = true;
        }

        for cd in &mut self.spell_cooldown {
            *cd = cd.saturating_sub(1);
        }
        let movement = unit(i.dx.signum() as f32, i.dy.signum() as f32);
        let pointing = unit(i.ax.signum() as f32, i.ay.signum() as f32);
        if pointing != (0., 0.) {
            self.aim = pointing;
        } else if movement != (0., 0.) && !i.fire {
            self.aim = movement;
        }

        self.invuln = self.invuln.saturating_sub(1);
        self.dodge = self.dodge.saturating_sub(1);
        self.stamina_delay = self.stamina_delay.saturating_sub(1);
        self.shot_cd = self.shot_cd.saturating_sub(1);
        if self.dodge == 0 && i.dodge && self.stamina >= 35. && self.stamina_delay <= 18 {
            self.dodge = 11 + u16::from(s.level(Mod::Phase));
            self.stamina -= 35.;
            self.stamina_delay = 42;
            self.dodge_dir = if movement == (0., 0.) {
                self.aim
            } else {
                movement
            };
            self.effect(self.px, self.py, 10., 14, 3);
            if s.pulse {
                self.area(
                    self.px,
                    self.py,
                    22. + f32::from(s.level(Mod::Pulse)) * 5.,
                    1,
                    None,
                );
            }
            if s.phase && s.pulse {
                self.shots
                    .retain(|p| !p.hostile || dist2(p.x - self.px, p.y - self.py) > 40. * 40.);
                self.synergies += 1;
            }
        } else if self.stamina_delay == 0 {
            self.stamina = (self.stamina + 0.9).min(STAMINA);
        }
        let (direction, speed) = if self.dodge > 0 {
            (self.dodge_dir, 4.65)
        } else if i.fire {
            (movement, 1.48)
        } else {
            (movement, 1.95)
        };
        move_body(
            &self.layout.cover,
            &mut self.px,
            &mut self.py,
            direction.0 * speed,
            direction.1 * speed,
            PLAYER_R,
        );

        if let Some(slot) = i.spell {
            let old = self.spell_cooldown.get(slot).copied();
            self.cast(slot, s);
            if relics & 4 != 0
                && old == Some(0)
                && self.spell_cooldown.get(slot).is_some_and(|c| *c > 0)
            {
                self.relic_spell_spark = true;
            }
        }
        if i.fire && self.shot_cd == 0 && self.dodge == 0 {
            self.attack_count = self.attack_count.saturating_add(1);
            self.shoot(self.aim, s, false, self.weapon);
            self.recoil = 7;
            let donors = gun.map_or(0, |g| g.patterns & !(1 << self.weapon));
            for donor in 0..3 {
                if donors & (1 << donor) == 0 {
                    continue;
                }
                let (x, y) = (self.px, self.py);
                match donor {
                    1 => {
                        for angle in [-0.31, 0.31] {
                            self.friendly(x, y, rotate(self.aim, angle), s, true, false, 1);
                        }
                    }
                    2 => self.friendly(x, y, self.aim, s, true, false, 2),
                    _ => self.friendly(x, y, rotate(self.aim, 0.15), s, true, false, 0),
                }
            }
            if self.relic_spell_spark && relics & 4 != 0 {
                self.friendly(self.px, self.py, rotate(self.aim, -0.15), s, true, true, 0);
                self.relic_spell_spark = false;
            }
            self.shot_cd = [13, 18, 24][self.weapon] + donors.count_ones() as u16 * 3;
            if s.echo && self.attack_count % u32::from(7 - s.level(Mod::Echo).min(6)) == 0 {
                self.echo = Some((7, self.aim, self.weapon));
            }
        }
        if let Some((remaining, dir, frame)) = self.echo {
            if remaining == 0 {
                self.shoot(dir, s, true, frame);
                self.echo = None;
            } else {
                self.echo = Some((remaining - 1, dir, frame));
            }
        }

        self.think();
        self.move_shots(s);
    }

    fn effect(&mut self, x: f32, y: f32, radius: f32, ttl: u16, kind: u8) {
        if self.effects.len() < 64 {
            self.effects.push(Effect {
                x,
                y,
                radius,
                ttl,
                kind,
            });
        }
    }

    fn area(&mut self, x: f32, y: f32, radius: f32, dmg: i16, exclude: Option<usize>) {
        self.effect(x, y, radius, 19, 1);
        for n in 0..self.enemies.len() {
            let e = &self.enemies[n];
            if Some(n) != exclude
                && e.hp > 0
                && dist2(x - e.x, y - e.y) < radius * radius
                && line_clear(&self.layout.cover, (x, y), (e.x, e.y))
            {
                self.damage(n, dmg);
            }
        }
    }

    fn damage(&mut self, n: usize, dmg: i16) {
        let e = &mut self.enemies[n];
        if e.hp <= 0 {
            return;
        }
        e.hp = (e.hp - dmg).max(0);
        let (x, y, died) = (e.x, e.y, e.hp == 0);
        if died {
            self.kills = self.kills.saturating_add(1);
        }
        self.effect(
            x,
            y,
            if died { 12. } else { 5. },
            if died { 19 } else { 8 },
            0,
        );
    }

    fn shoot(&mut self, aim: (f32, f32), s: Stats, echo: bool, frame: usize) {
        let (x, y) = (self.px, self.py);
        match frame {
            1 => {
                self.friendly(x, y, aim, s, false, echo, frame);
                for angle in [-0.28, 0.28] {
                    self.friendly(x, y, rotate(aim, angle), s, true, echo, frame);
                }
            }
            _ => self.friendly(x, y, aim, s, false, echo, frame),
        }
        if echo && (s.bounce > 0 || s.pierce > 0 || s.split || s.chain) {
            self.synergies = self.synergies.saturating_add(1);
        }
    }

    fn friendly(
        &mut self,
        x: f32,
        y: f32,
        (dx, dy): (f32, f32),
        s: Stats,
        subshot: bool,
        echo: bool,
        frame: usize,
    ) {
        if inside_cover(&self.layout.cover, x, y, 0.) {
            return;
        }
        let speed = [5.2, 4.65, 6.4][frame];
        self.push_shot(Shot {
            x,
            y,
            vx: dx * speed,
            vy: dy * speed,
            hostile: false,
            age: [85, 33, 78][frame],
            bounce: s.bounce,
            pierce: s.pierce + u8::from(frame == 2),
            damage: if frame == 2 && !subshot { 2 } else { 1 },
            hit_mask: 0,
            subshot,
            bounced: false,
            ghost: echo
                || (s.phase
                    && self.attack_count
                        % u32::from(8 - s.level(crate::delve_build::Effect::Phase).min(6))
                        == 0),
            charge: s.overload
                && self.attack_count
                    % u32::from(9 - s.level(crate::delve_build::Effect::Overload).min(6))
                    == 0,
            frame,
        });
    }

    fn push_shot(&mut self, p: Shot) {
        if self.shots.len() < MAX_SHOTS {
            self.shots.push(p);
        }
    }

    fn hurt(&mut self) {
        if self.dodge > 0 || self.invuln > 0 {
            return;
        }
        self.hp = self.hp.saturating_sub(1);
        self.invuln = 60;
        self.effect(self.px, self.py, 13., 15, 0);
    }

    fn think(&mut self) {
        let near = (self.px, self.py);
        let mut fires = Vec::new();
        let mut hurt = false;
        for e in &mut self.enemies {
            if e.hp <= 0 {
                continue;
            }
            e.marked = e.marked.saturating_sub(1);
            let dx = near.0 - e.x;
            let dy = near.1 - e.y;
            let d2 = dist2(dx, dy);
            let r = e.radius();
            let los = line_clear(&self.layout.cover, (e.x, e.y), near);
            if e.lunge > 0 {
                e.lunge -= 1;
                move_body(
                    &self.layout.cover,
                    &mut e.x,
                    &mut e.y,
                    e.attack_dir.0 * 3.25,
                    e.attack_dir.1 * 3.25,
                    r,
                );
                hurt |= dist2(near.0 - e.x, near.1 - e.y) <= 14. * 14.
                    && line_clear(&self.layout.cover, (e.x, e.y), near);
                continue;
            }
            if e.windup > 0 {
                e.windup -= 1;
                if e.windup == 0 {
                    let aim = e.attack_dir;
                    let origin = (e.x, e.y);
                    let zone = self.layout.zone.min(3);
                    match e.kind {
                        1 => {
                            fires.push((origin, aim, 2.45 + zone as f32 * 0.19));
                            e.recovery = 30;
                            e.cooldown = 35;
                        }
                        2 => {
                            e.lunge = 9;
                            e.recovery = 33;
                            e.cooldown = 22;
                        }
                        4.. => {
                            // Distinct boss patterns and a second phase below half HP.
                            let phase2 = e.hp * 2 <= e.max_hp;
                            let offsets: &[f32] = match (zone, phase2) {
                                (0, false) => &[-0.37, 0., 0.37],
                                (0, true) => &[-0.69, -0.34, 0., 0.34, 0.69],
                                (1, false) => &[-0.78, -0.29, 0.29, 0.78],
                                (1, true) => &[-1.2, -0.6, 0., 0.6, 1.2],
                                (2, false) => &[-1.57, -0.78, 0., 0.78, 1.57],
                                (2, true) => &[-2.35, -1.57, -0.78, 0., 0.78, 1.57, 2.35, 3.14],
                                (3, false) => &[-1.2, -0.6, -0.2, 0.2, 0.6, 1.2],
                                _ => &[-2.6, -1.98, -1.35, -0.7, 0., 0.7, 1.35, 1.98, 2.6, 3.14],
                            };
                            for (n, &offset) in offsets.iter().enumerate() {
                                fires.push((
                                    origin,
                                    rotate(aim, offset),
                                    2.4 + zone as f32 * 0.15 + (n % 2) as f32 * 0.52,
                                ));
                            }
                            e.recovery = if phase2 { 29 } else { 40 };
                            e.cooldown = if phase2 { 26 } else { 43 };
                        }
                        _ => {
                            let proj = dx * aim.0 + dy * aim.1;
                            let width = dx * aim.1 - dy * aim.0;
                            let range = if e.kind == 3 { 22. } else { 18. };
                            // Rectangular attack lane, not a homing hitbox.
                            hurt |= los && (-4. ..=range).contains(&proj) && width.abs() <= 9.;
                            e.recovery = if e.kind == 3 { 39 } else { 26 };
                            e.cooldown = 24;
                        }
                    }
                }
                continue;
            }
            if e.recovery > 0 {
                e.recovery -= 1;
                continue;
            }
            e.cooldown = e.cooldown.saturating_sub(1);
            let (range, speed, windup) = match e.kind {
                0 => (17., 0.86, 24),
                1 => (116., 0.66, 29),
                2 => (42., 0.88, 30),
                3 => (21., 0.73, 33),
                _ => (151., 0.68, 34),
            };
            let aim = unit(dx, dy);
            if e.cooldown == 0 && los && d2 <= range * range {
                e.windup = windup;
                e.attack_dir = aim;
                continue;
            }
            if !los || d2 > range * range {
                let first = steer(&self.layout.cover, (e.x, e.y), near, r);
                move_body(
                    &self.layout.cover,
                    &mut e.x,
                    &mut e.y,
                    first.0 * speed,
                    first.1 * speed,
                    r,
                );
            } else if e.kind == 1 && d2 < 38. * 38. {
                move_body(
                    &self.layout.cover,
                    &mut e.x,
                    &mut e.y,
                    -aim.0 * speed,
                    -aim.1 * speed,
                    r,
                );
            }
        }
        if hurt {
            self.hurt();
        }
        for ((x, y), (ax, ay), sp) in fires {
            self.push_shot(Shot {
                x,
                y,
                vx: ax * sp,
                vy: ay * sp,
                hostile: true,
                damage: 1,
                age: 95,
                bounce: 0,
                pierce: 0,
                hit_mask: 0,
                subshot: false,
                bounced: false,
                ghost: false,
                charge: false,
                frame: 0,
            });
        }
    }

    fn move_shots(&mut self, s: Stats) {
        let mut existing = std::mem::take(&mut self.shots);
        let mut kept = Vec::with_capacity(existing.len());
        for mut p in existing.drain(..) {
            if p.age == 0 {
                continue;
            }
            p.age -= 1;
            let px = p.x + p.vx;
            let py = p.y + p.vy;
            let wall_x = px < X.0 || px > X.1;
            let wall_y = py < Y.0 || py > Y.1;
            let cx = (!p.ghost || p.bounce > 0) && inside_cover(&self.layout.cover, px, p.y, 0.);
            let cy = (!p.ghost || p.bounce > 0) && inside_cover(&self.layout.cover, p.x, py, 0.);
            let corner = (!p.ghost || p.bounce > 0)
                && inside_cover(&self.layout.cover, px, py, 0.)
                && !cx
                && !cy;
            if wall_x || wall_y || cx || cy || corner {
                if p.bounce == 0 {
                    continue;
                }
                p.bounce -= 1;
                p.bounced = true;
                if wall_x || cx || corner {
                    p.vx = -p.vx;
                }
                if wall_y || cy || corner {
                    p.vy = -p.vy;
                }
                if s.pulse && !p.subshot {
                    self.area(
                        p.x,
                        p.y,
                        14. + f32::from(s.level(crate::delve_build::Effect::Pulse)) * 4.,
                        1,
                        None,
                    );
                    self.synergies = self.synergies.saturating_add(1);
                } else {
                    self.effect(p.x, p.y, 5., 9, 0);
                }
            } else {
                p.x = px;
                p.y = py;
            }
            if p.hostile {
                if dist2(p.x - self.px, p.y - self.py) <= 7. * 7. {
                    self.hurt();
                    continue;
                }
            } else {
                let hit = self.enemies.iter().enumerate().find_map(|(n, e)| {
                    (e.hp > 0
                        && p.hit_mask & hit_bit(n) == 0
                        && dist2(p.x - e.x, p.y - e.y) <= (e.radius() + 1.).powi(2))
                    .then_some(n)
                });
                if let Some(n) = hit {
                    self.impact(&p, n, s);
                    if p.pierce == 0 {
                        continue;
                    }
                    p.pierce -= 1;
                    p.hit_mask |= hit_bit(n);
                }
            }
            kept.push(p);
        }
        // Keep generated fragments but never process them in the same tick.
        kept.append(&mut self.shots);
        kept.truncate(MAX_SHOTS);
        self.shots = kept;
    }

    fn impact(&mut self, p: &Shot, n: usize, s: Stats) {
        use crate::delve_build::Effect as Mod;
        let (x, y) = (self.enemies[n].x, self.enemies[n].y);
        let marked = self.enemies[n].marked > 0;
        self.damage(n, p.damage);
        if s.mark && self.enemies[n].hp > 0 {
            self.enemies[n].marked = 75 + u16::from(s.level(Mod::Mark)) * 30;
            if p.pierce > 0 {
                self.synergies += 1;
            }
        }
        if s.split && !p.subshot && p.hit_mask == 0 {
            let count = usize::from(s.level(Mod::Split)) + 1;
            let heading = unit(p.vx, p.vy);
            for angle in [-0.18, 0.18, 0.54, -0.54, 0.90, -0.90, 1.26]
                .into_iter()
                .take(count)
            {
                let d = rotate(heading, angle);
                let before = self.shots.len();
                self.friendly(x, y, d, s, true, p.ghost, p.frame);
                if let Some(q) = self.shots.get_mut(before) {
                    q.hit_mask = hit_bit(n);
                }
            }
            if p.bounced {
                self.synergies += 1;
            }
        }
        if s.chain && !p.subshot {
            let r = 30. + f32::from(s.level(Mod::Chain)) * 6.;
            let mut candidates: Vec<_> = self
                .enemies
                .iter()
                .enumerate()
                .filter_map(|(i, e)| {
                    let d = dist2(e.x - x, e.y - y);
                    (i != n
                        && e.hp > 0
                        && d <= r * r
                        && line_clear(&self.layout.cover, (x, y), (e.x, e.y)))
                    .then_some((i, e.marked > 0, d))
                })
                .collect();
            candidates.sort_by(|a, b| {
                b.1.cmp(&a.1)
                    .then_with(|| a.2.total_cmp(&b.2))
                    .then_with(|| a.0.cmp(&b.0))
            });
            for (id, m, _) in candidates.into_iter().take(s.level(Mod::Chain) as usize) {
                let (tx, ty) = (self.enemies[id].x, self.enemies[id].y);
                self.damage(id, 1);
                self.effect(tx, ty, 9., 12, 2);
                if s.mark && m {
                    self.synergies += 1;
                }
            }
        }
        if s.overload && !p.subshot && ((marked && p.bounced) || p.charge) {
            let r = 17. + f32::from(s.level(Mod::Overload)) * 6.;
            self.area(x, y, r, 1, Some(n));
            self.effect(x, y, r, 22, 4);
            if marked && p.bounced {
                self.synergies += 1;
            }
        }
        if s.shard && !p.subshot && self.enemies[n].hp == 0 {
            let count = 2 + usize::from(s.level(Mod::Shard));
            let heading = unit(p.vx, p.vy);
            for j in 0..count {
                let d = rotate(heading, j as f32 * std::f32::consts::TAU / count as f32);
                let before = self.shots.len();
                self.friendly(x, y, d, s, true, p.ghost, p.frame);
                if let Some(q) = self.shots.get_mut(before) {
                    q.hit_mask = hit_bit(n);
                }
            }
            if s.bounce > 0 {
                self.synergies += 1;
            }
        }
    }
}

fn hit_bit(n: usize) -> u64 {
    1_u64.checked_shl(n as u32).unwrap_or(0)
}
fn dist2(x: f32, y: f32) -> f32 {
    x * x + y * y
}
fn unit(x: f32, y: f32) -> (f32, f32) {
    let len = dist2(x, y).sqrt();
    if len < 0.0001 {
        (0., 0.)
    } else {
        (x / len, y / len)
    }
}
fn rotate((x, y): (f32, f32), a: f32) -> (f32, f32) {
    let (sin, cos) = a.sin_cos();
    (x * cos - y * sin, x * sin + y * cos)
}
fn inside_cover(cover: &[Rect], x: f32, y: f32, r: f32) -> bool {
    cover.iter().any(|b| {
        x > b.x as f32 - r
            && x < (b.x + b.w) as f32 + r
            && y > b.y as f32 - r
            && y < (b.y + b.h) as f32 + r
    })
}
fn blocked(cover: &[Rect], x: f32, y: f32, r: f32) -> bool {
    x < X.0 + r || x > X.1 - r || y < Y.0 + r || y > Y.1 - r || inside_cover(cover, x, y, r)
}
fn move_body(cover: &[Rect], x: &mut f32, y: &mut f32, dx: f32, dy: f32, r: f32) {
    if !blocked(cover, *x + dx, *y, r) {
        *x += dx;
    }
    if !blocked(cover, *x, *y + dy, r) {
        *y += dy;
    }
}
fn line_clear(cover: &[Rect], (x, y): (f32, f32), (tx, ty): (f32, f32)) -> bool {
    let steps = ((dist2(tx - x, ty - y).sqrt() / 4.).ceil() as usize).max(1);
    (1..=steps).all(|i| {
        let t = i as f32 / steps as f32;
        !inside_cover(cover, x + (tx - x) * t, y + (ty - y) * t, 0.)
    })
}
fn steer(cover: &[Rect], (x, y): (f32, f32), (tx, ty): (f32, f32), r: f32) -> (f32, f32) {
    let direct = unit(tx - x, ty - y);
    if !blocked(cover, x + direct.0 * 4., y + direct.1 * 4., r)
        && line_clear(cover, (x, y), (tx, ty))
    {
        return direct;
    }
    // Find a reachable corner with the shortest estimated detour. The tiny fixed
    // obstacle list makes this a cheap deterministic local path planner.
    let mut best = (f32::INFINITY, direct);
    let margin = r + 3.;
    for b in cover {
        for (cx, cy) in [
            (b.x as f32 - margin, b.y as f32 - margin),
            (b.x as f32 - margin, (b.y + b.h) as f32 + margin),
            ((b.x + b.w) as f32 + margin, b.y as f32 - margin),
            ((b.x + b.w) as f32 + margin, (b.y + b.h) as f32 + margin),
        ] {
            let d2 = dist2(cx - x, cy - y);
            if d2 < 9. || blocked(cover, cx, cy, r) || !line_clear(cover, (x, y), (cx, cy)) {
                continue;
            }
            let heading = unit(cx - x, cy - y);
            if blocked(cover, x + heading.0 * 4., y + heading.1 * 4., r) {
                continue;
            }
            let cost = d2.sqrt()
                + dist2(cx - tx, cy - ty).sqrt()
                + if line_clear(cover, (cx, cy), (tx, ty)) {
                    0.
                } else {
                    25.
                };
            if cost < best.0 {
                best = (cost, heading);
            }
        }
    }
    best.1
}

#[cfg(test)]
mod tests {
    #[test]
    fn fused_weapon_shoots_donor_fan_and_takes_the_relic() {
        let mut r = Run::new();
        assert!(r.fusion.open(2, true, false));
        assert!(r.fusion.award_relic(Item::RingEtching));
        r.fusion.fuse_guns(0).unwrap();
        r.fusion.fuse_relic(0, Item::RingEtching).unwrap();
        r.enter(2, 0);
        r.step(Input {
            fire: true,
            ay: -1,
            ..Input::default()
        });
        let p: Vec<_> = r.shots.iter().filter(|s| !s.hostile).collect();
        assert_eq!(p.len(), 3);
        assert!(p.iter().any(|s| s.vx < -0.5) && p.iter().any(|s| s.vx > 0.5));
        assert!(p.iter().all(|s| s.bounce > 0));
    }

    use super::*;
    use crate::delve_build::Effect as Mod;

    #[test]
    fn bank_pulse_and_shot_branches_keep_simultaneous_effects() {
        let mut r = Run::new();
        r.enter(0, 0);
        r.layout.cover.clear();
        // Bank, Split and Pulse first levels; the draft order is independent.
        assert!(r.build.take(0, 3));
        assert!(r.build.take(12, 4));
        assert!(r.build.take(24, 5));
        let s = r.build.stats();
        assert_eq!(s.level(Mod::Bounce), 1);
        assert!(s.split && s.pulse);
        let y = 110.;
        r.enemies.truncate(1);
        r.enemies[0].x = X.0 + 25.;
        r.enemies[0].y = y;
        r.enemies[0].hp = 6;
        r.friendly(X.0 + 2., y, (-1., 0.), s, false, false, 0);
        r.move_shots(s);
        assert_eq!(r.shots.len(), 1);
        assert!(r.shots[0].bounced && r.shots[0].vx > 0.);
        assert!(r.effects.iter().any(|e| e.kind == 1)); // Banking did not remove the pulse.
        for _ in 0..5 {
            r.move_shots(s);
        }
        assert!(r.shots.iter().any(|p| p.subshot)); // The banked projectile still branches.
        assert!(r.synergies >= 2);
    }

    #[test]
    fn hard_spells_unlock_at_depth_and_distinct_casts_work() {
        let mut r = Run::new();
        r.enter(0, 0);
        r.grant_spell();
        assert_eq!(r.spells_unlocked, 0);
        for (i, &minimum) in [2, 8, 16, 25, 36].iter().enumerate() {
            if minimum > 2 {
                r.enter(minimum - 2, 1);
                r.grant_spell();
                assert_eq!(r.spells_unlocked.count_ones() as usize, i);
            }
            // Choose a valid elite layout at/after the gate (camp and boss
            // indexes are normalized to their own route).
            let mut j = minimum - 1;
            loop {
                r.enter(j, 1);
                if r.route == 1 || r.layout.boss {
                    break;
                }
                j += 1;
            }
            r.grant_spell();
            assert_eq!(r.last_spell_reward, Some(i));
            assert_eq!(r.spells_unlocked.count_ones() as usize, i + 1);
        }
        let mut restored = Run::from_checkpoint(8, 1, r.build.clone(), 5).unwrap();
        restored.spells_unlocked = r.spells_unlocked;
        assert_eq!(restored.spells_unlocked, 31);

        r.layout.cover.clear();
        r.enemies[0].x = r.px + 15.;
        r.enemies[0].y = r.py;
        r.enemies[0].hp = 10;
        r.enemies[0].kind = 0;
        r.hp = 4;
        let s = r.build.stats();
        for n in 0..5 {
            r.stamina = 100.;
            r.cast(n, s);
            assert_eq!(r.spell_cooldown[n], SPELL_COOLDOWNS[n]);
            assert_eq!(r.stamina, 100. - SPELL_COST[n]);
            let current = r.stamina;
            r.cast(n, s); // No duplicate cast while cooling down.
            assert_eq!(r.stamina, current);
        }
        assert!(r.effects.iter().any(|e| e.kind == 1)); // Repel
        assert!(r.enemies[0].marked > 0); // Beacon
        assert!(r.shots.iter().filter(|p| p.bounce >= 2).count() >= 6); // Prism
        assert!(r.enemies[0].recovery >= 32); // Bind
        assert_eq!(r.hp, 5); // Restart
    }
}
