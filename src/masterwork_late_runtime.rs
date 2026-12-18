// SPDX-License-Identifier: GPL-3.0-only
//! Shared catalogue and one exclusive equipment choice for workshop G–J.
use super::{
    Run,
    shelf_kernel::{Catalog, Shelf as Kernel},
};
use sparkshaft::delve::masterwork_g::{Cue, Id as G};
pub(super) const FILE: &str = "master-workshop-late-v1.txt";
pub(super) type Shelf = Kernel<Id>;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Id {
    G(G),
}
pub(super) const SHEET_G: [Id; 4] = [
    Id::G(G::Chute),
    Id::G(G::Swap),
    Id::G(G::Counter),
    Id::G(G::Hinge),
];
impl Id {
    pub(super) fn spec(self) -> (&'static str, &'static str, u16, usize, u8) {
        match self {
            Self::G(id) => {
                let s = id.spec();
                (s.name, s.desc, s.price, s.depth, s.proof)
            }
        }
    }
    pub(super) fn from_run(r: &Run) -> Option<Self> {
        r.workshop_g.selected().map(Self::G)
    }
}
impl Catalog for Id {
    const ALL: &'static [Self] = &SHEET_G;
    const ROWS: usize = 16;
    const FILE: &'static str = FILE;
    const HEADER: &'static str = "sparkshaft-master-workshop-late-v1";
    const CREDIT: u16 = 31;
    const DISABLED: &'static str = "ЖУРНАЛ НЕ ЧИТАЕТСЯ";
    fn code(self) -> u8 {
        match self {
            Self::G(id) => id as u8,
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
        let g = id.map(|Self::G(id)| id);
        r.equip_workshop_g(g);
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
    let Id::G(id) = id;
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
