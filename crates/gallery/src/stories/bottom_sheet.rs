use beui::{
    bottom_sheet::{BottomSheet, SnapPoint},
    interaction::focus_visible,
    prelude::*,
};
use gpui::Entity;

/// A button that opens or closes a sheet.
fn button(
    label: &'static str,
    open: &Entity<bool>,
    value: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let open = open.clone();
    window.with_id(label, |window| {
        let focus = window
            .use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
            .read(cx)
            .clone();
        let trigger = pointer("trigger", window, cx);
        let press = Transition::css(0.12, Ease::OUT);
        let scale = if trigger.pressed { 0.97 } else { 1. };
        let scale = animated("press", scale, press, window, cx);
        // Chrome's own focus ring.
        let ringed = focus_visible("focus-visible", &focus, window, cx);
        let ring = |outset: f32| div().absolute().inset(px(-outset - 1.)).rounded_full();
        let button = trigger
            .track(div().id(label).track_focus(&focus))
            .relative()
            .flex()
            .h_10()
            .items_center()
            .rounded_full()
            .border_1()
            .border_color(if trigger.hovered {
                theme.border_strong
            } else {
                theme.border
            })
            .bg(theme.card)
            .px_5()
            .type_sm()
            .medium()
            .text_color(theme.foreground)
            .cursor_pointer()
            .role(gpui::Role::Button)
            .aria_label(label)
            .on_click(move |_, _, cx| {
                open.update(cx, |open, cx| {
                    *open = value;
                    cx.notify();
                })
            })
            .child(text(label).nowrap())
            .when(ringed, |this| {
                this.child(ring(1.).border_1().border_color(gpui::white()))
                    .child(ring(0.).border_2().border_color(rgb(0x005fcc)))
            });
        effect(button).transform(beui::Transform::new().scale(scale))
    })
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let open = window.use_keyed_state("open", cx, |_, _| false);
    let auto = window.use_keyed_state("auto", cx, |_, _| false);
    let triggers = div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .child(button("Open bottom sheet", &open, true, window, cx))
        .child(div().absolute().left_4().top_4().child(button(
            "Open auto",
            &auto,
            true,
            window,
            cx,
        )));
    let done = button("Done", &auto, false, window, cx);
    let auto = BottomSheet::new("auto-sheet")
        .open(*auto.read(cx))
        .on_open_change(move |value, _, cx| {
            auto.update(cx, |open, cx| {
                *open = value;
                cx.notify();
            })
        })
        .snap_points([SnapPoint::Auto])
        .child(
            div()
                .type_sm()
                .text_color(theme.foreground)
                .child(text("As tall as its content.")),
        )
        .child(div().mt_4().flex().child(done));

    let items = [
        "Share",
        "Duplicate",
        "Move to folder",
        "Rename",
        "Archive",
        "Delete",
    ];
    let sheet = BottomSheet::new("sheet")
        .open(*open.read(cx))
        .on_open_change(move |value, _, cx| {
            open.update(cx, |open, cx| {
                *open = value;
                cx.notify();
            })
        })
        .snap_points([0.4, 0.85])
        .title("Quick actions")
        .description("Drag the handle, fling, or swipe down to dismiss.")
        .children(items.into_iter().enumerate().map(|(nth, item)| {
            div()
                .py_3()
                .type_sm()
                .text_color(theme.foreground)
                .when(nth + 1 < items.len(), |this| {
                    this.border_b_1().border_color(theme.border)
                })
                .child(text(item))
        }))
        .child(
            div()
                .py_12()
                .text_center()
                .type_xs()
                .text_color(theme.muted_foreground)
                .child(text("Fling up to expand, fling down to dismiss.")),
        );
    triggers.child(sheet).child(auto).into_any_element()
}
