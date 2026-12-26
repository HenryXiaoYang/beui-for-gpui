use beui::{field::Field, password_reveal::PasswordReveal, prelude::*};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let password = window.use_keyed_state("password", cx, |window, cx| {
        Field::new(window, cx)
            .with_text("hunter2-beui")
            .masked(true)
    });
    let visible = window.use_keyed_state("visible", cx, |_, _| false);
    let (tick, stage) = crate::autoplay::autoplay(1.8, window, cx);
    if tick {
        visible.update(cx, |visible, _| *visible = !*visible);
    }
    let now = *visible.read(cx);
    stage
        .w_64()
        .child(
            PasswordReveal::new("password")
                .field(&password)
                .sound(true)
                .visible(now)
                .on_visible_change(move |next, _, cx| {
                    visible.update(cx, |visible, cx| {
                        *visible = next;
                        cx.notify();
                    })
                }),
        )
        .into_any_element()
}
