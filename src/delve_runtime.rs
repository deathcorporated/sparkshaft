// SPDX-License-Identifier: GPL-3.0-only
#[path = "delve_runtime/outpost_epilogue.rs"]
mod outpost_epilogue;
#[cfg(windows)]
#[path = "startup_intro.rs"]
mod startup_intro;
use crate::{
    controls::{Action as Bind, Controls},
    controls_paint::ControlsMenu,
    story_act_paint::{self, Page as StoryPage},
};
use crate::{
    delve_paint, hi_canvas, town_paint,
    town_runtime::{Action as TownAction, Keys as TownKeys, Town, TownSlot},
};
use bevy::{
    app::ScheduleRunnerPlugin,
    asset::{AssetPlugin, RenderAssetUsages},
    camera::{RenderTarget, ScalingMode},
    prelude::*,
    render::{
        render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages},
        view::screenshot::{Screenshot, save_to_disk},
    },
    window::{
        ExitCondition, Monitor, MonitorSelection, PrimaryMonitor, PrimaryWindow, WindowMode,
        WindowResolution,
    },
    winit::WinitPlugin,
};
use sparkshaft::story_act::{
    ACT_THREE_FILE, ACT_TWO_FILE, Act as StoryAct, Choice as StoryChoice, Observation, Recipient,
    Relay, Roster, SAVE_FILE as STORY_FILE,
};
use sparkshaft::story_expeditions::{
    Battle as StoryBattle, Case as StoryCase, Episode, Phase as StoryPhase,
    Progress as StoryExpeditions,
};
use sparkshaft::{
    delve::{CaseReward, Input, Mode, Run},
    delve_build::Build,
    difficulty_progress::DifficultyProgress,
    expedition_tools::Tool,
};
use sparkshaft::{
    town::{NPCS, Profile as TownProfile},
    town_contracts::CONTRACTS,
};
use std::path::PathBuf;
use std::time::Duration;
#[path = "guardian_desk_runtime.rs"]
mod guardian_desk_runtime;
#[path = "master_wave_a_runtime.rs"]
mod master_wave_a_runtime;
#[path = "masterwork_c_runtime.rs"]
mod masterwork_c_runtime;

#[derive(Clone, Copy, PartialEq, Eq)]
enum StartScope {
    FullGame,
    Expedition,
}

#[derive(Resource)]
struct ArenaPlay {
    case_receipts: sparkshaft::town_case_receipts::CaseReceipts,
    data_root: Option<PathBuf>,
    run: Run,
    guardian_desk: guardian_desk_runtime::Session,
    master_wave_a: master_wave_a_runtime::Session,
    master_c: masterwork_c_runtime::Session,
    file: Option<PathBuf>,
    profile_file: Option<PathBuf>,
    town: Town,
    story: StoryAct,
    relay: Relay,
    roster: Roster,
    watching: Observation,
    outpost_epilogue: outpost_epilogue::Circuit,
    story_exp: StoryExpeditions,
    story_battle: Option<StoryBattle>,
    story_return: Option<Run>,
    story_page: Option<StoryPage>,
    story_save_error: bool,
    home: bool,
    home_pulse: TownKeys,
    title_selected: usize,
    title_resumable: bool,
    difficulty_progress: DifficultyProgress,
    loadout: u8,
    loadout_menu: Option<usize>,
    melee_depot: melee_depot::Depot,
    training_yard: Option<training_yard::TrainingYard>,
    pair_menu: Option<delve_paint::pair_panel::PanelState>,
    last_permit: Option<u8>,
    resumed_checkpoint: bool,
    difficulty_choice: u8,
    difficulty_open: Option<StartScope>,
    difficulty_error: bool,
    difficulty_confirm: bool,
    bag_open: bool,
    bag_choice: usize,
    bag_notice: Option<&'static str>,
    bag_hover: Option<usize>,
    bag_drag: Option<usize>,
    bench_drag: Option<usize>,
    town_drag: Option<TownSlot>,
    loot_toast: Option<crate::case_toast::Toast>,
    payout: bool,
    contract_relic_receipt: Option<&'static str>,
    options: sparkshaft::options::Options,
    settings_file: Option<PathBuf>,
    controls: Controls,
    controls_menu: Option<ControlsMenu>,
    settings_error: bool,
    mouse_armed: bool,
    settings_open: bool,
    accessibility_menu: Option<accessibility_settings::Menu>,
    field_guide: Option<crate::field_guide::Guide>,
    settings_selected: usize,
    arcade_smoke: bool,
    inventory_smoke: bool,
    update_smoke: bool,
    story_trip_smoke: bool,
    pairs_smoke: bool,
    permits_smoke: bool,
    aim_smoke: bool,
    feedback_smoke: bool,
    grimoire_smoke: bool,
    town_smoke: bool,
    descent_smoke: bool,
    smoke: bool,
    stage: u8,
    hold: u8,
    frame: u32,
    shot: Option<&'static str>,
    cues: Vec<&'static str>,
    muted: bool,
    lag: f64,
    pulse: Input,
}
#[derive(Resource)]
struct Display {
    texture: Handle<Image>,
    target: Option<Handle<Image>>,
}

fn load_checkpoint(path: &std::path::Path) -> Option<Run> {
    decode_checkpoint(&std::fs::read_to_string(path).ok()?)
}

fn resume_checkpoint(path: &std::path::Path) -> Option<Run> {
    match std::fs::symlink_metadata(path) {
        // Once the new checkpoint exists it owns the profile. Falling back
        // to an old v8 after a failed read would reintroduce moved items.
        Ok(_) => return load_checkpoint(path),
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return None,
        Err(_) => (),
    }
    [
        "arena-checkpoint-v8.txt",
        "arena-checkpoint-v7.txt",
        "arena-checkpoint-v6.txt",
        "arena-checkpoint-v5.txt",
        "arena-checkpoint-v4.txt",
        "arena-checkpoint-v3.txt",
        "arena-checkpoint-v2.txt",
        "arena-checkpoint-v1.txt",
    ].into_iter().find_map(|prev| load_checkpoint(&path.with_file_name(prev)))
}
fn home(p: &mut ArenaPlay, message: Option<&'static str>) {
    p.home = true;
    p.pair_menu = None;
    master_wave_a_runtime::close(p);
    p.master_c.close();
    p.training_yard = None;
    p.accessibility_menu = None;
    p.story_page = None;
    p.story_save_error = false;
    p.watching = Observation::default();
    p.loadout_menu = None;
    p.melee_depot.close();
    p.bag_open = false;
    p.bag_drag = None;
    p.bench_drag = None;
    p.town_drag = None;
    p.loot_toast = None;
    p.town.reset_ui(message);
    p.town.resumable = p.file.as_deref().and_then(resume_checkpoint).is_some();
    p.title_resumable = p.town.resumable;
    p.home_pulse = TownKeys::default();
    p.pulse = Input::default();
    p.lag = 0.;
}
fn write_story_state(p: &mut ArenaPlay, name: &str, body: &str) -> bool {
    if let Some(path) = &p.file
        && let Err(err) = super::save_to(&path.with_file_name(name), body)
    {
        warn!("Could not save Second Whistle: {err}");
        p.story_save_error = true;
        return false;
    }
    p.story_save_error = false;
    true
}

fn set_story(p: &mut ArenaPlay, next: StoryAct) -> bool {
    if !write_story_state(p, STORY_FILE, &next.encode()) {
        return false;
    }
    p.story = next;
    true
}

fn set_relay(p: &mut ArenaPlay, next: Relay) -> bool {
    if !write_story_state(p, ACT_TWO_FILE, &next.encode()) {
        return false;
    }
    p.relay = next;
    true
}

fn set_roster(p: &mut ArenaPlay, next: Roster) -> bool {
    if !write_story_state(p, ACT_THREE_FILE, &next.encode()) {
        return false;
    }
    p.roster = next;
    true
}

fn roster_npc(p: &ArenaPlay) -> Option<Recipient> {
    if p.relay != Relay::Reported || p.town.whistle_page {
        return None;
    }
    let at = match p.town.dialog {
        Some(0) => Recipient::Foma,
        Some(6) => Recipient::Sonya,
        _ => return None,
    };
    let available = match p.roster {
        Roster::Warned(_, _) => true,
        Roster::Decided(_, target) => at == target || at == Recipient::Sonya,
        _ => at == Recipient::Sonya,
    };
    available.then_some(at)
}

fn observe_roster(p: &mut ArenaPlay, walking: bool) -> bool {
    if p.run.bench_ui || p.loot_toast.is_some() || p.bag_open {
        p.watching = Observation::default();
        return false;
    }
    let mut next = p.roster;
    if let Some(witness) = next.watch(&mut p.watching, &p.run, walking) {
        p.story_page = Some(StoryPage::RosterEvidence(witness));
        if set_roster(p, next) {
            p.cues.push("town-talk");
        }
        p.pulse = Input::default();
        p.lag = 0.;
        true
    } else {
        false
    }
}

fn available_battle(p: &ArenaPlay) -> Option<StoryCase> {
    if p.home || p.bag_open || p.run.bench_ui || p.loot_toast.is_some() {
        return None;
    }
    p.story_exp.available(p.roster, &p.run)
}

fn begin_battle(p: &mut ArenaPlay, case: StoryCase) {
    let (battle, run) = StoryBattle::start(case);
    p.story_return = Some(std::mem::replace(&mut p.run, run));
    p.story_battle = Some(battle);
    p.story_page = None;
    p.mouse_armed = false;
    p.pulse = Input::default();
    p.lag = 0.;
    p.cues.push("story-signal");
}

fn leave_battle(p: &mut ArenaPlay) {
    if let Some(run) = p.story_return.take() {
        p.run = run;
    }
    p.story_battle = None;
    p.mouse_armed = false;
    p.story_save_error = false;
    p.lag = 0.;
    p.pulse = Input::default();
}

fn complete_battle(p: &mut ArenaPlay, episode: Episode) -> bool {
    let done = match episode {
        Episode::Echo => p.story_exp.echo_done,
        Episode::Outpost => p.story_exp.outpost_done,
    };
    if done {
        return true;
    }
    if write_story_state(p, episode.file(), episode.encode()) {
        p.story_exp.mark(episode);
        true
    } else {
        false
    }
}

fn battle_controls(
    p: &mut ArenaPlay,
    keys: &ButtonInput<KeyCode>,
    enter: bool,
    delta: f64,
    pointer: Option<inventory_pointer::PointerFrame>,
) -> bool {
    let Some(battle) = p.story_battle.as_ref() else {
        return false;
    };
    let (phase, episode) = (battle.phase, battle.case.episode);
    let pressed = p.controls.snapshot(keys);
    if pressed.hit(Bind::Mute) {
        p.muted = !p.muted;
    }
    if Controls::cancel(keys) || phase == StoryPhase::Lost && enter {
        leave_battle(p);
        return true;
    }
    if phase == StoryPhase::Won {
        if enter && complete_battle(p, episode) {
            leave_battle(p);
        }
        return true;
    }
    let pointer = pointer.filter(|m| {
        m.held
            && !m.released
            && m.point.is_some()
            && matches!(
                phase,
                StoryPhase::Sweep | StoryPhase::Shielded | StoryPhase::Grounded
            )
    });
    if let Some(mouse) = pointer {
        if mouse.pressed {
            p.mouse_armed = true;
        }
    } else {
        p.mouse_armed = false;
    }
    let axis = |plus, minus| pressed.axis(plus, minus);
    p.run.auto_aim = p.options.auto_aim;
    p.run.show_target = p.options.target_marker;
    p.run.ui_hints = p.options.hints;
    p.pulse.dodge |= pressed.hit(Bind::Dodge);
    p.pulse.tool |= pressed.hit(Bind::Tool);
    p.lag += delta.min(0.10);
    while p.lag >= 1. / 60. {
        p.lag -= 1. / 60.;
        let battle = p.story_battle.as_mut().expect("live story battle");
        let before = battle.phase;
        let attack = p.run.attack_count;
        let hp = p.run.hp;
        let tool = std::mem::take(&mut p.pulse.tool);
        let mech = tool && p.run.mech_interaction_available();
        let (ax, ay) = (
            axis(Bind::AimRight, Bind::AimLeft),
            axis(Bind::AimDown, Bind::AimUp),
        );
        let cursor = pointer.filter(|_| p.mouse_armed).and_then(|m| m.point);
        let pointer_aim = cursor
            .filter(|_| (ax, ay) == (0, 0))
            .map(|(x, y)| (x as f32 - p.run.px, y as f32 - p.run.py));
        let input = Input {
            dx: axis(Bind::MoveRight, Bind::MoveLeft),
            dy: axis(Bind::MoveDown, Bind::MoveUp),
            ax,
            ay,
            fire: pressed.hit(Bind::Fire) || cursor.is_some(),
            pointer_aim,
            dodge: std::mem::take(&mut p.pulse.dodge),
            tool: tool && !mech,
            mech,
            ..default()
        };
        battle.step(&mut p.run, input);
        let after = battle.phase;
        if attack != p.run.attack_count {
            p.cues.push("forge-impulse");
        }
        if hp > p.run.hp {
            p.cues.push("forge-hit");
        }
        if before != after {
            if !matches!(
                after,
                StoryPhase::Sweep | StoryPhase::Shielded | StoryPhase::Grounded
            ) {
                p.mouse_armed = false;
            }
            if after == StoryPhase::Won {
                complete_battle(p, episode);
                p.cues.push("town-win");
            } else if after == StoryPhase::Grounded {
                p.cues.push("forge-shatter");
            }
            break;
        }
    }
    true
}

fn story_interaction(home: bool, mode: Mode) -> Bind {
    if home {
        Bind::TownTalk
    } else if mode == Mode::Fork {
        Bind::ForkInteract
    } else {
        Bind::Interact
    }
}

fn story_controls(p: &mut ArenaPlay, keys: &ButtonInput<KeyCode>, enter: bool) -> bool {
    use KeyCode::*;
    if let Some(page) = p.story_page {
        if keys.just_pressed(Escape)
            || matches!(
                page,
                StoryPage::Signal | StoryPage::RelayDevice(_) | StoryPage::RosterEvidence(_)
            ) && enter
        {
            p.story_page = None;
            p.story_save_error = false;
        } else if let StoryPage::BattleOffer(case) = page {
            if enter && available_battle(p) == Some(case) {
                begin_battle(p, case);
            }
        } else if let StoryPage::RosterTown(at) = page {
            let mut next = p.roster;
            let changed = if enter {
                next.begin(p.relay) || next.deliver(at)
            } else if keys.just_pressed(Digit1) {
                next.warn(Recipient::Sonya)
            } else if keys.just_pressed(Digit2) {
                next.warn(Recipient::Foma)
            } else {
                false
            };
            if changed {
                set_roster(p, next);
            }
        } else if page == StoryPage::RelayFoma && enter {
            let mut relay = p.relay;
            if relay.begin(p.story) || relay.report(p.story) {
                set_relay(p, relay);
            }
        } else if page == StoryPage::Foma {
            let mut next = p.story;
            let changed = if enter {
                next.accept()
            } else if keys.just_pressed(Digit1) {
                next.resolve(StoryChoice::SoundIt)
            } else if keys.just_pressed(Digit2) {
                next.resolve(StoryChoice::KeepIt)
            } else {
                false
            };
            if changed && set_story(p, next) && next == StoryAct::Resolved(StoryChoice::SoundIt) {
                p.cues.push("story-signal");
            }
        }
        return true;
    }
    let interact = story_interaction(p.home, p.run.mode);
    if !p.controls.just(keys, interact) {
        return false;
    }
    if p.home && outpost_epilogue::talk(p) {
        return true;
    }
    if p.home
        && let Some(at) = roster_npc(p)
    {
        p.story_page = Some(StoryPage::RosterTown(at));
    } else if p.home && p.town.dialog == Some(0) && !p.town.whistle_page {
        p.story_page = Some(if p.story.ending().is_some() {
            StoryPage::RelayFoma
        } else {
            StoryPage::Foma
        });
    } else if let Some(case) = available_battle(p).filter(|c| c.near_portal(&p.run)) {
        p.story_page = Some(StoryPage::BattleOffer(case));
    } else if !p.home && !p.run.bench_ui && p.loot_toast.is_none() {
        let mut next = p.story;
        if next.take_membrane(&p.run) {
            p.story_page = Some(StoryPage::Signal);
            if set_story(p, next) {
                p.cues.push("story-signal");
            }
        } else {
            let mut relay = p.relay;
            let Some(device) = relay.press(p.story, &p.run) else {
                return false;
            };
            p.story_page = Some(StoryPage::RelayDevice(device));
            if p.relay != relay && set_relay(p, relay) {
                p.cues.push(if relay == Relay::Grounded {
                    "forge-confirm"
                } else {
                    "story-signal"
                });
            }
        }
    } else {
        return false;
    }
    p.pulse = Input::default();
    p.home_pulse = TownKeys::default();
    p.lag = 0.;
    true
}

fn try_save_town(p: &ArenaPlay) -> std::io::Result<()> {
    let Some(path) = &p.profile_file else {
        return Ok(());
    };
    let mut body = format!(
        "{}{}\n{}\n{}\n{}\n{}\n{}\n{}\ngear1 {}\n",
        p.town.profile.encode(),
        p.town.master.encode(),
        p.town.master_built,
        p.town.descent.encode(),
        p.town.artifacts.encode(),
        p.town.hero.encode(),
        p.town.academy.encode(),
        p.difficulty_progress.encode(),
        p.loadout
    );
    if !p.case_receipts.is_empty() {
        body.push_str(&p.case_receipts.encode());
        body.push('\n');
    }
    super::save_to(path, &body)
}

fn save_town(p: &mut ArenaPlay) {
    if let Err(err) = try_save_town(p) {
        p.town.message = Some("НЕ УДАЛОСЬ СОХРАНИТЬ ГОРОДОК");
        warn!("Could not save town profile: {err}");
    }
}
fn fresh_expedition(difficulty: u8) -> Run {
    let mut run = Run::new();
    run.difficulty = difficulty.clamp(1, 9);
    run.run_seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64
        | 1;
    run.step(Input {
        confirm: true,
        ..default()
    });
    run
}

fn start_full_game(p: &mut ArenaPlay) -> std::io::Result<()> {
    let base = p.data_root.as_ref().ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "нет каталога пользовательских данных",
        )
    })?;
    let run = fresh_expedition(1);
    let dir = crate::save_slots::start(base, &checkpoint(&run))?;
    p.file = Some(dir.join(crate::save_slots::ARENA));
    p.profile_file = Some(dir.join(crate::save_slots::TOWN));
    p.guardian_desk = guardian_desk_runtime::Session::load(p.file.as_deref(), false);
    p.master_wave_a = master_wave_a_runtime::Session::load(p.file.as_deref());
    p.master_c = masterwork_c_runtime::Session::load(p.file.as_deref());
    p.town = Town::default();
    p.case_receipts.clear();
    p.story = StoryAct::default();
    p.relay = Relay::default();
    p.roster = Roster::default();
    p.story_exp = StoryExpeditions::default();
    p.outpost_epilogue = outpost_epilogue::Circuit::default();
    p.story_battle = None;
    p.story_return = None;
    p.watching = Observation::default();
    p.story_page = None;
    p.story_save_error = false;
    p.loadout = 0;
    p.loadout_menu = None;
    p.melee_depot = melee_depot::Depot::default();
    p.pair_menu = None;
    p.last_permit = None;
    p.resumed_checkpoint = false;
    p.difficulty_progress = DifficultyProgress::default();
    p.run = run;
    p.title_selected = 0;
    p.title_resumable = true;
    p.town.resumable = true;
    p.home_pulse = TownKeys::default();
    p.bag_open = false;
    p.bag_choice = 0;
    p.bag_notice = None;
    enter_run(p, TownAction::New, false);
    Ok(())
}

fn selector_progress(p: &ArenaPlay, scope: StartScope) -> DifficultyProgress {
    if scope == StartScope::FullGame {
        DifficultyProgress::default()
    } else {
        p.difficulty_progress
    }
}

fn open_difficulty(p: &mut ArenaPlay, scope: StartScope) {
    p.difficulty_open = Some(scope);
    p.difficulty_confirm = false;
    p.difficulty_error = false;
    p.difficulty_choice = p
        .difficulty_choice
        .clamp(1, selector_progress(p, scope).highest_unlocked());
}
fn apply_town(p: &mut ArenaPlay, act: TownAction) {
    match act {
        TownAction::None => return,
        TownAction::Title => {
            p.home = false;
            p.run = Run::new();
            return;
        }
        TownAction::Resume => {
            if let Some(r) = p.file.as_deref().and_then(resume_checkpoint) {
                p.run = r;
                if p.run.run_seed == 0 {
                    p.run.run_seed = LEGACY_CAMPAIGN_SEED;
                    if p.run.layout.rest {
                        p.run.special_room = 2;
                    }
                }
            } else {
                p.town.resumable = false;
                p.town.message = Some("ВЫЛАЗКА НЕ НАЙДЕНА");
                return;
            }
        }
        TownAction::New => {
            if !p.difficulty_progress.unlocked(p.difficulty_choice) {
                return;
            }
            p.run = fresh_expedition(p.difficulty_choice);
            field_loadout::prepare(&mut p.run, p.loadout, p.difficulty_progress);
        }
        TownAction::Contract(index) => {
            if let Some(r) = Run::from_contract(index) {
                p.run = r;
            } else {
                return;
            }
        }
        TownAction::Trial(n) => {
            if !p.town.descent.unlocked {
                return;
            }
            if let Some(r) = Run::from_trial(n) {
                p.run = r;
            } else {
                return;
            }
        }
        TownAction::Lesson(n) => {
            if !p.town.academy.can_start(n, p.town.hero.level())
                || p.town.hero.school.is_none()
                || p.town.hero.slots.iter().all(Option::is_none)
            {
                return;
            }
            if let Some(run) = Run::from_trial(n + 7) {
                p.run = run;
            } else {
                return;
            }
        }
        TownAction::Endless => {
            if !p.town.descent.unlocked {
                return;
            }
            p.run = Run::from_endless();
        }
    }
    enter_run(p, act, true);
}

fn enter_run(p: &mut ArenaPlay, act: TownAction, write_checkpoint: bool) {
    p.home = false;
    p.loadout_menu = None;
    p.bag_open = false;
    p.bag_drag = None;
    p.bench_drag = None;
    p.town_drag = None;
    p.melee_depot.close();
    p.run.melee_loadout = p.melee_depot.equipped;
    p.run.melee_secondary = p.melee_depot.secondary;
    p.run.melee_active = false;
    p.pair_menu = None;
    pair_setup::prepare(p, act == TownAction::Resume);
    p.resumed_checkpoint = act == TownAction::Resume;
    if p.resumed_checkpoint {
        // Loaded (and normalized) the active campaign checkpoint before reconciling.
        reconcile_case_receipt(p);
    }
    p.master_wave_a.apply(&mut p.run);
    p.master_c.apply(&mut p.run);
    p.last_permit = None;
    p.payout = false;
    p.contract_relic_receipt = None;
    p.pulse = Input::default();
    p.lag = 0.;
    if p.run.is_campaign() || p.run.endless_floor > 0 {
        [p.run.hub_dodge, p.run.hub_medic] = p.town.profile.ranks;
        p.run.master_stock = p.town.master.clone();
        p.run.master_built = p.town.master_built;
        p.run.equip_hero(p.town.artifacts.clone());
        if matches!(act, TownAction::New | TownAction::Endless) {
            p.run.hp = p.run.max_hp();
            p.run.entry_hp = p.run.hp;
        }
        if write_checkpoint
            && act == TownAction::New
            && let Err(err) = try_save_field(p)
        {
            warn!("Could not save new expedition: {err}");
        }
    }
    let prepared = if p.town.hero.level() >= 5 && p.town.hero.school.is_some() {
        p.town.hero.slots
    } else {
        [None; 5]
    };
    p.run.auto_aim = p.options.auto_aim;
    p.run.set_spellbook(prepared);
    p.run.magic_mastery = p.town.academy.mastery();
    p.cues.push("exit");
}

fn reward_after_tick(p: &mut ArenaPlay, before: Mode) -> bool {
    if before != Mode::Fight || !matches!(p.run.mode, Mode::Reward | Mode::Fork | Mode::Won) {
        return false;
    }
    if let Some(id) = p.run.contract {
        if p.run.mode == Mode::Won {
            p.payout = p.town.profile.claim_contract(id, CONTRACTS[id].reward);
            let previous = p.town.master.relics;
            let relic = p.town.master.grant_contract(id);
            if relic {
                let mask = previous.iter().zip(p.town.master.relics).enumerate()
                    .fold(0u8, |mask, (n, (&old, new))| mask | (u8::from(new > old) << n));
                p.contract_relic_receipt = match mask {
                    1 => Some("ПОЛУЧЕН СИНИЙ ОСКОЛОК. ГРИГ: F, G."),
                    2 => Some("ПОЛУЧЕНА СТАРАЯ ЗАВОДЬ. ГРИГ: F, G."),
                    4 => Some("ПОЛУЧЕНО МЕДНОЕ ЗЕРНО. ГРИГ: F, G."),
                    8 => Some("ПОЛУЧЕНО ЯДРО СТРАЖА. ГРИГ: F, G."),
                    0 => None,
                    _ => Some("ПОЛУЧЕНЫ РЕЛИКВИИ СВЕРХКРАФТА. ГРИГ: F, G."),
                };
            }
            let artifact = p.town.artifacts.grant_contract(id);
            let xp = p.town.hero.award_contract(id)
                | p.town.hero.recognize_completion(
                    p.town.descent.unlocked,
                    p.town.profile.completed.count_ones(),
                    false,
                );
            if p.payout || relic || artifact || xp {
                p.cues.push("town-win");
                return true;
            }
        }
        return false;
    }
    if let Some(id) = p.run.trial {
        if p.run.mode != Mode::Won {
            return false;
        }
        if id >= 7 {
            let lesson = id - 7;
            if p.town.academy.claim(lesson) {
                let cap = sparkshaft::hero_progress::Progress::threshold(30);
                p.town.hero.xp = p
                    .town
                    .hero
                    .xp
                    .saturating_add(sparkshaft::academy::LESSONS[lesson].reward)
                    .min(cap);
                p.payout = true;
                p.cues.push("town-win");
                return true;
            }
        } else if p.town.hero.award_guardian(id) {
            p.payout = true;
            p.cues.push("town-win");
            return true;
        }
        return false;
    }
    if p.run.endless_floor > 0 {
        let xp = p.town.hero.award_endless(p.run.endless_floor);
        if p.town.descent.record(p.run.endless_floor) || xp {
            p.cues.push("town-buy");
            return true;
        }
        return false;
    }
    let depth = p.run.room + 1;
    let xp = p
        .town
        .hero
        .award_campaign(depth, p.run.route == 1, p.run.layout.boss);
    p.run.set_pair_unlocked(true);
    let final_campaign = p.run.mode == Mode::Won
        && p.run.is_campaign()
        && depth == sparkshaft::delve_layout::ROOM_COUNT
        && p.run.layout.boss;
    let difficulty_clear = final_campaign
        && if p.resumed_checkpoint {
            p.difficulty_progress.record_resumed_clear(p.run.difficulty)
        } else {
            p.difficulty_progress.record_clear(p.run.difficulty)
        };
    if difficulty_clear {
        p.last_permit = Some(p.run.difficulty);
        p.cues.push("town-win");
    }
    let finale = p.run.mode == Mode::Won && p.town.descent.unlock();
    let catchup = p.town.hero.recognize_completion(
        p.town.descent.unlocked,
        p.town.profile.completed.count_ones(),
        false,
    );
    let artifact = p.town.artifacts.grant_depth(depth);
    let tokens = p.town.profile.claim_depth(depth);
    let relic = p.run.layout.boss && p.town.master.grant_boss(depth);
    if relic {
        p.run.master_stock = p.town.master.clone();
    }
    if tokens || relic {
        p.cues.push("town-buy");
    }
    tokens || relic || finale || artifact || xp || catchup || difficulty_clear
}

const LEGACY_CAMPAIGN_SEED: u64 = 0x5cb67ad4b21c32e1;

fn case_receipt_key(p: &ArenaPlay) -> Option<sparkshaft::town_case_receipts::CaseKey> {
    use sparkshaft::town_case_receipts::CaseKey;
    if p.file.is_none() || !p.run.is_campaign() || !p.run.has_case() {
        return None;
    }
    let r = &p.run;
    // Old checkpoints normalize zero on Continue before the first claim.
    let seed = if r.run_seed == 0 { LEGACY_CAMPAIGN_SEED } else { r.run_seed };
    CaseKey::new(seed, r.difficulty, r.room, r.route)
}

fn reconcile_case_receipt(p: &mut ArenaPlay) -> bool {
    if !case_receipt_key(p).is_some_and(|key| p.case_receipts.contains(key)) {
        return false;
    }
    p.run.case_taken = true;
    p.run.pending_case = None;
    p.loot_toast = None;
    if let Err(err) = try_save_field(p) {
        warn!("Could not reconcile committed case in arena checkpoint: {err}");
    }
    true
}

fn try_save_field(p: &mut ArenaPlay) -> std::io::Result<()> {
    if p.run.is_campaign()
        && matches!(p.run.mode, Mode::Fight | Mode::Fork)
        && let Some(file) = &p.file
    {
        super::save_to(file, &checkpoint(&p.run))?;
        if file.file_name().is_some_and(|name| name == crate::save_slots::ARENA)
            && !p.case_receipts.is_empty()
        {
            // A successful canonical checkpoint replacement supersedes all older
            // resumable states: Continue never falls back while it exists.
            // Keep the only possible still-unsettled current claim.
            let unresolved = (!p.run.case_taken)
                .then(|| case_receipt_key(p))
                .flatten()
                .filter(|&key| p.case_receipts.contains(key));
            p.case_receipts.clear();
            if let Some(key) = unresolved {
                p.case_receipts.insert(key);
            }
        }
    }
    Ok(())
}
fn save_field(p: &mut ArenaPlay) {
    if let Err(err) = try_save_field(p) {
        warn!("Could not save room inventory: {err}");
    }
}
fn reserve_case_reward(p: &ArenaPlay, preferred: CaseReward, amount: u16) -> CaseReward {
    let hp = p.run.hp < p.run.max_hp();
    let xp = p.town.hero.xp < sparkshaft::hero_progress::Progress::threshold(30);
    let tokens = p.town.profile.tokens < 9999;
    match preferred {
        CaseReward::Health(_) if hp => CaseReward::Health(2),
        CaseReward::Experience(_) if xp => CaseReward::Experience(35),
        _ if tokens => CaseReward::Tokens(amount),
        _ if xp => CaseReward::Experience(35),
        _ if hp => CaseReward::Health(2),
        _ => CaseReward::Tokens(amount),
    }
}
fn apply_case_resource(
    p: &mut ArenaPlay,
    stock: CaseReward,
) -> (crate::case_toast::Item, bool, bool) {
    use crate::case_toast::Item;
    match stock {
        CaseReward::Health(n) => {
            let actual = p.run.max_hp().saturating_sub(p.run.hp).min(n);
            p.run.hp += actual;
            (Item::Health(actual), actual > 0, false)
        }
        CaseReward::Experience(n) => {
            let cap = sparkshaft::hero_progress::Progress::threshold(30);
            let actual = cap.saturating_sub(p.town.hero.xp).min(n);
            p.town.hero.xp += actual;
            (Item::Experience(actual), actual > 0, actual > 0)
        }
        CaseReward::Tokens(n) => {
            let actual = 9999u16.saturating_sub(p.town.profile.tokens).min(n);
            p.town.profile.tokens += actual;
            (Item::Tokens(actual), actual > 0, actual > 0)
        }
        _ => unreachable!("cache reward that is not a resource"),
    }
}
fn choose_cache_reward(p: &ArenaPlay) -> CaseReward {
    let (mut drop, rng) = p.run.chest_roll();
    if drop == 0 && p.town.hero.school.is_none() {
        drop = 5;
    }
    match drop {
        0 => {
            let hero = &p.town.hero;
            let base = u16::from(hero.school.unwrap()) * 30;
            let tier = usize::from(hero.tier()) * 10;
            (0..tier)
                .map(|k| base + ((rng as usize + k) % tier) as u16)
                .find(|&id| !hero.knows(id) && !hero.is_scrapped(id))
                .map_or_else(
                    || reserve_case_reward(p, CaseReward::Experience(35), 3),
                    CaseReward::Spell,
                )
        }
        1 => {
            let pool = sparkshaft::gun_catalog::GUNS
                .iter()
                .enumerate()
                .filter(|&(i, g)| i >= 3 && g.unlock <= p.run.room + 4)
                .map(|(i, _)| i as sparkshaft::gun_catalog::GunId)
                .collect::<Vec<_>>();
            CaseReward::Gun(sparkshaft::gun_catalog::case_gun_from_roll(&pool, rng)
                .unwrap_or((rng % 3) as sparkshaft::gun_catalog::GunId))
        }
        2 => (0..3)
            .map(|i| (rng as usize + i) % 3)
            .find(|&i| p.town.master.recipes & (1 << i) == 0)
            .map_or_else(
                || reserve_case_reward(p, CaseReward::Tokens(5), 5),
                CaseReward::Blueprint,
            ),
        3 => CaseReward::Coupler,
        4 => reserve_case_reward(p, CaseReward::Health(2), 3),
        _ => reserve_case_reward(p, CaseReward::Tokens(3), 3),
    }
}
fn resolve_case(p: &mut ArenaPlay) {
    use crate::case_toast::{Item, Outcome, Toast};
    let a = std::mem::take(&mut p.run.case_action);
    // F during the reel only advances the presentation, never opens another case.
    if a == 1
        && p.loot_toast
            .as_mut()
            .is_some_and(|toast| toast.skip(&p.run, p.options.reduced))
    {
        return;
    }
    if p.run.case_taken || !p.run.has_case() || a == 0 {
        return;
    }
    if reconcile_case_receipt(p) {
        return;
    }
    let stock = p.run.pending_case.unwrap_or_else(|| choose_cache_reward(p));
    // Guns and couplers live entirely in the arena checkpoint. Keep these
    // claims retryable if its atomic write fails; town-backed rewards are separate.
    let inventory_before = matches!(stock, CaseReward::Gun(_) | CaseReward::Coupler)
        .then(|| p.run.inventory_snapshot());
    let case_taken_before = p.run.case_taken;
    let town_before = matches!(
        stock,
        CaseReward::Spell(_)
            | CaseReward::Blueprint(_)
            | CaseReward::Experience(_)
            | CaseReward::Tokens(_)
    )
    .then(|| {
        (
            p.town.hero.clone(),
            p.town.profile.tokens,
            p.town.master.clone(),
            p.run.master_stock.clone(),
        )
    });
    p.run.pending_case = Some(stock);
    let (item, received, persistent, outcome) = match stock {
        CaseReward::Spell(id) => {
            let hero = &mut p.town.hero;
            let cap = sparkshaft::hero_progress::Progress::threshold(30);
            let before_xp = hero.xp;
            let duplicate = hero.knows(id) || hero.is_scrapped(id);
            let (got, outcome) = if a == 2 && before_xp >= cap {
                (false, Outcome::NoEffect)
            } else if a == 2 && duplicate {
                // Salvage the copy in the case, never remove an already learned spell.
                hero.xp = hero
                    .xp
                    .saturating_add(24 * u64::from(id % 30 / 10 + 1))
                    .min(cap);
                (true, Outcome::Scrapped(hero.xp - before_xp))
            } else if a == 2 && hero.scrap(id) {
                (true, Outcome::Scrapped(hero.xp - before_xp))
            } else if a != 2 && hero.learn(id) {
                (true, Outcome::Received)
            } else if duplicate {
                (false, Outcome::Known)
            } else {
                (false, Outcome::Full)
            };
            (Item::Spell(id), got, got, outcome)
        }
        CaseReward::Gun(id) => {
            let got = p.run.place_found_gun(id);
            (
                Item::Gun(id),
                got,
                false,
                if got {
                    Outcome::Received
                } else {
                    Outcome::Full
                },
            )
        }
        CaseReward::Blueprint(id) => {
            let first = p.town.master.recipes & (1 << id) == 0;
            if first {
                p.town.master.recipes |= 1 << id;
                p.run.master_stock = p.town.master.clone();
                (Item::Blueprint(id), true, true, Outcome::Received)
            } else if a == 2 {
                let (tokens, got, persistent) = apply_case_resource(p, CaseReward::Tokens(5));
                if let Item::Tokens(n) = tokens
                    && got
                {
                    (Item::Blueprint(id), true, persistent, Outcome::Exchanged(n))
                } else {
                    (Item::Blueprint(id), false, false, Outcome::Known)
                }
            } else {
                (Item::Blueprint(id), false, false, Outcome::Known)
            }
        }
        CaseReward::Coupler if p.run.upgrade_kits < 4 => {
            p.run.upgrade_kits += 1;
            (Item::Coupler, true, false, Outcome::Received)
        }
        CaseReward::Coupler => (Item::Coupler, false, false, Outcome::Full),
        _ => {
            let (item, received, persistent) = apply_case_resource(p, stock);
            (
                item,
                received,
                persistent,
                if received {
                    Outcome::Received
                } else {
                    Outcome::NoEffect
                },
            )
        }
    };
    p.run.field_notice = 0;
    if persistent {
        let key = case_receipt_key(p);
        let mut inserted = false;
        // Town is the single authority for these grants. Save the claim receipt
        // next to the changed value in one atomic replacement before closing the case.
        let committed = if p.file.is_some() && p.profile_file.is_none() {
            false // Cannot mistake an ephemeral town return for a durable grant.
        } else if let Some(key) = key {
            inserted = p.case_receipts.insert(key);
            inserted
        } else {
            !p.run.is_campaign() || p.file.is_none()
        };
        let result = if committed {
            try_save_town(p)
        } else {
            Err(std::io::Error::other("invalid or full campaign case receipt ledger"))
        };
        if let Err(err) = result {
            warn!("Could not commit town-backed case grant: {err}");
            if inserted && let Some(key) = key {
                p.case_receipts.remove(key);
            }
            if let Some((hero, tokens, master, run_master)) = town_before {
                p.town.hero = hero;
                p.town.profile.tokens = tokens;
                p.town.master = master;
                p.run.master_stock = run_master;
            }
            // Freeze a newly rolled stock too if the arena is still writable.
            // A previously persisted pending key stays unchanged either way.
            save_field(p);
            p.loot_toast = Some(Toast::new(&p.run, item, Outcome::WriteFailed, true));
            return;
        }
    }
    if received {
        p.run.case_taken = true;
        p.run.pending_case = None;
    }
    // A blocked pickup must still survive leaving for town or restarting the app.
    if let Some(snapshot) = inventory_before {
        if let Err(err) = try_save_field(p) {
            warn!("Could not commit cache inventory: {err}");
            p.run.restore_inventory(snapshot);
            p.run.case_taken = case_taken_before;
            p.run.pending_case = Some(stock);
            p.loot_toast = Some(Toast::new(&p.run, item, Outcome::WriteFailed, true));
            return;
        }
    } else {
        save_field(p);
    }
    p.loot_toast = Some(Toast::new(&p.run, item, outcome, p.options.reduced));
    if received {
        p.cues.push("upgrade");
    }
}

fn cache_token(stock: Option<CaseReward>) -> String {
    match stock {
        None => "-".into(),
        Some(CaseReward::Spell(id)) => format!("s{id}"),
        Some(CaseReward::Gun(id)) => format!("g{id}"),
        Some(CaseReward::Blueprint(id)) => format!("b{id}"),
        Some(CaseReward::Coupler) => "m".into(),
        Some(CaseReward::Health(n)) => format!("h{n}"),
        Some(CaseReward::Tokens(n)) => format!("t{n}"),
        Some(CaseReward::Experience(n)) => format!("e{n}"),
    }
}

fn decode_cache_token(token: &str, gun_count: usize) -> Option<Option<CaseReward>> {
    if token == "-" {
        return Some(None);
    }
    if token == "m" {
        return Some(Some(CaseReward::Coupler));
    }
    if !token.is_ascii() || token.len() < 2 {
        return None;
    }
    let (prefix, amount) = token.split_at(1);
    let n: u16 = amount.parse().ok()?;
    let item = match prefix {
        "s" if sparkshaft::magic_catalog::spell(n).is_some() => CaseReward::Spell(n),
        "g" if usize::from(n) < gun_count => CaseReward::Gun(n),
        "b" if usize::from(n) < sparkshaft::supercraft::MASTERWORKS.len() => {
            CaseReward::Blueprint(n as usize)
        }
        "h" if (1..=2).contains(&n) => CaseReward::Health(n as u8),
        "t" if (1..=5).contains(&n) => CaseReward::Tokens(n),
        "e" if (1..=35).contains(&n) => CaseReward::Experience(u64::from(n)),
        _ => return None,
    };
    (cache_token(Some(item)) == token).then_some(Some(item))
}
fn decode_checkpoint(src: &str) -> Option<Run> {
    decode_checkpoint_in_catalog(src, sparkshaft::gun_catalog::GUNS.len())
}

fn decode_checkpoint_in_catalog(src: &str, catalog_len: usize) -> Option<Run> {
    use sparkshaft::{delve_build::RANKS, gun_catalog};
    if src.len() > 1024 {
        return None;
    }
    let mut parts = src.split_whitespace();
    let v = match parts.next()? {
        "sparkshaft-arena-1" => 1,
        "sparkshaft-arena-2" => 2,
        "sparkshaft-arena-3" => 3,
        "sparkshaft-arena-4" => 4,
        "sparkshaft-arena-5" => 5,
        "sparkshaft-arena-6" => 6,
        "sparkshaft-arena-7" => 7,
        "sparkshaft-arena-8" => 8,
        "sparkshaft-arena-9" => 9,
        _ => return None,
    };
    let v2 = v >= 2;
    let gun_count = if v >= 8 {
        catalog_len
    } else {
        catalog_len.min(gun_catalog::LEGACY_GUN_COUNT)
    };
    let room: usize = parts.next()?.parse().ok()?;
    let route: u8 = parts.next()?.parse().ok()?;
    let hp = parts.next()?.parse().ok()?;
    let weapon: usize = parts.next()?.parse().ok()?;
    let spells: u8 = parts.next()?.parse().ok()?;
    if weapon >= 3 || spells >= (1 << 5) {
        return None;
    }
    let mut build = Build::default();
    let mask = parts.next()?;
    if mask.len() != build.owned.len() {
        return None;
    }
    let forge = if v2 { Some(parts.next()?) } else { None };
    let post_clear = if v2 {
        match parts.next()? {
            "1" => true,
            "0" => false,
            _ => return None,
        }
    } else {
        false
    };
    let mut gun_ids = [0, 1, 2];
    if v >= 3 {
        for id in &mut gun_ids {
            *id = gun_catalog::parse_id(parts.next()?, gun_count)?;
        }
    }
    let mut masters = [255; 3];
    if v >= 3 {
        for id in &mut masters {
            *id = parts.next()?.parse().ok()?;
            if *id >= 3 && *id != 255 {
                return None;
            }
        }
    }
    let mut kits = 0;
    let mut spare = [None; 4];
    let (difficulty, seed, looted) = if v >= 4 {
        let d: u8 = parts.next()?.parse().ok()?;
        let seed = parts.next()?.parse::<u64>().ok()?;
        let loot = match parts.next()? {
            "0" => false,
            "1" => true,
            _ => return None,
        };
        kits = parts.next()?.parse::<u8>().ok()?;
        if !(1..=9).contains(&d) || kits > 4 || route > 3 {
            return None;
        }
        for slot in &mut spare {
            let token = parts.next()?;
            *slot = if v >= 8 {
                gun_catalog::parse_slot(token, gun_count)?
            } else {
                let old = token.parse::<u8>().ok()?;
                if old == u8::MAX {
                    None
                } else {
                    Some(gun_catalog::parse_id(token, gun_count)?)
                }
            };
        }
        (d, seed, loot)
    } else {
        (1, 0, false)
    };
    let pending = if v >= 5 {
        decode_cache_token(parts.next()?, gun_count)?
    } else {
        None
    };
    let gear = if v >= 6 {
        let encoded_mech = parts.next()?;
        let wave_cd = parts.next()?.parse::<u16>().ok()?;
        if wave_cd > sparkshaft::delve::mech::WAVE_COOLDOWN {
            return None;
        }
        let tool = parts.next()?.parse::<u8>().ok()?;
        let used = match parts.next()? {
            "0" => false,
            "1" => true,
            _ => return None,
        };
        if used && tool == 0 {
            return None;
        }
        Some((encoded_mech, wave_cd, tool, used))
    } else {
        None
    };
    let mut spare_meta = [None; 4];
    if v >= 7 {
        use sparkshaft::delve::inventory_arena::ArenaStoredGun;
        for (metadata, id) in spare_meta.iter_mut().zip(spare) {
            *metadata = ArenaStoredGun::decode_in_catalog(parts.next()?, id, gun_count)?;
        }
    }
    let mut equipped_models = [None; 2];
    let mut crate_taken = false;
    if v >= 9 {
        for models in &mut equipped_models {
            let token = parts.next()?;
            if token != "-" {
                let mut values = token.split('.');
                let mut ids = [0; 3];
                for id in &mut ids {
                    let value = values.next()?;
                    *id = gun_catalog::parse_id(value, gun_count)?;
                    if id.to_string() != value { return None; }
                }
                if values.next().is_some() { return None; }
                *models = Some(ids);
            }
        }
        crate_taken = match parts.next()? { "0" => false, "1" => true, _ => return None };
    }
    if parts.next().is_some() {
        return None;
    }
    for (flag, n) in build.owned.iter_mut().zip(mask.bytes()) {
        *flag = match n {
            b'1' => true,
            b'0' => false,
            _ => return None,
        };
    }
    let earned_depth = room + usize::from(post_clear);
    if v < 4 && build.owned_count() > earned_depth
        || build.owned.iter().enumerate().any(|(i, b)| {
            *b && (Build::unlock_room(i).is_none_or(|gate| gate > earned_depth)
                || (i % RANKS != 0 && !build.owned[i - 1]))
        })
    {
        return None;
    }
    let mut run = Run::from_checkpoint(room, route.min(2), build, hp)?;
    if v >= 4 {
        run.resume_seeded(room, route, difficulty, seed);
    } else if route > 2 {
        return None;
    }
    if pending.is_some() && (looted || !run.has_case()) {
        return None;
    }
    run.case_taken = looted;
    run.pending_case = pending;
    run.upgrade_kits = kits;
    run.spare_guns = spare;
    run.spare_gun_meta = spare_meta;
    if let Some(forge) = forge {
        let parked = spare_meta.into_iter().flatten().map(|g| g.gun);
        run.fusion = if v >= 9 {
            sparkshaft::delve_forge::Fusion::decode_independent(forge, parked)?
        } else {
            sparkshaft::delve_forge::Fusion::decode_with_parked(forge, parked)?
        };
    }
    if v >= 9 {
        for (gun, models) in run.fusion.slots.into_iter().zip(equipped_models) {
            match (gun, models) {
                (Some(g), Some(m)) if m[g.weapon.index()] == gun_ids[g.weapon.index()] => (),
                (None, None) => (),
                _ => return None,
            }
        }
        run.equipped_gun_models = equipped_models;
        run.field_crate_taken = crate_taken;
    }
    if post_clear {
        run.enemies.clear();
        run.mode = Mode::Fork;
    }
    run.weapon = if run
        .fusion
        .slots
        .iter()
        .flatten()
        .any(|g| g.weapon.index() == weapon)
    {
        weapon
    } else {
        run.fusion.slots.iter().flatten().next()?.weapon.index()
    };
    run.spells_unlocked = spells;
    run.gun_ids = gun_ids;
    run.masterguns = masters;
    if let Some((mech, wave_cd, tool, used)) = gear {
        if !run.restore_mech_checkpoint(mech) || !run.restore_tool_checkpoint(tool) {
            return None;
        }
        run.mech_wave_cd = wave_cd;
        run.restore_tool_used(used);
    }
    Some(run)
}

fn checkpoint(run: &Run) -> String {
    let bits: String = run
        .build
        .owned
        .iter()
        .map(|b| if *b { '1' } else { '0' })
        .collect();
    let spare_meta = run
        .spare_gun_meta
        .map(|g| g.map_or_else(|| "-".into(), |g| g.encode()));
    let independent = run.field_crate_taken || run.equipped_gun_models.iter().any(Option::is_some);
    let mut written = format!(
        "sparkshaft-arena-{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}",
        if independent { 9 } else { 8 },
        run.room,
        run.route,
        run.hp,
        run.weapon,
        run.spells_unlocked,
        bits,
        if independent { run.fusion.encode_independent() } else { run.fusion.encode() },
        u8::from(run.mode == Mode::Fork),
        run.gun_ids[0],
        run.gun_ids[1],
        run.gun_ids[2],
        run.masterguns[0],
        run.masterguns[1],
        run.masterguns[2],
        run.difficulty,
        run.run_seed,
        u8::from(run.case_taken),
        run.upgrade_kits,
        sparkshaft::gun_catalog::encode_slot(run.spare_guns[0]),
        sparkshaft::gun_catalog::encode_slot(run.spare_guns[1]),
        sparkshaft::gun_catalog::encode_slot(run.spare_guns[2]),
        sparkshaft::gun_catalog::encode_slot(run.spare_guns[3]),
        cache_token(run.pending_case),
        run.mech_checkpoint(),
        run.mech_wave_cd,
        run.tool_checkpoint(),
        u8::from(run.tool_used()),
        spare_meta[0],
        spare_meta[1],
        spare_meta[2],
        spare_meta[3]
    );
    if independent {
        use std::fmt::Write;
        for slot in 0..2 {
            if let Some([a, b, c]) = run.equipped_models(slot) {
                write!(&mut written, " {a}.{b}.{c}").expect("String write");
            } else {
                written.push_str(" -");
            }
        }
        write!(&mut written, " {}", u8::from(run.field_crate_taken)).expect("String write");
    }
    written.push('\n');
    written
}

fn window_mode(fullscreen: bool) -> WindowMode {
    if fullscreen {
        WindowMode::BorderlessFullscreen(MonitorSelection::Current)
    } else {
        WindowMode::Windowed
    }
}
fn settings_keys(
    opts: &mut sparkshaft::options::Options,
    row: &mut usize,
    nav: i8,
    adjust: i8,
    enter: bool,
) -> bool {
    let before = *opts;
    if nav != 0 {
        *row = (*row as i32 + nav.signum() as i32)
            .rem_euclid((crate::options_paint::ACCESS_ROW + 1) as i32) as usize;
    }
    if enter && *row == crate::options_paint::RESET_ROW {
        *opts = Default::default();
    } else if adjust != 0 {
        opts.adjust(*row, adjust);
    } else if enter && matches!(*row, 2..=7) {
        opts.adjust(*row, 1);
    }
    *opts != before
}
fn settings_update(
    p: &mut ArenaPlay,
    keys: &ButtonInput<KeyCode>,
    windows: &mut Query<&mut Window, With<PrimaryWindow>>,
    screen: Option<(u32, u32)>,
) {
    use KeyCode::*;
    let pressed = p.controls.snapshot(keys);
    let nav = pressed.axis(Bind::MenuDown, Bind::MenuUp);
    let adjust = pressed.axis(Bind::MenuRight, Bind::MenuLeft);
    let enter = Controls::confirm(keys);
    let old = p.options;
    let mut next = old;
    if settings_keys(&mut next, &mut p.settings_selected, nav, adjust, enter) {
        if let Some(path) = &p.settings_file
            && let Err(err) = super::save_to(path, &next.encode())
        {
            p.settings_error = true;
            warn!("Could not save options: {err}");
            return;
        }
        p.options = next;
        p.settings_error = false;
        p.run.auto_aim = p.options.auto_aim;
        if !p.run.auto_aim {
            p.run.aim_target = None;
        }
        if let Ok(mut window) = windows.single_mut() {
            if old.fullscreen != next.fullscreen {
                window.mode = window_mode(next.fullscreen);
            }
            if !next.fullscreen && (old.window_scale != next.window_scale || old.fullscreen) {
                let (w, h) = preferred_pixels(next.window_scale, screen);
                window.resolution.set_physical_resolution(w, h);
            }
        }
    }
    if enter
        && p.settings_selected == crate::options_paint::ACCESS_ROW
        && accessibility_settings::available(p)
    {
        p.accessibility_menu = Some(accessibility_settings::Menu::default());
    } else if (keys.just_pressed(KeyC) && nav == 0 && adjust == 0)
        || enter && p.settings_selected == crate::options_paint::KEY_ROW
    {
        p.controls_menu = Some(ControlsMenu::default());
    }
}

fn load_play(args: &[String], data_root: Option<PathBuf>) -> std::io::Result<ArenaPlay> {
    let town_smoke = args.iter().any(|a| a == "--town-render-smoke");
    let descent_smoke = args.iter().any(|a| a == "--descent-render-smoke");
    let grimoire_smoke = args.iter().any(|a| a == "--grimoire-render-smoke");
    let aim_smoke = args.iter().any(|a| a == "--aim-render-smoke");
    let arcade_smoke = args.iter().any(|a| a == "--arcade-render-smoke");
    let inventory_smoke = args.iter().any(|a| a == "--inventory-render-smoke");
    let update_smoke = args.iter().any(|a| a == "--update-render-smoke");
    let story_trip_smoke = args.iter().any(|a| a == story_trip_smoke::FLAG);
    let pairs_smoke = args.iter().any(|a| a == "--pairs-render-smoke");
    let permits_smoke = args.iter().any(|a| a == "--permits-render-smoke");
    let feedback_smoke = args.iter().any(|a| a == "--feedback-render-smoke");
    let smoke = feedback_smoke
        || arcade_smoke
        || inventory_smoke
        || update_smoke
        || story_trip_smoke
        || pairs_smoke
        || permits_smoke
        || aim_smoke
        || town_smoke
        || descent_smoke
        || grimoire_smoke
        || args.iter().any(|a| a == "--arena-render-smoke");
    let data_root = data_root.filter(|_| !smoke);
    let file = data_root
        .as_deref()
        .map(crate::save_slots::active)
        .transpose()?
        .map(|dir| dir.join(crate::save_slots::ARENA));
    let profile_file = file
        .as_ref()
        .map(|p| p.with_file_name(crate::save_slots::TOWN));
    use sparkshaft::town_case_receipts::CaseReceipts;
    let mut town = Town::default();
    let mut difficulty_progress = DifficultyProgress::default();
    let mut loadout = 0;
    let mut case_receipts = CaseReceipts::default();
    let town_body = match profile_file.as_deref() {
        None => None,
        Some(path) => match std::fs::read_to_string(path) {
            Ok(body) => Some(body),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                // A dangling link is not an absent legacy town record.
                match std::fs::symlink_metadata(path) {
                    Err(missing) if missing.kind() == std::io::ErrorKind::NotFound => None,
                    _ => return Err(e),
                }
            }
            Err(e) => return Err(e),
        },
    };
    if let Some(body) = town_body {
        // Unlike the historical optional progression fields, an invalid claim
        // ledger cannot default to empty: that would regrant committed rewards.
        let invalid_receipts = || std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "повреждён журнал наград тайников",
        );
        if body.split('\n').enumerate().any(|(row, line)| {
            line.starts_with("case-receipts") && row != 9
        }) {
            return Err(invalid_receipts());
        }
        let mut lines = body.lines();
        if let Some(p) = lines.next().and_then(TownProfile::decode) {
            town.profile = p;
        }
        if let Some(stock) = lines
            .next()
            .and_then(sparkshaft::supercraft::MasterStock::decode)
        {
            town.master = stock;
        }
        town.master_built =
            lines.next().and_then(|s| s.parse::<u8>().ok()).unwrap_or(0) & town.master.recipes;
        if let Some(p) = lines
            .next()
            .and_then(sparkshaft::endless::EndlessProfile::decode)
        {
            town.descent = p;
        }
        if let Some(inv) = lines
            .next()
            .and_then(sparkshaft::artifacts::Inventory::decode)
        {
            town.artifacts = inv;
        }
        if let Some(hero) = lines
            .next()
            .and_then(sparkshaft::hero_progress::Progress::decode)
        {
            town.hero = hero;
        } else {
            // Credit achievements already proven by an older town save.
            for depth in 1..=town.profile.plot_depth() {
                town.hero.award_campaign(depth, false, depth % 12 == 0);
            }
            for i in 0..6 {
                if town.profile.completed & (1 << i) != 0 {
                    town.hero.award_contract(i);
                }
            }
            if town.descent.best > 0 {
                town.hero.award_endless(town.descent.best);
            }
        }
        if let Some(a) = lines
            .next()
            .and_then(sparkshaft::academy::MageProgress::decode)
        {
            town.academy = a;
        }
        difficulty_progress = match lines.next() {
            Some(line) => DifficultyProgress::decode(line).unwrap_or_default(),
            None => DifficultyProgress::from_legacy_finale(
                town.profile.plot_depth() == sparkshaft::delve_layout::ROOM_COUNT
                    || town.descent.unlocked
                    || town.descent.best > 0,
            ),
        };
        loadout = lines
            .next()
            .and_then(|line| line.strip_prefix("gear1 "))
            .and_then(|id| id.parse::<u8>().ok())
            .filter(|&id| field_loadout::available(difficulty_progress, id))
            .unwrap_or_default();
        if let Some(line) = lines.next() {
            if lines.next().is_some() || !body.ends_with(&format!("{line}\n")) {
                return Err(invalid_receipts());
            }
            case_receipts = CaseReceipts::decode(line).ok_or_else(invalid_receipts)?;
        }
    }
    town.hero.recognize_completion(
        town.descent.unlocked,
        town.profile.completed.count_ones(),
        false,
    );
    let settings_file = data_root.as_ref().map(|p| p.join("options-v1.txt"));
    let options = settings_file
        .as_ref()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|s| sparkshaft::options::Options::decode(s.trim_end_matches(['\r', '\n'])))
        .unwrap_or_default();
    // Preferences are rooted beside options, not inside the current save slot.
    let controls = data_root
        .as_deref()
        .map(|root| {
            Controls::load(root).unwrap_or_else(|err| {
                warn!("Could not read control settings; using defaults: {err}");
                Controls::default()
            })
        })
        .unwrap_or_default();
    let title_resumable = file.as_deref().and_then(resume_checkpoint).is_some();
    let story = file
        .as_ref()
        .and_then(|p| std::fs::read_to_string(p.with_file_name(STORY_FILE)).ok())
        .and_then(|contents| StoryAct::decode(&contents))
        .unwrap_or_default();
    let relay = file
        .as_ref()
        .filter(|_| story.ending().is_some())
        .and_then(|p| std::fs::read_to_string(p.with_file_name(ACT_TWO_FILE)).ok())
        .and_then(|contents| Relay::decode(&contents))
        .unwrap_or_default();
    let roster = file
        .as_ref()
        .filter(|_| relay == Relay::Reported)
        .and_then(|p| std::fs::read_to_string(p.with_file_name(ACT_THREE_FILE)).ok())
        .and_then(|contents| Roster::decode(&contents))
        .unwrap_or_default();
    let melee_depot = melee_depot::Depot::load(file.as_deref());
    let completed = |episode: Episode| {
        file.as_ref()
            .and_then(|p| std::fs::read_to_string(p.with_file_name(episode.file())).ok())
            .is_some_and(|text| episode.completed(&text))
    };
    let echo_done = matches!(roster, Roster::Warned(_, _)) && completed(Episode::Echo);
    let story_exp = StoryExpeditions {
        echo_done,
        outpost_done: echo_done && completed(Episode::Outpost),
    };
    let outpost_epilogue = outpost_epilogue::Circuit::load(file.as_deref());
    let guardian_desk = guardian_desk_runtime::Session::load(
        file.as_deref(),
        town.hero.has_campaign_clear() || town.profile.plot_depth() >= 2,
    );
    let master_wave_a = master_wave_a_runtime::Session::load(file.as_deref());
    let master_c = masterwork_c_runtime::Session::load(file.as_deref());
    Ok(ArenaPlay {
        case_receipts,
        data_root,
        run: Run::new(),
        guardian_desk,
        master_wave_a,
        master_c,
        file,
        profile_file,
        story,
        relay,
        roster,
        watching: Observation::default(),
        story_exp,
        outpost_epilogue,
        story_battle: None,
        story_return: None,
        story_page: None,
        story_save_error: false,
        town,
        home: town_smoke || grimoire_smoke,
        options,
        settings_file,
        controls,
        controls_menu: None,
        settings_error: false,
        mouse_armed: false,
        settings_open: false,
        accessibility_menu: None,
        training_yard: None,
        field_guide: None,
        settings_selected: 0,
        grimoire_smoke,
        arcade_smoke,
        inventory_smoke,
        update_smoke,
        story_trip_smoke,
        pairs_smoke,
        permits_smoke,
        aim_smoke,
        feedback_smoke,
        home_pulse: TownKeys::default(),
        payout: false,
        contract_relic_receipt: None,
        title_resumable,
        title_selected: 0,
        difficulty_progress,
        loadout,
        loadout_menu: None,
        melee_depot,
        pair_menu: None,
        last_permit: None,
        resumed_checkpoint: false,
        difficulty_choice: 1,
        difficulty_open: None,
        difficulty_error: false,
        difficulty_confirm: false,
        bag_open: false,
        bag_choice: 0,
        bag_notice: None,
        bag_hover: None,
        bag_drag: None,
        bench_drag: None,
        town_drag: None,
        loot_toast: None,
        town_smoke,
        descent_smoke,
        smoke,
        stage: 0,
        hold: 0,
        frame: 0,
        shot: None,
        cues: Vec::new(),
        muted: false,
        lag: 0.,
        pulse: Input::default(),
    })
}

pub fn run(args: &[String]) {
    if args.iter().any(|a| a == "--help") {
        println!(
            "Искрошахта · Подземные узлы\nWASD движение | стрелки прицел | J огонь с автоприцелом | Space рывок | Tab/R оружие | Q E 1 2 3 способности\nEnter в город | F говорить / верстак | V аптечка | G снаряжение | L стойка / Y ближний бой / P стенд пар | N диспетчерская в посёлке | O настройки, C клавиши\n--classic: платформенный режим 0.2 | --arena-render-smoke / --town-render-smoke / --descent-render-smoke / --arcade-render-smoke / --permits-render-smoke / --inventory-render-smoke / --update-render-smoke / --pairs-render-smoke / --story-acts-render-smoke: автопрогон"
        );
        return;
    }
    let play = load_play(args, super::data_root()).unwrap_or_else(|e| {
        eprintln!("Не удалось прочитать активный профиль: {e}");
        std::process::exit(1);
    });
    let smoke = play.smoke;
    let options = play.options;
    let assets = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("assets")))
        .filter(|p| p.join("audio").is_dir())
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_default().join("assets"));
    let plugins = DefaultPlugins
        .set(AssetPlugin {
            file_path: assets.to_string_lossy().into_owned(),
            ..default()
        })
        .set(ImagePlugin::default_nearest())
        .set(WindowPlugin {
            primary_window: if smoke {
                None
            } else {
                Some(Window {
                    title: "Искрошахта / Подземные узлы".into(),
                    resolution: WindowResolution::new(
                        384 * u32::from(options.window_scale),
                        216 * u32::from(options.window_scale),
                    ),
                    mode: window_mode(options.fullscreen),
                    resizable: false,
                    ..default()
                })
            },
            exit_condition: if smoke {
                ExitCondition::DontExit
            } else {
                ExitCondition::OnAllClosed
            },
            ..default()
        });
    let mut app = App::new();
    if smoke {
        app.add_plugins(plugins.disable::<WinitPlugin>())
            .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::from_secs_f32(
                1.0 / 60.0,
            )));
    } else {
        app.add_plugins(plugins);
    }
    if !smoke {
        app.add_systems(Update, choose_preferred_window);
    }
    #[cfg(windows)]
    if !smoke
        && !options.reduced
        && !args.iter().any(|a| a == "--skip-intro")
        && let Some(intro) = startup_intro::Intro::open(
            &assets,
            if play.muted { 0.0 } else { f32::from(options.effects) / 100.0 },
        )
    {
        app.insert_resource(intro);
    }
    app.insert_resource(play).add_systems(Startup, setup);
    #[cfg(not(windows))]
    app.add_systems(Update, (update, compose).chain());
    #[cfg(windows)]
    app.add_systems(
        Update,
        (update, compose)
            .chain()
            .before(startup_intro::play)
            .run_if(|intro: Option<Res<startup_intro::Intro>>| intro.is_none()),
    )
    .add_systems(Update, startup_intro::play);
    #[cfg(all(feature = "sound", not(windows)))]
    app.add_systems(Update, sound.after(update));
    #[cfg(all(feature = "sound", windows))]
    app.add_systems(
        Update,
        sound
            .after(update)
            .before(startup_intro::play)
            .run_if(|intro: Option<Res<startup_intro::Intro>>| intro.is_none()),
    );
    app.run();
}

fn preferred_pixels(scale: u8, screen: Option<(u32, u32)>) -> (u32, u32) {
    let preferred = u32::from(scale.clamp(2, 4));
    let actual = screen.map_or(preferred, |(w, h)| {
        preferred.min(hi_canvas::fit_window(w, h).0 / 384)
    });
    (384 * actual, 216 * actual)
}

fn choose_preferred_window(
    p: Res<ArenaPlay>,
    monitors: Query<&Monitor, With<PrimaryMonitor>>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut chosen: Local<bool>,
) {
    if *chosen {
        return;
    }
    let (Ok(monitor), Ok(mut window)) = (monitors.single(), windows.single_mut()) else {
        return;
    };
    if window.mode != WindowMode::Windowed {
        return;
    }
    let (w, h) = preferred_pixels(
        p.options.window_scale,
        Some((monitor.physical_width, monitor.physical_height)),
    );
    window.resolution.set_physical_resolution(w, h);
    *chosen = true;
}

pub(crate) fn choose_pixel_window(
    monitors: Query<&Monitor, With<PrimaryMonitor>>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut chosen: Local<bool>,
) {
    if *chosen {
        return;
    }
    let (Ok(monitor), Ok(mut window)) = (monitors.single(), windows.single_mut()) else {
        return;
    };
    if window.mode != WindowMode::Windowed {
        return;
    }
    let (w, h) = hi_canvas::fit_window(monitor.physical_width, monitor.physical_height);
    window.resolution.set_physical_resolution(w, h);
    *chosen = true;
}

fn setup(mut cmd: Commands, mut images: ResMut<Assets<Image>>, play: Res<ArenaPlay>) {
    let texture = images.add(Image::new_fill(
        Extent3d {
            width: hi_canvas::WIDTH as u32,
            height: hi_canvas::HEIGHT as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0, 0, 0, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    ));
    cmd.spawn(Sprite {
        custom_size: Some(Vec2::new(384., 216.)),
        ..Sprite::from_image(texture.clone())
    });
    let camera = cmd
        .spawn((
            Camera2d,
            Projection::Orthographic(OrthographicProjection {
                scaling_mode: ScalingMode::Fixed {
                    width: 384.,
                    height: 216.,
                },
                ..OrthographicProjection::default_2d()
            }),
        ))
        .id();
    let target = if play.smoke {
        let mut i = Image::new_target_texture(
            hi_canvas::WIDTH as u32,
            hi_canvas::HEIGHT as u32,
            TextureFormat::Rgba8UnormSrgb,
            None,
        );
        i.texture_descriptor.usage |= TextureUsages::COPY_SRC;
        let h = images.add(i);
        cmd.entity(camera)
            .insert(RenderTarget::Image(h.clone().into()));
        Some(h)
    } else {
        None
    };
    cmd.insert_resource(Display { texture, target });
}

fn bench_drag_move(run: &mut Run, src: usize, dst: usize) -> bool {
    use sparkshaft::delve::bench_grid::{BenchSocket, SOURCES};
    let sockets = [BenchSocket::Base, BenchSocket::Donor, BenchSocket::Relic];
    if let Some(source) = src.checked_sub(7).and_then(|i| SOURCES.get(i))
        && let Some(socket) = sockets.get(dst)
    {
        return run.bench_transfer(*source, *socket).is_ok();
    }
    if let Some(socket) = sockets.get(src)
        && let Some(source) = dst.checked_sub(7).and_then(|i| SOURCES.get(i))
        && run.bench_draft.loaded[src] == Some(*source)
    {
        return run.bench_unload(*socket).is_some();
    }
    false
}

fn update(
    mut p: ResMut<ArenaPlay>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    time: Res<Time>,
    mut exit: MessageWriter<AppExit>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    monitors: Query<&Monitor, With<PrimaryMonitor>>,
) {
    p.shot = None;
    p.cues.clear();
    if p.smoke {
        if p.pairs_smoke {
            pairs_smoke::advance(&mut p, &mut exit);
        } else if p.story_trip_smoke {
            story_trip_smoke::advance(&mut p, &mut exit);
        } else if p.update_smoke {
            update_smoke::advance(&mut p, &mut exit);
        } else if p.inventory_smoke {
            inventory_smoke::advance(&mut p, &mut exit);
        } else if p.permits_smoke {
            permits_smoke::advance(&mut p, &mut exit);
        } else if p.arcade_smoke {
            arcade_smoke::advance(&mut p, &mut exit);
        } else if p.feedback_smoke {
            smoke_feedback(&mut p, &mut exit);
        } else if p.aim_smoke {
            smoke_aim(&mut p, &mut exit);
        } else if p.grimoire_smoke {
            smoke_grimoire(&mut p, &mut exit);
        } else if p.town_smoke {
            smoke_town(&mut p, &mut exit);
        } else if p.descent_smoke {
            smoke_descent(&mut p, &mut exit);
        } else {
            smoke(&mut p, &mut exit);
        }
        return;
    }
    use KeyCode::*;
    let enter = Controls::confirm(&keys);
    let window = windows.single().ok();
    let pointer = inventory_pointer::PointerFrame::new(mouse.as_deref(), window);
    let fire_context = window.is_none_or(|w| w.focused)
        && !p.home
        && p.run.mode == Mode::Fight
        && !p.bag_open
        && !p.settings_open
        && p.controls_menu.is_none()
        && p.difficulty_open.is_none()
        && p.story_page.is_none()
        && p.field_guide.is_none()
        && p.pair_menu.is_none()
        && !p.run.bench_ui;
    let mouse_in_fight = fire_context && p.options.mouse_combat && window.is_some();
    let keyboard_fire = p.controls.held(&keys, Bind::Fire);
    // Losing ownership isn't a release. This runs before all modal early
    // returns so the charged trigger cannot leak into the next gameplay tick.
    if !fire_context
        || (p.mouse_armed
            && !keyboard_fire
            && (pointer.point.is_none() || (!pointer.held && !pointer.released)))
    {
        p.run.cancel_counterplay_charge(keyboard_fire);
    }
    if !mouse_in_fight || !pointer.held || pointer.point.is_none() {
        p.mouse_armed = false;
    }
    if accessibility_settings::take_frame(&mut p, &keys, pointer) {
        p.pulse = Input::default();
        p.home_pulse = TownKeys::default();
        p.lag = 0.;
        return;
    }
    if !p.settings_open && p.controls.just(&keys, Bind::Settings) {
        if let Some(yard) = &mut p.training_yard {
            yard.suspend();
        }
    } else if !p.settings_open && training_yard_runtime::take_frame(
        &mut p,
        &keys,
        time.delta_secs(),
        window.is_none_or(|w| w.focused),
    ) {
        p.pulse = Input::default();
        p.home_pulse = TownKeys::default();
        p.lag = 0.;
        return;
    }
    // Capture owns all keys, including F10, until it explicitly returns.
    if p.controls_menu.is_some() {
        let p = &mut *p;
        let closed = p.controls_menu.as_mut().unwrap().update(
            &keys,
            &mut p.controls,
            p.data_root.as_deref(),
        );
        if closed {
            p.controls_menu = None;
        }
        p.pulse = Input::default();
        p.home_pulse = TownKeys::default();
        p.lag = 0.;
        return;
    }
    if p.master_c.open() && !p.settings_open && !p.controls.just(&keys, Bind::Settings) {
        masterwork_c_runtime::route(&mut p, &keys, enter);
        return;
    }
    let pressed = p.controls.snapshot(&keys);
    let tap = |key| pressed.hit(key);
    let axis = |plus, minus| pressed.axis(plus, minus);
    use crate::slot_grid::Direction;
    let menu_dir = [
        (Direction::Up, Bind::MenuUp),
        (Direction::Down, Bind::MenuDown),
        (Direction::Left, Bind::MenuLeft),
        (Direction::Right, Bind::MenuRight),
    ]
    .into_iter()
    .find_map(|(dir, key)| tap(key).then_some(dir));
    if !p.bag_open {
        p.bag_drag = None;
        p.bag_hover = None;
    }
    if !p.run.bench_ui || p.run.master_menu || p.run.atelier {
        p.bench_drag = None;
    }
    if !p.home || !(p.town.magic_menu || p.town.artifact_menu) {
        p.town_drag = None;
    }
    // The guide owns navigation, not the global route to settings. The key
    // editor above still handles F10 as its dedicated restore action.
    if tap(Bind::Settings) {
        p.field_guide = None;
    }
    if let Some(guide) = &mut p.field_guide {
        if tap(Bind::Guide) || keys.just_pressed(Escape) {
            p.field_guide = None;
            return;
        }
        let rows = i32::from(axis(Bind::MenuDown, Bind::MenuUp));
        let pages = i32::from(axis(Bind::MenuRight, Bind::MenuLeft));
        guide.move_by(rows + 6 * pages);
        if enter {
            guide.pin();
        }
        return;
    }
    if tap(Bind::Guide)
        && !p.home
        && !p.settings_open
        && !p.bag_open
        && p.difficulty_open.is_none()
        && p.pair_menu.is_none()
        && !p.run.bench_ui
        && !p
            .loot_toast
            .as_ref()
            .is_some_and(|toast| toast.visible(&p.run))
    {
        p.field_guide = Some(crate::field_guide::Guide::default());
        if p.story_battle.is_some() {
            p.mouse_armed = false;
        }
        return;
    }
    let toggle = tap(Bind::Settings);
    if toggle || p.settings_open && keys.just_pressed(Escape) {
        p.settings_open = !p.settings_open;
        if p.story_battle.is_some() {
            p.mouse_armed = false;
        }
        p.lag = 0.;
        p.home_pulse = TownKeys::default();
        p.pulse = Input::default();
        p.bag_drag = None;
        p.bench_drag = None;
        p.town_drag = None;
        return;
    }
    if p.settings_open {
        if accessibility_settings::available(&p) && accessibility_settings::enter_mouse(pointer) {
            p.accessibility_menu = Some(accessibility_settings::Menu::default());
            return;
        }
        let q = &mut *p;
        let screen = monitors
            .single()
            .ok()
            .map(|m| (m.physical_width, m.physical_height));
        settings_update(q, &keys, &mut windows, screen);
        return;
    }
    if battle_controls(
        &mut p,
        &keys,
        enter,
        time.delta_secs_f64(),
        mouse_in_fight.then_some(pointer),
    ) {
        return;
    }
    if let Some(scope) = p.difficulty_open {
        let progress = selector_progress(&p, scope);
        if keys.just_pressed(Escape) {
            p.difficulty_open = None;
            p.difficulty_error = false;
            p.difficulty_confirm = false;
            return;
        }
        let d = i16::from(tap(Bind::MenuRight) || tap(Bind::MenuDown))
            - i16::from(tap(Bind::MenuLeft) || tap(Bind::MenuUp));
        if d != 0 {
            p.difficulty_choice = (i16::from(p.difficulty_choice) + d)
                .clamp(1, i16::from(progress.highest_unlocked()))
                as u8;
            p.difficulty_confirm = false;
        }
        if let Some(n) = [
            Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
        ]
        .into_iter()
        .position(|k| keys.just_pressed(k))
        {
            let tier = (n + 1) as u8;
            if progress.unlocked(tier) {
                p.difficulty_choice = tier;
            }
            p.difficulty_confirm = false;
        }
        if enter && progress.unlocked(p.difficulty_choice) {
            p.difficulty_error = false;
            if !p.difficulty_confirm
                && (scope == StartScope::FullGame
                    || p.file.as_deref().and_then(resume_checkpoint).is_some())
            {
                p.difficulty_confirm = true;
            } else {
                p.difficulty_confirm = false;
                if scope == StartScope::FullGame {
                    if let Err(e) = start_full_game(&mut p) {
                        warn!("Could not start a fresh profile: {e}");
                        p.difficulty_error = true;
                        p.difficulty_confirm = true;
                        return;
                    }
                } else {
                    apply_town(&mut p, TownAction::New);
                }
                p.difficulty_open = None;
            }
        }
        return;
    }
    if guardian_desk_runtime::route(&mut p, &keys, time.delta_secs_f64(), enter) {
        return;
    }
    if master_wave_a_runtime::route(&mut p, &keys, enter) {
        return;
    }
    if masterwork_c_runtime::route(&mut p, &keys, enter) {
        return;
    }
    if pair_setup::controls(
        &mut p,
        tap(Bind::PairConsole),
        keys.just_pressed(Escape),
        enter,
        axis(Bind::MenuDown, Bind::MenuUp),
        pointer,
    ) {
        return;
    }
    if !p.home
        && !p.run.bench_ui
        && matches!(p.run.mode, Mode::Fight | Mode::Fork)
        && (tap(Bind::Bag) || p.bag_open)
    {
        if tap(Bind::Bag) || p.bag_open && keys.just_pressed(Escape) {
            p.bag_open = !p.bag_open;
            p.bag_notice = None;
            p.bag_drag = None;
            p.bag_hover = None;
            p.lag = 0.;
            p.pulse = Input::default();
            return;
        }
        let hover = pointer
            .point
            .and_then(|(x, y)| crate::arena_bag_paint::hit(x, y));
        p.bag_hover = hover;
        if let Some(n) = menu_dir {
            p.bag_choice = crate::arena_bag_paint::navigate(p.bag_choice, n);
            p.bag_notice = None;
        } else if pointer.pressed
            && let Some(n) = hover
        {
            p.bag_choice = n;
            p.bag_notice = None;
        }
        let transfer = if enter {
            p.bag_drag = None;
            Some((p.bag_choice, None))
        } else {
            pointer.drag(&mut p.bag_drag, hover).map(|(src, dst)| (src, Some(dst)))
        };
        if let Some((src, dst)) = transfer {
            let snapshot = p.run.inventory_snapshot();
            let result = if let Some(dst) = dst { p.run.bag_transfer(src, dst) }
                else { p.run.bag_enter(src) };
            p.bag_notice = Some(match result {
                Ok(()) => match try_save_field(&mut p) {
                    Ok(()) => {
                        if let Some(dst) = dst { p.bag_choice = dst; }
                        "ПЕРЕНЕСЕНО"
                    }
                    Err(err) => {
                        warn!("Could not commit bag move: {err}");
                        p.run.restore_inventory(snapshot);
                        "НЕ СОХРАНЕНО. ПРЕДМЕТ НЕ ПЕРЕМЕЩЁН."
                    }
                },
                Err(error) => error.notice(),
            });
        }
        return;
    }
    if p.bag_open {
        p.bag_open = false;
        p.bag_drag = None;
        p.bag_hover = None;
    }

    if tap(Bind::Mute) {
        p.muted = !p.muted;
    }
    p.run.auto_aim = p.options.auto_aim;
    p.run.show_target = p.options.target_marker;
    p.run.ui_hints = p.options.hints;
    if p.home
        && melee_depot::controls_paged(
            &mut p,
            tap(Bind::TownArmory),
            keys.just_pressed(Escape),
            enter,
            menu_dir,
            tap(Bind::RackSlot),
            i8::from(keys.just_pressed(PageDown)) - i8::from(keys.just_pressed(PageUp)),
            pointer,
        )
    {
        return;
    }
    if p.home
        && field_loadout::controls(
            &mut p,
            tap(Bind::TownTools),
            keys.just_pressed(Escape),
            axis(Bind::MenuRight, Bind::MenuLeft),
            axis(Bind::MenuDown, Bind::MenuUp),
            enter,
        )
    {
        return;
    }
    if story_controls(&mut p, &keys, enter) {
        return;
    }
    if p.home {
        let before = p.town.profile.clone();
        let before_dialog = p.town.dialog;
        let before_master = p.town.master.clone();
        let before_artifacts = p.town.artifacts.clone();
        let before_hero = p.town.hero.clone();
        let town_hover = pointer.point.and_then(|(x, y)| p.town.grid_hit(x, y));
        if enter {
            p.town_drag = None;
        } else {
            if pointer.pressed
                && let Some((x, y)) = pointer.point
            {
                p.town.select_slot_at(x, y);
            }
            if let Some((src, dst)) = pointer.drag(&mut p.town_drag, town_hover) {
                p.town.grid_drag(src, dst);
            }
        }
        p.home_pulse.grid_dir = menu_dir.or(p.home_pulse.grid_dir);
        p.home_pulse.enter |= enter;
        p.home_pulse.talk |= tap(Bind::TownTalk);
        p.home_pulse.blueprints |= tap(Bind::TownTools);
        let modal_hit = {
            let p = &mut *p;
            p.town.modal_keys(&mut p.home_pulse, &pressed)
        };
        let page_pos = tap(Bind::MenuRight);
        let page_neg = tap(Bind::MenuLeft);
        if page_pos || page_neg {
            p.home_pulse.magic_page = page_pos as i8 - page_neg as i8;
        }
        p.home_pulse.inventory |= tap(Bind::Bag);
        p.home_pulse.back |= keys.just_pressed(Escape);
        if !modal_hit
            && let Some(i) = [Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7]
                .into_iter()
                .position(|k| keys.just_pressed(k))
        {
            p.home_pulse.select = Some(i);
        }
        let menu_back = tap(Bind::MenuLeft) || tap(Bind::MenuUp);
        let menu_next = tap(Bind::MenuRight) || tap(Bind::MenuDown);
        if menu_back || menu_next {
            p.home_pulse.nav = menu_next as i8 - menu_back as i8;
        }
        p.lag += time.delta_secs_f64().min(0.10);
        while p.lag >= 1. / 60. && p.home {
            p.lag -= 1. / 60.;
            let mut k = std::mem::take(&mut p.home_pulse);
            k.dx = axis(Bind::TownMoveRight, Bind::TownMoveLeft);
            k.dy = axis(Bind::TownMoveDown, Bind::TownMoveUp);
            let act = p.town.step(k);
            if act == TownAction::New {
                open_difficulty(&mut p, StartScope::Expedition);
                return;
            }
            apply_town(&mut p, act);
        }
        if p.town.dialog != before_dialog && p.town.dialog.is_some() {
            p.cues.push("town-talk");
        }
        if p.town.hero != before_hero
            || p.town.profile != before
            || p.town.master != before_master
            || p.town.artifacts != before_artifacts
        {
            p.cues.push("town-buy");
            save_town(&mut p);
        }
        return;
    }
    if p.run.mode == Mode::Title {
        if keys.just_pressed(Escape) {
            exit.write(AppExit::Success);
            return;
        }
        let nav = i16::from(axis(Bind::MenuDown, Bind::MenuUp));
        if nav != 0 {
            p.title_selected = (p.title_selected as i16 + nav).rem_euclid(4) as usize;
        }
        if tap(Bind::NewGame) {
            open_difficulty(&mut p, StartScope::FullGame);
            return;
        }
        if enter {
            match p.title_selected {
                0 => {
                    if p.file.as_deref().and_then(resume_checkpoint).is_some() {
                        apply_town(&mut p, TownAction::Resume);
                    } else {
                        home(&mut p, None);
                    }
                }
                1 => open_difficulty(&mut p, StartScope::FullGame),
                2 => p.settings_open = true,
                _ => {
                    exit.write(AppExit::Success);
                }
            }
        }
        return;
    }
    if p.run.mode == Mode::Won
        && p.run.is_campaign()
        && p.town.descent.unlocked
        && tap(Bind::StartEndless)
    {
        p.run.start_endless();
        p.pulse = Input::default();
        p.lag = 0.;
        return;
    }
    if (matches!(p.run.mode, Mode::Pause | Mode::Dead | Mode::Won) && tap(Bind::ReturnTown))
        || (p.run.mode == Mode::Won && (enter || keys.just_pressed(Escape)))
        || (p.run.mode == Mode::Dead && keys.just_pressed(Escape))
    {
        let message = if p.last_permit.take().is_some() && p.run.mode == Mode::Won {
            Some("ДОПУСК ПОЛУЧЕН. G: НОВОЕ СНАРЯЖЕНИЕ")
        } else if p.run.trial.is_some_and(|n| n >= 7) && p.run.mode == Mode::Won {
            Some(if p.payout {
                "УРОК ЗАЧТЁН. МАСТЕРСТВО ВЫРОСЛО."
            } else {
                "УРОК ПОВТОРЁН. НАГРАДА УЖЕ ПОЛУЧЕНА."
            })
        } else if p.run.trial.is_some() && p.run.mode == Mode::Won {
            Some("СТРАЖ ПОВЕРЖЕН")
        } else if p.run.is_campaign() && p.run.mode == Mode::Won {
            Some("СВЕТ ВЕРНУЛСЯ. БЕСКОНЕЧНЫЙ СПУСК ОТКРЫТ.")
        } else if p.run.contract.is_some() && p.run.mode == Mode::Won {
            p.contract_relic_receipt.take().or(Some(if p.payout {
                "КОНТРАКТ ЗАКРЫТ. НАГРАДА В КОШЕЛЬКЕ."
            } else {
                "КОНТРАКТ ПОВТОРЁН. НАГРАДА УЖЕ ПОЛУЧЕНА."
            }))
        } else {
            None
        };
        home(&mut p, message);
        return;
    }
    if tap(Bind::Medkit)
        && p.run.mode == Mode::Fight
        && p.run.is_campaign()
        && p.run.hp < p.run.max_hp()
        && p.town.profile.consume_medkit()
    {
        p.run.hp = (p.run.hp + 2).min(p.run.max_hp());
        p.run.entry_hp = p.run.hp;
        p.cues.push("town-buy");
        save_town(&mut p);
        if let Err(err) = try_save_field(&mut p) {
            warn!("Could not save health after medkit: {err}");
        }
    }
    let grid_bench = p.run.bench_ui
        && p.run.run_seed != 0
        && !p.run.master_menu
        && !p.run.atelier
        && p.run.bench_burst == 0;
    let interact = tap(if p.run.bench_ui {
        Bind::BenchInteract
    } else if p.run.mode == Mode::Fork {
        Bind::ForkInteract
    } else {
        Bind::Interact
    });
    let mut bench_mouse_confirm = false;
    if grid_bench {
        let hover = pointer
            .point
            .and_then(|(x, y)| delve_paint::bench_grid_paint::hit(x, y));
        if keys.just_pressed(Escape) || interact || tap(Bind::Bag) || enter {
            p.bench_drag = None;
        } else {
            if pointer.pressed
                && let Some(id) = hover
            {
                p.pulse.select = Some(id);
            }
            let click = pointer.released && p.bench_drag == hover && hover == Some(3);
            if let Some((src, dst)) = pointer.drag(&mut p.bench_drag, hover) {
                p.run.bench_notice = if bench_drag_move(&mut p.run, src, dst) {
                    0
                } else {
                    3
                };
                p.pulse.select = Some(dst);
            } else if click {
                p.pulse.select = Some(3);
                bench_mouse_confirm = true;
            }
        }
        if let Some(dir) = menu_dir {
            p.pulse.select = Some(delve_paint::bench_grid_paint::navigate(
                p.run.bench_cursor,
                dir,
            ));
        }
        p.pulse.escape |= tap(Bind::Bag);
    }
    let atelier = p.run.bench_ui && p.run.atelier;
    let atelier_enter = if atelier {
        use sparkshaft::blueprint_browser::Nav;
        let shortcut = [
            (PageUp, Nav::Page(-1)),
            (PageDown, Nav::Page(1)),
            (Home, Nav::First),
            (End, Nav::Last),
        ].into_iter().find_map(|(k, nav)| {
            (keys.just_pressed(k) && !crate::controls::Action::ALL.iter().any(|&action| {
                let b = p.controls.binding(action);
                b.primary == k || b.secondary == Some(k)
            })).then_some(nav)
        });
        delve_paint::blueprint_browser_paint::route(
            &mut p.run,
            menu_dir,
            shortcut,
            pointer.point.and_then(|(x,y)| delve_paint::blueprint_browser_paint::hit(x,y)),
            pointer.pressed,
            pointer.released,
            enter,
            interact || keys.just_pressed(Escape),
        )
    } else {
        enter
    };
    p.pulse.confirm |= atelier_enter
        || bench_mouse_confirm
        || (!atelier && !grid_bench && p.run.mode == Mode::Fork && tap(Bind::ForkEnter));
    p.pulse.loot_scrap |= p.run.mode == Mode::Fork && !p.run.bench_ui && tap(Bind::ForkScrap);
    p.pulse.dodge |= p.run.mode == Mode::Fight && tap(Bind::Dodge);
    p.pulse.escape |= keys.just_pressed(Escape);
    p.pulse.tool |=
        matches!(p.run.mode, Mode::Fight | Mode::Fork) && !p.run.bench_ui && tap(Bind::Tool);
    p.pulse.forge |= interact;
    if p.run.bench_ui && tap(Bind::BenchSwitch) {
        p.pulse.weapon_shift = 1;
    }
    if p.run.mode == Mode::Fight {
        p.pulse.melee_toggle |= tap(Bind::SwitchMelee);
        if let Some(index) = [
            Bind::Spell1,
            Bind::Spell2,
            Bind::Spell3,
            Bind::Spell4,
            Bind::Spell5,
        ]
        .into_iter()
        .position(tap)
        {
            p.pulse.spell = Some(index);
        }
        if tap(Bind::SwitchWeapon) {
            p.pulse.weapon_shift = 1;
        }
    } else {
        if p.run.mode == Mode::Fork
            && p.run.run_seed != 0
            && !p.run.bench_ui
            && !interact
            && !enter
            && !tap(Bind::ForkEnter)
            && !tap(Bind::ForkScrap)
            && tap(Bind::SwitchWeapon)
        {
            p.pulse.weapon_shift = 1;
        }
        if let Some(i) = [Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7]
            .into_iter()
            .position(|k| keys.just_pressed(k))
        {
            p.pulse.select = Some(i);
        }
    }
    let menu_back = tap(Bind::MenuLeft) || tap(Bind::MenuUp);
    let menu_next =
        tap(Bind::MenuRight) || tap(Bind::MenuDown) || (!p.run.bench_ui && keys.just_pressed(Tab));
    if !grid_bench && !atelier && (menu_back || menu_next) {
        p.pulse.nav = menu_next as i8 - menu_back as i8;
    }
    if interact {
        let p = &mut *p;
        if let Some(toast) = &mut p.loot_toast
            && toast.skip(&p.run, p.options.reduced)
        {
            p.pulse.forge = false;
        }
    }
    // Only a fresh press sourced in the arena arms a sustained mouse attack.
    // A mouse button held from town, a modal, or outside the window stays inert.
    if mouse_in_fight && pointer.pressed && pointer.point.is_some() {
        p.mouse_armed = true;
    }
    let previous_room = p.run.room;
    let previous_route = p.run.route;
    let previous_mode = p.run.mode;
    let previous_forge = (p.run.craft_count, p.run.fusion.reserve());
    let mut town_dirty = false;
    let mut equipment_dirty = false;
    p.lag += time.delta_secs_f64().min(0.10);
    while p.lag >= 1.0 / 60.0 {
        p.lag -= 1.0 / 60.0;
        let mut i = std::mem::take(&mut p.pulse);
        if i.tool && p.run.mech_interaction_available() {
            i.tool = false;
            i.mech = true;
        }
        i.dx = axis(Bind::MoveRight, Bind::MoveLeft);
        i.dy = axis(Bind::MoveDown, Bind::MoveUp);
        i.ax = axis(Bind::AimRight, Bind::AimLeft);
        i.ay = axis(Bind::AimDown, Bind::AimUp);
        i.fire = tap(Bind::Fire);
        if p.mouse_armed
            && p.run.mode == Mode::Fight
            && pointer.held
            && let Some((x, y)) = pointer.point
        {
            // Both input and projection use logical pixels; never shoot from a UI panel.
            i.fire = true;
            i.pointer_aim = Some((x as f32 - p.run.px, y as f32 - p.run.py));
        }
        let old_hp = p.run.hp;
        let old_craft = p.run.craft_count;
        let old_burst = p.run.bench_burst;
        let old_dodge = p.run.dodge;
        let old_fire = p.run.attack_count;
        let old_kills = p.run.kills;
        let old_spell_cd = p.run.spell_cooldown;
        let old_spells = p.run.spells_unlocked;
        let old_total = p.run.build.owned.iter().filter(|b| **b).count();
        let before = p.run.mode;
        let old_armor = p.run.mech;
        let old_tool_spent = p.run.tool_used();
        let old_mech_cd = p.run.mech_wave_cd;
        let crate_open_before = p.run.field_crate_taken;
        let crate_inventory = (before == Mode::Fork && i.forge && !p.run.bench_ui && !crate_open_before)
            .then(|| p.run.inventory_snapshot());
        p.run.step(i);
        {
            let p = &mut *p;
            p.guardian_desk.observe_clear(&p.run, before);
        }
        if observe_roster(&mut p, i.dx != 0 || i.dy != 0) {
            return;
        }
        equipment_dirty |= old_armor != p.run.mech
            || (!old_tool_spent && p.run.tool_used())
            || p.run.mech_wave_cd > old_mech_cd;
        if p.run.case_action != 0 {
            resolve_case(&mut p);
        }
        if p.loot_toast.is_some_and(|toast| !toast.current(&p.run)) {
            p.loot_toast = None;
        }
        if !crate_open_before && p.run.field_crate_taken
            && let Err(err) = try_save_field(&mut p)
        {
            warn!("Could not commit field crate pickup: {err}");
            if let Some(snapshot) = crate_inventory {
                p.run.restore_inventory(snapshot);
                p.run.field_notice = 6;
            }
        }
        town_dirty |= reward_after_tick(&mut p, before);
        if p.run.hp < old_hp {
            p.cues.push("forge-hit");
        }
        if old_dodge == 0 && p.run.dodge > 0 {
            p.cues.push("forge-dash");
        }
        if p.run.attack_count != old_fire {
            let cue = if p.run.selected_melee().is_some() {
                "dash"
            } else {
                ["forge-impulse", "forge-fan", "forge-drill"]
                    [sparkshaft::gun_catalog::GUNS[p.run.active_gun_id()].chassis]
            };
            p.cues.push(cue);
        }
        if old_kills < p.run.kills {
            p.cues.push("pop");
        }
        if p.run
            .spell_cooldown
            .iter()
            .zip(old_spell_cd)
            .any(|(&n, o)| n > o)
        {
            p.cues.push("forge-cast");
        }
        if old_spells != p.run.spells_unlocked {
            p.cues.push("upgrade");
        }
        if old_craft != p.run.craft_count {
            town_dirty |= p.town.hero.award_forge();
        }
        if old_craft != p.run.craft_count && p.run.bench_burst == 0 {
            p.cues.push("forge-confirm");
        }
        if old_burst > 35 && p.run.bench_burst == 35 {
            p.cues.push("forge-shatter");
        }
        if old_total < p.run.build.owned.iter().filter(|b| **b).count() {
            p.cues.push("upgrade");
        }
    }
    if p.run.is_campaign()
        && (p.run.master_stock != p.town.master || p.run.master_built != p.town.master_built)
    {
        p.town.master = p.run.master_stock.clone();
        p.town.master_built = p.run.master_built;
        town_dirty = true;
    }
    if town_dirty {
        save_town(&mut p);
    }
    if equipment_dirty {
        save_field(&mut p);
    }
    if p.run.is_campaign()
        && (p.run.room != previous_room
            || p.run.route != previous_route
            || matches!(previous_mode, Mode::Title))
        && matches!(p.run.mode, Mode::Fight | Mode::Fork)
    {
        p.cues.push("exit");
        if let Err(err) = try_save_field(&mut p) {
            warn!("Could not save arena checkpoint: {err}");
        }
    }
    if p.run.is_campaign()
        && p.run.mode == Mode::Fork
        && p.run.bench_ui
        && (p.run.craft_count, p.run.fusion.reserve()) != previous_forge
        && let Err(err) = try_save_field(&mut p)
    {
        warn!("Could not save forged equipment: {err}");
    }
    if p.run.is_campaign()
        && p.run.mode == Mode::Won
        && previous_mode != Mode::Won
        && let Some(file) = &p.file
        && let Err(err) = super::save_to(file, "sparkshaft-expedition-complete\n")
    {
        warn!("Could not close arena checkpoint: {err}");
    }
}

fn town_toward(h: &Town, n: usize) -> TownKeys {
    let who = &NPCS[n];
    if h.near == Some(n) {
        return TownKeys {
            talk: true,
            ..default()
        };
    }
    let dx = who.x as f32 - h.x;
    let dy = who.y as f32 - h.y;
    TownKeys {
        dx: if dx.abs() > 3. { dx.signum() as i8 } else { 0 },
        dy: if dy.abs() > 3. { dy.signum() as i8 } else { 0 },
        ..default()
    }
}

fn smoke_town(p: &mut ArenaPlay, exit: &mut MessageWriter<AppExit>) {
    if p.hold > 0 {
        p.hold -= 1;
        return;
    }
    for _ in 0..10 {
        p.frame += 1;
        assert!(
            p.frame < 6000 && p.run.mode != Mode::Dead,
            "Town smoke stalled at {}",
            p.stage
        );
        let shot = match p.stage {
            0 => Some("spark-town-square.png"),
            1 if p.town.dialog == Some(1) => Some("spark-town-trader.png"),
            2 if p.town.profile.medkits == 1 => Some("spark-town-purchase.png"),
            3 if p.town.contract_menu => Some("spark-town-contracts.png"),
            4 if p.run.contract == Some(0) && p.run.mode == Mode::Fight => {
                Some("spark-town-quest.png")
            }
            5 if p.run.mode == Mode::Won && p.payout => Some("spark-town-victory.png"),
            6 if p.home => Some("spark-town-prize.png"),
            7 if p.town.arsenal_menu => Some("spark-town-arsenal.png"),
            8 if p.town.master_shop => Some("spark-town-blueprints.png"),
            9 if p.town.master.bought(0) => Some("spark-town-blueprint-purchase.png"),
            10 if p.town.artifact_menu => Some("spark-town-artifacts.png"),
            11 => {
                let mut reloaded = TownProfile::decode(&p.town.profile.encode()).unwrap();
                assert_eq!(reloaded.tokens, 1);
                assert_eq!(reloaded.medkits, 1);
                assert!(!reloaded.claim_contract(0, CONTRACTS[0].reward));
                println!(
                    "Town render: walk to trader, buy medkit, open board, clear arena, return with prize, browse weapon archive."
                );
                exit.write(AppExit::Success);
                return;
            }
            _ => None,
        };
        if let Some(name) = shot {
            p.stage += 1;
            p.hold = 12;
            p.shot = Some(name);
            return;
        }
        let tk = match p.stage {
            1 => town_toward(&p.town, 1),
            2 => TownKeys {
                enter: true,
                ..default()
            },
            3 => match p.town.dialog {
                Some(4) => TownKeys {
                    enter: true,
                    ..default()
                },
                Some(_) => TownKeys {
                    back: true,
                    ..default()
                },
                None => town_toward(&p.town, 4),
            },
            4 => TownKeys {
                select: Some(0),
                enter: true,
                ..default()
            },
            5 => {
                let just_before = p.run.mode;
                let keys = crate::delve_bot::autopilot(&p.run, p.frame);
                p.run.step(keys);
                reward_after_tick(p, just_before);
                continue;
            }
            6 => {
                home(p, Some("КОНТРАКТ ЗАКРЫТ. НАГРАДА В КОШЕЛЬКЕ."));
                continue;
            }
            7 => match p.town.dialog {
                Some(7) => TownKeys {
                    enter: true,
                    ..default()
                },
                Some(_) => TownKeys {
                    back: true,
                    ..default()
                },
                None => town_toward(&p.town, 7),
            },
            8 if p.town.arsenal_menu => TownKeys {
                back: true,
                ..default()
            },
            8 => match p.town.dialog {
                Some(2) => TownKeys {
                    blueprints: true,
                    ..default()
                },
                Some(_) => TownKeys {
                    back: true,
                    ..default()
                },
                None => town_toward(&p.town, 2),
            },
            9 => TownKeys {
                select: Some(0),
                enter: true,
                ..default()
            },
            10 => TownKeys {
                inventory: true,
                ..default()
            },
            _ => TownKeys::default(),
        };
        let act = p.town.step(tk);
        apply_town(p, act);
    }
}

fn walk_field(run: &mut Run, x: f32, y: f32) {
    let a = |n: f32| if n.abs() > 1.5 { n.signum() as i8 } else { 0 };
    run.step(Input {
        dx: a(x - run.px),
        dy: a(y - run.py),
        ..default()
    });
}
fn smoke_feedback(p: &mut ArenaPlay, exit: &mut MessageWriter<AppExit>) {
    if p.hold > 0 {
        p.hold -= 1;
        return;
    }
    p.frame += 1;
    assert!(
        p.frame < 6000,
        "Feedback smoke stalled on phase {}",
        p.stage
    );
    if p.frame <= 24 {
        return;
    }
    let shot = match p.stage {
        0 => {
            p.difficulty_open = Some(StartScope::Expedition);
            p.difficulty_choice = 9;
            Some("spark-feedback-nine.png")
        }
        1 => {
            p.difficulty_open = None;
            let seed = (1..1000)
                .find(|&seed| {
                    let mut r = Run::new();
                    r.resume_seeded(2, 0, 1, seed);
                    r.room_doors().len() == 4
                })
                .unwrap();
            p.run.resume_seeded(2, 0, 1, seed);
            // Snapshot the state after a clear, then drive actual door input.
            p.run.mode = Mode::Fork;
            p.run.enemies.clear();
            Some("spark-feedback-doors.png")
        }
        2 => {
            if p.run.mode == Mode::Transit {
                assert_eq!(p.run.next_route, 3);
                Some("spark-feedback-rainbow.png")
            } else if p.run.nearest_door().is_some_and(|d| d.route == 3) {
                p.run.step(Input {
                    confirm: true,
                    ..default()
                });
                None
            } else {
                let x = 330.;
                let y = if (p.run.px - x).abs() > 10. {
                    173.
                } else {
                    72.
                };
                walk_field(&mut p.run, x, y);
                None
            }
        }
        3 => {
            p.run.resume_seeded(5, 0, 1, 13);
            assert!(p.run.enemies.is_empty() && p.run.forge_available());
            Some("spark-feedback-workshop.png")
        }
        4 => {
            if p.run.bench_ui {
                Some("spark-feedback-workbench.png")
            } else {
                let (x, y) = p.run.bench_spot();
                if (p.run.px - x).hypot(p.run.py - y) < 22. {
                    p.run.step(Input {
                        forge: true,
                        ..default()
                    });
                } else {
                    walk_field(&mut p.run, x, y);
                }
                None
            }
        }
        5 => {
            for select in [7, 8, 3] {
                p.run.step(Input {
                    select: Some(select),
                    confirm: true,
                    ..default()
                });
            }
            assert_eq!(p.run.fusion.slots.iter().flatten().count(), 1);
            p.run.step(Input {
                forge: true,
                ..default()
            });
            Some("spark-feedback-crate.png")
        }
        6 => {
            if p.run.fusion.slots.iter().flatten().count() == 2 {
                let save = decode_checkpoint(&checkpoint(&p.run)).unwrap();
                assert_eq!(save.fusion.slots, p.run.fusion.slots);
                Some("spark-feedback-two-guns.png")
            } else {
                let (x, y) = p.run.crate_spot();
                if (p.run.px - x).hypot(p.run.py - y) < 22. {
                    p.run.step(Input {
                        forge: true,
                        ..default()
                    });
                } else {
                    walk_field(&mut p.run, x, y);
                }
                None
            }
        }
        7 => {
            let seed = (1..1000)
                .find(|&seed| {
                    let mut r = Run::new();
                    r.resume_seeded(7, 0, 1, seed);
                    r.has_case() && r.chest_roll().0 == 3
                })
                .unwrap();
            p.run.resume_seeded(7, 0, 1, seed);
            assert!(p.run.enemies.is_empty());
            Some("spark-feedback-case.png")
        }
        8 => {
            let (x, y) = p.run.case_spot();
            if p.run.case_taken {
                assert_eq!(p.run.upgrade_kits, 1);
                let toast = p.loot_toast.as_ref().expect("case produced a receipt");
                assert_eq!(toast.item, crate::case_toast::Item::Coupler);
                assert_eq!(toast.outcome, crate::case_toast::Outcome::Received);
                assert!(toast.visible(&p.run));
                Some("spark-feedback-case-reel.png")
            } else {
                if (p.run.px - x).hypot(p.run.py - y) < 22. {
                    p.run.step(Input {
                        forge: true,
                        ..default()
                    });
                    resolve_case(p);
                } else {
                    walk_field(&mut p.run, x, y);
                }
                None
            }
        }
        9 => {
            p.loot_toast.as_mut().unwrap().skip(&p.run, false);
            Some("spark-feedback-case-loot.png")
        }
        10 => {
            p.bag_open = true;
            p.bag_choice = 4;
            Some("spark-feedback-bag.png")
        }
        11 => {
            p.bag_open = false;
            p.run.resume_seeded(2, 0, 9, 13);
            assert!(!p.loot_toast.as_ref().unwrap().visible(&p.run));
            p.run.invuln = 600;
            p.stage = 12;
            None
        }
        12 => {
            if p.run.hazards.iter().any(|h| h.warn > 0) {
                Some("spark-feedback-hazards.png")
            } else {
                p.run.step(Input::default());
                None
            }
        }
        13 => {
            println!(
                "Difficulty 9, four world doors, rainbow entry, physical workshop, double-slot refill, deterministic case receipt, and bag rendered."
            );
            exit.write(AppExit::Success);
            return;
        }
        _ => unreachable!(),
    };
    if let Some(name) = shot {
        p.stage += 1;
        p.hold = 15;
        p.shot = Some(name);
    }
}

fn smoke_aim(p: &mut ArenaPlay, exit: &mut MessageWriter<AppExit>) {
    if p.hold > 0 {
        p.hold -= 1;
        return;
    }
    p.frame += 1;
    assert!(p.frame < 240, "Arena auto-aim smoke stalled");
    if p.frame <= 22 {
        return;
    }
    match p.stage {
        0 => {
            p.run.auto_aim = true;
            p.run.step(Input {
                confirm: true,
                ..default()
            });
            p.stage = 1;
        }
        1 => {
            p.run.step(Input {
                fire: true,
                ..default()
            });
            if let Some(target) = p.run.aim_target {
                assert!(p.run.enemies[target].hp > 0);
                assert!(p.run.shots.iter().any(|s| !s.hostile));
                p.shot = Some("spark-aim-locked.png");
                p.hold = 15;
                p.stage = 2;
            }
        }
        2 => {
            p.run.step(Input {
                fire: true,
                ax: 1,
                ..default()
            });
            assert!(p.run.aim_target.is_none());
            assert_eq!(p.run.aim, (1., 0.));
            p.shot = Some("spark-aim-manual.png");
            p.hold = 15;
            p.stage = 3;
        }
        3 => {
            p.run.auto_aim = false;
            p.run.step(Input {
                fire: true,
                ..default()
            });
            assert!(p.run.aim_target.is_none());
            assert_eq!(p.run.aim, (1., 0.));
            println!(
                "Arena auto aim: real shot without arrows, selected enemy, arrow override and disabled mode."
            );
            exit.write(AppExit::Success);
        }
        _ => unreachable!(),
    }
}

fn smoke_grimoire(p: &mut ArenaPlay, exit: &mut MessageWriter<AppExit>) {
    if p.hold > 0 {
        p.hold -= 1;
        return;
    }
    for _ in 0..10 {
        p.frame += 1;
        assert!(
            p.frame < 6000 && p.run.mode != Mode::Dead,
            "Grimoire smoke stopped at {}",
            p.stage
        );
        let shot = match p.stage {
            0 if p.settings_open => Some("spark-grimoire-settings.png"),
            1 if p.options.music != 30 && p.options.reduced && p.options.fullscreen => {
                Some("spark-grimoire-settings-changed.png")
            }
            2 if p.town.magic_menu && p.town.hero.level() < 5 => Some("spark-grimoire-locked.png"),
            3 if p.town.hero.level() == 5 && p.town.hero.school.is_none() => {
                Some("spark-grimoire-schools.png")
            }
            4 if p.town.hero.slots[0] == Some(30) => Some("spark-grimoire-book.png"),
            5 if p.town.academy_menu => Some("spark-grimoire-lessons.png"),
            6 if p.run.trial == Some(7) && p.run.spell_cooldown[0] > 0 => {
                Some("spark-grimoire-cast.png")
            }
            7 if p.run.mode == Mode::Won && p.town.academy.mastery() == 1 => {
                Some("spark-grimoire-passed.png")
            }
            8 if p.home => Some("spark-grimoire-reward.png"),
            9 => {
                let mut restored =
                    sparkshaft::academy::MageProgress::decode(&p.town.academy.encode()).unwrap();
                assert_eq!(restored.mastery(), 1);
                assert!(!restored.claim(0));
                assert_eq!(p.town.hero.school, Some(1));
                println!(
                    "Settings adjusted, grimoire locked until 5, school and spell prepared, actual cast and lesson win, one-time reward verified."
                );
                exit.write(AppExit::Success);
                return;
            }
            _ => None,
        };
        if let Some(name) = shot {
            p.stage += 1;
            p.hold = 12;
            p.shot = Some(name);
            return;
        }
        let keys = match p.stage {
            0 => {
                p.settings_open = true;
                continue;
            }
            1 => {
                p.settings_selected = 0;
                settings_keys(&mut p.options, &mut p.settings_selected, 0, 1, false);
                p.settings_selected = 2;
                settings_keys(&mut p.options, &mut p.settings_selected, 0, 0, true);
                p.settings_selected = 3;
                settings_keys(&mut p.options, &mut p.settings_selected, 0, 0, true);
                assert_eq!(
                    sparkshaft::options::Options::decode(&p.options.encode()),
                    Some(p.options)
                );
                continue;
            }
            2 => {
                p.settings_open = false;
                TownKeys {
                    magic: true,
                    ..default()
                }
            }
            3 => {
                // Capture a known level-5 profile via the actual receipt functions.
                for n in 1..=9 {
                    p.town.hero.award_campaign(n, false, false);
                }
                p.town.hero.award_contract(0);
                continue;
            }
            4 => {
                if p.town.hero.school.is_none() && p.town.magic_selected != 1 {
                    TownKeys {
                        select: Some(1),
                        enter: true,
                        ..default()
                    }
                } else {
                    TownKeys {
                        enter: true,
                        ..default()
                    }
                }
            }
            5 if p.town.magic_menu => TownKeys {
                back: true,
                ..default()
            },
            5 if p.town.dialog == Some(8) => TownKeys {
                blueprints: true,
                ..default()
            },
            5 => town_toward(&p.town, 8),
            6 if p.home => TownKeys {
                select: Some(0),
                enter: true,
                ..default()
            },
            6 => {
                p.run.step(Input {
                    spell: Some(0),
                    ..default()
                });
                continue;
            }
            7 => {
                let prev = p.run.mode;
                let mut k = crate::delve_bot::autopilot(&p.run, p.frame);
                if p.run.spell_cooldown[0] == 0 && p.frame % 19 == 0 {
                    k.spell = Some(0);
                }
                p.run.step(k);
                reward_after_tick(p, prev);
                continue;
            }
            8 => {
                home(p, Some("УРОК ЗАЧТЁН. МАСТЕРСТВО ВЫРОСЛО."));
                continue;
            }
            _ => TownKeys::default(),
        };
        let act = p.town.step(keys);
        apply_town(p, act);
    }
}

fn smoke_descent(p: &mut ArenaPlay, exit: &mut MessageWriter<AppExit>) {
    if p.hold > 0 {
        p.hold -= 1;
        return;
    }
    if p.frame == 0 {
        // Begin at a supplied campaign checkpoint, then finish the actual fight.
        // No victory or relic state is injected.
        let mut b = Build::default();
        for n in 1..=34 {
            if let Some(chip) = b.offers(n, 0)[0] {
                b.take(chip, n);
            }
        }
        let mut run = Run::from_checkpoint(47, 0, b, 6).unwrap();
        run.spells_unlocked = 31;
        p.run = run;
    }
    for _ in 0..15 {
        p.frame += 1;
        assert!(
            p.frame < 16000,
            "Descent smoke stalled at {} / {:?}",
            p.run.endless_floor,
            p.run.mode
        );
        let shot = match p.stage {
            0 if p.run.mode == Mode::Won && p.town.descent.unlocked => {
                Some("spark-descent-finale.png")
            }
            1 if p.run.endless_floor == 1 && p.run.mode == Mode::Fight => {
                Some("spark-descent-floor.png")
            }
            2 if p.run.endless_floor == 6
                && p.run.enemies.iter().any(|e| e.kind == 55 && e.windup > 0) =>
            {
                Some("spark-descent-boss.png")
            }
            3 if p.run.endless_floor >= 7 => {
                let mut restored =
                    sparkshaft::endless::EndlessProfile::decode(&p.town.descent.encode()).unwrap();
                assert!(restored.unlocked && restored.best >= 6);
                assert!(!restored.record(2));
                println!(
                    "Descent render: actual final fight, postgame unlock, six replayed floors plus first guardian, preserved high score."
                );
                exit.write(AppExit::Success);
                return;
            }
            _ => None,
        };
        if let Some(f) = shot {
            p.stage += 1;
            p.hold = 12;
            p.shot = Some(f);
            return;
        }
        if p.stage == 1 && p.run.mode == Mode::Won {
            p.run.start_endless();
        } else {
            let prev = p.run.mode;
            p.run.step(crate::delve_bot::autopilot(&p.run, p.frame));
            reward_after_tick(p, prev);
        }
    }
}

// This shares the integration harness's legal Input-only controls.
fn smoke(p: &mut ArenaPlay, exit: &mut MessageWriter<AppExit>) {
    if p.hold > 0 {
        p.hold -= 1;
        return;
    }
    for _ in 0..12 {
        p.frame += 1;
        assert!(
            p.frame <= 7200 && p.run.mode != Mode::Dead,
            "Arena render stalled at {:?}, room {}, capture stage {}",
            p.run.mode,
            p.run.room + 1,
            p.stage
        );
        let now = p.run.mode;
        let (want, file) = match p.stage {
            0 => (now == Mode::Title, "spark-arena-title.png"),
            1 => (
                now == Mode::Fight && p.run.shots.iter().any(|s| !s.hostile),
                "spark-arena-combat.png",
            ),
            2 => (now == Mode::Reward, "spark-arena-draft.png"),
            3 => (now == Mode::Fork, "spark-arena-fork.png"),
            4 => (
                now == Mode::Transit && p.run.transit > 7 && p.run.transit < 19,
                "spark-arena-transit.png",
            ),
            5 => (
                now == Mode::Fight && p.run.room == 1,
                "spark-arena-arrival.png",
            ),
            6 => (
                now == Mode::Fork
                    && p.run.room >= 1
                    && p.run.build.owned.iter().filter(|b| **b).count() >= 2,
                "spark-arena-stacked.png",
            ),
            7 => (
                p.run.bench_ui && p.run.fusion.remaining() == 3,
                "spark-arena-forge.png",
            ),
            8 => (p.run.bench_burst == 46, "spark-arena-charge.png"),
            9 => (p.run.bench_burst == 25, "spark-arena-burst.png"),
            10 => (
                p.run.bench_ui && p.run.craft_count == 3 && p.run.bench_burst == 0,
                "spark-arena-wreck.png",
            ),
            11 => (
                now == Mode::Fight && p.run.spell_cooldown[0] > 0 && p.run.attack_count > 0,
                "spark-arena-spell.png",
            ),
            12 => (now == Mode::Pause, "spark-arena-pause.png"),
            _ => {
                println!(
                    "Forge render: elite clear, invalid craft free, three successful fusions, charge and blue burst, carried blend and spell, pause."
                );
                exit.write(AppExit::Success);
                return;
            }
        };
        if want {
            p.stage += 1;
            p.hold = 12;
            p.shot = Some(file);
            return;
        }
        let i = if p.stage == 12 {
            Input {
                escape: true,
                ..default()
            }
        } else if (7..=10).contains(&p.stage) {
            if !p.run.bench_ui {
                Input {
                    forge: true,
                    ..default()
                }
            } else if p.run.bench_burst > 0 {
                Input::default()
            } else {
                let active = p.run.active_gun().unwrap();
                let step = match (
                    p.run.craft_count,
                    p.run.bench_notice,
                    p.run.fusion.reserve(),
                ) {
                    (0, 0, _) => Some(3), // Invalid: room 2 does not award SpellSpark.
                    (0, 2, _) => {
                        assert_eq!(p.run.fusion.remaining(), 3);
                        Some(0)
                    }
                    (1, _, _) => {
                        assert_eq!(active.patterns, 3);
                        Some(1)
                    }
                    (2, _, Some(_)) => Some(4), // Retrieve a donor without charging the bench.
                    (2, _, None) => {
                        assert_eq!(p.run.fusion.remaining(), 1);
                        Some(0)
                    }
                    _ => None,
                };
                Input {
                    select: step,
                    confirm: step.is_some(),
                    ..default()
                }
            }
        } else if p.stage == 11 && p.run.bench_ui {
            assert_eq!(p.run.active_gun().unwrap().patterns, 7);
            assert_eq!(p.run.active_gun().unwrap().relics, 1);
            Input {
                forge: true,
                ..default()
            }
        } else if p.stage == 11 && now == Mode::Fight {
            assert_ne!(p.run.spells_unlocked & 1, 0);
            Input {
                spell: Some(0),
                fire: true,
                ..default()
            }
        } else if now == Mode::Fork && p.run.room == 0 {
            Input {
                select: Some(1),
                confirm: true,
                ..default()
            }
        } else {
            crate::delve_bot::autopilot(&p.run, p.frame)
        };
        p.run.step(i);
    }
}

#[derive(Default)]
struct FrameStats {
    first: Option<std::time::Instant>,
    count: u32,
    sum: Duration,
    longest: Duration,
}

fn compose(
    mut cmd: Commands,
    p: Res<ArenaPlay>,
    s: Res<Display>,
    mut images: ResMut<Assets<Image>>,
    mut timings: Local<FrameStats>,
) {
    let started = p.feedback_smoke.then(std::time::Instant::now);
    if let Some(mut img) = images.get_mut(&s.texture)
        && let Some(out) = img.data.as_mut()
    {
        use crate::steam_chrome::{Panel, decorate};
        let panel = if p.settings_open {
            if let Some(menu) = &p.accessibility_menu {
                accessibility_settings::paint(out, menu, &p.options);
            } else if let Some(menu) = &p.controls_menu {
                crate::controls_paint::paint(out, menu, &p.controls);
            } else {
                crate::options_paint::paint_with_error(
                    out,
                    &p.options,
                    p.settings_selected,
                    p.settings_error,
                    Some(&p.controls),
                );
            }
            Panel::Settings
        } else if guardian_desk_runtime::paint(out, &p) {
            if p.guardian_desk.arena().is_some() {
                Panel::Arena
            } else {
                Panel::Town
            }
        } else if p.home {
            if matches!(p.story_page, Some(StoryPage::Foma | StoryPage::RelayFoma | StoryPage::RosterTown(_))) {
                town_paint::story_backdrop_bound(out, &p.town, Some(&p.controls));
            } else {
                town_paint::paint_bound(out, &p.town, Some(&p.controls));
            }
            if !p.settings_open && p.difficulty_open.is_none() && p.field_guide.is_none() {
                outpost_epilogue::paint(out, &p);
            }
            guardian_desk_runtime::sign(out, &p);
            if p.town.magic_menu {
                Panel::Grimoire
            } else {
                Panel::Town
            }
        } else {
            delve_paint::paint_adjusted_bound(out, &p.run, p.options.reduced, Some(&p.controls));
            accessibility_settings::paint_arena(out, &p);
            Panel::Arena
        };
        if (!p.smoke || p.feedback_smoke || p.permits_smoke || p.inventory_smoke)
            && !p.settings_open
        {
            if let Some(scope) = p.difficulty_open {
                crate::feedback_menu::difficulty(
                    out,
                    p.difficulty_choice,
                    p.title_resumable,
                    p.difficulty_confirm,
                    scope == StartScope::FullGame,
                    p.difficulty_error,
                    &selector_progress(&p, scope),
                );
            } else if p.bag_open {
                crate::arena_bag_paint::paint_bound(
                    out,
                    &p.run,
                    p.bag_choice,
                    p.bag_hover,
                    p.bag_drag,
                    p.bag_notice,
                    Some(&p.controls),
                );
            } else if !p.home && p.run.mode == Mode::Title {
                crate::feedback_menu::title(out, p.title_selected, p.title_resumable);
            } else if !p.home
                && let Some(toast) = &p.loot_toast
            {
                crate::case_toast::paint_bound(out, &p.run, toast, p.options.reduced, Some(&p.controls));
            }
        }
        let story_key = |action| crate::controls::key_label(p.controls.binding(action).primary);
        let story_interact = story_key(story_interaction(p.home, p.run.mode));
        decorate(
            out,
            panel,
            if p.home { p.town.tick } else { p.run.tick },
            p.options.reduced,
        );
        if !p.settings_open
            && p.difficulty_open.is_none()
            && p.field_guide.is_none()
            && p.guardian_desk.arena().is_none()
            && !p.guardian_desk.open
        {
            if !p.master_c.open() {
                master_wave_a_runtime::paint(out, &p);
            }
            if !p.master_c.open() {
                masterwork_c_runtime::paint(out, &p);
                if !p.bag_open && p.pair_menu.is_none() && p.story_page.is_none() {
                    masterwork_c_runtime::combat(out, &p);
                }
            }
        }
        if p.master_c.open() && !p.settings_open {
            masterwork_c_runtime::paint(out, &p);
        } else if let Some(guide) = &p.field_guide {
            crate::field_guide::paint(out, guide);
        } else if !p.settings_open
            && p.difficulty_open.is_none()
            && p.guardian_desk.arena().is_none()
            && !p.guardian_desk.open
        {
            field_loadout::paint(out, &p);
            melee_depot::paint(out, &p);
            pair_setup::paint(out, &p);
            if let Some(battle) = &p.story_battle {
                story_act_paint::battle(
                    out,
                    battle,
                    &p.run,
                    p.story_save_error,
                    story_key(Bind::Fire),
                    p.options.mouse_combat,
                );
            } else if let Some(page) = p.story_page {
                // Keep the speaker and place in view, but mute the old NPC
                // prompts while the story modal owns keyboard focus.
                for pixel in out.chunks_exact_mut(4) {
                    for channel in &mut pixel[..3] {
                        *channel /= 3;
                    }
                }
                if p.home {
                    use crate::story_portrait_art as portraits;
                    let portrait = match page {
                        StoryPage::Foma => Some((Recipient::Foma, portraits::foma_act(p.story))),
                        StoryPage::RelayFoma => Some((Recipient::Foma, portraits::foma_relay(p.relay))),
                        StoryPage::RosterTown(person) => {
                            let expression = if p.story_exp.outpost_done {
                                portraits::Expression::Relieved
                            } else if matches!(p.roster, Roster::Warned(..)) {
                                portraits::Expression::Working
                            } else {
                                portraits::speaker(p.roster, person)
                            };
                            Some((person, expression))
                        }
                        _ => None,
                    };
                    if let Some((person, expression)) = portrait {
                        portraits::draw(out, 39, 32, person, expression);
                    }
                }
                if let StoryPage::BattleOffer(case) = page {
                    story_act_paint::battle_offer(out, case);
                } else if matches!(
                    page,
                    StoryPage::RosterTown(_) | StoryPage::RosterEvidence(_)
                ) {
                    story_act_paint::roster_page(out, page, p.roster, p.story_save_error, p.story_exp);
                } else if matches!(page, StoryPage::RelayFoma | StoryPage::RelayDevice(_)) {
                    story_act_paint::relay_page(out, page, p.story, p.relay, p.story_save_error);
                } else {
                    story_act_paint::paint(out, page, p.story, p.story_save_error);
                }
            } else if p.home && roster_npc(&p).is_some() {
                story_act_paint::roster_prompt(out, story_interact);
            } else if p.home && p.town.dialog == Some(0) && !p.town.whistle_page {
                story_act_paint::prompt(out, p.story.ending().is_some(), story_interact);
            } else if !p.home
                && !p.bag_open
                && !p.run.bench_ui
                && p.loot_toast.is_none()
                && p.story.station_visible(&p.run)
            {
                story_act_paint::marker(
                    out,
                    p.story.can_listen(&p.run),
                    p.run.mode == Mode::Reward,
                    story_interact,
                );
            } else if !p.home
                && !p.bag_open
                && !p.run.bench_ui
                && p.loot_toast.is_none()
                && p.relay.visible(p.story, &p.run)
                && let Some(choice) = p.story.ending()
            {
                story_act_paint::relay_marker(
                    out,
                    choice,
                    p.relay,
                    p.relay.nearby(p.story, &p.run),
                    story_interact,
                );
            } else if !p.home
                && !p.bag_open
                && !p.run.bench_ui
                && p.loot_toast.is_none()
                && p.roster.visible(&p.run)
            {
                story_act_paint::roster_markers(out, p.roster.near(&p.run), p.watching.ticks);
            } else if let Some(case) = available_battle(&p) {
                story_act_paint::battle_portal(
                    out,
                    case,
                    case.near_portal(&p.run),
                    story_interact,
                );
            }
        }
        training_yard_runtime::paint(out, &p);
    }
    if let Some(started) = started {
        let elapsed = started.elapsed();
        let first = *timings.first.get_or_insert(started);
        timings.count += 1;
        timings.sum += elapsed;
        timings.longest = timings.longest.max(elapsed);
        if timings.count.is_multiple_of(60) {
            let paint_avg = timings.sum.as_secs_f64() * 1000. / f64::from(timings.count);
            let paint_max = timings.longest.as_secs_f64() * 1000.;
            let hz = f64::from(timings.count - 1) / started.duration_since(first).as_secs_f64();
            eprintln!(
                "Offscreen submit {hz:.1} frames/s (60 cap; no display present), CPU paint {paint_avg:.2} ms avg, {paint_max:.2} ms max ({} frames)",
                timings.count
            );
        }
    }
    if let (Some(file), Some(target)) = (p.shot, &s.target) {
        cmd.spawn(Screenshot::image(target.clone()))
            .observe(save_to_disk(file));
    }
}

#[cfg(feature = "sound")]
#[derive(Component)]
struct Ambient(bool);
#[cfg(feature = "sound")]
#[derive(Component)]
struct FxVolume;
#[cfg(feature = "sound")]
fn sound(
    mut cmd: Commands,
    p: Res<ArenaPlay>,
    server: Res<AssetServer>,
    ambient: Query<(Entity, &Ambient)>,
    mut live: Query<
        (&mut bevy::audio::AudioSink, Has<Ambient>),
        Or<(With<Ambient>, With<FxVolume>)>,
    >,
) {
    use bevy::audio::{AudioPlayer, AudioSinkPlayback, PlaybackSettings, Volume};
    if p.smoke {
        return;
    }
    let music = if p.muted {
        0.0
    } else {
        f32::from(p.options.music) / 100.
    };
    let fx = if p.muted {
        0.0
    } else {
        f32::from(p.options.effects) / 100.
    };
    for (mut sink, is_music) in &mut live {
        let volume = Volume::Linear(if is_music { music } else { fx });
        if sink.volume() != volume {
            sink.set_volume(volume);
        }
    }
    let mut has_track = false;
    for (e, a) in &ambient {
        if a.0 == p.home {
            has_track = true;
        } else {
            cmd.entity(e).despawn();
        }
    }
    if !has_track {
        cmd.spawn((
            Ambient(p.home),
            AudioPlayer::new(server.load(if p.home {
                "audio/town-loop.wav"
            } else {
                "audio/music.wav"
            })),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(music)),
        ));
    }
    if fx <= 0. {
        return;
    }
    for s in p.cues.iter().take(7) {
        cmd.spawn((
            FxVolume,
            AudioPlayer::new(server.load(format!("audio/{s}.wav"))),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(fx)),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn legacy_checkpoint_body(src: &str) -> Vec<&str> {
        let mut words = src.split_whitespace().collect::<Vec<_>>();
        for slot in &mut words[19..23] {
            if *slot == "-" {
                *slot = "255";
            }
        }
        words
    }
    #[test]
    fn v3_v4_checkpoints_migrate_and_v5_preserves_seed_bag_and_claim() {
        let mut r = Run::new();
        r.resume_seeded(5, 0, 9, 13);
        r.gun_ids[0] = 6;
        r.spare_guns[1] = Some(19);
        r.upgrade_kits = 2;
        r.case_taken = true;
        let s = checkpoint(&r);
        let cur = decode_checkpoint(&s).unwrap();
        assert_eq!(
            (
                cur.difficulty,
                cur.run_seed,
                cur.upgrade_kits,
                cur.case_taken
            ),
            (9, 13, 2, true)
        );
        assert_eq!(cur.spare_guns[1], Some(19));
        let mut words = s.split_whitespace().collect::<Vec<_>>();
        for slot in &mut words[19..23] {
            if *slot == "-" {
                *slot = "255";
            }
        }
        let v4 = format!("sparkshaft-arena-4 {}", words[1..23].join(" "));
        let v4 = decode_checkpoint(&v4).unwrap();
        assert_eq!(
            (v4.difficulty, v4.run_seed, v4.upgrade_kits, v4.case_taken),
            (9, 13, 2, true)
        );
        assert!(v4.pending_case.is_none());
        let old = format!("sparkshaft-arena-3 {}", words[1..15].join(" "));
        let old = decode_checkpoint(&old).unwrap();
        assert_eq!((old.room, old.gun_ids[0], old.difficulty), (5, 6, 1));
        assert!(!old.case_taken);
    }
    #[test]
    fn v8_checkpoint_preserves_stowed_gun_and_v6_plain_loot_migrates() {
        use sparkshaft::delve_forge::Item;
        let mut r = Run::new();
        r.resume_seeded(5, 0, 1, 15);
        assert!(r.fusion.open(6, false, false));
        assert!(r.fusion.award_relic(Item::RingEtching));
        r.fusion.fuse_relic(1, Item::RingEtching).unwrap();
        r.fusion.leave();
        r.gun_ids[1] = 20;
        r.masterguns[1] = 2;
        r.spare_guns[2] = Some(25);
        r.upgrade_kits = 3;
        let active_before = r.fusion.slots;
        let checkpoint_before = checkpoint(&r);
        let v6 = format!(
            "sparkshaft-arena-6 {}",
            legacy_checkpoint_body(&checkpoint_before)[1..28].join(" ")
        );
        let migrated = decode_checkpoint(&v6).unwrap();
        assert_eq!(migrated.spare_guns[2], Some(25));
        assert_eq!(migrated.spare_gun_meta, [None; 4]);
        r.bag_transfer(5, 1).unwrap();
        let save = checkpoint(&r);
        let mut read = decode_checkpoint(&save).unwrap();
        assert_eq!(read.spare_gun_meta, r.spare_gun_meta);
        assert_eq!(read.spare_guns, r.spare_guns);
        assert_eq!(read.upgrade_kits, 3);
        assert_eq!(read.fusion.slots[1], None);
        assert!(decode_checkpoint(&save.replace("1.2.1.2.0.20.2", "1.2.1.2.0.29.2")).is_none());
        read.bag_enter(1).unwrap();
        assert_eq!(read.fusion.slots, active_before);
        assert_eq!(read.gun_ids[1], 20);
        assert_eq!(read.masterguns[1], 2);
        assert_eq!(read.spare_guns, [None, None, Some(25), None]);
    }

    fn wide_id_case() -> Run {
        let mut r = Run::new();
        let found = (1..100_000).any(|seed| {
            r.resume_seeded(7, 0, 1, seed);
            r.has_case()
        });
        assert!(found);
        assert!(r.fusion.open(6, false, false));
        assert!(
            r.fusion
                .award_relic(sparkshaft::delve_forge::Item::RingEtching)
        );
        r.fusion.fuse_guns(1).unwrap();
        r.fusion
            .fuse_relic(1, sparkshaft::delve_forge::Item::RingEtching)
            .unwrap();
        r.fusion.claim_reserve(0).unwrap();
        r.fusion.leave();
        r
    }

    #[test]
    fn v7_hybrid_and_fixed_case_migrate_without_reroll_or_loss() {
        let mut r = wide_id_case();
        r.gun_ids = [12, 20, 26];
        r.masterguns[1] = 2;
        r.spare_guns[0] = Some(24);
        r.pending_case = Some(CaseReward::Gun(29));
        r.bag_transfer(5, 1).unwrap();
        let v8 = checkpoint(&r);
        let v7 = format!(
            "sparkshaft-arena-7 {}",
            legacy_checkpoint_body(&v8)[1..].join(" ")
        );
        let migrated = decode_checkpoint(&v7).unwrap();
        assert_eq!(migrated.pending_case, Some(CaseReward::Gun(29)));
        assert_eq!(migrated.spare_gun_meta, r.spare_gun_meta);
        assert_eq!(migrated.spare_guns, r.spare_guns);
        assert_eq!(migrated.fusion.encode(), r.fusion.encode());
        assert_eq!(checkpoint(&migrated), v8);
        assert!(decode_checkpoint_in_catalog(&v7.replace("g29", "g255"), 300).is_none());
    }

    #[test]
    fn v8_wide_ids_do_not_alias_empty_or_unlock_nonexistent_models() {
        let mut r = wide_id_case();
        r.gun_ids = [255, 279, 65535];
        r.masterguns[1] = 2;
        r.spare_guns[0] = Some(255);
        r.pending_case = Some(CaseReward::Gun(279));
        r.bag_transfer(5, 1).unwrap();
        let v8 = checkpoint(&r);
        assert!(decode_checkpoint(&v8).is_none()); // current catalog still only has 30 entries
        assert!(decode_checkpoint_in_catalog(&v8, 280).is_none()); // 65535 not defined
        let migrated = decode_checkpoint_in_catalog(&v8, 65_536).unwrap();
        assert_eq!(migrated.pending_case, Some(CaseReward::Gun(279)));
        assert_eq!(migrated.gun_ids, [255, 279, 65535]);
        assert_eq!(migrated.spare_guns, [Some(255), Some(279), None, None]);
        assert_eq!(migrated.spare_gun_meta, r.spare_gun_meta);
        assert_eq!(migrated.masterguns, r.masterguns);
        assert_eq!(checkpoint(&migrated), v8);
        let words: Vec<_> = v8.split_whitespace().collect();
        for (column, bad) in [
            (9, "65536"),
            (19, "-2"),
            (21, "+255"),
            (22, "0027"),
            (23, "g65536"),
            (29, "1.3.1.2.255.278.65535"),
        ] {
            let mut corrupt = words.clone();
            corrupt[column] = bad;
            assert!(
                decode_checkpoint_in_catalog(&corrupt.join(" "), 65_536).is_none(),
                "invalid token {bad} at column {column}"
            );
        }
        let only_280 = v8.replace("65535", "279");
        assert!(decode_checkpoint_in_catalog(&only_280, 280).is_some());
    }
    #[test]
    fn equipment_panel_only_equips_confirmed_tools_and_never_rewrites_current_run() {
        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_secs_f32(1. / 60.));
        let mut p = load_play(&[], None).unwrap();
        home(&mut p, None);
        app.insert_resource(p)
            .insert_resource(time)
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, update);
        let press = |a: &mut App, key: KeyCode| {
            let mut input = ButtonInput::default();
            input.press(key);
            a.world_mut().insert_resource(input);
            a.update();
        };
        press(&mut app, KeyCode::KeyG);
        press(&mut app, KeyCode::ArrowDown);
        press(&mut app, KeyCode::Enter);
        assert_eq!(app.world().resource::<ArenaPlay>().loadout, 0);
        assert_eq!(app.world().resource::<ArenaPlay>().loadout_menu, Some(1));
        {
            let mut p = app.world_mut().resource_mut::<ArenaPlay>();
            assert!(p.difficulty_progress.record_clear(1));
        }
        press(&mut app, KeyCode::Enter);
        assert_eq!(app.world().resource::<ArenaPlay>().loadout, 1);
        press(&mut app, KeyCode::Escape);
        let mut p = app.world_mut().resource_mut::<ArenaPlay>();
        assert_eq!(p.loadout_menu, None);
        assert_eq!(p.run.mech, sparkshaft::delve::mech::Mech::Spent);
        apply_town(&mut p, TownAction::New);
        assert_eq!(p.run.mech, sparkshaft::delve::mech::Mech::Available);
    }

    #[test]
    fn settings_inputs_change_each_actual_option_and_reset() {
        let mut opts = sparkshaft::options::Options::default();
        let initial = opts;
        let mut row = 0;
        assert!(settings_keys(&mut opts, &mut row, 0, -1, false));
        assert_eq!(opts.music, 20);
        assert!(settings_keys(&mut opts, &mut row, 1, 1, false));
        assert_eq!(opts.effects, 56);
        assert!(settings_keys(&mut opts, &mut row, 1, 0, true));
        assert_eq!(
            window_mode(opts.fullscreen),
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        );
        assert!(settings_keys(&mut opts, &mut row, 1, 0, true));
        assert!(opts.reduced);
        assert_eq!(
            sparkshaft::options::Options::decode(&opts.encode()),
            Some(opts)
        );
        assert!(settings_keys(&mut opts, &mut row, 1, 0, true));
        assert!(!opts.auto_aim);
        assert!(settings_keys(&mut opts, &mut row, 1, 0, true));
        assert!(!opts.target_marker);
        assert!(settings_keys(&mut opts, &mut row, 1, 0, true));
        assert!(!opts.hints);
        assert!(settings_keys(&mut opts, &mut row, 1, 0, true));
        assert!(opts.mouse_combat);
        assert!(settings_keys(&mut opts, &mut row, 1, -1, false));
        assert_eq!(opts.window_scale, 2);
        assert_eq!(preferred_pixels(4, Some((1366, 768))), (1152, 648));
        assert_eq!(preferred_pixels(2, Some((1920, 1080))), (768, 432));
        assert!(!settings_keys(&mut opts, &mut row, 1, 0, true));
        assert!(settings_keys(&mut opts, &mut row, 1, 0, true));
        assert_eq!(opts, initial);
        assert_eq!(window_mode(opts.fullscreen), WindowMode::Windowed);
    }

    #[test]
    fn arena_checkpoint_roundtrips_and_rejects_bad_data() {
        let mut b = Build::default();
        for n in 1..=4 {
            let chip = b.offers(n, 1)[0].unwrap();
            assert!(b.take(chip, n));
        }
        let mut r = Run::from_checkpoint(4, 1, b, 5).unwrap();
        r.weapon = 1;
        r.gun_ids[1] = 7;
        r.spells_unlocked = 1;
        let s = checkpoint(&r);
        let read = decode_checkpoint(&s).unwrap();
        assert_eq!(
            (
                read.room,
                read.route,
                read.hp,
                read.weapon,
                read.spells_unlocked
            ),
            (4, 1, 5, 1, 1)
        );
        assert_eq!(read.build.owned, r.build.owned);
        assert_eq!(read.gun_ids, r.gun_ids);
        assert!(decode_checkpoint(&s.replacen("4 1 5 1 1", "4 1 5 3 1", 1)).is_none());
        assert!(decode_checkpoint(&s.replacen("4 1 5 1 1", "47 1 5 2 32", 1)).is_none());
        assert!(decode_checkpoint("sparkshaft-v2 1 4 legacy").is_none());
    }
}

#[cfg(test)]
#[path = "new_game_tests.rs"]
mod new_game_tests;

#[cfg(test)]
mod cache_receipt_tests {
    use super::*;
    use crate::case_toast::{Item, Outcome};
    fn seeded_case(roll: u8) -> ArenaPlay {
        let route = if roll == 4 { 3 } else { 0 };
        let mut p = load_play(&[], None).unwrap();
        let seed = (1..1000)
            .find(|&seed| {
                p.run.resume_seeded(7, route, 1, seed);
                p.run.has_case() && p.run.chest_roll().0 == roll
            })
            .expect("seeded chest");
        p.run.resume_seeded(7, route, 1, seed);
        (p.run.px, p.run.py) = p.run.case_spot();
        p
    }
    fn open(p: &mut ArenaPlay) {
        p.run.step(Input {
            forge: true,
            ..Default::default()
        });
        resolve_case(p);
    }
    #[test]
    fn remapped_case_and_spell_keys_drive_production_visuals_and_preserve_blocked_loot() {
        const W: usize = 1536;
        const H: usize = 864;
        use KeyCode::*;
        let mut p = seeded_case(1);
        p.home = false;
        p.options.reduced = false;
        p.run.spare_guns = [Some(1); 4];
        let reward = choose_cache_reward(&p);
        assert!(matches!(reward, CaseReward::Gun(_)));
        for (act, key) in [
            (Bind::Bag, KeyZ),
            (Bind::ForkInteract, F12),
            (Bind::Interact, F1),
            (Bind::Spell1, Backspace),
            (Bind::SwitchWeapon, F9),
        ] {
            p.controls.set(act, Some(key), None).unwrap();
        }
        let mut images = Assets::<Image>::default();
        let texture = images.add(Image::new_fill(
            Extent3d { width: W as u32, height: H as u32, depth_or_array_layers: 1 },
            TextureDimension::D2, &[0,0,0,255], TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        ));
        let mut a = App::new();
        a.init_resource::<Time>()
            .insert_resource(ButtonInput::<KeyCode>::default())
            .insert_resource(images)
            .insert_resource(Display { texture: texture.clone(), target: None })
            .insert_resource(p)
            .add_systems(Update, (update, compose).chain());
        let press = |a: &mut App, key| {
            let mut keys = ButtonInput::default();
            keys.press(key);
            a.world_mut().insert_resource(keys);
            a.world_mut().resource_mut::<Time>().advance_by(Duration::from_micros(16667));
            a.update();
        };
        let frame = |a: &App| a.world().resource::<Assets<Image>>()
            .get(&texture).unwrap().data.as_ref().unwrap().clone();
        let expect_glyph = |frame: &[u8], message: &str, (x,y), colors: &[u32]| {
            let seen = colors.iter().any(|&color| {
                let mut expected = vec![0; W*H*4];
                crate::font::label(&mut expected, message, x, y, 1, color);
                let mut count = 0;
                for (want, got) in expected.chunks_exact(4).zip(frame.chunks_exact(4)) {
                    if want[3] != 0 {
                        count += 1;
                        if want != got { return false; }
                    }
                }
                count > 0
            });
            assert!(seen, "missing visual key cue {message:?} at {x},{y}");
        };
        press(&mut a, F1); // Fight's interact is not the fork's interact.
        assert!(a.world().resource::<ArenaPlay>().loot_toast.is_none());
        press(&mut a, F12);
        let p = a.world().resource::<ArenaPlay>();
        assert_eq!(p.run.pending_case,Some(reward));
        assert!(!p.run.case_taken);
        let card_x = if p.run.py >= 147. && p.run.px > 192. { 10 } else { 154 };
        expect_glyph(&frame(&a),"F12 ПРОПУСТИТЬ",(card_x+220-94+4,148),&[0xffeed3]);
        press(&mut a, F12);
        expect_glyph(&frame(&a),"ИНВ. ПОЛОН · Z ОТКРЫТЬ",(card_x+41,184),&[0xff9484]);
        press(&mut a, KeyI);
        assert!(!a.world().resource::<ArenaPlay>().bag_open);
        press(&mut a, KeyZ);
        assert!(a.world().resource::<ArenaPlay>().bag_open);
        expect_glyph(&frame(&a),"BSP",(221,149),&[0xf2deb7,0xb6b8bf]);
        press(&mut a, KeyZ);
        {
            let mut p = a.world_mut().resource_mut::<ArenaPlay>();
            p.run.spare_guns[2] = None;
        }
        press(&mut a, F12);
        let p = a.world().resource::<ArenaPlay>();
        assert!(p.run.case_taken && p.run.pending_case.is_none());
        let CaseReward::Gun(id) = reward else { unreachable!() };
        assert_eq!(p.run.spare_guns[2],Some(id));

        {
            let mut p = a.world_mut().resource_mut::<ArenaPlay>();
            p.run.resume_seeded(0, 0, 1, 23);
            p.run.spells_unlocked = 1;
            p.run.spellbook = None;
            p.loot_toast = None;
        }
        press(&mut a, KeyQ);
        assert_eq!(a.world().resource::<ArenaPlay>().run.spell_cooldown[0],0);
        expect_glyph(&frame(&a),"BSP",(8,207),&[0x8be0dc,0x8ce9e7,0x8e849a]);
        press(&mut a, Backspace);
        assert!(a.world().resource::<ArenaPlay>().run.spell_cooldown[0]>0);
    }

    #[test]
    fn grimoire_remap_split_uses_two_real_presses_without_clearing_a_different_spell() {
        use KeyCode::*;
        use sparkshaft::hero_progress::Progress as HeroProgress;
        let mut p = load_play(&[], None).unwrap();
        p.home = true;
        p.town.magic_menu = true;
        p.town.hero.xp = HeroProgress::threshold(15);
        p.town.hero.tasks = 0b111;
        assert!(p.town.hero.choose_school(0));
        assert!(p.town.hero.learn(0) && p.town.hero.learn(1));
        assert!(p.town.hero.equip(1, 0));
        let mut previous = Controls::default();
        previous.set(Bind::ArtifactRemove, Some(KeyC), None).unwrap();
        previous.set(Bind::TownMagicTab, Some(F12), None).unwrap();
        let older = previous.encode().replace("controls-v4", "controls-v3")
            .replace("town-magic-scrap:X\n", "");
        p.controls = Controls::decode(&older).unwrap();
        assert_eq!(p.controls.binding(Bind::ArtifactRemove).primary, KeyC);
        assert_eq!(p.controls.binding(Bind::TownMagicScrap).primary, KeyX);
        p.controls.set(Bind::TownMagicScrap, Some(Digit1), None).unwrap();
        p.controls.set(Bind::ArtifactUpgrade, Some(F2), None).unwrap();
        p.controls.set(Bind::Spell1, Some(Backspace), None).unwrap();
        let root = std::env::temp_dir().join(format!("spark-grimoire-v4-proof-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let profile = root.join(crate::save_slots::TOWN);
        p.profile_file = Some(profile.clone());
        save_town(&mut p);
        let initial = std::fs::read_to_string(&profile).unwrap();

        const W: usize = 1536;
        const H: usize = 864;
        let mut images = Assets::<Image>::default();
        let texture = images.add(Image::new_fill(
            Extent3d { width: W as u32, height: H as u32, depth_or_array_layers: 1 },
            TextureDimension::D2, &[0,0,0,255], TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        ));
        let mut a = App::new();
        a.init_resource::<Time>()
            .insert_resource(ButtonInput::<KeyCode>::default())
            .insert_resource(images)
            .insert_resource(Display { texture: texture.clone(), target: None })
            .insert_resource(p)
            .add_systems(Update, (update, compose).chain());
        let press = |a: &mut App, keys: &[KeyCode]| {
            let mut input = ButtonInput::default();
            for key in keys { input.press(*key); }
            a.world_mut().insert_resource(input);
            a.world_mut().resource_mut::<Time>().advance_by(Duration::from_micros(16667));
            a.update();
        };
        let glyph = |a: &App, message: &str, x, y, color| {
            let images = a.world().resource::<Assets<Image>>();
            let frame = images.get(&texture).unwrap().data.as_ref().unwrap();
            let mut expected = vec![0;W*H*4];
            crate::font::label(&mut expected, message, x, y, 1, color);
            let pixels = expected.chunks_exact(4).zip(frame.chunks_exact(4))
                .filter(|(want,_)|want[3]!=0).collect::<Vec<_>>();
            assert!(!pixels.is_empty());
            assert!(pixels.iter().all(|(want,got)| want==got), "no {message:?} at {x},{y}");
        };
        press(&mut a,&[Tab]);
        assert_eq!(a.world().resource::<ArenaPlay>().town.magic_focus,None);
        press(&mut a,&[F12]);
        assert_eq!(a.world().resource::<ArenaPlay>().town.magic_focus,Some(0));
        press(&mut a,&[F12]);
        assert_eq!(a.world().resource::<ArenaPlay>().town.magic_focus,None);
        press(&mut a,&[KeyX]);
        assert_eq!(a.world().resource::<ArenaPlay>().town.magic_pending,None);

        // Clear+scrap simultaneously must cancel confirmation and only clear
        // the requested slot. Re-equip the other spell, then retry explicitly.
        press(&mut a,&[Digit1]);
        assert_eq!(std::fs::read_to_string(&profile).unwrap(), initial);
        glyph(&a,"НЕОБРАТИМО. ДЛЯ РАЗБОРА НАЖМИ 1 ЕЩЁ РАЗ.",25,202,0xefb46d);
        glyph(&a,"BSP",40,181,0xefb46d);
        // Closing beats an otherwise-confirming scrap, so no profile write.
        press(&mut a,&[KeyB,Digit1]);
        {
            let mut p = a.world_mut().resource_mut::<ArenaPlay>();
            assert!(!p.town.magic_menu);
            assert_eq!(p.town.magic_pending,None);
            assert!(p.town.hero.knows(0));
            assert_eq!(p.town.hero.slots[0],Some(1));
            p.controls.set(Bind::TownMagic,Some(F6),None).unwrap();
        }
        assert_eq!(std::fs::read_to_string(&profile).unwrap(), initial);
        press(&mut a,&[KeyB]);
        assert!(!a.world().resource::<ArenaPlay>().town.magic_menu);
        press(&mut a,&[F6]);
        assert!(a.world().resource::<ArenaPlay>().town.magic_menu);
        press(&mut a,&[Digit1]);
        press(&mut a,&[F6,Digit1]);
        assert!(!a.world().resource::<ArenaPlay>().town.magic_menu);
        assert_eq!(std::fs::read_to_string(&profile).unwrap(), initial);
        press(&mut a,&[F6]);
        press(&mut a,&[Digit1]);
        press(&mut a,&[KeyC,Digit1]);
        {
            let mut p = a.world_mut().resource_mut::<ArenaPlay>();
            assert_eq!(p.town.magic_pending,None);
            assert!(p.town.hero.knows(0));
            assert_eq!(p.town.hero.slots[0],None);
            assert!(p.town.hero.equip(1,0));
            p.town.magic_slot = 2; // Digit1 is claimed by scrap, not this slot selection.
            save_town(&mut p);
        }
        let ready = std::fs::read_to_string(&profile).unwrap();
        press(&mut a,&[Digit1]);
        assert_eq!(std::fs::read_to_string(&profile).unwrap(), ready);
        {
            let p = a.world().resource::<ArenaPlay>();
            assert_eq!(p.town.magic_slot,2);
            assert_eq!(p.town.magic_pending,Some(0));
            assert!(p.town.hero.knows(0));
            assert_eq!(p.town.hero.slots[0],Some(1));
        }
        press(&mut a,&[Digit1]);
        {
            let p = a.world().resource::<ArenaPlay>();
            assert!(p.town.hero.is_scrapped(0) && !p.town.hero.knows(0));
            assert_eq!(p.town.hero.slots[0],Some(1));
            let saved = std::fs::read_to_string(&profile).unwrap();
            assert_ne!(saved, ready);
            assert!(saved.contains(&p.town.hero.encode()));
        }
        press(&mut a,&[Escape]);
        press(&mut a,&[KeyI]);
        assert!(a.world().resource::<ArenaPlay>().town.artifact_menu);
        glyph(&a,"TAB ГРУППА / ENTER ПЕРЕНОС / F2 РАНГ / ESC НАЗАД",28,192,0xf2deb7);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn same_coupler_after_capacity_clears_and_skip_never_duplicates() {
        let mut p = seeded_case(3);
        p.run.upgrade_kits = 4;
        open(&mut p);
        let full = p.loot_toast.unwrap();
        assert_eq!((full.item, full.outcome), (Item::Coupler, Outcome::Full));
        assert!(!p.run.case_taken);
        open(&mut p); // F skips the reel without taking another result.
        assert_eq!(p.run.upgrade_kits, 4);
        assert!(!p.run.case_taken);
        p.run.upgrade_kits -= 1;
        open(&mut p);
        assert_eq!(p.run.upgrade_kits, 4);
        assert!(p.run.case_taken);
        assert_eq!(p.loot_toast.unwrap().item, full.item);
        open(&mut p);
        assert_eq!(p.run.upgrade_kits, 4);
    }
    #[test]
    fn full_grimoire_reload_preserves_spell_id_even_if_preferred_id_becomes_available() {
        let mut p = seeded_case(0);
        use sparkshaft::hero_progress::Progress;
        p.town.hero.xp = Progress::threshold(15);
        p.town.hero.tasks = 0b111;
        assert!(p.town.hero.choose_school(0));
        let (_, rng) = p.run.chest_roll();
        let first = (rng as usize % 20) as u16;
        for i in 0..10 {
            assert!(p.town.hero.learn((first + i) % 20));
        }
        open(&mut p);
        let receipt = p.loot_toast.unwrap();
        assert_eq!(receipt.outcome, Outcome::Full);
        let Item::Spell(reserved) = receipt.item else {
            panic!("expected spell");
        };
        assert_ne!(reserved, first);
        assert_eq!(p.run.pending_case, Some(CaseReward::Spell(reserved)));
        let written = checkpoint(&p.run);
        assert!(written.starts_with("sparkshaft-arena-8 "));
        assert!(decode_checkpoint(&written.replace(&format!("s{reserved}"), "s150")).is_none());
        let mut reloaded = load_play(&[], None).unwrap();
        reloaded.run = decode_checkpoint(&written).unwrap();
        (reloaded.run.px, reloaded.run.py) = reloaded.run.case_spot();
        reloaded.town.hero = p.town.hero.clone();
        reloaded.town.hero.bag[0] = None;
        assert_eq!(
            choose_cache_reward(&reloaded),
            CaseReward::Spell(first),
            "fixture would have rerolled"
        );
        open(&mut reloaded);
        assert_eq!(reloaded.loot_toast.unwrap().item, Item::Spell(reserved));
        assert!(reloaded.town.hero.knows(reserved));
        assert!(!reloaded.town.hero.knows(first));
        assert!(reloaded.run.pending_case.is_none());
        assert!(reloaded.run.case_taken);
        reloaded.run.resume_seeded(8, 0, 1, reloaded.run.run_seed);
        assert!(reloaded.run.pending_case.is_none());
    }
    #[test]
    fn full_health_gives_actual_tokens_and_all_caps_hold_the_packet() {
        let mut p = seeded_case(4);
        p.run.hp = p.run.max_hp();
        p.town.profile.tokens = 9999;
        p.town.hero.xp = sparkshaft::hero_progress::Progress::threshold(30);
        open(&mut p);
        assert_eq!(p.loot_toast.unwrap().item, Item::Tokens(0));
        assert_eq!(p.loot_toast.unwrap().outcome, Outcome::NoEffect);
        assert!(!p.run.case_taken);
        p.loot_toast = None;
        p.town.profile.tokens -= 3;
        open(&mut p);
        assert_eq!(p.town.profile.tokens, 9999);
        assert!(p.run.case_taken);
        assert_eq!(p.loot_toast.unwrap().item, Item::Tokens(3));
    }
}

#[path = "arcade_smoke.rs"]
mod arcade_smoke;

#[cfg(test)]
#[path = "optional_controls_qa.rs"]
mod optional_controls_qa;

#[cfg(test)]
#[path = "progression_controls_qa.rs"]
mod progression_controls_qa;

#[path = "field_loadout.rs"]
mod field_loadout;

#[path = "permits_smoke.rs"]
mod permits_smoke;

#[cfg(test)]
#[path = "inventory_controls_qa.rs"]
mod inventory_controls_qa;
#[path = "inventory_pointer.rs"]
mod inventory_pointer;

#[path = "inventory_smoke.rs"]
mod inventory_smoke;

#[path = "accessibility_settings.rs"]
mod accessibility_settings;
#[path = "arena_accessibility.rs"]
mod arena_accessibility;
#[path = "melee_depot.rs"]
mod melee_depot;
#[path = "training_yard.rs"]
mod training_yard;
#[path = "training_yard_runtime.rs"]
mod training_yard_runtime;

#[cfg(test)]
mod story_input_tests {
    use super::*;

    fn tap(p: &mut ArenaPlay, key: KeyCode) -> bool {
        let mut input = ButtonInput::default();
        input.press(key);
        story_controls(p, &input, key == KeyCode::Enter)
    }

    #[test]
    fn foma_can_be_skipped_then_completed_by_keyboard() {
        let no_path_args = ["sparkshaft".to_string()];
        let mut p = load_play(&no_path_args, None).unwrap();
        p.home = true;
        p.town.dialog = Some(0);
        assert!(tap(&mut p, KeyCode::KeyF));
        assert!(tap(&mut p, KeyCode::Escape));
        assert_eq!(p.story, StoryAct::Unheard);
        assert!(tap(&mut p, KeyCode::KeyF));
        assert!(tap(&mut p, KeyCode::Enter));
        assert_eq!(p.story, StoryAct::Searching);
        assert!(tap(&mut p, KeyCode::Escape));

        p.home = false;
        p.run.resume_seeded(0, 0, 1, 23);
        assert!(!tap(&mut p, KeyCode::KeyF));
        for enemy in &mut p.run.enemies {
            enemy.hp = 0;
        }
        p.run.step(Input::default());
        (p.run.px, p.run.py) = (192.0, 180.0);
        assert!(tap(&mut p, KeyCode::KeyF));
        assert_eq!(p.story, StoryAct::HasMembrane);
        assert_eq!(p.story_page, Some(StoryPage::Signal));
        assert!(tap(&mut p, KeyCode::Enter));

        p.home = true;
        p.town.dialog = Some(0);
        assert!(tap(&mut p, KeyCode::KeyF));
        assert!(tap(&mut p, KeyCode::Digit2));
        assert_eq!(p.story, StoryAct::Resolved(StoryChoice::KeepIt));
        assert!(tap(&mut p, KeyCode::Escape));
    }
    #[test]
    fn relay_keyboard_uses_both_devices_and_resumes_without_touching_checkpoint() {
        use sparkshaft::story_act::Device;
        let args = ["sparkshaft".to_string()];
        for choice in [StoryChoice::SoundIt, StoryChoice::KeepIt] {
            let root = std::env::temp_dir().join(format!(
                "sparkshaft-relay-{}-{choice:?}",
                std::process::id()
            ));
            std::fs::create_dir_all(&root).unwrap();
            let mut p = load_play(&args, Some(root.clone())).unwrap();
            assert!(set_story(&mut p, StoryAct::Resolved(choice)));
            p.home = true;
            p.town.dialog = Some(0);
            assert!(tap(&mut p, KeyCode::KeyF));
            assert_eq!(p.story_page, Some(StoryPage::RelayFoma));
            assert!(tap(&mut p, KeyCode::Enter));
            assert!(tap(&mut p, KeyCode::Escape));
            p.home = false;
            p.run.resume_seeded(0, 0, 1, 21);
            p.run.enemies.clear();
            p.run.step(Input::default());
            let (x, y) = Relay::spot(choice, Device::Exciter);
            (p.run.px, p.run.py) = (x as f32, y as f32);
            assert!(tap(&mut p, KeyCode::KeyF));
            assert_eq!(p.story_page, Some(StoryPage::RelayDevice(Device::Exciter)));
            assert_eq!(p.relay, Relay::Returning);

            let mut loaded = load_play(&args, Some(root.clone())).unwrap();
            assert_eq!(loaded.story, p.story);
            assert_eq!(loaded.relay, Relay::Returning);
            assert!(tap(&mut p, KeyCode::Enter));
            std::mem::swap(&mut loaded.run, &mut p.run);
            let (x, y) = Relay::spot(choice, Device::Ground);
            (loaded.run.px, loaded.run.py) = (x as f32, y as f32);
            assert!(tap(&mut loaded, KeyCode::KeyF));
            assert_eq!(loaded.relay, Relay::Grounded);
            let mut frame = vec![0; crate::hi_canvas::WIDTH * crate::hi_canvas::HEIGHT * 4];
            story_act_paint::relay_page(
                &mut frame,
                loaded.story_page.unwrap(),
                loaded.story,
                loaded.relay,
                false,
            );
            assert!(
                frame
                    .chunks_exact(4)
                    .any(|px| px == [0xe6, 0xbe, 0x80, 255])
            );
            assert!(tap(&mut loaded, KeyCode::Escape));
            loaded.home = true;
            loaded.town.dialog = Some(0);
            assert!(tap(&mut loaded, KeyCode::KeyF));
            assert!(tap(&mut loaded, KeyCode::Enter));
            assert_eq!(loaded.relay, Relay::Reported);
            assert!(!root.join(crate::save_slots::ARENA).exists());
            std::fs::remove_dir_all(root).unwrap();
        }
    }
    #[test]
    fn roster_uses_observation_then_delivers_only_to_chosen_npc_after_reload() {
        use sparkshaft::story_act::{WATCH_TICKS, Witness};
        let args = ["sparkshaft".to_string()];
        for (clue, target) in [
            (Witness::Print, Recipient::Foma),
            (Witness::Lamp, Recipient::Sonya),
        ] {
            let dir = std::env::temp_dir()
                .join(format!("sparkshaft-roster-{}-{clue:?}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            let mut p = load_play(&args, Some(dir.clone())).unwrap();
            assert!(set_story(&mut p, StoryAct::Resolved(StoryChoice::KeepIt)));
            assert!(set_relay(&mut p, Relay::Reported));
            p.home = true;
            p.town.dialog = Some(6);
            assert!(tap(&mut p, KeyCode::KeyF));
            assert!(tap(&mut p, KeyCode::Enter));
            assert_eq!(p.roster, Roster::Observing);
            assert!(tap(&mut p, KeyCode::Escape));
            p.home = false;
            p.run.resume_seeded(0, 0, 1, 54);
            p.run.enemies.clear();
            p.run.step(Input::default());
            if p.run.mode == Mode::Reward {
                p.run.step(Input {
                    confirm: true,
                    ..default()
                });
            }
            let (x, y) = clue.spot();
            (p.run.px, p.run.py) = (x as f32, y as f32);
            assert!(
                !tap(&mut p, KeyCode::KeyF),
                "Observation is not an F prompt"
            );
            for _ in 1..WATCH_TICKS {
                assert!(!observe_roster(&mut p, false));
            }
            assert!(observe_roster(&mut p, false));
            assert_eq!(p.story_page, Some(StoryPage::RosterEvidence(clue)));
            let mut frame = vec![0; crate::hi_canvas::WIDTH * crate::hi_canvas::HEIGHT * 4];
            story_act_paint::roster_page(&mut frame, p.story_page.unwrap(), p.roster, false, p.story_exp);
            assert!(
                frame
                    .chunks_exact(4)
                    .any(|px| px == [0xe6, 0xbe, 0x80, 255])
            );
            let mut loaded = load_play(&args, Some(dir.clone())).unwrap();
            assert_eq!(loaded.roster, Roster::Witnessed(clue));
            loaded.home = true;
            loaded.town.dialog = Some(6);
            assert!(tap(&mut loaded, KeyCode::KeyF));
            assert!(tap(
                &mut loaded,
                if target == Recipient::Sonya {
                    KeyCode::Digit1
                } else {
                    KeyCode::Digit2
                }
            ));
            assert!(tap(&mut loaded, KeyCode::Escape));
            loaded.town.dialog = Some(if target == Recipient::Sonya { 0 } else { 6 });
            assert!(tap(&mut loaded, KeyCode::KeyF));
            assert!(tap(&mut loaded, KeyCode::Enter));
            assert_eq!(loaded.roster, Roster::Decided(clue, target));
            assert!(tap(&mut loaded, KeyCode::Escape));
            loaded.town.dialog = Some(if target == Recipient::Sonya { 6 } else { 0 });
            assert!(tap(&mut loaded, KeyCode::KeyF));
            assert!(tap(&mut loaded, KeyCode::Enter));
            assert_eq!(loaded.roster, Roster::Warned(clue, target));
            assert_eq!(
                load_play(&args, Some(dir.clone())).unwrap().roster,
                loaded.roster
            );
            assert!(!dir.join(crate::save_slots::ARENA).exists());
            std::fs::remove_dir_all(dir).unwrap();
        }
    }
    #[test]
    fn optional_battles_keep_old_run_and_roundtrip_their_separate_progress() {
        use sparkshaft::story_act::Witness;
        let args = ["sparkshaft".to_string()];
        let root = std::env::temp_dir().join(format!("sparkshaft-story45-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let mut p = load_play(&args, Some(root.clone())).unwrap();
        assert!(set_story(&mut p, StoryAct::Resolved(StoryChoice::KeepIt)));
        assert!(set_relay(&mut p, Relay::Reported));
        assert!(set_roster(
            &mut p,
            Roster::Warned(Witness::Lamp, Recipient::Sonya)
        ));
        let mut old = Run::default();
        old.resume_seeded(0, 0, 1, 234);
        old.mode = Mode::Fork;
        old.hp = 3;
        old.kills = 12;
        let snapshot = checkpoint(&old);
        super::super::save_to(&root.join(crate::save_slots::ARENA), &snapshot).unwrap();
        p.run = old;
        for episode in [Episode::Echo, Episode::Outpost] {
            assert!(tap(&mut p, KeyCode::KeyF));
            assert!(
                matches!(p.story_page, Some(StoryPage::BattleOffer(case)) if case.episode == episode)
            );
            assert!(tap(&mut p, KeyCode::Enter));
            assert!(p.cues.contains(&"story-signal"));
            assert_eq!(
                p.run.trial,
                Some(sparkshaft::story_expeditions::STORY_TRIAL)
            );
            let mut escape = ButtonInput::default();
            escape.press(KeyCode::Escape);
            assert!(battle_controls(&mut p, &escape, false, 1. / 60., None));
            assert_eq!(checkpoint(&p.run), snapshot);
            assert!(!root.join(episode.file()).exists());

            assert!(tap(&mut p, KeyCode::KeyF));
            assert!(tap(&mut p, KeyCode::Enter));
            let case = p.story_battle.as_ref().unwrap().case;
            let (x, y) = case.scene_spot();
            (p.run.px, p.run.py) = (x as f32, y as f32);
            p.run
                .enemies
                .truncate(if episode == Episode::Outpost { 1 } else { 0 });
            assert!(battle_controls(
                &mut p,
                &ButtonInput::default(),
                false,
                1. / 60.,
                None,
            ));
            p.run.enemies.clear();
            assert!(battle_controls(
                &mut p,
                &ButtonInput::default(),
                false,
                1. / 60.,
                None,
            ));
            assert_eq!(p.story_battle.as_ref().unwrap().phase, StoryPhase::Won);
            assert!(
                episode.completed(&std::fs::read_to_string(root.join(episode.file())).unwrap())
            );
            let mut frame = vec![0; crate::hi_canvas::WIDTH * crate::hi_canvas::HEIGHT * 4];
            story_act_paint::battle(
                &mut frame,
                p.story_battle.as_ref().unwrap(),
                &p.run,
                false,
                "J",
                false,
            );
            assert!(
                frame
                    .chunks_exact(4)
                    .any(|px| px == [0xe6, 0xbe, 0x80, 255])
            );
            assert!(battle_controls(
                &mut p,
                &ButtonInput::default(),
                true,
                1. / 60.,
                None,
            ));
            assert_eq!(checkpoint(&p.run), snapshot);
            assert_eq!(
                std::fs::read_to_string(root.join(crate::save_slots::ARENA)).unwrap(),
                snapshot
            );
        }
        assert!(available_battle(&p).is_none());
        assert_eq!(
            load_play(&args, Some(root.clone())).unwrap().story_exp,
            p.story_exp
        );
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn live_story_battles_respect_remaps_settings_and_fresh_profile_scope() {
        use KeyCode::*;
        use sparkshaft::story_act::Witness;
        let root =
            std::env::temp_dir().join(format!("sparkshaft-014-story-remap-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let mut cfg = Controls::default();
        for (action, key) in [
            (Bind::Fire, KeyP),
            (Bind::MoveRight, KeyT),
            (Bind::AimLeft, KeyC),
            (Bind::Tool, KeyZ),
            (Bind::ForkInteract, KeyU),
            (Bind::TownTalk, KeyN),
        ] {
            cfg.set(action, Some(key), None)
                .unwrap_or_else(|err| panic!("{action:?}: {err}"));
        }
        cfg.save(&root).unwrap();
        let controls_bytes = std::fs::read(root.join(crate::controls::FILE_NAME)).unwrap();

        fn live(app: &mut App, key: Option<KeyCode>) {
            let mut keys = ButtonInput::default();
            if let Some(key) = key {
                keys.press(key);
            }
            app.world_mut().insert_resource(keys);
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_micros(16_667));
            app.update();
        }
        fn view(app: &App) -> &ArenaPlay {
            app.world().resource::<ArenaPlay>()
        }
        fn action(app: &mut App) {
            live(app, Some(KeyF));
            assert!(
                view(app).story_page.is_none(),
                "old field key is not accepted"
            );
            live(app, Some(KeyU));
            assert!(matches!(
                view(app).story_page,
                Some(StoryPage::BattleOffer(_))
            ));
            live(app, Some(Enter));
            assert!(view(app).story_battle.is_some());
        }

        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(load_play(&[], Some(root.clone())).unwrap())
            .add_systems(Update, update);
        {
            let mut p = app.world_mut().resource_mut::<ArenaPlay>();
            p.home = true;
            p.town.dialog = Some(0);
        }
        live(&mut app, Some(KeyF));
        assert!(view(&app).story_page.is_none());
        live(&mut app, Some(KeyN));
        assert_eq!(view(&app).story_page, Some(StoryPage::Foma));
        live(&mut app, Some(Escape));
        let snapshot = {
            let mut p = app.world_mut().resource_mut::<ArenaPlay>();
            p.home = false;
            p.options.auto_aim = false;
            assert!(set_story(&mut p, StoryAct::Resolved(StoryChoice::KeepIt)));
            assert!(set_relay(&mut p, Relay::Reported));
            assert!(set_roster(
                &mut p,
                Roster::Warned(Witness::Lamp, Recipient::Sonya)
            ));
            p.run.resume_seeded(0, 0, 1, 817);
            p.run.mode = Mode::Fork;
            p.run.hp = 3;
            p.run.kills = 7;
            let bytes = checkpoint(&p.run);
            super::super::save_to(p.file.as_ref().unwrap(), &bytes).unwrap();
            p.title_resumable = true;
            bytes
        };

        for ep in [Episode::Echo, Episode::Outpost] {
            action(&mut app);
            assert_eq!(view(&app).story_battle.as_ref().unwrap().case.episode, ep);
            let baseline = view(&app).run.attack_count;
            live(&mut app, Some(KeyJ));
            live(&mut app, Some(ControlLeft));
            assert_eq!(view(&app).run.attack_count, baseline);
            live(&mut app, Some(KeyP));
            assert_eq!(view(&app).run.attack_count, baseline + 1);
            let x = view(&app).run.px;
            live(&mut app, Some(KeyD));
            assert_eq!(view(&app).run.px, x);
            live(&mut app, Some(KeyT));
            assert!(view(&app).run.px > x);
            live(&mut app, Some(KeyC));
            assert!(view(&app).run.aim.0 < -0.8);
            app.world_mut()
                .resource_mut::<ArenaPlay>()
                .run
                .equip_expedition_tool(Some(Tool::Cover));
            live(&mut app, Some(KeyG));
            assert!(!view(&app).run.tool_used());
            live(&mut app, Some(KeyZ));
            assert!(view(&app).run.tool_used());

            let sound = view(&app).muted;
            live(&mut app, Some(KeyM));
            assert_eq!(view(&app).muted, !sound);
            let ticks = view(&app).run.tick;
            live(&mut app, Some(KeyO));
            assert!(view(&app).settings_open);
            live(&mut app, Some(KeyP));
            assert_eq!(
                view(&app).run.tick,
                ticks,
                "settings pauses pocket simulation"
            );
            live(&mut app, Some(Escape));
            assert!(!view(&app).settings_open);
            assert!(
                view(&app).story_battle.is_some(),
                "first Esc closes settings only"
            );
            live(&mut app, Some(Escape));
            assert!(view(&app).story_battle.is_none());
            assert_eq!(checkpoint(&view(&app).run), snapshot);
            assert!(!root.join(ep.file()).exists());

            action(&mut app);
            {
                let mut p = app.world_mut().resource_mut::<ArenaPlay>();
                let (x, y) = p.story_battle.as_ref().unwrap().case.scene_spot();
                (p.run.px, p.run.py) = (x as f32, y as f32);
                p.run
                    .enemies
                    .truncate(if ep == Episode::Outpost { 1 } else { 0 });
            }
            live(&mut app, None);
            app.world_mut()
                .resource_mut::<ArenaPlay>()
                .run
                .enemies
                .clear();
            live(&mut app, None);
            assert_eq!(
                view(&app).story_battle.as_ref().unwrap().phase,
                StoryPhase::Won
            );
            assert!(ep.completed(&std::fs::read_to_string(root.join(ep.file())).unwrap()));
            live(&mut app, Some(Enter));
            assert_eq!(checkpoint(&view(&app).run), snapshot);
        }

        {
            let mut p = app.world_mut().resource_mut::<ArenaPlay>();
            p.run = Run::new();
            p.home = false;
        }
        live(&mut app, Some(KeyN));
        live(&mut app, Some(Enter));
        live(&mut app, Some(Escape));
        assert_eq!(crate::save_slots::active(&root).unwrap(), root);
        assert!(view(&app).story_exp.outpost_done);
        live(&mut app, Some(KeyN));
        live(&mut app, Some(Enter));
        live(&mut app, Some(Enter));
        let active = crate::save_slots::active(&root).unwrap();
        assert_ne!(active, root);
        for ep in [Episode::Echo, Episode::Outpost] {
            assert!(
                root.join(ep.file()).is_file(),
                "old profile retired, not overwritten"
            );
            assert!(!active.join(ep.file()).exists());
        }
        let fresh = load_play(&[], Some(root.clone())).unwrap();
        assert_eq!(fresh.story, StoryAct::Unheard);
        assert_eq!(fresh.relay, Relay::Dormant);
        assert_eq!(fresh.roster, Roster::Unheard);
        assert_eq!(fresh.story_exp, StoryExpeditions::default());
        assert_eq!(
            std::fs::read(root.join(crate::controls::FILE_NAME)).unwrap(),
            controls_bytes
        );
        assert_eq!(fresh.controls.binding(Bind::Fire).primary, KeyP);
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn live_story_pointer_uses_fresh_focused_press_and_keeps_remapped_aim_priority() {
        use KeyCode::*;
        use sparkshaft::story_act::Witness;
        fn frame(app: &mut App, key: Option<KeyCode>) {
            let mut keys = ButtonInput::default();
            if let Some(key) = key {
                keys.press(key);
            }
            app.world_mut().insert_resource(keys);
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_micros(16_667));
            app.update();
        }
        fn state(app: &App) -> &ArenaPlay {
            app.world().resource::<ArenaPlay>()
        }
        fn fresh(app: &mut App) {
            let mut mouse = ButtonInput::default();
            mouse.press(MouseButton::Left);
            app.world_mut().insert_resource(mouse);
        }
        fn hold(app: &mut App) {
            app.world_mut()
                .resource_mut::<ButtonInput<MouseButton>>()
                .clear_just_pressed(MouseButton::Left);
        }
        for (episode, width, height, scale) in [
            (Episode::Echo, 768, 432, 1.),
            (Episode::Outpost, 1152, 648, 1.25),
        ] {
            let mut p = load_play(&[], None).unwrap();
            assert!(!p.options.mouse_combat);
            p.story_exp.echo_done = episode == Episode::Outpost;
            p.roster = Roster::Warned(Witness::Print, Recipient::Foma);
            p.run.resume_seeded(0, 0, 1, 11);
            p.run.mode = Mode::Fork;
            p.run.hp = 4;
            let original = checkpoint(&p.run);
            let mut app = App::new();
            app.init_resource::<Time>()
                .init_resource::<ButtonInput<KeyCode>>()
                .insert_resource(p)
                .add_systems(Update, update);
            let mut window = Window {
                resolution: WindowResolution::new(width, height).with_scale_factor_override(scale),
                focused: true,
                ..Default::default()
            };
            window.set_cursor_position(Some(Vec2::new(
                window.width() * 290. / 384.,
                window.height() * 120. / 216.,
            )));
            let window = app.world_mut().spawn((window, PrimaryWindow)).id();
            fresh(&mut app);
            frame(&mut app, Some(KeyF));
            assert!(matches!(
                state(&app).story_page,
                Some(StoryPage::BattleOffer(_))
            ));
            frame(&mut app, Some(Enter));
            hold(&mut app);
            frame(&mut app, None);
            assert_eq!(
                state(&app).run.attack_count,
                0,
                "holding through the offer cannot shoot"
            );
            fresh(&mut app);
            frame(&mut app, None);
            assert_eq!(state(&app).run.attack_count, 0, "mouse disabled by default");
            {
                let mut p = app.world_mut().resource_mut::<ArenaPlay>();
                p.options.mouse_combat = true;
                p.options.auto_aim = true;
                p.controls.set(Bind::AimUp, Some(KeyC), None).unwrap();
                (p.run.px, p.run.py) = (160., 120.);
                p.run.layout.cover.clear();
                for e in &mut p.run.enemies {
                    e.recovery = 250;
                    (e.x, e.y) = (143., 150.);
                }
            }
            hold(&mut app);
            frame(&mut app, None);
            assert_eq!(
                state(&app).run.attack_count,
                0,
                "enabling a held button cannot shoot"
            );
            fresh(&mut app);
            frame(&mut app, Some(KeyC));
            assert_eq!(state(&app).run.aim, (0., -1.));
            assert_eq!(state(&app).run.attack_count, 1);
            hold(&mut app);
            for _ in 0..25 {
                frame(&mut app, None);
            }
            assert!(state(&app).run.attack_count > 1);
            assert!(
                state(&app).run.aim.0 > 0.96,
                "logical pointer should aim to the right"
            );
            assert!(state(&app).mouse_armed);

            frame(&mut app, Some(KeyO));
            assert!(state(&app).settings_open);
            assert!(!state(&app).mouse_armed);
            let count = state(&app).run.attack_count;
            fresh(&mut app);
            frame(&mut app, None);
            hold(&mut app);
            frame(&mut app, Some(Escape));
            for _ in 0..25 {
                frame(&mut app, None);
            }
            assert!(state(&app).story_battle.is_some());
            assert_eq!(
                state(&app).run.attack_count,
                count,
                "settings click can't arm the scene"
            );

            fresh(&mut app);
            frame(&mut app, None);
            hold(&mut app);
            assert!(state(&app).mouse_armed);
            app.world_mut()
                .entity_mut(window)
                .get_mut::<Window>()
                .unwrap()
                .focused = false;
            frame(&mut app, None);
            assert!(!state(&app).mouse_armed);
            app.world_mut()
                .entity_mut(window)
                .get_mut::<Window>()
                .unwrap()
                .focused = true;
            let count = state(&app).run.attack_count;
            for _ in 0..25 {
                frame(&mut app, None);
            }
            assert_eq!(
                state(&app).run.attack_count,
                count,
                "focus return does not reacquire held input"
            );
            fresh(&mut app);
            frame(&mut app, None);
            assert!(state(&app).mouse_armed);
            app.world_mut()
                .resource_mut::<ButtonInput<MouseButton>>()
                .release(MouseButton::Left);
            frame(&mut app, None);
            assert!(!state(&app).mouse_armed);

            fresh(&mut app);
            frame(&mut app, None);
            hold(&mut app);
            assert!(state(&app).mouse_armed);
            app.world_mut()
                .entity_mut(window)
                .get_mut::<Window>()
                .unwrap()
                .set_cursor_position(None);
            frame(&mut app, None);
            assert!(
                !state(&app).mouse_armed,
                "leaving the window releases ownership"
            );
            frame(&mut app, Some(Escape));
            assert!(state(&app).story_battle.is_none());
            assert_eq!(checkpoint(&state(&app).run), original);
        }
    }
}

#[cfg(test)]
#[path = "update_013_qa.rs"]
mod update_013_qa;

#[path = "update_smoke.rs"]
mod update_smoke;

#[path = "pair_setup.rs"]
mod pair_setup;
#[path = "story_trip_smoke.rs"]
mod story_trip_smoke;

#[cfg(test)]
#[path = "update_014_qa.rs"]
mod update_014_qa;

#[path = "pairs_smoke.rs"]
mod pairs_smoke;

#[cfg(test)]
#[path = "ranged_0141_qa.rs"]
mod ranged_0141_qa;

#[cfg(test)]
#[path = "update_0141_qa.rs"]
mod update_0141_qa;

#[cfg(test)]
#[path = "keyboard_recovery_0141_qa.rs"]
mod keyboard_recovery_0141_qa;

#[cfg(test)]
#[path = "public_tab_qa.rs"]
mod public_tab_qa;

#[cfg(test)]
#[path = "relic_route_public_qa.rs"]
mod relic_route_public_qa;

#[cfg(test)]
#[path = "blueprint_browser_qa.rs"]
mod blueprint_browser_qa;

#[cfg(test)]
#[path = "ranged_aux_qa.rs"]
mod ranged_aux_qa;

#[cfg(test)]
mod h1_cache_retry_qa;

#[cfg(test)]
mod town_case_qa;
