//! What an activity's rows are seen through.

use crate::{motion::SPRING_LAYOUT, prelude::*};
use gpui::{
    Bounds, Element, GlobalElementId, InspectorElementId, LayoutId, Pixels, Style,
    linear_color_stop, linear_gradient, relative,
};
use std::{cell::Cell, panic::Location, rc::Rc};

/// Rows that glide up while more of them come in than fit.
pub(super) struct Stream {
    pub(super) rows: AnyElement,
    pub(super) working: bool,
    pub(super) max_height: f32,
    /// Told whether not all rows fit.
    pub(super) capped: Rc<Cell<bool>>,
}

impl Element for Stream {
    type RequestLayoutState = LayoutId;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some("stream".into())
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
        let rows = self.rows.request_layout(window, cx);
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        if self.working {
            style.size.height = px(self.max_height).into();
        }
        (window.request_layout(style, [rows], cx), rows)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        rows: &mut LayoutId,
        window: &mut Window,
        cx: &mut App,
    ) {
        let height = f32::from(window.layout_bounds(*rows).size.height);
        self.capped.set(height > self.max_height);
        let offset = if self.working {
            (self.max_height - height).min(0.)
        } else {
            0.
        };
        let glide = if motion::reduced_motion(cx) {
            Transition::NONE
        } else {
            SPRING_LAYOUT
        };
        // Rows that are there from the start glide up to their end too.
        let y = animated_from("offset", 0., offset, glide, window, cx);
        window.with_element_offset(point(px(0.), px(y)), |window| {
            self.rows.prepaint(window, cx);
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut LayoutId,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.rows.paint(window, cx);
    }
}

/// A mask that fades the top, and with `both` also the bottom, if not all rows fit.
pub(super) fn fade(capped: Rc<Cell<bool>>, both: bool) -> impl IntoElement {
    const FADE: Pixels = px(12.);
    let edge = |degrees| {
        let clear = linear_color_stop(gpui::transparent_black(), 0.);
        linear_gradient(degrees, clear, linear_color_stop(gpui::black(), 1.))
    };
    crate::vector::drawing(move |bounds, window, _| {
        let mut solid = bounds;
        if capped.get() {
            let band = |top| Bounds::new(point(bounds.left(), top), size(bounds.size.width, FADE));
            solid.origin.y += FADE;
            solid.size.height -= FADE;
            window.paint_quad(gpui::fill(band(bounds.top()), edge(180.)));
            if both {
                solid.size.height -= FADE;
                window.paint_quad(gpui::fill(band(bounds.bottom() - FADE), edge(0.)));
            }
        }
        window.paint_quad(gpui::fill(solid, gpui::black()));
    })
    .size_full()
}
