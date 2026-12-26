//! Where the tabs are, and the shape that joins the active one to the panel.

use crate::vector::{SvgPath, SvgPathBuilder};

const MAX_TAB_WIDTH: f32 = 176.;
/// The narrowest a tab gets before the gaps go: a cut label still reads.
const MIN_TAB_WIDTH: f32 = 96.;
pub(super) const TAB_HEIGHT: f32 = 56.;
pub(super) const RAIL_HEIGHT: f32 = 80.;
/// Between the panel and the edge around it.
pub(super) const INSET: f32 = 16.;
pub(super) const PANEL_RADIUS: f32 = 28.;
const TAB_RADIUS: f32 = 24.;
/// How far the tab's foot reaches into the panel's edge.
const JOIN: f32 = 24.;

/// The slots that tabs of equal width stand in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Slots {
    pub width: f32,
    gap: f32,
}

impl Slots {
    /// Fits `count` tabs into `surface`: they get narrower first, then closer, then as narrow as
    /// it takes, so that none is ever cut off. `None` is a surface that isn't measured yet.
    pub fn new(surface: Option<f32>, count: usize, gap: f32) -> Self {
        let Some(surface) = surface.filter(|_| count > 0) else {
            return Self {
                width: MAX_TAB_WIDTH,
                gap,
            };
        };
        let inner = surface - INSET * 2.;
        let gaps = count as f32 - 1.;
        let width_at = |gap: f32| ((inner - gap * gaps) / count as f32).floor();
        if width_at(gap) >= MIN_TAB_WIDTH {
            Self {
                width: width_at(gap).min(MAX_TAB_WIDTH),
                gap,
            }
        } else if count > 1 && width_at(0.) >= MIN_TAB_WIDTH {
            Self {
                width: MIN_TAB_WIDTH,
                gap: ((inner - MIN_TAB_WIDTH * count as f32) / gaps)
                    .floor()
                    .max(0.),
            }
        } else {
            Self {
                width: width_at(0.).max(0.),
                gap: 0.,
            }
        }
    }

    pub fn left(&self, index: usize) -> f32 {
        INSET + index as f32 * (self.width + self.gap)
    }

    /// The slot that a tab from slot `start`, dragged to `left`, would drop into: the last one
    /// that its middle has reached.
    pub fn target(&self, start: usize, left: f32, count: usize) -> usize {
        let half = self.width / 2.;
        if left >= self.left(start) {
            (start + 1..count)
                .rev()
                .find(|&i| left + half >= self.left(i))
        } else {
            (0..start).find(|&i| left <= self.left(i) + half)
        }
        .unwrap_or(start)
    }
}

/// The slot a tab shows in while the one from `from` is held over `to`.
pub(super) fn shifted(index: usize, drag: Option<(usize, usize)>) -> usize {
    match drag {
        Some((from, to)) if index == from => to,
        Some((from, to)) if index > from && index <= to => index - 1,
        Some((from, to)) if index < from && index >= to => index + 1,
        _ => index,
    }
}

pub(super) fn moved<T: Clone>(order: &[T], from: usize, to: usize) -> Vec<T> {
    let mut order = order.to_vec();
    if from < order.len() && to < order.len() {
        let item = order.remove(from);
        order.insert(to, item);
    }
    order
}

/// The active tab at `left` and the top of the panel under it, as one outline.
pub(super) fn outline(left: f32, surface: f32, tab: f32) -> SvgPath {
    let (panel_left, panel_right) = (INSET, surface - INSET);
    let left = left.min(panel_right - tab).max(panel_left);
    let right = left + tab;
    let (top, bottom) = (RAIL_HEIGHT - TAB_HEIGHT, RAIL_HEIGHT);
    let left_join = panel_left.max(left - JOIN);
    let right_join = panel_right.min(right + JOIN);
    let (left_depth, right_depth) = (left - left_join, right_join - right);
    let left_radius = PANEL_RADIUS.min(left_join - panel_left);
    let right_radius = PANEL_RADIUS.min(panel_right - right_join);
    let foot = 0.45;

    let path = SvgPath::builder()
        .move_to(panel_left, bottom + PANEL_RADIUS)
        .line_to(panel_left, bottom + left_radius);
    let path = corner(
        path,
        [panel_left, bottom + left_radius],
        [panel_left, bottom],
        [panel_left + left_radius, bottom],
    )
    .line_to(left_join, bottom)
    .cubic_to(
        [left_join + left_depth * 0.55, bottom],
        [left, bottom - left_depth * foot],
        [left, bottom - left_depth],
    )
    .line_to(left, top + TAB_RADIUS);
    let path = corner(
        path,
        [left, top + TAB_RADIUS],
        [left, top],
        [left + TAB_RADIUS, top],
    )
    .line_to(right - TAB_RADIUS, top);
    let path = corner(
        path,
        [right - TAB_RADIUS, top],
        [right, top],
        [right, top + TAB_RADIUS],
    )
    .line_to(right, bottom - right_depth)
    .cubic_to(
        [right, bottom - right_depth * foot],
        [right_join - right_depth * 0.55, bottom],
        [right_join, bottom],
    )
    .line_to(panel_right - right_radius, bottom);
    corner(
        path,
        [panel_right - right_radius, bottom],
        [panel_right, bottom],
        [panel_right, bottom + right_radius],
    )
    .line_to(panel_right, bottom + PANEL_RADIUS)
    .close()
    .build()
}

/// SVG's `Q`: a quadratic curve around `control`.
fn corner(path: SvgPathBuilder, from: [f32; 2], control: [f32; 2], to: [f32; 2]) -> SvgPathBuilder {
    let toward = |end: [f32; 2]| std::array::from_fn(|i| end[i] + (control[i] - end[i]) * 2. / 3.);
    path.cubic_to(toward(from), toward(to), to)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabs_give_way_in_order() {
        let slots = |surface, count| {
            let slots = Slots::new(Some(surface), count, 16.);
            (slots.width, slots.gap)
        };
        assert_eq!(slots(736., 3), (176., 16.));
        assert_eq!(slots(400., 3), (112., 16.));
        assert_eq!(slots(330., 3), (96., 5.));
        assert_eq!(slots(200., 3), (56., 0.));
        assert_eq!(slots(10., 3), (0., 0.));
        assert_eq!(slots(50., 1), (18., 0.));
        for (surface, count) in [(736., 3), (700., 5), (330., 3), (200., 9)] {
            let slots = Slots::new(Some(surface), count, 16.);
            assert!(slots.left(count - 1) + slots.width <= surface - INSET);
        }
    }

    #[test]
    fn a_dragged_tab_lands_where_its_middle_is() {
        let slots = Slots::new(Some(736.), 3, 16.);
        assert_eq!(slots.left(2), 400.);
        for (start, left, target) in [
            (0, 16., 0),
            (0, 119., 0),
            (0, 120., 1),
            (0, 312., 2),
            (2, 297., 2),
            (2, 296., 1),
            (2, 104., 0),
        ] {
            assert_eq!(slots.target(start, left, 3), target, "{start} at {left}");
        }
    }

    #[test]
    fn the_others_make_room() {
        let shown = |drag| [0, 1, 2, 3].map(|i| shifted(i, Some(drag)));
        assert_eq!(shown((0, 2)), [2, 0, 1, 3]);
        assert_eq!(shown((3, 1)), [0, 2, 3, 1]);
        assert_eq!(shown((1, 1)), [0, 1, 2, 3]);
        assert_eq!(moved(&['a', 'b', 'c', 'd'], 0, 2), ['b', 'c', 'a', 'd']);
        assert_eq!(moved(&['a', 'b'], 0, 5), ['a', 'b']);
    }
}
