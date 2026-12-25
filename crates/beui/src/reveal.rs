//! A box that opens to the height of its content.

// Only some components use it.
#![cfg_attr(not(feature = "all"), allow(dead_code))]

use crate::prelude::*;
use gpui::{
    Bounds, ContentMask, Element, Entity, GlobalElementId, InspectorElementId, LayoutId, Style,
    relative,
};
use std::{cell::Cell, panic::Location};

/// Shows `child` at its own height when `open` and `closed` high when not, and moves between them
/// with `transition`. While open it also moves when the child's own height changes.
///
/// The child is always laid out, so its height is known before it opens, but it is only painted,
/// and reachable by the pointer, Tab and assistive technology, while some of it can be seen. The
/// first frame is right without a measurement: open means the child's height, whatever that is.
pub(crate) fn reveal(
    id: impl Into<ElementId>,
    open: bool,
    closed: Pixels,
    transition: Transition,
    child: impl IntoElement,
    window: &mut Window,
    cx: &mut App,
) -> Reveal {
    window.with_id(id, |window| {
        let state = window.use_keyed_state("measured", cx, |_, _| None::<Measured>);
        let measured = *state.read(cx);
        let follow = open && measured.is_some_and(|measured| measured.follow);
        let target = if open {
            measured.map(|m| if follow { m.shown } else { m.target })
        } else {
            Some(closed)
        };
        let height = target.map(|target| {
            let initial = measured.map_or(target, |measured| measured.shown);
            let transition = if follow { Transition::NONE } else { transition };
            animated_from("height", initial, target, transition, window, cx)
        });
        Reveal {
            child: child.into_any_element(),
            visible: open || height != target,
            height: height.filter(|_| !follow),
            target,
            closed: (!open).then_some(closed),
            state,
        }
    })
}

/// What a [`reveal`] saw when it was last laid out.
#[derive(Clone, Copy, PartialEq)]
struct Measured {
    /// The height of the child, once every reveal inside it has arrived.
    target: Pixels,
    /// The height the child was shown at.
    shown: Pixels,
    /// A reveal inside the child is moving while this one stands still, so this one goes along.
    follow: bool,
}

impl Measured {
    fn new(natural: Pixels, growth: Pixels, shown: Pixels, last: Option<Self>) -> Self {
        let mut target = natural + growth;
        // Rounding to device pixels must not look like a new target in every frame.
        if growth != px(0.)
            && let Some(last) = last
            && (last.target - target).abs() < px(1.)
        {
            target = last.target;
        }
        Self {
            target,
            shown,
            follow: growth != px(0.) && (shown - natural).abs() < px(1.),
        }
    }
}

pub(crate) struct Reveal {
    child: AnyElement,
    visible: bool,
    /// `None` for the child's own. Springs can take it below zero, where the box is empty.
    pub height: Option<Pixels>,
    /// Where the height is going. `None` in the first frame, if open.
    pub target: Option<Pixels>,
    /// The height to end at when closing.
    closed: Option<Pixels>,
    state: Entity<Option<Measured>>,
}

thread_local! {
    /// How much taller the content that is being laid out will get by itself, from the reveals
    /// that are moving in it.
    // shortcut: reveals side by side are added up, which is only off until they stop; tell rows
    // from columns when one shows.
    static GROWTH: Cell<Pixels> = const { Cell::new(px(0.)) };
}

impl Element for Reveal {
    type RequestLayoutState = LayoutId;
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
    ) -> (LayoutId, LayoutId) {
        let child = self.child.request_layout(window, cx);
        let mut style = Style {
            flex_shrink: 0.,
            overflow: point(gpui::Overflow::Hidden, gpui::Overflow::Hidden),
            ..Style::default()
        };
        style.size.width = relative(1.).into();
        if let Some(height) = self.height {
            style.size.height = height.max(px(0.)).into();
        }
        (window.request_layout(style, [child], cx), child)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        child: &mut LayoutId,
        window: &mut Window,
        cx: &mut App,
    ) {
        let natural = window.layout_bounds(*child).size.height;
        let outside = GROWTH.replace(px(0.));
        if self.visible {
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                self.child.prepaint(window, cx)
            });
        }
        let shown = bounds.size.height;
        let last = *self.state.read(cx);
        let measured = Measured::new(natural, GROWTH.get(), shown, last);
        GROWTH.set(outside + self.closed.unwrap_or(measured.target) - shown);
        self.state.update(cx, |state, _| {
            if *state != Some(measured) {
                *state = Some(measured);
                window.request_animation_frame();
            }
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut LayoutId,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if self.visible {
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                self.child.paint(window, cx)
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_still_reveal_goes_along_with_one_inside_it() {
        let still = Measured::new(px(100.), px(0.), px(100.), None);
        assert_eq!((still.target, still.follow), (px(100.), false));
        let moving = Measured::new(px(120.), px(30.), px(120.), Some(still));
        assert_eq!((moving.target, moving.follow), (px(150.), true));
        let both = Measured::new(px(120.), px(30.), px(40.), Some(still));
        assert_eq!((both.target, both.follow), (px(150.), false));
    }

    #[test]
    fn rounding_does_not_move_the_target() {
        let first = Measured::new(px(120.), px(30.), px(40.), None);
        let next = Measured::new(px(130.4), px(20.), px(60.), Some(first));
        assert_eq!(next.target, px(150.));
        let settled = Measured::new(px(150.4), px(0.), px(150.), Some(next));
        assert_eq!(settled.target, px(150.4));
    }
}
