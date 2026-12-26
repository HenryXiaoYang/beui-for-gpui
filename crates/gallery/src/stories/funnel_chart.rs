use beui::{
    button::{Button, ButtonSize, ButtonVariant},
    funnel_chart::{FunnelChart, FunnelChartDirection, FunnelStage},
    prelude::*,
};

const LABELS: [&str; 5] = [
    "Visitors",
    "Signed up",
    "Activated",
    "Started trial",
    "Subscribed",
];
const COHORTS: [[f64; 5]; 3] = [
    [24000., 15600., 10800., 7200., 4320.],
    [28000., 18200., 13650., 9100., 6370.],
    [22000., 13200., 7920., 4752., 2376.],
];

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let state = window.use_keyed_state("state", cx, |_, _| (FunnelChartDirection::Vertical, 0));
    let (direction, cohort) = *state.read(cx);
    let next = state.clone();
    let heading = div()
        .child(
            div()
                .type_sm()
                .medium()
                .font_family(beui::font::DISPLAY)
                .child(text("From first visit to first payment")),
        )
        .child(
            div()
                .mt_1()
                .type_xs()
                .text_color(theme.muted_foreground)
                .child(text("Product conversion · Sample cohorts")),
        );
    let options = [
        ("Vertical", FunnelChartDirection::Vertical),
        ("Horizontal", FunnelChartDirection::Horizontal),
    ];
    let options = options.map(|(label, value)| {
        let state = state.clone();
        option(label, value == direction, window, cx).on_click(move |_, _, cx| {
            state.update(cx, |state, cx| {
                state.0 = value;
                cx.notify();
            })
        })
    });
    let stages = (LABELS.iter().zip(COHORTS[cohort]))
        .map(|(label, value)| FunnelStage::new(*label, *label, value));
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap_6()
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap_4()
                .child(heading)
                .child(
                    Button::new("next")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .gap_2()
                        .child(lucide::REFRESH_CW.size_3p5())
                        .label("Next cohort")
                        .on_click(move |_, _, cx| {
                            next.update(cx, |state, cx| {
                                state.1 = (state.1 + 1) % COHORTS.len();
                                cx.notify();
                            })
                        }),
                ),
        )
        .child(
            div().flex().child(
                div()
                    .flex()
                    .gap_1()
                    .rounded_full()
                    .bg(alpha(theme.muted, 0.5))
                    .p_1()
                    .children(options),
            ),
        )
        .child(FunnelChart::new("funnel", stages).direction(direction))
        .child(
            div()
                .text_center()
                .type_ratio(11.)
                .text_color(theme.muted_foreground)
                .child(text("Inspect a stage to see conversion and drop-off")),
        )
        .into_any_element()
}

/// A ghost button that looks raised while it is `active`.
fn option(label: &'static str, active: bool, window: &mut Window, cx: &mut App) -> Button {
    let theme = *cx.theme();
    let shadow = active.then(|| {
        let ink = gpui::black().opacity(0.1);
        let shadows = [shadow(0., 1., 3., 0., ink), shadow(0., 1., 2., -1., ink)];
        box_shadow(px(16.), shadows)
    });
    let raised = if active {
        theme.background
    } else {
        gpui::transparent_black()
    };
    let raised = animated(label, raised, Transition::CSS, window, cx);
    Button::new((ElementId::from("option"), label))
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::Sm)
        .relative()
        .when(raised.a > 0., |this| this.bg(raised))
        .children(shadow)
        .label(label)
}
