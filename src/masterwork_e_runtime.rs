// SPDX-License-Identifier: GPL-3.0-only
use super::{
    Run,
    shelf_kernel::{Catalog, Shelf as Kernel},
};
use sparkshaft::delve::masterwork_e::{Cue, Id};
pub(super) const FILE: &str = "master-wave-e-v1.txt";
pub(super) type Shelf = Kernel<Id>;
impl Catalog for Id {
    const ALL: &'static [Self] = &Id::ALL;
    const FILE: &'static str = FILE;
    const HEADER: &'static str = "sparkshaft-master-wave-e-v1";
    const CREDIT: u16 = 31;
    const DISABLED: &'static str = "ЖУРНАЛ E НЕ ЧИТАЕТСЯ";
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
        r.equip_workshop_e(id);
        if id.is_some() {
            r.equip_workshop_c(None);
            r.equip_workshop_d(None);
            r.equip_wave_b(None, &Default::default());
        }
    }
}

pub(super) fn sigil(out: &mut [u8], id: Id, x: i32, y: i32) {
    use crate::font::rect as r;
    let brass = 0xd7a36c;
    let mint = 0x9ce1d3;
    let slate = 0x17252f;
    r(out, x, y, 12, 11, slate);
    match id {
        Id::Signal => {
            r(out, x + 5, y + 1, 2, 9, brass);
            r(out, x + 1, y + 2, 10, 2, mint);
            for a in [x + 2, x + 8] {
                r(out, a, y + 6, 2, 3, mint);
            }
        }
        Id::Clamp => {
            r(out, x + 2, y + 2, 8, 7, brass);
            r(out, x + 4, y + 4, 6, 3, slate);
            r(out, x + 6, y + 4, 4, 1, mint);
        }
        Id::Aperture => {
            for a in [x + 2, x + 8] {
                r(out, a, y + 2, 2, 7, brass);
            }
            r(out, x + 1, y + 5, 10, 1, mint);
        }
        Id::Arc => {
            r(out, x + 1, y + 7, 10, 2, brass);
            r(out, x + 3, y + 3, 6, 3, brass);
            r(out, x + 2, y + 6, 2, 2, mint);
            r(out, x + 8, y + 6, 2, 2, mint);
        }
    }
}

pub(super) fn combat(out: &mut [u8], r: &Run, bind: &str) {
    use crate::{font, hi_canvas::Canvas};
    let Some(id) = r.workshop_e.selected() else {
        return;
    };
    let mut c = Canvas::new(out);
    let p = |(x, y): (f32, f32)| ((x * 4.).round() as i32, (y * 4.).round() as i32);
    let teal = 0x96d9d2;
    let brass = 0xcf9662;
    let mark = |c: &mut Canvas<'_>, q, ready| {
        let (x, y) = p(q);
        c.rect(x - 9, y - 6, 18, 12, 0x1d2a36);
        c.line(x - 8, y - 6, x + 8, y - 6, brass);
        c.rect(x - 4, y - 2, 9, 5, if ready { teal } else { brass });
    };
    let line = |c: &mut Canvas<'_>, a, b, color| {
        let (a, b) = (p(a), p(b));
        c.line(a.0, a.1, b.0, b.1, color);
    };
    let label = match r.workshop_e.cue() {
        Some(Cue::Signal {
            at, pads, touched, ..
        }) => {
            line(&mut c, pads[0], at, brass);
            line(&mut c, at, pads[1], brass);
            for (n, q) in pads.into_iter().enumerate() {
                mark(&mut c, q, touched & (1 << n) != 0);
            }
            if touched == 3 {
                "СЕМАФОР: ЖДУ СНАРЯД"
            } else {
                "ШАГНИ НА ДВА КОНТАКТА"
            }
        }
        Some(Cue::Clamp { at, .. }) => {
            let (x, y) = p(at);
            c.poly(
                &[
                    (x - 17, y - 10),
                    (x + 14, y - 10),
                    (x + 18, y),
                    (x + 14, y + 10),
                    (x - 17, y + 10),
                ],
                brass,
            );
            c.rect(x - 10, y - 6, 20, 11, 0x1d2a36);
            c.line(x - 4, y, x + 13, y, teal);
            "УДАР КЛИНКОМ У СКОБЫ"
        }
        Some(Cue::Gate { at, axis, .. }) => {
            for dir in [-1., 1.] {
                mark(
                    &mut c,
                    (at.0 - axis.1 * 6. * dir, at.1 + axis.0 * 6. * dir),
                    true,
                );
            }
            line(&mut c, at, (at.0 + axis.0 * 14., at.1 + axis.1 * 14.), teal);
            "ПУЛЯ В УЗКУЮ АПЕРТУРУ"
        }
        Some(Cue::Arc {
            at,
            pads,
            target,
            touched,
            ..
        }) => {
            line(&mut c, at, target, brass);
            mark(&mut c, pads[0], touched == 1);
            mark(&mut c, pads[1], false);
            let (x, y) = p(target);
            c.line(x - 8, y - 8, x + 8, y + 8, teal);
            c.line(x - 8, y + 8, x + 8, y - 8, teal);
            if touched == 1 {
                "ВТОРОЙ КОНТАКТ"
            } else {
                "ПЕРВЫЙ КОНТАКТ"
            }
        }
        None if r.workshop_e.cooldown() > 0 => "ПЕРЕЗАРЯДКА",
        None => id.spec().name,
    };
    font::rect(out, 9, 190, 154, 11, 0x202c34);
    font::label(out, &format!("{bind}: {label}"), 14, 192, 1, 0xefd1a5);
}
