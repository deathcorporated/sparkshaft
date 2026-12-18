// SPDX-License-Identifier: GPL-3.0-only
use super::{
    Run,
    shelf_kernel::{Catalog, Shelf as Kernel},
};
use sparkshaft::delve::masterwork_d::{Cue, Id};
pub(super) const FILE: &str = "master-wave-d-v1.txt";
pub(super) type Shelf = Kernel<Id>;
impl Catalog for Id {
    const ALL: &'static [Self] = &Id::ALL;
    const FILE: &'static str = FILE;
    const HEADER: &'static str = "sparkshaft-master-wave-d-v1";
    const CREDIT: u16 = 30;
    const DISABLED: &'static str = "ЖУРНАЛ D НЕ ЧИТАЕТСЯ";
    fn code(self) -> u8 {
        self as u8
    }
    fn from_code(n: u8) -> Option<Self> {
        Self::from_code(n)
    }
    fn price(self) -> u16 {
        self.spec().price
    }
    fn depth(self) -> usize {
        self.spec().depth
    }
    fn equipment(r: &mut Run, id: Option<Self>) {
        r.equip_workshop_d(id);
        if id.is_some() {
            r.equip_workshop_c(None);
            r.equip_wave_b(None, &Default::default());
        }
    }
}

pub(super) fn sigil(out: &mut [u8], id: Id, x: i32, y: i32) {
    use crate::font;
    let r = font::rect;
    let brass = 0xd7a368;
    let mint = 0x9edfd7;
    let coal = 0x15212d;
    r(out, x, y, 12, 11, coal);
    match id {
        Id::Coil => {
            for k in [2, 5, 8] {
                r(out, x + k, y + 2, 2, 7, brass);
            }
            r(out, x + 1, y + 4, 10, 2, mint);
        }
        Id::Wedge => {
            r(out, x + 1, y + 8, 10, 2, brass);
            r(out, x + 3, y + 6, 7, 2, brass);
            r(out, x + 5, y + 3, 4, 3, mint);
        }
        Id::Lantern => {
            r(out, x + 3, y + 2, 7, 7, brass);
            r(out, x + 5, y + 3, 3, 5, mint);
            r(out, x + 6, y + 1, 2, 1, mint);
        }
        Id::Delay => {
            r(out, x + 2, y + 2, 8, 7, brass);
            r(out, x + 3, y + 3, 6, 5, coal);
            r(out, x + 5, y + 3, 2, 4, mint);
            r(out, x + 6, y + 6, 2, 1, mint);
        }
    }
}
pub(super) fn combat(out: &mut [u8], r: &Run, bind: &str) {
    let Some(id) = r.workshop_d.selected() else {
        return;
    };
    use crate::{font, hi_canvas::Canvas};
    let mut c = Canvas::new(out);
    let p = |(x, y): (f32, f32)| ((x * 4.).round() as i32, (y * 4.).round() as i32);
    let mint = 0x9edfd7;
    let brass = 0xd39b6b;
    let hint = match r.workshop_d.cue() {
        Some(Cue::Aperture { at, normal, .. }) => {
            let (x, y) = p(at);
            let a = (-normal.1 * 34.) as i32;
            let b = (normal.0 * 34.) as i32;
            c.line(x + a, y + b, x - a, y - b, mint);
            for (u, v) in [(x + a, y + b), (x - a, y - b)] {
                c.rect(u - 3, v - 3, 7, 7, brass);
            }
            "ЛОВЛЮ СНАРЯД / СТОЙ"
        }
        Some(Cue::Captured { .. }) => {
            let (x, y) = p((r.px, r.py - 11.));
            c.poly(
                &[(x, y - 9), (x + 6, y - 1), (x, y + 9), (x - 6, y + 1)],
                mint,
            );
            "ВЫПУСТИТЬ ЗАРЯД"
        }
        Some(Cue::Wedge { at, .. }) => {
            let (x, y) = p(at);
            c.poly(
                &[
                    (x - 17, y + 9),
                    (x + 17, y + 9),
                    (x + 6, y - 11),
                    (x - 5, y - 11),
                ],
                brass,
            );
            c.line(x - 10, y + 4, x + 12, y + 4, mint);
            "ПЛИТА ЖДЁТ РЫВОК"
        }
        Some(Cue::Lamp { at, .. } | Cue::Committed { at, .. }) => {
            let (x, y) = p(at);
            c.rect(x - 9, y - 16, 18, 27, brass);
            c.rect(x - 6, y - 13, 12, 11, mint);
            c.line(x - 13, y + 10, x + 13, y + 10, brass);
            "ФОНАРЬ: ЛОЖНАЯ ЦЕЛЬ"
        }
        Some(Cue::DelayReady { target, .. }) => {
            if let Some(e) = r.enemies.get(target) {
                let (x, y) = p((e.x, e.y - 11.));
                c.rect(x - 9, y - 8, 18, 16, brass);
                c.rect(x - 6, y - 5, 12, 10, 0x15212d);
                c.line(x, y - 4, x, y + 1, mint);
                c.line(x, y + 1, x + 5, y + 2, mint);
            }
            "ЗАДЕРЖАТЬ ЗАМАХ"
        }
        None if r.workshop_d.cooldown() > 0 => "ПЕРЕЗАРЯДКА",
        None => id.spec().name,
    };
    font::rect(out, 9, 190, 154, 11, 0x202c34);
    font::label(out, &format!("{bind}: {hint}"), 14, 192, 1, 0xefd1a5);
}
