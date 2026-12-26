use beui::{
    drawer::{Drawer, DrawerSide},
    interaction::focus_visible,
    prelude::*,
};
use gpui::{Div, Entity, Stateful};

fn pill(id: &'static str, label: &'static str, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    let theme = *cx.theme();
    let primary = id == "right";
    let pointer = pointer(id, window, cx);
    let background = match (primary, pointer.hovered) {
        (true, false) => theme.primary,
        (true, true) => alpha(theme.primary, 0.9),
        (false, false) => theme.card,
        (false, true) => alpha(theme.card, 0.7),
    };
    let background = animated((id, 0usize), background, Transition::CSS, window, cx);
    let focus = window
        .use_keyed_state((id, 1usize), cx, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone();
    // Chrome's own focus ring, whose color takes part in `transition-colors`.
    // A key press also shows it on what a click had focused.
    let ringed = focus_visible((id, 3usize), &focus, window, cx)
        || focus.is_focused(window) && window.last_input_was_keyboard();
    let color = if primary {
        theme.primary_foreground
    } else {
        theme.foreground
    };
    let ring = if ringed { rgb(0x005fcc).into() } else { color };
    let ring = animated((id, 2usize), ring, Transition::CSS, window, cx);
    let border = if primary { 0. } else { 1. };
    pointer
        .track(div().id(id).track_focus(&focus))
        .relative()
        .flex()
        .flex_none()
        .h_10()
        .items_center()
        .justify_center()
        .rounded_full()
        .px_5()
        .type_sm()
        .medium()
        .cursor_pointer()
        .tab_index(0)
        .role(gpui::Role::Button)
        .aria_label(label)
        .bg(background)
        .map(|this| {
            if primary {
                this
            } else {
                this.border_1().border_color(theme.border)
            }
        })
        .text_color(color)
        .when(ringed, |this| {
            let line = |outset: f32| div().absolute().inset(px(-outset - border)).rounded_full();
            this.child(line(1.).border_1().border_color(gpui::white()))
                .child(line(0.).border_2().border_color(ring))
        })
        .child(text(label).nowrap())
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let state = window.use_keyed_state("drawer", cx, |_, _| (false, DrawerSide::Right));
    let (open, side) = *state.read(cx);
    let set = |state: &Entity<(bool, DrawerSide)>, open: bool, side: DrawerSide| {
        let state = state.clone();
        move |cx: &mut App| {
            state.update(cx, |state, cx| {
                *state = (open, side);
                cx.notify();
            })
        }
    };
    let open_left = set(&state, true, DrawerSide::Left);
    let open_right = set(&state, true, DrawerSide::Right);
    let close = set(&state, false, side);
    let from = match side {
        DrawerSide::Left => "left",
        DrawerSide::Right => "right",
    };
    div()
        .flex()
        .items_center()
        .gap_3()
        .child(pill("left", "Open left", window, cx).on_click(move |_, _, cx| open_left(cx)))
        .child(pill("right", "Open right", window, cx).on_click(move |_, _, cx| open_right(cx)))
        .child(
            Drawer::new("drawer")
                .open(open)
                .on_open_change({
                    let state = state.clone();
                    move |open, _, cx| set(&state, open, side)(cx)
                })
                .side(side)
                .aria_label("Demo drawer")
                .gap_4()
                .p_6()
                .child(
                    div()
                        .font_family(beui::font::DISPLAY)
                        .type_sm()
                        .medium()
                        .text_color(theme.foreground)
                        .child(text("Drawer")),
                )
                .child(
                    div()
                        .type_sm()
                        .text_color(theme.muted_foreground)
                        .child(text(format!(
                            "Slides in from the {from}. Press Esc or click outside to close."
                        ))),
                )
                .child(
                    pill("close", "Close", window, cx)
                        .mt_auto()
                        .on_click(move |_, _, cx| close(cx)),
                ),
        )
        .into_any_element()
}
