// SPDX-License-Identifier: GPL-3.0-only
//! Wave C: tools with distinct, observed conditions. No effects are granted
//! from merely selecting a profile or seeing a painted preview.
use super::*;
use crate::synergy::EventKind;
use MeleeId::*;

#[derive(Clone, Copy, Debug)]
pub struct WorkshopCue {
    pub id: MeleeId,
    pub here: (f32, f32),
    pub origin: (f32, f32),
    pub aim: (f32, f32),
    pub radius: f32,
    pub point: Option<(f32, f32)>,
    pub ready: bool,
}
#[derive(Clone, Copy, Debug)]
pub(super) struct Charge {
    pub(super) origin: (f32, f32),
    max_step_sq: f32,
    tagged: Option<usize>,
    pub(super) dodge_seen: bool,
}
impl Charge {
    pub(super) fn at(r: &Run) -> Self {
        Self {
            origin: (r.px, r.py),
            max_step_sq: 0.,
            tagged: None,
            dodge_seen: false,
        }
    }
    pub(super) fn track(&mut self, r: &Run) {
        self.dodge_seen |= r.dodge > 0;
        self.max_step_sq = self
            .max_step_sq
            .max(dist2(r.px - self.origin.0, r.py - self.origin.1));
    }
}
fn loc(r: &Run) -> (f32, f32) {
    (r.px, r.py)
}
fn pos(r: &Run, n: usize) -> (f32, f32) {
    (r.enemies[n].x, r.enemies[n].y)
}
fn d2(a: (f32, f32), b: (f32, f32)) -> f32 {
    dist2(a.0 - b.0, a.1 - b.1)
}
fn front(r: &Run, s: &Swing, p: (f32, f32), minimum: f32) -> bool {
    let spec = s.id.spec();
    inside(loc(r), s.aim, p, minimum, spec.outer, spec.cone)
        && line_clear(&r.layout.cover, loc(r), p)
}
fn target(r: &Run, s: &Swing, min: f32, filter: impl Fn(&Enemy) -> bool) -> Option<usize> {
    r.enemies
        .iter()
        .enumerate()
        .filter(|&(_, e)| e.hp > 0 && filter(e) && front(r, s, (e.x, e.y), min))
        .min_by(|(_, a), (_, b)| d2(loc(r), (a.x, a.y)).total_cmp(&d2(loc(r), (b.x, b.y))))
        .map(|(i, _)| i)
}
fn prop_target(r: &Run, s: &Swing) -> Option<usize> {
    r.props
        .iter()
        .enumerate()
        .filter(|(_, p)| {
            !p.spent
                && matches!(p.kind, arena_props::BARREL | arena_props::VALVE)
                && p.fuse == 0
                && front(r, s, (p.x, p.y), 0.)
        })
        .min_by(|(_, a), (_, b)| d2(loc(r), (a.x, a.y)).total_cmp(&d2(loc(r), (b.x, b.y))))
        .map(|(i, _)| i)
}
fn overlap_hit(r: &Run, s: &Swing, n: usize) -> bool {
    let q = pos(r, n);
    let radius = s.id.spec().outer;
    r.enemies[n].hp > 0
        && d2(loc(r), q) <= radius * radius
        && d2(s.workshop.origin, q) <= radius * radius
        && line_clear(&r.layout.cover, loc(r), q)
        && line_clear(&r.layout.cover, s.workshop.origin, q)
}
fn strike(r: &mut Run, s: &Swing, n: usize, power: i16, event: Option<EventKind>) -> bool {
    let hp = r.enemies[n].hp;
    r.damage(n, power);
    let connected = r.enemies[n].hp < hp;
    if connected {
        r.workshop_d_melee(n);
        r.workshop_e_melee(n);
    }
    if connected
        && r.enemies[n].hp > 0
        && let Some(stamp) = s.pair
        && let Some(event) = event
    {
        r.pair_event(stamp, event, Some(n));
    }
    connected
}
fn bolt_eligible(r: &Run, s: &Swing, bolt: &Shot) -> bool {
    let a = loc(r);
    let q = (bolt.x, bolt.y);
    bolt.hostile && (q.0 - a.0) * bolt.vx + (q.1 - a.1) * bolt.vy < 0. && front(r, s, q, 1.)
}
pub(super) fn cue(r: &Run, s: &Swing) -> Option<WorkshopCue> {
    let here = loc(r);
    let (point, ready) = match s.id {
        FerrulePin => (s.workshop.tagged.map(|n| pos(r, n)), true),
        BracketJaw => (
            target(r, s, 0., |e| e.windup > 0 && !guardian(e.kind)).map(|n| pos(r, n)),
            true,
        ),
        CableWinch => {
            let p = target(r, s, 19., |e| !guardian(e.kind)).map(|n| pos(r, n));
            (p, p.is_some())
        }
        SootSpreader => {
            let p = target(r, s, 0., |e| e.marked > 0).map(|n| pos(r, n));
            (p, p.is_some())
        }
        BaffleRake => (None, true),
        OrbitCutter => (None, d2(here, s.workshop.origin) >= 81.),
        BoilerBrake => (
            None,
            s.workshop.max_step_sq <= 16. && d2(here, s.workshop.origin) <= 16.,
        ),
        RivetDismantler => (
            prop_target(r, s).map(|n| (r.props[n].x, r.props[n].y)),
            true,
        ),
        _ => return None,
    };
    Some(WorkshopCue {
        id: s.id,
        here,
        origin: s.workshop.origin,
        aim: s.aim,
        radius: s.id.spec().outer,
        point,
        ready,
    })
}
pub(super) fn active(r: &mut Run, s: &mut Swing, elapsed: u8) -> bool {
    let Some(c) = cue(r, s) else { return false };
    if !c.ready {
        return true;
    }
    match s.id {
        FerrulePin => {
            if elapsed == 0 {
                if let Some(n) = target(r, s, 0., |_| true) {
                    if strike(r, s, n, 1, None) && r.enemies[n].hp > 0 {
                        s.workshop.tagged = Some(n);
                    }
                }
            } else if elapsed == 6
                && let Some(n) = s.workshop.tagged
                && r.enemies
                    .get(n)
                    .is_some_and(|e| e.hp > 0 && front(r, s, (e.x, e.y), 0.))
            {
                strike(r, s, n, 3, Some(EventKind::TempoHit));
            }
        }
        BracketJaw if elapsed == 0 => {
            if let Some(n) = target(r, s, 0., |e| e.windup > 0 && !guardian(e.kind))
                && strike(r, s, n, 2, None)
                && r.enemies[n].hp > 0
            {
                r.enemies[n].windup = 0;
                r.enemies[n].recovery = r.enemies[n].recovery.max(17);
                if let Some(stamp) = s.pair {
                    r.pair_event(stamp, EventKind::TempoHit, Some(n));
                }
            }
        }
        CableWinch if elapsed == 0 => {
            if let Some(n) = target(r, s, 19., |e| !guardian(e.kind)) {
                let prior = loc(r);
                let q = pos(r, n);
                let (dx, dy) = unit(q.0 - prior.0, q.1 - prior.1);
                for _ in 0..10 {
                    if d2(loc(r), q) <= 14. * 14. {
                        break;
                    }
                    move_body(
                        &r.layout.cover,
                        &mut r.px,
                        &mut r.py,
                        dx * 1.6,
                        dy * 1.6,
                        PLAYER_R,
                    );
                }
                if d2(loc(r), prior) > 36. && d2(loc(r), q) <= 41. * 41. {
                    strike(r, s, n, 2, Some(EventKind::LinkHit));
                }
            }
        }
        SootSpreader if elapsed == 0 => {
            if let Some(n) = target(r, s, 0., |e| e.marked > 0) {
                let q = pos(r, n);
                if strike(r, s, n, 2, Some(EventKind::LinkHit)) {
                    r.enemies[n].marked = 0;
                    let neighbors: Vec<_> = r
                        .enemies
                        .iter()
                        .enumerate()
                        .filter(|&(i, e)| {
                            i != n
                                && e.hp > 0
                                && d2(q, (e.x, e.y)) <= 17. * 17.
                                && line_clear(&r.layout.cover, q, (e.x, e.y))
                        })
                        .map(|(i, _)| i)
                        .take(4)
                        .collect();
                    r.effect(q.0, q.1, 17., 15, 5);
                    for i in neighbors {
                        strike(r, s, i, 2, None);
                    }
                }
            }
        }
        BaffleRake if elapsed == 0 => {
            let bolts: Vec<_> = r
                .shots
                .iter()
                .enumerate()
                .filter(|(_, b)| bolt_eligible(r, s, b))
                .map(|(i, b)| (i, d2(loc(r), (b.x, b.y))))
                .collect();
            let mut bolts = bolts;
            bolts.sort_by(|a, b| a.1.total_cmp(&b.1));
            for (i, _) in bolts.into_iter().take(3) {
                let b = &mut r.shots[i];
                b.speed *= 0.46;
                b.vx *= 0.46;
                b.vy *= 0.46;
            }
            if let Some(n) = target(r, s, 0., |_| true) {
                strike(r, s, n, 2, Some(EventKind::LinkHit));
            }
        }
        OrbitCutter if elapsed == 0 => {
            let hits: Vec<_> = (0..r.enemies.len())
                .filter(|&i| overlap_hit(r, s, i))
                .take(8)
                .collect();
            for n in hits {
                strike(r, s, n, 3, Some(EventKind::TempoHit));
            }
        }
        BoilerBrake if elapsed == 0 => {
            if let Some(n) = target(r, s, 0., |e| !guardian(e.kind)) {
                let p = pos(r, n);
                let (dx, dy) = unit(p.0 - c.here.0, p.1 - c.here.1);
                let e = &mut r.enemies[n];
                let radius = e.radius();
                for _ in 0..5 {
                    move_body(
                        &r.layout.cover,
                        &mut e.x,
                        &mut e.y,
                        dx * 2.,
                        dy * 2.,
                        radius,
                    );
                }
                let shifted = d2(pos(r, n), p) > 4.;
                strike(
                    r,
                    s,
                    n,
                    3,
                    Some(if shifted {
                        EventKind::Pushed
                    } else {
                        EventKind::Hit
                    }),
                );
            }
        }
        RivetDismantler if elapsed == 0 => {
            if let Some(n) = prop_target(r, s) {
                r.ignite_prop_from_tool(n);
            } else if let Some(n) = target(r, s, 0., |_| true) {
                strike(r, s, n, 2, Some(EventKind::LinkHit));
            }
        }
        _ => {}
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    fn enemy(x: f32, y: f32) -> Enemy {
        Enemy {
            x,
            y,
            kind: 0,
            hp: 40,
            max_hp: 40,
            windup: 0,
            recovery: 400,
            attack_dir: (0., 0.),
            marked: 0,
            cooldown: 400,
            lunge: 0,
        }
    }
    fn lab(id: MeleeId) -> Run {
        let mut r = Run::new();
        r.enter(1, 0);
        r.layout.cover.clear();
        r.props.clear();
        r.enemies = vec![enemy(330., 180.)];
        r.px = 180.;
        r.py = 125.;
        r.melee_loadout = Some(id);
        r.melee_active = true;
        r.auto_aim = false;
        r
    }
    fn begin(r: &mut Run) {
        r.step(Input {
            fire: true,
            ax: 1,
            ..Default::default()
        })
    }
    fn ticks(r: &mut Run, n: usize) {
        for _ in 0..n {
            r.step(Input::default())
        }
    }
    #[test]
    fn pin_late_damage_requires_same_target_still_in_reach() {
        let mut r = lab(FerrulePin);
        r.enemies.push(enemy(202., 125.));
        begin(&mut r);
        ticks(&mut r, 7);
        assert_eq!(r.enemies[1].hp, 39);
        ticks(&mut r, 6);
        assert_eq!(r.enemies[1].hp, 36);
        let mut r = lab(FerrulePin);
        r.enemies.push(enemy(202., 125.));
        r.enemies.push(enemy(205., 125.));
        begin(&mut r);
        ticks(&mut r, 7);
        r.enemies[1].x = 226.;
        ticks(&mut r, 6);
        assert_eq!((r.enemies[1].hp, r.enemies[2].hp), (39, 40));
    }
    #[test]
    fn jaw_reacts_only_to_visible_current_windup() {
        let mut r = lab(BracketJaw);
        let mut wind = enemy(203., 125.);
        wind.windup = 55;
        r.enemies.extend([enemy(196., 124.), wind]);
        begin(&mut r);
        ticks(&mut r, 9);
        assert_eq!(r.enemies[1].hp, 40);
        assert_eq!((r.enemies[2].hp, r.enemies[2].windup), (38, 0));
    }
    #[test]
    fn winch_moves_the_player_not_target_and_obeys_cover() {
        let mut r = lab(CableWinch);
        r.enemies.push(enemy(219., 125.));
        begin(&mut r);
        ticks(&mut r, 7);
        assert!(r.px > 192. && r.enemies[1].x == 219.);
        assert_eq!(r.enemies[1].hp, 38);
        let mut r = lab(CableWinch);
        r.enemies.push(enemy(219., 125.));
        r.layout.cover.push(Rect {
            x: 199,
            y: 109,
            w: 7,
            h: 30,
        });
        begin(&mut r);
        ticks(&mut r, 7);
        assert_eq!(r.px, 180.);
        assert_eq!(r.enemies[1].hp, 40);
    }
    #[test]
    fn soot_spends_a_real_mark_and_only_reaches_close_neighbors() {
        let mut r = lab(SootSpreader);
        let mut e = enemy(210., 125.);
        e.marked = 90;
        r.enemies.extend([e, enemy(217., 136.), enemy(233., 125.)]);
        begin(&mut r);
        ticks(&mut r, 12);
        assert_eq!(r.enemies[1].marked, 0);
        assert_eq!(
            [r.enemies[1].hp, r.enemies[2].hp, r.enemies[3].hp],
            [38, 38, 40]
        );
        let mut r = lab(SootSpreader);
        r.enemies.push(enemy(210., 125.));
        begin(&mut r);
        ticks(&mut r, 12);
        assert_eq!(r.enemies[1].hp, 40);
    }
    #[test]
    fn baffle_slows_no_more_than_three_hostiles_and_no_friendly() {
        let mut r = lab(BaffleRake);
        begin(&mut r);
        ticks(&mut r, 7);
        for y in [124., 125., 126., 127., 128.] {
            r.friendly(211., y, (-1., 0.), r.build.stats(), false, false, 0);
            let b = r.shots.last_mut().unwrap();
            b.hostile = y != 128.;
        }
        let speed = r.shots[0].speed;
        ticks(&mut r, 1);
        assert_eq!(r.shots.iter().filter(|p| p.speed < speed * 0.7).count(), 3);
        assert!(
            r.shots
                .iter()
                .filter(|p| !p.hostile)
                .all(|p| p.speed == speed)
        );
    }
    #[test]
    fn orbit_requires_reposition_and_intersection_of_two_actual_centers() {
        let mut r = lab(OrbitCutter);
        r.enemies.extend([enemy(192., 132.), enemy(179., 103.)]);
        begin(&mut r);
        for _ in 0..7 {
            r.step(Input {
                dy: 1,
                ..Default::default()
            });
        }
        ticks(&mut r, 6);
        assert_eq!([r.enemies[1].hp, r.enemies[2].hp], [37, 40]);
        let mut r = lab(OrbitCutter);
        r.enemies.push(enemy(192., 132.));
        begin(&mut r);
        ticks(&mut r, 13);
        assert_eq!(r.enemies[1].hp, 40);
    }
    #[test]
    fn boiler_needs_planted_feet_for_real_enemy_displacement() {
        let mut r = lab(BoilerBrake);
        r.enemies.push(enemy(197., 125.));
        begin(&mut r);
        ticks(&mut r, 12);
        assert!(r.enemies[1].x > 201.);
        assert_eq!(r.enemies[1].hp, 37);
        let mut r = lab(BoilerBrake);
        r.enemies.push(enemy(197., 125.));
        begin(&mut r);
        for _ in 0..3 {
            r.step(Input {
                dy: 1,
                ..Default::default()
            });
        }
        ticks(&mut r, 9);
        assert_eq!(r.enemies[1].hp, 40);
    }
    #[test]
    fn rivet_tool_lights_only_a_dormant_visible_game_prop() {
        let mut r = lab(RivetDismantler);
        r.props.extend([
            arena_props::Prop {
                x: 207.,
                y: 125.,
                kind: arena_props::BARREL,
                fuse: 0,
                spent: false,
            },
            arena_props::Prop {
                x: 203.,
                y: 122.,
                kind: arena_props::VENT,
                fuse: 0,
                spent: false,
            },
        ]);
        begin(&mut r);
        ticks(&mut r, 10);
        assert!(r.props[0].fuse > 0 && !r.props[0].spent);
        assert_eq!(r.props[1].fuse, 0);
        ticks(&mut r, 30);
        assert!(r.props[0].spent); // normal timed barrel subsystem, not an instant custom hit
    }
}
