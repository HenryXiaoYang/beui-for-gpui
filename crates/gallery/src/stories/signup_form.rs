use beui::{prelude::*, signup_form::SignUpForm};
use gpui::Role;
use std::time::Duration;

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let failure = window.use_keyed_state("failure", cx, |_, _| None::<&str>);
    let message = *failure.read(cx);
    let sign_in = div()
        .id("sign-in")
        .relative()
        .medium()
        .text_color(theme.foreground)
        .cursor_pointer()
        .tab_index(0)
        .role(Role::Button)
        .aria_label("Sign in")
        .child(text("Sign in").nowrap())
        // CSS `text-underline-offset: 4px`, from the baseline.
        .child(
            div()
                .absolute()
                .left_0()
                .w_full()
                .top(px(19.))
                .h(px(1.))
                .bg(theme.foreground),
        );
    div()
        .flex()
        .w_full()
        .justify_center()
        .py_4()
        .child(
            SignUpForm::new("sign-up")
                .description(Some(
                    "Sign up with taken@example.com to see the failure state.",
                ))
                .error_message(message)
                .on_submit(move |values, _, cx| {
                    failure.write(cx, None);
                    let taken = values.email.to_lowercase().starts_with("taken@");
                    let failure = failure.downgrade();
                    cx.spawn(async move |cx| {
                        cx.background_executor()
                            .timer(Duration::from_millis(1200))
                            .await;
                        if !taken {
                            return Ok(());
                        }
                        failure
                            .update(cx, |failure, cx| {
                                *failure = Some("That email is already registered.");
                                cx.notify();
                            })
                            .ok();
                        Err("already registered")
                    })
                })
                .footer(
                    div()
                        .flex()
                        // The space between the words.
                        .gap(px(3.94))
                        .child(text("Already have an account?").nowrap())
                        .child(sign_in),
                ),
        )
        .into_any_element()
}
