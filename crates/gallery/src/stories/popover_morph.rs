use beui::{
    icon::Icon,
    interaction::focus_visible,
    overlay::Align,
    popover::{MorphPopover, PopoverHandle},
    prelude::*,
};
use gpui::Role;

const ACTIONS: [(Icon, &str); 4] = [
    (lucide::PENCIL, "Edit"),
    (lucide::COPY, "Duplicate"),
    (lucide::SHARE_2, "Share"),
    (lucide::TRASH_2, "Delete"),
];

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    MorphPopover::new("options")
        .aria_label("Options")
        .align(Align::Start)
        .trigger(options)
        .w_48()
        .p_2()
        .content(|popover, window, cx| {
            let rows: Vec<_> = ACTIONS
                .map(|(icon, label)| action(icon, label, popover, window, cx))
                .into_iter()
                .collect();
            div().children(rows)
        })
        .into_any_element()
}

fn options(popover: &PopoverHandle, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let pointer = pointer("pointer", window, cx);
    let border = if pointer.hovered {
        theme.border_strong
    } else {
        theme.border
    };
    let border = animated("border", border, Transition::CSS, window, cx);
    let ringed = focus_visible("ring", &popover.focus_handle, window, cx);
    let button = div()
        .id("button")
        .aria_label("Options")
        .relative()
        .flex()
        .h_10()
        .items_center()
        .gap_2()
        .rounded_full()
        .border_1()
        .border_color(border)
        .bg(theme.background)
        .px_4()
        .type_sm()
        .medium()
        .text_color(theme.foreground)
        .cursor_pointer()
        .when(ringed, |this| {
            this.child(box_shadow(px(20.), [ring(2., theme.ring)]).border(1.))
        })
        .child(text("Options"))
        .child(
            lucide::CHEVRON_DOWN
                .size_4()
                .text_color(theme.muted_foreground),
        );
    pointer.track(popover.attach(button))
}

fn action(
    icon: Icon,
    label: &'static str,
    popover: &PopoverHandle,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    window.with_id(label, |window| {
        let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true));
        let focus = focus.read(cx).clone();
        let pointer = pointer("pointer", window, cx);
        let lit = pointer.hovered || focus_visible("ring", &focus, window, cx);
        let background = if lit {
            theme.muted
        } else {
            gpui::transparent_black()
        };
        let background = animated("background", background, Transition::CSS, window, cx);
        let popover = popover.clone();
        let row = div()
            .id(label)
            .track_focus(&focus)
            .role(Role::Button)
            .aria_label(label)
            .flex()
            .w_full()
            .items_center()
            .gap_2p5()
            .rounded_full()
            .px_3()
            .py_1p5()
            .type_sm()
            .text_color(theme.foreground)
            .bg(background)
            .cursor_pointer()
            .on_click(move |_, window, cx| popover.close(window, cx))
            .child(icon.size_4().text_color(theme.muted_foreground))
            .child(text(label));
        pointer.track(row)
    })
}
