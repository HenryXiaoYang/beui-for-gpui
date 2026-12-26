use beui::{
    button::{Button, ButtonSize},
    prelude::*,
    qr_code::{AnimatedQrCode, QrCodeVariant},
    tabs::{Tab, Tabs},
};

const VARIANTS: [(&str, &str, QrCodeVariant); 4] = [
    ("swarm", "Swarm", QrCodeVariant::Swarm),
    ("ripple", "Ripple", QrCodeVariant::Ripple),
    ("scan", "Scan", QrCodeVariant::Scan),
    ("smoke", "Smoke", QrCodeVariant::Smoke),
];

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let variant = window.use_keyed_state("variant", cx, |_, _| SharedString::from("swarm"));
    let shown = window.use_keyed_state("shown", cx, |_, _| false);
    let (selected, now) = (variant.read(cx).clone(), *shown.read(cx));
    let mut tabs = Tabs::new("variants")
        .value(selected.clone())
        .aria_label("Arrival style")
        .on_change(move |value, _, cx| variant.write(cx, value.clone()));
    for (value, label, _) in VARIANTS {
        tabs = tabs.tab(Tab::new(value, label).type_xs());
    }
    let build = VARIANTS
        .iter()
        .find(|(value, ..)| *value == selected.as_ref())
        .map_or(QrCodeVariant::Swarm, |(.., build)| *build);
    div()
        .w_full()
        .flex()
        .flex_col()
        .items_center()
        .gap_4()
        .child(tabs)
        .child(
            AnimatedQrCode::new("code", "https://beui.dev")
                .shown(now)
                .variant(build),
        )
        .child(
            Button::new("toggle")
                .size(ButtonSize::Sm)
                .child(lucide::QR_CODE.size_4())
                .label(if now { "Hide code" } else { "Show code" })
                .on_click(move |_, _, cx| shown.write(cx, !now)),
        )
        .into_any_element()
}
