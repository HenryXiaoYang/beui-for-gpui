use crate::chat_preview::ChatPreview;
use beui::{message::MessageBubbleVariant, prelude::*};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    ChatPreview {
        avatars: true,
        metadata: true,
        assistant_variant: MessageBubbleVariant::Ghost,
        placeholder: "Ask a follow-up…",
        ..ChatPreview::default()
    }
    .show(window, cx)
}
