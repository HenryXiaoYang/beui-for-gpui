use beui::{approval_card::*, prelude::*};
use std::time::Duration;

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let runs = window.use_keyed_state("run", cx, |_, _| 0_usize);
    let run = *runs.read(cx);
    let status = window.use_keyed_state(("status", run), cx, |_, _| ApprovalStatus::Pending);
    let option = |value: &'static str, label: &'static str, about: &'static str| {
        ApprovalOption::new(value, label).description(about)
    };
    let questions = [
        ApprovalQuestion::new("scope", "How focused should the first release be?")
            .options([
                option(
                    "focused",
                    "A focused starter set",
                    "Ship a few polished pieces first.",
                ),
                option(
                    "broad",
                    "A broader collection",
                    "Cover more ground with lighter depth.",
                ),
                option(
                    "flagship",
                    "One flagship experience",
                    "Pour everything into a single showcase.",
                ),
            ])
            .allow_custom(true)
            .custom_placeholder("Describe another scope…"),
        ApprovalQuestion::new("checks", "Which checks should block publishing?")
            .description("Select every check the agent must pass before it can continue.")
            .multiple(true)
            .options([
                ApprovalOption::new("types", "Type safety"),
                ApprovalOption::new("accessibility", "Accessibility"),
                ApprovalOption::new("registry", "Registry validation"),
            ]),
        ApprovalQuestion::new("preserve", "Anything the agent should preserve?")
            .allow_custom(true)
            .custom_placeholder("Add a final constraint…"),
    ];
    let card = ApprovalCard::new(("card", run))
        .questions(questions)
        .status(*status.read(cx))
        .result("Three responses sent to the agent.")
        .on_submit(move |_, _, cx| finish(&status, ApprovalStatus::Answered, 750, cx));
    div()
        .relative()
        .h(px(470.))
        .w_full()
        .max_w(px(512.))
        .child(card)
        .child(replay(runs, window, cx))
        .into_any_element()
}

/// Says that the answer is on its way, and a little later how it ended.
pub fn finish(
    status: &gpui::Entity<ApprovalStatus>,
    end: ApprovalStatus,
    after: u64,
    cx: &mut App,
) {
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
pub fn replay(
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
