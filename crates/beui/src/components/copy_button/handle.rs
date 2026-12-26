use gpui::{App, Window};
use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};

pub type Action = Rc<Press>;
type Press = dyn Fn(&mut Window, &mut App);

/// Presses a button from code, as a click would. Keep it with your state and give it to the
/// button's `handle`.
#[derive(Clone, Default)]
pub struct Handle(Rc<RefCell<Option<Weak<Press>>>>);

impl Handle {
    /// Does nothing while the button is busy, disabled or not there.
    pub fn press(&self, window: &mut Window, cx: &mut App) {
        if let Some(action) = self.action() {
            action(window, cx);
        }
    }

    fn action(&self) -> Option<Action> {
        self.0.borrow().as_ref()?.upgrade()
    }

    /// The element on screen has to own `action`, so that it is gone together with the button.
    pub(crate) fn set(&self, action: Option<Action>) {
        *self.0.borrow_mut() = action.as_ref().map(Rc::downgrade);
    }

    #[cfg(test)]
    #[allow(dead_code)]
    pub(crate) fn is_ready(&self) -> bool {
        self.action().is_some()
    }
}
