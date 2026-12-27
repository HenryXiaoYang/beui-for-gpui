//! What a chart shares with its parts, in place of a React context.

use crate::{ambient, prelude::*};
use std::{any::Any, cell::RefCell, rc::Rc};

thread_local! {
    /// The contexts around the element being laid out, innermost last.
    static CONTEXTS: RefCell<Vec<Rc<dyn Any>>> = const { RefCell::new(Vec::new()) };
}

/// Lets the parts in `child` find `context` with [`context`]. Lays out and paints as the child.
pub(crate) fn provide<T: 'static>(context: Rc<T>, child: impl IntoElement) -> impl IntoElement {
    let inner = move |outer: &Vec<Rc<dyn Any>>| {
        let mut contexts = outer.clone();
        contexts.push(context.clone());
        contexts
    };
    ambient::provide(&CONTEXTS, inner, child)
}

/// The nearest `T` around the part that is being rendered. Parts render as they are laid out, or
/// as an element around them is prepainted.
pub(crate) fn context<T: 'static>() -> Option<Rc<T>> {
    CONTEXTS.with_borrow(|contexts| {
        let mut known = contexts.iter().rev();
        known.find_map(|context| context.clone().downcast().ok())
    })
}
