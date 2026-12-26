use beui::{approval_card::*, prelude::*};
use std::time::Duration;

/// The preview, and under it cards that it doesn't have: one to dismiss, and a settled one.
pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let question =
        ApprovalQuestion::new("name", "What should the release be called?").allow_custom(true);
    div()
        .flex()
        .w_full()
        .flex_col()
        .items_center()
        .gap_3()
        .child(preview(window, cx))
        .child(
            div().w_full().max_w(px(512.)).h(px(160.)).child(
                ApprovalCard::new("ask")
                    .questions([question])
                    .on_dismiss(|_, _| {}),
            ),
        )
        .child(
            div()
                .w_full()
                .max_w(px(512.))
                .h_20()
                .child(ApprovalCard::new("settled").status(ApprovalStatus::ChangesRequested)),
        )
        .into_any_element()
}

fn preview(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let runs = window.use_keyed_state("run", cx, |_, _| 0_usize);
    let run = *runs.read(cx);
    let status = window.use_keyed_state(("status", run), cx, |_, _| ApprovalStatus::Pending);
    let end = |end: ApprovalStatus| {
        let status = status.clone();
        move |_: &mut Window, cx: &mut App| finish(&status, end, 700, cx)
    };
    let row = |name: &'static str, value: gpui::Div| {
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap_4()
            .py_1()
            .child(div().text_color(theme.muted_foreground).child(text(name)))
            .child(value.text_color(alpha(theme.foreground, 0.8)))
    };
    let card = ApprovalCard::new(("card", run))
        .title("Publish the component update?")
        .description("The agent has prepared the release and is waiting for your decision.")
        .status(*status.read(cx))
        .on_approve(end(ApprovalStatus::Approved))
        .on_request_changes(end(ApprovalStatus::ChangesRequested))
        .on_reject(end(ApprovalStatus::Rejected))
        .result(match *status.read(cx) {
            ApprovalStatus::Approved => "Publishing was approved.",
            ApprovalStatus::ChangesRequested => "The agent will wait for revision notes.",
            _ => "Publishing was declined.",
        })
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .type_xs()
                .child(row("Release", div().mono().child(text("approval-card"))))
                .child(row("Checks", div().child(text("4 passed"))))
                .child(row("Visibility", div().child(text("Public registry")))),
        );
    div()
        .relative()
        .h(px(360.))
        .w_full()
        .max_w(px(512.))
        .child(card)
        .child(replay(runs, window, cx))
}

/// Says that the answer is on its way, and a little later how it ended.
fn finish(status: &gpui::Entity<ApprovalStatus>, end: ApprovalStatus, after: u64, cx: &mut App) {
    status.update(cx, |status, cx| {
        *status = ApprovalStatus::Submitting;
        cx.notify();
        cx.spawn(async move |status, cx| {
            let answer = cx.background_executor().timer(Duration::from_millis(after));
            answer.await;
            status
                .update(cx, |status, cx| {
                    *status = end;
                    cx.notify();
                })
                .ok();
        })
        .detach();
    });
}

/// beUI's button in the corner of a preview.
fn replay(
    runs: gpui::Entity<usize>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let pointer = pointer("replay", window, cx);
    let (background, color) = if pointer.hovered {
        (theme.muted, theme.foreground)
    } else {
        (alpha(theme.muted, 0.), theme.muted_foreground)
    };
    let background = animated("replay-background", background, Transition::CSS, window, cx);
    let color = animated("replay-color", color, Transition::CSS, window, cx);
    let button = div()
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
        .tab_index(0)
        .child(lucide::ROTATE_CCW.size_3())
        .child(text("Replay"))
        .on_click(move |_, _, cx| {
            runs.update(cx, |run, cx| {
                *run += 1;
                cx.notify();
            })
        });
    pointer.track(button)
}
