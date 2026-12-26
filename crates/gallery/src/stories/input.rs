use beui::{input::Input, prelude::*};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let email = window.use_keyed_state("email", cx, |_, _| SharedString::default());
    let query = window.use_keyed_state("query", cx, |_, _| SharedString::from("Ada"));
    let show = window.use_keyed_state("show", cx, |_, _| false);
    let shown = *show.read(cx);

    let address = email.read(cx).clone();
    let error =
        (!address.is_empty() && !address.contains('@')).then_some("Enter a valid email address.");
    let searched = query.read(cx).clone();
    let toggle = div()
        .id("toggle")
        .size_11()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .tab_index(0)
        .role(gpui::Role::Button)
        .aria_label(if shown {
            "Hide password"
        } else {
            "Show password"
        })
        .on_click(move |_, _, cx| {
            show.update(cx, |show, cx| {
                *show = !*show;
                cx.notify();
            })
        })
        .child(if shown { lucide::EYE_OFF } else { lucide::EYE });
    let preview = div()
        .flex()
        .flex_col()
        .gap_1()
        .child(
            Input::new("email")
                .label("Email")
                .placeholder("you@example.com")
                .left_icon(lucide::MAIL)
                .value(address)
                .on_change(move |text, _, cx| email.write(cx, text.to_owned().into()))
                .error(error)
                .reserve_error_line(true),
        )
        .child(
            Input::new("password")
                .label("Password")
                .default_value("hunter2")
                .masked(!shown)
                .right_icon(toggle)
                .reserve_error_line(true),
        )
        .child(
            Input::new("search")
                .label("Search")
                .left_icon(lucide::SEARCH)
                .success(searched.chars().count() > 1)
                .value(searched)
                .on_change(move |text, _, cx| query.write(cx, text.to_owned().into()))
                .reserve_error_line(true),
        );

    // Beyond beUI's preview: disabled, wrong without a message, and with one that makes its room.
    let code = window.use_keyed_state("code", cx, |_, _| SharedString::from("12"));
    let digits = code.read(cx).clone();
    div()
        .flex()
        .flex_col()
        .gap_4()
        .w_full()
        .max_w(px(320.))
        .child(preview)
        .child(
            Input::new("name")
                .label("Name")
                .disabled(true)
                .left_icon(lucide::MAIL)
                .default_value("Ada Lovelace"),
        )
        .child(Input::new("required").invalid(true).placeholder("Required"))
        .child(
            Input::new("code")
                .label("Code")
                .error((digits.len() < 4).then_some("Four digits, please."))
                .value(digits)
                .on_change(move |text, _, cx| code.write(cx, text.to_owned().into())),
        )
        .into_any_element()
}
