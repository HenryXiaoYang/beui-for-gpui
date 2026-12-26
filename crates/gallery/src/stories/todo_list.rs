use beui::{interaction::focus_visible, prelude::*, todo_list::*};
use std::time::Duration;

const TASKS: [&str; 4] = [
    "Inspect the current data flow",
    "Update the response schema",
    "Add coverage for edge cases",
    "Run checks and prepare the result",
];
const TICKS: usize = 4;

/// The preview, and under it a list whose tasks come and go, for the states a run doesn't reach.
pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let state = window.use_keyed_state("state", cx, |_, _| 0);
    let tasks = tasks_at(*state.read(cx));
    div()
        .flex()
        .w_full()
        .flex_col()
        .items_center()
        .gap_3()
        .child(preview(window, cx))
        .child(
            div()
                .w_full()
                .max_w(px(512.))
                .h(px(230.))
                .child(TodoList::new("tasks").items(tasks).max_height(px(134.))),
        )
        .child(div().id("next").w(px(60.)).h_5().on_click(move |_, _, cx| {
            state.update(cx, |state, cx| {
                *state = (*state + 1) % 6;
                cx.notify();
            })
        }))
        .into_any_element()
}

fn tasks_at(state: usize) -> Vec<TodoItem> {
    let read = TodoItem::new("read", "Read the code").status(TodoItemStatus::Completed);
    let write = TodoItem::new("write", "Write the fix").status(TodoItemStatus::InProgress);
    let ask = TodoItem::new("ask", "Ask for a review")
        .status(TodoItemStatus::Cancelled)
        .detail("skipped");
    let docs = TodoItem::new(
        "docs",
        "Update the docs of every component that changed, and also those that link to them",
    );
    let test = TodoItem::new("test", "Run the tests");
    let tag = TodoItem::new("tag", "Tag a release");
    match state {
        1 => vec![read, ask, docs],
        2 => vec![read, ask, docs, test, tag],
        3 => vec![],
        4 => vec![read],
        _ => vec![read, write, ask],
    }
}

fn items_at(step: usize) -> impl Iterator<Item = TodoItem> {
    TASKS.into_iter().enumerate().map(move |(i, title)| {
        let item = TodoItem::new(format!("task-{i}"), title);
        if step >= (i + 1) * TICKS {
            item.status(TodoItemStatus::Completed)
        } else if step >= i * TICKS {
            let progress = (step % TICKS + 1) * 25;
            item.status(TodoItemStatus::InProgress)
                .progress(progress as f32)
                .detail(format!("{progress}%"))
        } else {
            item
        }
    })
}

fn preview(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let runs = window.use_keyed_state("run", cx, |_, _| 0_usize);
    let run = *runs.read(cx);
    let step = window.use_keyed_state(("step", run), cx, |_, cx| {
        cx.spawn(async move |step, cx| {
            for _ in 0..TASKS.len() * TICKS {
                let tick = cx.background_executor().timer(Duration::from_millis(280));
                tick.await;
                step.update(cx, |step, cx| {
                    *step += 1;
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
        0
    });
    let theme = *cx.theme();
    let pointer = pointer("replay", window, cx);
    let (background, color) = if pointer.hovered {
        (theme.muted, theme.foreground)
    } else {
        (alpha(theme.muted, 0.), theme.muted_foreground)
    };
    let background = animated("replay-background", background, Transition::CSS, window, cx);
    let color = animated("replay-color", color, Transition::CSS, window, cx);
    let focus =
        window.use_keyed_state("replay-focus", cx, |_, cx| cx.focus_handle().tab_stop(true));
    let focus = focus.read(cx).clone();
    let ringed = focus_visible("replay-ring", &focus, window, cx);
    let replay = div()
        .id("replay")
        .absolute()
        .bottom_0()
        .left_0()
        .flex()
        .items_center()
        .gap_1p5()
        .rounded_full()
        .bg(background)
        .px_2()
        .py_1()
        .type_xs()
        .medium()
        .text_color(color)
        .cursor_pointer()
        .track_focus(&focus)
        .when(ringed, |this| {
            this.child(box_shadow(px(12.), [ring(2., theme.ring)]))
        })
        .child(lucide::ROTATE_CCW.size_3())
        .child(text("Replay"))
        .on_click(move |_, _, cx| {
            runs.update(cx, |run, cx| {
                *run += 1;
                cx.notify();
            })
        });
    div()
        .relative()
        .h(px(330.))
        .w_full()
        .max_w(px(512.))
        .child(
            TodoList::new(("run", run))
                .title("Implementation plan")
                .items(items_at(*step.read(cx))),
        )
        .child(pointer.track(replay))
}
