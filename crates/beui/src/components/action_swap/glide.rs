//! Boxes that glide to where the layout has already put them.

use crate::prelude::*;
use gpui::{
    BorderStyle, Bounds, ContentMask, Corners, Edges, Element, Entity, GlobalElementId,
    InspectorElementId, LayoutId,
};
use std::panic::Location;

/// Moves a box to its new place in the layout when `key` changes, and only then: `motion`'s
/// `layout` with a `layoutDependency`. The layout itself changes at once.
#[derive(Clone)]
pub struct Glide {
    state: Entity<Leg>,
    progress: f32,
}

struct Leg {
    key: SharedString,
    /// How many times the key has changed.
    nth: usize,
    /// Where the box was drawn as the key last changed.
    from: Option<Bounds<Pixels>>,
    shown: Option<Bounds<Pixels>>,
}

impl Glide {
    pub fn new(id: &'static str, key: &SharedString, window: &mut Window, cx: &mut App) -> Self {
        window.with_id(id, |window| {
            let state = window.use_keyed_state("leg", cx, |_, _| Leg {
                key: key.clone(),
                nth: 0,
                from: None,
                shown: None,
            });
            let nth = state.update(cx, |leg, _| {
                if leg.key != *key {
                    leg.key = key.clone();
                    leg.nth += 1;
                    leg.from = leg.shown;
                }
                leg.nth
            });
            let spring = if motion::reduced_motion(cx) {
                Transition::NONE
            } else {
                motion::SPRING_LAYOUT
            };
            // `motion` counts to 1000, which decides when the spring stops, and starts from rest
            // however fast the box was moving.
            let from = if nth == 0 { 1000. } else { 0. };
            let progress = animated_from(("glide", nth), from, 1000., spring, window, cx) / 1000.;
            Self { state, progress }
        })
    }

    /// Where to draw the box that the layout puts at `bounds`. Call it in prepaint.
    fn place(&self, bounds: Bounds<Pixels>, cx: &mut App) -> Bounds<Pixels> {
        let mix = |from: Pixels, to: Pixels| from + (to - from) * self.progress;
        self.state.update(cx, |leg, _| {
            let from = leg.from.unwrap_or(bounds);
            let shown = Bounds {
                origin: point(
                    mix(from.origin.x, bounds.origin.x),
                    mix(from.origin.y, bounds.origin.y),
                ),
                size: size(
                    mix(from.size.width, bounds.size.width),
                    mix(from.size.height, bounds.size.height),
                ),
            };
            leg.shown = Some(shown);
            shown
        })
    }

    /// Takes over painting the background and border of `element`, in the gliding box, with the
    /// browser's focus ring around it if `focused`.
    pub fn paint_behind(
        &self,
        mut element: gpui::Stateful<gpui::Div>,
        focused: bool,
    ) -> gpui::Stateful<gpui::Div> {
        let style = element.style();
        let fill = style.background.take().and_then(|fill| fill.color());
        let border = style.border_color.take();
        let radii = style.corner_radii.clone();
        let widths = style.border_widths.clone();
        let glide = self.clone();
        element.child(
            gpui::canvas(
                move |bounds, window, cx| {
                    let rem = window.rem_size();
                    let width = |side: &Option<gpui::AbsoluteLength>| {
                        side.map_or(px(0.), |width| width.to_pixels(rem))
                    };
                    let widths = Edges {
                        top: width(&widths.top),
                        right: width(&widths.right),
                        bottom: width(&widths.bottom),
                        left: width(&widths.left),
                    };
                    // An absolute child is placed inside the border.
                    let outer = bounds.extend(widths);
                    (glide.place(outer, cx), widths)
                },
                move |_, (bounds, widths), window, _| {
                    let rem = window.rem_size();
                    let radius = |corner: &Option<gpui::AbsoluteLength>| {
                        corner.map_or(px(0.), |radius| radius.to_pixels(rem))
                    };
                    let radii = Corners {
                        top_left: radius(&radii.top_left),
                        top_right: radius(&radii.top_right),
                        bottom_right: radius(&radii.bottom_right),
                        bottom_left: radius(&radii.bottom_left),
                    };
                    let mut paint = |grow, fill, widths, color| {
                        let bounds = bounds.dilate(px(grow));
                        window.paint_quad(gpui::quad(
                            bounds,
                            radii
                                .map(|radius| *radius + px(grow))
                                .clamp_radii_for_quad_size(bounds.size),
                            fill,
                            widths,
                            color,
                            BorderStyle::Solid,
                        ));
                    };
                    let border = border.unwrap_or_default();
                    paint(0., fill.unwrap_or_default(), widths, border);
                    if focused {
                        let clear = gpui::Background::default();
                        paint(2., clear, Edges::all(px(1.)), gpui::white());
                        paint(1., clear, Edges::all(px(2.)), rgb(0x005fcc).into());
                    }
                },
            )
            .cover(),
        )
    }
}

/// A child whose place glides but whose size does not, clipped to a gliding surface.
pub struct Glided {
    pub child: AnyElement,
    pub glide: Glide,
    pub surface: Glide,
}

impl Element for Glided {
    type RequestLayoutState = ();
    type PrepaintState = ();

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
    ) {
        let shown = self.glide.place(bounds, cx);
        window.with_element_offset(shown.origin - bounds.origin, |window| {
            self.child.prepaint(window, cx);
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let shown = self.surface.state.read(cx).shown;
        let mask = shown.map(|bounds| ContentMask { bounds });
        window.with_content_mask(mask, |window| self.child.paint(window, cx));
    }
}
