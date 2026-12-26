//! What opens a menu.

use crate::prelude::*;
use gpui::{Div, FocusHandle, Role, Stateful, accesskit::HasPopup};

/// What a menu tells the element that opens it.
///
/// Focus returns to [`focus_handle`](Self::focus_handle) when the menu closes, so the element
/// should track it: `Button::new("more").track_focus(&trigger.focus_handle)`, or
/// [`attach`](Self::attach) for an element of your own. A button also takes
/// `.opens(HasPopup::Menu, trigger.open)` for assistive technology.
pub struct MenuTrigger {
    /// Whether the menu is open, to style the element by.
    pub open: bool,
    /// The handle the opening element has to track, or the focus is lost when the menu closes.
    pub focus_handle: FocusHandle,
}

impl MenuTrigger {
    /// Makes `element` a button that takes focus and says whether the menu is open. Give it an
    /// `aria_label`: assistive technology doesn't name it by the text in it.
    pub fn attach(&self, element: Stateful<Div>) -> Stateful<Div> {
        element
            .track_focus(&self.focus_handle)
            .role(Role::Button)
            .aria_expanded(self.open)
            .aria(|node| node.set_has_popup(HasPopup::Menu))
    }
}
