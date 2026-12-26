//! A box whose background glides to its new height while its content only moves along.

use crate::{Transform, prelude::*};
use gpui::{Bounds, Div, Element, Entity, GlobalElementId, InspectorElementId, LayoutId, Stateful};
use std::panic::Location;

/// `motion`'s `layout` for `surface`, with `layout="position"` for everything in it.
///
/// `motion` measures when React renders. GPUI renders all the time, so what counts here is a new
/// height at the same width: scrolling and resizing the window don't set it off.
pub(super) fn surface(
    mut surface: Stateful<Div>,
    transition: Transition,
    window: &mut Window,
    cx: &mut App,
) -> Surface {
    let style = surface.style();
    let background = StyleRefinement {
        background: style.background.take(),
        border_color: style.border_color.take(),
        border_widths: style.border_widths.clone(),
        corner_radii: style.corner_radii.clone(),
        box_shadow: style.box_shadow.take(),
        ..StyleRefinement::default()
    };
    Surface {
        child: surface.into_any_element(),
        background: Some(background),
        transition,
        state: window.use_keyed_state("surface", cx, |_, _| None),
    }
}

pub(super) struct Surface {
    child: AnyElement,
    background: Option<StyleRefinement>,
    transition: Transition,
    state: Entity<Option<Trip>>,
}

/// Boxes are `x, y, width, height` in window coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Trip {
    count: usize,
    target: [f32; 4],
    /// How far the box was from its target when that changed.
    offset: [f32; 4],
    shown: [f32; 4],
}

impl Trip {
    fn new(target: [f32; 4]) -> Self {
        Self {
            count: 0,
            target,
            offset: [0.; 4],
            shown: target,
        }
    }

    fn retarget(&mut self, target: [f32; 4]) {
        let same_width = (self.target[2] - target[2]).abs() < 1.;
        let same_height = (self.target[3] - target[3]).abs() < 1.;
        if !same_width {
            *self = Self {
                count: self.count + 1,
                ..Self::new(target)
            };
        } else if !same_height {
            self.count += 1;
            self.offset = std::array::from_fn(|i| self.shown[i] - target[i]);
        }
        self.target = target;
    }

    fn advance(&mut self, progress: f32) -> [f32; 4] {
        self.shown = std::array::from_fn(|i| self.target[i] + self.offset[i] * (1. - progress));
        self.shown
    }
}

impl Element for Surface {
    type RequestLayoutState = ();
    type PrepaintState = Option<AnyElement>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let target = [
            bounds.origin.x,
            bounds.origin.y,
            bounds.size.width,
            bounds.size.height,
        ]
        .map(f32::from);
        let (count, moving) = self.state.update(cx, |trip, _| {
            let trip = trip.get_or_insert_with(|| Trip::new(target));
            trip.retarget(target);
            (trip.count, trip.offset != [0.; 4])
        });
        // `motion` counts to 1000, which decides when the spring stops, and starts from rest.
        let from = if moving { 0. } else { 1000. };
        let progress = window.with_id(("surface", self.state.entity_id()), |window| {
            animated_from(("trip", count), from, 1000., self.transition, window, cx) / 1000.
        });
        let shown = self.state.update(cx, |trip, _| {
            trip.as_mut().map_or(target, |trip| trip.advance(progress))
        });
        let moved: [f32; 2] = std::array::from_fn(|i| shown[i] - target[i]);
        let scale: [f32; 2] = std::array::from_fn(|i| {
            if target[i + 2] > 0. {
                (shown[i + 2] / target[i + 2]).max(0.)
            } else {
                1.
            }
        });
        let background = self.background.take().map(|style| {
            let mut fill = div().w(bounds.size.width).h(bounds.size.height);
            fill.style().refine(&style);
            // `motion` stretches the corners along, as beUI sets their radius in CSS.
            let mut fill = effect(fill)
                .origin(0., 0.)
                .transform(
                    Transform::new()
                        .translate(moved[0], moved[1])
                        .scale_xy(scale[0], scale[1]),
                )
                .into_any_element();
            fill.prepaint_as_root(bounds.origin, bounds.size.map(Into::into), window, cx);
            fill
        });
        window.with_element_offset(point(px(moved[0]), px(moved[1])), |window| {
            self.child.prepaint(window, cx);
        });
        background
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        background: &mut Option<AnyElement>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(background) = background {
            background.paint(window, cx);
        }
        self.child.paint(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_new_height_sets_off_a_glide() {
        let mut trip = Trip::new([0., 100., 400., 80.]);
        trip.retarget([0., 60., 400., 80.]);
        assert_eq!((trip.count, trip.advance(1.)[1]), (0, 60.));
        trip.retarget([0., 50., 400., 100.]);
        assert_eq!(trip.count, 1);
        assert_eq!(trip.advance(0.), [0., 60., 400., 80.]);
        assert_eq!(trip.advance(0.5), [0., 55., 400., 90.]);
        // Interrupted halfway, it goes on from there.
        trip.retarget([0., 60., 400., 80.]);
        assert_eq!(trip.advance(0.), [0., 55., 400., 90.]);
        // Another width shows at once.
        trip.retarget([0., 60., 300., 120.]);
        assert_eq!(trip.advance(0.), [0., 60., 300., 120.]);
    }
}
