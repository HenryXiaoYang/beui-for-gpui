use beui::{
    interaction::focus_visible, prelude::*, shadow::browser_ring, text_animation::TextReveal,
};
use gpui::Role;
use std::time::Duration;

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let replays = window.use_keyed_state("replays", cx, |_, _| 0usize);
    let key = *replays.read(cx);
    let theme = *cx.theme();
    let size = if window.viewport_size().width < px(640.) {
        36.
    } else {
        48.
    };
    let replay = move |cx: &mut App| {
        replays.update(cx, |replays, cx| {
            *replays += 1;
            cx.notify();
        })
    };
    div()
        .flex()
        .flex_col()
        .w_full()
        .items_center()
        .gap_8()
        .text_center()
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    TextReveal::lines(("title", key), ["Motion that feels", "considered."])
                        .role(Role::Heading)
                        .balance()
                        .tracking(-0.04)
                        .type_px(size, size * 0.95)
                        .font_family(beui::font::DISPLAY)
                        .semibold(),
                )
                .child(
                    TextReveal::new(("line", key), "Word by word, with a soft blur.")
                        .delay(Duration::from_millis(900))
                        .stagger(Duration::from_millis(50))
                        .blur(6.)
                        .y_offset(gpui::relative(0.2))
                        .type_sm()
                        .text_color(theme.muted_foreground),
                ),
        )
        .child(press_button("Replay", replay, window, cx))
        .into_any_element()
}

/// The previews' own small button, with beUI's `press` class.
pub fn press_button(
    label: &'static str,
    on_click: impl Fn(&mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let theme = *cx.theme();
    window.with_id(label, |window| {
        let pointer = pointer("pointer", window, cx);
        let focus = window
            .use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
            .read(cx)
            .clone();
        let ringed = focus_visible("ring", &focus, window, cx);
        let scale = if pointer.pressed && pointer.hovered {
            0.97
        } else {
            1.
        };
        let press = Transition::css(0.12, Ease::OUT);
        let scale = animated("scale", scale, press, window, cx);
        let button = pointer
            .track(div().id(label).track_focus(&focus))
            .relative()
            .flex()
            .flex_none()
            .h_9()
            .items_center()
            .rounded_full()
            .border_1()
            .border_color(if pointer.hovered {
                theme.border_strong
            } else {
                theme.border
            })
            .bg(theme.card)
            .px_4()
            .type_xs()
            .medium()
            .role(Role::Button)
            .aria_label(label)
            .on_click(move |_, _, cx| on_click(cx))
            .children(ringed.then(|| browser_ring(px(9999.), 0.)))
            .child(text(label).nowrap());
        effect(button).transform(beui::Transform::new().scale(scale))
    })
}
