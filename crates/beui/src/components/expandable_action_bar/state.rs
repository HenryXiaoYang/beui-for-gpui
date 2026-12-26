//! When a bar expands and collapses, and which item the pointer chose.

use crate::prelude::*;
use gpui::{Entity, Task};
use std::{rc::Rc, time::Duration};

pub type OnExpandedChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

pub struct Settings {
    pub controlled: Option<bool>,
    pub on_change: Option<OnExpandedChange>,
    pub collapse_delay: Duration,
}

pub struct Expansion {
    own: bool,
    settings: Option<Settings>,
    /// The item the pointer was on last. It stays chosen until the pointer leaves the bar.
    hovered: Option<SharedString>,
    /// The item the pointer is on now.
    on_item: Option<SharedString>,
    /// The index of the item with the focus.
    focused: Option<usize>,
    collapsing: Option<Task<()>>,
}

impl Expansion {
    pub fn new(expanded: bool) -> Self {
        Self {
            own: expanded,
            settings: None,
            hovered: None,
            on_item: None,
            focused: None,
            collapsing: None,
        }
    }

    fn expanded(&self) -> bool {
        let controlled = self
            .settings
            .as_ref()
            .and_then(|settings| settings.controlled);
        controlled.unwrap_or(self.own)
    }

    pub fn sync(&mut self, settings: Settings) -> bool {
        self.settings = Some(settings);
        self.expanded()
    }

    /// Takes the item the pointer is on and returns the chosen one.
    pub fn hover_item(&mut self, on_item: Option<SharedString>) -> Option<SharedString> {
        if self.on_item != on_item {
            if on_item.is_some() {
                self.collapsing = None;
                self.hovered = on_item.clone();
            }
            self.on_item = on_item;
        }
        self.hovered.clone()
    }
}

fn set(this: &Entity<Expansion>, expanded: bool, window: &mut Window, cx: &mut App) {
    let on_change = this.update(cx, |this, cx| {
        this.collapsing = None;
        if !expanded {
            this.hovered = None;
        }
        cx.notify();
        if this.expanded() == expanded {
            return None;
        }
        this.own = expanded;
        this.settings.as_ref()?.on_change.clone()
    });
    if let Some(on_change) = on_change {
        on_change(expanded, window, cx);
    }
}

/// Collapses the bar after a moment, unless something expands it first.
pub fn collapse(this: &Entity<Expansion>, window: &mut Window, cx: &mut App) {
    this.update(cx, |this, cx| {
        let delay = this
            .settings
            .as_ref()
            .map_or(Duration::ZERO, |settings| settings.collapse_delay);
        this.collapsing = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(delay).await;
            cx.update(|window, cx| {
                if let Some(this) = this.upgrade() {
                    set(&this, false, window, cx);
                }
            })
            .ok();
        }));
    });
}

pub fn pointer_on_bar(
    this: &Entity<Expansion>,
    inside: bool,
    expands: bool,
    window: &mut Window,
    cx: &mut App,
) {
    if !inside {
        this.update(cx, |this, cx| {
            this.hovered = None;
            cx.notify();
        });
    }
    match (expands, inside) {
        (true, true) => set(this, true, window, cx),
        (true, false) => collapse(this, window, cx),
        _ => {}
    }
}

/// Expands the bar when an item gets the focus and collapses it when focus leaves, if
/// `expands`. Returns whether the focus moved.
pub fn follow_focus(
    this: &Entity<Expansion>,
    focused: Option<usize>,
    expands: bool,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    let before = this.update(cx, |this, _| std::mem::replace(&mut this.focused, focused));
    if before == focused || !expands {
        return before != focused;
    }
    let this = this.clone();
    // The window is drawing, when notifications would be lost.
    window.defer(cx, move |window, cx| {
        if focused.is_some() {
            set(&this, true, window, cx);
        } else {
            collapse(&this, window, cx);
        }
    });
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_item_stays_chosen_between_items_but_not_after_collapsing() {
        let mut bar = Expansion::new(false);
        let item = |id: &'static str| Some(SharedString::from(id));
        assert_eq!(bar.hover_item(item("a")), item("a"));
        assert_eq!(bar.hover_item(None), item("a"));
        assert_eq!(bar.hover_item(item("b")), item("b"));
        // The bar collapsed under a pointer that rests on the item.
        bar.hovered = None;
        assert_eq!(bar.hover_item(item("b")), None);
        assert_eq!(bar.hover_item(item("a")), item("a"));
    }
}
