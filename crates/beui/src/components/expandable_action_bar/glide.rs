//! `motion`'s `layout` animations of the bar: its surface stretches to a new width, and its
//! buttons glide to new places without stretching.
//!
//! The labels unfold in the layout itself at the same time. As in `motion`, a glide only makes up
//! for the jump there was when it started, so the two add up.

use crate::{prelude::*, vector::drawing};
use gpui::{Bounds, Element, Entity, GlobalElementId, InspectorElementId, LayoutId};
use std::panic::Location;

/// What makes the layout jump: whether the bar is expanded, the highlighted item, and the count.
type Key = (bool, Option<usize>, usize);

#[derive(Default)]
pub struct Bar {
    key: Option<Key>,
    /// How many times the layout has jumped.
    leg: usize,
    /// How many times the highlight has moved from one item to another.
    highlight_leg: usize,
    from: Option<From>,
    to: To,
    /// The width the layout gives the bar if nothing limits it, and how much wider it is drawn.
    width: f32,
    stretch: f32,
    /// The bar in the layout, in window coordinates.
    left: f32,
    room: f32,
    /// Where the centre of each button was drawn, and how wide the layout made it.
    shown: Vec<Option<(f32, f32)>>,
    highlight_from: Option<(f32, f32)>,
    highlight_shown: Option<(f32, f32)>,
}

/// What was drawn as the layout jumped. Centres are in window coordinates.
struct From {
    centers: Vec<Option<(f32, f32)>>,
    width: f32,
}

/// The layout right after it jumped. Centres are from the bar's left edge, and have the button's
/// width with them.
#[derive(Default)]
struct To {
    left: Option<f32>,
    centers: Vec<Option<(f32, f32)>>,
    width: Option<f32>,
}

/// One frame of a glide.
#[derive(Clone, Copy)]
pub struct Layout {
    /// How much wider than its layout the surface is drawn, from its left edge.
    pub stretch: f32,
    /// How far right of its layout the surface is drawn.
    pub shift: f32,
    progress: f32,
}

fn mix(from: f32, to: f32, progress: f32) -> f32 {
    from + (to - from) * progress
}

impl Bar {
    /// Starts a new glide if the layout is about to jump. Call it before [`layout`](Self::layout).
    /// Returns whether the bar has just expanded or collapsed.
    pub fn turn(&mut self, key: Key) -> bool {
        let Some(before) = self.key.replace(key) else {
            return false;
        };
        if before == key {
            return false;
        }
        self.leg += 1;
        self.from = (before.2 == key.2).then(|| From {
            centers: self.shown.clone(),
            width: if self.limited() {
                self.room
            } else {
                self.width
            } * self.stretch,
        });
        self.to = To::default();
        self.shown.truncate(key.2);
        if before.1 != key.1 {
            self.highlight_from = self.highlight_shown.take().filter(|_| before.1.is_some());
            if self.highlight_from.is_some() {
                self.highlight_leg += 1;
            }
        }
        before.0 != key.0
    }

    pub fn leg(&self) -> usize {
        self.leg
    }

    /// This frame of the glide, for a bar that is laid out `width` wide.
    pub fn layout(&mut self, width: f32, progress: f32) -> Layout {
        // The room is known from the last frame.
        let limited = self.limited();
        self.width = width;
        let width = if limited { width.min(self.room) } else { width };
        let to = *self.to.width.get_or_insert(width);
        self.stretch = match &self.from {
            Some(from) if to > 0. => mix(from.width, to, progress) / to,
            _ => 1.,
        };
        Layout {
            stretch: self.stretch,
            // `motion` works out the scale for the layout right after the jump, but the browser
            // applies it around the centre of a box that has grown since.
            shift: (1. - self.stretch) * (width - to) / 2.,
            progress,
        }
    }

    /// Whether there was less room for the bar than it needs, so that it scrolls.
    pub fn limited(&self) -> bool {
        // GPUI rounds the width of every part to a device pixel.
        let rounding = 1. + self.shown.len() as f32;
        self.room > 0. && self.room + rounding < self.width
    }

    /// How wide the layout made a button.
    pub fn button_width(&self, index: usize) -> f32 {
        self.shown
            .get(index)
            .copied()
            .flatten()
            .map_or(0., |(_, width)| width)
    }

    /// Where to draw the centre of a button that the layout put at `center`.
    fn place(&mut self, index: usize, center: f32, width: f32, layout: Layout) -> f32 {
        let at = center - self.left;
        let left = *self.to.left.get_or_insert(self.left);
        if self.to.centers.len() <= index {
            self.to.centers.resize(index + 1, None);
        }
        let (to, to_width) = *self.to.centers[index].get_or_insert((at, width));
        let from = self
            .from
            .as_ref()
            .and_then(|from| from.centers.get(index).copied().flatten());
        let shown = match from {
            Some((from, from_width)) => {
                // A badge that joins the row makes its button wider, and the left edges glide.
                let from = from + (to_width - from_width) / 2.;
                let glided = mix(from - left, to, layout.progress);
                self.left + layout.shift + layout.stretch * (at - to) + glided
            }
            None => center,
        };
        if self.shown.len() <= index {
            self.shown.resize(index + 1, None);
        }
        self.shown[index] = Some((shown, width));
        shown
    }

    /// Goes first in the row, so that the bar's place is known when the buttons are placed.
    pub fn probe(this: &Entity<Self>) -> impl IntoElement + use<> {
        let this = this.clone();
        gpui::canvas(
            move |bounds, window, cx| {
                this.update(cx, |this, _| {
                    let limited = this.limited();
                    this.left = bounds.left().into();
                    this.room = bounds.size.width.into();
                    if this.limited() != limited {
                        window.request_animation_frame();
                    }
                });
            },
            |_, _, _, _| {},
        )
        .cover()
    }
}

/// The highlight behind a button. It comes from the button it was on, but only shows inside its
/// new one, which clips it.
pub fn highlight(
    bar: &Entity<Bar>,
    color: Hsla,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let leg = bar.read(cx).highlight_leg;
    let progress = if leg == 0 {
        1.
    } else {
        animated_from(("highlight", leg), 0., 1., motion::SPRING_SWAP, window, cx)
    };
    let bar = bar.clone();
    drawing(move |bounds, window, cx| {
        let live = (f32::from(bounds.left()), f32::from(bounds.size.width));
        let (left, width) = bar.update(cx, |bar, _| {
            let from = bar.highlight_from.unwrap_or(live);
            let shown = (mix(from.0, live.0, progress), mix(from.1, live.1, progress));
            bar.highlight_shown = Some(shown);
            shown
        });
        let shown = Bounds::new(
            point(px(left), bounds.top()),
            size(px(width.max(0.)), bounds.size.height),
        );
        window.paint_quad(gpui::fill(shown, color).corner_radii(bounds.size.height / 2.));
    })
    .cover()
}

/// A button of the bar, drawn where it has glided to. The pointer finds it there too.
pub struct Glided {
    child: AnyElement,
    index: usize,
    layout: Layout,
    bar: Entity<Bar>,
}

impl Glided {
    pub fn new(child: impl IntoElement, index: usize, layout: Layout, bar: &Entity<Bar>) -> Self {
        Self {
            child: child.into_any_element(),
            index,
            layout,
            bar: bar.clone(),
        }
    }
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
        let center = f32::from(bounds.center().x);
        let width = f32::from(bounds.size.width);
        let shown = self.bar.update(cx, |bar, _| {
            bar.place(self.index, center, width, self.layout)
        });
        window.with_element_offset(point(px(shown - center), px(0.)), |window| {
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
        self.child.paint(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chrome's numbers for the preview as it expands: the badge makes the bar 18px wider at once.
    #[test]
    fn a_glide_starts_where_the_button_was() {
        let mut bar = Bar::default();
        bar.turn((false, Some(0), 6));
        bar.left = 242.;
        let still = bar.layout(236., 1.);
        assert_eq!(bar.place(0, 265., 32., still), 265.);
        bar.turn((true, Some(0), 6));
        bar.left = 233.;
        let start = bar.layout(254., 0.);
        assert!((start.stretch - 0.929134).abs() < 1e-5);
        assert_eq!(bar.place(0, 256., 32., start), 265.);
        assert_eq!(bar.place(4, 417., 50., start), 417., "a new button");
        let end = bar.layout(254., 1.);
        assert_eq!((end.stretch, bar.place(0, 256., 32., end)), (1., 256.));
    }

    /// Chrome's numbers 48ms after that, when the labels have made the bar 361.3px wide.
    #[test]
    fn a_surface_that_grows_as_it_glides_is_off_its_left_edge() {
        let mut bar = Bar::default();
        bar.turn((false, Some(0), 6));
        bar.layout(236., 1.);
        bar.turn((true, Some(0), 6));
        bar.layout(254., 0.);
        let later = bar.layout(361.3, 0.418);
        assert!((later.stretch - 0.9588).abs() < 1e-3);
        assert!((later.shift - 2.21).abs() < 0.02);
    }

    #[test]
    fn a_turn_halfway_starts_from_what_was_drawn() {
        let mut bar = Bar::default();
        bar.turn((false, None, 1));
        bar.left = 0.;
        let still = bar.layout(100., 1.);
        bar.place(0, 50., 32., still);
        bar.turn((true, None, 1));
        let half = bar.layout(200., 0.5);
        let shown = bar.place(0, 100., 32., half);
        bar.turn((false, None, 1));
        let back = bar.layout(100., 0.);
        assert_eq!(bar.place(0, 50., 32., back), shown);
        assert_eq!(back.stretch * 100., 150.);
    }
}
