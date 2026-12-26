use gpui::{App, Window};
use std::{cell::RefCell, rc::Rc};

pub type Action = Rc<dyn Fn(&mut Window, &mut App)>;

/// Presses a button from code, as a click would. Keep it with your state and give it to the
/// button's `handle`.
#[derive(Clone, Default)]
pub struct Handle(Rc<RefCell<Option<Action>>>);

impl Handle {
    /// Does nothing while the button is busy, disabled or not there.
    pub fn press(&self, window: &mut Window, cx: &mut App) {
        let action = self.0.borrow().clone();
        if let Some(action) = action {
            action(window, cx);
        }
    }

    pub(crate) fn set(&self, action: Option<Action>) {
        *self.0.borrow_mut() = action;
    }

    #[cfg(test)]
    #[allow(dead_code)]
    pub(crate) fn is_ready(&self) -> bool {
        self.0.borrow().is_some()
    }
}
