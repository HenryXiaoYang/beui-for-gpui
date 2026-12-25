//! Where a tooltip and its arrow go, and the corridor that keeps it open. Follows
//! `@floating-ui/dom` with the options beUI gives it.

use crate::{
    overlay::{ARROW_SIZE, BORDER, Side, edge},
    vector::SvgPath,
};
use gpui::{Axis, Bounds, Pixels, Point, Size, px};

/// The room kept between a tooltip and the edge of the window.
pub(super) const MARGIN: Pixels = px(8.);
/// How far the arrow's tip reaches past the border's inner edge.
const ARROW_REACH: f32 = 6.;

/// How far a rounded edge has curved in from its straight line at `position` along it.
fn curve_depth(position: f32, length: f32, radius: f32) -> f32 {
    let offset = (radius - position).max(position - (length - radius));
    if offset <= 0. {
        return 0.;
    }
    radius - (radius * radius - offset * offset).max(0.).sqrt()
}

/// The arrow's fill and outline, in the coordinates of the surface's border box. Each side leaves
/// the tip at 45° and meets the middle of the border, or runs tangent to a round corner, so the
/// border flows into it without a kink.
pub(super) fn arrow_shape(
    side: Side,
    center: f32,
    surface: Size<Pixels>,
    radius: f32,
) -> (SvgPath, SvgPath) {
    let (width, height) = (
        f32::from(surface.width).round(),
        f32::from(surface.height).round(),
    );
    let length = match edge(side) {
        Axis::Horizontal => width,
        Axis::Vertical => height,
    };
    let radius = radius.min(width / 2.).min(height / 2.);
    // `[depth, along]`: inward from the edge's outer line, and down it.
    let tip = [BORDER - ARROW_REACH, center];
    let line = BORDER / 2.;
    let curved = [-ARROW_SIZE / 2., ARROW_SIZE / 2.]
        .iter()
        .any(|end| curve_depth(center + end, length, radius) > 0.);
    let meet = |direction: f32| {
        if !curved {
            return [line, center + direction * (line - tip[0])];
        }
        let curve = radius - line;
        let middle = if direction < 0. {
            radius
        } else {
            length - radius
        };
        let (dx, dy) = (tip[0] - radius, tip[1] - middle);
        let distance = dx.hypot(dy);
        if distance <= curve {
            return [line, center + direction * ARROW_REACH];
        }
        let (base, spread) = (dy.atan2(dx), (curve / distance).acos());
        let [a, b] = [base + spread, base - spread]
            .map(|angle| [radius + curve * angle.cos(), middle + curve * angle.sin()]);
        if (a[1] < b[1]) == (direction < 0.) {
            a
        } else {
            b
        }
    };
    let (start, end) = (meet(-1.), meet(1.));
    let inside = start[0].max(end[0]) + BORDER + 1.;
    let at = |[depth, along]: [f32; 2]| match side {
        Side::Right => (depth, along),
        Side::Left => (width - depth, along),
        Side::Bottom => (along, depth),
        Side::Top => (along, height - depth),
    };
    let path = |points: &[[f32; 2]]| {
        points
            .iter()
            .enumerate()
            .fold(SvgPath::builder(), |path, (i, p)| {
                let (x, y) = at(*p);
                if i == 0 {
                    path.move_to(x, y)
                } else {
                    path.line_to(x, y)
                }
            })
    };
    (
        path(&[tip, start, [inside, start[1]], [inside, end[1]], end])
            .close()
            .build(),
        path(&[start, tip, end]).build(),
    )
}

/// Holds a tooltip open while the pointer crosses from one box towards the other.
pub(super) struct Grace {
    corridor: Vec<Point<Pixels>>,
    from: Bounds<Pixels>,
    to: Bounds<Pixels>,
}

impl Grace {
    /// The corridor is the convex hull of where the pointer left and the box it may be heading
    /// for, so it follows the path itself, however slow, where a timeout can't.
    pub fn new(exit: Point<Pixels>, from: Bounds<Pixels>, to: Bounds<Pixels>) -> Self {
        // Gives the narrow end some width, for a hand that drifts sideways.
        let around = Bounds::centered_at(exit, gpui::size(px(10.), px(10.)));
        let corners =
            |b: Bounds<Pixels>| [b.origin, b.top_right(), b.bottom_right(), b.bottom_left()];
        Self {
            corridor: hull([corners(around), corners(to)].concat()),
            from,
            to,
        }
    }

    pub fn holds(&self, at: Point<Pixels>) -> bool {
        self.from.contains(&at) || self.to.contains(&at) || in_polygon(at, &self.corridor)
    }
}

fn in_polygon(at: Point<Pixels>, polygon: &[Point<Pixels>]) -> bool {
    let mut inside = false;
    let mut b = polygon.last();
    for a in polygon {
        if let Some(b) = b
            && (a.y > at.y) != (b.y > at.y)
            && at.x < (b.x - a.x) * ((at.y - a.y) / (b.y - a.y)) + a.x
        {
            inside = !inside;
        }
        b = Some(a);
    }
    inside
}

/// Convex hull by monotone chain.
fn hull(mut points: Vec<Point<Pixels>>) -> Vec<Point<Pixels>> {
    points.sort_by(|a, b| {
        a.x.partial_cmp(&b.x)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.y.partial_cmp(&b.y).unwrap_or(std::cmp::Ordering::Equal))
    });
    let turn = |o: Point<Pixels>, a: Point<Pixels>, b: Point<Pixels>| {
        let [oa, ob] = [a - o, b - o].map(|v| v.map(f32::from));
        oa.x * ob.y - oa.y * ob.x
    };
    let chain = |points: &mut dyn Iterator<Item = Point<Pixels>>| {
        let mut chain: Vec<Point<Pixels>> = Vec::new();
        for p in points {
            while let [.., a, b] = chain[..]
                && turn(a, b, p) <= 0.
            {
                chain.pop();
            }
            chain.push(p);
        }
        chain.pop();
        chain
    };
    let mut hull = chain(&mut points.iter().copied());
    hull.extend(chain(&mut points.iter().rev().copied()));
    hull
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::overlay::{Align, Placed, position};
    use gpui::{point, size};

    fn bounds(x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(w), px(h)))
    }

    /// A 100x26 tooltip in a 400x300 window, 8px away.
    fn placed(anchor: Bounds<Pixels>, side: Side, align: Align, arrow: bool) -> Placed {
        position(
            anchor,
            size(px(100.), px(26.)),
            size(px(400.), px(300.)),
            (side, align),
            px(8.),
            MARGIN,
            arrow,
        )
    }

    fn check(p: Placed, x: f32, y: f32, side: Side, align: Align) {
        assert_eq!(p.origin, point(px(x), px(y)), "{p:?}");
        assert_eq!((p.side, p.align), (side, align));
    }

    #[test]
    fn sits_beside_the_anchor() {
        let anchor = bounds(180., 100., 40., 40.);
        let at = |side, align| placed(anchor, side, align, false);
        check(
            at(Side::Top, Align::Center),
            150.,
            66.,
            Side::Top,
            Align::Center,
        );
        check(
            at(Side::Bottom, Align::Start),
            180.,
            148.,
            Side::Bottom,
            Align::Start,
        );
        check(
            at(Side::Bottom, Align::End),
            120.,
            148.,
            Side::Bottom,
            Align::End,
        );
        check(
            at(Side::Left, Align::Center),
            72.,
            107.,
            Side::Left,
            Align::Center,
        );
        check(
            at(Side::Right, Align::End),
            228.,
            114.,
            Side::Right,
            Align::End,
        );
    }

    #[test]
    fn flips_only_to_a_side_with_room() {
        let top = placed(bounds(180., 20., 40., 40.), Side::Top, Align::Center, false);
        check(top, 150., 68., Side::Bottom, Align::Center);
        let left = placed(
            bounds(100., 100., 40., 40.),
            Side::Left,
            Align::Center,
            false,
        );
        check(left, 148., 107., Side::Right, Align::Center);
        // Neither above nor below: the one that sticks out less.
        let tall = placed(
            bounds(180., 20., 40., 270.),
            Side::Bottom,
            Align::Center,
            false,
        );
        assert_eq!(tall.side, Side::Top);
    }

    #[test]
    fn swaps_alignment_before_side_and_then_shifts() {
        let near_right = placed(bounds(340., 100., 40., 40.), Side::Top, Align::Start, false);
        check(near_right, 280., 66., Side::Top, Align::End);
        let centered = placed(
            bounds(370., 100., 20., 20.),
            Side::Top,
            Align::Center,
            false,
        );
        check(centered, 292., 66., Side::Top, Align::Center);
    }

    #[test]
    fn arrow_points_at_the_anchor_and_stays_off_the_corners() {
        let anchor = bounds(180., 100., 40., 40.);
        // Measured inside the border but drawn from its outer edge, as beUI does.
        assert_eq!(placed(anchor, Side::Top, Align::Center, true).arrow, 49.);
        let cornered = placed(bounds(385., 100., 10., 10.), Side::Top, Align::Center, true);
        assert_eq!(cornered.arrow, 98. - 12. - 10. + 6.);
        // Too small to reach with the arrow at its limit, so the panel moves over.
        let small = placed(
            bounds(180., 100., 10., 10.),
            Side::Bottom,
            Align::Start,
            true,
        );
        check(small, 168., 118., Side::Bottom, Align::Start);
    }

    #[test]
    fn arrow_leaves_a_straight_edge_and_a_round_one() {
        let surface = size(px(100.), px(26.));
        let (_, stroke) = arrow_shape(Side::Top, 50., surface, 13.);
        assert_eq!(
            stroke,
            SvgPath::builder()
                .move_to(44.5, 25.5)
                .line_to(50., 31.)
                .line_to(55.5, 25.5)
                .build()
        );
        // On a pill's end the sides touch the curve instead: 12.5 from the corner's centre.
        let (_, stroke) = arrow_shape(Side::Right, 13., surface, 13.);
        let ([x, y], _) = stroke.point_at(0.).unwrap();
        assert!(((x - 13.).hypot(y - 13.) - 12.5).abs() < 0.01, "{x} {y}");
        assert!(y < 13.);
    }

    #[test]
    fn corridor_runs_to_the_tooltip_only() {
        let (from, to) = (bounds(100., 100., 40., 40.), bounds(70., 66., 100., 26.));
        let grace = Grace::new(point(px(120.), px(99.)), from, to);
        let holds = |x: f32, y: f32| grace.holds(point(px(x), px(y)));
        assert!(holds(120., 96.));
        assert!(holds(85., 93.), "a diagonal towards the tooltip's corner");
        assert!(holds(80., 80.), "on the tooltip");
        assert!(holds(110., 130.), "back on the anchor");
        assert!(!holds(80., 99.), "along the anchor");
        assert!(!holds(120., 60.), "past the tooltip");
        assert!(!holds(160., 120.));
    }
}
