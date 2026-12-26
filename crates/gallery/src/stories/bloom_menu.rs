use beui::{bloom_menu::BloomMenu, prelude::*};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .min_h(px(420.))
        .w_full()
        .items_start()
        .justify_center()
        .pt(px(96.))
        .child(BloomMenu::new("menu"))
        .into_any_element()
}
