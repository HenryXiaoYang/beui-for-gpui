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
    stage
        // The badges stand on the baseline of a line of the page's text, which leaves room below.
        .h(px(26.))
        .child(MessageStatus::new("status", status).show_label())
        .into_any_element()
}
