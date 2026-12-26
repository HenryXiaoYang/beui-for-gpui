use beui::{
    animated_toast_stack::{Toast, Toaster},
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

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .min_h(px(288.))
        .w_full()
        .items_center()
        .justify_center()
        .gap_4()
        .child(Toaster::new("toaster").sound())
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
        .into_any_element()
}
