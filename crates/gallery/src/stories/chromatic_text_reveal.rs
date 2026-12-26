use beui::{prelude::*, text_animation::ChromaticTextReveal};

pub fn story(window: &mut Window, _: &mut App) -> AnyElement {
    let size = (window.viewport_size().width * 0.078).clamp(px(20.), px(48.));
    div()
        .flex()
        .w_full()
        .justify_center()
        .child(
            ChromaticTextReveal::new(
                "tagline",
                "Motion that feels",
                ["natural.", "intentional.", "alive."],
            )
            .start_on_view(false)
            .tracking(-0.04)
            .flex_none()
            .medium()
            .text_size(size)
            .line_height(size * 1.5),
        )
        .into_any_element()
}
