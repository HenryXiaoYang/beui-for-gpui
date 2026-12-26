use beui::{
    alert::{Alert, AlertVariant},
    button::{Button, ButtonSize, ButtonVariant},
    prelude::*,
    tabs::{Tab, Tabs},
};

const MESSAGES: [(&str, AlertVariant, &str, &str, &str); 4] = [
    (
        "info",
        AlertVariant::Info,
        "Info",
        "A little heads up",
        "Your changes are saved automatically as you work.",
    ),
    (
        "success",
        AlertVariant::Success,
        "Success",
        "All set",
        "Your changes have been saved.",
    ),
    (
        "warning",
        AlertVariant::Warning,
        "Warning",
        "Almost at the limit",
        "You're getting close to your storage limit. Free up some space before uploading more files.",
    ),
    (
        "destructive",
        AlertVariant::Destructive,
        "Error",
        "Something went wrong",
        "We couldn't save your changes. Give it another try.",
    ),
];

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let shown = window.use_keyed_state("shown", cx, |_, _| (SharedString::from("info"), true));
    let show = window.use_keyed_state("show", cx, |_, cx| cx.focus_handle());
    let show = show.read(cx).clone();
    let (value, open) = shown.read(cx).clone();
    let mut tabs = Tabs::new("variants")
        .value(value.clone())
        .aria_label("Alert variant")
        .on_change({
            let shown = shown.clone();
            move |value, _, cx| {
                shown.update(cx, |shown, cx| {
                    *shown = (value.clone(), true);
                    cx.notify();
                })
            }
        })
        .w_full();
    for (value, _, label, ..) in MESSAGES {
        tabs = tabs.tab(Tab::new(value, label).px_3().py_1p5().type_xs());
    }
    let (_, variant, _, title, description) = MESSAGES
        .into_iter()
        .find(|message| value == message.0)
        .unwrap_or(MESSAGES[0]);
    let mut alert = Alert::new("alert")
        .variant(variant)
        .open(open)
        .return_focus(&show)
        .show_icon(true)
        .title(title)
        .description(description)
        .close_button(true)
        .on_open_change({
            let shown = shown.clone();
            move |open, _, cx| {
                shown.update(cx, |shown, cx| {
                    shown.1 = open;
                    cx.notify();
                })
            }
        });
    if variant == AlertVariant::Destructive {
        let shown = shown.clone();
        alert = alert.action(
            Button::new("retry")
                .size(ButtonSize::Sm)
                .variant(ButtonVariant::Outline)
                .label("Try again")
                .on_click(move |_, _, cx| {
                    shown.update(cx, |shown, cx| {
                        shown.0 = "success".into();
                        cx.notify();
                    })
                }),
        );
    }
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_6()
        .w_full()
        .max_w(px(448.))
        .child(tabs)
        .child(alert)
        .child(
            Button::new("show")
                .track_focus(&show)
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .disabled(open)
                .label("Show alert")
                .on_click(move |_, _, cx| {
                    shown.update(cx, |shown, cx| {
                        shown.1 = true;
                        cx.notify();
                    })
                }),
        )
        .into_any_element()
}
