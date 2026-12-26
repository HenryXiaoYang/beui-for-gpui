use beui::{
    format::NumberFormat,
    prelude::*,
    tabs::{Tab, Tabs},
    volume_profile::{
        VolumeProfile, VolumeProfileBin, VolumeProfilePlot, VolumeProfileSummary,
        VolumeProfileTooltip,
    },
};

/// Illustrative volume in price ranges of $100.
const SESSIONS: [(&str, &str, [u16; 24]); 3] = [
    (
        "today",
        "Today",
        [
            18, 27, 36, 52, 70, 96, 135, 172, 205, 241, 278, 225, 192, 146, 108, 79, 56, 42, 31,
            22, 16, 11, 8, 5,
        ],
    ),
    (
        "previous",
        "Previous",
        [
            6, 9, 13, 18, 27, 40, 56, 74, 95, 114, 146, 188, 242, 286, 253, 208, 165, 126, 92, 65,
            42, 30, 21, 14,
        ],
    ),
    (
        "week",
        "Week",
        [
            75, 104, 143, 214, 305, 382, 494, 626, 795, 902, 1028, 1182, 1097, 973, 825, 695, 589,
            481, 372, 289, 195, 154, 119, 84,
        ],
    ),
];

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let session = window.use_keyed_state("session", cx, |_, _| SharedString::from("today"));
    let selected = session.read(cx).clone();
    let volumes = SESSIONS
        .iter()
        .find(|(id, ..)| *id == selected.as_ref())
        .map_or([0; 24], |(_, _, volumes)| *volumes);
    let bins = volumes.into_iter().enumerate().map(|(i, volume)| {
        let low = 64_000. + i as f64 * 100.;
        VolumeProfileBin::new(format!("price-{low}"), low, low + 100., f64::from(volume))
    });
    let tabs = SESSIONS.iter().fold(
        Tabs::new("sessions")
            .value(selected)
            .on_change(move |value, _, cx| session.write(cx, value.clone()))
            .aria_label("Profile session")
            .list_style(|style| style.bg(theme.muted)),
        |tabs, (id, label, _)| {
            tabs.tab(
                Tab::new(*id, *label)
                    .indicator_color(theme.background)
                    .selected_color(theme.foreground)
                    .min_h_8()
                    .px_3()
                    .py_1p5()
                    .type_xs(),
            )
        },
    );
    let wide = window.viewport_size().width >= px(640.);
    let price = NumberFormat::new().currency("$").decimals(0);
    div()
        .w_full()
        .max_w(px(576.))
        .min_w_0()
        .py_2()
        .child(
            div()
                .mb_6()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(div().type_sm().medium().child(text("BTC / USD")))
                        .child(
                            div()
                                .type_xs()
                                .text_color(theme.muted_foreground)
                                .child(text("Volume by price · Demo data")),
                        ),
                )
                .child(tabs),
        )
        .child(
            VolumeProfile::new("profile", bins)
                .aria_label("BTC volume profile")
                .unit("BTC")
                .format_price(move |value| price.format(value))
                .child(VolumeProfilePlot::new().height(px(if wide { 320. } else { 288. })))
                .child(VolumeProfileTooltip::new())
                .child(VolumeProfileSummary::new()),
        )
        .into_any_element()
}
