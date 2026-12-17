// SPDX-License-Identifier: GPL-3.0-only
//! One pointer adapter for the inventory panels. It transports source and
//! destination IDs, never actual items. Closing a panel can discard a drag.
use super::*;
use crate::slot_grid::Direction;

#[derive(Debug, Clone, Copy)]
pub(super) struct PointerFrame {
    pub point: Option<(i32, i32)>,
    pub pressed: bool,
    pub released: bool,
    pub held: bool,
}

fn logical_point(x: f32, y: f32, width: f32, height: f32) -> Option<(i32, i32)> {
    if ![x, y, width, height].into_iter().all(f32::is_finite)
        || width <= 0.
        || height <= 0.
        || x < 0.
        || y < 0.
        || x >= width
        || y >= height
    {
        return None;
    }
    // The inventory image fills the camera's fixed 384×216 logical
    // projection. Window positions and extents are equally DPI-transformed.
    Some((
        (x * 384. / width).floor().min(383.) as i32,
        (y * 216. / height).floor().min(215.) as i32,
    ))
}

impl PointerFrame {
    pub(super) fn new(mouse: Option<&ButtonInput<MouseButton>>, window: Option<&Window>) -> Self {
        let point = window.and_then(|window| {
            let position = window.cursor_position()?;
            logical_point(position.x, position.y, window.width(), window.height())
        });
        Self {
            point,
            pressed: mouse.is_some_and(|m| m.just_pressed(MouseButton::Left)),
            released: mouse.is_some_and(|m| m.just_released(MouseButton::Left)),
            held: mouse.is_some_and(|m| m.pressed(MouseButton::Left)),
        }
    }

    pub(super) fn drag<T: Copy + Eq>(
        self,
        capture: &mut Option<T>,
        target: Option<T>,
    ) -> Option<(T, T)> {
        if self.pressed {
            *capture = target;
        }
        if self.released {
            let source = capture.take()?;
            return target.filter(|&dst| dst != source).map(|dst| (source, dst));
        }
        // If Winit discards a release event when focus leaves the window,
        // never keep a stale item attached to the next mouse click.
        if !self.held {
            *capture = None;
        }
        None
    }
}

pub(super) fn direction(keys: &ButtonInput<KeyCode>) -> Option<Direction> {
    use KeyCode::*;
    [
        (Direction::Up, [ArrowUp, KeyW]),
        (Direction::Down, [ArrowDown, KeyS]),
        (Direction::Left, [ArrowLeft, KeyA]),
        (Direction::Right, [ArrowRight, KeyD]),
    ]
    .into_iter()
    .find_map(|(direction, codes)| keys.any_just_pressed(codes).then_some(direction))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn window_dpi_and_bounds_map_to_the_fixed_logical_canvas() {
        assert_eq!(logical_point(0., 0., 1536., 864.), Some((0, 0)));
        assert_eq!(logical_point(768., 432., 1536., 864.), Some((192, 108)));
        assert_eq!(logical_point(384., 216., 768., 432.), Some((192, 108)));
        assert_eq!(logical_point(800., 450., 1600., 900.), Some((192, 108)));
        assert_eq!(logical_point(640., 400., 1280., 800.), Some((192, 108)));
        assert_eq!(logical_point(1279.9, 799.9, 1280., 800.), Some((383, 215)));
        assert!(logical_point(-1., 50., 1280., 800.).is_none());
        assert!(logical_point(1280., 50., 1280., 800.).is_none());
        assert!(logical_point(1., 1., 0., 800.).is_none());
        assert!(logical_point(f32::NAN, 1., 1280., 800.).is_none());
    }

    #[test]
    fn release_outside_discards_capture_and_does_not_produce_a_transfer() {
        let mut capture = None;
        let mut mouse = ButtonInput::<MouseButton>::default();
        mouse.press(MouseButton::Left);
        assert_eq!(
            PointerFrame::new(Some(&mouse), None).drag(&mut capture, Some(3)),
            None
        );
        assert_eq!(capture, Some(3));
        mouse.clear_just_pressed(MouseButton::Left);
        mouse.release(MouseButton::Left);
        assert_eq!(
            PointerFrame::new(Some(&mouse), None).drag(&mut capture, None),
            None
        );
        assert_eq!(capture, None);
        mouse.clear();
        mouse.press(MouseButton::Left);
        PointerFrame::new(Some(&mouse), None).drag(&mut capture, Some(5));
        mouse.clear_just_pressed(MouseButton::Left);
        mouse.release(MouseButton::Left);
        assert_eq!(
            PointerFrame::new(Some(&mouse), None).drag(&mut capture, Some(4)),
            Some((5, 4))
        );
        assert_eq!(capture, None);
    }
}
