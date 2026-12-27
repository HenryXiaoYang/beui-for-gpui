use crate::replay::replay_button;
use beui::{
    file_diff::{FileDiff, FileDiffLine, FileDiffStatus},
    prelude::*,
};
use gpui::{Context, Task};
use std::time::Duration;

fn lines() -> [FileDiffLine; 5] {
    [
        FileDiffLine::new("1", "export async function runTask() {")
            .old_line(18)
            .new_line(18),
        FileDiffLine::removed("2", "  return execute(task);").old_line(19),
        FileDiffLine::added("3", "  const result = await execute(task);").new_line(19),
        FileDiffLine::added("4", "  return normalize(result);").new_line(20),
        FileDiffLine::new("5", "}").old_line(20).new_line(21),
    ]
}

/// The code the preview copies.
const CODE: &str = "export async function runTask() {
  return execute(task);
  const result = await execute(task);
  return normalize(result);
}";

#[derive(Default)]
struct Demo {
    run: usize,
    visible: usize,
    status: FileDiffStatus,
    timer: Option<Task<()>>,
}

impl Demo {
    /// Adds a line every 360ms, and is done a moment after the last.
    fn start(&mut self, cx: &mut Context<Self>) {
        self.run += 1;
        self.visible = 0;
        self.status = FileDiffStatus::Streaming;
        self.timer = Some(cx.spawn(async move |demo, cx| {
            for (visible, wait) in [180, 360, 360, 360, 360, 660].into_iter().enumerate() {
                cx.background_executor()
                    .timer(Duration::from_millis(wait))
                    .await;
                demo.update(cx, |demo, cx| {
                    if visible < 5 {
                        demo.visible = visible + 1;
                    } else {
                        demo.status = FileDiffStatus::Complete;
                    }
                    cx.notify();
                })
                .ok();
            }
        }));
    }
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let demo = window.use_keyed_state("demo", cx, |_, cx| {
        let mut demo = Demo::default();
        demo.start(cx);
        demo
    });
    let Demo {
        run,
        visible,
        status,
        ..
    } = *demo.read(cx);
    div()
        .relative()
        .h(px(300.))
        .w_full()
        .max_w(px(512.))
        .child(
            FileDiff::new(("diff", run), "src/runner.ts")
                .lines(lines().into_iter().take(visible))
                .status(status)
                .copy_text(CODE)
                .max_height(150.),
        )
        .child(replay_button(window, cx, move |cx| {
            demo.update(cx, |demo, cx| {
                demo.start(cx);
                cx.notify();
            })
        }))
        .into_any_element()
}
