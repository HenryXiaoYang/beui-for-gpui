use beui::{
    color_selector::{ColorSelector, ColorSelectorItem},
    prelude::*,
};

const COLORS: [(&str, u32, &str); 8] = [
    ("blue", 0x3478f6, "Blue"),
    ("cyan", 0x3fb1d8, "Cyan"),
    ("pink", 0xe66aa4, "Pink"),
    ("red", 0xe55656, "Red"),
    ("orange", 0xed9141, "Orange"),
    ("amber", 0xe5b63c, "Amber"),
    ("green", 0x65a65a, "Green"),
    ("teal", 0x169d83, "Teal"),
];

pub fn story(_: &mut Window, _: &mut App) -> AnyElement {
    ColorSelector::new("accent")
        .label("Accent")
        .default_value("blue")
        .items(COLORS.map(|(value, color, label)| ColorSelectorItem::new(value, rgb(color), label)))
        .into_any_element()
}
