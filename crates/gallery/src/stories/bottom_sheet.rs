use beui::{bottom_sheet::BottomSheet, interaction::focus_visible, prelude::*};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let open = window.use_keyed_state("open", cx, |_, _| false);
    let focus = window
        .use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone();
    let trigger = pointer("trigger", window, cx);
    let press = Transition::css(0.12, Ease::OUT);
    let scale = animated(
        "press",
        if trigger.pressed { 0.97 } else { 1. },
        press,
        window,
        cx,
    );
    // Chrome's own focus ring.
    let ringed = focus_visible("focus-visible", &focus, window, cx);
    let ring = |outset: f32| div().absolute().inset(px(-outset - 1.)).rounded_full();
    let button = trigger
        .track(div().id("trigger").track_focus(&focus))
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
        .aria_label("Open bottom sheet")
        .on_click({
            let open = open.clone();
            move |_, _, cx| {
                open.update(cx, |open, cx| {
                    *open = true;
                    cx.notify();
                })
            }
        })
        .child(text("Open bottom sheet").nowrap())
        .when(ringed, |this| {
            this.child(ring(1.).border_1().border_color(gpui::white()))
                .child(ring(0.).border_2().border_color(rgb(0x005fcc)))
        });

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
    div()
        .child(effect(button).transform(beui::Transform::new().scale(scale)))
        .child(sheet)
        .into_any_element()
}
