//! What a chart shares with its parts, in place of a React context.

use crate::prelude::*;
use gpui::{Bounds, Element, GlobalElementId, InspectorElementId, LayoutId};
use std::{any::Any, cell::RefCell, panic::Location, rc::Rc};

thread_local! {
    /// The contexts around the element being laid out, innermost last.
    static CONTEXTS: RefCell<Vec<Rc<dyn Any>>> = const { RefCell::new(Vec::new()) };
}

/// Lets the parts in `child` find `context` with [`context`]. Lays out and paints as the child.
pub(crate) fn provide<T: 'static>(context: Rc<T>, child: impl IntoElement) -> Provider {
    Provider {
        context,
        child: child.into_any_element(),
    }
}

/// The nearest `T` around the part that is being rendered. Parts render as they are laid out, or
/// as an element around them is prepainted.
pub(crate) fn context<T: 'static>() -> Option<Rc<T>> {
    CONTEXTS.with_borrow(|contexts| {
        let mut known = contexts.iter().rev();
        known.find_map(|context| context.clone().downcast().ok())
    })
}

pub(crate) struct Provider {
    context: Rc<dyn Any>,
    child: AnyElement,
}

impl Provider {
    fn within<R>(&mut self, run: impl FnOnce(&mut AnyElement) -> R) -> R {
        CONTEXTS.with_borrow_mut(|contexts| contexts.push(self.context.clone()));
        let result = run(&mut self.child);
        CONTEXTS.with_borrow_mut(|contexts| contexts.pop());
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
        let layout = self.within(|child| child.request_layout(window, cx));
        (layout, ())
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
