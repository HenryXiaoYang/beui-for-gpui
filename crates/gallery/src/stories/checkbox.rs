use beui::{checkbox::Checkbox, prelude::*};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let partial = window.use_keyed_state("partial", cx, |_, _| true);
    div()
        .flex()
        .flex_col()
        .gap_3()
        .child(
            Checkbox::new("terms")
                .default_checked(true)
                .label("Accept terms and conditions"),
        )
        .child(Checkbox::new("updates").label("Email me product updates"))
        .child(
            Checkbox::new("all")
                .checked(true)
                .indeterminate(*partial.read(cx))
                .on_change(move |_, _, cx| {
                    partial.update(cx, |partial, cx| {
                        *partial = !*partial;
                        cx.notify();
                    })
                })
                .label("Select all (partial)"),
        )
        .child(
            Checkbox::new("disabled")
                .checked(true)
                .disabled(true)
                .label("Disabled"),
        )
        .into_any_element()
}
