// SPDX-License-Identifier: GPL-3.0-only
//! Tension and sight manipulation. No phantom body/shot receipts.
use super::*;
type Pt = (f32, f32);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Id {
    Weight,
    Smoke,
    Brake,
    Skid,
}
impl Id {
    pub const ALL: [Self; 4] = [Self::Weight, Self::Smoke, Self::Brake, Self::Skid];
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
        name: "ПРОТИВОВЕС",
        desc: "ДВА ВРАГА: ХОД ОДНОГО ТЯНЕТ ВТОРОГО",
        price: 18,
        depth: 18,
        proof: 50,
    },
    Spec {
        name: "ДЫМОВАЯ ЛЕНТА",
        desc: "ДВЕ ОПОРЫ ЗАКРЫВАЮТ ПРИЦЕЛ, НЕ ХОД",
        price: 21,
        depth: 24,
        proof: 51,
    },
    Spec {
        name: "ЗАМКОВАЯ ПЕДАЛЬ",
        desc: "СТОЙ НА ПЕДАЛИ: ФИТИЛЬ НЕНАДОЛГО СТОИТ",
        price: 25,
        depth: 30,
        proof: 52,
    },
    Spec {
        name: "НАПРАВЛЯЮЩАЯ СТРУЖКИ",
        desc: "ПУЛЯ О ПЛИТУ ПУСКАЕТ ПОЛОСУ СКОЛЬЖЕНИЯ",
        price: 28,
        depth: 36,
        proof: 53,
    },
];
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    Load {
        a: usize,
        b: usize,
        from: Pt,
        lease: u8,
    },
    SmokeStart {
        at: Pt,
        lease: u8,
    },
    SmokeLine {
        a: Pt,
        b: Pt,
        lease: u8,
    },
    Brake {
        barrel: usize,
        pad: Pt,
        lease: u8,
        budget: u8,
    },
    SkidArm {
        wall: Rect,
        at: Pt,
        tangent: Pt,
        lease: u8,
    },
    Skid {
        at: Pt,
        tangent: Pt,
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
    pub(super) fn occludes(&self, a: Pt, b: Pt) -> bool {
        matches!(self.cue,Some(Cue::SmokeLine{a:p,b:q,..}) if segment_cross(a,b,p,q))
    }
}
fn d(a: Pt, b: Pt) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}
fn off(a: Pt, b: Pt, t: f32) -> Pt {
    (a.0 + b.0 * t, a.1 + b.1 * t)
}
fn v(a: Pt, b: Pt) -> Pt {
    (a.0 - b.0, a.1 - b.1)
}
fn cross(a: Pt, b: Pt) -> f32 {
    a.0 * b.1 - a.1 * b.0
}
fn segment_cross(a: Pt, b: Pt, p: Pt, q: Pt) -> bool {
    let x = v(b, a);
    let y = v(q, p);
    let divisor = cross(x, y);
    if divisor.abs() < 0.001 {
        return false;
    }
    let s = v(p, a);
    let l = cross(s, y) / divisor;
    let r = cross(s, x) / divisor;
    (0. ..=1.).contains(&l) && (0. ..=1.).contains(&r)
}
fn toward_slab(cover: &[Rect], a: Pt, axis: Pt) -> Option<(Rect, Pt, Pt)> {
    for n in 6..=37 {
        let at = off(a, axis, n as f32);
        if let Some(w) = cover
            .iter()
            .copied()
            .find(|&w| inside_cover(&[w], at.0, at.1, 0.))
        {
            let tangent = if axis.0.abs() >= axis.1.abs() {
                (0., 1.)
            } else {
                (1., 0.)
            };
            return Some((w, off(a, axis, (n - 3) as f32), tangent));
        }
    }
    None
}
impl Run {
    pub fn equip_workshop_h(&mut self, id: Option<Id>) {
        if self.workshop_h.selected != id {
            self.workshop_h = State {
                selected: id,
                ..State::default()
            };
        }
    }
    pub(super) fn workshop_h_enter(&mut self) {
        self.workshop_h.cue = None;
        self.workshop_h.cooldown = 0;
    }
    pub(super) fn workshop_h_step(&mut self, i: Input) -> bool {
        let h = &mut self.workshop_h;
        if h.selected.is_none() {
            return false;
        }
        h.cooldown = h.cooldown.saturating_sub(1);
        h.cue = h.cue.and_then(|q| match q {
            Cue::Load { a, b, from, lease } if lease > 1 => Some(Cue::Load {
                a,
                b,
                from,
                lease: lease - 1,
            }),
            Cue::SmokeStart { at, lease } if lease > 1 => Some(Cue::SmokeStart {
                at,
                lease: lease - 1,
            }),
            Cue::SmokeLine { a, b, lease } if lease > 1 => Some(Cue::SmokeLine {
                a,
                b,
                lease: lease - 1,
            }),
            Cue::Brake {
                barrel,
                pad,
                lease,
                budget,
            } if lease > 1 => Some(Cue::Brake {
                barrel,
                pad,
                lease: lease - 1,
                budget,
            }),
            Cue::SkidArm {
                wall,
                at,
                tangent,
                lease,
            } if lease > 1 => Some(Cue::SkidArm {
                wall,
                at,
                tangent,
                lease: lease - 1,
            }),
            Cue::Skid { at, tangent, lease } if lease > 1 => Some(Cue::Skid {
                at,
                tangent,
                lease: lease - 1,
            }),
            _ => None,
        });
        if !i.forge || h.cooldown != 0 || self.dodge > 0 {
            return false;
        }
        let here = (self.px, self.py);
        let pointing = unit(f32::from(i.ax.signum()), f32::from(i.ay.signum()));
        let axis = if pointing == (0., 0.) {
            self.aim_manual
        } else {
            pointing
        };
        let dst = off(here, axis, 17.);
        let valid = || {
            !blocked(&self.layout.cover, dst.0, dst.1, 5.)
                && line_clear(&self.layout.cover, here, dst)
        };
        let result = match (h.selected, h.cue) {
            (Some(Id::Weight), None) => {
                let mut goals: Vec<_> = self
                    .enemies
                    .iter()
                    .enumerate()
                    .filter(|(_, e)| {
                        e.hp > 0
                            && !guardian(e.kind)
                            && d(dst, (e.x, e.y)) < 56.
                            && line_clear(&self.layout.cover, here, (e.x, e.y))
                    })
                    .collect();
                goals.sort_by(|(_, a), (_, b)| d(dst, (a.x, a.y)).total_cmp(&d(dst, (b.x, b.y))));
                goals
                    .first()
                    .zip(goals.get(1))
                    .filter(|((_, a), (_, b))| {
                        (14. ..=78.).contains(&d((a.x, a.y), (b.x, b.y)))
                            && line_clear(&self.layout.cover, (a.x, a.y), (b.x, b.y))
                    })
                    .map(|((a, src), (b, _))| Cue::Load {
                        a: *a,
                        b: *b,
                        from: (src.x, src.y),
                        lease: 110,
                    })
            }
            (Some(Id::Smoke), None) if valid() => Some(Cue::SmokeStart {
                at: dst,
                lease: 145,
            }),
            (Some(Id::Smoke), Some(Cue::SmokeStart { at: a, .. }))
                if valid()
                    && (24. ..=83.).contains(&d(a, dst))
                    && line_clear(&self.layout.cover, a, dst) =>
            {
                Some(Cue::SmokeLine {
                    a,
                    b: dst,
                    lease: 110,
                })
            }
            (Some(Id::Brake), None) => self
                .props
                .iter()
                .enumerate()
                .filter(|(_, p)| {
                    p.kind == arena_props::BARREL
                        && p.fuse > 1
                        && !p.spent
                        && d(here, (p.x, p.y)) < 30.
                        && line_clear(&self.layout.cover, here, (p.x, p.y))
                })
                .min_by(|(_, a), (_, b)| d(here, (a.x, a.y)).total_cmp(&d(here, (b.x, b.y))))
                .map(|(barrel, _)| Cue::Brake {
                    barrel,
                    pad: here,
                    lease: 90,
                    budget: 27,
                }),
            (Some(Id::Skid), None) => {
                toward_slab(&self.layout.cover, here, axis).map(|(wall, at, tangent)| {
                    Cue::SkidArm {
                        wall,
                        at,
                        tangent,
                        lease: 115,
                    }
                })
            }
            _ => None,
        };
        if let Some(cue) = result {
            h.cue = Some(cue);
            true
        } else {
            false
        }
    }
    pub(super) fn workshop_h_visible(&self, a: Pt, b: Pt) -> bool {
        line_clear(&self.layout.cover, a, b) && !self.workshop_h.occludes(a, b)
    }
    pub(super) fn workshop_h_brake(&mut self) -> Option<usize> {
        let h = &mut self.workshop_h;
        if let Some(Cue::Brake {
            barrel,
            pad,
            lease,
            budget,
        }) = h.cue
        {
            if self
                .props
                .get(barrel)
                .is_none_or(|p| p.spent || p.fuse == 0 || p.kind != arena_props::BARREL)
            {
                h.cue = None;
                return None;
            }
            if self.dodge == 0 && d((self.px, self.py), pad) < 5.5 && budget > 0 {
                if budget == 1 {
                    h.cue = None;
                    h.cooldown = 115;
                } else {
                    h.cue = Some(Cue::Brake {
                        barrel,
                        pad,
                        lease,
                        budget: budget - 1,
                    });
                }
                return Some(barrel);
            }
        }
        None
    }
    pub(super) fn workshop_h_watch(&self) -> Vec<Pt> {
        if matches!(
            self.workshop_h.cue,
            Some(Cue::Load { .. } | Cue::Skid { .. })
        ) {
            self.enemies.iter().map(|e| (e.x, e.y)).collect()
        } else {
            Vec::new()
        }
    }
    pub(super) fn workshop_h_after_enemy(&mut self, old: &[Pt]) {
        if old.is_empty() {
            return;
        }
        match self.workshop_h.cue {
            Some(Cue::Load { a, b, from, .. }) => {
                let Some(e) = self
                    .enemies
                    .get(a)
                    .filter(|e| e.hp > 0 && !guardian(e.kind))
                else {
                    self.workshop_h.cue = None;
                    return;
                };
                let at = (e.x, e.y);
                let old = old.get(a).copied().unwrap_or(at);
                if d(at, from) < 10. || d(at, old) <= 0.08 {
                    return;
                }
                let Some(peer) = self
                    .enemies
                    .get_mut(b)
                    .filter(|e| e.hp > 0 && !guardian(e.kind))
                else {
                    self.workshop_h.cue = None;
                    return;
                };
                if d(at, (peer.x, peer.y)) > 88.
                    || !line_clear(&self.layout.cover, at, (peer.x, peer.y))
                {
                    self.workshop_h.cue = None;
                    return;
                }
                let u = unit(from.0 - at.0, from.1 - at.1);
                let rad = peer.radius();
                for _ in 0..4 {
                    move_body(
                        &self.layout.cover,
                        &mut peer.x,
                        &mut peer.y,
                        u.0 * 2.4,
                        u.1 * 2.4,
                        rad,
                    );
                }
                self.workshop_h.cue = None;
                self.workshop_h.cooldown = 120;
            }
            Some(Cue::Skid { at, tangent, .. }) => {
                let Some((n, e)) = self.enemies.iter_mut().enumerate().find(|(n, e)| {
                    e.hp > 0
                        && !guardian(e.kind)
                        && d(at, (e.x, e.y)) < 12.
                        && old.get(*n).is_some_and(|&prev| d(prev, (e.x, e.y)) > 0.12)
                }) else {
                    return;
                };
                let v = v((e.x, e.y), old[n]);
                let dir = if v.0 * tangent.0 + v.1 * tangent.1 >= 0. {
                    1.
                } else {
                    -1.
                };
                let rad = e.radius();
                for _ in 0..5 {
                    move_body(
                        &self.layout.cover,
                        &mut e.x,
                        &mut e.y,
                        tangent.0 * dir * 2.1,
                        tangent.1 * dir * 2.1,
                        rad,
                    );
                }
                self.workshop_h.cue = None;
                self.workshop_h.cooldown = 112;
            }
            _ => {}
        }
    }
    pub(super) fn workshop_h_wall(&mut self, p: &Shot, next: Pt) {
        if p.hostile || p.ghost || !p.master_e.primary {
            return;
        }
        let Some(Cue::SkidArm {
            wall, at, tangent, ..
        }) = self.workshop_h.cue
        else {
            return;
        };
        if d(at, (p.x, p.y)) > 12. || !self.layout.cover.contains(&wall) {
            return;
        }
        let delta = v(next, (p.x, p.y));
        if !(1..=10).any(|i| {
            let q = off((p.x, p.y), delta, i as f32 / 10.);
            inside_cover(&[wall], q.0, q.1, 0.)
        }) {
            return;
        }
        let here = (p.x, p.y);
        let direction = unit(-delta.0, -delta.1);
        let patch = off(here, direction, 6.);
        if blocked(&self.layout.cover, patch.0, patch.1, 4.) {
            return;
        }
        self.workshop_h.cue = Some(Cue::Skid {
            at: patch,
            tangent,
            lease: 105,
        });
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
        r.resume_seeded(1, 0, 1, 93);
        r.layout.cover.clear();
        r.props.clear();
        r.enemies = vec![foe(0, 335., 186.)];
        (r.px, r.py) = (180., 125.);
        r.equip_workshop_h(Some(id));
        r
    }
    fn step(r: &mut Run, n: usize) {
        for _ in 0..n {
            r.step(Input::default());
        }
    }
    fn f(r: &mut Run) {
        r.step(Input {
            forge: true,
            ax: 1,
            ..Input::default()
        });
    }
    fn fire(r: &mut Run) {
        r.step(Input {
            fire: true,
            ax: 1,
            ..Input::default()
        });
    }
    #[test]
    fn real_a_motion_pulls_exactly_one_peer_before_consuming_counterweight() {
        let mut r = ready(Id::Weight);
        r.enemies.extend([foe(0, 215., 116.), foe(0, 226., 142.)]);
        r.enemies[1].recovery = 0;
        f(&mut r);
        assert!(matches!(
            r.workshop_h.cue(),
            Some(Cue::Load { a: 1, b: 2, .. })
        ));
        step(&mut r, 27);
        assert!(r.enemies[1].x < 205.);
        assert!(r.enemies[2].x > 231.);
        assert_eq!(r.enemies[2].hp, 42);
        let x = r.enemies[2].x;
        step(&mut r, 8);
        assert_eq!(r.enemies[2].x, x);
    }
    #[test]
    fn two_smoke_posts_hide_new_aim_but_never_eat_a_real_projectile() {
        let mut r = ready(Id::Smoke);
        f(&mut r);
        for _ in 0..17 {
            r.step(Input {
                dy: 1,
                ..Input::default()
            });
        }
        f(&mut r);
        assert!(matches!(r.workshop_h.cue(), Some(Cue::SmokeLine { .. })));
        for _ in 0..8 {
            r.step(Input {
                dy: -1,
                ..Input::default()
            });
        }
        r.enemies.push(foe(1, 231., r.py));
        r.enemies[1].recovery = 0;
        assert!(r.assist_distance(1, 90.).is_none());
        step(&mut r, 3);
        assert_eq!(r.enemies[1].windup, 0);
        fire(&mut r);
        step(&mut r, 15);
        assert!(r.enemies[1].hp < 42);
    }
    #[test]
    fn brake_holds_one_true_live_fuse_only_while_standing_on_the_pad() {
        let mut r = ready(Id::Brake);
        r.props.push(arena_props::Prop {
            kind: arena_props::BARREL,
            x: 202.,
            y: 125.,
            fuse: 0,
            spent: false,
        });
        fire(&mut r);
        step(&mut r, 6);
        let ttl = r.props[0].fuse;
        assert!(ttl > 10);
        f(&mut r);
        step(&mut r, 7);
        assert_eq!(r.props[0].fuse, ttl);
        for _ in 0..6 {
            r.step(Input {
                dy: 1,
                ..Input::default()
            });
        }
        assert!(r.props[0].fuse < ttl);
        for _ in 0..45 {
            r.step(Input::default());
        }
        assert!(r.props[0].spent);
    }
    #[test]
    fn actual_wall_hit_creates_single_sliding_patch_for_a_moving_enemy() {
        let mut r = ready(Id::Skid);
        r.layout.cover.push(Rect {
            x: 212,
            y: 108,
            w: 17,
            h: 34,
        });
        f(&mut r);
        assert!(matches!(r.workshop_h.cue(), Some(Cue::SkidArm { .. })));
        fire(&mut r);
        step(&mut r, 8);
        let Some(Cue::Skid { at, .. }) = r.workshop_h.cue() else {
            panic!("real impact did not arm skid");
        };
        r.enemies.push(foe(0, at.0, at.1 + 6.));
        r.enemies[1].recovery = 0;
        let y = r.enemies[1].y;
        step(&mut r, 2);
        assert!(r.enemies[1].y < y - 7.);
        assert!(r.workshop_h.cue().is_none());
        assert_eq!(r.enemies[1].hp, 42);
    }
}
