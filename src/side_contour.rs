// SPDX-License-Identifier: GPL-3.0-only
//! Optional calibration inside one of the existing peaceful rainbow rooms.
pub const EVENT: u8 = 2;
pub const PANELS: [(i32, i32); 3] = [(105, 154), (192, 140), (275, 107)];
const ORDERS: [[usize; 3]; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Contour {
    pub progress: u8,
    pub fault: bool,
}
impl Contour {
    pub fn order(seed: u64, room: usize) -> [usize; 3] {
        ORDERS[((seed ^ seed.rotate_left(23) ^ room as u64) % 6) as usize]
    }
    pub fn near(x: f32, y: f32) -> Option<usize> {
        PANELS
            .iter()
            .position(|&(px, py)| (x - px as f32).powi(2) + (y - py as f32).powi(2) <= 16. * 16.)
    }
    pub fn press(&mut self, panel: usize, order: [usize; 3]) {
        if self.progress >= 3 {
            return;
        }
        self.fault = panel != order[self.progress as usize];
        self.progress = if self.fault { 0 } else { self.progress + 1 };
    }
}
