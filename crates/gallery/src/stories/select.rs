use beui::{
    prelude::*,
    select::{Select, SelectItem},
};

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let value = window.use_keyed_state("value", cx, |_, _| SharedString::from("next"));
    let select = Select::new("select")
        .sound(true)
        .value(Some(value.read(cx).clone()))
        .on_change(move |picked, _, cx| value.write(cx, picked.clone()))
        .placeholder("Pick a framework")
        .item(SelectItem::new("next").label("Next.js"))
        .item(SelectItem::new("remix").label("Remix"))
        .item(SelectItem::new("astro").label("Astro"))
        .item(SelectItem::new("vite").label("Vite"));
    let cities =
        (0..150).map(|nth| SelectItem::new(format!("City {}", nth + 1)).disabled(nth % 4 == 2));
    let long = Select::new("long").default_value("City 62").items(cities);
    let disabled = Select::new("disabled")
        .disabled(true)
        .item(SelectItem::new("one").label("One"));
    let corner = || div().absolute().w(px(240.));
    div()
        .relative()
        .flex()
        .size_full()
        .items_center()
        .justify_center()
        .child(div().w_56().child(select))
        .child(corner().bottom_4().left_4().child(long))
        .child(corner().top_4().right_4().child(disabled))
        .into_any_element()
}
