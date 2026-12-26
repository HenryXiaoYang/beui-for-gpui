use beui::{
    prelude::*,
    tool_result::{ToolResult, ToolResultKind, ToolResultOutput, ToolResultStatus},
};
use gpui::{Context, Entity, Task};
use std::time::Duration;

const OUTPUT: [&str; 6] = [
    "$ bun test tests/a11y.test.tsx",
    "bun test v1.3.14",
    "✓ StreamingResponse complete",
    "✓ ToolApproval pending",
    "✓ Citations expanded",
    "49 pass · 0 fail",
];

/// A run that prints step by step.
pub(super) struct Demo {
    pub(super) run: usize,
    pub(super) visible: usize,
    pub(super) status: ToolResultStatus,
    steps: usize,
    interval: u64,
    end: ToolResultStatus,
    timer: Option<Task<()>>,
}

impl Demo {
    pub(super) fn new(steps: usize, interval: u64, end: ToolResultStatus) -> Self {
        Self {
            run: 0,
            visible: 0,
            status: ToolResultStatus::Running,
            steps,
            interval,
            end,
            timer: None,
        }
    }

    pub(super) fn start(&mut self, cx: &mut Context<Self>) {
        self.run += 1;
        self.visible = 0;
        self.status = ToolResultStatus::Running;
        let (steps, interval) = (self.steps, Duration::from_millis(self.interval));
        self.timer = Some(cx.spawn(async move |demo, cx| {
            let first = Duration::from_millis(180);
            for step in 0..=steps {
                // The end comes 300ms after the next step would.
                let wait = match step {
                    0 => first,
                    step if step == steps => interval + Duration::from_millis(300),
                    _ => interval,
                };
                cx.background_executor().timer(wait).await;
                demo.update(cx, |demo, cx| {
                    if step < steps {
                        demo.visible = step + 1;
                    } else {
                        demo.status = demo.end;
                    }
                    cx.notify();
                })
                .ok();
            }
        }));
        cx.notify();
    }
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let demo = window.use_keyed_state("demo", cx, |_, cx| {
        let mut demo = Demo::new(OUTPUT.len(), 420, ToolResultStatus::Success);
        demo.start(cx);
        demo
    });
    let Demo {
        run,
        visible,
        status,
        ..
    } = *demo.read(cx);
    let output = OUTPUT[..visible].join("\n");
    let running = status == ToolResultStatus::Running;
    let title = if running {
        "Running accessibility tests"
    } else {
        "Tests passed"
    };
    let result = ToolResult::new(("result", run), "terminal.run", title)
        .kind(ToolResultKind::Terminal)
        .status(status)
        .copy_text(output.clone())
        .max_height(150.)
        .when(status == ToolResultStatus::Success, |this| {
            this.meta("2.9s")
        })
        .child(ToolResultOutput::new("output", output));
    stage(result, demo, window, cx)
}

/// `result`, which can run again, and a button below that does the same.
pub(super) fn stage(
    result: ToolResult,
    demo: Entity<Demo>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let again = demo.clone();
    let result = result.on_retry(move |_, cx| again.update(cx, Demo::start));
    let replay = replay_button(window, cx, move |cx| demo.update(cx, Demo::start));
    div()
        .relative()
        .h(px(330.))
        .w_full()
        .max_w(px(512.))
        .child(result)
        .child(replay)
        .into_any_element()
}

fn replay_button(
    window: &mut Window,
    cx: &mut App,
    replay: impl Fn(&mut App) + 'static,
) -> impl IntoElement {
    let theme = *cx.theme();
    let pointer = pointer("replay-pointer", window, cx);
    let (background, color) = if pointer.hovered {
        (theme.muted, theme.foreground)
    } else {
        (gpui::transparent_black(), theme.muted_foreground)
    };
    let background = animated("replay-background", background, Transition::CSS, window, cx);
    let color = animated("replay-color", color, Transition::CSS, window, cx);
    let focus = window
        .use_keyed_state("replay-focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone();
    let ringed = beui::interaction::focus_visible("replay-ring", &focus, window, cx);
    pointer
        .track(div().id("replay"))
        .track_focus(&focus)
        .role(gpui::Role::Button)
        .aria_label("Replay")
        .when(ringed, |this| {
            this.child(box_shadow(px(99.), [ring(2., theme.ring)]))
        })
        .absolute()
        .bottom_0()
        .left_0()
        .flex()
        .items_center()
        .gap_1p5()
        .rounded_full()
        .px_2p5()
        .py_1()
        .type_xs()
        .medium()
        .bg(background)
        .text_color(color)
        .cursor_pointer()
        .on_click(move |_, _, cx| replay(cx))
        .child(lucide::ROTATE_CCW.size_3())
        .child(text("Replay").nowrap())
}
