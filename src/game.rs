use crate::{
    arsenal::{self, MODS, Shot, WEAPON_COUNT, WEAPONS},
    campaign::{self, ARMORY, Profile, RELICS},
    level::{self, Block, EnemyKind, ROOM_COUNT, Room, SECTOR_LEN, Spawn},
};

pub const W: f32 = 384.;
pub const H: f32 = 216.;
pub const HP: i32 = 6;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Title,
    Play,
    Reward,
    Fork,
    Transit,
    Armory,
    Pause,
    Lost,
    Won,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Jump,
    Dash,
    Shot(usize),
    Pop,
    Hit,
    Upgrade,
    Exit,
    Boss,
}
#[derive(Clone, Copy, Default)]
pub struct Keys {
    pub dir: i8,
    pub up: bool,
    pub down: bool,
    pub jump: bool,
    pub jump_hold: bool,
    pub fire: bool,
    pub dash: bool,
    pub next: i8,
    pub accept: bool,
    pub back: bool,
    pub select: Option<usize>,
    pub menu: i8,
    pub mute: bool,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Perk {
    AirStep,
    DownPulse,
    DashReload,
    Guard,
    AirBrake,
    Magnet,
}
impl Perk {
    pub fn name(self) -> &'static str {
        match self {
            Self::AirStep => "Второй прыжок",
            Self::DownPulse => "Удар вниз",
            Self::DashReload => "Стрельба с рывка",
            Self::Guard => "Аварийный экран",
            Self::AirBrake => "Зависание",
            Self::Magnet => "Магнит",
        }
    }
    pub fn desc(self) -> &'static str {
        match self {
            Self::AirStep => "Второе нажатие прыжка в воздухе.",
            Self::DownPulse => "Рывок вниз даёт ударную волну у пола.",
            Self::DashReload => "Рывок снимает задержку выстрела.",
            Self::Guard => "Первый удар в каждой комнате поглощается.",
            Self::AirBrake => "В воздухе ↓ замедляет падение.",
            Self::Magnet => "Крупицы ремонта тянутся к тебе.",
        }
    }
    fn flag(self) -> u8 {
        1 << (self as u8)
    }
}
#[derive(Clone, Debug, Default)]
pub struct Save {
    pub next: usize,
    pub mods: [[Option<usize>; 2]; WEAPON_COUNT],
    pub perks: u8,
    pub weapon: usize,
    pub relics: u16,
    pub starter: usize,
}
impl Save {
    pub fn encode(&self) -> String {
        let chips: Vec<String> = self
            .mods
            .iter()
            .flatten()
            .map(|n| n.map(|n| n as i8).unwrap_or(-1).to_string())
            .collect();
        format!(
            "sparkshaft-v2 {} {} {} {} {} {}\n",
            self.next,
            self.perks,
            self.weapon,
            self.relics,
            self.starter,
            chips.join(" ")
        )
    }
    pub fn decode(s: &str) -> Option<Self> {
        if s.len() > 400 {
            return None;
        }
        let mut f = s.split_whitespace();
        let legacy = match f.next()? {
            "sparkshaft-v1" => true,
            "sparkshaft-v2" => false,
            _ => return None,
        };
        let raw: usize = f.next()?.parse().ok()?;
        let next = if legacy {
            if raw >= 24 || raw % 6 != 0 {
                return None;
            };
            raw * 2
        } else {
            raw
        };
        let perks: u8 = f.next()?.parse().ok()?;
        let weapon: usize = f.next()?.parse().ok()?;
        let (relics, starter) = if legacy {
            (0, 0)
        } else {
            (f.next()?.parse().ok()?, f.next()?.parse().ok()?)
        };
        if next >= ROOM_COUNT
            || next % SECTOR_LEN != 0
            || perks >= 64
            || relics >= 256
            || starter >= ARMORY.len()
            || weapon >= WEAPON_COUNT
            || (!legacy && weapon != ARMORY[starter].0 && !unlocked(weapon, next))
            || (legacy && weapon >= 8)
        {
            return None;
        }
        let mut v = Self {
            next,
            perks,
            weapon,
            relics,
            starter,
            ..default_save()
        };
        for loadout in v
            .mods
            .iter_mut()
            .take(if legacy { 8 } else { WEAPON_COUNT })
        {
            for (j, slot) in loadout.iter_mut().enumerate() {
                let n: i8 = f.next()?.parse().ok()?;
                if n == -1 {
                    continue;
                }
                if n < 0 || n as usize / 2 != j {
                    return None;
                }
                *slot = Some(n as usize);
            }
        }
        if f.next().is_some() {
            return None;
        }
        Some(v)
    }
}
fn default_save() -> Save {
    Save::default()
}
#[derive(Clone, Copy)]
pub struct Player {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub face: f32,
    pub hp: i32,
    pub inv: f32,
    pub ground: bool,
    pub guard: bool,
    air: bool,
    coyote: f32,
    buffer: f32,
    pub dash: f32,
    charge: f32,
    pulse: bool,
}
#[derive(Clone)]
pub struct Enemy {
    pub kind: EnemyKind,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub hp: i32,
    pub max_hp: i32,
    pub tell: f32,
    pub flash: f32,
    pub face: f32,
    timer: f32,
    pub alive: bool,
    seed: f32,
}
impl Enemy {
    pub fn half(&self) -> f32 {
        if self.kind == EnemyKind::Boss {
            13.
        } else {
            6.
        }
    }
    pub fn height(&self) -> f32 {
        if self.kind == EnemyKind::Boss {
            25.
        } else {
            13.
        }
    }
}
#[derive(Clone)]
pub struct Bullet {
    pub x: f32,
    pub y: f32,
    pub ttl: f32,
    pub v: Shot,
    pub hostile: bool,
    pub trail: (f32, f32),
    last: Option<usize>,
    pub weapon: usize,
}
#[derive(Clone, Copy)]
pub struct Spark {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub life: f32,
    pub max: f32,
    pub color: [u8; 3],
    pub size: u8,
}
#[derive(Clone, Copy)]
pub struct Drop {
    pub x: f32,
    pub y: f32,
    vx: f32,
    vy: f32,
}
#[derive(Clone, Copy)]
pub enum Reward {
    Chip { weapon: usize, mod_index: usize },
    Core(Perk),
    Relic(usize),
    Repair,
}
impl Reward {
    pub fn lines(self) -> (&'static str, &'static str) {
        match self {
            Self::Chip { weapon, mod_index } => {
                (MODS[weapon][mod_index].name, MODS[weapon][mod_index].desc)
            }
            Self::Core(perk) => (perk.name(), perk.desc()),
            Self::Relic(i) => RELICS[i],
            Self::Repair => ("Ремонт", "Восстанавливает корпус до полного."),
        }
    }
    pub fn weapon(self) -> Option<&'static str> {
        match self {
            Self::Chip { weapon, .. } => Some(WEAPONS[weapon].name),
            _ => None,
        }
    }
}
pub struct Game {
    pub mode: Mode,
    pub room: Room,
    pub ix: usize,
    pub route: usize,
    pub forks: Vec<usize>,
    pub transit: f32,
    pub target_route: usize,
    transit_loaded: bool,
    pub wave: usize,
    pub wave_pause: f32,
    pub relics: u16,
    pub bank: u32,
    pub starter: usize,
    pub best: usize,
    owned: u8,
    run_starter: usize,
    pub write_profile: bool,
    switched: bool,
    tether: bool,
    dampen: f32,
    thrust: f32,
    pub p: Player,
    pub enemies: Vec<Enemy>,
    pub bullets: Vec<Bullet>,
    pub sparks: Vec<Spark>,
    pub drops: Vec<Drop>,
    pub perks: u8,
    pub mods: [[Option<usize>; 2]; WEAPON_COUNT],
    pub weapon: usize,
    pub clock: f32,
    pub total: f32,
    pub reward: Vec<Reward>,
    pub cursor: usize,
    pub gate: bool,
    pub muted: bool,
    pub checkpoint: Save,
    pub saved: bool,
    entry: Save,
    entry_hp: i32,
    exit_latch: bool,
    pub write_save: bool,
    pub cues: Vec<Cue>,
    pub scrap: u32,
    pub deaths: u32,
    pub flash: f32,
    shot_wait: f32,
    sequence: u32,
    rng: u32,
    rewarded: bool,
    pub notice: (&'static str, f32),
}
pub fn unlocked(weapon: usize, room: usize) -> bool {
    weapon < WEAPONS.len() && (weapon == 0 || WEAPONS[weapon].unlock <= room)
}
fn within(x: f32, y: f32, b: &Block) -> bool {
    x >= b.x && x < b.x + b.w && y >= b.y && y < b.y + b.h
}
fn intersects(x: f32, y: f32, w: f32, h: f32, b: &Block) -> bool {
    x + w > b.x && x - w < b.x + b.w && y + h > b.y && y < b.y + b.h
}
fn move_body(
    blocks: &[Block],
    body: (f32, f32),
    vel: (f32, f32),
    w: f32,
    h: f32,
    dt: f32,
) -> (f32, f32, bool, bool) {
    let (mut x, mut y) = body;
    let (vx, vy) = vel;
    let mut wall = false;
    x = (x + vx * dt).clamp(w, W - w);
    for b in blocks {
        if intersects(x, y, w, h, b) {
            if vx > 0. {
                x = b.x - w;
                wall = true
            } else if vx < 0. {
                x = b.x + b.w + w;
                wall = true
            }
        }
    }
    let old = y;
    y += vy * dt;
    let mut landed = false;
    let mut ceiling = false;
    for b in blocks {
        if x + w <= b.x || x - w >= b.x + b.w {
            continue;
        }
        let top = b.y + b.h;
        if vy <= 0. && old >= top - 0.01 && y <= top {
            y = top;
            landed = true;
        }
        if vy > 0. && old + h <= b.y + 0.01 && y + h >= b.y {
            y = b.y - h;
            ceiling = true;
        }
    }
    (x, y, landed, wall || ceiling)
}
impl Game {
    pub fn new(save: Option<Save>) -> Self {
        let saved = save.is_some();
        let checkpoint = save.unwrap_or_default();
        let mut g = Self {
            mode: Mode::Title,
            room: level::room(0),
            ix: 0,
            route: 0,
            forks: vec![],
            transit: 0.,
            target_route: 0,
            transit_loaded: false,
            wave: 0,
            wave_pause: 0.,
            relics: 0,
            bank: 0,
            starter: 0,
            best: 0,
            owned: 1,
            run_starter: 0,
            write_profile: false,
            switched: false,
            tether: false,
            dampen: 0.,
            thrust: 0.,
            p: Self::player((20., 16.), HP),
            enemies: vec![],
            bullets: vec![],
            sparks: vec![],
            drops: vec![],
            perks: 0,
            mods: [[None; 2]; WEAPON_COUNT],
            weapon: 0,
            clock: 0.,
            total: 0.,
            reward: vec![],
            cursor: 0,
            gate: false,
            muted: false,
            checkpoint,
            saved,
            entry: Save::default(),
            entry_hp: HP,
            exit_latch: false,
            write_save: false,
            cues: vec![],
            scrap: 0,
            deaths: 0,
            flash: 0.,
            shot_wait: 0.,
            sequence: 0,
            rng: 0x9fe5b123,
            rewarded: false,
            notice: ("", 0.),
        };
        g.load(0, HP);
        g
    }
    fn player(pos: (f32, f32), hp: i32) -> Player {
        Player {
            x: pos.0,
            y: pos.1,
            vx: 0.,
            vy: 0.,
            face: 1.,
            hp,
            inv: 0.2,
            ground: false,
            guard: false,
            air: false,
            coyote: 0.,
            buffer: 0.,
            dash: 0.,
            charge: 0.,
            pulse: false,
        }
    }
    pub fn import_profile(&mut self, p: Profile) {
        self.bank = p.bank;
        self.owned = p.owned;
        self.starter = p.starter;
        self.best = p.best;
    }
    pub fn profile(&self) -> Profile {
        Profile {
            bank: self.bank,
            owned: self.owned,
            starter: self.starter,
            best: self.best,
        }
    }
    pub fn armory(&self) -> Vec<(&'static str, &'static str, u32, bool)> {
        ARMORY
            .iter()
            .enumerate()
            .map(|(i, &(_, name, hint, cost))| (name, hint, cost, self.owned & (1 << i) != 0))
            .collect()
    }
    fn equip_blueprint(&mut self, i: usize) {
        let Some(&(_, _, _, cost)) = ARMORY.get(i) else {
            return;
        };
        if self.owned & (1 << i) == 0 {
            if self.bank < cost {
                return;
            };
            self.bank -= cost;
            self.owned |= 1 << i;
        }
        self.starter = i;
        self.write_profile = true;
        self.cues.push(Cue::Upgrade);
    }
    fn can_equip(&self, weapon: usize) -> bool {
        unlocked(weapon, self.ix) || weapon == ARMORY[self.run_starter].0
    }
    fn relic(&self, i: usize) -> bool {
        self.relics & (1 << i) != 0
    }
    pub fn perk(&self, p: Perk) -> bool {
        self.perks & p.flag() != 0
    }
    fn load(&mut self, ix: usize, hp: i32) {
        self.ix = ix;
        self.room = level::routed_room(ix, self.route);
        self.p = Self::player(self.room.spawn, hp);
        self.entry = Save {
            next: ix,
            mods: self.mods,
            perks: self.perks,
            weapon: self.weapon,
            relics: self.relics,
            starter: self.run_starter,
        };
        self.entry_hp = hp.max(2);
        self.exit_latch = false;
        self.p.guard = self.perk(Perk::Guard);
        self.tether = self.relic(6);
        self.wave = 0;
        self.wave_pause = 0.;
        self.switched = false;
        self.thrust = 0.;
        self.dampen = 0.;
        self.enemies = Self::spawn_enemies(&self.room.enemies, self.room.sector);
        self.bullets.clear();
        self.sparks.clear();
        self.drops.clear();
        self.reward.clear();
        self.gate = false;
        self.rewarded = false;
        self.clock = 0.;
        self.shot_wait = 0.;
        let name = WEAPONS
            .iter()
            .enumerate()
            .skip(1)
            .find(|(_, w)| w.unlock == ix)
            .map(|(_, w)| w.name)
            .unwrap_or("");
        self.notice = (name, if name.is_empty() { 0. } else { 2.8 });
    }
    fn spawn_enemies(spawns: &[Spawn], sector: usize) -> Vec<Enemy> {
        spawns
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let hp = match s.kind {
                    EnemyKind::Runner => 2,
                    EnemyKind::Hopper => 3,
                    EnemyKind::Turret => 3,
                    EnemyKind::Wasp => 2,
                    EnemyKind::Shield => 4,
                    EnemyKind::Boss => 20 + 4 * sector as i32,
                };
                Enemy {
                    kind: s.kind,
                    x: s.x,
                    y: s.y,
                    vx: 0.,
                    vy: 0.,
                    hp,
                    max_hp: hp,
                    tell: 0.,
                    flash: 0.,
                    face: -1.,
                    timer: 0.74 + (i % 4) as f32 * 0.19,
                    alive: true,
                    seed: i as f32 * 2.7,
                }
            })
            .collect()
    }
    fn reinforcements(&mut self) {
        self.wave = 1;
        self.wave_pause = 0.;
        self.bullets.clear();
        let p = self.p.x;
        let x = if p < 192. { 312. } else { 72. };
        // One aerial pair enters opposite the player, with a different lower flanker
        // later in the campaign. These use normal enemy health.
        let spawns = [
            Spawn {
                kind: EnemyKind::Wasp,
                x,
                y: 107.,
            },
            Spawn {
                kind: EnemyKind::Wasp,
                x: 384. - x,
                y: 129.,
            },
            Spawn {
                kind: if self.room.sector > 1 {
                    EnemyKind::Shield
                } else {
                    EnemyKind::Hopper
                },
                x,
                y: 154.,
            },
        ];
        self.enemies = Self::spawn_enemies(&spawns, self.room.sector);
        self.p.inv = self.p.inv.max(0.55);
        self.burst(x, 112., [254, 125, 108], 28);
        self.cues.push(Cue::Exit);
    }
    pub fn begin(&mut self, resume: bool) {
        let s = if resume {
            self.checkpoint.clone()
        } else {
            Save {
                weapon: ARMORY[self.starter].0,
                starter: self.starter,
                ..Save::default()
            }
        };
        self.mods = s.mods;
        self.perks = s.perks;
        self.relics = s.relics;
        self.run_starter = s.starter;
        self.weapon = s.weapon;
        self.route = 0;
        self.forks.clear();
        self.transit = 0.;

        if !resume {
            self.scrap = 0;
            self.deaths = 0;
            self.total = 0.;
        }
        self.load(s.next, HP);
        self.mode = Mode::Play;
        self.cursor = 0;
    }
    fn random(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng & 65535) as f32 / 65535.
    }
    fn burst(&mut self, x: f32, y: f32, color: [u8; 3], n: usize) {
        for _ in 0..n {
            if self.sparks.len() >= 420 {
                break;
            }
            let a = self.random() * std::f32::consts::TAU;
            let v = 24. + self.random() * 105.;
            let life = 0.16 + self.random() * 0.32;
            self.sparks.push(Spark {
                x,
                y,
                vx: a.cos() * v,
                vy: a.sin() * v + 18.,
                life,
                max: life,
                color,
                size: if v > 92. { 2 } else { 1 },
            });
        }
    }
    fn switch(&mut self, d: i8) {
        for _ in 0..WEAPONS.len() {
            self.weapon = (self.weapon as i32 + d as i32).rem_euclid(WEAPONS.len() as i32) as usize;
            if self.can_equip(self.weapon) {
                break;
            }
        }
        self.shot_wait = self.shot_wait.max(0.08);
        self.switched = true;
    }
    pub fn alive(&self) -> usize {
        self.enemies.iter().filter(|e| e.alive).count()
    }
    fn damage(&mut self, x: f32) {
        if self.p.inv > 0. || self.p.dash > 0. {
            return;
        }
        self.p.inv = 0.85;
        if self.relic(2) {
            self.dampen = 0.16;
            self.burst(self.p.x, self.p.y + 9., [111, 236, 237], 14);
        }
        if self.p.guard {
            self.p.guard = false;
            self.burst(self.p.x, self.p.y + 7., [97, 230, 225], 14);
        } else {
            self.p.hp -= 1;
            self.flash = 0.16;
            self.cues.push(Cue::Hit);
            self.burst(self.p.x, self.p.y + 7., [255, 92, 80], 11);
        }
        self.p.vx = if self.p.x < x { -95. } else { 95. };
        self.p.vy = 104.;
        if self.p.hp <= 0 {
            self.mode = Mode::Lost;
            self.deaths += 1;
            self.cursor = 0;
        }
    }
    fn reward_room(&mut self) {
        self.rewarded = true;
        self.reward.clear();
        self.bullets.retain(|b| !b.hostile);
        let boss = self.ix % SECTOR_LEN == SECTOR_LEN - 1;
        let depth = self.ix + 1;
        if depth > self.best {
            self.best = depth;
            let earned = u32::from(depth % 3 == 0 || depth == 1)
                + u32::from(self.route == 1)
                + if boss { 2 } else { 0 };
            self.bank = self.bank.saturating_add(earned).min(999);
            self.write_profile = true;
        }
        let pair = match self.ix % SECTOR_LEN {
            1 => Some([Perk::AirStep, Perk::DownPulse]),
            5 => Some([Perk::DashReload, Perk::Guard]),
            9 => Some([Perk::AirBrake, Perk::Magnet]),
            _ => None,
        };
        if let Some(pair) = pair {
            self.reward.extend(
                pair.into_iter()
                    .filter(|p| !self.perk(*p))
                    .map(Reward::Core)
                    .collect::<Vec<_>>(),
            );
        }
        if self.reward.len() < 2 {
            let w = (0..WEAPON_COUNT)
                .map(|n| (self.weapon + n) % WEAPON_COUNT)
                .find(|&w| self.can_equip(w) && self.mods[w].contains(&None))
                .unwrap_or(self.weapon);
            let slot = if self.mods[w][0].is_none() {
                0
            } else if self.mods[w][1].is_none() {
                1
            } else {
                self.ix % 2
            };
            for m in slot * 2..slot * 2 + 2 {
                if self.reward.len() < 2 {
                    self.reward.push(Reward::Chip {
                        weapon: w,
                        mod_index: m,
                    });
                }
            }
        }
        let relic = (0..RELICS.len())
            .map(|n| (self.ix + n) % RELICS.len())
            .find(|&n| !self.relic(n));
        if (self.route == 2 || boss)
            && let Some(n) = relic
        {
            self.reward.push(Reward::Relic(n));
        } else if self.p.hp < HP / 2 && self.ix > 1 {
            self.reward.push(Reward::Repair);
        }
        if boss {
            self.cues.push(Cue::Boss);
        }
        self.cursor = 0;
        self.mode = Mode::Reward;
    }
    fn request_exit(&mut self) {
        if self.ix + 1 == ROOM_COUNT {
            self.mode = Mode::Won;
            self.cursor = 0;
            self.cues.push(Cue::Boss);
            return;
        }
        self.forks = campaign::routes(self.ix + 1);
        if self.forks.len() == 1 {
            self.start_transit(0)
        } else {
            self.mode = Mode::Fork;
            self.cursor = 0;
        }
    }
    fn start_transit(&mut self, route: usize) {
        self.target_route = route;
        self.transit = 0.;
        self.transit_loaded = false;
        self.mode = Mode::Transit;
        self.cues.push(Cue::Exit);
    }
    fn tick_transit(&mut self, dt: f32) {
        self.transit = (self.transit + dt / 0.55).min(1.);
        if self.transit >= 0.5 && !self.transit_loaded {
            self.transit_loaded = true;
            let next = self.ix + 1;
            let sector = next % SECTOR_LEN == 0;
            self.route = self.target_route;
            if sector {
                self.checkpoint = Save {
                    next,
                    mods: self.mods,
                    perks: self.perks,
                    weapon: self.weapon,
                    relics: self.relics,
                    starter: self.run_starter,
                };
                self.saved = true;

                self.write_save = true;
            }
            self.load(next, if sector { HP } else { (self.p.hp + 1).min(HP) });
        }
        if self.transit >= 1. {
            self.mode = Mode::Play;
        }
    }
    pub fn step(&mut self, dt: f32, k: Keys) {
        let dt = dt.clamp(0., 1. / 30.);
        self.total += dt;
        self.cues.clear();
        self.flash = (self.flash - dt).max(0.);
        if k.mute {
            self.muted = !self.muted
        }
        let count = match self.mode {
            Mode::Title => 3,
            Mode::Pause | Mode::Lost => 2,
            Mode::Reward => self.reward.len(),
            Mode::Armory => ARMORY.len(),
            Mode::Fork => self.forks.len(),
            Mode::Transit => 0,
            Mode::Won => 1,
            Mode::Play => 0,
        };
        if count > 0 && k.menu != 0 {
            self.cursor = (self.cursor as i32 + k.menu as i32).rem_euclid(count as i32) as usize
        }
        let choose = k
            .select
            .filter(|n| *n < count)
            .or(k.accept.then_some(self.cursor));
        match self.mode {
            Mode::Title => {
                if let Some(i) = choose {
                    if i == 0 {
                        self.begin(false)
                    } else if i == 1 && self.saved {
                        self.begin(true)
                    } else if i == 2 {
                        self.mode = Mode::Armory;
                        self.cursor = self.starter;
                    }
                }
                return;
            }
            Mode::Armory => {
                if k.back {
                    self.mode = Mode::Title;
                    self.cursor = 2;
                } else if let Some(i) = choose {
                    self.equip_blueprint(i);
                }
                return;
            }
            Mode::Fork => {
                if k.back {
                    self.mode = Mode::Play;
                    self.exit_latch = true;
                } else if let Some(i) = choose
                    && let Some(&route) = self.forks.get(i)
                {
                    self.start_transit(route);
                }
                return;
            }
            Mode::Transit => {
                self.tick_transit(dt);
                return;
            }
            Mode::Pause => {
                if k.back || choose == Some(0) {
                    self.mode = Mode::Play
                } else if choose == Some(1) {
                    self.mode = Mode::Title;
                    self.cursor = 0;
                }
                return;
            }
            Mode::Lost => {
                if choose == Some(0) {
                    {
                        self.mods = self.entry.mods;
                        self.perks = self.entry.perks;
                        self.relics = self.entry.relics;
                        self.weapon = self.entry.weapon;
                        self.load(self.ix, self.entry_hp);
                        self.mode = Mode::Play;
                        self.cursor = 0;
                    }
                } else if choose == Some(1) || k.back {
                    self.mode = Mode::Title;
                    self.cursor = 0;
                }
                return;
            }
            Mode::Won => {
                if choose.is_some() || k.back {
                    self.mode = Mode::Title;
                    self.cursor = 0;
                }
                return;
            }
            Mode::Reward => {
                if let Some(i) = choose
                    && let Some(r) = self.reward.get(i).copied()
                {
                    match r {
                        Reward::Chip { weapon, mod_index } => {
                            self.mods[weapon][mod_index / 2] = Some(mod_index);
                            self.weapon = weapon;
                        }
                        Reward::Core(p) => self.perks |= p.flag(),
                        Reward::Relic(i) => self.relics |= 1 << i,
                        Reward::Repair => self.p.hp = HP,
                    }
                    self.mode = Mode::Play;
                    self.gate = true;
                    self.cues.push(Cue::Upgrade);
                    self.burst(self.p.x, self.p.y + 8., [255, 224, 91], 16);
                }
                return;
            }
            Mode::Play => {}
        }
        if k.back {
            self.mode = Mode::Pause;
            self.cursor = 0;
            return;
        }
        self.clock += dt;
        self.dampen = (self.dampen - dt).max(0.);
        self.thrust = (self.thrust - dt).max(0.);
        if self.wave_pause > 0. {
            self.wave_pause -= dt;
            if self.wave_pause <= 0. {
                self.reinforcements();
            }
        }
        self.notice.1 = (self.notice.1 - dt).max(0.);
        if k.next != 0 {
            self.switch(k.next)
        }
        self.update_player(dt, k);
        self.update_enemies(dt);
        self.update_bullets(dt);
        self.update_particles(dt);
        if self.mode != Mode::Play {
            return;
        }
        if self.alive() == 0 && !self.rewarded {
            if self.route == 1 && self.wave == 0 {
                if self.wave_pause <= 0. {
                    self.wave_pause = 0.58;
                    self.bullets.retain(|b| !b.hostile);
                }
            } else {
                self.reward_room();
            }
            return;
        }
        if !k.up && !k.accept {
            self.exit_latch = false;
        }
        if self.gate
            && !self.exit_latch
            && (self.p.x - self.room.exit.0).abs() < 18.
            && (self.p.y - self.room.exit.1).abs() < 22.
            && (k.up || k.accept)
        {
            self.request_exit();
        }
    }
    fn kick_spark(&mut self, dx: f32, dy: f32, oy: f32) {
        if self.bullets.len() > 230 {
            return;
        }
        let (x, y) = (self.p.x + dx.signum() * 7., self.p.y + oy);
        let v = Shot {
            vx: dx,
            vy: dy,
            gravity: 0.,
            ttl: 0.34,
            damage: 2,
            pierce: 0,
            bounce: 0,
            radius: 2.,
            blast: 0.,
            homing: 0.,
            mine: false,
            returning: false,
        };
        self.bullets.push(Bullet {
            x,
            y,
            ttl: v.ttl,
            v,
            hostile: false,
            trail: (x, y),
            last: None,
            weapon: self.weapon,
        });
    }
    fn update_player(&mut self, dt: f32, k: Keys) {
        const SPEED: f32 = 115.;
        let p = &mut self.p;
        p.inv = (p.inv - dt).max(0.);
        p.charge = (p.charge - dt).max(0.);
        p.coyote = if p.ground {
            0.09
        } else {
            (p.coyote - dt).max(0.)
        };
        p.buffer = if k.jump {
            0.12
        } else {
            (p.buffer - dt).max(0.)
        };
        if k.dir != 0 {
            p.face = k.dir as f32;
        }
        let dashing = p.dash > 0.;
        p.dash = (p.dash - dt).max(0.);
        let _ = p;
        if k.dash && self.p.charge <= 0. {
            self.p.charge = 0.65;
            self.p.dash = 0.15;
            self.p.pulse = k.down && self.perk(Perk::DownPulse) && !self.p.ground;
            self.p.vx = if self.p.pulse { 0. } else { self.p.face * 255. };
            self.p.vy = if self.p.pulse { -272. } else { 0. };
            self.cues.push(Cue::Dash);
            self.burst(self.p.x, self.p.y + 6., [81, 239, 231], 7);
            if self.perk(Perk::DashReload) {
                self.shot_wait = 0.;
            }
        }
        if self.p.buffer > 0.
            && (self.p.coyote > 0. || self.p.air && self.perk(Perk::AirStep))
            && self.p.dash <= 0.
        {
            if !self.p.ground && self.p.coyote <= 0. {
                self.p.air = false;
            }
            self.p.vy = 226.;
            self.p.coyote = 0.;
            self.p.buffer = 0.;
            self.p.ground = false;
            self.cues.push(Cue::Jump);
            if self.relic(0) {
                self.kick_spark(self.p.face * 157., -74., 4.);
            }
            self.burst(self.p.x, self.p.y + 2., [255, 202, 99], 5);
        }
        if self.p.dash <= 0. {
            let target = k.dir as f32 * SPEED;
            let accel = if self.p.ground { 930. } else { 680. };
            self.p.vx += (target - self.p.vx).clamp(-accel * dt, accel * dt);
            self.p.vy = (self.p.vy
                - if self.p.vy > 0. && !k.jump_hold {
                    730. * dt
                } else {
                    485. * dt
                })
            .max(-325.);
            if k.down && self.perk(Perk::AirBrake) && !self.p.ground {
                self.p.vy = self.p.vy.max(-54.);
            }
        }
        let prev_y = self.p.y;
        let (x, y, land, wall) = move_body(
            &self.room.platforms,
            (self.p.x, self.p.y),
            (self.p.vx, self.p.vy),
            6.,
            14.,
            dt,
        );
        self.p.x = x;
        self.p.y = y;
        self.p.ground = land;
        if land {
            self.p.vy = 0.;
            self.p.air = true;
            if self.p.pulse {
                self.p.pulse = false;
                self.p.dash = 0.;
                self.burst(x, y + 3., [119, 245, 237], 18);
                for e in &mut self.enemies {
                    if e.alive && (e.x - x).abs() < 46. && (e.y - y).abs() < 24. {
                        e.hp -= 3;
                        e.flash = 0.12;
                    }
                }
            }
        } else if wall && self.p.vy > 0. && (y - prev_y) < self.p.vy * dt * 0.75 {
            self.p.vy = 0.
        }
        if self
            .room
            .hazards
            .iter()
            .any(|b| intersects(x, y, 5., 12., b))
            || y < -8.
        {
            let could = self.p.inv <= 0.;
            self.p.dash = 0.;
            let tether = self.tether;
            if tether {
                self.tether = false;
                self.p.inv = self.p.inv.max(0.7);
                self.burst(x, y + 7., [119, 245, 237], 14);
            } else {
                self.damage(x + 10.);
            }
            if y < -8. || could || tether {
                self.p.x = self.room.spawn.0;
                self.p.y = self.room.spawn.1;
                self.p.vx = 0.;
                self.p.vy = 0.;
            }
        }
        if dashing && self.p.dash == 0. {
            self.p.pulse = false;
        }
        self.shot_wait = (self.shot_wait - dt).max(0.);
        if k.fire && self.shot_wait <= 0. && self.bullets.len() < 210 {
            let aim = if k.up && !k.down {
                (0., 1.)
            } else if k.down && !k.up {
                (0., -1.)
            } else {
                (self.p.face, 0.)
            };
            let weapon = self.weapon;
            let vv = arsenal::volley(weapon, self.mods[weapon], aim, self.sequence);
            if !vv.is_empty() {
                if self.switched && self.relic(4) {
                    self.kick_spark(self.p.face * 190., 69., 11.);
                }
                self.switched = false;
                if self.relic(5) && aim.1 < 0. && !self.p.ground && self.thrust <= 0. {
                    self.p.vy = (self.p.vy + 82.).max(40.).min(156.);
                    self.thrust = 0.25;
                    self.burst(self.p.x, self.p.y, [110, 235, 226], 7);
                }
                let x = self.p.x + aim.0 * 9.;
                let y = self.p.y + 9. + aim.1 * 6.;
                self.burst(x, y, WEAPONS[weapon].color, 3);
                self.bullets.extend(vv.into_iter().map(|v| Bullet {
                    x,
                    y,
                    ttl: v.ttl,
                    v,
                    hostile: false,
                    trail: (x, y),
                    last: None,
                    weapon,
                }));
                self.cues.push(Cue::Shot(weapon));
                self.sequence = self.sequence.wrapping_add(1);
            }
            self.shot_wait = arsenal::cooldown(weapon, self.mods[weapon]).max(0.04);
        }
    }
    fn update_enemies(&mut self, dt: f32) {
        let px = self.p.x;
        let py = self.p.y;
        let clock = self.clock;
        let sector = self.room.sector;
        let mut volleys = vec![];
        let mut touch: Option<f32> = None;
        for e in &mut self.enemies {
            if !e.alive || e.hp <= 0 {
                continue;
            }
            let dx = px - e.x;
            e.face = if dx >= 0. { 1. } else { -1. };
            e.flash = (e.flash - dt).max(0.);
            e.timer -= dt;
            let feet = e.y;
            let on =
                self.room.platforms.iter().any(|b| {
                    e.x + 5. > b.x && e.x - 5. < b.x + b.w && (e.y - b.y - b.h).abs() < 0.3
                });
            let can_walk = |dir: f32| {
                self.room.platforms.iter().any(|b| {
                    let sample = e.x + dir * (e.half() + 5.);
                    sample > b.x && sample < b.x + b.w && (e.y - b.y - b.h).abs() < 0.6
                })
            };
            use EnemyKind::*;
            match e.kind {
                Boss if sector % 2 == 1 => {
                    let target = 102. + (clock * (1.3 + sector as f32 * 0.18)).sin() * 22.;
                    e.vx = (dx * 0.72).clamp(-57., 57.);
                    e.vy = ((target - e.y) * 2.8).clamp(-51., 51.);
                    e.x = (e.x + e.vx * dt).clamp(20., W - 20.);
                    e.y += e.vy * dt;
                }
                Wasp => {
                    let twitch = (clock * 3.1 + e.seed).sin() * 13.;
                    e.vx = e.face * (34. + sector as f32 * 4.);
                    let target = (py + 27. + twitch).clamp(34., 164.);
                    e.vy = ((target - e.y) * 2.1).clamp(-64., 64.);
                    e.x = (e.x + e.vx * dt).clamp(10., W - 10.);
                    e.y += e.vy * dt;
                }
                Runner | Hopper | Shield | Turret | Boss => {
                    let speed = match e.kind {
                        Runner => 53.,
                        Hopper => 40.,
                        Shield => 30.,
                        Turret => 0.,
                        Boss => 34. + sector as f32 * 7.,
                        _ => 0.,
                    };
                    e.vx = if (dx.abs() < 3. || on && !can_walk(e.face)) && e.kind != Boss {
                        0.
                    } else {
                        speed * e.face
                    };
                    if e.kind == Hopper && on && e.timer < 0. {
                        e.vy = 164.;
                        e.timer = 0.82;
                        e.vx = e.face * 68.;
                    }
                    if e.kind == Boss && on && (sector % 2 == 1) && e.timer < 0.22 && e.timer > 0. {
                        e.vy = 168.;
                    }
                    e.vy = (e.vy - 470. * dt).max(-280.);
                    let (x, y, land, wall) = move_body(
                        &self.room.platforms,
                        (e.x, e.y),
                        (e.vx, e.vy),
                        e.half(),
                        e.height(),
                        dt,
                    );
                    e.x = x;
                    e.y = y;
                    if land || wall && e.vy > 0. {
                        e.vy = 0.;
                    }
                }
            };
            if matches!(e.kind, Turret | Wasp | Boss) {
                let span = if e.kind == Boss { 0.44 } else { 0.37 };
                e.tell = if e.timer < span {
                    1. - (e.timer / span).clamp(0., 1.)
                } else {
                    0.
                };
                if e.timer <= 0. && self.clock > 0.45 {
                    let boss = e.kind == Boss;
                    let desired = (py + 7. - e.y - e.height() * 0.65).atan2(px - e.x);
                    let spread = if boss { 1 + sector } else { 0 };
                    for i in 0..(2 * spread + 1) {
                        let a = desired + (i as f32 - spread as f32) * 0.16;
                        volleys.push((
                            e.x,
                            e.y + e.height() * 0.65,
                            a,
                            if boss {
                                101. + sector as f32 * 11.
                            } else {
                                81. + sector as f32 * 8.
                            },
                        ));
                    }
                    e.timer = if boss {
                        1.44 - sector as f32 * 0.10
                    } else if e.kind == Turret {
                        1.50
                    } else {
                        2.4
                    };
                }
            }
            if e.y < -14. {
                e.hp = 0;
            }
            if (e.x - px).abs() < e.half() + 5. && feet < py + 14. && feet + e.height() > py {
                touch = Some(e.x)
            }
        }
        for (x, y, a, s) in volleys {
            if self.bullets.len() >= 240 {
                break;
            }
            let v = Shot {
                vx: a.cos() * s,
                vy: a.sin() * s,
                gravity: 0.,
                ttl: 3.4,
                damage: 1,
                pierce: 0,
                bounce: 0,
                radius: 2.,
                blast: 0.,
                homing: 0.,
                mine: false,
                returning: false,
            };
            self.bullets.push(Bullet {
                x,
                y,
                ttl: v.ttl,
                v,
                hostile: true,
                trail: (x, y),
                last: None,
                weapon: 0,
            });
        }
        if let Some(x) = touch {
            self.damage(x)
        }
    }
    fn update_bullets(&mut self, dt: f32) {
        let mut pending = std::mem::take(&mut self.bullets);
        let mut hits = vec![];
        let mut fields = Vec::<(f32, f32, f32)>::new();
        let compass = self.relic(1);
        let suppress = self.relic(7);
        let mut caught = false;
        for mut b in pending.drain(..) {
            if b.hostile
                && self.dampen > 0.
                && (b.x - self.p.x).powi(2) + (b.y - self.p.y - 8.).powi(2) < 60. * 60.
            {
                continue;
            }

            let v = &mut b.v;
            b.ttl -= dt;
            if !b.hostile
                && v.homing > 0.
                && let Some(e) =
                    self.enemies
                        .iter()
                        .filter(|e| e.alive && e.hp > 0)
                        .min_by(|a, c| {
                            let dist = |e: &Enemy| (e.x - b.x).powi(2) + (e.y - b.y).powi(2);
                            dist(a).total_cmp(&dist(c))
                        })
            {
                let dx = e.x - b.x;
                let dy = e.y + e.height() * 0.55 - b.y;
                let norm = dx.hypot(dy).max(1.);
                let speed = v.vx.hypot(v.vy).max(100.);
                let s = (v.homing * dt / speed).clamp(0., 0.35);
                v.vx += (dx / norm * speed - v.vx) * s;
                v.vy += (dy / norm * speed - v.vy) * s;
            }
            if v.returning && b.ttl < v.ttl * 0.55 {
                let dx = self.p.x - b.x;
                let dy = self.p.y + 8. - b.y;
                let n = dx.hypot(dy).max(1.);
                v.vx += (dx / n * 192. - v.vx) * (7. * dt).min(1.);
                v.vy += (dy / n * 192. - v.vy) * (7. * dt).min(1.);
                if n < 10. {
                    caught = true;
                    continue;
                }
            }
            v.vy -= v.gravity * dt;
            let (oldx, oldy) = (b.x, b.y);
            b.trail = (oldx, oldy);
            b.x += v.vx * dt;
            b.y += v.vy * dt;
            let outside = b.x < 0. || b.x > W || b.y < 0. || b.y > H;
            let wall = self.room.platforms.iter().any(|a| within(b.x, b.y, a));
            let mut stop = outside;
            if wall && !b.hostile {
                if v.mine {
                    b.x = oldx;
                    b.y = oldy;
                    v.vx = 0.;
                    v.vy = 0.;
                    v.gravity = 0.;
                } else if v.returning && v.bounce == 0 && b.ttl > v.ttl * 0.55 {
                    v.vx *= -0.75;
                    v.vy *= -0.75;
                    b.ttl = v.ttl * 0.54;
                    b.x = oldx;
                    b.y = oldy;
                } else if v.bounce > 0 {
                    let side = self.room.platforms.iter().any(|a| within(b.x, oldy, a));
                    if side {
                        v.vx *= -0.86
                    } else {
                        v.vy *= -0.86
                    }
                    b.x = oldx;
                    b.y = oldy;
                    v.bounce -= 1;
                    if compass {
                        v.homing = v.homing.max(310.);
                    }
                } else {
                    stop = true;
                }
            } else if wall {
                stop = true;
            }
            if b.hostile {
                if (b.x - self.p.x).abs() < 6. + v.radius
                    && b.y + v.radius > self.p.y
                    && b.y - v.radius < self.p.y + 14.
                {
                    self.damage(oldx);
                    continue;
                }
            } else {
                for (i, e) in self.enemies.iter_mut().enumerate() {
                    if !e.alive || e.hp <= 0 || b.last == Some(i) {
                        continue;
                    }
                    let r = if v.mine { v.radius.max(9.) } else { v.radius };
                    // Sweep the short step, so fast coil rounds cannot skip thin targets.
                    let abx = b.x - oldx;
                    let aby = b.y - oldy;
                    let q = ((e.x - oldx) * abx + (e.y + e.height() * 0.55 - oldy) * aby)
                        / (abx * abx + aby * aby).max(0.001);
                    let x = oldx + abx * q.clamp(0., 1.);
                    let y = oldy + aby * q.clamp(0., 1.);
                    if (x - e.x).abs() < e.half() + r && y + r > e.y && y - r < e.y + e.height() {
                        let frontal = e.kind == EnemyKind::Shield && (x - e.x) * e.face >= 0.;
                        let punch = if frontal && v.blast <= 0. && v.pierce == 0 && r < 7. {
                            1
                        } else {
                            v.damage
                        };
                        e.hp -= punch;
                        e.flash = 0.12;
                        hits.push((
                            x,
                            y,
                            if punch > 0 {
                                WEAPONS[b.weapon].color
                            } else {
                                [120, 238, 238]
                            },
                            5,
                        ));
                        b.last = Some(i);
                        if v.pierce > 0 && punch > 0 {
                            v.pierce -= 1;
                        } else {
                            stop = true;
                        }
                        break;
                    }
                }
            }
            if b.ttl <= 0. {
                stop = true;
            }
            if stop && !b.hostile {
                if v.blast > 0. {
                    for e in &mut self.enemies {
                        let dx = e.x - b.x;
                        let dy = e.y + e.height() * 0.5 - b.y;
                        if e.alive && dx * dx + dy * dy < v.blast * v.blast {
                            e.hp -= v.damage.max(1);
                            e.flash = 0.14;
                        }
                    }
                    hits.push((b.x, b.y, WEAPONS[b.weapon].color, 16));
                    if suppress {
                        fields.push((b.x, b.y, v.blast));
                    }
                }
            } else if !stop {
                self.bullets.push(b);
            }
        }
        if caught && self.relic(3) {
            self.shot_wait = 0.;
            self.burst(self.p.x, self.p.y + 8., [119, 245, 237], 6);
        }
        let (px, py) = (self.p.x, self.p.y + 8.);
        let damp = self.dampen > 0.;
        self.bullets.retain(|b| {
            !b.hostile
                || !(damp && (b.x - px).powi(2) + (b.y - py).powi(2) < 60. * 60.
                    || fields
                        .iter()
                        .any(|&(x, y, r)| (b.x - x).powi(2) + (b.y - y).powi(2) < r * r))
        });
        let mut kills = vec![];
        for e in &mut self.enemies {
            if e.alive && e.hp <= 0 {
                e.alive = false;
                kills.push((e.x, e.y + 7., e.kind));
            }
        }
        for (x, y, color, n) in hits {
            self.burst(x, y, color, n);
        }
        for (x, y, kind) in kills {
            self.scrap += if kind == EnemyKind::Boss { 5 } else { 1 };
            self.cues.push(Cue::Pop);
            self.burst(
                x,
                y,
                [255, 151, 82],
                if kind == EnemyKind::Boss { 34 } else { 13 },
            );
            if kind == EnemyKind::Boss || self.scrap % 4 == 0 {
                self.drops.push(Drop {
                    x,
                    y,
                    vx: 27.,
                    vy: 54.,
                });
            }
        }
    }
    fn update_particles(&mut self, dt: f32) {
        self.sparks.retain_mut(|p| {
            p.life -= dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.vy -= 155. * dt;
            p.life > 0.
        });
        let attract = self.perk(Perk::Magnet);
        let (x, y) = (self.p.x, self.p.y + 7.);
        let mut collected = 0;
        self.drops.retain_mut(|p| {
            let dx = x - p.x;
            let dy = y - p.y;
            if dx.abs() < 10. && dy.abs() < 13. {
                collected += 1;
                return false;
            }
            if attract && dx * dx + dy * dy < 6600. {
                p.vx += dx * 9. * dt;
                p.vy += dy * 11. * dt;
            }
            p.vy -= 260. * dt;
            let (x, y, land, _) =
                move_body(&self.room.platforms, (p.x, p.y), (p.vx, p.vy), 3., 5., dt);
            p.x = x;
            p.y = y;
            if land {
                p.vy = 0.;
                p.vx *= 0.87;
            }
            y > -8.
        });
        if collected > 0 {
            self.p.hp = (self.p.hp + collected).min(HP);
            self.burst(x, y, [104, 251, 155], 7);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checkpoint_rejects_bad_slots_and_roundtrips() {
        let mut a = Save {
            next: 12,
            perks: 3,
            ..Save::default()
        };
        a.mods[0] = [Some(0), Some(3)];
        assert_eq!(Save::decode(&a.encode()).unwrap().mods[0], a.mods[0]);
        assert!(Save::decode(&a.encode().replace(" 0 3 ", " 2 3 ")).is_none());
        assert!(Save::decode(&a.encode().replace("v2 12 ", "v2 5 ")).is_none());
    }
    #[test]
    fn legacy_checkpoint_keeps_inventory_and_moves_to_expanded_sector() {
        let old = "sparkshaft-v1 12 3 2 0 2 -1 -1 1 3 -1 -1 -1 -1 -1 -1 -1 -1 -1 -1";
        let s = Save::decode(old).unwrap();
        assert_eq!(s.next, 24);
        assert_eq!(s.mods[0], [Some(0), Some(2)]);
        assert_eq!(s.mods[2], [Some(1), Some(3)]);
        assert_eq!(s.mods[11], [None, None]);
        assert_eq!(s.weapon, 2);
    }
    #[test]
    fn pressure_requires_second_wave_and_retry_keeps_route() {
        let mut g = Game::new(None);
        g.begin(false);
        g.route = 1;
        g.load(1, 4);
        for e in &mut g.enemies {
            e.hp = 0;
        }
        g.step(1. / 120., Keys::default());
        assert_eq!(g.mode, Mode::Play);
        assert!(g.wave_pause > 0.);
        for _ in 0..80 {
            g.step(1. / 120., Keys::default());
        }
        assert_eq!(g.wave, 1);
        assert!(g.alive() > 0);
        g.relics = 64;
        g.mode = Mode::Lost;
        g.step(
            1. / 120.,
            Keys {
                accept: true,
                ..Keys::default()
            },
        );
        assert_eq!(g.ix, 1);
        assert_eq!(g.route, 1);
        assert_eq!(g.wave, 0);
        assert_eq!(g.relics, 0);
        assert_eq!(g.p.hp, 4);
    }
    #[test]
    fn blueprint_unlock_spends_once_and_changes_starting_moveset() {
        let mut g = Game::new(None);
        g.bank = 6;
        g.equip_blueprint(2);
        assert_eq!(g.bank, 2);
        g.equip_blueprint(2);
        assert_eq!(g.bank, 2);
        g.begin(false);
        assert_eq!(g.weapon, 3);
        assert!(g.can_equip(3));
        g.switch(1);
        assert_eq!(g.weapon, 0);
        g.switch(-1);
        assert_eq!(g.weapon, 3);
    }
    #[test]
    fn keyboard_jump_reaches_checkpoint_and_dash_is_finite() {
        let mut g = Game::new(None);
        g.begin(false);
        for _ in 0..20 {
            g.step(1. / 120., Keys::default());
        }
        let y = g.p.y;
        g.step(
            1. / 120.,
            Keys {
                jump: true,
                jump_hold: true,
                ..Keys::default()
            },
        );
        for _ in 0..32 {
            g.step(
                1. / 120.,
                Keys {
                    jump_hold: true,
                    ..Keys::default()
                },
            );
        }
        assert!(g.p.y > y + 29.);
        g.step(
            1. / 120.,
            Keys {
                dash: true,
                ..Keys::default()
            },
        );
        assert!(g.p.dash > 0.);
        for _ in 0..30 {
            g.step(1. / 120., Keys::default());
        }
        assert_eq!(g.p.dash, 0.);
    }
    #[test]
    fn reward_chip_opens_gate_and_checkpoint_keeps_mods() {
        let mut g = Game::new(None);
        g.begin(false);
        g.load(SECTOR_LEN - 1, HP);
        for e in &mut g.enemies {
            e.hp = 0;
        }
        g.step(1. / 120., Keys::default());
        assert_eq!(g.mode, Mode::Reward);
        g.step(
            1. / 120.,
            Keys {
                select: Some(0),
                ..Keys::default()
            },
        );
        assert!(g.gate);
        assert_ne!(g.mods, [[None; 2]; WEAPON_COUNT]);
        g.p.x = g.room.exit.0;
        g.p.y = g.room.exit.1;
        g.step(
            1. / 120.,
            Keys {
                up: true,
                ..Keys::default()
            },
        );
        assert_eq!(g.mode, Mode::Transit);
        for _ in 0..70 {
            g.step(1. / 120., Keys::default());
        }
        assert_eq!(g.ix, SECTOR_LEN);
        assert!(g.write_save);
        assert_eq!(g.checkpoint.mods, g.mods);
    }
}
