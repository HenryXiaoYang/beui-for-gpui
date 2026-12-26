use super::*;
use crate::shared::agent::stage::{change, click, frames, stage};
use gpui::{Global, TestAppContext, VisualTestContext};

#[derive(Clone, Default)]
struct Demo {
    count: usize,
    opened: usize,
    scroll: ScrollHandle,
}

impl Global for Demo {}

/// A marker over a small scroll area that ends with a folded list.
fn page(demo: &Demo, _: &mut Window, _: &mut App) -> AnyElement {
    let item = |i: usize| CitationItem::new(format!("source {i}"), "A title ".repeat(30));
    let marker = Citation::new("marker", 9).source("prefix", "source 8");
    let sources = Citations::new("sources")
        .id_prefix("prefix")
        .citations((0..demo.count).map(item))
        .scroll_area(&demo.scroll)
        .on_open_change(|_, _, cx| change(cx, |demo: &mut Demo| demo.opened += 1));
    div()
        .w(px(300.))
        .child(
            CitedText::new("text")
                .type_px(14., 24.)
                .citation(marker)
                .text(" and"),
        )
        .child(
            div()
                .id("area")
                .h(px(100.))
                .overflow_y_scroll()
                .track_scroll(&demo.scroll)
                .child(sources),
        )
        .into_any_element()
}

fn scrolled(cx: &mut VisualTestContext) -> f32 {
    cx.update(|_, cx| f32::from(-cx.global::<Demo>().scroll.offset().y))
}

#[gpui::test]
fn a_marker_opens_the_list_and_scrolls_to_its_row(cx: &mut TestAppContext) {
    let demo = Demo {
        count: 12,
        ..Demo::default()
    };
    let cx = stage(demo, page, cx);
    click(cx, 10., 10.);
    frames(cx, 60);
    // Rows are 28px high and 2px apart, below a 32px button and 4px.
    let bottom = 32. + 4. + 8. * 30. + 28.;
    assert_eq!(scrolled(cx), bottom + 12. - 100.);
    // It stays where the reader puts it, and an open list isn't opened again.
    cx.update(|_, cx| {
        let demo = cx.global::<Demo>();
        demo.scroll.set_offset(point(px(0.), px(-30.)));
        cx.refresh_windows();
    });
    frames(cx, 30);
    assert_eq!(scrolled(cx), 30.);
    click(cx, 10., 10.);
    frames(cx, 60);
    assert_eq!(scrolled(cx), bottom + 12. - 100.);
    cx.update(|_, cx| assert_eq!(cx.global::<Demo>().opened, 1));
}

#[gpui::test]
fn a_marker_without_a_list_does_nothing(cx: &mut TestAppContext) {
    let cx = stage(Demo::default(), page, cx);
    // The list is there but empty, and then has other sources.
    click(cx, 10., 10.);
    cx.update(|_, cx| change(cx, |demo: &mut Demo| demo.count = 2));
    frames(cx, 60);
    assert_eq!(scrolled(cx), 0.);
}
