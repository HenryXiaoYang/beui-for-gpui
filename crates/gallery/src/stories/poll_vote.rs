use crate::autoplay::autoplay;
use beui::{
    poll_vote::{PollOption, PollVote},
    prelude::*,
};

/// Vote, move the vote, clear; then vote again.
const STEPS: [Option<&str>; 6] = [
    None,
    Some("springs"),
    Some("both"),
    None,
    Some("curves"),
    None,
];

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let step = window.use_keyed_state("step", cx, |_, _| 0);
    let (tick, stage) = autoplay(1.8, window, cx);
    if tick {
        step.update(cx, |step, _| *step = (*step + 1) % STEPS.len());
    }
    let value = STEPS[*step.read(cx)];
    let preview = stage.w(px(288.)).child(
        PollVote::new("poll")
            .sound()
            .options([
                PollOption::new("springs", "Springs", 42),
                PollOption::new("curves", "Easing curves", 27),
                PollOption::new("both", "Both, it depends", 31),
            ])
            .value(value.map(Into::into))
            .on_value_change(move |next, _, cx| {
                let next = STEPS.iter().position(|step| *step == Some(next.as_ref()));
                step.write(cx, next.unwrap_or(0));
            }),
    );
    // What the preview doesn't show.
    let variant = PollVote::new("own").default_value("long").options([
        PollOption::new(
            "long",
            "A choice whose words need more room than there is",
            0,
        ),
        PollOption::new("short", "Short", 0),
    ]);
    let variant = div().absolute().left_2().top_5().w(px(176.)).child(variant);
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(preview)
        .child(variant)
        .into_any_element()
}
