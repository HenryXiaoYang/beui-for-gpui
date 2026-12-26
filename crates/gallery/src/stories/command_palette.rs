use beui::{
    command_palette::{CommandItem, CommandPalette},
    interaction::focus_visible,
    prelude::*,
};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let open = window.use_keyed_state("open", cx, |_, _| false);
    // An inline box is as tall as its font, not its line, and the space before it is its margin.
    let kbd = |keys: &'static str| {
        div()
            .ml(px(3.94))
            .relative()
            .top(px(1.))
            .h(px(21.5))
            .flex()
            .items_center()
            .rounded(px(4.))
            .border_1()
            .border_color(theme.border)
            .bg(theme.card)
            .px_1p5()
            .mono()
            .type_xs()
            .text_color(theme.foreground)
            .child(text(keys).nowrap())
    };
    let item = |id: &'static str, label: &'static str, group: &'static str, icon| {
        CommandItem::new(id, label).group(group).icon(icon)
    };
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap_3()
        .child(nudged(trigger(window, cx).on_click({
            let open = open.clone();
            move |_, _, cx| {
                open.update(cx, |open, cx| {
                    *open = true;
                    cx.notify();
                })
            }
        })))
        .child(nudged(
            div()
                .flex()
                .items_center()
                .h_5()
                .type_sm()
                .text_color(theme.muted_foreground)
                .child(text("Press").nowrap())
                .child(kbd("⌘ J"))
                .child(text(" (or").nowrap())
                .child(kbd("Ctrl J"))
                .child(text(") to open.").nowrap()),
        ))
        .child(
            CommandPalette::new("palette")
                .open(*open.read(cx))
                .on_open_change(move |value, _, cx| {
                    open.update(cx, |open, cx| {
                        *open = value;
                        cx.notify();
                    })
                })
                .shortcut("j")
                .recent(true)
                .items([
                    item("home", "Go to Home", "Navigation", lucide::HOUSE).hint("G H"),
                    item("profile", "Open profile", "Navigation", lucide::USER).hint("G P"),
                    item("settings", "Settings", "Navigation", lucide::SETTINGS),
                    item("new-doc", "Create document", "Actions", lucide::FILE_TEXT).hint("⌘ N"),
                    item("new-project", "New project", "Actions", lucide::PLUS).hint("⌘ ⇧ N"),
                ]),
        )
        .into_any_element()
}

fn trigger(window: &mut Window, cx: &mut App) -> gpui::Stateful<gpui::Div> {
    let theme = *cx.theme();
    let pointer = pointer("trigger-pointer", window, cx);
    let focus = window
        .use_keyed_state("trigger-focus", cx, |_, cx| {
            cx.focus_handle().tab_stop(true)
        })
        .read(cx)
        .clone();
    let ringed = focus_visible("trigger-ring", &focus, window, cx);
    let border = if pointer.hovered {
        theme.border_strong
    } else {
        theme.border
    };
    let press = if pointer.pressed && pointer.hovered {
        0.97
    } else {
        1.
    };
    let press = animated("press", press, Transition::css(0.12, Ease::OUT), window, cx);
    let line = |outset: f32| div().absolute().inset(px(-outset - 1.)).rounded_full();
    let label = div()
        .relative()
        .flex()
        .h_10()
        .items_center()
        .rounded_full()
        .border_1()
        .border_color(border)
        .bg(theme.card)
        .px_5()
        .type_sm()
        .medium()
        .text_color(theme.foreground)
        // Chrome's own focus ring.
        .when(ringed, |this| {
            this.child(line(1.).border_1().border_color(gpui::white()))
                .child(line(0.).border_2().border_color(rgb(0x005fcc)))
        })
        .child(text("Open command palette").nowrap());
    pointer
        .track(div().id("trigger").track_focus(&focus))
        .role(gpui::Role::Button)
        .aria_label("Open command palette")
        .cursor_pointer()
        .child(effect(label).transform(beui::Transform::new().scale(press)))
}

/// Text is measured to the nearest device pixel, which centres the page half a pixel off.
fn nudged(child: impl IntoElement) -> gpui::Div {
    div().relative().left(px(0.5)).child(child)
}
