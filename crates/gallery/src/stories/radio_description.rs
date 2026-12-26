use beui::{
    prelude::*,
    radio::{RadioGroup, RadioGroupItem},
};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    RadioGroup::new("schedule")
        .default_value("once")
        .w_full()
        .max_w(px(256.))
        .item(
            RadioGroupItem::new("once")
                .label("Run once")
                .description("Runs a single time, right now."),
        )
        .item(
            RadioGroupItem::new("schedule")
                .label("Run on a schedule")
                .description("Repeats on a set interval until stopped."),
        )
        .item(
            RadioGroupItem::new("trigger")
                .label("Run on a trigger")
                .description("Waits for an event before it starts."),
        )
        .item(
            RadioGroupItem::new("manual")
                .label("Manual approval")
                .description("Not available on your plan.")
                .disabled(true),
        )
        .into_any_element()
}
