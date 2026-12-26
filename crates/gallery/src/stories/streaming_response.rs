use beui::{
    prelude::*,
    streaming_response::{CitationItem, ResponseText, StreamingResponse, StreamingResponseStatus},
};
use gpui::{Context, Task};
use std::time::Duration;

const PIECES: [&str; 11] = [
    "A streaming response can link directly to ",
    "Motion's React guide",
    " while the rest of the answer continues to arrive.",
    "The same response can preserve useful structure:",
    "Links stay interactive as nearby text streams",
    "Lists keep their spacing and hierarchy",
    "Code remains readable without shifting the response",
    "Set ",
    "aria-busy",
    " while new content is still arriving.",
    r#"const status = complete ? "ready" : "streaming";"#,
];

const MARKDOWN: &str = r#"A streaming response can link directly to [Motion's React guide](https://motion.dev/docs/react) while the rest of the answer continues to arrive.

The same response can preserve useful structure:

- Links stay interactive as nearby text streams
- Lists keep their spacing and hierarchy
- Code remains readable without shifting the response

Set `aria-busy` while new content is still arriving.

```tsx
const status = complete ? "ready" : "streaming";
```"#;

const CHARACTERS_PER_SECOND: f32 = 110.;

#[derive(Default)]
struct Demo {
    run: usize,
    complete: bool,
    timer: Option<Task<()>>,
}

impl Demo {
    fn start(&mut self, cx: &mut Context<Self>) {
        self.run += 1;
        self.complete = false;
        self.timer = None;
        cx.notify();
    }

    /// Everything is there: it is complete 450ms later.
    fn finish(&mut self, cx: &mut Context<Self>) {
        if self.timer.is_none() {
            self.timer = Some(cx.spawn(async move |demo, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(450))
                    .await;
                demo.update(cx, |demo, cx| {
                    demo.complete = true;
                    cx.notify();
                })
                .ok();
            }));
        }
    }
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let demo = window.use_keyed_state("demo", cx, |_, _| Demo::default());
    let run = demo.read(cx).run;
    let length: usize = PIECES.iter().map(|piece| piece.len()).sum();
    let seconds = length as f32 / CHARACTERS_PER_SECOND + 0.05;
    let elapsed = motion::elapsed("stream", run, Some(seconds), window, cx);
    let cursor = if motion::reduced_motion(cx) {
        length
    } else {
        ((elapsed * CHARACTERS_PER_SECOND + 1e-3) as usize).min(length)
    };
    if cursor == length {
        demo.update(cx, Demo::finish);
    }
    let mut start = 0;
    let shown = PIECES.map(|piece| {
        let shown = cursor.saturating_sub(start).min(piece.len());
        start += piece.len();
        &piece[..shown]
    });
    let started = |nth: usize| !shown[nth].is_empty();

    let mut response = StreamingResponse::new(("response", run))
        .status(if demo.read(cx).complete {
            StreamingResponseStatus::Complete
        } else {
            StreamingResponseStatus::Streaming
        })
        .copy_text(MARKDOWN)
        .sources([
            CitationItem::new("motion-react", "Motion for React")
                .domain("motion.dev")
                .url("https://motion.dev/docs/react"),
            CitationItem::new("aria-busy", "ARIA live regions")
                .domain("developer.mozilla.org")
                .url("https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Attributes/aria-busy"),
            CitationItem::new("react-rendering", "Rendering elements")
                .domain("react.dev")
                .url("https://react.dev/learn/conditional-rendering"),
        ])
        .paragraph(
            ResponseText::new()
                .text(shown[0])
                .link(shown[1], "https://motion.dev/docs/react")
                .text(shown[2]),
        );
    if started(3) {
        response = response.paragraph(shown[3]);
    }
    if started(4) {
        let items = shown[4..7].iter().filter(|item| !item.is_empty());
        response = response.list(items.map(|&item| item.into()));
    }
    if started(7) {
        let text = ResponseText::new().text(shown[7]).code(shown[8]);
        response = response.paragraph(text.text(shown[9]));
    }
    if started(10) {
        response = response.code_block(shown[10]);
    }
    let again = demo.clone();
    let response = response.on_retry(move |_, cx| again.update(cx, Demo::start));
    div()
        .relative()
        .h(px(500.))
        .w_full()
        .max_w(px(576.))
        .child(response)
        .child(replay_button(window, cx, move |cx| {
            demo.update(cx, Demo::start)
        }))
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
