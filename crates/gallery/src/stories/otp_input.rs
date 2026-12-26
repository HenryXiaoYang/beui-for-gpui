use beui::{
    otp_input::{OtpInput, OtpStatus},
    prelude::*,
};

const CODE: &str = "123456";

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let state =
        window.use_keyed_state("otp", cx, |_, _| (SharedString::default(), OtpStatus::Idle));
    let (value, status) = state.read(cx).clone();
    let done = state.clone();
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_4()
        .child(
            OtpInput::new("code")
                .label("Verification code")
                .hint(format!("Enter {CODE} to verify."))
                .success_message("Verified.")
                .error_message("Wrong code, try again.")
                .value(value)
                .status(status)
                .on_change(move |value, _, cx| {
                    state.update(cx, |state, cx| {
                        *state = (value.to_string().into(), OtpStatus::Idle);
                        cx.notify();
                    })
                })
                .on_complete(move |value, _, cx| {
                    done.update(cx, |state, cx| {
                        state.1 = if value == CODE {
                            OtpStatus::Success
                        } else {
                            OtpStatus::Error
                        };
                        cx.notify();
                    })
                }),
        )
        .into_any_element()
}
