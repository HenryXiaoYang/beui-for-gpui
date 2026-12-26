use beui::{
    prelude::*,
    radio::{RadioGroup, RadioGroupItem},
};

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    RadioGroup::new("plan")
        .default_value("pro")
        .min_w(px(192.))
        .item(RadioGroupItem::new("starter").label("Starter, free"))
        .item(RadioGroupItem::new("pro").label("Pro, $12/mo"))
        .item(RadioGroupItem::new("team").label("Team, $29/mo"))
        .item(
            RadioGroupItem::new("legacy")
                .label("Legacy plan")
                .disabled(true),
        )
        .into_any_element()
}
