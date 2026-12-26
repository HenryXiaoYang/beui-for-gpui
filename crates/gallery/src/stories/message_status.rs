use beui::{
    message_status::{MessageStatus, MessageStatusValue},
    prelude::*,
};

const STEPS: [MessageStatusValue; 4] = [
    MessageStatusValue::Sending,
    MessageStatusValue::Sent,
    MessageStatusValue::Delivered,
    MessageStatusValue::Read,
];

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let step = window.use_keyed_state("step", cx, |_, _| 0);
    let (tick, stage) = crate::autoplay::autoplay(1.2, window, cx);
    let status = step.update(cx, |step, _| {
        *step = (*step + usize::from(tick)) % STEPS.len();
        STEPS[*step]
    });
    // In the corner is one that a click moves on, also halfway.
    let clicks = window.use_keyed_state("clicks", cx, |_, _| 3);
    let clicked = STEPS[*clicks.read(cx) % STEPS.len()];
    let corner = div()
        .id("corner")
        .absolute()
        .left_2()
        .top_2()
        .on_click(move |_, _, cx| {
            clicks.update(cx, |clicks, cx| {
                *clicks += 1;
                cx.notify();
            })
        })
        .child(MessageStatus::new("clicked", clicked));
    let preview = stage
        // The badges stand on the baseline of a line of the page's text, which leaves room below.
        .h(px(26.))
        .child(MessageStatus::new("status", status).show_label(true));
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(preview)
        .child(corner)
        .into_any_element()
}
