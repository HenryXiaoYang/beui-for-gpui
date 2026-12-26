use beui::{pagination::Pagination, prelude::*};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let page = window.use_keyed_state("page", cx, |_, _| 6);
    let current = *page.read(cx);
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_4()
        .child(
            Pagination::new("pages", 20)
                .page(current)
                .on_page_change(move |next, _, cx| {
                    page.update(cx, |page, cx| {
                        *page = next;
                        cx.notify();
                    });
                }),
        )
        .child(
            div()
                .type_xs()
                .text_color(cx.theme().muted_foreground)
                .child(text(format!("Page {current} of 20")).tabular()),
        )
        .into_any_element()
}
