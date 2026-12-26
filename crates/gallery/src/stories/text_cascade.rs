use beui::{prelude::*, text_animation::TextCascade};

const PHRASES: [&str; 3] = ["Install skills", "Open settings", "Ship updates"];
/// Seconds.
const INTERVAL: f32 = 2.4;

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let elapsed = motion::elapsed("since", (), None, window, cx);
    let phrase = (elapsed / INTERVAL + 1e-3) as usize;
    div()
        .flex()
        .w_full()
        .justify_center()
        .type_lg()
        .medium()
        .child(TextCascade::new("phrase", PHRASES[phrase % PHRASES.len()]))
        .into_any_element()
}
