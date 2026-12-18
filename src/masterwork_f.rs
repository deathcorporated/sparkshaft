// SPDX-License-Identifier: GPL-3.0-only
//! The four rigs affect only original, live ordinary arena fixtures.
use super::*;
use arena_props::{BARREL, VALVE, VENT, VENT_ACTIVE, VENT_HALF};
type Pt = (f32, f32);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Id {
    Winch,
    Collar,
    Coupler,
    Vent,
}
impl Id {
    pub const ALL: [Self; 4] = [Self::Winch, Self::Collar, Self::Coupler, Self::Vent];
    pub const fn bit(self) -> u8 {
        1 << (self as u8)
    }
    pub fn from_code(n: u8) -> Option<Self> {
        Self::ALL.get(n as usize).copied()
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
        name: "МОНТАЖНАЯ ЛЕБЁДКА",
        desc: "ПРИЦЕПИ ГОРЯЩУЮ БОЧКУ И УВЕДИ ВБОК",
        price: 18,
        depth: 18,
        proof: 42,
    },
    Spec {
        name: "ЗОЛЬНЫЙ РУКАВ",
        desc: "МАНЖЕТА НА БОЧКЕ ОСТАВЛЯЕТ УЗКИЙ СЕКТОР",
        price: 21,
        depth: 24,
        proof: 43,
    },
    Spec {
        name: "ДВОЙНАЯ РАЗВЯЗКА",
        desc: "СОЕДИНИ БОЧКУ С КЛАПАНОМ / ВЫСТРЕЛИ",
        price: 25,
        depth: 30,
        proof: 44,
    },
    Spec {
        name: "ВОЗДУШНЫЙ ДЕФЛЕКТОР",
        desc: "ПОВЕРНИ УЖЕ ВКЛЮЧЁННУЮ ПАРОВУЮ ШИРМУ",
        price: 28,
        depth: 36,
        proof: 45,
    },
];
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    Tether { barrel: usize },
    Collar { barrel: usize, axis: Pt },
    CableStart { barrel: usize },
    Cable { barrel: usize, valve: usize },
    Vent { index: usize, normal: Pt },
}
#[derive(Default)]
pub struct State {
    selected: Option<Id>,
    cue: Option<Cue>,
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
}
fn d(a: Pt, b: Pt) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}
fn loc(p: &arena_props::Prop) -> Pt {
    (p.x, p.y)
}
pub(super) fn in_sleeve(at: Pt, target: Pt, shadow: Option<Pt>) -> bool {
    if let Some(axis) = shadow {
        let radius = d(at, target);
        if radius >= 7. {
            return ((target.0 - at.0) * axis.0 + (target.1 - at.1) * axis.1) / radius >= 0.82;
        }
    }
    false
}
impl Run {
    pub fn equip_workshop_f(&mut self, id: Option<Id>) {
        if self.workshop_f.selected != id {
            self.workshop_f = State {
                selected: id,
                ..State::default()
            };
        }
    }
    pub(super) fn workshop_f_enter(&mut self) {
        self.workshop_f.cue = None;
        self.workshop_f.cooldown = 0;
    }
    fn fixture_near(&self, kind: u8, filter: impl Fn(&arena_props::Prop) -> bool) -> Option<usize> {
        let here = (self.px, self.py);
        self.props
            .iter()
            .enumerate()
            .filter(|(_, p)| p.kind == kind && !p.spent && filter(p))
            .filter(|(_, p)| d(here, loc(p)) < 28. && line_clear(&self.layout.cover, here, loc(p)))
            .min_by(|(_, a), (_, b)| d(here, loc(a)).total_cmp(&d(here, loc(b))))
            .map(|(i, _)| i)
    }
    pub(super) fn workshop_f_interact(&mut self, i: Input) -> bool {
        let selected = self.workshop_f.selected;
        if selected.is_none() {
            return false;
        }
        self.workshop_f.cooldown = self.workshop_f.cooldown.saturating_sub(1);
        if !i.forge || self.dodge > 0 || self.workshop_f.cooldown > 0 {
            return false;
        }
        let direct = unit(f32::from(i.ax.signum()), f32::from(i.ay.signum()));
        let aim = if direct == (0., 0.) {
            self.aim_manual
        } else {
            direct
        };
        let next = match (selected, self.workshop_f.cue) {
            (Some(Id::Winch), Some(Cue::Tether { .. })) => {
                self.workshop_f.cue = None;
                self.workshop_f.cooldown = 40;
                return true;
            }
            (Some(Id::Winch), None) => self
                .fixture_near(BARREL, |p| p.fuse > 3)
                .map(|barrel| Cue::Tether { barrel }),
            (Some(Id::Collar), None) if aim != (0., 0.) => self
                .fixture_near(BARREL, |_| true)
                .map(|barrel| Cue::Collar { barrel, axis: aim }),
            (Some(Id::Coupler), None) => self
                .fixture_near(BARREL, |_| true)
                .map(|barrel| Cue::CableStart { barrel }),
            (Some(Id::Coupler), Some(Cue::CableStart { barrel })) => {
                let src = self
                    .props
                    .get(barrel)
                    .filter(|p| !p.spent && p.kind == BARREL)
                    .map(loc);
                self.fixture_near(VALVE, |p| {
                    p.fuse == 0
                        && src.is_some_and(|s| {
                            (20. ..=110.).contains(&d(s, loc(p)))
                                && line_clear(&self.layout.cover, s, loc(p))
                        })
                })
                .map(|valve| Cue::Cable { barrel, valve })
            }
            (Some(Id::Vent), None) if aim.1.abs() >= 0.65 => self
                .fixture_near(VENT, |p| {
                    let a = (p.x - aim.1 * VENT_HALF, p.y + aim.0 * VENT_HALF);
                    let b = (p.x + aim.1 * VENT_HALF, p.y - aim.0 * VENT_HALF);
                    (1..=VENT_ACTIVE).contains(&p.fuse)
                        && !blocked(&self.layout.cover, a.0, a.1, 1.)
                        && !blocked(&self.layout.cover, b.0, b.1, 1.)
                        && line_clear(&self.layout.cover, a, b)
                })
                .map(|index| Cue::Vent { index, normal: aim }),
            _ => None,
        };
        if let Some(cue) = next {
            self.workshop_f.cue = Some(cue);
            true
        } else {
            false
        }
    }
    pub(super) fn workshop_f_after_motion(&mut self, start: Pt, walk: bool) {
        let ready = |props: &[arena_props::Prop], index: usize, kind| {
            props.get(index).is_some_and(|p| !p.spent && p.kind == kind)
        };
        match self.workshop_f.cue {
            Some(Cue::Tether { barrel }) => {
                let Some(prop) = self
                    .props
                    .get(barrel)
                    .filter(|p| p.kind == BARREL && !p.spent && p.fuse > 0)
                else {
                    self.workshop_f.cue = None;
                    return;
                };
                let at = loc(prop);
                let here = (self.px, self.py);
                let stretch = d(at, here);
                if stretch > 48. || !line_clear(&self.layout.cover, at, here) {
                    self.workshop_f.cue = None;
                    self.workshop_f.cooldown = 55;
                    return;
                }
                if !walk
                    || self.dodge > 0
                    || !(0.15..=3.8).contains(&d(start, here))
                    || stretch < 14.
                {
                    return;
                }
                let u = unit(here.0 - at.0, here.1 - at.1);
                let mut next = at;
                move_body(
                    &self.layout.cover,
                    &mut next.0,
                    &mut next.1,
                    u.0 * 0.95,
                    u.1 * 0.95,
                    8.,
                );
                if self
                    .props
                    .iter()
                    .enumerate()
                    .any(|(n, p)| n != barrel && !p.spent && d(next, loc(p)) < 13.)
                {
                    return;
                }
                (self.props[barrel].x, self.props[barrel].y) = next;
            }
            Some(Cue::CableStart { barrel } | Cue::Collar { barrel, .. })
                if !ready(&self.props, barrel, BARREL) =>
            {
                self.workshop_f.cue = None;
            }
            Some(Cue::Cable { barrel, valve })
                if !ready(&self.props, barrel, BARREL) || !ready(&self.props, valve, VALVE) =>
            {
                self.workshop_f.cue = None;
            }
            Some(Cue::Vent { index, .. })
                if self
                    .props
                    .get(index)
                    .is_none_or(|p| p.kind != VENT || p.spent || p.fuse == 0) =>
            {
                self.workshop_f.cue = None;
                self.workshop_f.cooldown = 110;
            }
            _ => {}
        }
    }
    pub fn workshop_f_vent_normal(&self, n: usize) -> Pt {
        match self.workshop_f.cue {
            Some(Cue::Vent { index, normal }) if index == n => normal,
            _ => (1., 0.),
        }
    }
    pub(super) fn workshop_f_release(
        &mut self,
        index: usize,
        prop: &arena_props::Prop,
    ) -> Option<Pt> {
        if prop.kind != BARREL {
            return None;
        }
        match self.workshop_f.cue {
            Some(Cue::Collar { barrel, axis }) if barrel == index => {
                self.workshop_f.cue = None;
                self.workshop_f.cooldown = 105;
                Some(axis)
            }
            Some(Cue::Cable { barrel, valve }) if barrel == index => {
                self.workshop_f.cue = None;
                self.workshop_f.cooldown = 100;
                if self.props.get(valve).is_some_and(|p| {
                    p.kind == VALVE
                        && !p.spent
                        && p.fuse == 0
                        && line_clear(&self.layout.cover, loc(prop), loc(p))
                }) {
                    self.ignite_prop_from_tool(valve);
                }
                None
            }
            Some(Cue::Tether { barrel } | Cue::CableStart { barrel }) if barrel == index => {
                self.workshop_f.cue = None;
                self.workshop_f.cooldown = 85;
                None
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn prop(kind: u8, x: f32, y: f32) -> arena_props::Prop {
        arena_props::Prop {
            x,
            y,
            kind,
            spent: false,
            fuse: 0,
        }
    }
    fn foe(x: f32, y: f32) -> Enemy {
        Enemy {
            kind: 0,
            x,
            y,
            hp: 42,
            max_hp: 42,
            windup: 0,
            recovery: 999,
            attack_dir: (0., 0.),
            marked: 0,
            cooldown: 0,
            lunge: 0,
        }
    }
    fn ready(id: Id) -> Run {
        let mut r = Run::new();
        r.resume_seeded(1, 0, 1, 71);
        r.layout.cover.clear();
        r.props.clear();
        r.hazards.clear();
        r.enemies = vec![foe(335., 185.)];
        (r.px, r.py) = (180., 125.);
        r.equip_workshop_f(Some(id));
        r
    }
    fn wait(r: &mut Run, n: usize) {
        for _ in 0..n {
            r.step(Input::default());
        }
    }
    fn fire(r: &mut Run, ax: i8) {
        r.step(Input {
            ax,
            fire: true,
            ..Input::default()
        });
    }
    #[test]
    fn real_shot_lights_then_real_walking_tows_the_existing_fusing_barrel() {
        let mut r = ready(Id::Winch);
        r.props.push(prop(BARREL, 201., 125.));
        fire(&mut r, 1);
        wait(&mut r, 5);
        let fuse = r.props[0].fuse;
        assert!(fuse > 12);
        r.step(Input {
            forge: true,
            ..Input::default()
        });
        assert!(matches!(
            r.workshop_f.cue(),
            Some(Cue::Tether { barrel: 0 })
        ));
        for _ in 0..8 {
            r.step(Input {
                dx: -1,
                ..Input::default()
            });
        }
        assert_eq!(r.props.len(), 1);
        assert!(r.props[0].x < 196.);
        assert_eq!(r.props[0].fuse, fuse - 9);
        r.step(Input {
            forge: true,
            ..Input::default()
        });
        assert!(r.workshop_f.cue().is_none());
    }
    #[test]
    fn sleeve_protects_only_its_facing_sector_from_one_real_blast() {
        let mut r = ready(Id::Collar);
        r.props.push(prop(BARREL, 199., 125.));
        r.enemies.extend([foe(171., 125.), foe(226., 125.)]);
        r.step(Input {
            ax: -1,
            forge: true,
            ..Input::default()
        });
        fire(&mut r, 1);
        wait(&mut r, 30);
        assert!(r.props[0].spent);
        assert_eq!([r.enemies[1].hp, r.enemies[2].hp], [42, 36]);
        assert!(r.workshop_f.cue().is_none());
    }
    #[test]
    fn linked_live_valve_gets_one_native_fuse_after_real_barrel_blast() {
        let mut r = ready(Id::Coupler);
        r.props
            .extend([prop(BARREL, 198., 125.), prop(VALVE, 245., 125.)]);
        r.step(Input {
            forge: true,
            ..Input::default()
        });
        for _ in 0..25 {
            r.step(Input {
                dx: 1,
                ..Input::default()
            });
        }
        r.step(Input {
            forge: true,
            ..Input::default()
        });
        assert!(matches!(
            r.workshop_f.cue(),
            Some(Cue::Cable {
                barrel: 0,
                valve: 1
            })
        ));
        fire(&mut r, -1);
        for _ in 0..45 {
            if r.props[0].spent {
                break;
            }
            r.step(Input::default());
        }
        assert!(r.props[0].spent);
        assert_eq!(r.props[1].fuse, 10);
        assert_eq!(r.props.len(), 2);
        wait(&mut r, 11);
        assert!(r.props[1].spent);
        assert!(r.workshop_f.cue().is_none());
    }
    #[test]
    fn vent_rotates_the_real_steam_collision_without_extending_duration() {
        let mut r = ready(Id::Vent);
        r.props.push(prop(VENT, 198., 125.));
        r.step(Input {
            forge: true,
            ..Input::default()
        });
        wait(&mut r, 32);
        let ttl = r.props[0].fuse;
        assert!(ttl <= VENT_ACTIVE && ttl > 90);
        r.step(Input {
            forge: true,
            ay: -1,
            ..Input::default()
        });
        assert_eq!(r.workshop_f_vent_normal(0), (0., -1.));
        assert_eq!(r.props[0].fuse, ttl - 1);
        for (at, dir) in [((198., 130.), (0., -1.)), ((203., 140.), (-1., 0.))] {
            r.friendly(at.0, at.1, dir, Stats::default(), false, false, 0);
            r.shots.last_mut().unwrap().hostile = true;
        }
        wait(&mut r, 3);
        assert_eq!(r.shots.len(), 1);
        assert!((r.shots[0].y - 140.).abs() < 0.01);
        assert!(r.shots[0].x < 198.);
    }
}
