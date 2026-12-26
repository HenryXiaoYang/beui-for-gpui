use crate::chat_preview::ChatPreview;
use beui::prelude::*;

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    ChatPreview {
        reply: "That message mounted once with a spring pop. Streaming updates only change its content, so the entrance does not replay.",
        placeholder: "Send a bubble…",
        ..ChatPreview::default()
    }
    .show(window, cx)
}
