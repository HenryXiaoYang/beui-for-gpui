use beui::{
    particle_morph::{ParticleIcon, ParticleMorph, ParticleShape},
    prelude::*,
    tabs::{Tab, Tabs},
    vector::SvgPath,
};

const HEART: &str = "M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4.05 3 5.5l7 7Z";
const BOLT: &str = "M4 14a1 1 0 0 1-.78-1.63l9.9-10.2a.5.5 0 0 1 .86.46l-1.92 6.02A1 1 0 0 0 13 10h7a1 1 0 0 1 .78 1.63l-9.9 10.2a.5.5 0 0 1-.86-.46l1.92-6.02A1 1 0 0 0 11 14z";
const CHECK: &str = "M20 6 9 17l-5-5";

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let value = window.use_keyed_state("value", cx, |_, _| SharedString::from("word"));
    let selected = value.read(cx).clone();
    let icon = |path, label: &'static str| ParticleIcon::new(SvgPath::parse(path), label);
    let shape: ParticleShape = match selected.as_ref() {
        "heart" => icon(HEART, "Heart").into(),
        "bolt" => icon(BOLT, "Bolt").into(),
        "check" => icon(CHECK, "Check").stroke_width(3.).into(),
        _ => "hello".into(),
    };
    let mut tabs = Tabs::new("shapes")
        .value(selected)
        .aria_label("Shape")
        .on_change(move |next, _, cx| value.write(cx, next.clone()));
    for (value, label) in [
        ("word", "Word"),
        ("heart", "Heart"),
        ("bolt", "Bolt"),
        ("check", "Check"),
    ] {
        tabs = tabs.tab(Tab::new(value, label).type_xs());
    }
    div()
        .w_full()
        .max_w(px(512.))
        .flex()
        .flex_col()
        .items_center()
        .gap_4()
        .child(ParticleMorph::new("dots", shape).h(px(208.)))
        .child(tabs)
        .into_any_element()
}
