use beui::{
    prelude::*,
    select::{MorphSelect, SelectItem},
};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let value = window.use_keyed_state("value", cx, |_, _| SharedString::from("next"));
    let select = MorphSelect::new("select")
        .sound(true)
        .value(Some(value.read(cx).clone()))
        .on_change(move |picked, _, cx| value.write(cx, picked.clone()))
        .placeholder("Pick a framework")
        .item(SelectItem::new("next").label("Next.js"))
        .item(SelectItem::new("remix").label("Remix"))
        .item(SelectItem::new("astro").label("Astro"))
        .item(SelectItem::new("vite").label("Vite"));
    div().w_56().child(select).into_any_element()
}
