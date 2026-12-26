use beui::{
    button::{Button, ButtonSize, ButtonVariant},
    dynamic_island::{DynamicIsland, DynamicIslandView},
    number::NumberTicker,
    prelude::*,
    text::tracking,
};
use gpui::{Context, Role, Task};
use std::time::Duration;

struct Island {
    view: Option<SharedString>,
    seconds: f64,
    timer: Option<Task<()>>,
}

impl Island {
    fn show(&mut self, view: Option<&'static str>, cx: &mut Context<Self>) {
        if view == Some("timer") {
            self.seconds = 154.;
        }
        if self.view.as_deref() != view {
            self.timer = (view == Some("timer")).then(|| {
                cx.spawn(async move |this, cx| {
                    loop {
                        let timer = cx.background_executor().timer(Duration::from_secs(1));
                        timer.await;
                        let next = this.update(cx, |this, cx| {
                            this.seconds = (this.seconds - 1.).max(0.);
                            cx.notify();
                        });
                        if next.is_err() {
                            break;
                        }
                    }
                })
            });
        }
        self.view = view.map(Into::into);
        cx.notify();
    }
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let state = window.use_keyed_state("island", cx, |_, _| Island {
        view: None,
        seconds: 154.,
        timer: None,
    });
    let faint = |label: &'static str| {
        let label = text(label).id(label).tracking(tracking::WIDER).nowrap();
        div().type_ratio(11.).opacity(0.6).child(label)
    };
    let hang_up = |id, label, icon: Icon, color: Hsla| {
        let state = state.clone();
        div()
            .id(id)
            .role(Role::Button)
            .aria_label(label)
            .focusable()
            .tab_index(0)
            .flex()
            .size_8()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(color)
            .text_color(gpui::white())
            .child(icon.size_3p5())
            .on_click(move |_, _, cx| state.update(cx, |state, cx| state.show(None, cx)))
    };
    let call = DynamicIslandView::new("call")
        .gap_4()
        .child(
            div().flex().flex_col().child(faint("INCOMING CALL")).child(
                div()
                    .type_sm()
                    .medium()
                    .child(text("Saurabh").id("caller").nowrap()),
            ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(hang_up(
                    "decline",
                    "Decline",
                    lucide::PHONE_OFF,
                    theme.destructive,
                ))
                .child(hang_up("accept", "Accept", lucide::PHONE, theme.success)),
        );
    let timer = DynamicIslandView::new("timer")
        .gap_3()
        .child(lucide::TIMER.size_4().text_color(theme.warning))
        .child(faint("TIMER"))
        .child(
            NumberTicker::new("clock", state.read(cx).seconds)
                .format(|seconds| format!("{}:{:02}", seconds as u32 / 60, seconds as u32 % 60))
                .start_on_view(false)
                .duration(Duration::from_millis(500))
                .type_sm()
                .medium(),
        );
    let music = DynamicIslandView::new("music")
        .gap_3()
        .child(
            div()
                .flex()
                .size_7()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(alpha(theme.background, 0.15))
                .child(lucide::MUSIC.size_3p5()),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .type_px(12., 15.)
                        .medium()
                        .child(text("Midnight City").id("song").nowrap()),
                )
                .child(
                    div()
                        .type_ratio(11.)
                        .opacity(0.6)
                        .child(text("M83").id("band")),
                ),
        )
        .child(EqBars);
    let button = |label: &'static str, view, variant| {
        let state = state.clone();
        Button::new(label)
            .label(label)
            .size(ButtonSize::Sm)
            .variant(variant)
            .on_click(move |_, _, cx| state.update(cx, |state, cx| state.show(view, cx)))
    };
    div()
        .flex()
        .flex_col()
        .w_full()
        .items_center()
        .gap_4()
        .child(
            div()
                .flex()
                .h_32()
                .w_full()
                .items_start()
                .justify_center()
                .pt_2()
                .child(
                    DynamicIsland::new("shell")
                        .view(state.read(cx).view.clone())
                        .compact(div().size_1p5().rounded_full().bg(theme.success))
                        .compact(text("9:41").id("time"))
                        .child(call)
                        .child(timer)
                        .child(music),
                ),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_center()
                .gap_2()
                .child(button("Call", Some("call"), ButtonVariant::Secondary))
                .child(button("Timer", Some("timer"), ButtonVariant::Secondary))
                .child(button("Music", Some("music"), ButtonVariant::Secondary))
                .child(button("Dismiss", None, ButtonVariant::Ghost)),
        )
        .into_any_element()
}

/// Bars that dance to the music.
#[derive(IntoElement)]
struct EqBars;

impl RenderOnce for EqBars {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let success = cx.theme().success;
        let playing = !motion::reduced_motion(cx);
        let run_for = if playing { None } else { Some(0.) };
        let since = motion::elapsed("since", (), run_for, window, cx);
        let bars = [0., 0.18, 0.09, 0.27].map(|delay| {
            let frames = [0.4, 1., 0.55, 0.9, 0.4];
            let scale = if playing && since > 0. {
                let progress = ((since - delay).max(0.) / 1.1).fract();
                motion::keyframes(&frames, &[], Ease::CSS_IN_OUT, progress)
            } else {
                0.6
            };
            let bar = div().h_full().w_0p5().rounded_full().bg(success);
            effect(bar)
                .transform(beui::Transform::new().scale_xy(1., scale))
                .origin(0.5, 1.)
        });
        div().flex().h_4().items_end().gap_0p5().children(bars)
    }
}
