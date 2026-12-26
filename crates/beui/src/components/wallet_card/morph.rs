//! A button that grows into a panel and back: `motion`'s `layoutId`, with both on screen while the
//! one fades into the other.

use crate::{
    prelude::*,
    vector::{Placement, SvgPath, drawing},
};
use beui_enhance::{Effect, Transform};

/// Left, top, width and height inside the card's border.
pub(super) type Rect = [f32; 4];

/// The box that both share, and how visible they are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Surface {
    pub rect: Rect,
    pub radius: f32,
    pub button: f32,
    pub panel: f32,
    /// It has arrived.
    pub still: bool,
}

struct Trip {
    open: bool,
    /// Counts the times it was opened or closed, and the times it changed its size as well.
    turns: usize,
    trips: usize,
    /// The panel's height, once it has been measured.
    height: Option<f32>,
    from: Surface,
    now: Surface,
}

/// How visible the one that comes and the one that goes are after `progress` of the way. What comes
/// fades in over what goes, which only starts to fade once that is there.
fn crossfade(progress: f32) -> (f32, f32) {
    let half = (progress / 0.5).clamp(0., 1.);
    let comes = (1. - (1. - half) * (1. - half)).sqrt();
    (comes, 1. - ((progress - 0.5) / 0.45).clamp(0., 1.))
}

/// Where the surface is on its way to the button, or to the panel if `open`. Each is a box with its
/// radius. The panel's height is `None` until it has been measured.
pub(super) fn travel(
    open: bool,
    button: (Rect, f32),
    panel: (Rect, f32),
    height: Option<f32>,
    window: &mut Window,
    cx: &mut App,
) -> Surface {
    let trip = window.use_keyed_state("trip", cx, |_, _| {
        let closed = Surface {
            rect: button.0,
            radius: button.1,
            button: 1.,
            panel: 0.,
            still: true,
        };
        Trip {
            open: false,
            turns: 0,
            trips: 0,
            height: None,
            from: closed,
            now: closed,
        }
    });
    let (turns, trips, from) = trip.update(cx, |trip, _| {
        let resized = trip.height.is_some() && height.is_some() && trip.height != height;
        if trip.open != open {
            trip.open = open;
            trip.turns += 1;
            trip.trips += 1;
            trip.from = trip.now;
        } else if open && resized {
            trip.trips += 1;
            trip.from.rect = trip.now.rect;
            trip.from.radius = trip.now.radius;
        }
        trip.height = height;
        (trip.turns, trip.trips, trip.from)
    });
    let ((mut rect, radius), instant) = (
        if open { panel } else { button },
        turns == 0 || motion::reduced_motion(cx),
    );
    if let (true, Some(height)) = (open, height) {
        rect[3] = height;
    }
    let spring = if instant {
        Transition::NONE
    } else {
        motion::spring_morph()
    };
    let moved = animated_from(("moved", trips), 0., 1., spring, window, cx);
    let faded = animated_from(("faded", turns), 0., 1., spring, window, cx);
    let (comes, goes) = crossfade(faded);
    let now = Surface {
        rect: std::array::from_fn(|at| from.rect[at] + (rect[at] - from.rect[at]) * moved),
        radius: from.radius + (radius - from.radius) * moved,
        button: if open { from.button * goes } else { comes },
        panel: if open { comes } else { from.panel * goes },
        still: moved == 1. && faded == 1.,
    };
    trip.update(cx, |trip, _| trip.now = now);
    now
}

/// One of the two at its own size and place, `rect`.
pub(super) struct Face {
    pub rect: Rect,
    pub opacity: f32,
    pub background: Hsla,
    pub border: Option<Hsla>,
    /// Stretched along with the box.
    pub stretched: AnyElement,
    /// At its own size. As it comes it keeps its distance from the box's top left corner, and as it
    /// goes it stays in place and is cut off by the box.
    pub apart: AnyElement,
    pub leaving: bool,
}

impl Face {
    /// Draws it as it is while its box is that of `surface`, over the whole card.
    pub fn draw(self, surface: &Surface) -> Effect {
        let [x, y, w, h] = self.rect;
        let to = surface.rect;
        let scale = [to[2] / w.max(1.), to[3] / h.max(1.)];
        let radius = surface.radius;
        let (background, border) = (self.background, self.border);
        let back = drawing(move |bounds, window, _| {
            let at = Placement::at(bounds.origin, 1.);
            outline(to, [radius; 2]).fill(at, background, window);
            if let Some(color) = border {
                ringed(to, radius, scale).fill(at, color, window);
            }
        });
        let cut = drawing(move |bounds, window, _| {
            let at = Placement::at(bounds.origin, 1.);
            outline(to, [radius; 2]).fill(at, gpui::black(), window);
        });
        let shift = Transform::new().translate(to[0] - x, to[1] - y);
        let placed = |child: AnyElement, transform: Transform| {
            let place = div().absolute().left(px(x)).top(px(y));
            let child = effect(div().size_full().child(child));
            place
                .w(px(w))
                .h(px(h))
                .child(child.origin(0., 0.).transform(transform))
        };
        let [sx, sy] = scale;
        let layer = div()
            .cover()
            .child(back.cover())
            .child(placed(self.stretched, shift.scale_xy(sx, sy)))
            .child(placed(
                self.apart,
                if self.leaving {
                    Transform::new()
                } else {
                    shift
                },
            ));
        let layer = effect(layer).opacity(self.opacity.min(1.));
        if surface.still {
            layer
        } else {
            layer.mask(cut.size_full())
        }
    }
}

fn outline([x, y, w, h]: Rect, radii: [f32; 2]) -> SvgPath {
    let [rx, ry] = [radii[0].min(w / 2.).max(0.), radii[1].min(h / 2.).max(0.)];
    SvgPath::builder()
        .move_to(x + rx, y)
        .line_to(x + w - rx, y)
        .arc_to(rx, ry, false, true, [x + w, y + ry])
        .line_to(x + w, y + h - ry)
        .arc_to(rx, ry, false, true, [x + w - rx, y + h])
        .line_to(x + rx, y + h)
        .arc_to(rx, ry, false, true, [x, y + h - ry])
        .line_to(x, y + ry)
        .arc_to(rx, ry, false, true, [x + rx, y])
        .close()
        .build()
}

/// A border of one pixel, stretched by `scale`.
fn ringed(rect: Rect, radius: f32, [sx, sy]: [f32; 2]) -> SvgPath {
    let [x, y, w, h] = rect;
    let r = radius.min(w / 2.).min(h / 2.).max(0.);
    let (left, top, right, bottom) = (x + sx, y + sy, x + w - sx, y + h - sy);
    let (rx, ry) = ((r - sx).max(0.), (r - sy).max(0.));
    // The inside is traced the other way round, which makes it a hole.
    SvgPath::builder()
        .move_to(x + r, y)
        .line_to(x + w - r, y)
        .arc_to(r, r, false, true, [x + w, y + r])
        .line_to(x + w, y + h - r)
        .arc_to(r, r, false, true, [x + w - r, y + h])
        .line_to(x + r, y + h)
        .arc_to(r, r, false, true, [x, y + h - r])
        .line_to(x, y + r)
        .arc_to(r, r, false, true, [x + r, y])
        .close()
        .move_to(left + rx, top)
        .arc_to(rx, ry, false, false, [left, top + ry])
        .line_to(left, bottom - ry)
        .arc_to(rx, ry, false, false, [left + rx, bottom])
        .line_to(right - rx, bottom)
        .arc_to(rx, ry, false, false, [right, bottom - ry])
        .line_to(right, top + ry)
        .arc_to(rx, ry, false, false, [right - rx, top])
        .close()
        .build()
}

/// A row of a panel, on its way in after those before it.
pub(super) fn entering(
    row: impl IntoElement,
    at: usize,
    window: &mut Window,
    cx: &mut App,
) -> Effect {
    let (fade, rise) = if motion::reduced_motion(cx) {
        (Transition::NONE, Transition::NONE)
    } else {
        let delay = 0.12 + 0.035 * at as f32;
        // `motion`'s own transitions for what has none.
        let fade = Transition::tween(0.3, Ease(0.25, 0.1, 0.35, 1.));
        (
            fade.delay(delay),
            Transition::spring(500., 25., 1.).delay(delay),
        )
    };
    let [opacity, blur] = animated_from("fade", [0., 3.], [1., 0.], fade, window, cx);
    let y = animated_from("rise", -6., 0., rise, window, cx);
    effect(row)
        .opacity(opacity)
        .blur(blur)
        .transform(Transform::new().translate(0., y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_goes_stays_until_what_comes_is_there() {
        assert_eq!(crossfade(0.), (0., 1.));
        assert_eq!(crossfade(0.5), (1., 1.));
        assert_eq!(crossfade(0.95).1, 0.);
        assert_eq!(crossfade(1.1), (1., 0.));
        let (comes, goes) = crossfade(0.25);
        assert!((comes - 0.866).abs() < 1e-3 && goes == 1.);
    }
}
