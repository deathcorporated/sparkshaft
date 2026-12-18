// SPDX-License-Identifier: GPL-3.0-only
use super::{
    Run,
    shelf_kernel::{Catalog, Shelf as Kernel},
};
use sparkshaft::delve::masterwork_f::{Cue, Id};
pub(super) const FILE: &str = "master-wave-f-v1.txt";
pub(super) type Shelf = Kernel<Id>;
impl Catalog for Id {
    const ALL: &'static [Self] = &Id::ALL;
    const FILE: &'static str = FILE;
    const HEADER: &'static str = "sparkshaft-master-wave-f-v1";
    const CREDIT: u16 = 31;
    const DISABLED: &'static str = "ЖУРНАЛ F НЕ ЧИТАЕТСЯ";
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
        r.equip_workshop_f(id);
        if id.is_some() {
            r.equip_workshop_e(None);
            r.equip_workshop_d(None);
            r.equip_workshop_c(None);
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
        Id::Winch => {
            r(out, x + 2, y + 2, 8, 5, brass);
            r(out, x + 4, y + 3, 4, 3, slate);
            r(out, x + 7, y + 5, 2, 5, mint);
        }
        Id::Collar => {
            r(out, x + 1, y + 2, 10, 2, brass);
            r(out, x + 2, y + 4, 8, 3, mint);
            r(out, x + 4, y + 6, 4, 3, brass);
        }
        Id::Coupler => {
            for (a, b) in [(1, 2), (8, 6)] {
                r(out, x + a, y + b, 3, 3, brass);
            }
            r(out, x + 3, y + 5, 5, 2, mint);
        }
        Id::Vent => {
            for a in [2, 5, 8] {
                r(out, x + a, y + 2, 2, 7, brass);
            }
            r(out, x + 1, y + 4, 10, 2, mint);
        }
    }
}
pub(super) fn combat(out: &mut [u8], r: &Run, bind: &str) {
    use crate::{font, hi_canvas::Canvas};
    let Some(id) = r.workshop_f.selected() else {
        return;
    };
    let mut c = Canvas::new(out);
    let p = |(x, y): (f32, f32)| ((x * 4.).round() as i32, (y * 4.).round() as i32);
    let teal = 0x9bded0;
    let brass = 0xdbab77;
    let line = |c: &mut Canvas<'_>, a, b, color| {
        let (a, b) = (p(a), p(b));
        c.line(a.0, a.1, b.0, b.1, color);
    };
    let dot = |c: &mut Canvas<'_>, at: (f32, f32)| {
        let (x, y) = p(at);
        c.rect(x - 7, y - 6, 14, 12, 0x17252f);
        c.line(x - 7, y - 6, x + 7, y - 6, brass);
        c.rect(x - 3, y - 2, 7, 5, teal);
    };
    let prop = |n| -> Option<(f32, f32)> {
        let p: &sparkshaft::delve::Prop = r.props.get(n)?;
        Some((p.x, p.y))
    };
    let label = match r.workshop_f.cue() {
        Some(Cue::Tether { barrel }) => {
            if let Some(at) = prop(barrel) {
                line(&mut c, at, (r.px, r.py), brass);
                dot(&mut c, at);
            }
            "ТРОС / ОТЦЕПИТЬ"
        }
        Some(Cue::Collar { barrel, axis }) => {
            if let Some(at) = prop(barrel) {
                for side in [-1., 1.] {
                    let a = (
                        axis.0 * 0.82 - axis.1 * 0.572 * side,
                        axis.1 * 0.82 + axis.0 * 0.572 * side,
                    );
                    line(
                        &mut c,
                        (at.0 + a.0 * 9., at.1 + a.1 * 9.),
                        (at.0 + a.0 * 38., at.1 + a.1 * 38.),
                        teal,
                    );
                }
                dot(&mut c, at);
            }
            "СЕКТОР ПОД ЗАЩИТОЙ"
        }
        Some(Cue::CableStart { barrel }) => {
            if let Some(at) = prop(barrel) {
                line(&mut c, at, (r.px, r.py), brass);
                dot(&mut c, at);
            }
            "ПРИЦЕПИ КЛАПАН"
        }
        Some(Cue::Cable { barrel, valve }) => {
            if let (Some(a), Some(b)) = (prop(barrel), prop(valve)) {
                line(&mut c, a, b, teal);
                dot(&mut c, a);
                dot(&mut c, b);
            }
            "БОЧКА ПУСТИТ КЛАПАН"
        }
        Some(Cue::Vent { index, .. }) => {
            if let Some(at) = prop(index) {
                dot(&mut c, at);
            }
            "ПАРОВАЯ ШИРМА ПОВЁРНУТА"
        }
        None if r.workshop_f.cooldown() > 0 => "ПЕРЕЗАРЯДКА",
        None if id == Id::Vent => "ЦЕЛЬСЯ ВВЕРХ ИЛИ ВНИЗ",
        None => id.spec().name,
    };
    font::rect(out, 9, 190, 161, 11, 0x202c34);
    font::label(out, &format!("{bind}: {label}"), 14, 192, 1, 0xefd1a5);
}
