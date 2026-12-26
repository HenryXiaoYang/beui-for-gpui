//! What a component tells everything inside it, as with React's context.

use crate::prelude::*;
use gpui::{Bounds, Element, GlobalElementId, InspectorElementId, LayoutId};
use std::{cell::RefCell, panic::Location, thread::LocalKey};

pub(crate) type Ambient<T> = &'static LocalKey<RefCell<T>>;

/// Runs `run` while `ambient` is `value`, and puts back what it was.
pub(crate) fn within<T, R>(ambient: Ambient<T>, value: T, run: impl FnOnce() -> R) -> R {
    let outer = ambient.replace(value);
    let result = run();
    ambient.set(outer);
    result
}

/// Makes `ambient` be `value` for everything in `child`.
pub(crate) fn provide<T: Clone + 'static>(
    ambient: Ambient<T>,
    value: T,
    child: impl IntoElement,
) -> impl IntoElement {
    Provider {
        ambient,
        value,
        child: child.into_any_element(),
    }
}

struct Provider<T: 'static> {
    ambient: Ambient<T>,
    value: T,
    child: AnyElement,
}

impl<T: Clone + 'static> Element for Provider<T> {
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
        let child = &mut self.child;
        let layout = within(self.ambient, self.value.clone(), || {
            child.request_layout(window, cx)
        });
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
        // Lists render their items here.
        let child = &mut self.child;
        within(self.ambient, self.value.clone(), || {
            child.prepaint(window, cx)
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
