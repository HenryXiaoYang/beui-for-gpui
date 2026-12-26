//! `motion`'s layout animation for a rounded surface around contents that keep their size.

use crate::{Effect, Transform, prelude::*};
use gpui::{
    BorderStyle, Bounds, ContentMask, Edges, Element, Entity, GlobalElementId, InspectorElementId,
    LayoutId,
};
use std::panic::Location;

/// A surface that takes its new place in the layout at once and springs there on screen, each time
/// `key` changes.
pub struct Surface {
    leg: Entity<Leg>,
    /// Overshoots 1.
    progress: f32,
    pub moving: bool,
}

/// How a part moves while its surface does.
#[derive(Clone, Copy, PartialEq)]
pub enum Moves {
    /// Along with the surface's left edge.
    Along,
    /// Not at all: something new waits in its place for the surface to reach it.
    Not,
    /// Stretched with the surface.
    Stretched,
}

struct Leg {
    key: bool,
    /// How many times the key has changed.
    nth: usize,
    /// Where it was in the window as the key last changed.
    // shortcut: scrolling during the half second it moves shows as lag; measure against a
    // container if one of these ends up in a list that scrolls while it opens.
    from: Option<Bounds<Pixels>>,
    shown: Bounds<Pixels>,
    /// Where it is in the layout.
    place: Bounds<Pixels>,
}

impl Leg {
    /// How far `motion` stretches the surface, and with it what doesn't have a layout animation of
    /// its own.
    fn stretch(&self) -> f32 {
        if self.place.size.width > px(0.) {
            self.shown.size.width / self.place.size.width
        } else {
            1.
        }
    }
}

impl Surface {
    pub fn new(key: bool, transition: Transition, window: &mut Window, cx: &mut App) -> Self {
        let leg = window.use_keyed_state("surface", cx, |_, _| Leg {
            key,
            nth: 0,
            from: None,
            shown: Bounds::default(),
            place: Bounds::default(),
        });
        let nth = leg.update(cx, |leg, _| {
            if leg.key != key {
                leg.key = key;
                leg.nth += 1;
                leg.from = Some(leg.shown);
            }
            leg.nth
        });
        // `motion` runs these from 0 to 1000, which decides when the spring has settled, and from
        // rest however fast the surface was moving.
        let from = if nth == 0 { 1000. } else { 0. };
        let progress = animated_from(("leg", nth), from, 1000., transition, window, cx) / 1000.;
        Self {
            leg,
            progress,
            moving: progress != 1.,
        }
    }

    /// The surface's outline, and its focus ring if it has one. Goes in the surface.
    pub fn outline(&self, border: Hsla, ring: Option<Hsla>) -> impl IntoElement + use<> {
        let leg = self.leg.clone();
        gpui::canvas(
            |_, _, _| {},
            move |_, _, window, cx| {
                let leg = leg.read(cx);
                let mut line = |inset: Pixels, width: f32, color: Hsla| {
                    let bounds = leg.shown.inset(inset);
                    let side = px(width * leg.stretch());
                    window.paint_quad(gpui::quad(
                        bounds,
                        bounds.size.height / 2.,
                        gpui::transparent_black(),
                        Edges {
                            top: px(width),
                            bottom: px(width),
                            left: side,
                            right: side,
                        },
                        color,
                        BorderStyle::Solid,
                    ));
                };
                line(px(0.), 1., border);
                if let Some(ring) = ring {
                    line(px(1.), 2., ring);
                }
            },
        )
        .cover()
    }

    /// Something in the surface, cut off at the inside of its outline.
    pub fn part(&self, moves: Moves, child: Effect) -> impl IntoElement + use<> {
        Part {
            leg: self.leg.clone(),
            moves,
            child,
        }
    }

    /// `child` has the surface's size in the layout. Its rounded ends cut it while it moves.
    pub fn show(self, child: Effect) -> impl IntoElement {
        Shown {
            surface: self,
            child,
        }
    }
}

struct Shown {
    surface: Surface,
    child: Effect,
}

struct Part {
    leg: Entity<Leg>,
    moves: Moves,
    child: Effect,
}

macro_rules! element {
    ($name:ident) => {
        impl Element for $name {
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
                self.child.request_layout(None, None, window, cx)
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
                self.place(bounds, window, cx);
            }

            fn paint(
                &mut self,
                _: Option<&GlobalElementId>,
                _: Option<&InspectorElementId>,
                bounds: Bounds<Pixels>,
                _: &mut (),
                _: &mut (),
                window: &mut Window,
                cx: &mut App,
            ) {
                self.draw(bounds, window, cx);
            }
        }
    };
}

element!(Shown);
element!(Part);

impl Shown {
    fn place(&mut self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let progress = self.surface.progress;
        let mix = |from: Pixels, to: Pixels| from + (to - from) * progress;
        let shown = self.surface.leg.update(cx, |leg, _| {
            let from = leg.from.unwrap_or(bounds);
            leg.place = bounds;
            leg.shown = Bounds {
                origin: point(
                    mix(from.origin.x, bounds.origin.x),
                    mix(from.origin.y, bounds.origin.y),
                ),
                size: size(
                    mix(from.size.width, bounds.size.width),
                    mix(from.size.height, bounds.size.height),
                ),
            };
            leg.shown
        });
        window.with_element_offset(shown.origin - bounds.origin, |window| {
            self.child.prepaint(None, None, shown, &mut (), window, cx);
        });
    }

    fn draw(&mut self, _: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let shown = self.surface.leg.read(cx).shown;
        self.child
            .paint(None, None, shown, &mut (), &mut (), window, cx);
    }
}

impl Part {
    /// How far it is from where the surface would take it.
    fn offset(&self, cx: &App) -> gpui::Point<Pixels> {
        if self.moves != Moves::Not {
            return Default::default();
        }
        let leg = self.leg.read(cx);
        leg.place.origin - leg.shown.origin
    }

    fn place(&mut self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let offset = self.offset(cx);
        window.with_element_offset(offset, |window| {
            self.child
                .prepaint(None, None, bounds + offset, &mut (), window, cx);
        });
    }

    fn draw(&mut self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let bounds = bounds + self.offset(cx);
        let leg = self.leg.read(cx);
        let (stretch, shown) = (leg.stretch(), leg.shown);
        if self.moves == Moves::Stretched {
            let left = (shown.origin.x - bounds.origin.x) / bounds.size.width.max(px(1.));
            self.child = std::mem::replace(&mut self.child, effect(div()))
                .transform(Transform::new().scale_xy(stretch, 1.))
                .origin(left, 0.5);
        }
        let inside = Bounds {
            origin: shown.origin + point(px(stretch), px(1.)),
            size: size(
                shown.size.width - px(2. * stretch),
                shown.size.height - px(2.),
            ),
        };
        let mask = ContentMask { bounds: inside };
        window.with_content_mask(Some(mask), |window| {
            self.child
                .paint(None, None, bounds, &mut (), &mut (), window, cx);
        });
    }
}
