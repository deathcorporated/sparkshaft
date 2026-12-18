// SPDX-License-Identifier: GPL-3.0-only
//! The Rudochod is an expedition vehicle, never part of persistent hero stats.
use super::*;

pub const MAX_ARMOR: u8 = 7;
pub const WAVE_COOLDOWN: u16 = 90;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Mech {
    Available,
    Parked {
        depth: usize,
        x: f32,
        y: f32,
        armor: u8,
    },
    Mounted {
        armor: u8,
    },
    #[default]
    Spent,
}

impl Mech {
    pub fn mounted(self) -> bool {
        matches!(self, Self::Mounted { .. })
    }
    pub fn armor(self) -> u8 {
        match self {
            Self::Parked { armor, .. } | Self::Mounted { armor } => armor,
            _ => 0,
        }
    }
    pub fn parked_at(self) -> Option<(f32, f32)> {
        match self {
            Self::Parked { x, y, .. } => Some((x, y)),
            _ => None,
        }
    }
    fn soak(&mut self, damage: u8) -> bool {
        let Self::Mounted { armor } = *self else {
            return false;
        };
        let armor = armor.saturating_sub(damage);
        *self = if armor == 0 {
            Self::Spent
        } else {
            Self::Mounted { armor }
        };
        true
    }
}

impl Run {
    pub fn mech_checkpoint(&self) -> String {
        match self.mech {
            Mech::Available => "a".into(),
            Mech::Spent => "s".into(),
            Mech::Mounted { armor } => format!("m,{armor}"),
            Mech::Parked { depth, x, y, armor } => format!("p,{depth},{x},{y},{armor}"),
        }
    }
    pub fn restore_mech_checkpoint(&mut self, encoded: &str) -> bool {
        let fields: Vec<_> = encoded.split(',').take(6).collect();
        let hp = |raw: &str| {
            raw.parse::<u8>()
                .ok()
                .filter(|hp| (1..=MAX_ARMOR).contains(hp))
        };
        let state = match &fields[..] {
            ["a"] => Some(Mech::Available),
            ["s"] => Some(Mech::Spent),
            ["m", armor] => hp(armor).map(|armor| Mech::Mounted { armor }),
            ["p", depth, x, y, armor] => (|| {
                let (depth, x, y) = (
                    depth.parse().ok()?,
                    x.parse::<f32>().ok()?,
                    y.parse::<f32>().ok()?,
                );
                let armor = hp(armor)?;
                (depth == self.earned_depth()
                    && x.is_finite()
                    && y.is_finite()
                    && !blocked(&self.layout.cover, x, y, PLAYER_R))
                .then_some(Mech::Parked { depth, x, y, armor })
            })(),
            _ => None,
        };
        if let Some(state) = state {
            self.mech = state;
            true
        } else {
            false
        }
    }

    pub(super) fn mech_offer(&mut self) {
        if self.mech != Mech::Available
            || self.run_seed == 0
            || self.endless_floor > 0
            || self.layout.rest
            || self.special_room != 0
        {
            return;
        }
        for (dx, dy) in [(26., 0.), (-26., 0.), (0., -26.), (0., 26.), (0., 0.)] {
            let (x, y) = (self.px + dx, self.py + dy);
            if !blocked(&self.layout.cover, x, y, PLAYER_R)
                && line_clear(&self.layout.cover, (self.px, self.py), (x, y))
                && self
                    .props
                    .iter()
                    .all(|p| dist2(p.x - x, p.y - y) > 16. * 16.)
            {
                self.mech = Mech::Parked {
                    depth: self.earned_depth(),
                    x,
                    y,
                    armor: MAX_ARMOR,
                };
                return;
            }
        }
    }
    pub fn mech_interaction_available(&self) -> bool {
        self.mode == Mode::Fork
            && !self.bench_ui
            && match self.mech {
                Mech::Mounted { .. } => true,
                Mech::Parked { x, y, .. } => {
                    dist2(x - self.px, y - self.py) <= 29. * 29.
                        && line_clear(&self.layout.cover, (self.px, self.py), (x, y))
                }
                _ => false,
            }
    }

    pub(super) fn mech_interact(&mut self) -> bool {
        if !self.mech_interaction_available() {
            return false;
        }
        match self.mech {
            Mech::Parked { x, y, armor, .. }
                if dist2(x - self.px, y - self.py) <= 29. * 29.
                    && line_clear(&self.layout.cover, (self.px, self.py), (x, y)) =>
            {
                self.mech = Mech::Mounted { armor };
            }
            Mech::Mounted { armor } => {
                self.mech = Mech::Parked {
                    depth: self.earned_depth(),
                    x: self.px,
                    y: self.py,
                    armor,
                };
            }
            _ => return false,
        }
        self.effect(self.px, self.py, 17., 20, 5);
        true
    }
    pub(super) fn mech_wave(&mut self) {
        let origin = (self.px, self.py);
        self.mech_wave_cd = WAVE_COOLDOWN;
        self.stamina -= 32.;
        self.stamina_delay = self.stamina_delay.max(38);
        self.area(origin.0, origin.1, 43., 2, None);
        self.tech_mech_wave_paid();
        let before = self.shots.len();
        self.shots.retain(|s| {
            !s.hostile
                || dist2(s.x - origin.0, s.y - origin.1) >= 43. * 43.
                || !line_clear(&self.layout.cover, origin, (s.x, s.y))
        });
        if self.shots.len() != before {
            self.effect(origin.0, origin.1, 43., 20, 5);
        }
    }

    pub(super) fn mech_hurt(&mut self, damage: u8) -> bool {
        if !self.mech.soak(damage) {
            return false;
        }
        let broken = self.mech == Mech::Spent;
        self.invuln = if broken { 60 } else { 42 };
        self.effect(
            self.px,
            self.py,
            if broken { 26. } else { 15. },
            24,
            if broken { 4 } else { 5 },
        );
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn won_first_room() -> Run {
        let mut run = Run::new();
        run.run_seed = 1;
        run.mech = Mech::Available;
        run.enter(0, 0);
        assert_eq!(run.mode, Mode::Fight);
        assert_eq!(run.mech, Mech::Available);
        for e in &mut run.enemies {
            e.hp = 0;
        }
        run.step(Input::default());
        if run.mode == Mode::Reward {
            run.step(Input {
                confirm: true,
                ..Input::default()
            });
        }
        assert_eq!(run.mode, Mode::Fork);
        assert!(run.mech.parked_at().is_some());
        run
    }

    #[test]
    fn winning_then_g_mounts_once_and_keeps_real_aim_and_weapon() {
        let mut run = won_first_room();
        run.step(Input {
            mech: true,
            ..Input::default()
        });
        assert!(run.mech.mounted());
        run.enter(1, 0);
        let before = run.attack_count;
        run.step(Input {
            ax: 1,
            fire: true,
            dodge: true,
            ..Input::default()
        });
        assert_eq!(run.attack_count, before + 1);
        assert_eq!(run.aim, (1., 0.));
        assert_eq!(run.dodge, 0);
        assert!(run.mech.mounted());
        run.mode = Mode::Fork;
        run.step(Input {
            mech: true,
            ..Input::default()
        });
        assert!(run.mech.parked_at().is_some());
        run.enter(2, 0);
        run.mech_offer();
        assert_eq!(run.mech, Mech::Spent);
    }

    #[test]
    fn armor_never_leaks_into_hero_hp_and_does_not_refresh_on_entry() {
        let mut run = won_first_room();
        run.step(Input {
            mech: true,
            ..Input::default()
        });
        let (hp, max_hp) = (run.hp, run.max_hp());
        run.hero_guard_ready = false;
        run.hurt();
        assert_eq!(run.mech.armor(), MAX_ARMOR - 1);
        run.enter(1, 0);
        assert_eq!(run.mech.armor(), MAX_ARMOR - 1);
        while run.mech.mounted() {
            run.invuln = 0;
            run.hero_guard_ready = false;
            run.hurt();
        }
        assert_eq!(run.mech, Mech::Spent);
        assert_eq!((run.hp, run.max_hp()), (hp, max_hp));
        run.invuln = 0;
        run.hurt();
        assert_eq!(run.hp, hp - 1);
    }

    #[test]
    fn mounted_space_creates_a_wave_instead_of_dodge_and_respects_recovery() {
        let mut run = won_first_room();
        run.step(Input {
            mech: true,
            ..Input::default()
        });
        run.enter(1, 0);
        run.layout.cover.clear();
        run.enemies.truncate(1);
        run.enemies[0].hp = 40;
        run.enemies[0].x = run.px + 22.;
        run.enemies[0].y = run.py;
        let space = Input {
            dodge: true,
            ..Input::default()
        };
        run.step(space);
        assert_eq!(run.enemies[0].hp, 38);
        assert_eq!(run.dodge, 0);
        assert_eq!(run.mech_wave_cd, 90);
        assert_eq!(run.stamina, 68.);
        run.step(space);
        assert_eq!(run.mech_wave_cd, 89);
        assert_eq!(run.enemies[0].hp, 38);
    }

    #[test]
    fn checkpoint_roundtrip_preserves_armor_and_rejects_bad_numbers() {
        let run = won_first_room();
        let parked = run.mech_checkpoint();
        let mut restored = Run::new();
        restored.run_seed = run.run_seed;
        restored.enter(0, 0);
        assert!(restored.restore_mech_checkpoint(&parked));
        assert_eq!(restored.mech, run.mech);
        assert!(restored.restore_mech_checkpoint("m,2"));
        assert_eq!(restored.mech.armor(), 2);
        for bad in ["m,0", "m,8", "p,1,NaN,170,1", "p,2,192,180,1", "a,extra"] {
            assert!(!restored.restore_mech_checkpoint(bad));
            assert_eq!(restored.mech_checkpoint(), "m,2");
        }
    }
}
