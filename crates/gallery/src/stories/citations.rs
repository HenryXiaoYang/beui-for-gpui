use beui::{
    citations::{Citation, CitationItem, Citations, CitedText},
    prelude::*,
};
use gpui::{Context, Task};
use std::time::Duration;

const PREFIX: &str = "preview-source";

fn items() -> [CitationItem; 3] {
    [
        CitationItem::new("motion", "Motion documentation")
            .domain("motion.dev")
            .url("https://motion.dev/docs/react"),
        CitationItem::new("wai", "WAI accessibility patterns")
            .domain("w3.org")
            .url("https://www.w3.org/WAI/ARIA/apg/"),
        CitationItem::new("guidelines", "Motion guidelines")
            .domain("Design handbook · PDF")
            .icon(lucide::FILE_TEXT),
    ]
}

#[derive(Default)]
struct Demo {
    run: usize,
    visible: usize,
    timer: Option<Task<()>>,
}

impl Demo {
    /// Adds a source every 700ms, after half a second.
    fn start(&mut self, cx: &mut Context<Self>) {
        self.run += 1;
        if motion::reduced_motion(cx) {
            self.visible = 3;
            return;
        }
        self.visible = 0;
        self.timer = Some(cx.spawn(async move |demo, cx| {
            for (i, wait) in [500, 700, 700].into_iter().enumerate() {
                cx.background_executor()
                    .timer(Duration::from_millis(wait))
                    .await;
                demo.update(cx, |demo, cx| {
                    demo.visible = i + 1;
                    cx.notify();
                })
                .ok();
            }
        }));
    }
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let demo = window.use_keyed_state("demo", cx, |_, cx| {
        let mut demo = Demo::default();
        demo.start(cx);
        demo
    });
    let Demo { run, visible, .. } = *demo.read(cx);
    div()
        .relative()
        .h(px(410.))
        .w_full()
        .max_w(px(512.))
        .child(
            CitedText::new("text")
                .type_px(14., 24.)
                .text_color(alpha(theme.foreground, 0.9))
                .text("Use layout-aware motion for newly appended results ")
                .citation(Citation::new("marker-1", 1).source(PREFIX, "motion"))
                .text(" and preserve accessible disclosure behavior ")
                .citation(Citation::new("marker-2", 2).source(PREFIX, "wai"))
                .text(" as the list grows, keeping exits shorter than entrances ")
                .citation(
                    Citation::new("marker-3", 3)
                        .source(PREFIX, "guidelines")
                        .aria_label("Citation 3: Motion guidelines"),
                )
                .text("."),
        )
        .child(
            Citations::new(("sources", run))
                .mt_4()
                .id_prefix(PREFIX)
                .citations(items().into_iter().take(visible))
                .default_open(true),
        )
        .child(replay_button(window, cx, move |cx| {
            demo.update(cx, |demo, cx| {
                demo.start(cx);
                cx.notify();
            })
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
