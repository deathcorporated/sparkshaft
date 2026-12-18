// SPDX-License-Identifier: GPL-3.0-only
use crate::hi_canvas::{self, Canvas};
use sparkshaft::delve::supercraft_wave_a::{Cue, RecipeId};
pub(crate) fn sigil(out: &mut [u8], id: RecipeId, at: (f32, f32), size: f32) {
    if !hi_canvas::is_native(out) {
        return;
    }
    let mut c = Canvas::new(out);
    let (x, y) = ((at.0 * 4.) as i32, (at.1 * 4.) as i32);
    let u = (size.clamp(4., 36.) * 4.) as i32;
    let d = u / 4;
    let amber = 0xc58951;
    let light = 0xffd18b;
    let aqua = 0x82d0cc;
    c.ellipse(x, y, u, u, 0x1a1724);
    use RecipeId::*;
    match id {
        Discharger => {
            for k in [-1, 1] {
                c.line(x - d, y - k * d * 3, x + d, y - k * d, amber);
            }
            c.poly(
                &[
                    (x - d * 2, y - d),
                    (x + d * 3, y - d),
                    (x + d, y + d),
                    (x - d * 3, y + d),
                ],
                aqua,
            );
            c.line(x - d * 2, y, x + d * 2, y, light);
        }
        Interferometer => {
            for k in [-1, 1] {
                c.poly(
                    &[
                        (x, y),
                        (x + k * d * 3, y - d * 2),
                        (x + k * d * 2, y - d * 3),
                    ],
                    aqua,
                );
                c.poly(
                    &[
                        (x, y),
                        (x + k * d * 3, y + d * 2),
                        (x + k * d * 2, y + d * 3),
                    ],
                    amber,
                );
            }
            c.ellipse(x, y, d, d, light);
        }
        ReturnPress => {
            c.rect(x - u / 2, y - u / 2, u, u / 4, amber);
            c.rect(x - u / 3, y, u * 2 / 3, u / 5, light);
            c.poly(&[(x - d, y + d), (x + d, y + d), (x, y + 3 * d)], aqua);
            c.line(x - d * 3, y - d * 3, x - d * 3, y + d * 2, amber);
            c.line(x + d * 3, y - d * 3, x + d * 3, y + d * 2, amber);
        }
        Pendulum => {
            c.line(x - d * 2, y - d * 2, x + d * 2, y - d * 2, amber);
            c.line(x, y - d * 2, x - d, y + d, light);
            c.line(x, y - d * 2, x + d * 2, y + d, aqua);
            c.ellipse(x - d, y + d, d, d, amber);
            c.ellipse(x + d * 2, y + d, d, d, aqua);
        }
    }
}
pub(crate) fn cue(out: &mut [u8], cue: Cue) {
    if !hi_canvas::is_native(out) {
        return;
    }
    let (x, y) = cue.point;
    let mut c = Canvas::new(out);
    for k in (0..48).step_by(2) {
        let a = k as f32 * std::f32::consts::TAU / 48.;
        c.rect(
            ((x + cue.radius * a.cos()) * 4.) as i32,
            ((y + cue.radius * a.sin()) * 4.) as i32,
            3,
            2,
            0x82d0cc,
        );
    }
    sigil(out, cue.id, cue.point, 6.);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn different_recipe_shapes_and_static_hint() {
        let mut masks = std::collections::HashSet::new();
        for id in RecipeId::ALL {
            let mut raster = vec![0; hi_canvas::WIDTH * hi_canvas::HEIGHT * 4];
            let mut c = Cue {
                id,
                point: (192., 108.),
                ticks: 30,
                radius: 20.,
            };
            cue(&mut raster, c);
            assert!(masks.insert(raster.clone()));
            c.ticks = 11;
            let mut low = raster.clone();
            low.fill(0);
            cue(&mut low, c);
            assert_eq!(raster, low);
        }
    }
}
