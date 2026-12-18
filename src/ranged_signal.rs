// SPDX-License-Identifier: GPL-3.0-only
//! Weapon signals observe actual decisions of live enemies. A cue is never a
//! synthetic AI event and no receipt or status crosses arena boundaries.
use super::{Motion, Run, Shot, guardian, line_clear, unit};

pub const FIRST: usize = crate::gun_catalog::SIGNAL_FIRST;
pub const COUNT: usize = 8;
pub const LAST: usize = FIRST + COUNT - 1;

pub(super) fn controlled(m: Motion) -> bool {
    matches!(
        m,
        Motion::SignalBrace
            | Motion::SignalRetreat
            | Motion::SignalGate
            | Motion::SignalFeint
            | Motion::SignalNet
            | Motion::SignalReappear
            | Motion::SignalCross
            | Motion::SignalLesson
    )
}

type Pos = (f32, f32);
const MAX: usize = 64;
#[derive(Clone, Copy, Default, Debug)]
pub(super) struct Read {
    at: Pos,
    visible: bool,
    live: bool,
    windup: u16,
}
#[derive(Clone, Copy, Debug)]
struct Token {
    enemy: usize,
    ttl: u8,
    heading: Pos,
    ready: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CueKind {
    Brace,
    Retreat,
    Gate,
    Feint,
    Net,
    Reappear,
    Cross,
    Lesson,
}
#[derive(Clone, Copy, Debug)]
pub struct Cue {
    pub at: Pos,
    /// Only a live lesson uses this direction. It is the engine's actual aim.
    pub heading: Option<Pos>,
    pub kind: CueKind,
    ttl: u8,
}

#[derive(Default)]
pub(super) struct Kit {
    read: Vec<Read>,
    retreat: [u8; MAX / 2],
    retreat_far: [u8; MAX / 2],
    emerged: u64,
    gate: Option<Token>,
    feint: Option<Token>,
    lesson: Option<Token>,
    slow: [Option<(usize, u8)>; 2],
    pub(super) cue: Option<Cue>,
}
impl Kit {
    fn retreat(&mut self, n: usize) -> &mut u8 {
        if n < MAX / 2 {
            &mut self.retreat[n]
        } else {
            &mut self.retreat_far[n - MAX / 2]
        }
    }
    fn retreat_count(&self, n: usize) -> u8 {
        if n < MAX / 2 {
            self.retreat[n]
        } else {
            self.retreat_far[n - MAX / 2]
        }
    }
    fn decay(&mut self) {
        for t in [&mut self.gate, &mut self.feint, &mut self.lesson] {
            *t = t.and_then(|mut p| {
                p.ttl = p.ttl.saturating_sub(1);
                (p.ttl > 0).then_some(p)
            });
        }
        self.cue = self.cue.and_then(|mut c| {
            c.ttl = c.ttl.saturating_sub(1);
            (c.ttl > 0).then_some(c)
        });
        for s in &mut self.slow {
            *s = s.and_then(|(idx, ttl)| (ttl > 1).then_some((idx, ttl - 1)));
        }
    }
}
fn delta(a: Pos, b: Pos) -> Pos {
    (a.0 - b.0, a.1 - b.1)
}
fn dot(a: Pos, b: Pos) -> f32 {
    a.0 * b.0 + a.1 * b.1
}
fn distance2(a: Pos, b: Pos) -> f32 {
    let d = delta(a, b);
    dot(d, d)
}
fn direction(a: Pos, b: Pos) -> Pos {
    let d = delta(b, a);
    unit(d.0, d.1)
}
fn bits(n: usize) -> u64 {
    1_u64.checked_shl(n as u32).unwrap_or(0)
}
fn direct(p: &Shot) -> bool {
    !p.hostile && !p.subshot && !p.bounced && p.hit_mask == 0
}

impl Run {
    pub fn ranged_signal_cue(&self) -> Option<Cue> {
        self.ranged_signal.cue
    }
    fn signal_visible(&self, a: Pos, b: Pos) -> bool {
        line_clear(&self.layout.cover, a, b) && !self.workshop_h.occludes(a, b)
    }
    fn signal_ordinary(&self, n: usize) -> bool {
        n < MAX
            && self
                .enemies
                .get(n)
                .is_some_and(|e| e.hp > 0 && !guardian(e.kind))
            && !self.extra_guardian_slot(n)
    }
    fn signal_show(&mut self, at: Pos, kind: CueKind, heading: Option<Pos>, ttl: u8) {
        self.ranged_signal.cue = Some(Cue {
            at,
            kind,
            heading,
            ttl,
        });
    }

    pub(super) fn signal_before(&mut self) {
        self.ranged_signal.decay();
        let active = (FIRST..=LAST).contains(&self.active_gun_id());
        self.ranged_signal.emerged = 0;
        self.ranged_signal.read.clear();
        if !active
            && self.ranged_signal.feint.is_none()
            && self.ranged_signal.lesson.is_none()
            && !self.shots.iter().any(|p| p.age > 0 && controlled(p.motion))
        {
            return;
        }
        let at = (self.px, self.py);
        let mut buffer = std::mem::take(&mut self.ranged_signal.read);
        buffer.extend(self.enemies.iter().take(MAX).map(|e| {
            let pos = (e.x, e.y);
            Read {
                at: pos,
                visible: e.hp > 0 && self.signal_visible(at, pos),
                live: e.hp > 0,
                windup: e.windup,
            }
        }));
        self.ranged_signal.read = buffer;
    }

    pub(super) fn signal_after(&mut self) {
        let player = (self.px, self.py);
        for n in 0..self.ranged_signal.read.len().min(self.enemies.len()) {
            let before = self.ranged_signal.read[n];
            let e = &self.enemies[n];
            let pos = (e.x, e.y);
            // Only a naturally walking basic ranged foe backs away like this.
            // A guard's dash, or a stationary recovery state, is not retreat.
            let away = dot(delta(pos, before.at), direction(player, before.at)) > 0.30
                && distance2(player, before.at) < 38_f32.powi(2)
                && before.live
                && e.kind == 1
                && e.windup == 0
                && e.recovery == 0;
            let visible = e.hp > 0 && self.signal_visible(player, pos);
            let began = e.windup > 0 && before.windup == 0;
            let direction = e.attack_dir;
            let recovered = before.windup > 0 && e.windup == 0 && e.recovery > 0;
            let k = &mut self.ranged_signal;
            let retreat = k.retreat(n);
            *retreat = if away {
                retreat.saturating_add(1).min(6)
            } else {
                0
            };
            if recovered && let Some(t) = k.feint.as_mut().filter(|t| t.enemy == n) {
                t.ready = true;
            }
            if visible && before.live && !before.visible {
                k.emerged |= bits(n);
            }
            if began && visible && k.lesson.is_some_and(|t| t.enemy == n) {
                k.lesson = None;
                self.signal_show(
                    pos,
                    CueKind::Lesson,
                    Some(direction),
                    e.windup.min(48) as u8,
                );
            }
        }
    }

    /// Only walking cadence is damped; a late mine or committed charge still fires.
    pub(super) fn signal_slow_mask(&self) -> u64 {
        self.ranged_signal
            .slow
            .iter()
            .flatten()
            .fold(0, |mask, (n, _)| {
                if self.tick.wrapping_add(*n as u32) % 2 == 0 {
                    mask | bits(*n)
                } else {
                    mask
                }
            })
    }

    /// Cancels one exact pending shot of the tagged ordinary shooter. The core
    /// AI still commits its normal cooldown and recovery; no fake fire inserted.
    pub(super) fn signal_gate_shot(&mut self, n: usize, at: Pos, dir: Pos) -> bool {
        if !self
            .ranged_signal
            .gate
            .is_some_and(|t| t.enemy == n && dot(t.heading, dir) > 0.95)
        {
            return false;
        }
        self.ranged_signal.gate = None;
        self.signal_show(at, CueKind::Gate, None, 22);
        true
    }

    /// One correction per direct moving ray, and only on the frame visibility
    /// genuinely changes due to enemy displacement or a dynamic LOS change.
    pub(super) fn signal_guide(&mut self, p: &mut Shot) {
        if p.motion != Motion::SignalReappear || !direct(p) {
            return;
        }
        let pos = (p.x, p.y);
        let candidate = self
            .enemies
            .iter()
            .enumerate()
            .filter(|&(n, e)| {
                let q = (e.x, e.y);
                self.ranged_signal.emerged & bits(n) != 0
                    && e.hp > 0
                    && distance2(pos, q) < 76_f32.powi(2)
                    && dot(p.heading, direction(pos, q)) > 0.55
                    && self.signal_visible(pos, q)
            })
            .min_by(|(_, a), (_, b)| {
                distance2(pos, (a.x, a.y)).total_cmp(&distance2(pos, (b.x, b.y)))
            });
        if let Some((_, e)) = candidate {
            let at = (e.x, e.y);
            let heading = direction(pos, at);
            (p.vx, p.vy) = (heading.0 * p.speed, heading.1 * p.speed);
            p.heading = heading;
            p.motion = Motion::Normal;
            self.signal_show(at, CueKind::Reappear, None, 18);
        }
    }

    /// Utility-only shots end at real contact; they do not duplicate regular
    /// impact or trigger paid spell/pair receipts.
    pub(super) fn signal_contact(&mut self, p: &Shot, n: usize) -> bool {
        if !matches!(p.motion, Motion::SignalGate | Motion::SignalLesson) {
            return false;
        }
        if !direct(p) || !self.signal_ordinary(n) {
            return true;
        }
        let e = &self.enemies[n];
        let pos = (e.x, e.y);
        if !self.signal_visible((self.px, self.py), pos) {
            return true;
        }
        let heading = e.attack_dir;
        if p.motion == Motion::SignalGate
            && e.kind == 1
            && e.windup > 0
            && dot((-p.heading.0, -p.heading.1), heading) > 0.65
        {
            self.ranged_signal.gate = Some(Token {
                enemy: n,
                heading,
                ttl: 42,
                ready: false,
            });
            self.signal_show(pos, CueKind::Gate, None, 19);
        } else if p.motion == Motion::SignalLesson
            && e.windup == 0
            && e.recovery == 0
            && e.lunge == 0
        {
            self.ranged_signal.lesson = Some(Token {
                enemy: n,
                heading: (0., 0.),
                ttl: 160,
                ready: false,
            });
            self.signal_show(pos, CueKind::Lesson, None, 18);
        }
        true
    }

    pub(super) fn signal_landed(&mut self, p: &Shot, n: usize) {
        if !direct(p) || !self.signal_ordinary(n) {
            return;
        }
        let e = &self.enemies[n];
        let at = (e.x, e.y);
        let player = (self.px, self.py);
        if !self.signal_visible(player, at) {
            return;
        }
        match p.motion {
            Motion::SignalBrace
                if e.lunge > 0 && dot(e.attack_dir, direction(at, player)) > 0.75 =>
            {
                let e = &mut self.enemies[n];
                e.lunge = 0;
                e.recovery = e.recovery.max(29);
                self.signal_show(at, CueKind::Brace, None, 23);
            }
            Motion::SignalRetreat if n < MAX && self.ranged_signal.retreat_count(n) >= 2 => {
                self.enemies[n].marked = self.enemies[n].marked.max(92);
                self.signal_show(at, CueKind::Retreat, None, 20);
            }
            Motion::SignalFeint
                if e.windup > 0 && dot(e.attack_dir, direction(at, player)) < 0.75 =>
            {
                self.ranged_signal.feint = Some(Token {
                    enemy: n,
                    heading: e.attack_dir,
                    ttl: 58,
                    ready: false,
                });
                self.signal_show(at, CueKind::Feint, None, 21);
            }
            Motion::SignalFeint
                if e.recovery > 0
                    && self.ranged_signal.feint.is_some_and(|t| {
                        t.enemy == n && t.ready && dot(e.attack_dir, t.heading) > 0.9
                    })
                    && e.windup == 0 =>
            {
                self.ranged_signal.feint = None;
                self.damage_raw(n, 2);
                self.signal_show(at, CueKind::Feint, None, 30);
            }
            Motion::SignalNet => {
                let mut nearest = [None::<(usize, f32)>; 2];
                for (i, a) in self.enemies.iter().enumerate() {
                    let q = (a.x, a.y);
                    let d = distance2(at, q);
                    if i == n
                        || !self.signal_ordinary(i)
                        || d > 48_f32.powi(2)
                        || !self.signal_visible(at, q)
                    {
                        continue;
                    }
                    let item = Some((i, d));
                    if nearest[0].is_none_or(|x| d < x.1) {
                        nearest = [item, nearest[0]];
                    } else if nearest[1].is_none_or(|x| d < x.1) {
                        nearest[1] = item;
                    }
                }
                self.ranged_signal.slow = nearest.map(|x| x.map(|(i, _)| (i, 54)));
                if self.ranged_signal.slow.iter().any(Option::is_some) {
                    self.signal_show(at, CueKind::Net, None, 25);
                }
            }
            Motion::SignalCross if e.windup > 0 => {
                let other = self
                    .enemies
                    .iter()
                    .enumerate()
                    .filter(|&(i, a)| {
                        i != n
                            && self.signal_ordinary(i)
                            && a.recovery > 0
                            && a.windup == 0
                            && a.lunge == 0
                            && distance2(at, (a.x, a.y)) < 72_f32.powi(2)
                            && self.signal_visible(at, (a.x, a.y))
                            && self.signal_visible(player, (a.x, a.y))
                    })
                    .min_by(|(_, a), (_, b)| {
                        distance2(at, (a.x, a.y)).total_cmp(&distance2(at, (b.x, b.y)))
                    })
                    .map(|(i, a)| (i, (a.x, a.y)));
                if let Some((i, q)) = other {
                    self.enemies[i].marked = self.enemies[i].marked.max(110);
                    self.enemies[n].marked = self.enemies[n].marked.max(58);
                    self.signal_show(q, CueKind::Cross, None, 25);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        delve::{Enemy, Input, Mode},
        delve_forge::{FusedGun, Weapon},
        delve_layout::Rect,
        gun_catalog::GUNS,
    };
    fn foe(x: f32, y: f32, kind: u8, cooldown: u16) -> Enemy {
        Enemy {
            x,
            y,
            hp: 90,
            max_hp: 90,
            kind,
            windup: 0,
            recovery: 0,
            attack_dir: (0., 0.),
            marked: 0,
            cooldown,
            lunge: 0,
        }
    }
    fn route(n: usize, foes: Vec<Enemy>) -> Run {
        let mut r = Run::default();
        r.resume_seeded(0, 0, 1, 9328);
        r.mode = Mode::Fight;
        r.auto_aim = false;
        r.layout.cover.clear();
        r.props.clear();
        (r.px, r.py) = (190., 150.);
        r.enemies = foes;
        let w = GUNS[FIRST + n].chassis;
        let frame = [Weapon::Impulse, Weapon::Fan, Weapon::Drill][w];
        r.gun_ids[w] = (FIRST + n) as u16;
        r.fusion.slots = [Some(FusedGun::plain(frame)), None];
        r.weapon = w;
        r
    }
    fn tick(r: &mut Run, n: usize) {
        for _ in 0..n {
            r.step(Input::default())
        }
    }
    fn aim(r: &Run, target: Pos) -> (i8, i8) {
        let v = direction((r.px, r.py), target);
        let angle =
            (v.1.atan2(v.0) / std::f32::consts::FRAC_PI_4).round() * std::f32::consts::FRAC_PI_4;
        (angle.cos().round() as i8, angle.sin().round() as i8)
    }
    fn fire(r: &mut Run, target: Pos) {
        let (ax, ay) = aim(r, target);
        r.step(Input {
            ax,
            ay,
            fire: true,
            ..Default::default()
        });
    }
    fn has(r: &Run, kind: CueKind) -> bool {
        r.ranged_signal_cue().is_some_and(|p| p.kind == kind)
    }

    #[test]
    fn real_lunge_is_stopped_but_merely_winding_up_is_not() {
        let mut r = route(0, vec![foe(222., 150., 2, 0)]);
        tick(&mut r, 3);
        fire(&mut r, (222., 150.));
        tick(&mut r, 6);
        assert!(r.enemies[0].windup > 0 && !has(&r, CueKind::Brace) && r.enemies[0].hp < 90);
        // Independent lunge start produced by normal AI, with shot initially ready.
        let mut r = route(0, vec![foe(222., 150., 2, 0)]);
        for _ in 0..35 {
            if r.enemies[0].lunge != 0 {
                break;
            }
            tick(&mut r, 1);
        }
        assert_ne!(r.enemies[0].lunge, 0);
        fire(&mut r, (222., 150.));
        tick(&mut r, 5);
        assert_eq!(r.enemies[0].lunge, 0);
        assert!(has(&r, CueKind::Brace));
    }

    #[test]
    fn measured_retreat_not_merely_same_animation_earns_mark() {
        let mut retiring = route(1, vec![foe(214., 150., 1, 90)]);
        tick(&mut retiring, 3);
        assert!(retiring.enemies[0].x > 214.);
        fire(&mut retiring, (225., 150.));
        tick(&mut retiring, 8);
        assert!(retiring.enemies[0].marked > 70 && has(&retiring, CueKind::Retreat));
        let mut still = route(1, vec![foe(244., 150., 1, 90)]);
        fire(&mut still, (244., 150.));
        tick(&mut still, 13);
        assert!(still.enemies[0].hp < 90 && still.enemies[0].marked == 0);
    }

    #[test]
    fn opposed_gate_suppresses_only_the_real_pending_shooter_bullet() {
        let mut base = route(2, vec![foe(239., 150., 1, 0)]);
        tick(&mut base, 31);
        assert!(base.shots.iter().any(|s| s.hostile));
        let mut gate = route(2, vec![foe(239., 150., 1, 0)]);
        tick(&mut gate, 3);
        assert!(gate.enemies[0].windup > 0);
        fire(&mut gate, (239., 150.));
        tick(&mut gate, 11);
        assert!(gate.ranged_signal.gate.is_some() && gate.enemies[0].hp == 90);
        tick(&mut gate, 18);
        assert!(gate.enemies[0].recovery > 0);
        assert!(!gate.shots.iter().any(|s| s.hostile) && gate.ranged_signal.gate.is_none());
        assert!(has(&gate, CueKind::Gate));
    }

    #[test]
    fn marked_straight_shooter_does_not_intercept_another_foe_real_burst() {
        // The guardian's first arc bolts launch before the tagged shooter.
        // Legacy helper uses Some(enemy index) only for ordinary firing.
        let mut r = route(2, vec![foe(270., 113., 4, 0), foe(235., 150., 1, 10)]);
        tick(&mut r, 13);
        assert!(r.enemies[0].windup > 0 && r.enemies[1].windup > 0);
        fire(&mut r, (235., 150.));
        tick(&mut r, 10);
        assert!(r.ranged_signal.gate.is_some_and(|t| t.enemy == 1));
        tick(&mut r, 18);
        assert!(r.enemies[1].recovery > 0 && r.ranged_signal.gate.is_none());
        assert!(r.shots.iter().any(|p| p.hostile && p.origin.1 == 113.));
        assert!(!r.shots.iter().any(|p| p.hostile && p.origin.1 == 150.));
    }
    #[test]
    fn fakeout_needs_off_axis_tell_and_then_its_real_recovery() {
        let mut r = route(3, vec![foe(219., 150., 1, 0)]);
        tick(&mut r, 2);
        for _ in 0..16 {
            r.step(Input {
                dy: 1,
                ..Default::default()
            });
        }
        assert!(r.enemies[0].windup > 0 && r.py > 180.);
        let pos = (r.enemies[0].x, r.enemies[0].y);
        fire(&mut r, pos);
        for _ in 0..13 {
            if r.ranged_signal.feint.is_some() {
                break;
            }
            tick(&mut r, 1);
        }
        assert!(
            r.ranged_signal.feint.is_some(),
            "aim {:?}, player {:?}, enemy {:?} windup {}",
            r.aim,
            (r.px, r.py),
            pos,
            r.enemies[0].windup
        );
        for _ in 0..26 {
            if r.shot_cd == 0 && r.ranged_signal.feint.is_some_and(|t| t.ready) {
                break;
            }
            tick(&mut r, 1);
        }
        assert!(r.ranged_signal.feint.is_some_and(|t| t.ready) && r.enemies[0].recovery > 0);
        let before = r.enemies[0].hp;
        let pos = (r.enemies[0].x, r.enemies[0].y);
        fire(&mut r, pos);
        tick(&mut r, 12);
        assert!(r.ranged_signal.feint.is_none() && before - r.enemies[0].hp >= 3);
    }

    #[test]
    fn net_selects_only_two_visible_neighbors_of_real_impact() {
        let mut r = route(
            4,
            vec![
                foe(223., 150., 1, 90),
                foe(234., 166., 1, 90),
                foe(231., 131., 1, 90),
                foe(249., 174., 1, 90),
                foe(254., 150., 1, 90),
            ],
        );
        r.layout.cover.push(Rect {
            x: 242,
            y: 146,
            w: 8,
            h: 8,
        });
        fire(&mut r, (225., 150.));
        tick(&mut r, 11);
        let slowed = r
            .ranged_signal
            .slow
            .into_iter()
            .flatten()
            .map(|x| x.0)
            .collect::<Vec<_>>();
        assert_eq!(slowed.len(), 2);
        assert!(slowed.contains(&1) && slowed.contains(&2));
        assert!(has(&r, CueKind::Net));
        assert_eq!(r.enemies[3].hp, 90);
    }

    #[test]
    fn two_rhythms_pairs_different_enemies_in_their_actual_phases() {
        let mut r = route(
            6,
            vec![
                foe(226., 150., 1, 15),
                foe(239., 124., 1, 0),
                foe(274., 165., 1, 75),
            ],
        );
        tick(&mut r, 31);
        assert!(r.enemies[0].windup > 0 && r.enemies[1].recovery > 0);
        let pos = (r.enemies[0].x, r.enemies[0].y);
        fire(&mut r, pos);
        tick(&mut r, 9);
        assert!(has(&r, CueKind::Cross));
        assert!(r.enemies[0].marked > 0 && r.enemies[1].marked >= 90 && r.enemies[2].marked == 0);
        assert_eq!(r.enemies[1].hp, 90);
    }

    #[test]
    fn lesson_displays_the_real_next_aim_without_damage_or_free_shot() {
        let mut r = route(7, vec![foe(226., 150., 1, 22)]);
        fire(&mut r, (226., 150.));
        tick(&mut r, 10);
        assert!(r.ranged_signal.lesson.is_some() && r.enemies[0].hp == 90);
        for _ in 0..30 {
            if r.ranged_signal_cue().is_some_and(|c| c.heading.is_some()) {
                break;
            }
            tick(&mut r, 1);
        }
        let c = r.ranged_signal_cue().unwrap();
        assert_eq!(c.kind, CueKind::Lesson);
        assert_eq!(c.heading, Some(r.enemies[0].attack_dir));
        assert!(r.enemies[0].windup > 0 && r.ranged_signal.lesson.is_none());
        assert_eq!(r.enemies[0].hp, 90);
        tick(&mut r, 30);
        assert!(r.shots.iter().any(|s| s.hostile));
    }

    #[test]
    fn keyboard_and_optional_pointer_use_the_same_normal_signal_ray() {
        let mut keyboard = route(2, vec![foe(239., 150., 1, 0)]);
        let mut pointer = route(2, vec![foe(239., 150., 1, 0)]);
        tick(&mut keyboard, 3);
        tick(&mut pointer, 3);
        fire(&mut keyboard, (239., 150.));
        pointer.step(Input {
            pointer_aim: Some((49., 0.)),
            fire: true,
            ..Default::default()
        });
        tick(&mut keyboard, 28);
        tick(&mut pointer, 28);
        assert!(has(&keyboard, CueKind::Gate) && has(&pointer, CueKind::Gate));
        for r in [&keyboard, &pointer] {
            assert!(r.enemies[0].recovery > 0 && !r.shots.iter().any(|p| p.hostile));
            assert_eq!(r.enemies[0].hp, 90);
        }
    }
    #[test]
    fn only_genuine_enemy_reappearance_turns_the_still_live_ray() {
        // The mover rounds the top corner as a parallel ray passes in a clear lane.
        let mut r = route(5, vec![foe(219., 154., 0, 80)]);
        (r.px, r.py) = (190., 145.);
        r.layout.cover.push(Rect {
            x: 207,
            y: 149,
            w: 5,
            h: 18,
        });
        assert!(!r.signal_visible((r.px, r.py), (219., 154.)));
        fire(&mut r, (260., 145.));
        for _ in 0..17 {
            if has(&r, CueKind::Reappear) {
                break;
            }
            tick(&mut r, 1);
        }
        assert!(has(&r, CueKind::Reappear));
        assert!(
            r.shots
                .iter()
                .any(|p| p.motion == Motion::Normal && p.heading.1.abs() > 0.001)
        );
        let mut clear = route(5, vec![foe(245., 152., 0, 80)]);
        fire(&mut clear, (246., 150.));
        tick(&mut clear, 17);
        assert!(!has(&clear, CueKind::Reappear));
    }
}
