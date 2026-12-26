use beui::{
    icon::Icon,
    overlay::{Align, Side},
    prelude::*,
    tooltip::{Tooltip, TooltipProvider},
};
use gpui::ClickEvent;
use std::time::Duration;

const ACTIONS: [(&str, &str, &str, Icon); 4] = [
    ("Bold", "⌘B", "Meta+B", lucide::BOLD),
    ("Italic", "⌘I", "Meta+I", lucide::ITALIC),
    ("Underline", "⌘U", "Meta+U", lucide::UNDERLINE),
    (
        "Strikethrough",
        "⌘⇧X",
        "Meta+Shift+X",
        lucide::STRIKETHROUGH,
    ),
];

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let state = window.use_keyed_state("active", cx, |_, _| [true, false, false, false]);
    let active = *state.read(cx);
    let actions: Vec<_> = ACTIONS
        .into_iter()
        .enumerate()
        .map(|(i, (label, shortcut, keys, icon))| {
            let state = state.clone();
            let toggle = move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                state.update(cx, |active, cx| {
                    active[i] = !active[i];
                    cx.notify();
                })
            };
            let button = tool(label, icon, active[i], false, window, cx)
                .aria_toggled(active[i].into())
                .aria_keyshortcuts(keys)
                .on_click(toggle);
            Tooltip::new(("tip", i))
                .side(Side::Bottom)
                .arrow(true)
                .content(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(text(label))
                        .child(
                            div()
                                .type_px(11., 16.)
                                .text_color(theme.muted_foreground)
                                .child(text(shortcut)),
                        ),
                )
                .child(button)
        })
        .collect();
    let none = active == [false; 4];
    let link = tool("Insert link", lucide::LINK_2, false, none, window, cx);
    let link = Tooltip::new("link-tip")
        .label("Insert link")
        .side(Side::Bottom)
        .align(Align::End)
        .arrow(true)
        .disabled(none)
        .child(link);
    let bar = div()
        .flex()
        .items_center()
        .gap_1()
        .rounded_full()
        .border_1()
        .border_color(theme.border)
        .bg(theme.card)
        .p_1()
        .children(actions)
        .child(div().mx_1().h_5().w(px(1.)).bg(theme.border))
        .child(link);
    let note = "The first label waits, the next ones open instantly. Click hides it until the pointer leaves.";
    TooltipProvider::new(
        div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap_8()
            .py_6()
            .child(bar)
            .child(
                div()
                    .max_w(px(320.))
                    .type_xs()
                    .text_center()
                    .text_color(theme.muted_foreground)
                    .child(text(note)),
            ),
    )
    .delay(Duration::from_millis(300))
    .skip_delay(Duration::from_millis(400))
    .into_any_element()
}

fn tool(
    label: &'static str,
    icon: Icon,
    active: bool,
    disabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Stateful<gpui::Div> {
    let theme = *cx.theme();
    window.with_id(label, |window| {
        let pointer = pointer("pointer", window, cx);
        let focus = window
            .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone()
            .tab_stop(!disabled);
        let ringed = focus.is_focused(window) && window.last_input_was_keyboard();
        let color = if active || pointer.hovered {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        let color = animated("color", color, Transition::CSS, window, cx);
        let button = div()
            .id(label)
            .when(!disabled, |this| this.track_focus(&focus))
            .role(gpui::Role::Button)
            .aria_label(label)
            .relative()
            .size_8()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .cursor_pointer()
            .when(disabled, |this| this.opacity(0.4))
            .text_color(color)
            // The hover background is the bar's own color.
            .when(active || pointer.hovered, |this| this.bg(theme.muted))
            .when(ringed, |this| {
                this.child(box_shadow(px(16.), [ring(2., theme.ring)]))
            })
            .child(icon);
        // A key press doesn't end a hover in the browser.
        pointer
            .track(button)
            .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
    })
}
