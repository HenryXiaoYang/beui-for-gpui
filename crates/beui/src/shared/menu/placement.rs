//! Where a panel goes next to its anchor, and how much room it has there.

use crate::overlay::{Align, Side};
use gpui::{Bounds, Pixels, Point, Size, point, px, size};

/// What menus keep free between a panel and the edges of the window.
pub(crate) const VIEWPORT_PADDING: Pixels = px(8.);
/// The panel's border and padding, so a submenu's first row lines up with the row that opened it.
const SUB_ALIGN_OFFSET: Pixels = px(9.);
/// How far a submenu stacked under its row sits in, so it reads as nested.
const SUB_STACK_INDENT: Pixels = px(16.);

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Placement {
    pub at: Point<Pixels>,
    pub side: Side,
    /// The `transform-origin` that keeps the edge at the anchor still, from the panel's corner.
    pub origin: Point<Pixels>,
    /// The room on the chosen side; a taller panel scrolls inside it.
    pub max_height: Pixels,
}

pub(crate) fn clamp(value: Pixels, min: Pixels, max: Pixels) -> Pixels {
    value.max(min).min(max.max(min))
}

/// Places `panel` on the preferred `side` of `anchor`. A panel above or below goes to the roomier
/// side when it doesn't fit. One beside its anchor switches sides when only the other one fits,
/// and drops below when neither does. It stays `margin` away from the edges of the window.
pub(crate) fn place(
    anchor: Bounds<Pixels>,
    panel: Size<Pixels>,
    side: Side,
    align: Align,
    gap: Pixels,
    margin: Pixels,
    view: Size<Pixels>,
) -> Placement {
    let fits_right = anchor.right() + gap + panel.width <= view.width - margin;
    let fits_left = anchor.left() - panel.width - gap >= margin;
    let right = match side {
        Side::Top => return vertical(anchor, panel, true, align, gap, margin, view),
        Side::Bottom => return vertical(anchor, panel, false, align, gap, margin, view),
        _ if !fits_right && !fits_left => {
            let indented = Bounds::new(
                anchor.origin + point(SUB_STACK_INDENT, px(0.)),
                size(anchor.size.width - SUB_STACK_INDENT, anchor.size.height),
            );
            return vertical(indented, panel, false, Align::Start, px(2.), margin, view);
        }
        Side::Right => fits_right,
        Side::Left => !fits_left,
    };
    let max_height = view.height - margin * 2.;
    let height = panel.height.min(max_height);
    let top = clamp(
        anchor.top() - SUB_ALIGN_OFFSET,
        margin,
        view.height - height - margin,
    );
    let origin_y = clamp(anchor.center().y - top, px(0.), height);
    let (left, side, origin_x) = if right {
        (anchor.right() + gap, Side::Right, px(0.))
    } else {
        (anchor.left() - panel.width - gap, Side::Left, panel.width)
    };
    Placement {
        at: point(left, top),
        side,
        origin: point(origin_x, origin_y),
        max_height,
    }
}

fn vertical(
    anchor: Bounds<Pixels>,
    panel: Size<Pixels>,
    prefer_top: bool,
    align: Align,
    gap: Pixels,
    margin: Pixels,
    view: Size<Pixels>,
) -> Placement {
    let below = anchor.bottom() + gap;
    let room_below = view.height - margin - below;
    let room_above = anchor.top() - gap - margin;
    let top = if prefer_top {
        panel.height <= room_above || room_above >= room_below
    } else {
        panel.height > room_below && room_below < room_above
    };
    let max_height = (if top { room_above } else { room_below }).max(px(0.));
    let height = panel.height.min(max_height);
    // The point of the anchor the panel is aligned with, and that point's place in the panel.
    let (edge, inside) = match align {
        Align::Start => (anchor.left(), px(0.)),
        Align::Center => (anchor.center().x, panel.width / 2.),
        Align::End => (anchor.right(), panel.width),
    };
    let left = clamp(edge - inside, margin, view.width - panel.width - margin);
    Placement {
        at: point(
            left,
            if top {
                anchor.top() - gap - height
            } else {
                below
            },
        ),
        side: if top { Side::Top } else { Side::Bottom },
        origin: point(
            clamp(edge - left, px(0.), panel.width),
            if top { height } else { px(0.) },
        ),
        max_height,
    }
}

/// Whether `at` is inside `polygon`.
pub(super) fn inside(at: Point<Pixels>, polygon: &[Point<Pixels>]) -> bool {
    let [x, y] = [at.x, at.y].map(f32::from);
    let mut inside = false;
    for (i, a) in polygon.iter().enumerate() {
        let b = polygon[(i + polygon.len() - 1) % polygon.len()];
        let [ax, ay, bx, by] = [a.x, a.y, b.x, b.y].map(f32::from);
        if (ay > y) != (by > y) && x < (bx - ax) * (y - ay) / (by - ay) + ax {
            inside = !inside;
        }
    }
    inside
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(x: f32, y: f32) -> Point<Pixels> {
        point(px(x), px(y))
    }

    fn sized(w: f32, h: f32) -> Size<Pixels> {
        size(px(w), px(h))
    }

    fn placed(anchor: (f32, f32), panel: (f32, f32), side: Side, align: Align) -> Placement {
        let anchor = Bounds::new(at(anchor.0, anchor.1), sized(100., 40.));
        let panel = sized(panel.0, panel.1);
        let view = sized(640., 480.);
        place(anchor, panel, side, align, px(6.), VIEWPORT_PADDING, view)
    }

    #[test]
    fn below_and_above() {
        let p = placed((200., 100.), (224., 200.), Side::Bottom, Align::Start);
        assert_eq!(
            (p.at, p.side, p.origin),
            (at(200., 146.), Side::Bottom, at(0., 0.))
        );
        assert_eq!(p.max_height, px(326.));
        let p = placed((200., 400.), (224., 200.), Side::Bottom, Align::End);
        assert_eq!((p.at, p.side), (at(76., 194.), Side::Top));
        assert_eq!(p.origin, at(224., 200.));
    }

    #[test]
    fn a_tall_panel_takes_the_roomier_side_and_scrolls() {
        let p = placed((200., 300.), (224., 900.), Side::Bottom, Align::Start);
        assert_eq!(
            (p.at, p.side, p.max_height),
            (at(200., 8.), Side::Top, px(286.))
        );
    }

    #[test]
    fn near_an_edge_the_origin_stays_at_the_anchor() {
        let p = placed((500., 100.), (224., 200.), Side::Bottom, Align::Start);
        assert_eq!((p.at, p.origin), (at(408., 146.), at(92., 0.)));
    }

    #[test]
    fn submenus_flip_and_then_stack() {
        let p = placed((200., 100.), (176., 114.), Side::Right, Align::Start);
        assert_eq!((p.at, p.side), (at(306., 91.), Side::Right));
        let p = placed((400., 100.), (176., 114.), Side::Right, Align::Start);
        assert_eq!((p.at, p.side), (at(218., 91.), Side::Left));
        let p = placed((200., 100.), (400., 114.), Side::Right, Align::Start);
        assert_eq!((p.at, p.side), (at(216., 142.), Side::Bottom));
    }

    #[test]
    fn the_corridor_to_a_submenu() {
        let corridor = [at(95., 50.), at(200., 20.), at(200., 180.)];
        assert!(inside(at(150., 80.), &corridor));
        assert!(!inside(at(100., 120.), &corridor));
    }
}
