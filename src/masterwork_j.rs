// SPDX-License-Identifier: GPL-3.0-only
//! Final workshop instruments use real gravity, missed attacks, paid spells and actual damage.
use super::*;
use crate::magic_catalog::Effect as Magic;
type Pt = (f32, f32);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Id {
    Sling,
    Ratchet,
    Lens,
    Sled,
}
impl Id {
    pub const ALL: [Self; 4] = [Self::Sling, Self::Ratchet, Self::Lens, Self::Sled];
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
        name: "ГРАВИТАЦИОННЫЙ ПЕРЕГИБ",
        desc: "ГОТОВАЯ ТЯГА ПОВОРАЧИВАЕТ СКОЛЬЖЕНИЕ (IX)",
        price: 18,
        depth: 18,
        proof: 58,
    },
    Spec {
        name: "СТЯЖКА ПРОМАХА",
        desc: "ПРОМАХ ВРАГА ЗАПИРАЕТ ЕГО КОРОТКИЙ ШАГ",
        price: 21,
        depth: 24,
        proof: 59,
    },
    Spec {
        name: "ПЕЧАТЬ ФОКУСА",
        desc: "МЕСТО ОДНОГО ОПЛАЧЕННОГО ЗАКЛИНАНИЯ",
        price: 25,
        depth: 30,
        proof: 60,
    },
    Spec {
        name: "САЛАЗКИ УДАРА",
        desc: "ПРИ ПОТЕРЕ ЗДОРОВЬЯ СЪЕДЬ ВЫБРАННЫМ БОКОМ",
        price: 28,
        depth: 36,
        proof: 61,
    },
];
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    Sling {
        at: Pt,
        axis: Pt,
        lease: u8,
        left: u8,
        used: bool,
    },
    Plate {
        at: Pt,
        lease: u8,
    },
    Catch {
        target: usize,
        at: Pt,
        lease: u8,
    },
    Lens {
        at: Pt,
        lease: u8,
    },
    Sled {
        axis: Pt,
        lease: u8,
    },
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
    pub(super) fn missed(&mut self, index: usize, at: Pt, hero: Pt, observable: bool) {
        let Some(Cue::Plate { at: plate, .. }) = self.cue else {
            return;
        };
        if observable && dist(at, plate) < 19. && (11. ..=37.).contains(&dist(at, hero)) {
            self.cue = Some(Cue::Catch {
                target: index,
                at,
                lease: 88,
            });
            self.cooldown = 132;
        }
    }
    pub(super) fn gravity(&mut self, p: Pt, pull: Pt) -> Pt {
        let Some(Cue::Sling {
            at,
            axis,
            lease,
            mut left,
            mut used,
        }) = self.cue
        else {
            return pull;
        };
        if dist(at, p) > 24. || pull.0.hypot(pull.1) < 0.08 {
            return pull;
        }
        if !used {
            left = 19;
            used = true;
            self.cooldown = 136;
        }
        if left == 0 {
            return pull;
        }
        let tangent = (-pull.1, pull.0);
        let sign = if axis.0 * tangent.0 + axis.1 * tangent.1 >= 0. {
            1.
        } else {
            -1.
        };
        left -= 1;
        self.cue = (left > 0).then_some(Cue::Sling {
            at,
            axis,
            lease,
            left,
            used,
        });
        (tangent.0 * sign, tangent.1 * sign)
    }
}
fn dist(a: Pt, b: Pt) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}
fn add(a: Pt, b: Pt, t: f32) -> Pt {
    (a.0 + b.0 * t, a.1 + b.1 * t)
}
pub(super) fn targeted(m: Magic) -> bool {
    matches!(
        m,
        Magic::Burst | Magic::Burn | Magic::Chill | Magic::Freeze | Magic::Mark | Magic::Pull
    )
}
impl Run {
    pub fn equip_workshop_j(&mut self, id: Option<Id>) {
        if self.workshop_j.selected != id {
            self.workshop_j = State {
                selected: id,
                ..State::default()
            };
        }
    }
    pub(super) fn workshop_j_enter(&mut self) {
        self.workshop_j.cue = None;
        self.workshop_j.cooldown = 0;
    }
    pub(super) fn workshop_j_step(&mut self, i: Input) {
        let j = &mut self.workshop_j;
        if j.selected.is_none() {
            return;
        }
        j.cooldown = j.cooldown.saturating_sub(1);
        j.cue = j.cue.and_then(|q| match q {
            Cue::Sling {
                at,
                axis,
                lease,
                left,
                used,
            } if lease > 1 => Some(Cue::Sling {
                at,
                axis,
                lease: lease - 1,
                left,
                used,
            }),
            Cue::Plate { at, lease } if lease > 1 => Some(Cue::Plate {
                at,
                lease: lease - 1,
            }),
            Cue::Catch { target, at, lease } if lease > 1 => Some(Cue::Catch {
                target,
                at,
                lease: lease - 1,
            }),
            Cue::Lens { at, lease } if lease > 1 => Some(Cue::Lens {
                at,
                lease: lease - 1,
            }),
            Cue::Sled { axis, lease } if lease > 1 => Some(Cue::Sled {
                axis,
                lease: lease - 1,
            }),
            _ => None,
        });
        if !i.forge || self.dodge > 0 || j.cooldown > 0 || j.cue.is_some() {
            return;
        }
        let here = (self.px, self.py);
        let axis = self.aim_manual;
        if axis == (0., 0.) {
            return;
        }
        let at = add(here, axis, 17.);
        let clear = !blocked(&self.layout.cover, at.0, at.1, 5.)
            && line_clear(&self.layout.cover, here, at);
        j.cue = match j.selected {
            Some(Id::Sling) => Some(Cue::Sling {
                at: here,
                axis,
                lease: 125,
                left: 0,
                used: false,
            }),
            Some(Id::Ratchet) if clear && !self.layout.boss => Some(Cue::Plate { at, lease: 135 }),
            Some(Id::Lens) if clear => Some(Cue::Lens { at, lease: 135 }),
            Some(Id::Sled) => Some(Cue::Sled { axis, lease: 95 }),
            _ => None,
        };
    }
    pub(super) fn workshop_j_tether_step(&mut self) {
        let Some(Cue::Catch { target, at, .. }) = self.workshop_j.cue else {
            return;
        };
        let Some(e) = self
            .enemies
            .get_mut(target)
            .filter(|e| e.hp > 0 && !guardian(e.kind))
        else {
            self.workshop_j.cue = None;
            return;
        };
        if dist((e.x, e.y), at) > 22. || !line_clear(&self.layout.cover, (e.x, e.y), at) {
            self.workshop_j.cue = None;
            return;
        }
        if dist((e.x, e.y), at) > 11. {
            let pull = unit(at.0 - e.x, at.1 - e.y);
            let radius = e.radius();
            move_body(
                &self.layout.cover,
                &mut e.x,
                &mut e.y,
                pull.0 * 2.2,
                pull.1 * 2.2,
                radius,
            );
        }
    }
    pub(super) fn workshop_j_spell(&mut self, fx: [Magic; 2]) -> Option<Pt> {
        let Some(Cue::Lens { at, .. }) = self.workshop_j.cue else {
            return None;
        };
        let here = (self.px, self.py);
        if !fx.into_iter().any(targeted)
            || dist(here, at) > 56.
            || blocked(&self.layout.cover, at.0, at.1, 3.)
            || !line_clear(&self.layout.cover, here, at)
        {
            return None;
        }
        self.workshop_j.cue = None;
        self.workshop_j.cooldown = 135;
        Some(at)
    }
    pub(super) fn workshop_j_damage(&mut self) {
        let Some(Cue::Sled { axis, .. }) = self.workshop_j.cue else {
            return;
        };
        if self.hp == 0 || self.mech.mounted() {
            return;
        }
        self.workshop_j.cue = None;
        self.workshop_j.cooldown = 135;
        for _ in 0..5 {
            let next = add((self.px, self.py), axis, 2.8);
            if self
                .enemies
                .iter()
                .any(|e| e.hp > 0 && dist(next, (e.x, e.y)) <= PLAYER_R + e.radius())
            {
                break;
            }
            move_body(
                &self.layout.cover,
                &mut self.px,
                &mut self.py,
                axis.0 * 2.8,
                axis.1 * 2.8,
                PLAYER_R,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
        r.resume_seeded(1, 0, 1, 116);
        r.layout.cover.clear();
        r.props.clear();
        r.hazards.clear();
        r.enemies = vec![foe(335., 185.)];
        (r.px, r.py) = (180., 125.);
        r.equip_workshop_j(Some(id));
        r
    }
    fn wait(r: &mut Run, n: usize) {
        for _ in 0..n {
            r.step(Input::default());
        }
    }
    fn f(r: &mut Run, ax: i8, ay: i8) {
        r.step(Input {
            forge: true,
            ax,
            ay,
            ..Input::default()
        });
    }
    #[test]
    fn paid_gravity_deflection_turns_real_existing_pull_without_hazard_duplication() {
        let mut r = ready(Id::Sling);
        r.difficulty = 9;
        r.hazards.push(arena_difficulty::Hazard {
            kind: arena_difficulty::PULL,
            x: 207.,
            y: 125.,
            radius: 35.,
            warn: 3,
            active: 42,
        });
        f(&mut r, 0, 1);
        wait(&mut r, 12);
        assert!(r.py > 130.);
        assert!(r.px < 182.);
        assert_eq!(r.hazards.len(), 1);
        wait(&mut r, 19);
        assert!(r.workshop_j.cue().is_none());
        assert!(r.px > 181.);
    }
    #[test]
    fn actual_melee_whiff_sets_limited_tether_without_resetting_attack_recovery() {
        let mut r = ready(Id::Ratchet);
        r.enemies.push(foe(207., 125.));
        r.enemies[1].recovery = 0;
        f(&mut r, 1, 0);
        for _ in 0..30 {
            if r.enemies[1].windup > 0 {
                break;
            }
            r.step(Input::default());
        }
        assert!(r.enemies[1].windup > 0);
        for _ in 0..8 {
            r.step(Input {
                dy: -1,
                ..Input::default()
            });
        }
        let hp = r.hp;
        for _ in 0..30 {
            if matches!(r.workshop_j.cue(), Some(Cue::Catch { .. })) {
                break;
            }
            r.step(Input::default());
        }
        let Some(Cue::Catch { target: 1, at, .. }) = r.workshop_j.cue() else {
            panic!("no genuine whiff record");
        };
        assert_eq!(r.hp, hp);
        assert!(r.enemies[1].recovery > 0);
        for _ in 0..30 {
            r.step(Input {
                dy: -1,
                ..Input::default()
            });
        }
        let e = &r.enemies[1];
        assert!(dist((e.x, e.y), at) < 13.);
    }
    #[test]
    fn physically_marked_focus_moves_one_paid_aoe_without_free_cast() {
        let mut r = ready(Id::Lens);
        let id = (0..150)
            .find(|&id| crate::magic_catalog::spell(id).is_some_and(|s| s.primary == Magic::Burst))
            .unwrap();
        r.set_spellbook([Some(id), None, None, None, None]);
        f(&mut r, 0, 1);
        let Some(Cue::Lens { at, .. }) = r.workshop_j.cue() else {
            panic!("focus not placed");
        };
        let real_cost = r.spell_cost(0).unwrap();
        let expected_cd = r.spell_max_cooldown(0).unwrap();
        let before = r.stamina;
        r.step(Input {
            ax: 1,
            spell: Some(0),
            ..Input::default()
        });
        assert!(r.workshop_j.cue().is_none());
        assert!(
            r.effects
                .iter()
                .any(|fx| (fx.x, fx.y) == at && fx.radius > 16.)
        );
        assert!((before - r.stamina - real_cost).abs() < 0.1);
        assert_eq!(r.spell_cooldown[0], expected_cd);
    }
    #[test]
    fn genuine_hp_loss_moves_the_body_without_reducing_incoming_damage() {
        let mut r = ready(Id::Sled);
        let h = r.hp;
        f(&mut r, 0, 1);
        wait(&mut r, 3);
        assert!(r.workshop_j.cue().is_some());
        r.friendly(186., 125., (-1., 0.), Stats::default(), false, false, 0);
        r.shots.last_mut().unwrap().hostile = true;
        wait(&mut r, 3);
        assert_eq!(h - r.hp, arena_difficulty::hit_damage(r.difficulty));
        assert!(r.py > 135.);
        assert!(r.workshop_j.cue().is_none());
    }
}
