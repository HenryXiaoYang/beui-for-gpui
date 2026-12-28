//! beUI's `model.ts`.

use crate::{
    prelude::*,
    shared::xy::drawable,
    vector::{SvgPath, SvgPathBuilder},
};
use std::ops::Deref;

/// One slice of the ring.
#[derive(Clone, Debug, PartialEq)]
pub struct DonutSegment {
    /// Unique, and the same whenever its value changes.
    pub id: SharedString,
    /// Its name in the legend, and in the center while it is focused.
    pub name: SharedString,
    /// Color of its arc, and of its dot and bar in the legend.
    pub color: Hsla,
    /// Its size, in any unit: the ring shows its part of the total. One that isn't positive and
    /// finite is left out.
    pub value: f64,
}

impl DonutSegment {
    /// `id` is unique in the chart and stays the same when the value changes. `name` is shown, and
    /// `value` is in any unit.
    pub fn new(
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        color: impl Into<Hsla>,
        value: f64,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            color: color.into(),
            value,
        }
    }
}

/// A segment and its share. Reads like the [`DonutSegment`] it was made from.
#[derive(Clone, Debug, PartialEq)]
pub struct DonutPlacedSegment {
    segment: DonutSegment,
    /// Its part of the total, from 0 to 1.
    pub share: f64,
    /// Where the arc between its caps' centers starts and ends, in degrees clockwise from the
    /// top.
    arc: (f32, f32),
}

impl Deref for DonutPlacedSegment {
    type Target = DonutSegment;

    fn deref(&self) -> &DonutSegment {
        &self.segment
    }
}

/// The chart's width and height, in its own units.
pub(super) const SIZE: f32 = 200.;
pub(super) const CENTER: f32 = SIZE / 2.;

/// The ring's radius, halfway through its thickness. Leaves room for a focused segment.
pub(super) fn radius(thickness: f32) -> f32 {
    100. - thickness / 2. - 8.
}

fn at(radius: f32, degrees: f32) -> [f32; 2] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [CENTER + radius * sin, CENTER - radius * cos]
}

/// Lays segments clockwise from the top as arcs with round caps. Each is shorter by the gap and
/// its own cap, so that the gaps look even. One too small for its caps becomes a dot.
pub(super) fn place(
    segments: Vec<DonutSegment>,
    radius: f32,
    thickness: f32,
    gap: f32,
) -> (Vec<DonutPlacedSegment>, f64) {
    let valid: Vec<_> = segments
        .into_iter()
        .filter(|segment| drawable(&segment.value) && segment.value > 0.)
        .collect();
    let total: f64 = valid.iter().map(|segment| segment.value).sum();
    let cap = (thickness / 2. / radius).to_degrees();
    let single = valid.len() == 1;
    let mut cursor = 0.;
    let placed = valid
        .into_iter()
        .map(|segment| {
            let share = segment.value / total;
            let sweep = share as f32 * 360.;
            let inset = if single { 0. } else { gap / 2. + cap };
            let start = cursor + inset;
            let end = (cursor + sweep - inset).max(start + 0.01);
            cursor += sweep;
            DonutPlacedSegment {
                segment,
                share,
                arc: (start, if single { 360. } else { end }),
            }
        })
        .collect();
    (placed, total)
}

/// The whole ring.
pub(super) fn ring(radius: f32) -> SvgPath {
    ring_builder(radius).close().build()
}

fn ring_builder(radius: f32) -> SvgPathBuilder {
    let (top, bottom) = (at(radius, 0.), at(radius, 180.));
    SvgPath::builder()
        .move_to(top[0], top[1])
        .arc_to(radius, radius, true, true, bottom)
        .arc_to(radius, radius, true, true, top)
}

impl DonutPlacedSegment {
    pub(super) fn path(&self, radius: f32) -> SvgPath {
        let (start, end) = self.arc;
        if end - start >= 360. {
            return ring(radius);
        }
        let from = at(radius, start);
        SvgPath::builder()
            .move_to(from[0], from[1])
            .arc_to(radius, radius, end - start > 180., true, at(radius, end))
            .build()
    }

    /// Whether `point` is on the arc when that is drawn with round caps, `reach` to each side.
    pub(super) fn holds(&self, [x, y]: [f32; 2], radius: f32, reach: f32) -> bool {
        let (dx, dy) = (x - CENTER, y - CENTER);
        let (start, end) = self.arc;
        let degrees = dx.atan2(-dy).to_degrees();
        if (degrees - start).rem_euclid(360.) <= end - start {
            return (dx.hypot(dy) - radius).abs() <= reach;
        }
        [start, end].into_iter().any(|end| {
            let [cx, cy] = at(radius, end);
            (x - cx).hypot(y - cy) <= reach
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placed(values: &[f64]) -> (Vec<DonutPlacedSegment>, f64) {
        let segments = values
            .iter()
            .enumerate()
            .map(|(index, value)| DonutSegment::new(index.to_string(), "", gpui::black(), *value));
        place(segments.collect(), 81., 22., 3.)
    }

    #[test]
    fn leaves_out_what_has_no_share() {
        let (placed, total) = placed(&[3., 0., -2., f64::NAN, f64::MAX, 1.]);
        assert_eq!(total, 4.);
        let shares: Vec<_> = placed.iter().map(|segment| segment.share).collect();
        assert_eq!(shares, [0.75, 0.25]);
        assert_eq!(placed[1].id, "5");
    }

    #[test]
    fn gaps_are_even() {
        let (placed, _) = placed(&[1., 2., 3.]);
        let cap = (11f32 / 81.).to_degrees();
        for pair in placed.windows(2) {
            let gap = pair[1].arc.0 - pair[0].arc.1;
            assert!((gap - 3. - 2. * cap).abs() < 1e-3, "{gap}");
        }
    }

    #[test]
    fn tiny_and_single_segments_have_a_shape() {
        let (tiny, _) = placed(&[1e-9, 1.]);
        assert!((tiny[0].arc.1 - tiny[0].arc.0 - 0.01).abs() < 1e-3);
        assert_eq!(placed(&[7.]).0[0].arc, (0., 360.));
        assert!(placed(&[]).0.is_empty());
    }

    #[test]
    fn finds_the_segment_under_a_point() {
        let (placed, _) = placed(&[1., 1.]);
        let at = |x, y| placed.iter().position(|s| s.holds([x, y], 81., 15.));
        assert_eq!(at(181., 100.), Some(0));
        assert_eq!(at(19., 100.), Some(1));
        assert_eq!(at(100., 100.), None);
        // In a cap, past the end of the arc.
        assert_eq!(at(102., 19.), Some(0));
    }
}
