use beui::{prelude::*, task_check::TaskCheck};

const TASKS: [&str; 3] = [
    "Review the pull request",
    "Write release notes",
    "Ship the update",
];

#[derive(Default)]
struct Tasks {
    done: [bool; 3],
    step: usize,
    /// Ticks since autoplay last started.
    ticks: usize,
    focused: bool,
    paused: bool,
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let tasks = window.use_keyed_state("tasks", cx, |_, _| Tasks::default());
    let stage = window.use_keyed_state("stage", cx, |_, cx| cx.focus_handle());
    let stage = stage.read(cx).clone();
    let focused = stage.contains_focused(window, cx);
    tasks.update(cx, |tasks, _| {
        if tasks.focused != focused {
            tasks.focused = focused;
            tasks.paused = focused;
        }
    });
    let paused = tasks.read(cx).paused || motion::reduced_motion(cx);
    let run_for = if paused { Some(0.) } else { None };
    let since = motion::elapsed("autoplay", paused, run_for, window, cx);
    let ticks = if paused {
        0
    } else {
        (since + 1e-3).floor() as usize
    };
    // Checks the tasks off in order, then clears them in reverse.
    tasks.update(cx, |tasks, _| {
        if ticks > tasks.ticks {
            let at = tasks.step % (TASKS.len() * 2);
            let index = at.min(TASKS.len() * 2 - 1 - at);
            tasks.step += 1;
            tasks.done[index] = at < TASKS.len();
        }
        tasks.ticks = ticks;
    });
    let done = tasks.read(cx).done;
    let rows = TASKS.into_iter().enumerate().map(|(index, task)| {
        let tasks = tasks.clone();
        TaskCheck::new(task)
            .sound(true)
            .checked(done[index])
            .label(task)
            .on_change(move |value, _, cx| {
                tasks.update(cx, |tasks, cx| {
                    tasks.done[index] = value;
                    cx.notify();
                })
            })
    });
    let hover = tasks.clone();
    div()
        .id("stage")
        .track_focus(&stage)
        .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
        .on_hover(move |hovered, _, cx| {
            hover.update(cx, |tasks, cx| {
                tasks.paused = *hovered;
                cx.notify();
            })
        })
        .flex()
        .flex_col()
        .gap_3()
        .children(rows)
        .into_any_element()
}
