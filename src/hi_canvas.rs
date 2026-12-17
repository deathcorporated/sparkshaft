// SPDX-License-Identifier: GPL-3.0-only
pub const SCALE: i32 = 4;
pub const WIDTH: usize = 384 * SCALE as usize;
pub const HEIGHT: usize = 216 * SCALE as usize;
/// Keep a margin for window decorations and use an integer reduction
/// of the game plane on displays smaller than the native artwork.
pub fn fit_window(width: u32, height: u32) -> (u32, u32) {
    let scale = (width.saturating_sub(24) / 384)
        .min(height.saturating_sub(72) / 216)
        .clamp(1, SCALE as u32);
    (384 * scale, 216 * scale)
}
pub fn is_native(out: &[u8]) -> bool {
    out.len() == WIDTH * HEIGHT * 4
}
pub struct Canvas<'a> {
    out: &'a mut [u8],
}
impl<'a> Canvas<'a> {
    pub fn new(out: &'a mut [u8]) -> Self {
        Self { out }
    }
    fn color(c: u32) -> [u8; 4] {
        [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]
    }
    pub fn pixel(&mut self, x: i32, y: i32, rgb: u32) {
        self.rect(x, y, 1, 1, rgb);
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgb: u32) {
        let x0 = x.clamp(0, WIDTH as i32) as usize;
        let x1 = x.saturating_add(w).clamp(0, WIDTH as i32) as usize;
        if x1 <= x0 {
            return;
        }
        let color = Self::color(rgb);
        for y in y.max(0)..y.saturating_add(h).min(HEIGHT as i32) {
            let base = y as usize * WIDTH * 4;
            if let Some(row) = self.out.get_mut(base + x0 * 4..base + x1 * 4) {
                for px in row.chunks_exact_mut(4) {
                    px.copy_from_slice(&color);
                }
            }
        }
    }
    pub fn line(&mut self, mut x0: i32, mut y0: i32, x1: i32, y1: i32, rgb: u32) {
        let dx = (x1 - x0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let dy = -(y1 - y0).abs();
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut e = dx + dy;
        loop {
            self.pixel(x0, y0, rgb);
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = e * 2;
            if e2 >= dy {
                e += dy;
                x0 += sx;
            }
            if e2 <= dx {
                e += dx;
                y0 += sy;
            }
        }
    }
    pub fn ellipse(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, rgb: u32) {
        if rx <= 0 || ry <= 0 {
            return;
        }
        for y in (cy - ry).max(0)..=(cy + ry).min(HEIGHT as i32 - 1) {
            let d = (y - cy) as f32 / ry as f32;
            let x = (rx as f32 * (1. - d * d).max(0.).sqrt()) as i32;
            self.rect(cx - x, y, 2 * x + 1, 1, rgb);
        }
    }
    pub fn poly(&mut self, pts: &[(i32, i32)], rgb: u32) {
        if pts.len() < 3 {
            return;
        }
        let lo = pts.iter().map(|p| p.1).min().unwrap().max(0);
        let hi = pts.iter().map(|p| p.1).max().unwrap().min(HEIGHT as i32);
        let mut xs = Vec::with_capacity(pts.len());
        for y in lo..hi {
            xs.clear();
            for (&(x0, y0), &(x1, y1)) in pts.iter().zip(pts.iter().cycle().skip(1)) {
                if y >= y0.min(y1) && y < y0.max(y1) {
                    xs.push(x0 + (x1 - x0) * (y - y0) / (y1 - y0));
                }
            }
            xs.sort_unstable();
            for p in xs.chunks_exact(2) {
                self.rect(p[0], y, p[1] - p[0] + 1, 1, rgb);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_and_small_monitors_have_known_window_sizes() {
        assert_eq!(fit_window(1920, 1080), (1536, 864));
        assert_eq!(fit_window(1366, 768), (1152, 648));
        assert_eq!(fit_window(800, 600), (768, 432));
    }
    #[test]
    fn native_canvas_can_put_and_clip_single_physical_pixels() {
        let mut frame = vec![0; WIDTH * HEIGHT * 4];
        let mut canvas = Canvas::new(&mut frame);
        canvas.rect(-1, -1, 2, 2, 0xce7f58);
        canvas.line(11, 10, 14, 13, 0xa0eeac);
        canvas.ellipse(32, 32, 5, 3, 0x405e72);
        canvas.poly(&[(75, 75), (90, 72), (82, 84)], 0xccc987);
        let sample = |x, y| &frame[(y * WIDTH + x) * 4..(y * WIDTH + x) * 4 + 4];
        assert_eq!(sample(0, 0), [0xce, 0x7f, 0x58, 255]);
        assert_eq!(sample(1, 1), [0; 4]);
        assert_eq!(sample(14, 13), [0xa0, 0xee, 0xac, 255]);
        assert_eq!(sample(32, 32), [0x40, 0x5e, 0x72, 255]);
        assert_eq!(sample(82, 76), [0xcc, 0xc9, 0x87, 255]);
    }
}
