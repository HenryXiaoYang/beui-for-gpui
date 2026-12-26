use crate::prelude::*;
use gpui::{Bounds, Element, GlobalElementId, InspectorElementId, LayoutId};
use std::{cell::Cell, panic::Location};

/// What a message tells the bubbles in it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct BubbleContext {
    /// The message follows one of the same speaker.
    pub(crate) continued: bool,
}

thread_local! {
    static CONTEXT: Cell<BubbleContext> = const { Cell::new(BubbleContext { continued: false }) };
}

pub(super) fn bubble_context() -> BubbleContext {
    CONTEXT.get()
}

/// Whether what is being rendered is in a message that has been in its scroller for a while.
pub(super) fn settled() -> bool {
    #[cfg(feature = "message-scroller")]
    let settled = crate::message_scroller::settled();
    #[cfg(not(feature = "message-scroller"))]
    let settled = false;
    settled
}

#[cfg_attr(not(feature = "message"), allow(dead_code))]
pub(crate) fn with_bubble_context(
    context: BubbleContext,
    child: impl IntoElement,
) -> impl IntoElement {
    Provider {
        context,
        child: child.into_any_element(),
    }
}

struct Provider {
    context: BubbleContext,
    child: AnyElement,
}

impl Provider {
    fn within<R>(&mut self, run: impl FnOnce(&mut AnyElement) -> R) -> R {
        let outer = CONTEXT.replace(self.context);
        let result = run(&mut self.child);
        CONTEXT.set(outer);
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
