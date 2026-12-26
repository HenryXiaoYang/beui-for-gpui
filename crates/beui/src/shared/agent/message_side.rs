use crate::prelude::*;
use gpui::{Bounds, Element, GlobalElementId, InspectorElementId, LayoutId};
use std::{cell::Cell, panic::Location};

/// Which side of a conversation a message is on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MessageSide {
    #[default]
    Start,
    End,
}

thread_local! {
    static SIDE: Cell<Option<MessageSide>> = const { Cell::new(None) };
}

/// The side of the message around the element being rendered.
pub(crate) fn message_side() -> Option<MessageSide> {
    SIDE.get()
}

/// Tells everything in `child` which side its message is on.
pub(crate) fn with_message_side(side: MessageSide, child: impl IntoElement) -> impl IntoElement {
    Provider {
        side,
        child: child.into_any_element(),
    }
}

struct Provider {
    side: MessageSide,
    child: AnyElement,
}

impl Provider {
    fn within<R>(&mut self, run: impl FnOnce(&mut AnyElement) -> R) -> R {
        let outer = SIDE.replace(Some(self.side));
        let result = run(&mut self.child);
        SIDE.set(outer);
        result
    }
}

impl Element for Provider {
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
        (self.within(|child| child.request_layout(window, cx)), ())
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
        // Lists render their items here.
        self.within(|child| child.prepaint(window, cx));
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
