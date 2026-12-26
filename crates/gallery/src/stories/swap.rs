use beui::{prelude::*, swap::MultiChainSwap};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .w_full()
        .items_center()
        .justify_center()
        .child(MultiChainSwap::new("swap"))
        .into_any_element()
}
