//! Keeps the parts of a component apart from the same parts of another.

// Only some components use it.
#![cfg_attr(not(feature = "all"), allow(dead_code))]

use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, Pixels, SharedString, Window,
};
use std::{cell::RefCell, collections::HashMap, panic::Location, rc::Rc};

/// Names elements by their words, and tells those with the same words apart. Everything in which
/// ids have to differ shares one, for one frame.
#[derive(Clone, Default)]
pub(crate) struct Names(Rc<RefCell<HashMap<SharedString, u64>>>);

impl Names {
    pub fn id(&self, words: &SharedString) -> ElementId {
        let mut names = self.0.borrow_mut();
        let count = names.entry(words.clone()).or_default();
        *count += 1;
        ElementId::NamedInteger(words.clone(), *count)
    }
}

/// What `build` returns, with everything in it told apart from the same things elsewhere by `id`.
///
/// `Window::with_id` does that for state that is used while building, but not for the ids of the
/// elements: two components whose roots both have `.id("root")` would share their clicks and hover,
/// and stop a debug build once a screen reader looks at them.
pub(crate) fn scoped<E: IntoElement>(
    id: impl Into<ElementId>,
    window: &mut Window,
    build: impl FnOnce(&mut Window) -> E,
) -> Scoped {
    let id = id.into();
    let child = window.with_id(id.clone(), build).into_any_element();
    Scoped { id, child }
}

/// Takes no part in the layout: its child is where it would be.
pub(crate) struct Scoped {
    id: ElementId,
    child: AnyElement,
}

impl Element for Scoped {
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
        (self.child.request_layout(window, cx), ())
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
        self.child.prepaint(window, cx);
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
    use super::scoped;
    use crate::prelude::*;
    use gpui::{Context, Modifiers, Render, Role, TestAppContext};
    use std::{cell::RefCell, rc::Rc};

    struct Page(Rc<RefCell<Vec<usize>>>);

    impl Render for Page {
        fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().flex().children([0, 1].map(|i| {
                let clicked = self.0.clone();
                scoped(("part", i), window, |_| {
                    div()
                        .id("button")
                        .size(px(20.))
                        .role(Role::Button)
                        .on_click(move |_, _, _| clicked.borrow_mut().push(i))
                })
            }))
        }
    }

    #[gpui::test]
    fn equal_ids_in_two_scopes_are_two_elements(cx: &mut TestAppContext) {
        let clicked = Rc::new(RefCell::new(Vec::new()));
        let (_, cx) = cx.add_window_view(|_, _| Page(clicked.clone()));
        // GPUI panics here if a screen reader would find one id twice.
        cx.simulate_accessibility_activation();
        cx.update(|window, _| window.refresh());
        cx.simulate_click(point(px(30.), px(10.)), Modifiers::default());
        assert_eq!(*clicked.borrow(), [1]);
    }
}
