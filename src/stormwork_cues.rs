// SPDX-License-Identifier: GPL-3.0-only
use sparkshaft::delve::{Run, ranged_stormwork};
use sparkshaft::gun_catalog::Motion;

pub(super) fn render(out: &mut [u8], r: &Run) {
    use crate::hi_canvas::{self, Canvas};
    if !hi_canvas::is_native(out) {
        return;
    }
    let mut c = Canvas::new(out);
    let p = |(x, y): (f32, f32)| ((x * 4.).round() as i32, (y * 4.).round() as i32);
    if ranged_stormwork::index(r.active_gun_id()) == Some(1) {
        for f in r
            .props
            .iter()
            .filter(|p| p.kind == sparkshaft::delve::VENT && p.spent)
        {
            let (x, y) = p((f.x, f.y));
            c.ellipse(x, y + 4, 67, 51, 0x264552);
            c.ellipse(x, y + 4, 55, 41, 0x2c5661);
            c.line(x - 47, y - 3, x - 23, y - 3, 0x5c9e9f);
            c.line(x + 12, y + 21, x + 43, y + 21, 0x7bb3ad);
        }
    }
    if ranged_stormwork::index(r.active_gun_id()) == Some(7)
        && r.mode == sparkshaft::delve::Mode::Fight
    {
        let (x, y) = sparkshaft::delve_layout::EXIT;
        let (x, y) = ((x as f32 * 4.) as i32, ((y + 15) as f32 * 4.) as i32);
        for j in -3i32..=3 {
            let a = x + j * 25;
            c.rect(a - 3, y - 3, 7, 2, 0xbca279);
        }
    }
    for t in r.storm_traces() {
        let (a, b) = (p(t.at), p(t.end));
        let color = match t.kind {
            Motion::StormLamp => 0xf3dd98,
            Motion::StormDrip => 0x8bc8ca,
            Motion::StormRail => 0xc5a6ef,
            Motion::StormSteam => 0xd6af88,
            Motion::StormOrbit => 0xa9aad9,
            Motion::StormSpan => 0xb7d090,
            Motion::StormWait => 0xe5bd83,
            _ => 0xb2dbda,
        };
        c.line(a.0, a.1, b.0, b.1, color);
        let dot = |c: &mut Canvas<'_>, q: (i32, i32)| {
            c.rect(q.0 - 3, q.1 - 3, 7, 7, 0x263544);
            c.rect(q.0 - 1, q.1 - 1, 3, 3, color);
        };
        dot(&mut c, a);
        dot(&mut c, b);
    }
}
