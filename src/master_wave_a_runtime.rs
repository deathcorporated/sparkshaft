// SPDX-License-Identifier: GPL-3.0-only
use super::{ArenaPlay, Bind, Controls, Run};
use bevy::prelude::{ButtonInput, KeyCode};
use sparkshaft::delve::supercraft_wave_a::{Error, RecipeId, WaveStock};
use std::path::{Path, PathBuf};
const FILE: &str = "master-wave-a-v1.txt";
const P: [RecipeId; 4] = RecipeId::ALL;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Debit {
    seed: u64,
    room: usize,
    paid: u8,
}
#[derive(Clone, Default)]
struct Record {
    stock: WaveStock,
    selected: Option<RecipeId>,
    proofs: u8,
    debits: [Option<Debit>; 4],
}
impl Record {
    fn balance(&self) -> u16 {
        (self.proofs.count_ones() as u16 * 12).saturating_sub(
            P.into_iter()
                .filter(|x| self.stock.has_recipe(*x))
                .map(|x| x.spec().price)
                .sum(),
        )
    }
    fn observe(&mut self, proofs: u8) -> bool {
        let mut changed = false;
        for i in 0..8 {
            if proofs & (1 << i) != 0 && self.stock.grant_clear(i) {
                self.proofs |= 1 << i;
                changed = true;
            }
        }
        changed
    }
    fn encode(&self) -> String {
        let mut out = format!(
            "master-wave-a-v1\n{}\n{}\n{}\n",
            self.stock.encode(),
            self.proofs,
            self.selected.map_or(255, |id| id as usize)
        );
        for d in self.debits {
            if let Some(d) = d {
                out.push_str(&format!("{},{},{}\n", d.seed, d.room, d.paid));
            } else {
                out.push_str("-\n");
            }
        }
        out
    }
    fn decode(raw: &str) -> Option<Self> {
        let mut l = raw.lines();
        if l.next()? != "master-wave-a-v1" {
            return None;
        }
        let stock = WaveStock::decode(l.next()?)?;
        let proofs: u8 = l.next()?.parse().ok()?;
        if stock.receipt_mask() != proofs {
            return None;
        }
        let s: usize = l.next()?.parse().ok()?;
        let selected = if s == 255 { None } else { Some(*P.get(s)?) };
        if selected.is_some_and(|id| !stock.owns(id)) {
            return None;
        }
        let mut debits = [None; 4];
        for (i, d) in debits.iter_mut().enumerate() {
            let row = l.next()?;
            if row != "-" {
                let [a, b, c]: [&str; 3] =
                    row.split(',').take(4).collect::<Vec<_>>().try_into().ok()?;
                let x = Debit {
                    seed: a.parse().ok()?,
                    room: b.parse().ok()?,
                    paid: c.parse().ok()?,
                };
                if x.seed == 0
                    || !(1..=48).contains(&x.room)
                    || !(1..=3).contains(&x.paid)
                    || !stock.owns(P[i])
                {
                    return None;
                }
                *d = Some(x);
            } else if stock.owns(P[i]) {
                return None;
            }
        }
        let v = Self {
            stock,
            selected,
            proofs,
            debits,
        };
        let price: Purse = v.stock_cost();
        (l.next().is_none()
            && v.encode() == raw
            && price <= u16::from(proofs.count_ones() as u8) * 12)
            .then_some(v)
    }
    fn stock_cost(&self) -> Purse {
        P.into_iter()
            .filter(|x| self.stock.has_recipe(*x))
            .map(|x| x.spec().price)
            .sum()
    }
}
type Purse = u16;
#[derive(Clone, Copy, Eq, PartialEq)]
enum Panel {
    Town,
    Bench,
}
#[derive(Default)]
pub(super) struct Session {
    file: Option<PathBuf>,
    value: Record,
    blocked: bool,
    page: Option<Panel>,
    cursor: usize,
    confirm: bool,
    notice: Option<&'static str>,
}
impl Session {
    pub(super) fn open(&self) -> bool {
        self.page.is_some()
    }
    pub(super) fn load(anchor: Option<&Path>) -> Self {
        let file = anchor.map(|s| s.with_file_name(FILE));
        let raw = file.as_ref().map(std::fs::read_to_string).transpose();
        let value = match raw {
            Ok(Some(s)) => Record::decode(&s),
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => None,
            _ => Some(Record::default()),
        };
        Self {
            file,
            blocked: value.is_none(),
            value: value.unwrap_or_default(),
            ..Self::default()
        }
    }
    fn commit(&mut self, next: Record) -> bool {
        if self.blocked
            || self
                .file
                .as_ref()
                .is_some_and(|f| crate::save_to(f, &next.encode()).is_err())
        {
            self.notice = Some("ЗАПИСЬ НЕ УДАЛАСЬ. НИЧЕГО НЕ СПИСАНО.");
            return false;
        }
        self.value = next;
        true
    }
    fn reconcile(&mut self, proofs: u8) -> bool {
        let mut next = self.value.clone();
        !next.observe(proofs) || self.commit(next)
    }
    pub(super) fn apply(&self, r: &mut Run) {
        if !r.is_campaign() {
            return;
        }
        for d in self
            .value
            .debits
            .into_iter()
            .flatten()
            .filter(|d| d.seed == r.run_seed)
        {
            r.fusion.restore_wave_a_debit(d.room, d.paid);
        }
        let _ = r.equip_wave_a(self.value.selected, &self.value.stock);
    }
    fn action(&mut self, r: &mut Run, page: Panel) {
        let id = P[self.cursor];
        let mut next = self.value.clone();
        if page == Panel::Town {
            if next.stock.owns(id) {
                next.selected = (next.selected != Some(id)).then_some(id);
                if self.commit(next) {
                    self.notice = Some("СНАРЯЖЕНИЕ ВЫБРАНО");
                }
            } else if next.stock.has_recipe(id) {
                self.notice = Some("ЧЕРТЁЖ ПРИНЕСИ К ШАХТНОМУ ВЕРСТАКУ");
            } else {
                let mut cash = next.balance();
                if next.stock.buy(id, &mut cash) {
                    if self.commit(next) {
                        self.notice = Some("ЧЕРТЁЖ ПОЛУЧЕН");
                    }
                } else {
                    self.notice = Some("НУЖНЫ ОТМЕТКИ ДИСПЕТЧЕРСКОЙ");
                }
            }
            return;
        }
        if r.run_seed == 0
            || !r.is_campaign()
            || !r.bench_ui
            || r.bench_burst > 0
            || r.bench_draft.loaded.iter().any(Option::is_some)
        {
            self.notice = Some("НУЖЕН СВОБОДНЫЙ ВЕРСТАК");
            return;
        }
        let mut forge = r.fusion.clone();
        match next.stock.craft(id, r.room + 1, &r.build, &mut forge) {
            Ok(result) => {
                next.debits[self.cursor] = Some(Debit {
                    seed: r.run_seed,
                    room: r.room + 1,
                    paid: 3 - result.remaining,
                });
                next.selected = Some(id);
                if self.commit(next) {
                    r.fusion = forge;
                    r.craft_count = r.craft_count.saturating_add(1);
                    self.apply(r);
                    if result.blue_burst {
                        r.bench_burst = 60;
                        self.page = None;
                    }
                    self.notice = Some("СВЕРХКРАФТ СОБРАН");
                }
            }
            Err(e) => {
                self.notice = Some(match e {
                    Error::Blueprint => "НЕТ ЧЕРТЕЖА",
                    Error::Depth => "СЛИШКОМ МАЛАЯ ГЛУБИНА",
                    Error::Materials => "НЕ ХВАТАЕТ 4 МАТЕРИАЛОВ",
                    Error::Synergies => "НУЖНЫ ОБЕ СВЯЗКИ МОДУЛЕЙ",
                    Error::Duplicate => "УЖЕ СОБРАНО",
                    Error::Bench => "НЕТ ЗАРЯДОВ",
                })
            }
        }
    }
}
fn toggle(controls: &Controls) -> KeyCode {
    use KeyCode::*;
    [KeyP, F7, F9, F6, F5, F4, F3, F2, F1]
        .into_iter()
        .find(|&k| {
            k != super::guardian_desk_runtime::town_toggle(controls)
                && !Bind::ALL.iter().any(|&a| {
                    let b = controls.binding(a);
                    a != Bind::PairConsole && (b.primary == k || b.secondary == Some(k))
                })
        })
        .unwrap_or(F12)
}
fn at_town_forge(p: &ArenaPlay) -> bool {
    p.home
        && super::guardian_desk_runtime::free_town(p)
        && (p.town.x - 233.).hypot(p.town.y - 85.) <= 32.
}
pub(super) fn route(p: &mut ArenaPlay, keys: &ButtonInput<KeyCode>, enter: bool) -> bool {
    let t = keys.just_pressed(toggle(&p.controls));
    let s = &p.master_wave_a;
    if s.page.is_none() {
        if !t {
            return false;
        }
        let page = if at_town_forge(p) {
            Panel::Town
        } else if !p.home
            && p.run.bench_ui
            && !p.run.master_menu
            && !p.run.atelier
            && p.run.is_campaign()
        {
            Panel::Bench
        } else {
            return false;
        };
        let proofs = (0..8).fold(0, |bits, i| {
            bits | (u8::from(p.guardian_desk.proof(i)) << i)
        });
        p.master_wave_a.page = Some(page);
        p.master_wave_a.confirm = false;
        p.master_wave_a.notice = None;
        let _ = p.master_wave_a.reconcile(proofs);
        p.lag = 0.;
        return true;
    }
    let s = &mut p.master_wave_a;
    if t || keys.just_pressed(KeyCode::Escape) {
        s.page = None;
        s.confirm = false;
        p.lag = 0.;
        return true;
    }
    let axes = p.controls.snapshot(keys);
    let nav = axes.axis(Bind::MenuDown, Bind::MenuUp);
    if nav != 0 {
        s.cursor = (s.cursor as i8 + nav).rem_euclid(4) as usize;
        s.confirm = false;
        s.notice = None;
    }
    if enter {
        if s.confirm {
            s.confirm = false;
            s.action(&mut p.run, s.page.unwrap());
        } else {
            s.confirm = true;
            s.notice = Some("ENTER ПОДТВЕРДИТЬ / ESC ОТМЕНА");
        }
    }
    true
}
pub(super) fn close(p: &mut ArenaPlay) {
    p.master_wave_a.page = None;
    p.master_wave_a.confirm = false;
}
pub(super) fn paint(out: &mut [u8], p: &ArenaPlay) {
    use crate::{font, hi_canvas::Canvas, supercraft_wave_a_paint};
    let label = |out: &mut [u8], s: &str, x, y| font::label(out, s, x, y, 1, 0xf5c999);
    let s = &p.master_wave_a;
    if let Some(panel) = s.page {
        let mut c = Canvas::new(out);
        c.rect(24 * 4, 48 * 4, 336 * 4, 145 * 4, 0xa36544);
        c.rect(26 * 4, 50 * 4, 332 * 4, 141 * 4, 0x211c28);
        label(
            out,
            if panel == Panel::Town {
                "ГРИГ: ЧЕРТЕЖИ СВЕРХКРАФТА"
            } else {
                "ВЕРСТАК: СВЕРХКРАФТ A"
            },
            36,
            57,
        );
        for (n, id) in P.into_iter().enumerate() {
            let y = 75 + n as i32 * 17;
            if n == s.cursor {
                Canvas::new(out).rect(36 * 4, (y - 2) * 4, 312 * 4, 13 * 4, 0x513b39);
            }
            supercraft_wave_a_paint::sigil(out, id, (43., y as f32 + 3.), 4.);
            label(out, id.spec().title, 52, y);
            let name = if s.value.selected == Some(id) {
                "ВЫБРАН"
            } else if s.value.stock.owns(id) {
                "СОБРАН"
            } else if s.value.stock.has_recipe(id) {
                "ЧЕРТЁЖ"
            } else {
                "МАРКИ"
            };
            label(out, &format!("{name} {}", id.spec().price), 256, y);
        }
        let id = P[s.cursor];
        let material = s.value.stock.materials();
        use crate::inventory_icons::{self as portraits, Frame};
        portraits::draw(
            out,
            crate::ui_icons::Icon::Coin,
            Frame {
                x: 35,
                y: 138,
                w: 14,
                h: 14,
            },
            false,
        );
        label(out, &format!("МАРКИ {}", s.value.balance()), 52, 143);
        label(out, "МАТЕРИАЛЫ", 133, 143);
        for (i, n) in material.into_iter().enumerate() {
            let x = 198 + i as i32 * 29;
            portraits::material(
                out,
                i,
                Frame {
                    x,
                    y: 139,
                    w: 14,
                    h: 14,
                },
                n == 0,
            );
            label(out, &n.to_string(), x + 14, 143);
        }
        label(out, id.spec().prompt, 36, 154);
        label(
            out,
            &{
                let [(a, b), (c, d)] = id.spec().pairs;
                format!(
                    "ГЛ. {}: {}+{} / {}+{}",
                    id.spec().depth,
                    a.title(),
                    b.title(),
                    c.title(),
                    d.title()
                )
            },
            36,
            165,
        );
        label(
            out,
            s.notice.unwrap_or(if s.blocked {
                "НЕ ЧИТАЕТСЯ ФАЙЛ СВЕРХКРАФТА"
            } else {
                "СТРЕЛКИ / ENTER ВЫБОР / ESC НАЗАД"
            }),
            36,
            178,
        );
    } else if at_town_forge(p) || !p.home && p.run.bench_ui && p.run.is_campaign() {
        label(
            out,
            &format!(
                "{}: СВЕРХКРАФТ A",
                crate::controls::key_label(toggle(&p.controls))
            ),
            12,
            41,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::*;
    use std::{
        sync::atomic::{AtomicU64, Ordering},
        time::Duration,
    };
    static NEXT: AtomicU64 = AtomicU64::new(0);
    fn fixture() -> (PathBuf, App) {
        let dir = std::env::temp_dir().join(format!(
            "spark-a-forge-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&dir).unwrap();
        let mut p = super::super::load_play(&[], Some(dir.clone())).unwrap();
        p.town.hero.award_campaign(1, false, false);
        super::super::save_town(&mut p);
        let mut p = super::super::load_play(&[], Some(dir.clone())).unwrap();
        p.home = true;
        let mut app = App::new();
        app.add_plugins(bevy::time::TimePlugin);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::from_nanos(16_666_667),
        ));
        app.insert_resource(ButtonInput::<KeyCode>::default());
        app.insert_resource(p);
        app.add_message::<AppExit>()
            .add_systems(Update, super::super::update);
        (dir, app)
    }
    fn press(a: &mut App, keys: &[KeyCode]) {
        let mut b = a.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        b.reset_all();
        for &k in keys {
            b.press(k);
        }
        a.update();
    }
    fn tap(a: &mut App, k: KeyCode) {
        press(a, &[k]);
        press(a, &[]);
    }
    fn victory(a: &mut App, id: u8) {
        // Keep real projectile/controller handling while using a one-HP fixture.
        a.world_mut()
            .resource_mut::<ArenaPlay>()
            .guardian_desk
            .fixture_arena_mut()
            .enemies[0]
            .hp = 1;
        for _ in 0..100 {
            press(a, &[KeyCode::KeyJ, KeyCode::ArrowUp]);
            if a.world().resource::<ArenaPlay>().guardian_desk.proof(id) {
                break;
            }
        }
        assert!(a.world().resource::<ArenaPlay>().guardian_desk.proof(id));
        tap(a, KeyCode::NumpadEnter);
    }
    fn move_to(a: &mut App, target: (f32, f32)) {
        for _ in 0..180 {
            let r = a
                .world()
                .resource::<ArenaPlay>()
                .guardian_desk
                .arena()
                .unwrap();
            let (dx, dy) = (target.0 - r.px, target.1 - r.py);
            if dx.hypot(dy) < 8. {
                return;
            }
            let mut k = [KeyCode::Escape; 2];
            let mut n = 0;
            if dx.abs() > 3. {
                k[n] = if dx > 0. {
                    KeyCode::KeyD
                } else {
                    KeyCode::KeyA
                };
                n += 1;
            }
            if dy.abs() > 3. {
                k[n] = if dy > 0. {
                    KeyCode::KeyS
                } else {
                    KeyCode::KeyW
                };
                n += 1;
            }
            press(a, &k[..n]);
        }
        panic!("console not reached");
    }
    #[test]
    fn bevy_boss_proofs_alternate_dedupe_real_shop_and_one_forge_charge() {
        use KeyCode::*;
        use sparkshaft::delve_build::RANKS;
        let (dir, mut a) = fixture();
        let original = a.world().resource::<ArenaPlay>().town.profile.clone();
        let old_master = a.world().resource::<ArenaPlay>().town.master.clone();
        tap(&mut a, KeyN);
        tap(&mut a, ArrowRight);
        tap(&mut a, NumpadEnter);
        victory(&mut a, 4);
        tap(&mut a, KeyN);
        tap(&mut a, ArrowLeft);
        tap(&mut a, ArrowUp);
        tap(&mut a, NumpadEnter);
        victory(&mut a, 3);
        {
            let mut p = a.world_mut().resource_mut::<ArenaPlay>();
            p.town.x = 233.;
            p.town.y = 85.;
        }
        tap(&mut a, KeyP);
        assert_eq!(
            a.world()
                .resource::<ArenaPlay>()
                .master_wave_a
                .value
                .balance(),
            24
        );
        let before = a
            .world()
            .resource::<ArenaPlay>()
            .master_wave_a
            .value
            .encode();
        tap(&mut a, Escape);
        tap(&mut a, KeyN);
        tap(&mut a, NumpadEnter);
        for at in [(192., 150.), (136., 158.), (248., 158.)] {
            move_to(&mut a, at);
            tap(&mut a, KeyF);
        }
        tap(&mut a, NumpadEnter);
        tap(&mut a, KeyP);
        let after = a
            .world()
            .resource::<ArenaPlay>()
            .master_wave_a
            .value
            .encode();
        assert_eq!(
            after, before,
            "alternate finish adds only the desk mark, not marks/materials"
        );
        tap(&mut a, NumpadEnter);
        tap(&mut a, Escape);
        assert_eq!(
            a.world()
                .resource::<ArenaPlay>()
                .master_wave_a
                .value
                .encode(),
            before
        );
        tap(&mut a, KeyP);
        tap(&mut a, NumpadEnter);
        tap(&mut a, NumpadEnter);
        assert_eq!(
            a.world()
                .resource::<ArenaPlay>()
                .master_wave_a
                .value
                .balance(),
            9
        );
        tap(&mut a, Escape);
        {
            let mut p = a.world_mut().resource_mut::<ArenaPlay>();
            p.home = false;
            p.run.resume_seeded(17, 0, 1, 39);
            p.run.mode = sparkshaft::delve::Mode::Fork;
            p.run.special_room = 2;
            (p.run.px, p.run.py) = p.run.bench_spot();
            for (b, c) in RecipeId::Discharger.spec().pairs {
                p.run.build.owned[b as usize * RANKS] = true;
                p.run.build.owned[c as usize * RANKS] = true;
            }
        }
        tap(&mut a, KeyF);
        assert!(a.world().resource::<ArenaPlay>().run.bench_ui);
        tap(&mut a, KeyP);
        tap(&mut a, NumpadEnter);
        tap(&mut a, NumpadEnter);
        let p = a.world().resource::<ArenaPlay>();
        assert_eq!(p.run.fusion.remaining(), 2);
        assert_eq!(p.run.wave_a.active(), Some(RecipeId::Discharger));
        assert_eq!(p.town.profile, original);
        assert_eq!(p.town.master, old_master);
        let r = Session::load(p.file.as_deref());
        assert_eq!(r.value.selected, Some(RecipeId::Discharger));
        let mut reset = Run::new();
        reset.run_seed = 39;
        r.apply(&mut reset);
        r.apply(&mut reset);
        assert_eq!(reset.fusion.spent_at(18), Some(1));
        assert_eq!(reset.wave_a.active(), Some(RecipeId::Discharger));
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn save_failure_never_commits_new_marks_or_live_bench_charge() {
        let (dir, app) = fixture();
        let p = app.world().resource::<ArenaPlay>();
        let mut s = Session::load(p.file.as_deref());
        assert!(s.reconcile((1 << 3) | (1 << 4)));
        s.action(&mut Run::new(), Panel::Town);
        let before = s.value.encode();
        let path = dir.join("not-dir");
        std::fs::write(&path, "x").unwrap();
        s.file = Some(path.join(FILE));
        let mut r = Run::new();
        r.run_seed = 91;
        r.room = 17;
        r.bench_ui = true;
        r.fusion.open(18, false, false);
        for (b, c) in RecipeId::Discharger.spec().pairs {
            use sparkshaft::delve_build::RANKS;
            r.build.owned[b as usize * RANKS] = true;
            r.build.owned[c as usize * RANKS] = true;
        }
        s.action(&mut r, Panel::Bench);
        assert_eq!(before, s.value.encode());
        assert_eq!(r.fusion.remaining(), 3);
        assert!(r.wave_a.active().is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
