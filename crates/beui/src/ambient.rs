//! What an element tells everything inside it, as with React's context.

// Only some components use it.
#![cfg_attr(not(feature = "all"), allow(dead_code))]

use crate::prelude::*;
use gpui::{Bounds, Element, GlobalElementId, InspectorElementId, LayoutId};
use std::{cell::RefCell, panic::Location, thread::LocalKey};

/// What is told, in a `thread_local!`. Elements are built and laid out one inside the other, so it
/// is always what the nearest element around says.
pub(crate) type Ambient<T> = &'static LocalKey<RefCell<T>>;

/// Runs `run` while `ambient` is `value`, and puts back what it was, also after a panic, which tests
/// may catch.
pub(crate) fn within<T, R>(ambient: Ambient<T>, value: T, run: impl FnOnce() -> R) -> R {
    struct Restore<T: 'static>(Ambient<T>, Option<T>);
    impl<T> Drop for Restore<T> {
        fn drop(&mut self) {
            if let Some(outer) = self.1.take() {
                self.0.set(outer);
            }
        }
    }
    let _outer = Restore(ambient, Some(ambient.replace(value)));
    run()
}

/// Makes `ambient` be what `change` makes of it for everything in `child`. Lays out and paints as
/// the child.
pub(crate) fn provide<T: 'static>(
    ambient: Ambient<T>,
    change: impl Fn(&T) -> T + 'static,
    child: impl IntoElement,
) -> impl IntoElement {
    Provider {
        ambient,
        change,
        child: child.into_any_element(),
    }
}

struct Provider<T: 'static, F> {
    ambient: Ambient<T>,
    change: F,
    child: AnyElement,
}

impl<T, F: Fn(&T) -> T> Provider<T, F> {
    fn within<R>(&mut self, run: impl FnOnce(&mut AnyElement) -> R) -> R {
        let value = self.ambient.with_borrow(&self.change);
        within(self.ambient, value, || run(&mut self.child))
    }
}

impl<T: 'static, F: Fn(&T) -> T + 'static> Element for Provider<T, F> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    thread_local!(static DEPTH: RefCell<usize> = const { RefCell::new(0) });

    #[test]
    fn it_is_put_back_also_after_a_panic() {
        let depth = || DEPTH.with_borrow(|depth| *depth);
        assert_eq!(
            within(&DEPTH, 1, || (within(&DEPTH, 2, depth), depth())),
            (2, 1)
        );
        let stopped = catch_unwind(AssertUnwindSafe(|| within(&DEPTH, 3, || panic!("stop"))));
        assert!(stopped.is_err());
        assert_eq!(depth(), 0);
    }
}
