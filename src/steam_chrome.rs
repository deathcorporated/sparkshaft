// SPDX-License-Identifier: GPL-3.0-only
//! Native chrome around the 384×216 interface. The ornament never touches
//! the content plane, captions, or the arena's spell bar.
use crate::font;

const W: i32 = 384;
const H: i32 = 216;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Panel {
    Town,
    Grimoire,
    Arena,
    Settings,
}

#[derive(Clone, Copy)]
struct Metal {
    backing: u32,
    shade: u32,
    face: u32,
    shine: u32,
    signal: u32,
}
impl Panel {
    fn metal(self) -> Metal {
        match self {
            Self::Town => Metal {
                backing: 0x2d2332,
                shade: 0x674338,
                face: 0x9b6549,
                shine: 0xc89262,
                signal: 0xe9a46c,
            },
            Self::Grimoire => Metal {
                backing: 0x332332,
                shade: 0x69403f,
                face: 0xa96d53,
                shine: 0xd7a37b,
                signal: 0xba9fc5,
            },
            Self::Arena => Metal {
                backing: 0x262638,
                shade: 0x654a46,
                face: 0x966b58,
                shine: 0xba987a,
                signal: 0xe8a878,
            },
            Self::Settings => Metal {
                backing: 0x263039,
                shade: 0x544e49,
                face: 0x917463,
                shine: 0xc8a788,
                signal: 0x9bbdb3,
            },
        }
    }
}

struct Frame<'a> {
    out: &'a mut [u8],
    panel: Panel,
    metal: Metal,
}
impl Frame<'_> {
    fn p(&mut self, x: i32, y: i32, color: u32) {
        let safe = y < 5 || self.panel != Panel::Arena && (!(6..W - 6).contains(&x) || y >= H - 4);
        if !safe || !(0..W).contains(&x) || !(0..H).contains(&y) {
            return;
        }
        font::rect(self.out, x, y, 1, 1, color);
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        for py in y..y + h {
            for px in x..x + w {
                self.p(px, py, color);
            }
        }
    }
    fn cap(&mut self, right: bool, bottom: bool, phase: u32) {
        let x = |p: i32| if right { W - 1 - p } else { p };
        let y = |p: i32| if bottom { H - 1 - p } else { p };
        let m = self.metal;
        let width = match self.panel {
            Panel::Town => 26,
            Panel::Grimoire => 21,
            Panel::Arena => 17,
            Panel::Settings => 19,
        };
        // Stepped copper seam. A cap is thicker where it turns the corner.
        for u in 1..=width {
            self.p(x(u), y(1), m.backing);
            self.p(x(u), y(2), m.shade);
            if u < width - 2 {
                self.p(x(u), y(3), m.face);
            }
            if u < 9 {
                self.p(x(u), y(4), m.shine);
            }
        }
        if self.panel != Panel::Arena {
            for v in 3..=17 {
                self.p(x(1), y(v), m.backing);
                self.p(x(2), y(v), m.shade);
                self.p(x(3), y(v), m.face);
                if v <= 9 {
                    self.p(x(4), y(v), m.shine);
                }
            }
        }
        let valve = if phase == 1 { m.signal } else { m.shine };
        for (u, v, col) in [
            (3, 2, m.backing),
            (4, 2, valve),
            (3, 3, m.shine),
            (4, 3, m.shade),
            (width - 4, 2, m.shine),
            (width - 5, 3, m.backing),
        ] {
            self.p(x(u), y(v), col);
        }
        if font::density(self.out) == 4 {
            let from = (x(2).min(x(width - 1)) * 4, y(2) * 4 + 1);
            let to = (x(2).max(x(width - 1)) * 4, from.1);
            font::native_line(self.out, 4, from, to, 1, m.shine);
            let a = x(4) * 4 + 2;
            let b = y(3) * 4;
            font::native_line(self.out, 4, (a - 3, b + 3), (a + 3, b - 3), 2, valve);
        }
    }
}

/// Add restrained mechanical edges and corner fittings without obscuring
/// game information. Reduced mode renders the deterministic unlit frame.
pub fn decorate(out: &mut [u8], panel: Panel, tick: u32, reduced: bool) {
    if out.len() < (W * H * 4) as usize {
        return;
    }
    let metal = panel.metal();
    let mut f = Frame { out, panel, metal };
    let phase = if reduced { 0 } else { (tick / 24) % 4 };
    f.cap(false, false, phase);
    f.cap(true, false, if reduced { 0 } else { (phase + 2) % 4 });
    if panel == Panel::Arena {
        return;
    }
    f.cap(false, true, if reduced { 0 } else { (phase + 1) % 4 });
    f.cap(true, true, if reduced { 0 } else { (phase + 3) % 4 });
    match panel {
        Panel::Town => {
            // Side boiler conduits. Their breaks imply elbows rather than a full neon border.
            for x in [2, W - 4] {
                for (y, l) in [(25, 31), (66, 28), (125, 23), (155, 32)] {
                    f.rect(x, y, 2, l, metal.shade);
                    f.rect(x + 1, y + 1, 1, l - 2, metal.face);
                    f.rect(x - 1, y + l - 3, 4, 2, metal.backing);
                    f.p(x, y + l - 2, metal.shine);
                }
            }
        }
        Panel::Grimoire => {
            // Offset spine clamps and ink-dark corner plates.
            for y in [27, 61, 97, 135, 174] {
                f.rect(1, y, 4, 7, metal.shade);
                f.rect(2, y + 2, 2, 3, metal.face);
                f.p(2, y + 2, metal.shine);
                f.rect(W - 4, y + 5, 3, 2, metal.face);
                f.p(W - 3, y + 5, metal.shine);
            }
        }
        Panel::Settings => {
            // Calibration strips. The small pilot steps through the ticks when active.
            for j in 0..9 {
                let y = 64 + j * 9;
                f.rect(1, y, 3, 1, metal.face);
                f.rect(W - 4, y, 3, 1, metal.face);
                if j % 4 == 0 {
                    f.p(4, y, metal.shine);
                    f.p(W - 5, y, metal.shine);
                }
                if j == 4 + phase as i32 {
                    f.p(2, y, if reduced { metal.shine } else { metal.signal });
                }
            }
        }
        Panel::Arena => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_intended_margins_change_and_arena_bottom_is_untouched() {
        for panel in [Panel::Town, Panel::Grimoire, Panel::Arena, Panel::Settings] {
            let baseline = vec![17; (W * H * 4) as usize];
            let mut out = baseline.clone();
            decorate(&mut out, panel, u32::MAX, false);
            assert_ne!(out, baseline);
            for y in 0..H {
                for x in 0..W {
                    let i = ((y * W + x) * 4) as usize;
                    let safe =
                        y < 5 || panel != Panel::Arena && (!(6..W - 6).contains(&x) || y >= H - 4);
                    if !safe {
                        assert_eq!(out[i..i + 4], baseline[i..i + 4], "{panel:?}: {x},{y}");
                    }
                }
            }
        }
    }
    #[test]
    fn reduced_freezes_all_ticking_and_rejects_short_views() {
        for panel in [Panel::Town, Panel::Grimoire, Panel::Arena, Panel::Settings] {
            let mut a = vec![0; (W * H * 4) as usize];
            let mut b = a.clone();
            let mut c = a.clone();
            decorate(&mut a, panel, 0, true);
            decorate(&mut b, panel, 24, true);
            decorate(&mut c, panel, 24, false);
            assert_eq!(a, b);
            assert_ne!(a, c);
        }
        let mut bad = [19; 8];
        decorate(&mut bad, Panel::Town, 30, false);
        assert_eq!(bad, [19; 8]);
    }
}
