// SPDX-License-Identifier: GPL-3.0-only
//! Shared catalogue and one exclusive equipment choice for workshop G–J.
use super::{
    Run,
    shelf_kernel::{Catalog, Shelf as Kernel},
};
use sparkshaft::delve::masterwork_g::{Cue, Id as G};
use sparkshaft::delve::masterwork_h::{Cue as CueH, Id as H};
use sparkshaft::delve::masterwork_i::{Cue as CueI, GAP_HALF, Id as I};
use sparkshaft::delve::masterwork_j::{Cue as CueJ, Id as J};
pub(super) const FILE: &str = "master-workshop-late-v1.txt";
pub(super) type Shelf = Kernel<Id>;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Id {
    G(G),
    H(H),
    I(I),
    J(J),
}
pub(super) const SHEET_G: [Id; 4] = [
    Id::G(G::Chute),
    Id::G(G::Swap),
    Id::G(G::Counter),
    Id::G(G::Hinge),
];
pub(super) const SHEET_H: [Id; 4] = [
    Id::H(H::Weight),
    Id::H(H::Smoke),
    Id::H(H::Brake),
    Id::H(H::Skid),
];
pub(super) const SHEET_I: [Id; 4] = [
    Id::I(I::Walk),
    Id::I(I::Mount),
    Id::I(I::Insulate),
    Id::I(I::Fork),
];
pub(super) const SHEET_J: [Id; 4] = [
    Id::J(J::Sling),
    Id::J(J::Ratchet),
    Id::J(J::Lens),
    Id::J(J::Sled),
];
const LATE_ALL: [Id; 16] = [
    SHEET_G[0], SHEET_G[1], SHEET_G[2], SHEET_G[3], SHEET_H[0], SHEET_H[1], SHEET_H[2], SHEET_H[3],
    SHEET_I[0], SHEET_I[1], SHEET_I[2], SHEET_I[3], SHEET_J[0], SHEET_J[1], SHEET_J[2], SHEET_J[3],
];
impl Id {
    pub(super) fn spec(self) -> (&'static str, &'static str, u16, usize, u8) {
        match self {
            Self::G(id) => {
                let s = id.spec();
                (s.name, s.desc, s.price, s.depth, s.proof)
            }
            Self::H(id) => {
                let s = id.spec();
                (s.name, s.desc, s.price, s.depth, s.proof)
            }
            Self::I(id) => {
                let s = id.spec();
                (s.name, s.desc, s.price, s.depth, s.proof)
            }
            Self::J(id) => {
                let s = id.spec();
                (s.name, s.desc, s.price, s.depth, s.proof)
            }
        }
    }
    pub(super) fn from_run(r: &Run) -> Option<Self> {
        r.workshop_g
            .selected()
            .map(Self::G)
            .or_else(|| r.workshop_h.selected().map(Self::H))
            .or_else(|| r.workshop_i.selected().map(Self::I))
            .or_else(|| r.workshop_j.selected().map(Self::J))
    }
}
impl Catalog for Id {
    const ALL: &'static [Self] = &LATE_ALL;
    const ROWS: usize = 16;
    const FILE: &'static str = FILE;
    const HEADER: &'static str = "sparkshaft-master-workshop-late-v1";
    const CREDIT: u16 = 31;
    const DISABLED: &'static str = "ЖУРНАЛ НЕ ЧИТАЕТСЯ";
    fn code(self) -> u8 {
        match self {
            Self::G(id) => id as u8,
            Self::H(id) => 4 + id as u8,
            Self::I(id) => 8 + id as u8,
            Self::J(id) => 12 + id as u8,
        }
    }
    fn from_code(n: u8) -> Option<Self> {
        Self::ALL.get(n as usize).copied()
    }
    fn price(self) -> u16 {
        self.spec().2
    }
    fn depth(self) -> usize {
        self.spec().3
    }
    fn equipment(r: &mut Run, id: Option<Self>) {
        r.equip_workshop_g(id.and_then(|x| if let Self::G(id) = x { Some(id) } else { None }));
        r.equip_workshop_h(id.and_then(|x| if let Self::H(id) = x { Some(id) } else { None }));
        r.equip_workshop_i(id.and_then(|x| if let Self::I(id) = x { Some(id) } else { None }));
        r.equip_workshop_j(id.and_then(|x| if let Self::J(id) = x { Some(id) } else { None }));
        if id.is_some() {
            r.equip_workshop_c(None);
            r.equip_workshop_d(None);
            r.equip_workshop_e(None);
            r.equip_workshop_f(None);
            r.equip_wave_b(None, &Default::default());
        }
    }
}
pub(super) fn sigil(out: &mut [u8], id: Id, x: i32, y: i32) {
    if let Id::J(id) = id {
        sigil_j(out, id, x, y);
        return;
    }
    if let Id::I(id) = id {
        sigil_i(out, id, x, y);
        return;
    }
    if let Id::H(id) = id {
        sigil_h(out, id, x, y);
        return;
    }
    let Id::G(id) = id else {
        return;
    };
    let r = crate::font::rect;
    let brass = 0xd7a36c;
    let mint = 0x9ce1d3;
    r(out, x, y, 12, 11, 0x17252f);
    match id {
        G::Chute => {
            r(out, x + 1, y + 2, 8, 3, brass);
            r(out, x + 4, y + 7, 7, 2, mint);
            r(out, x + 6, y + 3, 1, 5, brass);
        }
        G::Swap => {
            r(out, x + 1, y + 2, 4, 4, brass);
            r(out, x + 7, y + 5, 4, 4, mint);
            r(out, x + 4, y + 5, 4, 1, brass);
        }
        G::Counter => {
            r(out, x + 2, y + 5, 9, 1, mint);
            r(out, x + 5, y + 2, 2, 7, brass);
            r(out, x + 1, y + 3, 2, 3, mint);
            r(out, x + 9, y + 6, 2, 2, brass);
        }
        G::Hinge => {
            r(out, x + 2, y + 2, 8, 2, brass);
            r(out, x + 5, y + 2, 2, 8, mint);
            r(out, x + 8, y + 7, 2, 2, brass);
        }
    }
}
pub(super) fn combat(out: &mut [u8], r: &Run, bind: &str) {
    use crate::{font, hi_canvas::Canvas};
    if r.workshop_j.selected().is_some() {
        combat_j(out, r, bind);
        return;
    }
    if r.workshop_i.selected().is_some() {
        combat_i(out, r, bind);
        return;
    }
    if r.workshop_h.selected().is_some() {
        combat_h(out, r, bind);
        return;
    }
    let Some(id) = r.workshop_g.selected() else {
        return;
    };
    let mut c = Canvas::new(out);
    let p = |(x, y): (f32, f32)| ((x * 4.).round() as i32, (y * 4.).round() as i32);
    let line = |c: &mut Canvas<'_>, a, b, col| {
        let (a, b) = (p(a), p(b));
        c.line(a.0, a.1, b.0, b.1, col);
    };
    let brass = 0xdbab77;
    let teal = 0x9bded0;
    let base = |c: &mut Canvas<'_>, at, col| {
        let (x, y) = p(at);
        c.rect(x - 12, y - 8, 24, 16, 0x17252f);
        c.line(x - 11, y - 7, x + 11, y - 7, col);
        c.rect(x - 4, y - 2, 8, 5, col);
    };
    let msg = match r.workshop_g.cue() {
        Some(Cue::First { at, .. }) => {
            base(&mut c, at, brass);
            "ПОСТАВЬ ВТОРОЙ КОНТАКТ"
        }
        Some(Cue::Chutes { a, b, axis, .. }) => {
            line(&mut c, a, b, brass);
            base(&mut c, a, teal);
            base(&mut c, b, brass);
            for at in [a, b] {
                line(&mut c, at, (at.0 + axis.0 * 9., at.1 + axis.1 * 9.), teal);
            }
            "ПУЛЯ В ГОЛУБОЙ ЛОТОК"
        }
        Some(Cue::Pads { a, b, .. }) => {
            line(&mut c, a, b, brass);
            base(&mut c, a, teal);
            base(&mut c, b, brass);
            "ЗАЙМИ ПЛОЩАДКУ / РАЗМЕН"
        }
        Some(Cue::Counter { at, .. }) => {
            let (x, y) = p(at);
            c.line(x - 18, y, x + 18, y, teal);
            c.line(x, y - 13, x, y + 13, brass);
            base(&mut c, at, teal);
            "ВСТРЕЧНЫЙ СНАРЯД"
        }
        Some(Cue::Slab { at, .. }) => {
            base(&mut c, at, teal);
            "ПЛИТА ПОВЁРНУТА"
        }
        None if r.workshop_g.cooldown() > 0 => "ПЕРЕЗАРЯДКА",
        None => id.spec().name,
    };
    font::rect(out, 9, 190, 160, 11, 0x202c34);
    font::label(out, &format!("{bind}: {msg}"), 14, 192, 1, 0xefd1a5);
}

fn sigil_h(out: &mut [u8], id: H, x: i32, y: i32) {
    let r = crate::font::rect;
    let mint = 0x95cfcb;
    let gold = 0xd8ae7d;
    r(out, x, y, 12, 11, 0x16222e);
    match id {
        H::Weight => {
            r(out, x + 2, y + 2, 8, 1, gold);
            r(out, x + 3, y + 2, 2, 7, mint);
            r(out, x + 7, y + 2, 2, 5, gold);
        }
        H::Smoke => {
            for (dx, dy) in [(1, 3), (4, 5), (7, 7)] {
                r(out, x + dx, y + dy, 4, 1, mint);
            }
        }
        H::Brake => {
            r(out, x + 1, y + 8, 10, 2, gold);
            r(out, x + 3, y + 2, 6, 5, mint);
            r(out, x + 4, y + 3, 4, 2, 0x16222e);
        }
        H::Skid => {
            for (dx, dy) in [(2, 3), (4, 5), (6, 7)] {
                r(out, x + dx, y + dy, 5, 1, gold);
            }
            r(out, x + 2, y + 7, 2, 2, mint);
        }
    }
}
fn combat_h(out: &mut [u8], r: &Run, bind: &str) {
    use crate::{font, hi_canvas::Canvas};
    let Some(id) = r.workshop_h.selected() else {
        return;
    };
    let mut c = Canvas::new(out);
    let pix = |(x, y): (f32, f32)| ((x * 4.).round() as i32, (y * 4.).round() as i32);
    let line = |c: &mut Canvas<'_>, a, b, col| {
        let (a, b) = (pix(a), pix(b));
        c.line(a.0, a.1, b.0, b.1, col);
    };
    let gold = 0xd1ac83;
    let teal = 0x91ccc8;
    let plate = |c: &mut Canvas<'_>, at| {
        let (x, y) = pix(at);
        c.rect(x - 10, y - 6, 20, 12, 0x192633);
        c.line(x - 9, y - 5, x + 9, y - 5, gold);
        c.rect(x - 4, y - 1, 8, 4, teal);
    };
    let label = match r.workshop_h.cue() {
        Some(CueH::Load { a, b, .. }) => {
            if let (Some(a), Some(b)) = (r.enemies.get(a), r.enemies.get(b)) {
                line(&mut c, (a.x, a.y - 7.), (b.x, b.y - 7.), gold);
                plate(&mut c, (a.x, a.y - 7.));
                plate(&mut c, (b.x, b.y - 7.));
            }
            "ПРОТИВОВЕС: ДВА ТЕЛА"
        }
        Some(CueH::SmokeStart { at, .. }) => {
            plate(&mut c, at);
            "ПОСТАВЬ ВТОРУЮ ОПОРУ"
        }
        Some(CueH::SmokeLine { a, b, .. }) => {
            for i in (0..18).step_by(2) {
                let q = |t: f32| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                line(&mut c, q(i as f32 / 18.), q((i + 1) as f32 / 18.), teal);
                line(
                    &mut c,
                    q(i as f32 / 18. + 0.015),
                    q((i + 1) as f32 / 18. + 0.015),
                    0x607c80,
                );
            }
            plate(&mut c, a);
            plate(&mut c, b);
            "ДЫМ: ВНЕ ПРИЦЕЛА"
        }
        Some(CueH::Brake {
            barrel,
            pad,
            budget,
            ..
        }) => {
            if let Some(p) = r.props.get(barrel) {
                line(&mut c, pad, (p.x, p.y), gold);
            }
            plate(&mut c, pad);
            let (x, y) = pix(pad);
            c.rect(x - 12, y + 8, budget as i32, 2, teal);
            "СТОЙ НА ПЕДАЛИ"
        }
        Some(CueH::SkidArm { at, .. }) => {
            plate(&mut c, at);
            "ВЫСТРЕЛИ В ПЛИТУ"
        }
        Some(CueH::Skid { at, tangent, .. }) => {
            plate(&mut c, at);
            for off in [-7., 0., 7.] {
                let a = (at.0 + tangent.1 * off, at.1 - tangent.0 * off);
                line(
                    &mut c,
                    (a.0 - tangent.0 * 10., a.1 - tangent.1 * 10.),
                    (a.0 + tangent.0 * 10., a.1 + tangent.1 * 10.),
                    teal,
                )
            }
            "ПОЛОСА СКОЛЬЖЕНИЯ"
        }
        None if r.workshop_h.cooldown() > 0 => "ПЕРЕЗАРЯДКА",
        None => id.spec().name,
    };
    font::rect(out, 9, 190, 160, 11, 0x202c34);
    font::label(out, &format!("{bind}: {label}"), 14, 192, 1, 0xefd1a5);
}

fn sigil_i(out: &mut [u8], id: I, x: i32, y: i32) {
    let r = crate::font::rect;
    let brass = 0xdab078;
    let mint = 0x9adace;
    r(out, x, y, 12, 11, 0x19232e);
    match id {
        I::Walk => {
            for a in [1, 8] {
                r(out, x + a, y + 2, 3, 7, brass);
            }
            r(out, x + 3, y + 5, 6, 2, mint);
        }
        I::Mount => {
            r(out, x + 2, y + 6, 2, 4, brass);
            r(out, x + 8, y + 6, 2, 4, brass);
            r(out, x + 1, y + 4, 10, 2, mint);
            r(out, x + 5, y + 1, 2, 3, brass);
        }
        I::Insulate => {
            for a in [3, 7] {
                r(out, x + a, y + 1, 2, 3, brass);
                r(out, x + a, y + 7, 2, 3, brass);
            }
            r(out, x + 2, y + 5, 8, 1, mint);
        }
        I::Fork => {
            r(out, x + 2, y + 2, 8, 2, brass);
            r(out, x + 5, y + 3, 2, 6, mint);
            r(out, x + 3, y + 8, 6, 1, brass);
        }
    }
}
fn combat_i(out: &mut [u8], r: &Run, bind: &str) {
    use crate::{font, hi_canvas::Canvas};
    let Some(id) = r.workshop_i.selected() else {
        return;
    };
    let mut c = Canvas::new(out);
    let p = |(x, y): (f32, f32)| ((x * 4.).round() as i32, (y * 4.).round() as i32);
    let line = |c: &mut Canvas<'_>, a, b, col| {
        let (a, b) = (p(a), p(b));
        c.line(a.0, a.1, b.0, b.1, col);
    };
    let gold = 0xd6a773;
    let mint = 0x9edccf;
    let rail = |c: &mut Canvas<'_>, at, col| {
        let (x, y) = p(at);
        c.rect(x - 13, y - 6, 26, 12, 0x17252f);
        c.line(x - 11, y - 5, x + 11, y - 5, col);
        c.line(x - 11, y + 5, x + 11, y + 5, col);
    };
    let msg = match r.workshop_i.cue() {
        Some(CueI::First { at, .. }) => {
            rail(&mut c, at, gold);
            "ПОСТАВЬ ВЫХОД"
        }
        Some(CueI::Walk { a, b, axis, .. }) => {
            line(&mut c, a, b, gold);
            rail(&mut c, a, mint);
            rail(&mut c, b, gold);
            line(
                &mut c,
                (a.0 - axis.0 * 7., a.1 - axis.1 * 7.),
                (a.0 + axis.0 * 7., a.1 + axis.1 * 7.),
                mint,
            );
            "ШАГ В ПЕРВУЮ ДУГУ"
        }
        Some(CueI::Mount { at, .. }) => {
            rail(&mut c, at, mint);
            "СТАНИНА ЖДЁТ ЛУЧ"
        }
        Some(CueI::Cut { x, y, .. }) => {
            if let Some(h) = r
                .hazards
                .iter()
                .find(|h| h.kind == 2 && (h.x - x).abs() < 0.25)
            {
                for shift in [-GAP_HALF, GAP_HALF] {
                    line(
                        &mut c,
                        (x - h.radius - 6., y + shift),
                        (x + h.radius + 6., y + shift),
                        mint,
                    );
                }
            }
            "СВОБОДНЫЙ ЗАЗОР"
        }
        Some(CueI::Fork { a, b, .. }) => {
            if let (Some(a), Some(b)) = (r.enemies.get(a), r.enemies.get(b)) {
                line(&mut c, (a.x, a.y - 7.), (b.x, b.y - 7.), gold);
                for e in [a, b] {
                    line(
                        &mut c,
                        (e.x, e.y),
                        (e.x + e.attack_dir.0 * 16., e.y + e.attack_dir.1 * 16.),
                        mint,
                    );
                }
            }
            "ПРИЦЕЛЫ ПЕРЕКИНУТЫ"
        }
        None if r.workshop_i.cooldown() > 0 => "ПЕРЕЗАРЯДКА",
        None => id.spec().name,
    };
    font::rect(out, 9, 190, 162, 11, 0x202c34);
    font::label(out, &format!("{bind}: {msg}"), 14, 192, 1, 0xefd1a5);
}

fn sigil_j(out: &mut [u8], id: J, x: i32, y: i32) {
    let r = crate::font::rect;
    let brass = 0xdab17d;
    let mint = 0x92d8d0;
    r(out, x, y, 12, 11, 0x17252f);
    match id {
        J::Sling => {
            r(out, x + 2, y + 2, 8, 2, brass);
            r(out, x + 3, y + 3, 2, 6, mint);
            r(out, x + 3, y + 7, 6, 2, mint);
        }
        J::Ratchet => {
            r(out, x + 2, y + 2, 3, 7, brass);
            r(out, x + 7, y + 2, 3, 7, mint);
            r(out, x + 3, y + 4, 5, 2, brass);
        }
        J::Lens => {
            r(out, x + 2, y + 2, 8, 7, brass);
            r(out, x + 3, y + 3, 6, 5, 0x17252f);
            r(out, x + 5, y + 4, 2, 3, mint);
        }
        J::Sled => {
            r(out, x + 1, y + 7, 10, 2, mint);
            r(out, x + 2, y + 5, 7, 2, brass);
            r(out, x + 4, y + 3, 5, 2, brass);
        }
    }
}
fn combat_j(out: &mut [u8], r: &Run, bind: &str) {
    use crate::{font, hi_canvas::Canvas};
    let Some(id) = r.workshop_j.selected() else {
        return;
    };
    let mut c = Canvas::new(out);
    let p = |(x, y): (f32, f32)| ((x * 4.).round() as i32, (y * 4.).round() as i32);
    let line = |c: &mut Canvas<'_>, a, b, col| {
        let (a, b) = (p(a), p(b));
        c.line(a.0, a.1, b.0, b.1, col);
    };
    let gold = 0xdab17d;
    let mint = 0x92d8d0;
    let tag = |c: &mut Canvas<'_>, at| {
        let (x, y) = p(at);
        c.rect(x - 10, y - 7, 20, 14, 0x17252f);
        c.line(x - 11, y - 6, x + 11, y - 6, gold);
        c.rect(x - 3, y - 2, 6, 3, mint);
    };
    let msg = match r.workshop_j.cue() {
        Some(CueJ::Sling { at, axis, used, .. }) => {
            tag(&mut c, at);
            line(&mut c, at, (at.0 + axis.0 * 14., at.1 + axis.1 * 14.), mint);
            if used {
                "ГРАВИТАЦИЯ ВЕДЁТ ВБОК"
            } else {
                "ЖДУ РЕАЛЬНУЮ ТЯГУ"
            }
        }
        Some(CueJ::Plate { at, .. }) => {
            tag(&mut c, at);
            "СТЯЖКА ЖДЁТ ПРОМАХ"
        }
        Some(CueJ::Catch { target, at, .. }) => {
            if let Some(e) = r.enemies.get(target) {
                tag(&mut c, at);
                line(&mut c, at, (e.x, e.y), mint);
            }
            "ШАГ ВРАГА СТЯНУТ"
        }
        Some(CueJ::Lens { at, .. }) => {
            tag(&mut c, at);
            let (x, y) = p(at);
            c.poly(&[(x - 16, y), (x, y - 12), (x + 16, y), (x, y + 12)], gold);
            c.rect(x - 2, y - 3, 5, 7, mint);
            "ФОКУС ЖДЁТ ЗАКЛИНАНИЕ"
        }
        Some(CueJ::Sled { axis, .. }) => {
            let mut here = (r.px, r.py);
            here.0 += axis.0 * 5.;
            here.1 += axis.1 * 5.;
            line(
                &mut c,
                here,
                (here.0 + axis.0 * 15., here.1 + axis.1 * 15.),
                mint,
            );
            "ОТКАТ ОТ ОДНОГО УДАРА"
        }
        None if r.workshop_j.cooldown() > 0 => "ПЕРЕЗАРЯДКА",
        None => id.spec().name,
    };
    font::rect(out, 9, 190, 166, 11, 0x202c34);
    font::label(out, &format!("{bind}: {msg}"), 14, 192, 1, 0xefd1a5);
}
