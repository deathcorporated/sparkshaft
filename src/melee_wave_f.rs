// SPDX-License-Identifier: GPL-3.0-only
//! The sixth page can place one clockwork device. It is owned by the combat
//! Run, advances only during Fight and is cleared by the normal room reset.
use super::*;
use crate::synergy::EventKind;
use MeleeId::*;
#[path = "melee_wave_g.rs"]
mod melee_wave_g;
use melee_wave_g::Watch;

type Point = (f32, f32);
const MAX_TRACK: usize = 48;
#[derive(Clone, Copy, Debug)]
pub struct FieldView {
    pub id: MeleeId,
    pub at: Point,
    pub dir: Point,
    pub age: u16,
    pub ttl: u16,
    pub radius: f32,
}
#[derive(Debug)]
pub(super) struct Fixture {
    view: FieldView,
    old: [Option<Point>; MAX_TRACK],
    preceding_guard: [bool; MAX_TRACK],
    left: bool,
    done: bool,
    stamp: Option<super::weapon_profiles::Stamp>,
    watcher: Option<Watch>,
}
fn p(r: &Run) -> Point {
    (r.px, r.py)
}
fn q(r: &Run, i: usize) -> Point {
    (r.enemies[i].x, r.enemies[i].y)
}
fn d(a: Point, b: Point) -> f32 {
    dist2(a.0 - b.0, a.1 - b.1)
}
fn add(a: Point, b: Point, f: f32) -> Point {
    (a.0 + b.0 * f, a.1 + b.1 * f)
}
fn sub(a: Point, b: Point) -> Point {
    (a.0 - b.0, a.1 - b.1)
}
fn dot(a: Point, b: Point) -> f32 {
    a.0 * b.0 + a.1 * b.1
}
fn cross(a: Point, b: Point) -> f32 {
    a.0 * b.1 - a.1 * b.0
}
fn stats() -> Stats {
    Build::default().stats()
}
fn can_place(r: &Run, origin: Point, at: Point) -> bool {
    !blocked(&r.layout.cover, at.0, at.1, 2.) && line_clear(&r.layout.cover, origin, at)
}
fn live(r: &Run, n: usize, origin: Point, radius: f32) -> bool {
    let e = &r.enemies[n];
    e.hp > 0
        && d(origin, (e.x, e.y)) <= radius * radius
        && line_clear(&r.layout.cover, origin, (e.x, e.y))
}
fn is_fixture(id: MeleeId) -> bool {
    (40..=63).contains(&(id as u16))
}
fn opts(id: MeleeId) -> (f32, u16, f32) {
    match id {
        TripwireFork => (17., 92, 20.),
        RivetDrum => (13., 25, 26.),
        FluxVaner => (17., 60, 16.),
        ReturnReel => (0., 112, 66.),
        FootCounter => (0., 105, 17.),
        GuardianMeter => (10., 112, 34.),
        ShotLens => (16., 85, 11.),
        VoltmeterSeal => (14., 90, 14.),
        _ => melee_wave_g::opts(id),
    }
}
pub(super) fn cue(r: &Run, s: &Swing) -> Option<WorkshopCue> {
    if !is_fixture(s.id) {
        return None;
    }
    let (offset, _, radius) = opts(s.id);
    let at = add(p(r), s.aim, offset);
    Some(WorkshopCue {
        id: s.id,
        here: p(r),
        origin: at,
        aim: s.aim,
        radius,
        point: Some(at),
        ready: can_place(r, p(r), at),
    })
}
fn hit(
    r: &mut Run,
    stamp: Option<super::weapon_profiles::Stamp>,
    n: usize,
    amount: i16,
    kind: EventKind,
) -> bool {
    let before = r.enemies[n].hp;
    r.damage(n, amount);
    let landed = r.enemies[n].hp < before;
    if landed
        && r.enemies[n].hp > 0
        && let Some(stamp) = stamp
    {
        r.pair_event(stamp, kind, Some(n));
    }
    landed
}
pub(super) fn active(r: &mut Run, s: &mut Swing, t: u8) -> bool {
    let Some(plan) = cue(r, s) else { return false };
    if !plan.ready || t != 0 {
        return true;
    }
    let (_, ttl, radius) = opts(s.id);
    let mut f = Fixture {
        view: FieldView {
            id: s.id,
            at: plan.origin,
            dir: s.aim,
            age: 0,
            ttl,
            radius,
        },
        old: [None; MAX_TRACK],
        preceding_guard: [false; MAX_TRACK],
        left: false,
        done: false,
        stamp: s.pair,
        watcher: Watch::observe(r, s.id, plan.origin, radius),
    };
    // A pressure plate can't trigger on someone already standing on its wire;
    // timed attacks look for a real transition starting with this exact frame.
    for (i, e) in r.enemies.iter().take(MAX_TRACK).enumerate() {
        if e.hp > 0 {
            f.old[i] = Some((e.x, e.y));
            f.preceding_guard[i] = guardian(e.kind) && e.windup > 0;
        }
    }
    if matches!(s.id, ReturnReel | FootCounter | ShotLens) {
        // A small honest placement strike allows these utility tools to be
        // used as a partner. The later utility does not count as a second hit.
        if let Some(i) = r
            .enemies
            .iter()
            .enumerate()
            .find(|(_, e)| {
                e.hp > 0
                    && inside(p(r), s.aim, (e.x, e.y), 1., 18., 0.72)
                    && line_clear(&r.layout.cover, p(r), (e.x, e.y))
            })
            .map(|(i, _)| i)
        {
            if hit(r, s.pair, i, 1, EventKind::LinkHit) && r.enemies[i].hp > 0 {
                r.workshop_d_melee(i);
                r.workshop_e_melee(i);
            }
        }
    }
    r.melee.fixture = Some(f);
    true
}
pub(super) fn inspect(r: &Run) -> Option<FieldView> {
    if r.mode != Mode::Fight {
        return None;
    }
    Some(r.melee.fixture.as_ref()?.view)
}

pub(super) fn recall(r: &mut Run, id: Option<MeleeId>) -> bool {
    if id != Some(ReturnReel) || r.melee.lock != 0 {
        return false;
    }
    let Some(f) = r.melee.fixture.as_ref().filter(|f| f.view.id == ReturnReel) else {
        return false;
    };
    let at = f.view.at;
    let start = p(r);
    let dist = d(start, at);
    if !(49. ..=4356.).contains(&dist) || !line_clear(&r.layout.cover, start, at) {
        // A blocked return is still a recall attempt, not a new placement.
        return true;
    }
    let (dx, dy) = unit(at.0 - start.0, at.1 - start.1);
    for _ in 0..18 {
        if d(p(r), at) <= 9. {
            break;
        }
        move_body(
            &r.layout.cover,
            &mut r.px,
            &mut r.py,
            dx * 3.7,
            dy * 3.7,
            PLAYER_R,
        );
    }
    if d(start, p(r)) < 9. {
        return true;
    }
    r.melee.fixture = None;
    true
}
pub(super) fn tick(r: &mut Run) {
    let Some(mut f) = r.melee.fixture.take() else {
        return;
    };
    if r.mode != Mode::Fight {
        return;
    }
    let FieldView {
        id,
        at,
        dir,
        radius,
        ..
    } = f.view;
    f.view.age = f.view.age.saturating_add(1);
    if f.view.age > f.view.ttl {
        return;
    }
    match id {
        TripwireFork => {
            for i in 0..r.enemies.len().min(MAX_TRACK) {
                if r.enemies[i].hp <= 0 {
                    f.old[i] = None;
                    continue;
                }
                let next = q(r, i);
                let before = f.old[i].replace(next);
                let Some(before) = before else { continue };
                let a = dot(dir, sub(before, at));
                let b = dot(dir, sub(next, at));
                if !guardian(r.enemies[i].kind) && (a * b < 0. || (a.abs() > 0.2 && b.abs() <= 0.2))
                {
                    let t = a / (a - b);
                    let crossing = (
                        before.0 + (next.0 - before.0) * t,
                        before.1 + (next.1 - before.1) * t,
                    );
                    if cross(dir, sub(crossing, at)).abs() <= radius
                        && line_clear(&r.layout.cover, at, crossing)
                        && hit(r, f.stamp, i, 2, EventKind::LinkHit)
                    {
                        r.enemies[i].lunge = 0;
                        r.enemies[i].recovery = r.enemies[i].recovery.max(13);
                        f.done = true;
                        break;
                    }
                }
            }
        }
        RivetDrum if matches!(f.view.age, 8 | 20) => {
            let (inner, outer) = if f.view.age == 8 {
                (5.0, 15.0)
            } else {
                (16.0, 26.0)
            };
            let hits: Vec<_> = (0..r.enemies.len())
                .filter(|&i| live(r, i, at, outer) && d(at, q(r, i)) >= inner * inner)
                .take(10)
                .collect();
            for i in hits {
                hit(r, f.stamp, i, 2, EventKind::TempoHit);
            }
        }
        FluxVaner => {
            if let Some(i) = r
                .shots
                .iter()
                .enumerate()
                .find(|(_, b)| {
                    b.hostile
                        && matches!(b.motion, Motion::Normal)
                        && b.speed > 0.1
                        && d((b.x, b.y), at) <= radius * radius
                        && dot(sub((b.x, b.y), p(r)), (b.vx, b.vy)) < 0.
                        && line_clear(&r.layout.cover, at, (b.x, b.y))
                })
                .map(|(i, _)| i)
            {
                let b = &mut r.shots[i];
                let heading = rotate(unit(b.vx, b.vy), 0.83);
                b.heading = heading;
                b.vx = heading.0 * b.speed;
                b.vy = heading.1 * b.speed;
                if let Some(stamp) = f.stamp {
                    r.pair_event(stamp, EventKind::Parried, None);
                }
                f.done = true;
            }
        }
        FootCounter => {
            let positional = d(at, p(r));
            if positional > 17. * 17. {
                f.left = true;
            }
            if f.left && positional <= 8. * 8. && line_clear(&r.layout.cover, at, p(r)) {
                let side = (-dir.1, dir.0);
                for delta in [-4., 4.] {
                    let o = add(at, side, delta);
                    if can_place(r, at, o) {
                        r.friendly(o.0, o.1, dir, stats(), true, false, 0);
                    }
                }
                f.done = true;
            }
        }
        GuardianMeter => {
            for i in 0..r.enemies.len().min(MAX_TRACK) {
                let e = &r.enemies[i];
                let guard = e.hp > 0 && guardian(e.kind);
                let old = f.preceding_guard[i];
                f.preceding_guard[i] = guard && e.windup > 0;
                if old
                    && guard
                    && e.windup == 0
                    && live(r, i, at, radius)
                    && hit(r, f.stamp, i, 3, EventKind::TempoHit)
                {
                    f.done = true;
                    break;
                }
            }
        }
        ShotLens => {
            let marked = (0..r.enemies.len())
                .filter(|&i| live(r, i, at, 90.) && r.enemies[i].marked > 0)
                .min_by(|&l, &u| d(at, q(r, l)).total_cmp(&d(at, q(r, u))));
            if let Some(n) = marked {
                let dest = q(r, n);
                if let Some(i) = r
                    .shots
                    .iter()
                    .enumerate()
                    .find(|(_, b)| {
                        !b.hostile
                            && matches!(b.motion, Motion::Normal)
                            && b.speed > 0.1
                            && d(at, (b.x, b.y)) <= radius * radius
                            && d(dest, (b.x, b.y)) > 1.
                            && line_clear(&r.layout.cover, (b.x, b.y), dest)
                    })
                    .map(|(i, _)| i)
                {
                    let b = &mut r.shots[i];
                    let heading = unit(dest.0 - b.x, dest.1 - b.y);
                    b.heading = heading;
                    b.vx = heading.0 * b.speed;
                    b.vy = heading.1 * b.speed;
                    b.pair = None;
                    f.done = true;
                }
            }
        }
        VoltmeterSeal => {
            if r.stamina < STAMINA - 0.25
                && let Some(n) = (0..r.enemies.len())
                    .find(|&i| live(r, i, at, radius) && r.enemies[i].marked > 0)
            {
                r.enemies[n].marked = 0;
                r.stamina = (r.stamina + 8.).min(STAMINA);
                hit(r, f.stamp, n, 1, EventKind::LinkHit);
                f.done = true;
            }
        }
        _ if f.watcher.is_some() => f.done = melee_wave_g::advance(r, &mut f),
        _ => {}
    }
    if !f.done {
        r.melee.fixture = Some(f);
    }
}

pub(super) fn capture_melee(r: &Run, id: MeleeId) -> Option<[Option<i16>; MAX_TRACK]> {
    if id == TwinForging || r.melee.fixture.as_ref()?.view.id != TwinForging {
        return None;
    }
    let mut result = [None; MAX_TRACK];
    for (slot, enemy) in result.iter_mut().zip(&r.enemies) {
        *slot = Some(enemy.hp);
    }
    Some(result)
}
pub(super) fn finish_melee(r: &mut Run, before: [Option<i16>; MAX_TRACK]) {
    let Some(f) = r
        .melee
        .fixture
        .as_ref()
        .filter(|f| f.view.id == TwinForging)
    else {
        return;
    };
    let at = f.view.at;
    let range = f.view.radius;
    let stamp = f.stamp;
    if let Some(n) = before
        .iter()
        .enumerate()
        .take(r.enemies.len())
        .find_map(|(i, b)| {
            (b.is_some_and(|hp| hp > r.enemies[i].hp) && live(r, i, at, range)).then_some(i)
        })
    {
        r.melee.fixture = None;
        hit(r, stamp, n, 3, EventKind::TempoHit);
        r.effect(at.0, at.1, range, 13, 2);
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    pub(in super::super) fn e(x: f32, y: f32) -> Enemy {
        Enemy {
            x,
            y,
            kind: 0,
            hp: 40,
            max_hp: 40,
            windup: 0,
            recovery: 250,
            attack_dir: (0., 0.),
            marked: 0,
            cooldown: 400,
            lunge: 0,
        }
    }
    pub(in super::super) fn lab(id: MeleeId) -> Run {
        let mut r = Run::new();
        r.enter(1, 0);
        r.px = 180.;
        r.py = 125.;
        r.auto_aim = false;
        r.melee_loadout = Some(id);
        r.melee_active = true;
        r.layout.cover.clear();
        r.props.clear();
        r.enemies = vec![e(330., 185.)];
        r
    }
    pub(in super::super) fn tick(r: &mut Run, n: usize) {
        for _ in 0..n {
            r.step(Input::default());
        }
    }
    pub(in super::super) fn deploy(r: &mut Run, id: MeleeId) {
        r.step(Input {
            ax: 1,
            fire: true,
            ..Default::default()
        });
        tick(r, id.spec().windup as usize);
        assert_eq!(r.melee_wave_f_field().unwrap().id, id);
    }
    #[test]
    fn blocked_reel_attempt_does_not_teleport_or_replace_the_anchor() {
        let mut r = lab(ReturnReel);
        deploy(&mut r, ReturnReel);
        r.px = 221.;
        r.layout.cover.push(Rect {
            x: 197,
            y: 108,
            w: 9,
            h: 37,
        });
        tick(&mut r, 25);
        r.step(Input {
            fire: true,
            ax: 1,
            ..Default::default()
        });
        assert_eq!(r.px, 221.);
        assert_eq!(r.melee_wave_f_field().unwrap().at, (180., 125.));
        assert!(r.melee.pose().is_none());
    }

    #[test]
    fn wire_ignores_standing_enemy_then_reads_actual_crossing_once() {
        let mut r = lab(TripwireFork);
        r.enemies.push(e(190., 125.));
        deploy(&mut r, TripwireFork);
        tick(&mut r, 4);
        assert_eq!(r.enemies[1].hp, 40);
        r.enemies[1].x = 203.;
        tick(&mut r, 1);
        assert_eq!(r.enemies[1].hp, 38);
        assert!(r.melee_wave_f_field().is_none());
        r.enemies[1].x = 188.;
        tick(&mut r, 1);
        assert_eq!(r.enemies[1].hp, 38);
    }
    #[test]
    fn drum_two_different_annuli_fire_on_two_distinct_beats() {
        let mut r = lab(RivetDrum);
        r.enemies
            .extend([e(204., 125.), e(215., 125.), e(193., 125.)]);
        deploy(&mut r, RivetDrum);
        tick(&mut r, 7);
        assert_eq!(r.enemies[1].hp, 40);
        tick(&mut r, 1);
        assert_eq!((r.enemies[1].hp, r.enemies[2].hp), (38, 40));
        tick(&mut r, 12);
        assert_eq!((r.enemies[2].hp, r.enemies[3].hp), (38, 40));
    }
    #[test]
    fn flux_redirects_one_incoming_hostile_without_reflection() {
        let mut r = lab(FluxVaner);
        deploy(&mut r, FluxVaner);
        for y in [124., 128.] {
            r.friendly(203., y, (-1., 0.), stats(), false, false, 0);
            let b = r.shots.last_mut().unwrap();
            b.hostile = true;
        }
        tick(&mut r, 1);
        assert_eq!(
            r.shots.iter().filter(|b| b.hostile && b.vy != 0.).count(),
            1
        );
        assert!(r.shots.iter().all(|b| b.hostile));
        assert!(r.melee_wave_f_field().is_none());
    }
    #[test]
    fn reel_only_activates_on_fresh_press_after_the_hero_leaves() {
        let mut r = lab(ReturnReel);
        deploy(&mut r, ReturnReel);
        r.px = 215.;
        tick(&mut r, 25);
        assert_eq!(r.px, 215.);
        r.step(Input {
            fire: true,
            ax: 1,
            ..Default::default()
        });
        assert!(r.px < 185.);
        assert!(r.melee_wave_f_field().is_none());
    }
    #[test]
    fn pedal_must_first_be_left_then_can_fire_two_real_bolts() {
        let mut r = lab(FootCounter);
        deploy(&mut r, FootCounter);
        tick(&mut r, 5);
        assert!(r.shots.is_empty());
        r.px = 202.;
        tick(&mut r, 1);
        assert!(r.shots.is_empty());
        r.px = 183.;
        tick(&mut r, 1);
        assert_eq!(r.shots.iter().filter(|b| !b.hostile).count(), 2);
        assert!(r.melee_wave_f_field().is_none());
    }
    #[test]
    fn meter_detects_guardian_transition_not_stationary_guardian() {
        let mut r = lab(GuardianMeter);
        let mut boss = e(211., 125.);
        boss.kind = 4;
        r.enemies.push(boss);
        deploy(&mut r, GuardianMeter);
        tick(&mut r, 1);
        assert_eq!(r.enemies[1].hp, 40);
        r.enemies[1].windup = 4;
        tick(&mut r, 1);
        r.enemies[1].windup = 0;
        tick(&mut r, 1);
        assert_eq!(r.enemies[1].hp, 37);
    }
    #[test]
    fn lens_links_one_existing_round_to_one_existing_mark() {
        let mut r = lab(ShotLens);
        let mut marked = e(220., 142.);
        marked.marked = 80;
        r.enemies.push(marked);
        deploy(&mut r, ShotLens);
        for y in [124., 127.] {
            r.friendly(193., y, (1., 0.), stats(), false, false, 0);
        }
        tick(&mut r, 1);
        assert_eq!(r.shots.iter().filter(|b| b.vy > 0.1).count(), 1);
        assert!(r.melee_wave_f_field().is_none());
    }
    #[test]
    fn seal_spends_one_mark_only_for_real_bounded_stamina_and_resets_on_room_enter() {
        let mut r = lab(VoltmeterSeal);
        deploy(&mut r, VoltmeterSeal);
        let mut marked = e(198., 128.);
        marked.marked = 80;
        r.enemies.push(marked);
        let stamina = r.stamina;
        tick(&mut r, 1);
        assert_eq!(r.stamina, stamina + 8.);
        assert_eq!(r.enemies[1].marked, 0);
        assert!(r.melee_wave_f_field().is_none());
        let mut r = lab(VoltmeterSeal);
        deploy(&mut r, VoltmeterSeal);
        r.enter(2, 0);
        assert!(r.melee_wave_f_field().is_none());
    }
}
