use beui::{field::Field, input::Input, prelude::*};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let email = window.use_keyed_state("email", cx, |window, cx| {
        Field::new(window, cx).placeholder("you@example.com")
    });
    let pass = window.use_keyed_state("pass", cx, |window, cx| {
        Field::new(window, cx).with_text("hunter2").masked()
    });
    let query = window.use_keyed_state("query", cx, |window, cx| {
        Field::new(window, cx).with_text("Ada")
    });
    let show = window.use_keyed_state("show", cx, |_, _| false);
    let shown = *show.read(cx);
    pass.update(cx, |pass, cx| pass.set_masked(!shown, cx));

    let address = email.read(cx).text();
    let error =
        (!address.is_empty() && !address.contains('@')).then_some("Enter a valid email address.");
    let found = query.read(cx).text().chars().count() > 1;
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
    div()
        .flex()
        .flex_col()
        .gap_1()
        .w_full()
        .max_w(px(320.))
        .child(
            Input::new(&email)
                .label("Email")
                .left_icon(lucide::MAIL)
                .error(error)
                .reserve_error_line(),
        )
        .child(
            Input::new(&pass)
                .label("Password")
                .right_icon(toggle)
                .reserve_error_line(),
        )
        .child(
            Input::new(&query)
                .label("Search")
                .left_icon(lucide::SEARCH)
                .success(found)
                .reserve_error_line(),
        )
        .into_any_element()
}
