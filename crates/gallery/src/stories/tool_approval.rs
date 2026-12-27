use crate::replay::replay_button;
use beui::{
    prelude::*,
    tool_approval::{ToolApproval, ToolApprovalCode, ToolApprovalStatus as Status, ToolParameter},
};
use gpui::{Entity, Task};
use std::time::Duration;

struct Demo {
    status: Status,
    open: bool,
    timer: Option<Task<()>>,
}

fn approve(demo: &Entity<Demo>, cx: &mut App) {
    demo.update(cx, |demo, cx| {
        demo.status = Status::Approving;
        demo.timer = Some(cx.spawn(async move |demo, cx| {
            for (wait, status) in [
                (600, Status::Approved),
                (550, Status::Running),
                (1050, Status::Complete),
            ] {
                cx.background_executor()
                    .timer(Duration::from_millis(wait))
                    .await;
                demo.update(cx, |demo, cx| {
                    demo.status = status;
                    cx.notify();
                })
                .ok();
            }
        }));
        cx.notify();
    });
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let demo = window.use_keyed_state("demo", cx, |_, _| Demo {
        status: Status::Pending,
        open: true,
        timer: None,
    });
    let Demo { status, open, .. } = *demo.read(cx);
    let title = if status == Status::Pending {
        "Allow this tool to run?"
    } else {
        "Terminal access"
    };
    let (opening, once, always, deny, replay) = (
        demo.clone(),
        demo.clone(),
        demo.clone(),
        demo.clone(),
        demo.clone(),
    );
    let set = |demo: &Entity<Demo>, status, open: Option<bool>, cx: &mut App| {
        demo.update(cx, |demo, cx| {
            demo.timer = None;
            demo.status = status;
            demo.open = open.unwrap_or(demo.open);
            cx.notify();
        })
    };
    div()
        .relative()
        .h(px(360.))
        .w_full()
        .max_w(px(512.))
        .child(
            ToolApproval::new("approval", "terminal.run")
                .title(title)
                .description(
                    "The agent wants to run the project test suite in the current workspace.",
                )
                .status(status)
                .open(open)
                .on_open_change(move |open, _, cx| {
                    opening.update(cx, |demo, cx| {
                        demo.open = open;
                        cx.notify();
                    })
                })
                .parameter(
                    ToolParameter::new("command", "Command")
                        .value(ToolApprovalCode::new("bun test tests/a11y.test.tsx")),
                )
                .parameter(ToolParameter::new("directory", "Directory").text("ui-components"))
                .on_approve(move |_, cx| approve(&once, cx))
                .on_always_allow(move |_, cx| approve(&always, cx))
                .on_deny(move |_, cx| set(&deny, Status::Denied, None, cx)),
        )
        .child(replay_button(window, cx, move |cx| {
            set(&replay, Status::Pending, Some(true), cx)
        }))
        .into_any_element()
}
