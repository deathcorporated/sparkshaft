use crate::delve_forge::{FusedGun, Fusion, FusionError, Item};
// SPDX-License-Identifier: GPL-3.0-only
use crate::{
    delve_build::{Build, Stats},
    delve_layout::{Layout, ROOM_COUNT, Rect, room},
    gun_catalog::{GUNS, GunId, Motion, Ray},
};

#[path = "bestiary_fight.rs"]
mod bestiary_fight;

#[path = "ranged_treadwork.rs"]
pub mod ranged_treadwork;
#[path = "delve_magic.rs"]
mod delve_magic;
#[path = "extra_guardians.rs"]
pub mod extra_guardians;
#[path = "guardian_programs.rs"]
pub mod guardian_programs;
#[path = "guardian_trials.rs"]
pub mod guardian_trials;
#[path = "guardian_wave_b.rs"]
pub mod guardian_wave_b;
#[path = "guardian_wave_c.rs"]
pub mod guardian_wave_c;
#[path = "melee.rs"]
pub mod melee;
#[path = "supercraft_wave_a.rs"]
pub mod supercraft_wave_a;

#[path = "masterwork_c.rs"]
pub mod masterwork_c;
#[path = "masterwork_d.rs"]
pub mod masterwork_d;
#[path = "masterwork_e.rs"]
pub mod masterwork_e;
#[path = "masterwork_f.rs"]
pub mod masterwork_f;
#[path = "masterwork_g.rs"]
pub mod masterwork_g;
#[path = "masterwork_h.rs"]
pub mod masterwork_h;
#[path = "masterwork_i.rs"]
pub mod masterwork_i;
#[path = "masterwork_j.rs"]
pub mod masterwork_j;
#[path = "supercraft_wave_b.rs"]
pub mod supercraft_wave_b;

pub fn guardian(kind: u8) -> bool {
    kind == 4 || crate::bestiary_boss::boss(kind).is_some()
}

#[path = "arena_difficulty.rs"]
mod arena_difficulty;
#[path = "arena_props.rs"]
mod arena_props;
#[path = "bench_grid.rs"]
pub mod bench_grid;
#[path = "expedition_tools.rs"]
pub mod expedition_tools;
#[path = "feedback_flow.rs"]
mod feedback_flow;
#[path = "inventory_arena.rs"]
pub mod inventory_arena;
#[path = "mech.rs"]
pub mod mech;
#[path = "ranged_stormwork.rs"]
pub mod ranged_stormwork;
#[path = "ranged_rescue.rs"]
pub mod ranged_rescue;
#[path = "ranged_wave_a.rs"]
mod ranged_wave_a;
#[path = "ranged_wave_b.rs"]
pub mod ranged_wave_b;
#[path = "ranged_wave_c.rs"]
pub mod ranged_wave_c;
#[path = "ranged_wave_d.rs"]
pub mod ranged_wave_d;
#[path = "ranged_wave_e.rs"]
pub mod ranged_wave_e;
#[path = "ranged_wave_f.rs"]
pub mod ranged_wave_f;
#[path = "ranged_aux_runtime.rs"]
mod ranged_aux_runtime;
#[path = "delve_conduit.rs"]
mod delve_conduit;
#[path = "delve_conduit_next.rs"]
mod delve_conduit_next;
#[path = "delve_tech_rack.rs"]
mod delve_tech_rack;
#[path = "delve_guardrails.rs"]
mod delve_guardrails;
#[path = "delve_foundry_primer.rs"]
mod delve_foundry_primer;
#[path = "delve_apprentice.rs"]
mod delve_apprentice;
#[path = "ranged_wave_g.rs"]
pub mod ranged_wave_g;
#[path = "ranged_wave_h.rs"]
pub mod ranged_wave_h;
#[path = "ranged_wave_i.rs"]
pub mod ranged_wave_i;
#[path = "ranged_wave_j.rs"]
pub mod ranged_wave_j;
#[path = "ranged_wave_k.rs"]
pub mod ranged_wave_k;
#[path = "ranged_signal.rs"]
pub mod ranged_signal;
#[path = "ranged_threadwork.rs"]
pub mod ranged_threadwork;
#[path = "ranged_clearance.rs"]
pub mod ranged_clearance;
#[path = "ranged_wave_l.rs"]
pub mod ranged_wave_l;
#[path = "ranged_wave_m.rs"]
pub mod ranged_wave_m;
#[path = "ranged_wave_n.rs"]
pub mod ranged_wave_n;
#[path = "ranged_wave_o.rs"]
pub mod ranged_wave_o;
#[path = "ranged_wave_p.rs"]
pub mod ranged_wave_p;
#[path = "ranged_wave_q.rs"]
pub mod ranged_wave_q;
#[path = "ranged_wave_r.rs"]
pub mod ranged_wave_r;
#[path = "ranged_wave_s.rs"]
pub mod ranged_wave_s;
#[path = "side_contour.rs"]
pub mod side_contour;
#[path = "weapon_profiles.rs"]
pub mod weapon_profiles;
pub use arena_difficulty::Hazard;
pub use arena_props::{Prop, VENT, VENT_ACTIVE, VENT_HALF};
pub use feedback_flow::Door;

pub const HP: u8 = 6;
pub const MAX_SAVED_HP: u8 = 10;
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
const MAX_QUEUED_RAYS: usize = 80;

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
    pub melee_toggle: bool,
    /// Optional exact pointer offset, ignored whenever an aim key is down.
    pub pointer_aim: Option<(f32, f32)>,
    pub forge: bool,
    pub mech: bool,
    pub loot_scrap: bool,
    pub spell: Option<usize>,
    pub tool: bool,
    pub pair_cycle: bool,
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
fn physical_ballistics(m: Motion) -> bool {
    ranged_treadwork::controlled(m)
        || ranged_wave_b::controlled(m)
        || ranged_wave_c::controlled(m)
        || ranged_wave_d::controlled(m)
        || ranged_wave_e::controlled(m)
        || ranged_wave_f::controlled(m)
        || ranged_wave_g::controlled(m)
        || ranged_wave_h::controlled(m)
        || ranged_wave_i::controlled(m)
        || ranged_wave_j::controlled(m)
        || ranged_wave_k::controlled(m)
        || ranged_wave_l::controlled(m)
        || ranged_wave_m::controlled(m)
        || ranged_wave_n::controlled(m)
        || ranged_wave_o::controlled(m)
        || ranged_wave_p::controlled(m)
        || ranged_wave_q::controlled(m)
        || ranged_wave_r::controlled(m)
        || ranged_wave_s::controlled(m)
        || crate::ranged_aux_catalog::browser_tag(m).is_some()
        || ranged_stormwork::controlled(m)
        || ranged_rescue::controlled(m)
        || crate::ranged_spell_conduit::motion(m)
        || ranged_signal::controlled(m)
        || ranged_threadwork::controlled(m)
        || ranged_clearance::controlled(m)
        || crate::ranged_conduit_next::physical(m)
        || crate::ranged_tech_rack::native_motion(m)
        || crate::ranged_guardrails::physical(m)
        || crate::ranged_foundry_primer::physical(m)
        || crate::ranged_apprentice::physical(m)
}

impl Enemy {
    fn radius(&self) -> f32 {
        if guardian(self.kind) { 12. } else { 7. }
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
    motion: Motion,
    stats: Option<Stats>,
    origin: (f32, f32),
    speed: f32,
    elapsed: u16,
    heading: (f32, f32),
    pair: Option<weapon_profiles::Stamp>,
    wave_b_slot: Option<(u8, u16)>,
    tech_brake_slowed: bool,
    master_e: masterwork_e::ShotState,
    storm: ranged_stormwork::RayState,
    rescue_hook: bool,
    donor_impression: Option<(usize, GunId)>,
    apprentice_pair: Option<u32>,
    tread: ranged_treadwork::State,
    primary_trigger_owner: Option<(usize, GunId)>,
}

#[derive(Clone, Copy)]
struct QueuedRay {
    frames: u8,
    origin: (f32, f32),
    dir: (f32, f32),
    stats: Stats,
    frame: usize,
    motion: Motion,
    speed: f32,
    echo: bool,
    subshot: bool,
    charge: bool,
    pair: Option<weapon_profiles::Stamp>,
}

#[derive(Clone, Copy)]
struct Echo {
    frames: u8,
    dir: (f32, f32),
    gun: usize,
    stats: Stats,
}

pub struct Effect {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub ttl: u16,
    /// 0 spark, 1 pulse, 2 link, 3 dodge, 4 overload, 5 catch, 6 afterimage, 7 gravity.
    pub kind: u8,
}

#[derive(Clone, Copy)]
struct GravityField {
    x: f32,
    y: f32,
    ttl: u8,
}

/// The exact reward reserved by an opened but unclaimed case.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CaseReward {
    Spell(u16),
    Gun(GunId),
    Blueprint(usize),
    Coupler,
    Health(u8),
    Tokens(u16),
    Experience(u64),
}

pub struct Run {
    pub workshop_c: masterwork_c::Field,
    pub workshop_d: masterwork_d::State,
    pub workshop_e: masterwork_e::State,
    pub workshop_f: masterwork_f::State,
    pub workshop_g: masterwork_g::State,
    pub workshop_h: masterwork_h::State,
    pub workshop_i: masterwork_i::State,
    pub workshop_j: masterwork_j::State,
    pub wave_b: supercraft_wave_b::Combat,
    wave_b_hit_serial: u64,
    pub wave_a: supercraft_wave_a::WaveCombat,
    pub extra_guardians: extra_guardians::ExtraGuardians,
    pub guardian_trial: Option<guardian_trials::TrialState>,
    pub guardian_wave_b_trial: Option<guardian_wave_b::Encounter>,
    pub guardian_wave_c_trial: Option<guardian_wave_c::Encounter>,
    pub guardian_program: Option<guardian_programs::Encounter>,
    pub melee: melee::MeleeState,
    pub melee_loadout: Option<melee::MeleeId>,
    pub melee_secondary: Option<melee::MeleeId>,
    pub melee_active: bool,
    melee_second_selected: bool,
    battle_pairs: weapon_profiles::BattlePairs,
    ranged_b: ranged_wave_b::Kit,
    ranged_c: ranged_wave_c::Kit,
    ranged_d: ranged_wave_d::Kit,
    ranged_e: ranged_wave_e::Kit,
    ranged_f: ranged_wave_f::Kit,
    ranged_g: ranged_wave_g::Kit,
    aux_last_hp: u8,
    aux_gear: ranged_aux_runtime::AuxGear,
    ranged_h: ranged_wave_h::Kit,
    ranged_i: ranged_wave_i::Kit,
    ranged_j: ranged_wave_j::Kit,
    ranged_k: ranged_wave_k::Kit,
    ranged_signal: ranged_signal::Kit,
    threadwork: ranged_threadwork::Kit,
    clearance: ranged_clearance::Kit,
    ranged_l: ranged_wave_l::Kit,
    ranged_m: ranged_wave_m::Kit,
    ranged_n: ranged_wave_n::Kit,
    guardrails: delve_guardrails::State,
    primer_left: bool,
    ranged_o: ranged_wave_o::Kit,
    ranged_p: ranged_wave_p::Kit,
    ranged_q: ranged_wave_q::Kit,
    ranged_r: ranged_wave_r::Kit,
    ranged_s: ranged_wave_s::Kit,
    ranged_storm: ranged_stormwork::Kit,
    rescue: ranged_rescue::Station,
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
    pub difficulty: u8,
    pub run_seed: u64,
    pub special_room: u8,
    pub side_event: u8,
    pub contour: side_contour::Contour,
    pub mech: mech::Mech,
    pub mech_wave_cd: u16,
    expedition_tools: expedition_tools::Equipment,
    pub exit_menu: bool,
    pub case_taken: bool,
    pub pending_case: Option<CaseReward>,
    pub case_action: u8,
    pub field_notice: u8,
    pub spare_guns: [Option<GunId>; 4],
    pub spare_gun_meta: [Option<inventory_arena::ArenaStoredGun>; 4],
    /// Each physical equipped slot can own donor models independently. Legacy
    /// and untouched starter weapons fall back to their original shared table.
    pub equipped_gun_models: [Option<[GunId; 3]>; 2],
    pub field_crate_taken: bool,
    pub upgrade_kits: u8,
    pub props: Vec<Prop>,
    pub hazards: Vec<Hazard>,
    pub ui_hints: bool,
    pub show_target: bool,
    pub auto_aim: bool,
    pub aim_target: Option<usize>,
    spell_lock: Option<(usize, u8, f32)>,
    aim_manual: (f32, f32),
    pub enemies: Vec<Enemy>,
    pub shots: Vec<Shot>,
    pub effects: Vec<Effect>,
    pub build: Build,
    pub hero: crate::artifacts::Inventory,
    pub hero_guard_ready: bool,
    hero_switch_echo: bool,
    pub offers: [Option<usize>; 3],
    pub selected: usize,
    pub transit: u16,
    pub kills: u32,
    pub attack_count: u32,
    pub weapon: usize,
    pub gun_ids: [GunId; 3],
    pub masterguns: [u8; 3],
    pub master_built: u8,
    pub master_stock: crate::supercraft::MasterStock,
    pub master_menu: bool,
    pub master_sel: usize,
    pub atelier: bool,
    pub atelier_sel: usize,
    pub atelier_browser: crate::blueprint_browser::Browser,
    pub fusion: Fusion,
    pub bench_ui: bool,
    pub bench_cursor: usize,
    pub bench_draft: bench_grid::BenchDraft,
    pub bench_burst: u8,
    pub bench_notice: u8,
    pub craft_count: u32,
    pub recoil: u8,
    pub trail: [(f32, f32); 4],
    relic_spell_spark: bool,
    pub spells_unlocked: u8,
    pub spell_cooldown: [u16; 5],
    pub spellbook: Option<[Option<u16>; 5]>,
    pub magic_mastery: u8,
    magic: delve_magic::ActiveMagic,
    pub last_spell_reward: Option<usize>,
    pub synergies: u32,
    pub entry_hp: u8,
    pub contract: Option<usize>,
    pub trial: Option<usize>,
    pub endless_floor: usize,
    pub hub_dodge: u8,
    pub hub_medic: u8,
    pub next_route: u8,
    dodge_dir: (f32, f32),
    stamina_delay: u16,
    shot_cd: u16,
    echo: Option<Echo>,
    queued_rays: Vec<QueuedRay>,
    master_cd: [u8; 3],
    dodge_footprints: [Option<(f32, f32)>; 2],
    gravity: Option<GravityField>,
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
            difficulty: 1,
            run_seed: 0,
            special_room: 0,
            side_event: 255,
            melee: Default::default(),
            melee_loadout: None,
            melee_secondary: None,
            melee_active: false,
            melee_second_selected: false,
            battle_pairs: Default::default(),
            ranged_b: Default::default(),
            ranged_c: Default::default(),
            ranged_d: Default::default(),
            ranged_e: Default::default(),
            ranged_f: Default::default(),
            ranged_g: Default::default(),
            aux_last_hp: 0,
            aux_gear: Default::default(),
            ranged_h: Default::default(),
            ranged_i: Default::default(),
            ranged_j: Default::default(),
            ranged_k: Default::default(),
            ranged_signal: Default::default(),
            threadwork: Default::default(),
            clearance: Default::default(),
            ranged_l: Default::default(),
            ranged_m: Default::default(),
            ranged_n: Default::default(),
            guardrails: Default::default(),
            primer_left: false,
            ranged_o: Default::default(),
            ranged_p: Default::default(),
            ranged_q: Default::default(),
            ranged_r: Default::default(),
            ranged_s: Default::default(),
            ranged_storm: Default::default(),
            rescue: Default::default(),
            contour: Default::default(),
            mech: Default::default(),
            mech_wave_cd: 0,
            workshop_c: Default::default(),
            workshop_d: Default::default(),
            workshop_e: Default::default(),
            workshop_f: Default::default(),
            workshop_g: Default::default(),
            workshop_h: Default::default(),
            workshop_i: Default::default(),
            workshop_j: Default::default(),
            wave_b: Default::default(),
            wave_b_hit_serial: 0,
            wave_a: Default::default(),
            extra_guardians: Default::default(),
            guardian_trial: None,
            guardian_wave_b_trial: None,
            guardian_wave_c_trial: None,
            guardian_program: None,
            expedition_tools: Default::default(),
            exit_menu: false,
            case_taken: false,
            pending_case: None,
            case_action: 0,
            field_notice: 0,
            spare_guns: [None; 4],
            spare_gun_meta: [None; 4],
            equipped_gun_models: [None; 2],
            field_crate_taken: false,
            upgrade_kits: 0,
            props: Vec::new(),
            hazards: Vec::new(),
            ui_hints: true,
            show_target: true,
            auto_aim: false,
            aim_target: None,
            spell_lock: None,
            aim_manual: (0., -1.),
            enemies: vec![],
            shots: vec![],
            effects: vec![],
            build: Build::default(),
            hero: crate::artifacts::Inventory {
                owned: 0,
                worn: [None; 2],
                tiers: [0; 6],
            },
            hero_guard_ready: false,
            hero_switch_echo: false,
            offers: [None; 3],
            selected: 0,
            transit: 0,
            kills: 0,
            attack_count: 0,
            weapon: 0,
            gun_ids: [0, 1, 2],
            masterguns: [255; 3],
            master_built: 0,
            master_stock: Default::default(),
            master_menu: false,
            master_sel: 0,
            atelier: false,
            atelier_sel: 3,
            atelier_browser: Default::default(),
            fusion: Fusion::default(),
            bench_ui: false,
            bench_cursor: 0,
            bench_draft: Default::default(),
            bench_burst: 0,
            bench_notice: 0,
            craft_count: 0,
            recoil: 0,
            trail: [(192., 180.); 4],
            relic_spell_spark: false,
            spells_unlocked: 0,
            spell_cooldown: [0; 5],
            spellbook: None,
            magic_mastery: 0,
            magic: Default::default(),
            last_spell_reward: None,
            synergies: 0,
            entry_hp: HP,
            contract: None,
            trial: None,
            endless_floor: 0,
            hub_dodge: 0,
            hub_medic: 0,
            next_route: 0,
            dodge_dir: (0., -1.),
            stamina_delay: 0,
            shot_cd: 0,
            echo: None,
            queued_rays: Vec::new(),
            master_cd: [0; 3],
            dodge_footprints: [None; 2],
            gravity: None,
            paused: Mode::Fight,
        }
    }

    pub fn from_checkpoint(room: usize, route: u8, build: Build, hp: u8) -> Option<Self> {
        if room >= ROOM_COUNT || route > 2 || !(1..=MAX_SAVED_HP).contains(&hp) {
            return None;
        }
        let mut run = Self::new();
        run.build = build;
        run.hp = hp;
        run.enter(room, route);
        Some(run)
    }

    pub fn from_contract(index: usize) -> Option<Self> {
        let c = crate::town_contracts::CONTRACTS.get(index)?;
        let mut r = Self::new();
        r.contract = Some(index);
        r.hp = c.hp;
        r.spells_unlocked = c.spell_mask;
        r.enter_layout(0, 0, crate::town_contracts::layout(index)?);
        Some(r)
    }

    pub fn from_bestiary_test(layout: Layout) -> Self {
        let mut r = Self::new();
        r.enter_layout(0, 0, layout);
        r
    }

    pub fn from_trial(index: usize) -> Option<Self> {
        let layout = if index < crate::bestiary_boss::BOSSES.len() {
            crate::bestiary_boss::arena(index)?
        } else {
            crate::academy::arena(index - crate::bestiary_boss::BOSSES.len())?
        };
        let mut r = Self::from_bestiary_test(layout);
        r.trial = Some(index);
        Some(r)
    }

    pub fn from_endless() -> Self {
        let mut r = Self::new();
        for n in 1..=4 {
            if let Some(chip) = r.build.offers(n, 0)[0] {
                r.build.take(chip, n);
            }
        }
        r.spells_unlocked = 3;
        r.start_endless();
        r
    }

    pub fn start_endless(&mut self) {
        self.endless_floor = 1;
        self.contract = None;
        self.trial = None;
        self.guardian_trial = None;
        self.guardian_wave_b_trial = None;
        self.guardian_wave_c_trial = None;
        self.guardian_program = None;
        self.hp = self.max_hp();
        self.kills = 0;
        self.spell_cooldown = [0; 5];
        self.enter_layout(0, 0, crate::endless::floor(1, 0));
    }

    pub fn is_campaign(&self) -> bool {
        self.contract.is_none()
            && self.trial.is_none()
            && self.endless_floor == 0
            && self.guardian_trial.is_none()
            && self.guardian_wave_b_trial.is_none()
            && self.guardian_wave_c_trial.is_none()
            && self.guardian_program.is_none()
    }

    pub fn earned_depth(&self) -> usize {
        if self.endless_floor > 0 {
            self.endless_floor.saturating_add(ROOM_COUNT)
        } else {
            self.room + 1
        }
    }

    fn enter(&mut self, n: usize, route: u8) {
        let mut layout = room(n, route);
        crate::bestiary_waves::spice(&mut layout, n, route);
        self.enter_layout(n, route, layout);
    }

    fn enter_layout(&mut self, n: usize, route: u8, layout: Layout) {
        self.guardrail_clear(false);
        self.primer_left=false;
        self.room = n;
        if let mech::Mech::Parked { depth, .. } = self.mech
            && depth != self.earned_depth()
        {
            self.mech = mech::Mech::Spent;
        }
        let mut layout = self.feedback_layout(n, route, layout);
        arena_difficulty::scale_layout(&mut layout, self.difficulty, n + 1);
        self.props = arena_props::placement(&layout, n + 1);
        self.hazards.clear();
        self.drop_expedition_field();
        self.exit_menu = false;
        self.case_taken = false;
        self.pending_case = None;
        self.case_action = 0;
        self.field_notice = 0;
        self.field_crate_taken = false;
        self.layout = layout;
        self.route = if self.layout.boss || self.layout.rest && self.special_room == 0 {
            0
        } else {
            route
        };
        self.px = 192.;
        self.py = 180.;
        self.aim = (0., -1.);
        self.aim_manual = self.aim;
        self.wave_a_enter();
        self.wave_b_enter();
        self.workshop_d_enter();
        self.workshop_e_enter();
        self.workshop_f_enter();
        self.workshop_g_enter();
        self.workshop_h_enter();
        self.workshop_i_enter();
        self.workshop_j_enter();
        self.workshop_c_enter();
        self.extra_guardians = Default::default();
        self.melee = Default::default();
        self.pair_room();
        self.ranged_b = Default::default();
        self.ranged_c = Default::default();
        self.ranged_d = Default::default();
        self.ranged_e = Default::default();
        self.ranged_f = Default::default();
        self.ranged_g = Default::default();
        self.ranged_h = Default::default();
        self.ranged_i = Default::default();
        self.ranged_j = Default::default();
        self.ranged_k = Default::default();
        self.ranged_signal = Default::default();
        self.threadwork = Default::default();
        self.clearance = Default::default();
        self.ranged_l = Default::default();
        self.ranged_m = Default::default();
        self.ranged_n = Default::default();
        self.ranged_o = Default::default();
        self.ranged_p = Default::default();
        self.ranged_q = Default::default();
        self.ranged_r = Default::default();
        self.ranged_s = Default::default();
        self.storm_enter();
        self.aux_gear = Default::default();
        self.aux_last_hp = self.hp;
        self.rescue.set_entry((self.px, self.py));
        self.aim_target = None;
        self.spell_lock = None;
        self.dodge = 0;
        self.invuln = 0;
        self.shot_cd = 0;
        self.stamina = STAMINA;
        self.stamina_delay = 0;
        self.echo = None;
        self.magic = Default::default();
        self.queued_rays.clear();
        self.atelier = false;
        self.master_menu = false;
        self.master_cd = [0; 3];
        self.dodge_footprints = [None; 2];
        self.gravity = None;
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
                let hp = if let Some(spec) = crate::bestiary::mob(kind) {
                    spec.hp + zone
                } else if let Some(spec) = crate::bestiary_boss::boss(kind) {
                    spec.hp
                } else {
                    match kind {
                        0 | 1 => 2 + zone,
                        2 => 3 + zone,
                        3 => 4 + zone,
                        _ => 18 + zone * 8,
                    }
                };
                let hp = if self.is_campaign() || self.endless_floor > 0 {
                    arena_difficulty::scale_hp(hp, self.difficulty, n + 1)
                } else {
                    hp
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
            if !matches!(self.special_room, 1 | 3) {
                self.hp = self.max_hp();
                self.spell_cooldown = [0; 5];
            }
            self.mode = Mode::Fork;
            self.selected = 0;
        } else {
            self.mode = Mode::Fight;
        }
        self.entry_hp = self.hp;
        self.arm_hero_room();
    }

    pub fn max_hp(&self) -> u8 {
        HP.saturating_add(self.hero.bonuses().hp).min(MAX_SAVED_HP)
    }

    pub fn equip_hero(&mut self, inventory: crate::artifacts::Inventory) {
        self.hero = inventory;
        let cap = self.max_hp();
        if self.mode == Mode::Title || self.layout.rest {
            self.hp = cap;
            self.entry_hp = cap;
        } else {
            // Gate resumes keep injuries instead of healing on each launch.
            self.hp = self.hp.min(cap);
            self.entry_hp = self.entry_hp.min(cap);
        }
        self.arm_hero_room();
    }

    fn arm_hero_room(&mut self) {
        self.hero_guard_ready = self.hero.signature(0);
        self.hero_switch_echo = false;
        if !self.hero.signature(2) {
            return;
        }
        let (x, y) = (self.px, self.py);
        let closest = self
            .enemies
            .iter_mut()
            .filter(|e| e.hp > 0)
            .min_by(|a, b| dist2(a.x - x, a.y - y).total_cmp(&dist2(b.x - x, b.y - y)));
        if let Some(e) = closest {
            e.marked = e.marked.max(300);
            let (x, y) = (e.x, e.y);
            self.effect(x, y, 12., 23, 2);
        }
    }

    pub fn step(&mut self, i: Input) {
        self.tick = self.tick.wrapping_add(1);
        if self.step_guardian_program(i)
            || self.step_guardian_wave_c(i)
            || self.step_guardian_wave_b(i)
            || self.step_guardian_trial(i)
        {
            return;
        }
        match self.mode {
            Mode::Title => {
                if i.confirm {
                    self.enter(0, 0);
                }
            }
            Mode::Fight => {
                if i.escape {
                    self.aim_target = None;
                    self.spell_lock = None;
                    self.paused = Mode::Fight;
                    self.mode = Mode::Pause;
                    return;
                }
                self.fight(i);
                if self.hp == 0 {
                    self.mode = Mode::Dead;
                } else if self.enemies.iter().all(|e| e.hp <= 0) {
                    self.hazards.clear();
                    self.shots.clear();
                    self.echo = None;
                    self.queued_rays.clear();
                    if self.route == 1 && self.hero.signature(3) && self.hp < self.max_hp() {
                        self.hp += 1;
                        self.effect(self.px, self.py, 17., 22, 2);
                    }
                    if self.contract.is_some() || self.trial.is_some() {
                        self.mode = Mode::Won;
                        self.aim_target = None;
                        self.spell_lock = None;
                        return;
                    }
                    self.mech_offer();
                    let depth = self.room + 1;
                    let battles = depth - (depth + 6) / 12;
                    if self.hub_medic > 0 && battles % (7 - self.hub_medic.min(3) as usize) == 0 {
                        self.hp = (self.hp + 1).min(self.max_hp());
                    }
                    self.grant_spell();
                    self.grant_forge_relic();
                    if self.endless_floor > 0 && self.layout.boss {
                        self.hp = (self.hp + 2).min(self.max_hp());
                    }
                    if self.endless_floor == 0 && self.room + 1 == ROOM_COUNT {
                        self.mode = Mode::Won;
                    } else {
                        // Early on decisions come quickly, then rooms without a module
                        // teach the player to use the current build under different pressure.
                        let cleared = self.earned_depth();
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
                    && self.build.take(chip, self.earned_depth())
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
                if i.mech && self.run_seed != 0 && !i.escape && self.mech_interact() {
                    return;
                }
                if self.run_seed != 0 {
                    if i.escape {
                        self.paused = Mode::Fork;
                        self.mode = Mode::Pause;
                    } else {
                        if i.weapon_shift != 0 && !i.forge && !i.confirm && !i.loot_scrap {
                            self.shift_weapon();
                            self.melee_active = false;
                        }
                        self.field_step(i);
                    }
                    return;
                }
                if i.forge
                    && self.forge_available()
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
                    if self.endless_floor > 0 {
                        self.endless_floor = self.endless_floor.saturating_add(1);
                        let next = self.endless_floor;
                        self.enter_layout(
                            (next - 1) % ROOM_COUNT,
                            self.next_route,
                            crate::endless::floor(next, self.next_route),
                        );
                    } else {
                        self.enter(self.room + 1, self.next_route);
                    }
                }
            }
            Mode::Pause => {
                if i.escape || i.confirm {
                    self.mode = self.paused;
                }
            }
            Mode::Dead => {
                if i.confirm
                    && let Some(index) = self.contract
                    && let Some(r) = Self::from_contract(index)
                {
                    self.restore_special(r);
                } else if i.confirm
                    && let Some(n) = self.trial
                    && let Some(r) = Self::from_trial(n)
                {
                    self.restore_special(r);
                } else if i.confirm && self.endless_floor > 0 {
                    self.hp = self.entry_hp.clamp(3, self.max_hp());
                    self.enter_layout(
                        self.room,
                        self.route,
                        crate::endless::floor(self.endless_floor, self.route),
                    );
                } else if i.confirm {
                    self.hp = self.entry_hp.clamp(3, self.max_hp());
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
        if self.mode != Mode::Fight {
            self.aim_target = None;
            self.spell_lock = None;
        }
        if self.mode != Mode::Pause {
            self.effects.retain_mut(|fx| {
                fx.ttl = fx.ttl.saturating_sub(1);
                fx.ttl > 0
            });
        }
    }

    fn restart(&mut self) {
        let hero = std::mem::take(&mut self.hero);
        self.restore_special(Self::new());
        self.equip_hero(hero);
    }

    fn restore_special(&mut self, mut fresh: Run) {
        fresh.auto_aim = self.auto_aim;
        fresh.melee_loadout = self.melee_loadout;
        fresh.melee_secondary = self.melee_secondary;
        fresh.melee_active = self.melee_active;
        fresh.melee_second_selected = self.melee_second_selected;
        fresh.set_pair_unlocked(self.weapon_pair_unlocked());
        if let Some(pair) = self.selected_weapon_pair() {
            let _ = fresh.select_weapon_pair(pair);
        }
        if let Some(book) = self.spellbook {
            fresh.set_spellbook(book);
        }
        fresh.magic_mastery = self.magic_mastery.min(3);
        *self = fresh;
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
        self.is_campaign()
            && if self.run_seed != 0 {
                self.special_room == 2
            } else {
                Fusion::qualifies(self.room + 1, self.route == 1, self.layout.boss)
            }
    }

    pub fn active_gun_id(&self) -> usize {
        let chassis = self.weapon.min(2);
        let id = self.gun_ids[chassis] as usize;
        GUNS.get(id).map_or(chassis, |_| id)
    }

    pub fn active_gun(&self) -> Option<FusedGun> {
        self.fusion
            .slots
            .iter()
            .flatten()
            .copied()
            .find(|g| g.weapon.index() == self.weapon)
    }

    pub(crate) fn shift_weapon(&mut self) {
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
        if self.master_menu {
            self.master_step(i);
            return;
        }
        if self.atelier {
            self.atelier_step(i);
            return;
        }
        if i.forge || i.escape {
            self.bench_draft = Default::default();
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
        if self.run_seed != 0 {
            self.bench_grid_step(i);
            return;
        }
        if i.weapon_shift != 0 {
            self.shift_weapon();
        }
        if let Some(n) = i.select.filter(|n| *n < 7) {
            self.bench_cursor = n;
        } else if i.nav != 0 {
            self.bench_cursor = (self.bench_cursor as i8 + i.nav.signum()).rem_euclid(7) as usize;
        }
        if !i.confirm {
            return;
        }
        if self.bench_cursor == 5 {
            self.open_atelier();
            return;
        }
        if self.bench_cursor == 6 {
            self.master_menu = true;
            self.master_sel = 0;
            self.bench_notice = 0;
            return;
        }
        let slot = self
            .fusion
            .slots
            .iter()
            .position(|g| g.is_some_and(|g| g.weapon.index() == self.weapon))
            .unwrap_or(0);
        let result = match self.bench_cursor {
            0 => {
                use bench_grid::{BenchSocket, BenchSource};
                self.bench_draft = Default::default();
                let result = self.bench_transfer(BenchSource::Equipped(slot), BenchSocket::Base)
                    .and_then(|_| self.bench_transfer(BenchSource::Equipped(1 - slot), BenchSocket::Donor))
                    .and_then(|_| self.bench_commit());
                self.bench_draft = Default::default();
                self.bench_notice = if result.is_ok() { 1 } else { 3 };
                return;
            }
            1 => self.fusion.fuse_relic(slot, Item::RingEtching),
            2 => self.fusion.fuse_relic(slot, Item::MarkSeal),
            3 => self.fusion.fuse_relic(slot, Item::SpellSpark),
            _ => {
                let free = self.fusion.slots.iter().position(Option::is_none);
                let result = if let Some(empty) = free {
                    self.fusion.claim_reserve(empty)
                } else {
                    self.fusion.swap_plain_reserve(slot)
                };
                self.bench_notice = if result.is_ok() {
                    self.equipped_gun_models[free.unwrap_or(slot)] = None;
                    if free.is_none()
                        && let Some(g) = self.fusion.slots[slot]
                    {
                        self.weapon = g.weapon.index();
                    }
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
        if self.spellbook.is_some() {
            return;
        }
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
        if self.spellbook.is_some() {
            self.book_cast(slot, s);
            return;
        }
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
                for e in &mut self.enemies {
                    let d = dist2(e.x - x, e.y - y);
                    if e.hp <= 0
                        || d > 128. * 128.
                        || !line_clear(&self.layout.cover, (x, y), (e.x, e.y))
                    {
                        continue;
                    }
                    e.marked = e.marked.max(160);
                }
                let mut beam = s;
                beam.pierce = beam.pierce.saturating_add(2);
                self.friendly(x, y, self.aim, beam, false, false, 2);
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
                self.hp = (self.hp + 1).min(self.max_hp());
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

    fn mastergot(&mut self, s: Stats) {
        let id = self.masterguns.get(self.weapon).copied().unwrap_or(255) as usize;
        if id >= 3 || self.master_cd[id] != 0 {
            return;
        }
        let (x, y) = (self.px, self.py);
        match id {
            0 => {
                let mut catches = Vec::with_capacity(8);
                self.shots.retain(|p| {
                    let catch = p.hostile
                        && catches.len() < 8
                        && dist2(p.x - x, p.y - y) <= 64. * 64.
                        && line_clear(&self.layout.cover, (x, y), (p.x, p.y));
                    if catch {
                        catches.push((p.x, p.y));
                    }
                    !catch
                });
                if catches.is_empty() {
                    return;
                }
                for (u, v) in catches {
                    let direction = unit(u - x, v - y);
                    self.emit_ray(QueuedRay {
                        frames: 0,
                        origin: (u, v),
                        dir: if direction == (0., 0.) {
                            self.aim
                        } else {
                            direction
                        },
                        stats: s,
                        frame: self.weapon,
                        motion: Motion::Seek,
                        speed: 5.7,
                        subshot: true,
                        echo: false,
                        charge: false,
                        pair: None,
                    });
                    self.effect(u, v, 10., 20, 5);
                }
                self.effect(x, y, 64., 22, 5);
                self.master_cd[0] = 46;
            }
            1 => {
                let marks = std::mem::take(&mut self.dodge_footprints);
                let mut done = 0;
                for mark in marks.into_iter().flatten() {
                    if dist2(x - mark.0, y - mark.1) < 8. * 8. {
                        continue;
                    }
                    for a in [-0.20, 0., 0.20] {
                        self.emit_ray(QueuedRay {
                            frames: 0,
                            origin: mark,
                            dir: rotate(self.aim, a),
                            stats: s,
                            frame: self.weapon,
                            motion: Motion::Ghost,
                            speed: 5.25,
                            subshot: true,
                            echo: true,
                            charge: false,
                            pair: None,
                        });
                    }
                    self.effect(mark.0, mark.1, 14., 27, 6);
                    done += 1;
                }
                if done == 0 {
                    return;
                }
                self.master_cd[1] = 27;
            }
            _ => {
                let mut origin = (x, y);
                // Stop positioning at the first piece of solid terrain.
                for k in 1..=16 {
                    let n = k as f32 * 4.;
                    let probe = (x + self.aim.0 * n, y + self.aim.1 * n);
                    if blocked(&self.layout.cover, probe.0, probe.1, 3.) {
                        break;
                    }
                    origin = probe;
                }
                self.gravity = Some(GravityField {
                    x: origin.0,
                    y: origin.1,
                    ttl: 81,
                });
                self.effect(origin.0, origin.1, 52., 14, 7);
                self.master_cd[2] = 135;
            }
        }
        self.synergies = self.synergies.saturating_add(1);
    }

    fn gravity_step(&mut self) {
        let Some(mut g) = self.gravity.take() else {
            return;
        };
        let now = g.ttl;
        g.ttl = g.ttl.saturating_sub(1);
        if g.ttl > 0 {
            self.gravity = Some(g);
        }
        let near = (g.x, g.y);
        for e in &mut self.enemies {
            if e.hp <= 0
                || dist2(e.x - g.x, e.y - g.y) > 66. * 66.
                || !line_clear(&self.layout.cover, (e.x, e.y), near)
            {
                continue;
            }
            let delta = unit(g.x - e.x, g.y - e.y);
            let r = e.radius();
            let speed = if guardian(e.kind) { 0.30 } else { 1.10 };
            if dist2(e.x - g.x, e.y - g.y) > speed * speed {
                move_body(
                    &self.layout.cover,
                    &mut e.x,
                    &mut e.y,
                    delta.0 * speed,
                    delta.1 * speed,
                    r,
                );
            }
        }
        let mut removed = 0;
        self.shots.retain_mut(|p| {
            if !p.hostile
                || dist2(p.x - g.x, p.y - g.y) > 55. * 55.
                || !line_clear(&self.layout.cover, (p.x, p.y), near)
            {
                return true;
            }
            if removed < 3 && dist2(p.x - g.x, p.y - g.y) < 23. * 23. {
                removed += 1;
                return false;
            }
            let delta = unit(g.x - p.x, g.y - p.y);
            p.vx = (p.vx * 0.9 + delta.0 * 0.29).clamp(-4., 4.);
            p.vy = (p.vy * 0.9 + delta.1 * 0.29).clamp(-4., 4.);
            true
        });
        if now % 9 == 0 {
            self.effect(g.x, g.y, 52., 12, 7);
        }
        if now % 18 == 0 {
            self.area(g.x, g.y, 23., 1, None);
        }
    }

    pub(super) fn spell_assist_reach(&self, slot: usize) -> f32 {
        if self.spell_cooldown.get(slot) != Some(&0)
            || !self
                .spell_cost(slot)
                .is_some_and(|cost| self.stamina >= cost)
        {
            return 0.;
        }
        if let Some(book) = self.spellbook {
            if let Some(s) = book
                .get(slot)
                .copied()
                .flatten()
                .and_then(crate::magic_catalog::spell)
            {
                use crate::magic_catalog::Effect::*;
                let directed = |f| {
                    matches!(
                        f,
                        Burst | Burn | Chill | Freeze | Drain | Mark | Pull | Echo
                    )
                };
                if matches!(s.primary, Echo) || matches!(s.secondary, Echo) {
                    return 155.;
                }
                if directed(s.primary) || directed(s.secondary) {
                    let r = s.radius * if self.magic_mastery >= 2 { 1.15 } else { 1. };
                    return r.clamp(16., 105.) + (r * 0.095).clamp(2.5, 6.) * 12.;
                }
            }
        } else {
            return match slot {
                1 => 128.,
                2 => 135.,
                3 => 109.,
                _ => 0.,
            };
        }
        0.
    }

    /// The heavy mining frame keeps its existing weapons and shockwave.
    pub fn selected_melee(&self) -> Option<melee::MeleeId> {
        self.active_melee_tool()
    }

    fn assist_reach(&self, i: Input) -> f32 {
        if let Some(slot) = i.spell {
            let reach = self.spell_assist_reach(slot);
            if reach > 0.
                && (0..self.enemies.len()).any(|n| self.assist_distance(n, reach).is_some())
            {
                return reach;
            }
        }
        if i.fire {
            if let Some(id) = self.active_melee_tool() {
                id.spec().outer + if id == melee::MeleeId::Ram { 17. } else { 0. }
            } else if self.weapon == 1 {
                149.
            } else {
                218.
            }
        } else {
            0.
        }
    }

    fn assist_distance(&self, n: usize, reach: f32) -> Option<f32> {
        let e = self.enemies.get(n)?;
        if e.hp <= 0 {
            return None;
        }
        let d = dist2(e.x - self.px, e.y - self.py);
        (d > 0.01 && d <= reach * reach && self.workshop_h_visible((self.px, self.py), (e.x, e.y)))
            .then_some(d)
    }

    pub fn display_aim_target(&self) -> Option<usize> {
        if !self.auto_aim {
            return None;
        }
        self.aim_target.or_else(|| {
            let (n, _, reach) = self.spell_lock?;
            self.assist_distance(n, reach).map(|_| n)
        })
    }

    fn aim_assist_step(&mut self, i: Input, pointing: (f32, f32)) -> f32 {
        if !self.auto_aim || pointing != (0., 0.) {
            self.aim_target = None;
            return 0.;
        }
        let reach = self.assist_reach(i);
        if reach <= 0. {
            self.aim_target = None;
            return 0.;
        }
        let nearest = (0..self.enemies.len())
            .filter_map(|n| self.assist_distance(n, reach).map(|d| (n, d)))
            .min_by(|a, b| a.1.total_cmp(&b.1));
        self.aim_target = nearest.map(|(best, d)| {
            self.aim_target
                .filter(|&old| {
                    self.assist_distance(old, reach)
                        .is_some_and(|old_d| old_d <= d * 1.44)
                })
                .unwrap_or(best)
        });
        if let Some(n) = self.aim_target {
            let e = &self.enemies[n];
            self.aim = unit(e.x - self.px, e.y - self.py);
        }
        reach
    }

    fn fight(&mut self, mut i: Input) {
        self.guardrail_transfer_input(&mut i);
        let used_fixture_tool = self.workshop_f_interact(i);
        let used_h = self.workshop_h_step(i);
        if i.forge && !used_fixture_tool && !used_h && !self.wave_k_ride(i) {
            self.toggle_vent();
        }
        self.pair_tick();
        if i.pair_cycle {
            let _ = self.cycle_weapon_pair();
        }
        if i.melee_toggle
            && !self.mech.mounted()
            && (self.melee_loadout.is_some() || self.melee_secondary.is_some())
        {
            self.melee_active = !self.melee_active;
        }
        use crate::delve_build::Effect as Mod;
        if i.weapon_shift != 0
            && self.melee_active
            && !self.mech.mounted()
            && self.melee_loadout.is_some()
            && self.melee_secondary.is_some()
        {
            self.melee_second_selected = !self.melee_second_selected;
        } else if i.weapon_shift != 0 {
            if !self.mech.mounted() {
                self.melee_active = false;
            }
            let from = self.weapon;
            let donor = self.active_gun();
            let prior_profile = self.active_gun_id();
            self.shift_weapon();
            self.threadwork_swapped(prior_profile);
            if self.weapon != from {
                self.wave_i_draw(from);
                self.wave_k_draw(donor);
            }
            if self.weapon != from && self.hero.signature(5) {
                self.hero_switch_echo = true;
                self.wave_o_arm_echo();
            }
        }
        self.recoil = self.recoil.saturating_sub(1);
        for c in &mut self.master_cd {
            *c = c.saturating_sub(1);
        }
        self.trail.rotate_right(1);
        self.trail[0] = (self.px, self.py);
        let mut s = self.build.stats();
        let passive = self.hero.bonuses();
        self.advance_magic();
        self.wave_a_tick();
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
        self.wave_c_tick(movement);
        self.wave_d_tick();
        self.wave_e_tick(i);
        self.wave_f_tick();
        self.wave_g_tick();
        self.wave_i_tick();
        self.wave_k_tick();
        self.wave_m_tick();
        self.wave_n_tick(i.fire);
        self.wave_o_tick();
        self.wave_p_tick();
        let mut pointing = unit(i.ax.signum() as f32, i.ay.signum() as f32);
        if pointing == (0., 0.)
            && let Some((x, y)) = i.pointer_aim
            && x.is_finite()
            && y.is_finite()
            && x.hypot(y) > 1.0
        {
            pointing = unit(x, y);
        }
        if pointing != (0., 0.) {
            self.aim_manual = pointing;
        } else if movement != (0., 0.) && (!i.fire || self.auto_aim) {
            self.aim_manual = movement;
        }
        // Capture natural facing before computing the assistance vector. In
        // particular a stationary dodge never lunges toward a locked enemy.
        self.aim = self.aim_manual;
        self.wave_h_tick(pointing);
        self.wave_j_tick(pointing);
        self.wave_l_tick(pointing);
        self.storm_tick();

        self.invuln = self.invuln.saturating_sub(1);
        let was_dodging = self.dodge > 0;
        self.dodge = self.dodge.saturating_sub(1);
        if self.dodge == 0 && (i.dx != 0 || i.dy != 0) {
            self.wave_b_observe_retreat();
        }
        self.stamina_delay = self.stamina_delay.saturating_sub(1);
        let previous_shot_cd = self.shot_cd;
        self.shot_cd = self.shot_cd.saturating_sub(1);
        self.wave_o_reload_edge(previous_shot_cd, pointing);
        self.mech_wave_cd = self.mech_wave_cd.saturating_sub(1);
        if i.dodge && self.mech.mounted() && self.mech_wave_cd == 0 && self.stamina >= 32. {
            self.mech_wave();
        }
        let dash_cost = if self.magic.long_dash > 0 { 24. } else { 35. };
        if self.dodge == 0
            && i.dodge
            && !self.mech.mounted()
            && self.stamina >= dash_cost
            && self.stamina_delay <= 18
        {
            self.wave_b_event(supercraft_wave_b::Event::SafeRecovery);
            self.wave_b_observe_retreat();
            self.dodge_footprints = [Some((self.px, self.py)), None];
            self.dodge =
                11 + u16::from(s.level(Mod::Phase)) + if self.magic.long_dash > 0 { 4 } else { 0 };
            self.stamina -= dash_cost;
            self.magic.long_dash = 0;
            self.stamina_delay = 42;
            self.dodge_dir = if movement == (0., 0.) {
                self.wave_c_dock_direction().unwrap_or(self.aim)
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
            if self.hero.signature(1) {
                let origin = (self.px, self.py);
                let before = self.shots.len();
                self.shots.retain(|p| {
                    !p.hostile
                        || dist2(p.x - origin.0, p.y - origin.1) > 42. * 42.
                        || !line_clear(&self.layout.cover, origin, (p.x, p.y))
                });
                if self.shots.len() < before {
                    self.wave_o_sweep_charge();
                    self.effect(origin.0, origin.1, 42., 16, 5);
                }
            }
            if s.phase && s.pulse {
                self.shots
                    .retain(|p| !p.hostile || dist2(p.x - self.px, p.y - self.py) > 40. * 40.);
                self.synergies += 1;
            }
        } else if self.stamina_delay == 0 {
            self.stamina =
                (self.stamina + 0.9 + self.hub_dodge.min(3) as f32 * 0.15 + passive.regen)
                    .min(STAMINA);
        }
        self.workshop_c_input(i, movement, pointing);
        self.workshop_d_step(i);
        self.workshop_e_step(i);
        self.workshop_g_step(i);
        self.workshop_i_step(i);
        self.workshop_j_step(i);
        let haste = if self.magic.haste > 0 { 0.62 } else { 0. };
        let (direction, speed) = if self.dodge > 0 {
            self.wave_c_dash_motion(4.65)
        } else if i.fire {
            (movement, 1.48 + passive.speed + haste)
        } else {
            (movement, 1.95 + passive.speed + haste)
        };
        let (direction, speed) = self.workshop_c_travel(movement, direction, speed);
        let speed = if self.mech.mounted() {
            speed * 0.89
        } else {
            speed
        };
        let before_motion = (self.px, self.py);
        let start_walk = (self.px, self.py);
        move_body(
            &self.layout.cover,
            &mut self.px,
            &mut self.py,
            direction.0 * speed,
            direction.1 * speed,
            PLAYER_R,
        );
        self.wave_f_dash_crossover(before_motion);
        self.wave_j_slide(before_motion, (direction.0 * speed, direction.1 * speed));
        self.wave_n_brake(before_motion);
        self.wave_h_retrieve();
        self.wave_i_movement(before_motion);
        self.wave_k_move(before_motion);
        self.wave_o_pickup();
        self.wave_q_follow(pointing);
        self.wave_r_step(before_motion);

        self.workshop_f_after_motion(start_walk, i.dx != 0 || i.dy != 0);
        if i.dx != 0 || i.dy != 0 {
            self.workshop_e_walk(start_walk);
        }
        self.workshop_i_walk(start_walk, i.dx != 0 || i.dy != 0);
        if was_dodging && self.dodge == 0 {
            self.wave_b_event(supercraft_wave_b::Event::DodgeEnded);
        }
        self.workshop_b_tick();
        if self.dodge == 5
            && self.dodge_footprints[0]
                .is_some_and(|(x, y)| dist2(self.px - x, self.py - y) >= 11. * 11.)
        {
            self.dodge_footprints[1] = Some((self.px, self.py));
        }

        self.spell_lock = if !self.auto_aim || pointing != (0., 0.) {
            None
        } else {
            self.spell_lock
                .and_then(|(n, ticks, reach)| (ticks > 1).then(|| (n, ticks - 1, reach)))
        };
        let assist_reach = self.aim_assist_step(i, pointing);

        if let Some(slot) = i.spell {
            let old = self.spell_cooldown.get(slot).copied();
            let refund = self
                .spell_cost(slot)
                .map_or(0., |cost| (cost * 0.55).min(12.));
            let spell_reach = self.spell_assist_reach(slot);
            let spell_target = self
                .aim_target
                .filter(|&n| spell_reach > 0. && self.assist_distance(n, spell_reach).is_some());
            let weapon_aim = self.aim;
            if spell_target.is_none() {
                self.aim = self.aim_manual;
            }
            let used_aim = self.aim;
            self.cast(slot, s);
            self.aim = weapon_aim;
            if old == Some(0) && self.spell_cooldown.get(slot).is_some_and(|c| *c > 0) {
                self.wave_e_remember_spell(used_aim);
                self.wave_i_spell_trade(slot, spell_reach > 0.);
                self.wave_n_school_cast(slot);
                if let Some(n) = spell_target {
                    self.spell_lock = Some((n, 12, spell_reach));
                }
                if relics & 4 != 0 {
                    self.relic_spell_spark = true;
                }
                if self.hero.signature(4) {
                    self.stamina = (self.stamina + refund).min(STAMINA);
                    self.effect(self.px, self.py, 13., 15, 2);
                }
            }
        }
        let melee = self.melee_frame(self.active_melee_tool(), i);
        self.wave_b_tick(i, melee);
        let gun_id = self.active_gun_id();
        self.aux_gear_input(gun_id, i, melee, pointing);
        self.rescue_model_track(gun_id);
        let tether = self.wave_i_anchor_press(gun_id, i, melee);
        let queued_dodge = self.wave_g_fire(gun_id, i.fire, melee);
        let ordinary_fire = self.wave_f_fire(gun_id, i.fire, melee) || queued_dodge.is_some();
        let guardrail = self.guardrail_request(gun_id, i, melee);
        let fire = guardrail.map_or(ordinary_fire, |g| g.0);
        let rescue_ready = self.rescue_can_fire(gun_id, i.fire && !melee && self.dodge == 0, self.aim);
        if !melee
            && !tether
            && fire
            && self.shot_cd == 0
            && self.dodge == 0
            && self.wave_b_can_fire(gun_id)
            && self.wave_c_can_fire(gun_id)
            && self.wave_d_can_fire(gun_id)
            && self.wave_h_can_fire(gun_id)
            && self.wave_j_can_fire(gun_id)
            && self.wave_k_can_fire(gun_id)
            && self.wave_l_can_fire(gun_id)
            && self.wave_n_can_fire(gun_id)
            && self.wave_p_can_fire(gun_id)
            && rescue_ready
        {
            self.attack_count = self.attack_count.saturating_add(1);
            let first_shot = self.shots.len();
            if !self.wave_b_signal(gun_id) {
                let aim = guardrail.and_then(|g|g.1).or(queued_dodge)
                    .or_else(|| self.wave_f_release_aim(gun_id))
                    .or_else(|| self.wave_j_parry_aim(gun_id))
                    .or_else(|| self.wave_m_guard_aim(gun_id))
                    .unwrap_or(self.aim);
                let old_shots = self.shots.len();
                self.shoot(aim, s, false, gun_id);
                if self.shots.len() > old_shots {
                    if crate::ranged_apprentice::relative(gun_id)==Some(2) {
                        self.apprentice_set_twin(old_shots);
                    }
                    for ray in &mut self.shots[old_shots..] {
                        if !ray.hostile && !ray.subshot
                            && (crate::ranged_guardrails::physical(ray.motion)
                                || ray.motion == Motion::ConNextHaste)
                        {
                            ray.primary_trigger_owner = Some((self.weapon, gun_id as GunId));
                        }
                    }
                    self.aux_gear_after_shot(gun_id);
                    self.rescue_released(gun_id);
                }
                self.wave_c_counterweight(gun_id);
            }
            if std::mem::take(&mut self.hero_switch_echo)
                && self.hero.signature(5)
                && !self.wave_o_shift_echo(s)
            {
                // Add one side ray, without replacing the newly selected gun's
                // real volley or recursively triggering another echo.
                self.friendly(
                    self.px,
                    self.py,
                    rotate(self.aim, 0.36),
                    s,
                    true,
                    true,
                    self.weapon,
                );
                self.effect(self.px, self.py, 11., 17, 6);
            }
            self.mastergot(s);
            self.recoil = 7;
            let donor_mask = gun.map_or(0, |g| g.patterns & !(1 << self.weapon));
            let models = self.fusion.slots.iter().position(|g|
                g.is_some_and(|g| g.weapon.index() == self.weapon))
                .and_then(|slot| self.equipped_models(slot))
                .unwrap_or(self.gun_ids);
            let donors = self.wave_n_prepare_recipe(gun_id, donor_mask, models, first_shot);
            for (donor, model) in models.into_iter().enumerate() {
                if donors & (1 << donor) != 0 {
                    self.donor_ray((self.px, self.py), self.aim, s, donor, model, None);
                }
            }
            if self.relic_spell_spark && relics & 4 != 0 {
                self.friendly(self.px, self.py, rotate(self.aim, -0.15), s, true, true, 0);
                self.relic_spell_spark = false;
            }
            self.shot_cd = GUNS[gun_id].cooldown + donor_mask.count_ones() as u16 * 3;
            if self.magic.frenzy > 0 {
                self.shot_cd = (self.shot_cd * 3 / 5).max(5);
            }
            if s.echo && self.attack_count % u32::from(7 - s.level(Mod::Echo).min(6)) == 0 {
                self.echo = Some(Echo {
                    frames: 7,
                    dir: self.aim,
                    gun: gun_id,
                    stats: s,
                });
            }
        }
        if let Some(mut echo) = self.echo.take() {
            if echo.frames <= 1 {
                self.shoot(echo.dir, echo.stats, true, echo.gun);
            } else {
                echo.frames -= 1;
                self.echo = Some(echo);
            }
        }
        let queued = std::mem::take(&mut self.queued_rays);
        for mut ray in queued {
            if !self.wave_c_queue_allowed(&ray) {
                continue;
            }
            if ray.frames <= 1 {
                self.workshop_i_mount(&mut ray);
                self.emit_ray(ray);
            } else {
                ray.frames -= 1;
                self.queued_rays.push(ray);
            }
        }

        if i.tool {
            self.try_expedition_tool();
        }
        self.tick_expedition_tool();
        self.props_tick();
        self.hazards_tick();
        let trip_positions = self.wave_c_crossing_snapshot();
        let photo_positions = self.wave_d_before_motion();
        self.wave_k_cart_move();
        self.wave_i_think_before();
        let h_before = self.workshop_h_watch();
        let gate_before = self.wave_o_before_foes();
        self.wave_s_tell();
        self.wave_q_foe_snapshot();
        self.signal_before();
        self.clearance_before();
        self.think();
        self.wave_o_gate(gate_before);
        self.wave_p_ring_step();
        self.signal_after();
        self.clearance_after();
        self.workshop_h_after_enemy(&h_before);
        self.workshop_j_tether_step();
        self.gravity_step();
        self.wave_i_think_after();
        self.wave_c_crosses(trip_positions);
        self.wave_d_after_motion(photo_positions);
        self.move_shots(s);
        if self
            .aim_target
            .is_some_and(|n| self.assist_distance(n, assist_reach).is_none())
        {
            self.aim_target = None;
        }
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
        self.damage_raw(n, dmg.saturating_add(i16::from(self.magic.exposed(n))));
    }

    fn damage_raw(&mut self, n: usize, dmg: i16) {
        let e = &mut self.enemies[n];
        if e.hp <= 0 {
            return;
        }
        if e.windup > 0
            && crate::bestiary::mob(e.kind).is_some_and(|m| m.trick == 2)
            && self.tick % 2 == 0
        {
            return;
        }
        self.damage_commit(n, dmg);
    }
    fn damage_commit(&mut self, n: usize, dmg: i16) {
        // An encounter lock is not ordinary armour. Alternate weapon profiles,
        // raw pair damage and projectile echoes must all respect its seal.
        if self.guardian_program_immune(n) {
            return;
        }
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

    fn shoot(&mut self, aim: (f32, f32), s: Stats, echo: bool, gun: usize) {
        let aim = self.wave_i_aim(gun, echo, aim);
        let s = self.wave_k_borrowed_stats(gun, echo, s);
        let ((x, y), aim) = self.wave_e_launch(gun, echo, aim);
        let cross = self.wave_g_pair_origin(gun, echo, aim);
        let (x, y) = cross.unwrap_or((x, y));
        let aim = self.wave_p_corner_aim(gun, echo, (x, y), aim);
        let aim = self.wave_r_aim(gun, echo, (x,y), aim);
        self.wave_r_side_muzzle(gun,echo,(x,y),aim,s);
        if self.wave_s_ports(gun,echo,(x,y),aim,s) {return;}
        self.wave_q_place_follow(gun, echo, (x, y), aim, s, GUNS[gun].chassis);
        let pair = if echo || cross.is_some() {
            None
        } else {
            self.pair_stamp(weapon_profiles::WeaponUnit::Ranged(
                gun as crate::gun_catalog::GunId,
            ))
        };
        self.wave_k_start_trace(gun, echo, (x, y), aim);
        if gun == 118 && !echo {
            if let Some(ports) = self.wave_l_scissors(gun, echo, (x, y), aim) {
                for (n, (origin, dir, motion)) in ports.into_iter().enumerate() {
                    self.emit_ray(QueuedRay {
                        frames: 1,
                        origin,
                        dir,
                        stats: s,
                        frame: GUNS[gun].chassis,
                        motion,
                        speed: 5.1,
                        echo: false,
                        subshot: n != 0,
                        charge: self.charged(s),
                        pair,
                    });
                }
            }
            return;
        }
        if let Some(dirs) = self.wave_l_axes(gun, echo, aim) {
            for (n, dir) in dirs.into_iter().enumerate() {
                self.emit_ray(QueuedRay {
                    frames: 1,
                    origin: (x, y),
                    dir,
                    stats: s,
                    frame: GUNS[gun].chassis,
                    motion: Motion::AxisPair,
                    speed: 5.2,
                    echo: false,
                    subshot: n != 0,
                    charge: self.charged(s),
                    pair,
                });
            }
            return;
        }
        if let Some(ports) = self.wave_k_parallel(gun, echo, (x, y), aim) {
            for (n, origin) in ports.into_iter().flatten().enumerate() {
                self.emit_ray(QueuedRay {
                    frames: 1,
                    origin,
                    dir: aim,
                    stats: s,
                    frame: GUNS[gun].chassis,
                    motion: Motion::ParallelRail,
                    speed: 5.2,
                    echo: false,
                    subshot: n != 0,
                    charge: self.charged(s),
                    pair,
                });
            }
            return;
        }
        if let Some((at, dirs)) = self.wave_o_sweep_ports(gun, echo) {
            for dir in dirs {
                if line_clear(
                    &self.layout.cover,
                    at,
                    (at.0 + dir.0 * 6., at.1 + dir.1 * 6.),
                ) {
                    let n = self.shots.len();
                    self.friendly(at.0, at.1, dir, s, true, false, 0);
                    if let Some(q) = self.shots.get_mut(n) {
                        q.ghost = false;
                        q.age = q.age.min(32);
                    }
                }
            }
            return;
        }
        if let Some(pattern) = self
            .wave_n_school_shot(gun, echo)
            .or_else(|| self.wave_p_sector(gun, echo))
            .or_else(|| self.wave_q_cycle(gun, echo))
        {
            for (n, &(a, delay, motion)) in pattern.iter().enumerate() {
                let ray = QueuedRay {
                    frames: delay + 1,
                    origin: (x, y),
                    dir: rotate(aim, a),
                    stats: s,
                    frame: GUNS[gun].chassis,
                    motion,
                    speed: 5.2,
                    echo: false,
                    subshot: n != 0,
                    charge: self.charged(s),
                    pair,
                };
                if delay == 0 {
                    self.emit_ray(ray);
                } else if self.queued_rays.len() < MAX_QUEUED_RAYS {
                    self.queued_rays.push(ray);
                }
            }
            return;
        }
        if let Some(ports) = self.wave_n_fatigue(gun, echo, (x, y), aim) {
            for (n, origin) in ports.into_iter().flatten().enumerate() {
                let ray = QueuedRay {
                    frames: 1 + n as u8 * 8,
                    origin,
                    dir: aim,
                    stats: s,
                    frame: GUNS[gun].chassis,
                    motion: Motion::FatigueRails,
                    speed: 5.0,
                    echo: false,
                    subshot: n != 0,
                    charge: self.charged(s),
                    pair,
                };
                if n == 0 {
                    self.emit_ray(ray);
                } else if self.queued_rays.len() < MAX_QUEUED_RAYS {
                    self.queued_rays.push(ray);
                }
            }
            return;
        }
        let start = self.shots.len();
        match gun {
            1 => {
                self.friendly(x, y, aim, s, false, echo, 1);
                for a in [-0.28, 0.28] {
                    self.friendly(x, y, rotate(aim, a), s, true, echo, 1);
                }
            }
            0 | 2 => self.friendly(x, y, aim, s, false, echo, gun),
            _ => {
                let spec = &GUNS[gun];
                for (
                    n,
                    &Ray {
                        angle,
                        delay,
                        motion,
                        speed,
                    },
                ) in spec.pattern.iter().enumerate()
                {
                    if motion == Motion::AuxQueuedShift && (echo || self.queued_rays.iter().any(|q| {
                        matches!(q.motion, Motion::AuxQueuedShift | Motion::AuxQueueMoved)
                    })) {
                        continue;
                    }
                    let at=(x,y);
                    let Some(origin) = (if echo {
                        Some(at)
                    } else {
                        self.primer_port(at, aim, motion)
                            .and_then(|port| self.apprentice_origin(port, aim, motion))
                    })
                    else { continue; };
                    let ray = QueuedRay {
                        frames: delay.saturating_add(1),
                        origin,
                        dir: rotate(aim, angle),
                        stats: s,
                        frame: spec.chassis,
                        motion,
                        speed: 5.2 * speed,
                        echo,
                        subshot: n != 0,
                        charge: self.charged(s),
                        pair,
                    };
                    if delay == 0 {
                        let count=self.shots.len();
                        self.emit_ray(ray);
                        if !echo && motion==Motion::PrimerAlternate && self.shots.len()>count {
                            self.primer_port_paid(at,aim,origin);
                        }
                    } else if self.queued_rays.len() < MAX_QUEUED_RAYS {
                        self.queued_rays.push(ray);
                    }
                }
            }
        }
        if !echo
            && (self.workshop_e.selected() == Some(masterwork_e::Id::Aperture)
                || matches!(
                    self.workshop_g.selected(),
                    Some(masterwork_g::Id::Chute | masterwork_g::Id::Counter)
                )
                || self.workshop_h.selected() == Some(masterwork_h::Id::Skid))
            && let Some(shot) = self
                .shots
                .get_mut(start..)
                .and_then(|p| p.iter_mut().find(|p| !p.subshot))
        {
            shot.master_e.primary = true;
        }
        if !echo
            && (self.wave_b.active().is_some()
                || self.workshop_d.selected() == Some(masterwork_d::Id::Delay))
        {
            let slot = self
                .fusion
                .slots
                .iter()
                .position(|g| g.is_some_and(|g| g.weapon.index() == self.weapon));
            if let (Some(slot), Some(projectile)) = (
                slot,
                self.shots
                    .get_mut(start..)
                    .and_then(|p| p.iter_mut().find(|p| !p.subshot)),
            ) {
                projectile.wave_b_slot = Some((slot as u8, gun as u16));
            }
        }
        if gun < 3 {
            for projectile in &mut self.shots[start..] {
                projectile.pair = pair;
            }
        }
        if echo && (s.bounce > 0 || s.pierce > 0 || s.split || s.chain) {
            self.synergies = self.synergies.saturating_add(1);
        }
    }

    fn charged(&self, s: Stats) -> bool {
        s.overload
            && self.attack_count
                % u32::from(9 - s.level(crate::delve_build::Effect::Overload).min(6))
                == 0
    }

    fn friendly(
        &mut self,
        x: f32,
        y: f32,
        dir: (f32, f32),
        s: Stats,
        subshot: bool,
        echo: bool,
        frame: usize,
    ) {
        self.emit_ray(QueuedRay {
            frames: 0,
            origin: (x, y),
            dir,
            stats: s,
            frame,
            motion: Motion::Normal,
            speed: [5.2, 4.65, 6.4][frame],
            subshot,
            echo,
            charge: self.charged(s),
            pair: None,
        });
    }

    // Emit exactly the imprint normal fused gear uses, from the current
    // muzzle or from a first impact. Advanced standalone device heads never
    // clone their placement/payment state through a partner's trigger.
    fn donor_ray(
        &mut self,
        at: (f32, f32),
        aim: (f32, f32),
        stats: Stats,
        donor: usize,
        model: GunId,
        impact: Option<usize>,
    ) {
        let start = self.shots.len();
        if let Some(spec) = GUNS.get(usize::from(model)).filter(|_| model >= 3)
            && let Some(ray) = spec.pattern.iter().find(|r| r.motion != Motion::Normal)
                .or_else(|| spec.pattern.first())
        {
            self.emit_ray(QueuedRay {
                frames: 0,
                origin: at,
                dir: rotate(aim, ray.angle + 0.12),
                stats,
                frame: spec.chassis,
                motion: if physical_ballistics(ray.motion) {
                    Motion::Normal
                } else {
                    ray.motion
                },
                speed: 5.2 * ray.speed,
                subshot: true,
                echo: false,
                charge: false,
                pair: None,
            });
        } else {
            let angles: &[f32] = match donor {
                1 => &[-0.31, 0.31],
                2 => &[0.],
                _ => &[0.15],
            };
            for &offset in angles {
                let d = if offset == 0. { aim } else { rotate(aim, offset) };
                self.friendly(at.0, at.1, d, stats, true, false, donor);
            }
        }
        if let Some(n) = impact {
            for shot in &mut self.shots[start..] {
                shot.hit_mask |= hit_bit(n);
                shot.ghost = false;
                shot.age = shot.age.min(31);
            }
        }
    }

    fn emit_ray(&mut self, mut ray: QueuedRay) {
        if let Some([left,right])=self.aux_solo_branch(ray) {
            self.emit_ray(left);
            self.emit_ray(right);
            return;
        }
        if !self.wave_c_resolve_ray(&mut ray) || !self.wave_d_resolve_ray(&mut ray) {
            return;
        }
        let QueuedRay {
            origin: (x, y),
            dir: (dx, dy),
            stats: s,
            frame,
            motion,
            speed,
            subshot,
            echo,
            charge,
            pair,
            ..
        } = ray;
        if inside_cover(&self.layout.cover, x, y, 0.) {
            return;
        }
        let motion = if echo && ranged_wave_b::controlled(motion) {
            Motion::Normal
        } else {
            motion
        };
        let motion = if echo
            && (ranged_wave_e::controlled(motion)
                || ranged_wave_f::controlled(motion)
                || ranged_wave_g::controlled(motion)
                || ranged_wave_h::controlled(motion)
                || ranged_wave_i::controlled(motion)
                || ranged_wave_j::controlled(motion)
                || ranged_wave_k::controlled(motion)
                || ranged_wave_l::controlled(motion)
                || ranged_wave_m::controlled(motion)
                || ranged_wave_n::controlled(motion)
                || ranged_wave_o::controlled(motion)
                || ranged_wave_p::controlled(motion)
                || ranged_wave_q::controlled(motion)
                || ranged_wave_r::controlled(motion)
                || ranged_wave_s::controlled(motion)
                || crate::ranged_aux_catalog::browser_tag(motion).is_some()
                || crate::ranged_spell_conduit::motion(motion)
                || ranged_stormwork::controlled(motion)
                || ranged_rescue::controlled(motion)
                || ranged_signal::controlled(motion)
                || ranged_threadwork::controlled(motion)
                || ranged_clearance::controlled(motion)
                || crate::ranged_conduit_next::physical(motion)
                || crate::ranged_tech_rack::native_motion(motion)
                || crate::ranged_guardrails::physical(motion)
                || crate::ranged_foundry_primer::physical(motion)
                || crate::ranged_apprentice::physical(motion))
        {
            Motion::Normal
        } else {
            motion
        };
        let motion = self.rescue_measured_motion(motion, !echo && !subshot);
        let age = match motion {
            Motion::RescueSurvey => 5,
            Motion::PrimerBeam => 20,
            Motion::PrimerLoop => 48,
            Motion::ApprenticeSweep=>13,
            Motion::ApprenticeRotor=>24,
            Motion::RescueSurveyExtended => 40,
            Motion::Return => 104,
            Motion::Stall => 85,
            Motion::Switchback | Motion::Glider => 50,
            Motion::Arc => 28,
            Motion::Shadow => 42,
            Motion::Dogleg
            | Motion::Ratchet
            | Motion::FaultPulse
            | Motion::Fracture
            | Motion::Skim => 60,
            Motion::TimedPulse | Motion::ScissorPort | Motion::ScissorStar => 21,
            Motion::RecipePunch => 48,
            _ => [85, 33, 78][frame],
        };
        let bounce_mod = if matches!(motion, Motion::Glance | Motion::Arc) {
            0
        } else {
            s.bounce
        };
        let bounce_mod = if motion == Motion::SideNotch {
            0
        } else {
            bounce_mod
        };
        let bounce =
            bounce_mod.saturating_add(if matches!(motion, Motion::Reflect | Motion::CornerKey) {
                2
            } else {
                0
            });
        let pierce = s
            .pierce
            .saturating_add(u8::from(frame == 2))
            .saturating_add(if matches!(motion, Motion::Pierce | Motion::RibbonArc) {
                2
            } else {
                0
            });
        let speed = if motion == Motion::CatchFlight {
            speed * 0.63
        } else {
            speed
        };
        let motion = self.aux_emit_motion(motion);
        let bounce = bounce.saturating_add(u8::from(motion == Motion::SightOnly));
        self.wave_d_emitted(motion);
        self.push_shot(Shot {
            x,
            y,
            vx: dx * speed,
            vy: dy * speed,
            hostile: false,
            age,
            bounce,
            pierce,
            damage: if frame == 2 && !subshot { 2 } else { 1 },
            hit_mask: 0,
            subshot,
            bounced: false,
            charge,
            frame,
            motion,
            stats: Some(s),
            ghost: !physical_ballistics(motion)
                && (echo
                    || matches!(motion, Motion::Ghost)
                    || (s.phase
                        && self.attack_count
                            % u32::from(8 - s.level(crate::delve_build::Effect::Phase).min(6))
                            == 0)),
            origin: (x, y),
            speed,
            elapsed: 0,
            heading: (dx, dy),
            pair,
            wave_b_slot: None,
            tech_brake_slowed: false,
            master_e: Default::default(),
            storm: Default::default(),
            rescue_hook: false,
            donor_impression: None,
            apprentice_pair: None,
            tread: Default::default(),
            primary_trigger_owner: None,
        });
    }

    fn push_shot(&mut self, p: Shot) {
        if self.shots.len() < self.wave_e_shot_limit() {
            self.shots.push(p);
        }
    }

    fn hurt(&mut self) {
        if self.dodge > 0 || self.invuln > 0 {
            return;
        }
        if self.wave_a_guard() {
            self.invuln = 22;
            return;
        }
        if std::mem::take(&mut self.magic.ward) > 0 {
            self.invuln = 24;
            self.effect(self.px, self.py, 18., 23, 5);
            return;
        }
        if std::mem::take(&mut self.hero_guard_ready) {
            self.invuln = 24;
            self.effect(self.px, self.py, 18., 23, 5);
            return;
        }
        let damage = arena_difficulty::hit_damage(self.difficulty);
        if self.mech_hurt(damage) {
            return;
        }
        let old_hp = self.hp;
        self.hp = self.hp.saturating_sub(damage);
        if self.hp < old_hp {
            self.wave_f_lost_hp();
            self.workshop_j_damage();
        }
        self.invuln = 60;
        self.effect(self.px, self.py, 13., 15, 0);
    }

    fn think(&mut self) {
        let damped = self.signal_slow_mask();
        let lured = self
            .positional_lure()
            .filter(|&(n, _)| !self.extra_guardian_slot(n)
                && !self.magic.enemy_waits(n, self.tick) && self.wave_g_lure_step(n))
            .map(|(n, _)| n);
        for n in 0..self.enemies.len() {
            if Some(n) != lured
                && !self.extra_guardian_slot(n)
                && self.enemies[n].kind >= 5
                && self.enemies[n].hp > 0
                && !self.magic.enemy_waits(n, self.tick)
                && (damped & hit_bit(n) == 0 || self.enemies[n].windup > 0
                    || self.enemies[n].lunge > 0 || self.enemies[n].recovery > 0)
            {
                self.think_bestiary(n);
            }
        }

        let near = (self.px, self.py);
        let dummy = self.load_decoy();
        let mut dummy_used = false;
        let mut fires = Vec::new();
        let mut hurt = false;
        let custom = self.extra_guardian_slot(0);
        for (n, e) in self.enemies.iter_mut().enumerate() {
            if Some(n) == lured || n == 0 && custom || e.hp <= 0 || e.kind >= 5 || self.magic.enemy_waits(n, self.tick)
            {
                continue;
            }
            e.marked = e.marked.saturating_sub(1);
            let dx = near.0 - e.x;
            let dy = near.1 - e.y;
            let d2 = dist2(dx, dy);
            let r = e.radius();
            let los = line_clear(&self.layout.cover, (e.x, e.y), near);
            let visible = los && !self.workshop_h.occludes((e.x, e.y), near);
            if e.lunge > 0 {
                let before = (e.x, e.y);
                e.lunge -= 1;
                move_body(
                    &self.layout.cover,
                    &mut e.x,
                    &mut e.y,
                    e.attack_dir.0 * 3.25,
                    e.attack_dir.1 * 3.25,
                    r,
                );
                if e.kind == 2
                    && self
                        .workshop_d
                        .lunge(&self.layout.cover, before, (e.x, e.y))
                {
                    e.lunge = 0;
                    continue;
                }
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
                            fires.push((Some(n), origin, aim, 2.45 + zone as f32 * 0.19));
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
                                    None,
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
                            let hit = los && (-4. ..=range).contains(&proj) && width.abs() <= 9.;
                            if !hit {
                                self.workshop_j.missed(n, origin, near, los);
                            }
                            hurt |= hit;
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
            if e.cooldown == 0 && visible && d2 <= range * range {
                e.windup = windup;
                let origin = (e.x, e.y);
                let decoy = if e.kind == 1 {
                    self.workshop_d
                        .decoy(&self.layout.cover, origin, near, n, range)
                } else {
                    None
                };
                let decoy = decoy.or_else(|| {
                    if e.kind != 1 || dummy_used {
                        return None;
                    }
                    let cue = dummy.filter(|c| {
                        dist2(c.at.0 - origin.0, c.at.1 - origin.1) <= range * range
                            && line_clear(&self.layout.cover, origin, c.at)
                    })?;
                    dummy_used = true;
                    Some(cue.at)
                });
                e.attack_dir = decoy.map_or(aim, |p| unit(p.0 - origin.0, p.1 - origin.1));
                continue;
            }
            if damped & hit_bit(n) != 0 {
                continue;
            }
            if !visible || d2 > range * range {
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
        if dummy_used {
            self.wave_m_burn_decoy();
        }
        if hurt {
            self.hurt();
        }
        for (source, (x, y), (ax, ay), sp) in fires {
            if source.is_some_and(|n| self.signal_gate_shot(n, (x, y), (ax, ay))) {
                continue;
            }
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
                motion: Motion::Normal,
                stats: None,
                origin: (x, y),
                speed: sp,
                elapsed: 0,
                heading: (ax, ay),
                pair: None,
                wave_b_slot: None,
                tech_brake_slowed: false,
                master_e: Default::default(),
                storm: Default::default(),
                rescue_hook: false,
                donor_impression: None,
                apprentice_pair: None,
                tread: Default::default(),
                primary_trigger_owner: None,
            });
        }
    }

    fn projectile_motion(&self, p: &mut Shot) -> bool {
        if p.hostile {
            return true;
        }
        p.elapsed = p.elapsed.saturating_add(1);
        if let Some(v)=delve_foundry_primer::velocity(p) { (p.vx,p.vy)=v; return true; }
        if let Some(v)=delve_apprentice::velocity(p){(p.vx,p.vy)=v;return true;}
        if self.treadwork_motion(p) { return true; }
        if let Some(moved) = self.threadwork_motion(p) { return moved; }
        self.wave_b_guide(p);
        if let Some(v) = ranged_wave_c::velocity(p).or_else(|| ranged_wave_a::velocity(p)) {
            (p.vx, p.vy) = v;
            return true;
        }
        let d = match p.motion {
            Motion::Swerve => {
                let d = rotate(p.heading, (p.elapsed as f32 * 0.21).sin() * 0.72);
                (d.0 * p.speed, d.1 * p.speed)
            }
            Motion::Seek => {
                let Some((_, target)) = self
                    .enemies
                    .iter()
                    .enumerate()
                    .filter(|(i, e)| {
                        e.hp > 0
                            && hit_bit(*i) & p.hit_mask == 0
                            && dist2(e.x - p.x, e.y - p.y) < 120. * 120.
                            && line_clear(&self.layout.cover, (p.x, p.y), (e.x, e.y))
                    })
                    .min_by(|(_, a), (_, b)| {
                        dist2(a.x - p.x, a.y - p.y).total_cmp(&dist2(b.x - p.x, b.y - p.y))
                    })
                else {
                    return true;
                };
                let t = unit(target.x - p.x, target.y - p.y);
                let d = unit(
                    p.heading.0 * 0.89 + t.0 * 0.11,
                    p.heading.1 * 0.89 + t.1 * 0.11,
                );
                p.heading = d;
                (d.0 * p.speed, d.1 * p.speed)
            }
            Motion::Return if p.elapsed >= 16 => {
                let dx = p.origin.0 - p.x;
                let dy = p.origin.1 - p.y;
                if dist2(dx, dy) < (p.speed * 1.35).powi(2) {
                    return false;
                }
                let toward = unit(dx, dy);
                p.heading = toward;
                (toward.0 * p.speed * 1.25, toward.1 * p.speed * 1.25)
            }
            Motion::Stall => {
                let velocity = if (8..18).contains(&p.elapsed) {
                    0.15
                } else if p.elapsed >= 18 {
                    1.38
                } else {
                    1.
                };
                (
                    p.heading.0 * p.speed * velocity,
                    p.heading.1 * p.speed * velocity,
                )
            }
            _ => return true,
        };
        (p.vx, p.vy) = d;
        true
    }

    fn projectile_burst(&mut self, p: &Shot, s: Stats, hit: Option<usize>) {
        self.effect(p.x, p.y, 16., 19, 4);
        let heading = unit(p.vx, p.vy);
        for angle in [-1.25, -0.65, 0., 0.65, 1.25] {
            let d = rotate(heading, angle);
            let before = self.shots.len();
            self.friendly(p.x, p.y, d, s, true, p.ghost, p.frame);
            if let Some(q) = self.shots.get_mut(before) {
                q.hit_mask = p.hit_mask | hit.map_or(0, hit_bit);
            }
        }
    }

    fn move_shots(&mut self, s: Stats) {
        let mut existing = std::mem::take(&mut self.shots);
        self.workshop_g_counter(&mut existing);
        self.wave_b_intercepts(&mut existing);
        self.wave_d_crosswind(&mut existing);
        self.wave_e_collisions(&mut existing);
        self.wave_f_redirect_retort(&mut existing);
        self.wave_i_intercepts(&mut existing);
        self.wave_j_intercept(&mut existing);
        self.wave_k_cross(&mut existing);
        self.wave_l_join(&mut existing);
        self.wave_o_mark_threat(&mut existing);
        self.wave_q_swap_speed(&mut existing);
        self.aux_cross(&mut existing);
        self.next_screen_collisions(&mut existing);
        self.aux_next_cross(&mut existing);
        self.aux_gear_cross(&mut existing);
        self.aux_vii_cross(&mut existing);
        self.aux_iv_sample(&existing);
        self.tech_slowed_collisions(&mut existing);
        self.threadwork_before_shots(&mut existing);
        let mut tech_receipt = 0.;
        let apprentice_twins=self.apprentice_live_twins(&existing);
        let mut kept = Vec::with_capacity(existing.len());
        for mut p in existing.drain(..) {
            if p.age == 0 {
                continue;
            }
            p.age -= 1;
            let s = p.stats.unwrap_or(s);
            self.wave_h_steer(&mut p);
            if !self.projectile_motion(&mut p) || !self.wave_j_pivot(&mut p) {
                continue;
            }
            if !self.wave_l_ribbon(&mut p) {
                continue;
            }
            self.wave_l_catch(&mut p);
            self.wave_l_divert(&mut p);
            self.signal_guide(&mut p);
            self.clearance_motion(&mut p);
            if p.motion == Motion::ThreadHeld {
                kept.push(p);
                continue;
            }
            if self.threadwork_projectile(&p, s) {
                continue;
            }
            self.wave_k_trace(&mut p);
            self.wave_k_sibling(&mut p);
            self.wave_m_dry(&mut p);
            self.wave_n_orbit(&mut p);
            self.wave_o_reload_ray(&mut p);
            self.wave_p_corner_step(&mut p);
            self.wave_p_center(&mut p);
            if !self.wave_q_figure_eight(&mut p) {
                continue;
            }
            self.wave_q_wake(&mut p);
            self.wave_q_cross(&mut p);
            if !self.wave_r_move(&mut p) || !self.wave_s_path(&mut p) {continue;}
            if let Some(keep) = self.wave_p_rake(&mut p) {
                if keep {
                    kept.push(p);
                }
                continue;
            }
            if let Some(park) = self.wave_n_pause_ray(&mut p) {
                if park {
                    kept.push(p);
                }
                continue;
            }
            if let Some(waiting) = self.wave_k_back_drive(&mut p) {
                if waiting {
                    kept.push(p);
                }
                continue;
            }
            if let Some(keep)=self.aux_vii_flight(&mut p).or_else(|| self.aux_vi_flight(&mut p)).or_else(|| self.aux_v_flight(&mut p)) {
                if keep {kept.push(p);}
                continue;
            }
            if self.aux_wait(&mut p) || self.conduit_wants_wait(&mut p) || self.aux_gear_pause(&mut p) || self.aux_iv_flight(&mut p) {
                kept.push(p);
                continue;
            }
            if matches!(p.motion, Motion::TurnCock | Motion::ConNextScreen) {
                kept.push(p);
                continue;
            }
            if !p.hostile && p.motion == Motion::TimedPulse && p.elapsed == 11 {
                self.area(p.x, p.y, 18., 2, None);
                continue;
            }
            if self.wave_s_plant(&p) || self.wave_p_ring_plant(&p)
                || self.wave_n_plant(&p)
                || self.wave_m_place(&p)
                || self.wave_k_plant_cart(&p)
                || self.wave_h_plant(&p)
                || self.wave_g_plant(&p)
                || self.wave_f_plant(&p)
                || self.wave_c_plant(&p)
                || self.wave_b_plant(&p)
            {
                continue;
            }
            let before_receipt = self.stamina;
            if self.expedition_projectile(&mut p) {
                if p.hostile && self.equipped_expedition_tool() == Some(expedition_tools::Tool::Backflow) {
                    tech_receipt += (self.stamina-before_receipt).max(0.);
                }
                continue;
            }
            self.workshop_c_projectile(&mut p);
            self.workshop_e_projectile(&mut p);
            self.workshop_g_chute(&mut p);
            if self.rescue_path(&mut p) {
                self.effect(p.x, p.y, 9., 12, 2);
                continue;
            }
            if self.storm_path(&mut p) {
                kept.push(p);
                continue;
            }
            let px = p.x + p.vx;
            let py = p.y + p.vy;
            if !self.rescue_spacing_clear(&p, (px, py))
                || !self.aux_vii_clear(&p, (px, py))
            {
                continue;
            }
            if self.wave_b_projectile(&p, (px, py)) || self.workshop_d_capture(&p, (px, py)) {
                continue;
            }
            if self.wave_d_shadow_waits(&p, (px, py)) {
                kept.push(p);
                continue;
            }
            if self.guardian_program_relay(&p, (px, py)) {
                continue;
            }
            if ranged_wave_p::frame_clip(&self.layout.cover, &mut p, (px, py))
                || ranged_wave_m::plate_edge(&self.layout.cover, &p, (px, py))
            {
                continue;
            }
            let fat = ranged_wave_m::mass_radius(&p);
            let wall_x = px < X.0 + fat || px > X.1 - fat;
            let wall_y = py < Y.0 + fat || py > Y.1 - fat;
            let inside = |x, y| {
                if let Some(wall) = p.master_e.omit() {
                    self.layout
                        .cover
                        .iter()
                        .filter(|b| **b != wall)
                        .any(|b| inside_cover(std::slice::from_ref(b), x, y, fat))
                } else {
                    inside_cover(&self.layout.cover, x, y, fat)
                }
            };
            let cx = (!p.ghost || p.bounce > 0) && inside(px, p.y);
            let cy = (!p.ghost || p.bounce > 0) && inside(p.x, py);
            let corner = (!p.ghost || p.bounce > 0) && inside(px, py) && !cx && !cy;
            if wall_x || wall_y || cx || cy || corner {
                if self.wave_r_wall(&mut p, wall_x || wall_y) {
                    continue;
                }
                if self.wave_o_outer(&mut p, wall_x, wall_y) {
                    kept.push(p);
                    continue;
                }
                if !wall_x && !wall_y && self.wave_o_threat_cover(&p) {
                    continue;
                }
                if !p.hostile && !wall_x && !wall_y && (cx || cy || corner) {
                    self.workshop_h_wall(&p, (px, py));
                    if self.threadwork_wall(&mut p) {
                        kept.push(p);
                        continue;
                    }
                    if self.aux_next_wall(&mut p, (px, py), cx, cy) {
                        kept.push(p);
                        continue;
                    }
                    if let Some(keep) = ranged_wave_c::glance(&mut p, cx, cy, corner) {
                        if keep {
                            self.effect(p.x, p.y, 5., 9, 0);
                            kept.push(p);
                        }
                        continue;
                    }
                    if self.wave_m_corner(&mut p, cx, cy, corner)
                        || self.wave_l_mirror(&p)
                        || self.wave_k_wall_sibling(&p)
                        || self.wave_j_cover_pad(&p, cx, cy, corner)
                        || self.wave_i_anchor_cover(&p)
                        || self.wave_h_recoil(&p)
                    {
                        continue;
                    }
                    if self.wave_g_notch(&mut p, cx, cy, corner) {
                        kept.push(p);
                        continue;
                    }
                    if self.wave_b_cover(&p) {
                        continue;
                    }
                    match p.motion {
                        Motion::FaultPulse => {
                            self.area(p.x, p.y, 21., 2, None);
                            continue;
                        }
                        Motion::Fracture => {
                            self.fracture_cover(&p, s, cx || corner, cy || corner);
                            continue;
                        }
                        Motion::Skim if !p.bounced => {
                            if ranged_wave_a::slide(&mut p, cx, cy, corner) {
                                self.effect(p.x, p.y, 5., 9, 0);
                                kept.push(p);
                            }
                            continue;
                        }
                        _ => {}
                    }
                }
                if p.bounce == 0 {
                    match p.motion {
                        Motion::Burst => self.projectile_burst(&p, s, None),
                        Motion::Return if p.elapsed < 16 => {
                            p.elapsed = 16;
                            kept.push(p);
                        }
                        _ => {}
                    }
                    continue;
                }
                p.bounce -= 1;
                p.bounced = true;
                if wall_x || cx || corner {
                    p.vx = -p.vx;
                    p.heading.0 = -p.heading.0;
                }
                if wall_y || cy || corner {
                    p.vy = -p.vy;
                    p.heading.1 = -p.heading.1;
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
                self.aux_brush(&mut p, (px, py));
                self.apprentice_near_graze(&mut p,(px,py));
                if self.aux_v_radius(&p,(px,py)) || self.aux_vi_tips(&p, (px, py), s) {continue;}
                if self.aux_next_floor(&p,(px,py)) {continue;}
                if self.wave_f_fan_lane(&mut p, (px, py)) {
                    kept.push(p);
                    continue;
                }
                match self.wave_d_prop(&mut p, (px, py)) {
                    ranged_wave_d::PropHit::Absorb => continue,
                    ranged_wave_d::PropHit::Reroute => {
                        kept.push(p);
                        continue;
                    }
                    ranged_wave_d::PropHit::None => {}
                }
                if self.wave_o_choke(&p, (px, py))
                    || self.wave_n_fixture(&p, (px, py))
                    || self.wave_n_shield(&p, (px, py))
                    || self.wave_m_cart(&p, (px, py))
                    || self.wave_m_relay(&p, (px, py))
                    || self.wave_l_steam(&p, (px, py))
                    || self.wave_k_vent(&p, (px, py))
                    || self.wave_j_gap(&p, (px, py))
                    || self.wave_j_warning(&p, (px, py))
                    || self.wave_j_lure(&p, (px, py))
                    || self.wave_i_prop(&p, (px, py))
                    || self.wave_h_salvage(&p, (px, py))
                    || self.wave_h_fixture(&p, (px, py))
                    || self.wave_g_curtain(&p, (px, py))
                    || self.wave_g_guard(&p, (px, py))
                    || self.wave_g_prop(&p, (px, py))
                    || self.wave_f_insulate(&p, (px, py))
                    || self.wave_d_warning(&p, (px, py))
                    || self.wave_e_prop(&p, (px, py))
                    || self.hit_prop(&p, px, py)
                {
                    continue;
                }
                p.x = px;
                p.y = py;
            }
            if p.hostile {
                if self.wave_b_block(&p) || self.wave_f_blocks_hostile(&p) {
                    continue;
                }
                if dist2(p.x - self.px, p.y - self.py) <= 7. * 7. {
                    let guard = self.hero_guard_ready;
                    self.hurt();
                    if guard && !self.hero_guard_ready {
                        self.wave_m_guard_block(p.heading);
                    }
                    continue;
                }
            } else {
                if self.wave_s_staple(&p) { continue; }
                let hit = if p.motion==Motion::PrimerBeam {
                    self.primer_body(&p,(px,py))
                } else if p.motion == Motion::ApprenticeRotor {
                    self.apprentice_rotor_hit(&p, (px, py))
                } else { self.enemies.iter().enumerate().find_map(|(n, e)| {
                    (e.hp > 0
                        && p.hit_mask & hit_bit(n) == 0
                        && !self.wave_p_dead_zone(&p)
                        && self.wave_q_sight(&p)
                        && Self::wave_r_contact(&p)
                        && self.wave_s_contact(&p, n)
                        && p.motion != Motion::TrailingWake
                        && self.threadwork_contact_shape(&p, (e.x, e.y), e.radius())
                            .or_else(|| ranged_wave_p::frame_body(&self.layout.cover, &p, e))
                            .or_else(|| ranged_wave_m::contact_shape(&self.layout.cover, &p, e))
                            .unwrap_or_else(|| {
                                dist2(p.x - e.x, p.y - e.y) <= (e.radius() + 1.).powi(2)
                            }))
                    .then_some(n)
                }) };
                if let Some(n) = hit {
                    if matches!(p.motion, Motion::PrimerBeam | Motion::ApprenticeRotor) {
                        p.motion = Motion::Normal;
                    }
                    match self.rescue_spacing_hit(&mut p, n) {
                        ranged_rescue::Contact::Ordinary => {}
                        ranged_rescue::Contact::Slip => {
                            self.effect(p.x, p.y, 6., 8, 0);
                            kept.push(p);
                            continue;
                        }
                        ranged_rescue::Contact::Stop => continue,
                    }
                    if p.motion == Motion::SkipLead {
                        p.hit_mask |= hit_bit(n);
                        p.motion = Motion::Normal;
                        self.effect(p.x, p.y, 5., 9, 0);
                        kept.push(p);
                        continue;
                    }
                    if matches!(
                        p.motion,
                        Motion::SpellDebt
                            | Motion::Listen
                            | Motion::TetherAnchor
                            | Motion::SplayGap
                            | Motion::WarningShift
                            | Motion::LureUpdate
                            | Motion::DashPad
                            | Motion::VentLift
                            | Motion::RollingCart
                            | Motion::EnemyPincers
                            | Motion::ScissorPort
                            | Motion::ScissorStar
                            | Motion::SteamSample
                            | Motion::DecoyLamp
                            | Motion::CartJunction
                            | Motion::DashBrake
                            | Motion::ValveBraid
                            | Motion::ThreatHunter
                            | Motion::ChokeGate
                    ) {
                        continue;
                    }
                    if let Some(keep) = self.wave_o_coal(&mut p, n) {
                        if keep {
                            kept.push(p);
                        }
                        continue;
                    }
                    if self.wave_r_split(&p,n) || self.wave_q_impact_fan(&p, n) || self.wave_o_boss_body(&p, n) {
                        continue;
                    }
                    if self.wave_n_thaw(&p, n) {
                        continue;
                    }
                    if self.wave_l_marked(&mut p, n) {
                        kept.push(p);
                        continue;
                    }
                    if let Some(retain) = self.wave_h_body(&mut p, n) {
                        if retain {
                            kept.push(p);
                        }
                        continue;
                    }
                    if self.wave_g_body(&p, n)
                        || self.wave_f_body_hit(&p, n)
                        || self.wave_d_body_hit(&p, n)
                    {
                        continue;
                    }
                    if self.signal_contact(&p, n) {
                        continue;
                    }
                    if self.clearance_skip(&mut p,n) {
                        kept.push(p);
                        continue;
                    }
                    if let Some(retain) = self.clearance_shell(&mut p,n) {
                        if retain { kept.push(p); }
                        continue;
                    }
                    if let Some(retain) = self.aux_pre_contact(&mut p, n) {
                        if retain { kept.push(p); }
                        continue;
                    }
                    let original_damage=p.damage;
                    let exposed=self.aux_bonus(&mut p,n);
                    let before = self.enemies[n].hp;
                    let mark_before = self.enemies[n].marked;
                    self.impact(&p, n, s);
                    self.aux_after_contact(&p, n, before, exposed);
                    if before > self.enemies[n].hp {
                        self.aux_vii_landed(&p, n, s);
                    }
                    p.damage = original_damage;
                    if before > self.enemies[n].hp && (self.aux_v_bank(&mut p,n) || self.aux_vi_landed(&mut p,n)) {
                        kept.push(p);
                        continue;
                    }
                    if before > self.enemies[n].hp {
                        self.treadwork_landed(&mut p, n);
                        self.guardrail_landed(&p);
                        self.wave_l_after_hit(&p, n);
                        self.wave_n_opposite(&p, n);
                        self.wave_n_recipe_hit(&mut p, n);
                        self.wave_e_landed(&p, n, mark_before);
                        self.signal_landed(&p, n);
                        self.rescue_impact(&p);
                        if self.wave_s_death(&p, n) { continue; }
                        if self.wave_p_rebound(&mut p, n) || self.clearance_landed(&mut p, n) {
                            kept.push(p);
                            continue;
                        }
                    }
                    if before > self.enemies[n].hp && self.wave_b_hit(&mut p, n) {
                        kept.push(p);
                        continue;
                    }
                    if matches!(p.motion, Motion::Burst) && p.hit_mask == 0 {
                        self.projectile_burst(&p, s, Some(n));
                    }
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
        kept.truncate(self.wave_e_shot_limit());
        self.tech_backflow_relay(&mut kept, tech_receipt);
        self.apprentice_spare(&apprentice_twins,&mut kept);
        self.shots = kept;
    }

    fn impact(&mut self, p: &Shot, n: usize, s: Stats) {
        use crate::delve_build::Effect as Mod;
        let (x, y) = (self.enemies[n].x, self.enemies[n].y);
        let previous_mark = self.enemies[n].marked;
        let marked = previous_mark > 0;
        let before = self.enemies[n].hp;
        let witness = p
            .wave_b_slot
            .filter(|_| p.hit_mask == 0)
            .map(|(slot, profile)| {
                self.wave_b_hit_serial = self.wave_b_hit_serial.saturating_add(1);
                supercraft_wave_b::Hit {
                    serial: self.wave_b_hit_serial,
                    slot,
                    profile,
                    target: n,
                    marked: marked || s.mark,
                }
            });
        if !self.guardian_program_immune(n) && self.wave_g_breach(p, n) {
            self.damage_commit(n, p.damage.saturating_add(i16::from(self.magic.exposed(n))));
        } else {
            self.damage(n, p.damage);
        }
        let landed = self.enemies[n].hp < before;
        if !p.subshot && landed {
            if marked && p.pierce > 0 {
                self.wave_a_signal(supercraft_wave_a::Signal::PiercedMark { target: n });
            }
            self.wave_a_signal(supercraft_wave_a::Signal::RangedLanded { target: n });
        }
        if landed && witness.is_some() {
            self.workshop_d_ranged(n);
        }
        if landed && let Some(witness) = witness {
            let bonus = self.wave_b_take_boost(witness);
            if bonus > 0 {
                self.damage_raw(n, bonus);
            }
        }
        let moved_mark = marked && self.enemies[n].marked == 0;
        if s.mark && !moved_mark && self.enemies[n].hp > 0 {
            self.enemies[n].marked = 75 + u16::from(s.level(Mod::Mark)) * 30;
            if p.pierce > 0 {
                self.synergies += 1;
            }
        }
        if landed && let Some(witness) = witness {
            self.wave_b_event(supercraft_wave_b::Event::Hit(witness));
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
            for (id, m, _) in candidates
                .into_iter()
                .take(s.level(Mod::Chain).max(1) as usize)
            {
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
        if landed && let Some(root) = p.pair {
            self.ranged_pair_hit(root, n, self.enemies[n].marked > previous_mark);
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

#[cfg(test)]
mod hero_artifact_tests {
    use super::*;
    use crate::artifacts::Inventory;

    fn inv_at_rank(ids: [Option<usize>; 2], rank: u8) -> Inventory {
        let mut tiers = [0; 6];
        for &idx in ids.iter().flatten() {
            tiers[idx] = rank;
        }
        Inventory {
            owned: ids.iter().flatten().fold(0, |mask, &i| mask | (1 << i)),
            worn: ids,
            tiers,
        }
    }
    fn inv(ids: [Option<usize>; 2]) -> Inventory {
        inv_at_rank(ids, 5)
    }
    #[test]
    fn early_ranks_supply_stats_but_not_signature_and_resume_does_not_heal() {
        for rank in 1..=4 {
            let mut r = Run::new();
            r.enter(0, 0);
            r.layout.cover.clear();
            r.hp = 3;
            r.equip_hero(inv_at_rank([Some(0), Some(2)], rank));
            assert_eq!(r.max_hp(), HP + rank / 2);
            assert_eq!(r.hp, 3);
            assert!(!r.hero_guard_ready);
            assert!(!r.enemies.iter().any(|e| e.marked > 0));
            let x = r.px;
            r.stamina = 80.;
            r.step(Input {
                dx: 1,
                ..Input::default()
            });
            assert!(r.px - x > 2.);
            assert!(r.stamina > 80.9);
            let x = r.px;
            hostile_near(&mut r, x, 174.);
            r.step(Input::default());
            assert_eq!(r.hp, 2);
        }
        let mut fresh = Run::new();
        fresh.equip_hero(inv_at_rank([Some(0), Some(3)], 4));
        assert_eq!(fresh.max_hp(), 10);
        assert_eq!(fresh.hp, 10);
        let mut resumed = Run::from_checkpoint(3, 0, Build::default(), 9).unwrap();
        resumed.equip_hero(inv_at_rank([Some(0), Some(3)], 4));
        assert_eq!(resumed.hp, 9);
        resumed.equip_hero(Inventory::default());
        assert_eq!(resumed.hp, 6);
        assert_eq!(resumed.entry_hp, 6);
    }
    fn hostile_near(r: &mut Run, x: f32, y: f32) {
        r.friendly(x, y, (0., 1.), r.build.stats(), false, false, 0);
        r.shots.last_mut().unwrap().hostile = true;
    }
    #[test]
    fn safety_guard_only_first_harm_and_rearms_on_next_room() {
        let mut r = Run::new();
        r.enter(0, 0);
        r.layout.cover.clear();
        hostile_near(&mut r, 192., 174.);
        r.step(Input::default());
        assert_eq!(r.hp, HP - 1); // title/contract fixtures have no wearable effects
        r.equip_hero(inv([Some(0), None]));
        r.invuln = 0;
        hostile_near(&mut r, 192., 174.);
        r.step(Input::default());
        assert_eq!(r.hp, HP - 1);
        assert!(!r.hero_guard_ready);
        r.invuln = 0;
        hostile_near(&mut r, 192., 174.);
        r.step(Input::default());
        assert_eq!(r.hp, HP - 2);
        r.enter(1, 0);
        assert!(r.hero_guard_ready);
    }
    #[test]
    fn dodge_cleans_local_pellets_and_entry_marks_only_nearest() {
        let mut r = Run::new();
        r.enter(0, 0);
        r.layout.cover.clear();
        r.equip_hero(inv([Some(1), Some(2)]));
        assert_eq!(r.enemies.iter().filter(|e| e.marked == 300).count(), 1);
        assert_eq!(
            r.enemies.iter().find(|e| e.marked > 0).map(|e| e.x),
            Some(192.)
        );
        hostile_near(&mut r, 190., 162.);
        hostile_near(&mut r, 270., 110.);
        r.step(Input {
            dodge: true,
            dx: 1,
            ..Input::default()
        });
        assert_eq!(r.shots.iter().filter(|p| p.hostile).count(), 1);
        assert!(r.effects.iter().any(|e| e.kind == 5 && e.radius == 42.));
    }
    #[test]
    fn elite_heals_once_and_spell_returns_stamina_only_if_accepted() {
        let mut r = Run::new();
        r.enter(1, 1);
        r.equip_hero(inv([Some(3), Some(4)]));
        r.stamina = 80.;
        r.stamina_delay = 30;
        r.step(Input {
            spell: Some(0),
            ..Input::default()
        });
        assert_eq!(r.stamina, 80.);
        r.spells_unlocked = 1;
        r.step(Input {
            spell: Some(0),
            ..Input::default()
        });
        assert_eq!(r.stamina, 80. - SPELL_COST[0] + 12.);
        let after = r.stamina;
        r.step(Input {
            spell: Some(0),
            ..Input::default()
        });
        assert_eq!(r.stamina, after);
        r.hp = 3;
        for e in &mut r.enemies {
            e.hp = 0;
        }
        r.step(Input::default());
        assert_eq!(r.hp, 4);
        r.step(Input::default());
        assert_eq!(r.hp, 4);
    }
    #[test]
    fn weapon_switch_echo_is_consumed_once() {
        let mut r = Run::new();
        r.enter(0, 0);
        r.layout.cover.clear();
        r.equip_hero(inv([Some(5), None]));
        r.step(Input {
            fire: true,
            weapon_shift: 1,
            ..Input::default()
        });
        assert_eq!(r.weapon, 1);
        assert_eq!(r.shots.iter().filter(|p| !p.hostile).count(), 4); // base fan of three + echo
        assert_eq!(r.shots.iter().filter(|p| p.ghost).count(), 1);
        assert!(!r.hero_switch_echo);
        r.shots.clear();
        r.shot_cd = 0;
        r.step(Input {
            fire: true,
            ..Input::default()
        });
        assert_eq!(r.shots.iter().filter(|p| !p.hostile).count(), 3);
        assert!(!r.shots.iter().any(|p| p.ghost));
    }
}

#[cfg(test)]
mod aim_assist_tests {
    use super::*;
    fn angled_room() -> Run {
        let mut r = Run::new();
        let mut layout = room(0, 0);
        layout.cover.clear();
        // Both targets are visible; neither is on an eight-way firing axis.
        layout.spawn = vec![(244, 150, 0), (115, 110, 1)];
        r.enter_layout(0, 0, layout);
        r.auto_aim = true;
        r
    }
    fn fire() -> Input {
        Input {
            fire: true,
            ..Default::default()
        }
    }

    #[test]
    fn actual_bolt_uses_continuous_vector_manual_takes_priority() {
        let mut r = angled_room();
        let d = unit(52., -30.);
        r.step(fire());
        let p = r.shots.iter().find(|p| !p.hostile).unwrap();
        assert_eq!(r.aim_target, Some(0));
        assert!((p.vx / 5.2 - d.0).abs() < 0.0001 && (p.vy / 5.2 - d.1).abs() < 0.0001);
        assert!(p.vx > 0. && p.vy < 0. && (p.vx + p.vy).abs() > 1.);
        r.shots.clear();
        r.shot_cd = 0;
        r.step(Input { ax: -1, ..fire() });
        let p = r.shots.iter().find(|p| !p.hostile).unwrap();
        assert_eq!(r.aim_target, None);
        assert!(p.vx < 0. && p.vy == 0.);
        r.shots.clear();
        r.shot_cd = 0;
        r.auto_aim = false;
        r.step(fire());
        assert_eq!(r.aim_target, None);
        assert!(r.shots.iter().any(|p| p.vx < 0. && p.vy == 0.));
    }

    #[test]
    fn cover_and_dead_targets_retarget_and_aim_resets_at_boundaries() {
        let mut r = angled_room();
        r.layout.cover.push(Rect {
            x: 209,
            y: 155,
            w: 20,
            h: 21,
        });
        r.step(fire());
        assert_eq!(r.aim_target, Some(1));
        assert!(r.shots.iter().any(|p| p.vx < 0.));
        r.enemies[1].hp = 0;
        r.step(fire());
        assert_eq!(r.aim_target, None);
        r.layout.cover.clear();
        r.step(fire());
        assert_eq!(r.aim_target, Some(0));
        r.step(Input {
            escape: true,
            ..fire()
        });
        assert_eq!(r.mode, Mode::Pause);
        assert_eq!(r.aim_target, None);
        r.enter(1, 0);
        assert_eq!(r.aim_target, None);
        assert!(r.auto_aim);
    }

    #[test]
    fn soft_lock_stays_across_near_tie_but_releases_and_dodge_keeps_facing() {
        let mut r = angled_room();
        r.step(fire());
        assert_eq!(r.aim_target, Some(0));
        r.enemies[1].x = 156.;
        r.enemies[1].y = 142.;
        r.step(fire());
        assert_eq!(r.aim_target, Some(0)); // ~52 vs ~60 pixels
        r.enemies[1].x = 181.;
        r.enemies[1].y = 159.;
        r.step(fire());
        assert_eq!(r.aim_target, Some(1)); // ~24 vs ~60 pixels
        let x = r.px;
        let y = r.py;
        r.step(Input {
            dodge: true,
            ..fire()
        });
        assert_eq!(r.px, x);
        assert!(r.py < y);
        r.step(Input::default());
        assert_eq!(r.aim_target, None);
    }

    #[test]
    fn aimed_spell_uses_assist_but_locked_or_utility_spell_does_not() {
        let mut r = angled_room();
        r.enemies[0].hp = 40;
        r.set_spellbook([None; 5]);
        r.step(Input {
            spell: Some(0),
            ..Default::default()
        });
        assert_eq!(r.aim_target, None);
        r.set_spellbook([Some(0), None, None, None, None]);
        r.step(Input {
            spell: Some(0),
            ..Default::default()
        });
        assert_eq!(r.aim_target, Some(0));
        assert!(r.aim.0 > 0.);
        r.step(Input {
            spell: Some(0),
            ..Default::default()
        });
        assert_eq!(r.aim_target, None);
    }
    #[test]
    fn book_cast_focuses_each_hotbar_slot_on_near_enemy() {
        for slot in 0..5 {
            let mut r = angled_room();
            let target = (r.px + 12., r.py - 8.);
            r.enemies[0].hp = 40;
            (r.enemies[0].x, r.enemies[0].y) = target;
            let mut book = [None; 5];
            book[slot] = Some(0);
            r.set_spellbook(book);
            r.step(Input {
                spell: Some(slot),
                ..Input::default()
            });
            assert!(
                r.effects
                    .iter()
                    .any(|e| (e.x - target.0).abs() < 0.01 && (e.y - target.1).abs() < 0.01)
            );
            assert_eq!(r.display_aim_target(), Some(0));
            r.step(Input::default());
            assert_eq!(r.display_aim_target(), Some(0));
            r.step(Input {
                ax: -1,
                ..Input::default()
            });
            assert_eq!(r.display_aim_target(), None);
        }
    }

    #[test]
    fn actual_aoe_uses_manual_or_falls_back_without_a_visible_lock() {
        for mode in 0..3 {
            let mut r = angled_room();
            r.set_spellbook([Some(0), None, None, None, None]);
            r.aim_manual = (-1., 0.);
            let origin = (r.px, r.py);
            r.enemies[1].hp = 0;
            if mode == 1 {
                r.auto_aim = false;
            }
            if mode == 2 {
                r.layout.cover.push(Rect {
                    x: 209,
                    y: 155,
                    w: 20,
                    h: 21,
                });
            }
            r.step(Input {
                spell: Some(0),
                ax: if mode == 0 { -1 } else { 0 },
                ..Input::default()
            });
            assert_eq!(r.display_aim_target(), None);
            assert!(
                r.effects
                    .iter()
                    .any(|e| e.x < origin.0 - 20. && (e.y - origin.1).abs() < 0.01)
            );
        }
    }
}

#[cfg(test)]
#[path = "guardian_stage_two_qa.rs"]
mod guardian_stage_two_qa;
