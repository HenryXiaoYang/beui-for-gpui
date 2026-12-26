//! Boxes that glide from where they were to where they are laid out: `motion`'s `layout`.

use crate::prelude::*;

/// Follows one box. `K` tells which thing the box belongs to, for a highlight that moves from row
/// to row.
pub(crate) struct Glide<K> {
    /// What it was laid out for, and where: x, y, width, height.
    target: Option<(K, [f32; 4])>,
    /// Where it was drawn.
    shown: [f32; 4],
    /// From the layout to where it was drawn, as the present trip began.
    offset: [f32; 4],
    trips: usize,
}

impl<K> Default for Glide<K> {
    fn default() -> Self {
        Self {
            target: None,
            shown: [0.; 4],
            offset: [0.; 4],
            trips: 0,
        }
    }
}

impl<K: PartialEq> Glide<K> {
    /// Where to draw a box that is laid out at `at`, once per frame, in the prepaint or paint
    /// phase. It starts a trip when `key` or `place` changes. `place` is `at` without the
    /// moves that take the box along, such as scrolling.
    pub(crate) fn follow(
        &mut self,
        key: K,
        place: [f32; 4],
        at: [f32; 4],
        window: &mut Window,
        cx: &mut App,
    ) -> [f32; 4] {
        // Less than a device pixel is no movement.
        let near = |a: [f32; 4], b: [f32; 4]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.25);
        let stays = |(old, was): &(K, [f32; 4])| *old == key && near(*was, place);
        if !self.target.as_ref().is_some_and(stays) {
            self.offset = match self.target {
                Some(_) => std::array::from_fn(|i| self.shown[i] - at[i]),
                None => [0.; 4],
            };
            self.trips += 1;
            self.target = Some((key, place));
        }
        let transition = if self.offset == [0.; 4] || motion::reduced_motion(cx) {
            Transition::NONE
        } else {
            motion::SPRING_LAYOUT
        };
        // `motion` runs every layout animation from 0 to 1000, starting at rest.
        let progress = animated_from(("trip", self.trips), 0., 1000., transition, window, cx);
        self.shown = std::array::from_fn(|i| at[i] + self.offset[i] * (1. - progress / 1000.));
        self.shown
    }
}
