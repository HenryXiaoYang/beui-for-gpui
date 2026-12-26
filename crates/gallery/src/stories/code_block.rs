use beui::{
    code_block::{CodeBlock, CodeBlockStatus, CodeLanguage},
    prelude::*,
};
use gpui::{Context, Task};
use std::time::Duration;

const CODE: &str = r#"import { generateText } from "ai";

export async function summarize(input: string) {
  const { text } = await generateText({
    model: "openai/gpt-5",
    prompt: `Summarize this clearly: ${input}`,
  });

  return {
    text,
    generatedAt: new Date().toISOString(),
  };
}"#;

const SCRIPT: &str = "\
# Everything that has to pass before a release, in the order the pipeline runs it.
bun run lint --max-warnings 0 && bun run typecheck && bun test tests/a11y.test.tsx --coverage --reporter=verbose
echo done";

#[derive(Default)]
struct Demo {
    run: usize,
    visible: usize,
    timer: Option<Task<()>>,
}

impl Demo {
    /// Adds a line every 260ms, and the moment that React takes to set the next timer.
    fn start(&mut self, cx: &mut Context<Self>) {
        self.run += 1;
        self.visible = 1;
        self.timer = Some(cx.spawn(async move |demo, cx| {
            for _ in 1..CODE.lines().count() {
                cx.background_executor()
                    .timer(Duration::from_millis(261))
                    .await;
                demo.update(cx, |demo, cx| {
                    demo.visible += 1;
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
    let Demo { run, visible, .. } = *demo.read(cx);
    let lines: Vec<_> = CODE.lines().take(visible).collect();
    let preview = div()
        .relative()
        .h(px(340.))
        .w_full()
        .max_w(px(576.))
        .child(
            CodeBlock::new(("block", run), lines.join("\n"))
                .filename("summarize.ts")
                .status(if visible == CODE.lines().count() {
                    CodeBlockStatus::Complete
                } else {
                    CodeBlockStatus::Streaming
                })
                .highlight_lines([4, 5, 6, 7])
                .max_height(224.),
        )
        .child(replay_button(window, cx, move |cx| {
            demo.update(cx, |demo, cx| {
                demo.start(cx);
                cx.notify();
            })
        }));
    // Under it a block without line numbers and copy button, whose lines go on out of view.
    let script = CodeBlock::new("script", SCRIPT)
        .language(CodeLanguage::Bash)
        .highlight_lines([2])
        .show_line_numbers(false)
        .copyable(false);
    div()
        .flex()
        .flex_col()
        .gap_6()
        .w(px(576.))
        .child(preview)
        .child(script)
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
        .px_2()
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
