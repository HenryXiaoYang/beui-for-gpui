use crate::chat_preview::ChatPreview;
use beui::{
    message::MessageFrom::{Assistant, User},
    prelude::*,
};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    ChatPreview {
        messages: &[
            (User, "What should the first release include?"),
            (
                Assistant,
                "Start with the smallest workflow that still feels complete.",
            ),
            (User, "Include streaming and recovery states too."),
            (
                Assistant,
                "Yes. Those states make the first version feel dependable.",
            ),
            (User, "How should we present tool results?"),
            (
                Assistant,
                "Keep results close to the action that produced them.",
            ),
            (User, "What about actions that need confirmation?"),
            (
                Assistant,
                "Pause the run, explain the impact, and ask before continuing.",
            ),
            (User, "Can the transcript stay easy to navigate?"),
            (
                Assistant,
                "Use the rail to jump between turns without losing your place.",
            ),
        ],
        rail: true,
        reply: "The viewport follows while you stay at the live edge. Scroll upward while this response streams and it will leave your reading position alone.",
        placeholder: "Send another message…",
        ..ChatPreview::default()
    }
    .show(window, cx)
}
