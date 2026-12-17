// SPDX-License-Identifier: GPL-3.0-only
//! Logical inventory cells shared by keyboard and pointer; item rules live in the caller.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SlotRect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
impl SlotRect {
    pub fn center(self) -> (i32, i32) {
        (self.x + self.w / 2, self.y + self.h / 2)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Grid {
    pub x: i32,
    pub y: i32,
    pub cols: usize,
    pub rows: usize,
    pub size: i32,
    pub gap: i32,
}
impl Grid {
    pub const fn new(x: i32, y: i32, cols: usize, rows: usize, size: i32, gap: i32) -> Self {
        Self {
            x,
            y,
            cols,
            rows,
            size,
            gap,
        }
    }
    fn stride(self) -> Option<i64> {
        (self.size > 0 && self.gap >= 0 && self.cols > 0 && self.rows > 0)
            .then_some(i64::from(self.size) + i64::from(self.gap))
    }
    pub fn rect(self, index: usize) -> Option<SlotRect> {
        let stride = self.stride()?;
        let row = index / self.cols;
        if row >= self.rows {
            return None;
        }
        let coord = |origin: i32, n: usize| {
            let p = i64::try_from(n)
                .ok()?
                .checked_mul(stride)?
                .checked_add(i64::from(origin))?;
            i32::try_from(p.checked_add(i64::from(self.size))?).ok()?;
            i32::try_from(p).ok()
        };
        Some(SlotRect {
            x: coord(self.x, index % self.cols)?,
            y: coord(self.y, row)?,
            w: self.size,
            h: self.size,
        })
    }
    /// Coordinates must already be in the same logical space as the grid.
    pub fn hit(self, x: i32, y: i32) -> Option<usize> {
        let stride = self.stride()?;
        let x = i64::from(x) - i64::from(self.x);
        let y = i64::from(y) - i64::from(self.y);
        if x < 0
            || y < 0
            || x % stride >= i64::from(self.size)
            || y % stride >= i64::from(self.size)
        {
            return None;
        }
        let col = usize::try_from(x / stride).ok()?;
        let row = usize::try_from(y / stride).ok()?;
        if row >= self.rows || col >= self.cols {
            return None;
        }
        row.checked_mul(self.cols)?.checked_add(col)
    }
    /// No edge wrapping. Callers may choose an adjacent group when this returns None.
    pub fn step(self, index: usize, dir: Direction) -> Option<usize> {
        self.rect(index)?;
        let (col, row) = (index % self.cols, index / self.cols);
        match dir {
            Direction::Left if col > 0 => Some(index - 1),
            Direction::Right if col + 1 < self.cols => index.checked_add(1),
            Direction::Up if row > 0 => Some(index - self.cols),
            Direction::Down if row + 1 < self.rows => index.checked_add(self.cols),
            _ => None,
        }
        .filter(|&next| self.rect(next).is_some())
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SlotVisual {
    pub occupied: bool,
    pub selected: bool,
    pub hovered: bool,
    pub dragging: bool,
}

/// Paint an original copper mount using native quarter-cell details when available.
/// Paint item icons afterwards: slot state remains visible around the outside.
pub fn draw(out: &mut [u8], grid: Grid, index: usize, visual: SlotVisual) {
    let Some(r) = grid.rect(index) else {
        return;
    };
    let (scale, width, height) = if crate::hi_canvas::is_native(out) {
        (
            crate::hi_canvas::SCALE,
            crate::hi_canvas::WIDTH as i32,
            crate::hi_canvas::HEIGHT as i32,
        )
    } else if out.len() == 384 * 216 * 4 {
        (1, 384, 216)
    } else {
        return;
    };
    let x = r.x.saturating_mul(scale);
    let y = r.y.saturating_mul(scale);
    let s = r.w.saturating_mul(scale);
    // The styles below only target ordinary on-screen inventory slots. Keep overflow away
    // from the painter for degenerate caller input, while retaining safe edge clipping.
    if x <= -s || y <= -s || x >= width || y >= height || s > width.max(height) {
        return;
    }
    let mut paint = |x: i32, y: i32, w: i32, h: i32, c: u32| {
        if w <= 0 || h <= 0 {
            return;
        }
        if scale != 1 {
            crate::hi_canvas::Canvas::new(out).rect(x, y, w, h, c);
        } else {
            let rgb = [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255];
            let left = x.clamp(0, width) as usize;
            let right = x.saturating_add(w).clamp(0, width) as usize;
            for yy in y.max(0)..y.saturating_add(h).min(height) {
                let start = (yy * width) as usize;
                for pixel in out[(start + left) * 4..(start + right) * 4].chunks_exact_mut(4) {
                    pixel.copy_from_slice(&rgb);
                }
            }
        }
    };
    let (rim, lip, well) = if visual.dragging {
        (0x82e2da, 0xd4fbef, 0x1c3941)
    } else if visual.selected {
        (0xf7ca80, 0xffe4ac, 0x31364a)
    } else if visual.hovered {
        (0xc08c66, 0xf0b98a, 0x2b343c)
    } else if visual.occupied {
        (0xa16a49, 0xd29261, 0x202c38)
    } else {
        (0x674839, 0x9a694c, 0x161e27)
    };
    paint(x, y, s, s, 0x271c21);
    if s < 4 {
        paint(x, y, s, s, rim);
        return;
    }
    paint(x + 1, y + 1, s - 2, s - 2, rim);
    paint(x + 2, y + 2, s - 4, s - 4, well);
    paint(x + 1, y, s - 2, 1, lip);
    paint(x, y + 1, 1, s - 2, lip);
    if visual.occupied && s >= 7 {
        paint(x + s - 3, y + s - 3, 1, 1, 0xf0b981);
    }
    if s >= 10 && (visual.selected || visual.dragging) {
        let arm = s.clamp(12, 32) / 4;
        // The corner brackets convey active focus even in grayscale.
        for (bx, by, sx, sy) in [
            (x, y, 1, 1),
            (x + s - 1, y, -1, 1),
            (x, y + s - 1, 1, -1),
            (x + s - 1, y + s - 1, -1, -1),
        ] {
            paint(bx.min(bx + sx * (arm - 1)), by, arm, 1, lip);
            paint(bx, by.min(by + sy * (arm - 1)), 1, arm, lip);
        }
    }
    if scale > 1 && s >= 32 {
        // Copper plate seams and two inset, single-physical-pixel screw heads.
        paint(x + 3, y + 2, s - 6, 1, 0x613d31);
        paint(x + 2, y + s - 3, s - 4, 1, 0x44313b);
        for bx in [x + 3, x + s - 5] {
            paint(bx, y + 3, 2, 2, 0x573b37);
            paint(bx, y + 3, 1, 1, lip);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shape_matches_hit_and_steps_without_wrapping() {
        for (cols, rows, size, gap) in [(1, 2, 11, 0), (5, 2, 23, 3), (8, 4, 16, 2)] {
            let grid = Grid::new(15, 23, cols, rows, size, gap);
            assert_eq!(grid.hit(14, 23), None);
            for index in 0..cols * rows {
                let SlotRect { x, y, w, h } = grid.rect(index).unwrap();
                let (cx, cy) = grid.rect(index).unwrap().center();
                for p in [(x, y), (x + w - 1, y + h - 1), (cx, cy)] {
                    assert_eq!(grid.hit(p.0, p.1), Some(index));
                }
                if gap > 0 {
                    assert_eq!(grid.hit(x + w, y), None);
                }
                assert_eq!(
                    grid.step(index, Direction::Left).is_some(),
                    index % cols > 0
                );
                assert_eq!(
                    grid.step(index, Direction::Right).is_some(),
                    index % cols + 1 < cols
                );
                assert_eq!(grid.step(index, Direction::Up).is_some(), index / cols > 0);
                assert_eq!(
                    grid.step(index, Direction::Down).is_some(),
                    index / cols + 1 < rows
                );
            }
            assert!(grid.rect(cols * rows).is_none());
        }
        let zero = Grid::new(0, 0, 0, 0, 0, 0);
        assert_eq!(zero.hit(0, 0), None);
        assert_eq!(zero.step(0, Direction::Up), None);
    }

    #[test]
    fn four_states_render_distinctly_in_both_frame_densities() {
        let grid = Grid::new(15, 23, 2, 1, 13, 3);
        for (width, height, scale) in [(384, 216, 1), (1536, 864, 4)] {
            let mut frames = Vec::new();
            for visual in [
                SlotVisual::default(),
                SlotVisual {
                    occupied: true,
                    ..Default::default()
                },
                SlotVisual {
                    selected: true,
                    ..Default::default()
                },
                SlotVisual {
                    hovered: true,
                    ..Default::default()
                },
                SlotVisual {
                    dragging: true,
                    ..Default::default()
                },
            ] {
                let mut frame = vec![0; width * height * 4];
                draw(&mut frame, grid, 1, visual);
                let r = grid.rect(1).unwrap();
                let sample = |x, y| frame[(y * width + x) * 4..(y * width + x) * 4 + 4].to_vec();
                let (cx, cy) = r.center();
                assert_eq!(sample(cx as usize * scale, cy as usize * scale)[3], 255);
                assert_eq!(
                    sample((r.x - 1) as usize * scale, r.y as usize * scale),
                    [0; 4]
                );
                if scale == 4 {
                    assert_ne!(
                        sample(r.x as usize * scale + 3, r.y as usize * scale + 3),
                        sample(r.x as usize * scale + 4, r.y as usize * scale + 3)
                    );
                }
                assert!(!frames.contains(&frame));
                frames.push(frame);
            }
            draw(
                &mut frames[0],
                Grid::new(-7, -4, 1, 1, 13, 0),
                0,
                SlotVisual::default(),
            );
        }
    }
}
