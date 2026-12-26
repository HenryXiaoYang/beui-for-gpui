use beui::{icon::Icon, overlay::Side, prelude::*, tooltip::Tooltip};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let mut cell = |side, label: &'static str, icon| {
        Tooltip::new(("tip", side as usize))
            .label("More context")
            .side(side)
            .arrow(true)
            .child(button(label, icon, window, cx))
    };
    let top = cell(Side::Top, "Top", lucide::ARROW_UP);
    let left = cell(Side::Left, "Left", lucide::ARROW_LEFT);
    let right = cell(Side::Right, "Right", lucide::ARROW_RIGHT);
    let bottom = cell(Side::Bottom, "Bottom", lucide::ARROW_DOWN);
    div()
        .w_full()
        .flex()
        .flex_col()
        .items_center()
        .gap_8()
        .py_6()
        .child(
            div()
                .w(px(264.))
                .flex()
                .flex_col()
                .items_center()
                .gap_5()
                .child(top)
                .child(
                    div()
                        .w_full()
                        .flex()
                        .justify_between()
                        .child(left)
                        .child(right),
                )
                .child(bottom),
        )
        .child(
            div()
                .type_xs()
                .text_center()
                .text_color(cx.theme().muted_foreground)
                .child(text("Hover or focus. Press Esc to dismiss.")),
        )
        .into_any_element()
}

fn button(label: &'static str, icon: Icon, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = *cx.theme();
    let focus = window
        .use_keyed_state(label, cx, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone();
    let ringed = beui::interaction::focus_visible(
        SharedString::from(format!("{label}-ring")),
        &focus,
        window,
        cx,
    );
    // `transition-colors` covers the outline, whose color starts as the text's.
    let (outline, transition) = if ringed {
        (theme.ring, Transition::CSS)
    } else {
        (theme.foreground, Transition::NONE)
    };
    let outline = animated(
        (ElementId::from(label), "outline"),
        outline,
        transition,
        window,
        cx,
    );
    div()
        .id(label)
        .track_focus(&focus)
        .role(gpui::Role::Button)
        .aria_label(label)
        .relative()
        .h_10()
        .w_20()
        .flex()
        .items_center()
        .justify_center()
        .gap_1p5()
        .rounded_full()
        .border_1()
        .border_color(theme.border)
        .bg(theme.card)
        .hover(|this| this.bg(theme.muted))
        .cursor_pointer()
        .type_xs()
        .medium()
        .text_color(theme.foreground)
        .when(ringed, |this| {
            this.child(
                div()
                    .absolute()
                    .inset(px(-7.))
                    .rounded_full()
                    .border_2()
                    .border_color(outline),
            )
        })
        .child(icon.size_3p5().text_color(theme.muted_foreground))
        .child(text(label))
}
