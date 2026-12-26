use super::SmoothScrollHandle;
use crate::prelude::*;
use gpui::{Bounds, Element, GlobalElementId, InspectorElementId, LayoutId, Point};
use std::{cell::RefCell, panic::Location};

thread_local! {
    static ENCLOSING: RefCell<Option<SmoothScrollHandle>> = const { RefCell::new(None) };
}

/// The handle of the [`SmoothScroll`](super::SmoothScroll) around what is being rendered.
pub(super) fn enclosing() -> Option<SmoothScrollHandle> {
    ENCLOSING.with_borrow(Clone::clone)
}

type OnBounds = Box<dyn Fn(Bounds<Pixels>, &mut Window, &mut App)>;

/// Wraps an element without changing its layout.
pub(super) struct Frame {
    child: AnyElement,
    scope: Option<SmoothScrollHandle>,
    shift: Point<Pixels>,
    on_bounds: Option<OnBounds>,
}

impl Frame {
    pub fn new(child: impl IntoElement) -> Self {
        Self {
            child: child.into_any_element(),
            scope: None,
            shift: Point::default(),
            on_bounds: None,
        }
    }

    /// Makes `handle` the [`enclosing`] one for the child.
    pub fn scope(mut self, handle: SmoothScrollHandle) -> Self {
        self.scope = Some(handle);
        self
    }

    /// Moves the child and where it takes clicks, but not its place in the layout.
    pub fn shift(mut self, by: Point<Pixels>) -> Self {
        self.shift = by;
        self
    }

    /// Reports where the layout put the child, without the shift, in window coordinates.
    pub fn on_bounds(
        mut self,
        report: impl Fn(Bounds<Pixels>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_bounds = Some(Box::new(report));
        self
    }

    fn within<R>(&mut self, run: impl FnOnce(&mut AnyElement) -> R) -> R {
        let Some(scope) = &self.scope else {
            return run(&mut self.child);
        };
        let outer = ENCLOSING.replace(Some(scope.clone()));
        let result = run(&mut self.child);
        ENCLOSING.set(outer);
        result
    }
}

impl Element for Frame {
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
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(report) = &self.on_bounds {
            report(bounds, window, cx);
        }
        let shift = self.shift;
        // Lists render their items here.
        self.within(|child| {
            window.with_element_offset(shift, |window| child.prepaint(window, cx));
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
