use beui::{
    action_swap::ActionSwapText,
    prelude::*,
    status_icon::{Status, StatusIcon},
};

const SEQUENCE: [(Status, &str); 7] = [
    (Status::Syncing, "Syncing changes"),
    (Status::Success, "All changes saved"),
    (Status::Syncing, "Syncing changes"),
    (Status::Warning, "2 files need review"),
    (Status::Syncing, "Syncing changes"),
    (Status::Error, "Could not reach the server"),
    (Status::Idle, "Waiting for changes"),
];
/// Seconds.
const INTERVAL: f32 = 1.9;

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let pointer = pointer("stage", window, cx);
    let step = autoplay(pointer.hovered, window, cx);
    let (status, text) = SEQUENCE[step % SEQUENCE.len()];
    let row = div()
        .flex()
        .flex_none()
        .items_center()
        .gap_2p5()
        .py_2()
        .pr_4()
        .pl_2p5()
        .type_sm()
        .child(StatusIcon::new("icon", status).decorative())
        .child(ActionSwapText::new("text", text, text).roll());
    // The row's paddings, icon and gap.
    let width = px(56.) + text_width(text, window);
    let before = window.use_keyed_state("before", cx, |_, _| (width, width));
    let from = before.update(cx, |(from, to), _| {
        if *to != width {
            (*from, *to) = (*to, width);
        }
        *from
    });
    let spring = if motion::reduced_motion(cx) {
        Transition::NONE
    } else {
        motion::spring_morph()
    };
    // Both ends of the pill spring to its new width, and what is in it keeps its distance from
    // them. Past the row's width there is nothing to show.
    let ends = animated("ends", width, spring, window, cx);
    let shown = if from > width { ends } else { ends.min(width) };
    pointer
        .track(div().id("stage"))
        .child(
            div()
                .flex()
                .justify_center()
                // Whole pixels, or centring would put it between two.
                .w((shown + px(2.)).round())
                .overflow_hidden()
                .rounded_full()
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().background)
                .child(row.relative().w(width.round()).left((width - ends) / 2.)),
        )
        .into_any_element()
}

fn text_width(text: &'static str, window: &mut Window) -> Pixels {
    let run = gpui::TextStyle {
        font_family: beui::font::SANS.into(),
        ..Default::default()
    }
    .to_run(text.len());
    let line = window
        .text_system()
        .shape_line(text.into(), px(14.), &[run], None);
    line.width()
}

/// Counts intervals, except while paused or with reduced motion.
fn autoplay(paused: bool, window: &mut Window, cx: &mut App) -> usize {
    let paused = paused || motion::reduced_motion(cx);
    let run_for = paused.then_some(0.);
    let elapsed = motion::elapsed("since", paused, run_for, window, cx);
    let steps = window.use_keyed_state("steps", cx, |_, _| (0, 0));
    steps.update(cx, |(before, now), _| {
        if paused {
            *before = *now;
        } else {
            *now = *before + (elapsed / INTERVAL + 1e-3) as usize;
        }
        *now
    })
}
