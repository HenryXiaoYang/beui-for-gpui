//! One of the two screens.

use gpui::{
    AnyElement, App, Bounds, ContentMask, Element, ElementId, GlobalElementId, InspectorElementId,
    LayoutId, Pixels, Window,
};
use std::panic::Location;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LayerState {
    Active,
    /// Still drawn, but the pointer goes through it.
    Leaving,
    /// Only takes up its space.
    Hidden,
}

pub(super) struct Layer {
    pub state: LayerState,
    pub screen: AnyElement,
}

impl Element for Layer {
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
        (self.screen.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        match self.state {
            LayerState::Active => {
                self.screen.prepaint(window, cx);
            }
            LayerState::Leaving => {
                // What the pointer can reach is decided here, and what shows only while painting.
                let nowhere = ContentMask::default();
                window.with_content_mask(Some(nowhere), |window| {
                    self.screen.prepaint(window, cx);
                });
            }
            LayerState::Hidden => {}
        }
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
        if self.state != LayerState::Hidden {
            self.screen.paint(window, cx);
        }
    }
}
