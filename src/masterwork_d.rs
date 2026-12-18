// SPDX-License-Identifier: GPL-3.0-only
//! One physical action per deployment. No upgraded damage tables or boss AI replacement.
use super::*;
type Pt = (f32, f32);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Id {
    Coil,
    Wedge,
    Lantern,
    Delay,
}
impl Id {
    pub const ALL: [Self; 4] = [Self::Coil, Self::Wedge, Self::Lantern, Self::Delay];
    pub fn from_code(n: u8) -> Option<Self> {
        Self::ALL.get(n as usize).copied()
    }
    pub const fn bit(self) -> u8 {
        1 << (self as u8)
    }
    pub fn spec(self) -> &'static Spec {
        &SPECS[self as usize]
    }
}
#[derive(Clone, Copy)]
pub struct Spec {
    pub name: &'static str,
    pub desc: &'static str,
    pub price: u16,
    pub depth: usize,
    pub proof: u8,
}
pub const SPECS: [Spec; 4] = [
    Spec {
        name: "ТОКОСЪЁМНИК",
        desc: "F: ПОЙМАТЬ СНАРЯД / F: ВЫПУСТИТЬ",
        price: 16,
        depth: 12,
        proof: 34,
    },
    Spec {
        name: "СТОПОР САЛАЗОК",
        desc: "F: ПЛИТА ОСТАНОВИТ ОДИН ВРАЖЕСКИЙ РЫВОК",
        price: 20,
        depth: 18,
        proof: 35,
    },
    Spec {
        name: "ЛОЖНЫЙ ФОНАРЬ",
        desc: "F: ПОСТАВИТЬ ПРИМАНКУ ДЛЯ ВЫСТРЕЛА",
        price: 24,
        depth: 24,
        proof: 36,
    },
    Spec {
        name: "РЕЛЕ ЗАДЕРЖКИ",
        desc: "КЛИНОК И ПУЛЯ ПО ОДНОЙ ЦЕЛИ / F: ЗАДЕРЖАТЬ",
        price: 26,
        depth: 30,
        proof: 37,
    },
];
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    Aperture { at: Pt, normal: Pt, lease: u8 },
    Captured { speed: f32, lease: u8 },
    Wedge { at: Pt, lease: u8 },
    Lamp { at: Pt, lease: u8 },
    Committed { at: Pt, target: usize, lease: u8 },
    DelayReady { target: usize, lease: u8 },
}
#[derive(Default)]
pub struct State {
    selected: Option<Id>,
    cue: Option<Cue>,
    melee: Option<(usize, u32)>,
    cooldown: u8,
}
impl State {
    pub fn selected(&self) -> Option<Id> {
        self.selected
    }
    pub fn cue(&self) -> Option<Cue> {
        self.cue
    }
    pub fn cooldown(&self) -> u8 {
        self.cooldown
    }
    fn locked(&self, n: usize) -> bool {
        matches!(self.cue,Some(Cue::Committed{target,..}) if target == n)
    }
    pub(super) fn decoy(
        &mut self,
        cover: &[Rect],
        attacker: Pt,
        hero: Pt,
        target: usize,
        range: f32,
    ) -> Option<Pt> {
        let Some(Cue::Lamp { at, .. }) = self.cue else {
            return None;
        };
        if dist2(at.0 - hero.0, at.1 - hero.1) < 20. * 20.
            || dist2(at.0 - attacker.0, at.1 - attacker.1) > range * range
            || !line_clear(cover, attacker, at)
        {
            return None;
        }
        self.cue = Some(Cue::Committed {
            at,
            target,
            lease: 65,
        });
        self.cooldown = 110;
        Some(at)
    }
    pub(super) fn lunge(&mut self, cover: &[Rect], from: Pt, to: Pt) -> bool {
        let Some(Cue::Wedge { at, .. }) = self.cue else {
            return false;
        };
        let travel = (to.0 - from.0, to.1 - from.1);
        let len = dist2(travel.0, travel.1);
        if len < 0.15 {
            return false;
        }
        let t = (((at.0 - from.0) * travel.0 + (at.1 - from.1) * travel.1) / len).clamp(0., 1.);
        let near = (from.0 + t * travel.0, from.1 + t * travel.1);
        if dist2(at.0 - near.0, at.1 - near.1) > 8. * 8. || !line_clear(cover, near, at) {
            return false;
        }
        self.cue = None;
        self.cooldown = 95;
        true
    }
}
impl Run {
    pub fn equip_workshop_d(&mut self, id: Option<Id>) {
        if self.workshop_d.selected != id {
            self.workshop_d = State {
                selected: id,
                ..State::default()
            };
        }
    }
    pub(super) fn workshop_d_enter(&mut self) {
        self.workshop_d.cue = None;
        self.workshop_d.melee = None;
        self.workshop_d.cooldown = 0;
    }
    pub(super) fn workshop_d_step(&mut self, i: Input) {
        let d = &mut self.workshop_d;
        if d.selected.is_none() {
            return;
        }
        d.cooldown = d.cooldown.saturating_sub(1);
        d.cue=d.cue.and_then(|cue| {
            macro_rules! age { ($v:ident{$($x:ident),*},$left:ident) => { Some(Cue::$v{$($x,)*lease:$left.checked_sub(1).filter(|n|*n>0)?}) }; }
            match cue {
                // Moving away or a dodge tears down a braced aperture before it can catch.
                Cue::Aperture{..} if i.dx != 0 || i.dy != 0 || self.dodge>0 => None,
                Cue::Aperture{at,normal,lease} => age!(Aperture{at,normal},lease),
                Cue::Captured{speed,lease} => age!(Captured{speed},lease),
                Cue::Wedge{at,lease} => age!(Wedge{at},lease),
                Cue::Lamp{at,lease} => age!(Lamp{at},lease),
                Cue::Committed{at,target,lease} => age!(Committed{at,target},lease),
                Cue::DelayReady{target,lease} => {
                    if self.enemies.get(target).is_none_or(|e|e.hp<=0) { None } else { age!(DelayReady{target},lease) }
                }
            }
        });
        if !i.forge || self.dodge > 0 {
            return;
        }
        let at = (self.px, self.py);
        let aim = if self.aim_manual == (0., 0.) {
            (0., -1.)
        } else {
            self.aim_manual
        };
        let target = (at.0 + aim.0 * 21., at.1 + aim.1 * 21.);
        match (d.selected, d.cue) {
            (Some(Id::Coil), Some(Cue::Captured { speed, .. })) if self.shots.len() < MAX_SHOTS => {
                d.cue = None;
                d.cooldown = 100;
                // Emits a separate fixed-power tool charge; never transforms or reroutes
                // the old hostile packet. It's neither a primary gun hit nor an echo.
                let old_len = self.shots.len();
                self.friendly(at.0, at.1, aim, Stats::default(), true, false, 0);
                if self.shots.len() > old_len
                    && let Some(s) = self.shots.last_mut()
                {
                    let speed = speed.clamp(3., 7.);
                    s.speed = speed;
                    (s.vx, s.vy) = (aim.0 * speed, aim.1 * speed);
                    s.damage = 3;
                }
            }
            (Some(Id::Coil), None) if d.cooldown == 0 && i.dx == 0 && i.dy == 0 => {
                let lip = (at.0 + aim.0 * 12., at.1 + aim.1 * 12.);
                if line_clear(&self.layout.cover, at, lip) {
                    d.cue = Some(Cue::Aperture {
                        at: lip,
                        normal: aim,
                        lease: 37,
                    });
                }
            }
            (Some(id @ (Id::Wedge | Id::Lantern)), None)
                if d.cooldown == 0
                    && !blocked(&self.layout.cover, target.0, target.1, 8.)
                    && line_clear(&self.layout.cover, at, target) =>
            {
                d.cue = Some(if id == Id::Wedge {
                    Cue::Wedge {
                        at: target,
                        lease: 110,
                    }
                } else {
                    Cue::Lamp {
                        at: target,
                        lease: 140,
                    }
                });
            }
            (Some(Id::Delay), Some(Cue::DelayReady { target, .. })) => {
                if let Some(e) = self
                    .enemies
                    .get_mut(target)
                    .filter(|e| e.hp > 0 && !guardian(e.kind) && e.windup > 0 && e.lunge == 0)
                    && dist2(at.0 - e.x, at.1 - e.y) <= 104. * 104.
                    && line_clear(&self.layout.cover, at, (e.x, e.y))
                {
                    e.windup = e.windup.saturating_add(18);
                    d.cue = None;
                    d.cooldown = 115;
                }
            }
            _ => {}
        }
    }
    pub(super) fn workshop_d_capture(&mut self, shot: &Shot, to: Pt) -> bool {
        let Some(Cue::Aperture { at, normal, .. }) = self.workshop_d.cue else {
            return false;
        };
        if !shot.hostile || !line_clear(&self.layout.cover, (shot.x, shot.y), at) {
            return false;
        }
        let dot = |p: Pt| (p.0 - at.0) * normal.0 + (p.1 - at.1) * normal.1;
        let a = dot((shot.x, shot.y));
        let b = dot(to);
        if !(a > 0. && b <= 0. && b < a) {
            return false;
        }
        let t = a / (a - b);
        let cross = (shot.x + (to.0 - shot.x) * t, shot.y + (to.1 - shot.y) * t);
        let side = (cross.1 - at.1) * normal.0 - (cross.0 - at.0) * normal.1;
        if side.abs() > 9. {
            return false;
        }
        self.workshop_d.cue = Some(Cue::Captured {
            speed: shot.vx.hypot(shot.vy),
            lease: 120,
        });
        true
    }
    pub(super) fn workshop_d_melee(&mut self, n: usize) {
        if self.workshop_d.selected == Some(Id::Delay)
            && self.workshop_d.cooldown == 0
            && self.workshop_d.cue.is_none()
            && self
                .enemies
                .get(n)
                .is_some_and(|e| e.hp > 0 && !guardian(e.kind))
        {
            self.workshop_d.melee = Some((n, self.tick));
        }
    }
    pub(super) fn workshop_d_ranged(&mut self, n: usize) {
        let d = &mut self.workshop_d;
        if d.selected == Some(Id::Delay)
            && d.cooldown == 0
            && d.cue.is_none()
            && d.melee
                .is_some_and(|(idx, t)| idx == n && self.tick.wrapping_sub(t) <= 90)
            && self
                .enemies
                .get(n)
                .is_some_and(|e| e.hp > 0 && !guardian(e.kind))
        {
            d.melee = None;
            d.cue = Some(Cue::DelayReady {
                target: n,
                lease: 110,
            });
        }
    }
    pub(super) fn workshop_d_lamp_keeps_lock(&self, n: usize) -> bool {
        self.workshop_d.locked(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn foe(kind: u8, x: f32, y: f32) -> Enemy {
        Enemy {
            kind,
            x,
            y,
            hp: 40,
            max_hp: 40,
            windup: 0,
            recovery: 999,
            attack_dir: (0., 0.),
            marked: 0,
            cooldown: 0,
            lunge: 0,
        }
    }
    fn live(id: Id) -> Run {
        let mut r = Run::new();
        r.resume_seeded(1, 0, 1, 42);
        r.layout.cover.clear();
        r.props.clear();
        r.hazards.clear();
        r.enemies = vec![foe(0, 334., 190.)];
        (r.px, r.py) = (180., 125.);
        r.equip_workshop_d(Some(id));
        r
    }
    #[test]
    fn real_hostile_step_charges_stationary_aperture_then_one_manual_flare() {
        let mut r = live(Id::Coil);
        r.step(Input {
            forge: true,
            ax: 1,
            ..Input::default()
        });
        assert!(matches!(r.workshop_d.cue(), Some(Cue::Aperture { .. })));
        r.friendly(197., 125., (-1., 0.), Stats::default(), false, false, 0);
        r.shots.last_mut().unwrap().hostile = true;
        r.step(Input::default());
        r.step(Input::default());
        assert!(matches!(r.workshop_d.cue(), Some(Cue::Captured { .. })));
        assert!(r.shots.is_empty());
        r.step(Input {
            forge: true,
            ay: 1,
            ..Input::default()
        });
        assert_eq!(r.shots.len(), 1);
        assert!(!r.shots[0].hostile && r.shots[0].subshot);
        assert!(r.shots[0].vy > 0. && r.shots[0].vx == 0.);
        r.step(Input {
            forge: true,
            ay: 1,
            ..Input::default()
        });
        assert_eq!(r.shots.len(), 1);
        r.resume_seeded(2, 0, 1, 42);
        assert!(r.workshop_d.cue().is_none());
    }
    #[test]
    fn crossing_one_ground_plate_stops_one_committed_charge_not_second_enemy() {
        let mut r = live(Id::Wedge);
        r.step(Input {
            forge: true,
            ax: 1,
            ..Input::default()
        });
        let Some(Cue::Wedge { at, .. }) = r.workshop_d.cue() else {
            panic!("plate absent");
        };
        let mut a = foe(2, at.0 + 10., at.1);
        a.lunge = 7;
        a.attack_dir = (-1., 0.);
        let mut b = foe(2, at.0 + 10., at.1);
        b.lunge = 7;
        b.attack_dir = (-1., 0.);
        r.enemies.extend([a, b]);
        r.step(Input::default());
        assert_eq!(r.enemies[1].lunge, 0);
        assert!(r.enemies[2].lunge > 0);
        assert!(r.workshop_d.cue().is_none());
    }
    #[test]
    fn real_shooter_locks_lantern_one_shot_along_its_old_aim() {
        let mut r = live(Id::Lantern);
        let mut gunner = foe(1, 180., 88.);
        gunner.recovery = 0;
        r.enemies.push(gunner);
        r.step(Input {
            forge: true,
            ax: 1,
            ..Input::default()
        });
        assert!(matches!(
            r.workshop_d.cue(),
            Some(Cue::Committed { target: 1, .. })
        ));
        assert!(r.enemies[1].attack_dir.0 > 0.4);
        for _ in 0..29 {
            r.step(Input::default());
        }
        assert!(r.shots.iter().any(|p| p.hostile && p.vx > 0.8));
    }
    #[test]
    fn blade_and_real_primary_bolt_earn_a_delayed_tell_without_resetting_attack() {
        let mut r = live(Id::Delay);
        r.enemies.push(foe(1, 201., 125.));
        r.melee_loadout = Some(super::super::melee::MeleeId::Ram);
        r.melee_active = true;
        r.step(Input {
            fire: true,
            ax: 1,
            ..Input::default()
        });
        for _ in 0..32 {
            r.step(Input::default());
            if r.workshop_d.melee.is_some() {
                break;
            }
        }
        assert!(r.workshop_d.melee.is_some());
        r.step(Input {
            melee_toggle: true,
            ..Input::default()
        });
        for _ in 0..40 {
            r.step(Input {
                ax: 1,
                fire: true,
                ..Input::default()
            });
            if r.workshop_d.cue().is_some() {
                break;
            }
        }
        assert!(matches!(
            r.workshop_d.cue(),
            Some(Cue::DelayReady { target: 1, .. })
        ));
        r.enemies[1].windup = 11;
        r.enemies[1].recovery = 0;
        r.enemies[1].attack_dir = (0., 1.);
        r.step(Input {
            forge: true,
            ..Input::default()
        });
        assert_eq!(r.enemies[1].windup, 28);
        assert_eq!(r.enemies[1].attack_dir, (0., 1.));
        r.step(Input {
            forge: true,
            ..Input::default()
        });
        assert_eq!(r.enemies[1].windup, 27);
    }
}
