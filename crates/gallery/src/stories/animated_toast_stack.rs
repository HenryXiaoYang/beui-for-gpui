use beui::{
    animated_toast_stack::{AnimatedToastStack, Toast, ToastPosition, Toaster},
    button::{Button, ButtonSize, ButtonVariant},
    prelude::*,
};
use std::time::Duration;

type Example = (&'static str, fn(&mut App));

const EXAMPLES: [Example; 9] = [
    ("Plain", |cx| {
        Toast::new("Link copied").show(cx);
    }),
    ("Success", |cx| {
        Toast::success("Changes saved").show(cx);
    }),
    ("Error", |cx| {
        Toast::error("Couldn't reach the server").show(cx);
    }),
    ("Warning", |cx| {
        Toast::warning("Storage almost full").show(cx);
    }),
    ("Promise", |cx| {
        let timer = cx.background_executor().timer(Duration::from_millis(1600));
        let publish = async move {
            timer.await;
            "beui.dev"
        };
        Toast::loading("Publishing").track(publish, cx, |site, _| {
            Toast::success(format!("Published to {site}"))
        });
    }),
    ("Action", |cx| {
        Toast::new("Moved 4 items to trash")
            .action("Undo", |_, _, cx| {
                Toast::success("Restored 4 items").show(cx);
            })
            .show(cx);
    }),
    ("Cancel", |cx| {
        Toast::new("Delete this draft?")
            .cancel("Keep", |_, _, _| {})
            .action("Delete", |_, _, cx| {
                Toast::new("Draft deleted").show(cx);
            })
            .duration(Duration::from_secs(8))
            .show(cx);
    }),
    ("Description", |cx| {
        Toast::success("Invite sent")
            .description("Maya will get an email shortly.")
            .close_button(true)
            .show(cx);
    }),
    ("Rich colors", |cx| {
        Toast::error("Payment failed").rich_colors(true).show(cx);
    }),
];

const LONG: &str =
    "A sentence that goes on and on and on until it has nothing left to say about anything at all";

/// A stack of its own that stays open: tints, icons, both buttons and texts that don't fit.
fn open_stack() -> AnimatedToastStack {
    AnimatedToastStack::new("open")
        .expand(true)
        .rich_colors(true)
        .duration(Duration::ZERO)
        .position(ToastPosition::TopLeft)
        .hotkey(None)
        .on_dismiss(|_, _, _| {})
        .max_visible(4)
        .toasts([
            Toast::warning(LONG)
                .id("warning")
                .description(format!("{LONG}. {LONG}"))
                .close_button(true),
            Toast::info("Update ready").id("info"),
            Toast::success("Synced").id("success").icon(lucide::BELL),
            Toast::new(LONG)
                .id("neutral")
                .cancel("Later", |_, _, _| {})
                .action("Restart", |_, _, _| {}),
        ])
}

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .relative()
        .flex()
        .flex_col()
        .min_h(px(288.))
        .w_full()
        .items_center()
        .justify_center()
        .gap_4()
        .child(Toaster::new("toaster").sound(true))
        .child(
            div()
                .flex()
                .max_w(px(448.))
                .flex_wrap()
                .items_center()
                .justify_center()
                .gap_2()
                .children(EXAMPLES.map(|(label, run)| {
                    Button::new(label)
                        .variant(ButtonVariant::Secondary)
                        .size(ButtonSize::Sm)
                        .label(label)
                        .on_click(move |_, _, cx| run(cx))
                })),
        )
        .child(div().absolute().left_0().top(px(-88.)).child(open_stack()))
        .into_any_element()
}
