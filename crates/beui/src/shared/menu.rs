//! What Dropdown Menu and Context Menu share, and what other lists of rows borrow from them: the
//! gliding highlight, keyboard movement with typeahead, and panels placed next to an anchor.

mod entries;
mod highlight;
mod level;
mod navigation;
mod near;
mod outline;
mod placement;
mod popup;
mod trigger;

pub use entries::{
    MenuCheckboxItem, MenuEntry, MenuItem, MenuLabel, MenuRadioGroup, MenuRadioItem, MenuSeparator,
    MenuSub, MenuTone,
};
pub use trigger::MenuTrigger;

pub(crate) use entries::Part;
pub(crate) use highlight::{Highlight, item_row};
pub(crate) use level::{Body, Focus, Level, Menu, MenuKind, Request};
pub(crate) use navigation::{Typeahead, step, typed};
pub(crate) use near::{Near, stand_in};
pub(crate) use outline::rounded;
pub(crate) use placement::{Placement, VIEWPORT_PADDING, clamp, place};
pub(crate) use popup::{Placed, Popup, floating, focus_first, give_back, mounted};

#[cfg(all(
    test,
    feature = "button",
    feature = "combobox",
    feature = "context-menu",
    feature = "dropdown-menu",
    feature = "morphing-modal",
    feature = "popover",
    feature = "select",
    feature = "tooltip"
))]
mod together;
