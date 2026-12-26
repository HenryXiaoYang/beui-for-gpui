use beui::{
    arc_picker::{ArcPicker, ArcPickerOption, ArcPickerSide},
    button::{Button, ButtonSize, ButtonVariant},
    prelude::*,
};

const SIDES: [(ArcPickerSide, &str); 4] = [
    (ArcPickerSide::Top, "Top"),
    (ArcPickerSide::Bottom, "Bottom"),
    (ArcPickerSide::Left, "Left"),
    (ArcPickerSide::Right, "Right"),
];

const OPTIONS: [(&str, &str); 22] = [
    ("first-light", "First light"),
    ("dawn", "Dawn"),
    ("daybreak", "Daybreak"),
    ("sunrise", "Sunrise"),
    ("early-morning", "Early morning"),
    ("morning", "Morning"),
    ("late-morning", "Late morning"),
    ("midday", "Midday"),
    ("noon", "Noon"),
    ("afternoon", "Afternoon"),
    ("golden-hour", "Golden hour"),
    ("sunset", "Sunset"),
    ("blue-hour", "Blue hour"),
    ("dusk", "Dusk"),
    ("twilight", "Twilight"),
    ("evening", "Evening"),
    ("nightfall", "Nightfall"),
    ("night", "Night"),
    ("late-night", "Late night"),
    ("midnight", "Midnight"),
    ("deep-night", "Deep night"),
    ("starlight", "Starlight"),
];

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let value = window.use_keyed_state("value", cx, |_, _| SharedString::from("golden-hour"));
    let side = window.use_keyed_state("side", cx, |_, _| ArcPickerSide::Right);
    let (picked, current) = (value.read(cx).clone(), *side.read(cx));
    let way = match current {
        ArcPickerSide::Top | ArcPickerSide::Bottom => "horizontally",
        ArcPickerSide::Left | ArcPickerSide::Right => "vertically",
    };
    div()
        .w_full()
        .max_w(px(576.))
        .py_5()
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_center()
                .gap_1()
                .px_4()
                .children(SIDES.map(|(direction, name)| {
                    let side = side.clone();
                    Button::new(name)
                        .size(ButtonSize::Sm)
                        .variant(if direction == current {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        })
                        .label(name)
                        .on_click(move |_, _, cx| {
                            side.update(cx, |side, cx| {
                                *side = direction;
                                cx.notify();
                            });
                        })
                })),
        )
        .child(
            div().my_10().flex().min_h(px(432.)).items_center().child(
                ArcPicker::new("picker")
                    .options(OPTIONS.map(|(value, label)| ArcPickerOption::new(value, label)))
                    .value(picked)
                    .on_change(move |picked, _, cx| {
                        value.update(cx, |value, cx| {
                            *value = picked.clone();
                            cx.notify();
                        });
                    })
                    .aria_label("Time of day")
                    .side(current)
                    .radius(260.)
                    .visible_count(9)
                    .item_height(48.),
            ),
        )
        .child(
            div()
                .flex()
                .justify_center()
                .px_6()
                .type_xs()
                .text_color(cx.theme().muted_foreground)
                .child(text(format!("Drag {way}, scroll or use the arrow keys."))),
        )
        .into_any_element()
}
