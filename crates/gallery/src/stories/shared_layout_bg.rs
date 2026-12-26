use beui::{
    Transform, interaction::focus_visible, prelude::*, shadow::browser_ring,
    shared_layout_bg::SharedLayoutBg,
};

const ITEMS: [(&str, &str); 4] = [
    ("Inbox", "12 unread threads, 3 mentions today."),
    ("Drafts", "4 posts waiting for a final pass."),
    ("Releases", "Last shipped 2 days ago, v0.4.1."),
    ("Billing", "Plan renews on the 1st of next month."),
];

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let rows = ITEMS.map(|(title, body)| {
        window.with_id(title, |window| {
            let pointer = pointer("pointer", window, cx);
            let shift = if pointer.hovered { 2. } else { 0. };
            let shift = animated("shift", shift, Transition::CSS, window, cx);
            let arrow = div()
                .text_color(theme.muted_foreground)
                .child(lucide::ARROW_UP_RIGHT.size_3p5());
            let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
            let focus = focus.read(cx).clone().tab_stop(true);
            let ringed = focus_visible("ring", &focus, window, cx);
            let row = div()
                .id(title)
                .relative()
                .flex()
                .flex_col()
                // beUI's row has a gap here, but its list wraps the content, so none shows.
                .px_2()
                .py_3()
                .cursor_pointer()
                .track_focus(&focus)
                .role(gpui::Role::Button)
                .aria_label(title)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .type_sm()
                        .medium()
                        .child(text(title))
                        .child(effect(arrow).transform(Transform::new().translate(shift, -shift))),
                )
                .child(
                    div()
                        .type_sm()
                        .text_color(theme.muted_foreground)
                        .child(text(body)),
                )
                .when(ringed, |this| this.child(browser_ring(px(0.), 0.)));
            pointer.track(row)
        })
    });
    div()
        .w_full()
        .max_w(px(512.))
        .px_2()
        .child(SharedLayoutBg::new("mail").children(rows))
        .into_any_element()
}
