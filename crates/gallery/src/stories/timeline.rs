use beui::{
    prelude::*,
    timeline::{Timeline, TimelineEvent},
    vector::{Placement, Stroke, SvgPath, drawing},
};
use jiff::civil::date;

fn bar(ink: Hsla, strength: f32) -> gpui::Div {
    div().h_2().rounded_full().bg(alpha(ink, strength))
}

fn chart(points: [f32; 12], cx: &App) -> AnyElement {
    let ink = cx.theme().foreground;
    let max = points.into_iter().fold(0., f32::max);
    drawing(move |bounds, window, _| {
        let (width, height) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        let at = |i: usize| {
            let round = |v: f32| (v * 10.).round() / 10.;
            let x = round(i as f32 / 11. * 100.);
            let y = round(56. - points[i] / max * 44.);
            (x / 100. * width, y / 64. * height)
        };
        let line = || {
            let (x, y) = at(0);
            (1..12).fold(SvgPath::builder().move_to(x, y), |path, i| {
                let (x, y) = at(i);
                path.line_to(x, y)
            })
        };
        let place = Placement::at(bounds.origin, 1.);
        let area = line().line_to(width, height).line_to(0., height).close();
        area.build().fill(place, alpha(ink, 0.06), window);
        line().build().stroke(Stroke::new(1.5), place, ink, window);
    })
    .size_full()
    .into_any_element()
}

fn phone(cx: &App) -> AnyElement {
    let theme = *cx.theme();
    let ink = theme.foreground;
    div()
        .flex()
        .size_full()
        .items_end()
        .justify_center()
        .bg(alpha(theme.muted, 0.4))
        .pt_5()
        .child(
            div()
                .flex()
                .flex_col()
                .h_full()
                .w_1_2()
                .gap_2()
                .rounded_t(px(24.))
                .border_1()
                .border_b_0()
                .border_color(theme.border)
                .bg(theme.background)
                .p_3()
                .child(bar(ink, 0.15).flex_shrink(1.).mx_auto().h_1p5().w_8())
                .child(bar(ink, 0.15).flex_shrink(1.).h_3().w_2_3())
                .child(
                    div()
                        .flex_shrink(1.)
                        .h_16()
                        .rounded(px(12.))
                        .bg(alpha(ink, 0.06)),
                )
                .child(bar(ink, 0.1).flex_shrink(1.).w_full())
                .child(bar(ink, 0.1).flex_shrink(1.).w(gpui::relative(0.8))),
        )
        .into_any_element()
}

fn sync(cx: &App) -> AnyElement {
    let theme = *cx.theme();
    let ink = theme.foreground;
    let panel = || {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
    };
    let lines = || {
        [
            bar(ink, 0.15).w_3_4(),
            bar(ink, 0.1).w_full(),
            bar(ink, 0.1).w_2_3(),
        ]
    };
    div()
        .flex()
        .size_full()
        .items_center()
        .justify_center()
        .gap_3()
        .bg(alpha(theme.muted, 0.4))
        .p_5()
        .child(
            panel()
                .h_full()
                .flex_1()
                .rounded(px(12.))
                .p_3()
                .child(
                    div()
                        .flex()
                        .gap_1()
                        .children([0; 3].map(|_| bar(ink, 0.2).size_1p5())),
                )
                .children(lines()),
        )
        .child(
            panel()
                .h(gpui::relative(0.8))
                .w_1_4()
                .rounded(px(16.))
                .p_2()
                .children(lines()),
        )
        .into_any_element()
}

fn grid(cx: &App) -> AnyElement {
    let theme = *cx.theme();
    div()
        .grid()
        .grid_cols(3)
        .size_full()
        .gap_2()
        .bg(alpha(theme.muted, 0.4))
        .p_4()
        .children((0..6).map(|i| {
            div()
                .rounded(px(16.))
                .border_1()
                .border_color(theme.border)
                .bg(theme.background)
                .opacity(1. - i as f32 * 0.1)
        }))
        .into_any_element()
}

fn keys(cx: &App) -> AnyElement {
    let theme = *cx.theme();
    div()
        .flex()
        .flex_col()
        .size_full()
        .items_center()
        .justify_center()
        .gap_3()
        .bg(alpha(theme.muted, 0.4))
        .child(div().flex().gap_1p5().children(["⌘", "K"].map(|key| {
            div()
                .relative()
                .flex()
                .size_11()
                .items_center()
                .justify_center()
                .rounded(px(12.))
                .border_1()
                .border_color(theme.border)
                .bg(theme.background)
                .type_lg()
                .text_color(theme.foreground)
                .child(
                    box_shadow(
                        px(12.),
                        [
                            shadow(0., 1., 3., 0., gpui::black().opacity(0.1)),
                            shadow(0., 1., 2., -1., gpui::black().opacity(0.1)),
                        ],
                    )
                    .border(1.),
                )
                .child(text(key))
        })))
        .child(bar(theme.foreground, 0.1).w(px(112.)))
        .into_any_element()
}

fn release(cx: &App) -> AnyElement {
    let theme = *cx.theme();
    div()
        .flex()
        .size_full()
        .items_center()
        .justify_center()
        .bg(theme.primary)
        .text_color(theme.primary_foreground)
        .medium()
        .type_px(48., 48.)
        .child(text("2.0").tracking(-0.05))
        .into_any_element()
}

pub fn story(_: &mut Window, cx: &mut App) -> AnyElement {
    let event = |id, (year, month, day), title, media: AnyElement, likes| {
        TimelineEvent::new(id, date(year, month, day), title)
            .media(media)
            .meta(lucide::HEART.size_4())
            .meta(text(likes).tabular())
    };
    let signups = [4., 5., 4., 6., 5., 7., 6., 9., 8., 12., 11., 15.];
    let rank = [3., 4., 6., 5., 8., 9., 8., 11., 13., 12., 14., 16.];
    let preview = div().w(px(1100.)).flex_none().py_6().child(
        Timeline::new("timeline")
            .events([
                event(
                    "beta",
                    (2025, 6, 12),
                    "Private beta opens",
                    grid(cx),
                    "1,204",
                ),
                event(
                    "android",
                    (2025, 8, 3),
                    "Lumen for Android",
                    phone(cx),
                    "3,918",
                ),
                event(
                    "offline",
                    (2025, 10, 14),
                    "Offline drafts",
                    sync(cx),
                    "4,827",
                ),
                event(
                    "signups",
                    (2025, 11, 20),
                    "Weekly signups double",
                    chart(signups, cx),
                    "6,175",
                ),
                event("spaces", (2026, 1, 9), "Shared spaces", grid(cx), "2,640"),
                event(
                    "command",
                    (2026, 3, 17),
                    "The command menu",
                    keys(cx),
                    "5,302",
                ),
                event(
                    "rank",
                    (2026, 5, 28),
                    "Top 10 in productivity",
                    chart(rank, cx),
                    "13,916",
                ),
                event("two", (2026, 8, 5), "Lumen 2.0", release(cx), "27,130"),
            ])
            .default_value("signups")
            .aria_label("Lumen release history"),
    );
    let few = || {
        [
            TimelineEvent::new(
                "a",
                date(2023, 12, 31),
                "A title that does not fit on one line",
            ),
            TimelineEvent::new("b", date(2024, 2, 29), "Second"),
            TimelineEvent::new("c", date(2026, 1, 1), "Third").meta(text("3 likes").tabular()),
        ]
    };
    let narrow = div()
        .w(px(420.))
        .flex_none()
        .child(
            Timeline::new("narrow")
                .events(few())
                .height(300.)
                .default_value("b"),
        )
        .child(
            Timeline::new("bare")
                .events(few())
                .height(260.)
                .item_width(160.)
                .years(false)
                .ruler(false)
                .cables(false),
        );
    div()
        .flex()
        .items_center()
        .child(preview)
        .child(narrow)
        .into_any_element()
}
