// SPDX-License-Identifier: GPL-3.0-only
//! An isolated, playable practice arena. This Run is never exposed to saves or rewards.
use crate::{
    controls::{Action, Controls},
    font,
};
use bevy::prelude::{ButtonInput, KeyCode};
use sparkshaft::{
    delve::melee::{MeleeId, Phase},
    delve::{Input, Mode, Run},
    delve_layout::Layout,
};

const BLUE: u32 = 0x86ded4;
const GOLD: u32 = 0xf1bb78;
const PAPER: u32 = 0xf2deb7;
const DIM: u32 = 0x9eacb6;
const RED: u32 = 0xed856f;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Drill {
    #[default]
    Dodge,
    Aim,
    Timing,
    Effects,
}
impl Drill {
    const ALL: [Self; 4] = [Self::Dodge, Self::Aim, Self::Timing, Self::Effects];
    fn title(self) -> &'static str {
        match self {
            Self::Dodge => "1 / 4 · ДВИЖЕНИЕ И РЫВОК",
            Self::Aim => "2 / 4 · ПРИЦЕЛ И ВЫСТРЕЛ",
            Self::Timing => "3 / 4 · ЗАМАХ И УДАР",
            Self::Effects => "4 / 4 · ДВА ЭФФЕКТА",
        }
    }
    fn next(self) -> Self {
        Self::ALL[(self as usize + 1) % Self::ALL.len()]
    }
}

pub struct TrainingYard {
    pub drill: Drill,
    pub done: bool,
    practice: Run,
    moved: bool,
    aimed: bool,
    dodged: bool,
    cast: u8,
    hit: bool,
    dodge_pulse: bool,
    spell_pulse: Option<usize>,
    frame_credit: f32,
}
fn practice_run(drill: Drill) -> Run {
    let target = match drill {
        Drill::Dodge => (340, 66, 1),
        Drill::Aim | Drill::Effects => (155, 135, 1),
        Drill::Timing => (112, 135, 1),
    };
    let mut run = Run::from_bestiary_test(Layout {
        zone: 0,
        title: "УЧЕБНАЯ ПЛОЩАДКА",
        cover: vec![],
        spawn: vec![target],
        boss: false,
        rest: false,
    });
    run.auto_aim = false;
    run.px = 92.;
    run.py = 135.;
    run.aim = (1., 0.);
    run.spells_unlocked = match drill {
        Drill::Effects => 3,
        _ => 0,
    };
    if drill == Drill::Timing {
        run.melee_loadout = Some(MeleeId::Damper);
        run.melee_active = true;
    }
    run
}
impl Default for TrainingYard {
    fn default() -> Self {
        Self::new(Drill::Dodge)
    }
}
impl TrainingYard {
    pub fn new(drill: Drill) -> Self {
        Self {
            drill,
            done: false,
            practice: practice_run(drill),
            moved: false,
            aimed: false,
            dodged: false,
            cast: 0,
            hit: false,
            dodge_pulse: false,
            spell_pulse: None,
            frame_credit: 0.,
        }
    }
    pub(super) fn suspend(&mut self) {
        self.dodge_pulse = false;
        self.spell_pulse = None;
        self.frame_credit = 0.;
    }

    /// True asks the caller to close this modal without changing the expedition.
    pub fn update(
        &mut self,
        keys: &ButtonInput<KeyCode>,
        controls: &Controls,
        seconds: f32,
    ) -> bool {
        if Controls::cancel(keys) {
            return true;
        }
        if controls.just(keys, Action::SwitchWeapon) {
            *self = Self::new(self.drill.next());
            return false;
        }
        if Controls::confirm(keys) {
            *self = Self::new(if self.done {
                self.drill.next()
            } else {
                self.drill
            });
            return false;
        }
        if self.done || !seconds.is_finite() || seconds < 0. {
            return false;
        }
        let axis = |positive, negative| {
            controls.held(keys, positive) as i8 - controls.held(keys, negative) as i8
        };
        let dx = axis(Action::MoveRight, Action::MoveLeft);
        let dy = axis(Action::MoveDown, Action::MoveUp);
        let ax = axis(Action::AimRight, Action::AimLeft);
        let ay = axis(Action::AimDown, Action::AimUp);
        self.dodge_pulse |= controls.just(keys, Action::Dodge);
        if self.drill == Drill::Effects {
            self.spell_pulse = [Action::Spell1, Action::Spell2]
                .into_iter()
                .position(|action| controls.just(keys, action))
                .or(self.spell_pulse);
        }
        self.frame_credit = (self.frame_credit + seconds.min(0.1) * 60.).min(6.);
        while self.frame_credit >= 1. {
            self.frame_credit -= 1.;
            let dodge = std::mem::take(&mut self.dodge_pulse);
            let spell = self.spell_pulse.take();
            self.step(Input {
                dx,
                dy,
                ax,
                ay,
                dodge,
                spell,
                fire: controls.held(keys, Action::Fire),
                ..Default::default()
            });
            if self.done {
                break;
            }
        }
        false
    }
    fn step(&mut self, input: Input) {
        let run = &mut self.practice;
        let dummy = match self.drill {
            Drill::Dodge => (340., 66.),
            Drill::Timing => (112., 135.),
            _ => (155., 135.),
        };
        if let Some(e) = run.enemies.first_mut() {
            e.x = dummy.0;
            e.y = dummy.1;
        }
        // A practice stand can demonstrate real timing/impacts without damaging the
        // character. Health is restored only inside this private practice Run.
        run.hp = run.max_hp();
        run.invuln = 60;
        let before = (
            run.px,
            run.py,
            run.kills,
            run.enemies.first().map_or(0, |e| e.hp),
        );
        let cd = run.spell_cooldown;
        run.step(input);
        if let Some(e) = run.enemies.first_mut() {
            e.x = dummy.0;
            e.y = dummy.1;
        }
        self.moved |= (run.px, run.py) != (before.0, before.1) && !input.dodge;
        self.aimed |= input.ax != 0 || input.ay != 0;
        self.dodged |= run.dodge > 0;
        self.hit |= run.kills > before.2 || run.enemies.first().is_some_and(|e| e.hp < before.3);
        for (i, last) in cd.into_iter().take(2).enumerate() {
            if run.spell_cooldown[i] > last {
                self.cast |= 1 << i;
            }
        }
        self.done = match self.drill {
            Drill::Dodge => self.moved && self.dodged,
            Drill::Aim => self.aimed && self.hit,
            Drill::Timing => self.hit,
            Drill::Effects => self.cast == 3,
        };
        if !self.done && run.mode != Mode::Fight {
            self.practice = practice_run(self.drill);
        }
    }
}

fn r(out: &mut [u8], x: i32, y: i32, w: i32, h: i32, color: u32) {
    font::rect(out, x, y, w, h, color)
}
fn t(out: &mut [u8], x: i32, y: i32, s: &str, color: u32) {
    font::label(out, s, x, y, 1, color)
}
fn key(c: &Controls, action: Action) -> &'static str {
    crate::controls::key_label(c.binding(action).primary)
}
pub fn paint(out: &mut [u8], yard: &TrainingYard, controls: &Controls) {
    if out.len() < 384 * 216 * 4 {
        return;
    }
    let run = &yard.practice;
    r(out, 0, 0, 384, 216, 0x14212b);
    r(out, 8, 6, 368, 204, 0x9d684e);
    r(out, 10, 8, 364, 200, 0x1b2936);
    font::brushed_face(out, 10, 8, 364, 200, 0x1b2936);
    font::seam(out, 8, 6, 368, 204, GOLD, 0x532e2e);
    font::label(out, "УЧЕБНАЯ ПЛОЩАДКА", 21, 14, 2, GOLD);
    t(out, 22, 34, yard.drill.title(), PAPER);
    t(out, 22, 46, "НЕ ТРАТИТ ПРЕДМЕТЫ И НЕ ДАЁТ НАГРАД", DIM);
    r(out, 15, 57, 354, 110, 0x101c27);
    for x in (20..363).step_by(16) {
        r(out, x, 58, 1, 107, 0x243949);
    }
    for y in (62..166).step_by(13) {
        r(out, 16, y, 352, 1, 0x243949);
    }
    let map_y = |y: f32| (61. + ((y - 57.) / 146.).clamp(0., 1.) * 101.) as i32;
    let (px, py) = (run.px as i32, map_y(run.py));
    for enemy in &run.enemies {
        let (x, y) = (enemy.x as i32, map_y(enemy.y));
        r(out, x - 6, y - 8, 13, 16, 0x7d513d);
        r(
            out,
            x - 4,
            y - 6,
            9,
            11,
            if enemy.windup > 0 { RED } else { GOLD },
        );
        r(out, x - 2, y - 3, 5, 5, 0x542e2d);
        r(out, x, y - 1, 1, 1, PAPER);
    }
    for shot in &run.shots {
        if (57. ..=203.).contains(&shot.y) {
            r(
                out,
                shot.x as i32 - 1,
                map_y(shot.y) - 1,
                3,
                3,
                if shot.hostile { RED } else { GOLD },
            );
        }
    }
    if run.dodge > 0 {
        for (x, y) in run.trail {
            r(out, x as i32 - 3, map_y(y) - 2, 6, 3, 0x39596b);
        }
    }
    for e in &run.effects {
        let rr = (e.radius as i32).clamp(2, 35);
        let x = e.x as i32;
        let y = map_y(e.y);
        let y0 = (y - rr).max(58);
        let y1 = (y + rr).min(165);
        let x0 = (x - rr).max(16);
        let x1 = (x + rr).min(367);
        r(out, x0, y0, 1, y1 - y0, BLUE);
        r(out, x1, y0, 1, y1 - y0, BLUE);
        r(out, x0, y0, x1 - x0, 1, BLUE);
        r(out, x0, y1, x1 - x0, 1, BLUE);
    }
    r(out, px - 5, py - 6, 11, 12, 0x0d131b);
    r(out, px - 3, py - 5, 7, 10, BLUE);
    let (ax, ay) = run.aim;
    r(
        out,
        px + (ax * 12.) as i32 - 1,
        (py + (ay * 12.) as i32).clamp(58, 164) - 1,
        3,
        3,
        PAPER,
    );
    if let Some(pose) = run.melee.pose() {
        let spec = pose.id.spec();
        let (phase, duration, color) = match pose.phase {
            Phase::Windup => ("ЗАМАХ", spec.windup, GOLD),
            Phase::Active => ("УДАР", spec.active, BLUE),
            Phase::Recovery => ("ВОЗВРАТ", spec.recovery, DIM),
        };
        t(out, 266, 65, phase, color);
        r(out, 265, 75, 66, 3, 0x304455);
        r(
            out,
            265,
            75,
            66 * (i32::from(pose.tick) + 1) / i32::from(duration.max(1)),
            3,
            color,
        );
    }
    let instruction = match yard.drill {
        Drill::Dodge => format!(
            "{} {} {} {}: ХОДЬБА    {}: РЫВОК",
            key(controls, Action::MoveUp),
            key(controls, Action::MoveLeft),
            key(controls, Action::MoveDown),
            key(controls, Action::MoveRight),
            key(controls, Action::Dodge)
        ),
        Drill::Aim => format!(
            "{} {} {} {}: ПРИЦЕЛ    {}: ВЫСТРЕЛ",
            key(controls, Action::AimUp),
            key(controls, Action::AimLeft),
            key(controls, Action::AimDown),
            key(controls, Action::AimRight),
            key(controls, Action::Fire)
        ),
        Drill::Timing => format!(
            "{} {} {} {}: ПРИЦЕЛ  {}: УДАР",
            key(controls, Action::AimUp),
            key(controls, Action::AimLeft),
            key(controls, Action::AimDown),
            key(controls, Action::AimRight),
            key(controls, Action::Fire)
        ),
        Drill::Effects => format!(
            "{}: ВОЛНА    {}: МЕТКА    {}/2",
            key(controls, Action::Spell1),
            key(controls, Action::Spell2),
            yard.cast.count_ones()
        ),
    };
    t(out, 21, 173, &instruction, PAPER);
    let status = if yard.done {
        "ГОТОВО · ENTER: СЛЕДУЮЩЕЕ"
    } else {
        "ENTER: ПОВТОРИТЬ"
    };
    t(out, 21, 185, status, if yard.done { BLUE } else { DIM });
    t(
        out,
        21,
        197,
        &format!(
            "{}: ДРУГОЕ УПРАЖНЕНИЕ    ESC: В ГОРОД",
            key(controls, Action::SwitchWeapon)
        ),
        DIM,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use KeyCode::*;
    fn tick(yard: &mut TrainingYard, keys: &mut ButtonInput<KeyCode>) {
        yard.update(keys, &Controls::default(), 1. / 60.);
        keys.clear();
    }
    #[test]
    fn actual_game_dodge_aim_hit_and_spells_complete_in_a_disposable_yard() {
        let mut keys = ButtonInput::default();
        let mut yard = TrainingYard::default();
        keys.press(KeyD);
        tick(&mut yard, &mut keys);
        keys.press(Space);
        tick(&mut yard, &mut keys);
        assert!(yard.done);
        keys = ButtonInput::default();
        let mut aim = TrainingYard::new(Drill::Aim);
        keys.press(ArrowRight);
        keys.press(KeyJ);
        for _ in 0..75 {
            tick(&mut aim, &mut keys);
        }
        assert!(aim.done);
        let mut melee = TrainingYard::new(Drill::Timing);
        for _ in 0..20 {
            tick(&mut melee, &mut keys);
        }
        assert!(melee.done);
        keys = ButtonInput::default();
        let mut spells = TrainingYard::new(Drill::Effects);
        keys.press(KeyQ);
        tick(&mut spells, &mut keys);
        keys.press(KeyE);
        tick(&mut spells, &mut keys);
        assert_eq!(spells.cast, 3);
        assert!(spells.done);
        keys.press(Escape);
        assert!(spells.update(&keys, &Controls::default(), 0.));
    }
    #[test]
    fn no_time_limit_and_painter_work_at_both_densities() {
        let mut yard = TrainingYard::new(Drill::Aim);
        let keys = ButtonInput::default();
        for _ in 0..700 {
            yard.update(&keys, &Controls::default(), 0.1);
        }
        assert!(!yard.done);
        assert_eq!(yard.practice.hp, yard.practice.max_hp());
        for (w, h) in [(384, 216), (1536, 864)] {
            let mut frame = vec![0; w * h * 4];
            paint(&mut frame, &yard, &Controls::default());
            assert!(frame.chunks_exact(4).all(|pixel| pixel[3] == 255));
        }
    }
}
