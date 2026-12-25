//! What opens a menu.

use crate::prelude::*;
use gpui::{Div, FocusHandle, Role, Stateful};

/// What a menu tells the element that opens it.
///
/// Focus returns to [`focus_handle`](Self::focus_handle) when the menu closes, so the element
/// should track it: `Button::new("more").track_focus(&trigger.focus_handle)`, or
/// [`attach`](Self::attach) for an element of your own.
pub struct MenuTrigger {
    /// Whether the menu is open, to style the element by.
    pub open: bool,
    pub focus_handle: FocusHandle,
}

impl MenuTrigger {
    /// Makes `element` a button that takes focus and says whether the menu is open.
    pub fn attach(&self, element: Stateful<Div>) -> Stateful<Div> {
        element
            .track_focus(&self.focus_handle)
            .role(Role::Button)
            .aria_expanded(self.open)
    }
}
