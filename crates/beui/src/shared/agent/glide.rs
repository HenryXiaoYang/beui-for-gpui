use crate::{motion::SPRING_LAYOUT_FROM_REST, prelude::*};
use gpui::{Bounds, Element, GlobalElementId, InspectorElementId, LayoutId, canvas};
use std::{cell::Cell, panic::Location, rc::Rc};

/// The top of a list whose rows glide. It goes in the list, before them.
#[derive(Clone, Default)]
pub(crate) struct Origin(Rc<Cell<Pixels>>);

impl Origin {
    pub(crate) fn probe(&self) -> impl IntoElement + use<> {
        let top = self.0.clone();
        let probe = canvas(move |bounds, _, _| top.set(bounds.top()), |_, _, _, _| {});
        div().absolute().top_0().left_0().size_0().child(probe)
    }
}

/// `row`, which glides to its new place when what is above it takes more or less room: `layout`
/// with `"position"`. `place` is told how far from the origin that is.
pub(crate) fn gliding(
    id: impl Into<ElementId>,
    origin: &Origin,
    place: &Rc<Cell<f32>>,
    row: impl IntoElement,
) -> impl IntoElement {
    Gliding {
        id: id.into(),
        origin: origin.clone(),
        place: place.clone(),
        row: row.into_any_element(),
    }
}

struct Gliding {
    id: ElementId,
    origin: Origin,
    place: Rc<Cell<f32>>,
    row: AnyElement,
}

impl Element for Gliding {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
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
        (self.row.request_layout(window, cx), ())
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
        let glide = if motion::reduced_motion(cx) {
            Transition::NONE
        } else {
            SPRING_LAYOUT_FROM_REST
        };
        let top = f32::from(bounds.top() - self.origin.0.get());
        self.place.set(top);
        let at = animated("top", top, glide, window, cx);
        window.with_element_offset(point(px(0.), px(at - top)), |window| {
            self.row.prepaint(window, cx);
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
        self.row.paint(window, cx);
    }
}
