use super::*;
use crate::testing::{Test, click, key, lines, log, set, stage};
use gpui::TestAppContext;

/// Four, of which the third is disabled. At state 1 the app keeps the value, at 2 the group is
/// empty, at 3 all are disabled, and at 4 only the first is there.
fn group(cx: &App) -> AnyElement {
    let state = cx.global::<Test>().state;
    let items = ["a", "b", "c", "d"].map(|value| {
        ColorSelectorItem::new(value, gpui::red(), value).disabled(value == "c" || state == 3)
    });
    let count = match state {
        2 => 0,
        4 => 1,
        _ => 4,
    };
    ColorSelector::new("group")
        .default_value("b")
        .when(state == 1, |this| this.value(Some("b")))
        .items(items.into_iter().take(count))
        .on_change(|value, _, cx| log(cx, value))
        .into_any_element()
}

#[gpui::test]
fn arrows_pick_and_skip_disabled_colors(cx: &mut TestAppContext) {
    let cx = stage(group, cx);
    key(cx, "tab");
    for arrow in ["down", "right", "up", "left"] {
        key(cx, arrow);
    }
    assert_eq!(lines(cx), "d a d b");
    key(cx, "cmd-down");
    key(cx, "enter");
    // The picked color is not reported again.
    key(cx, "space");
    assert_eq!(lines(cx), "");
}

#[gpui::test]
fn the_app_can_keep_the_value(cx: &mut TestAppContext) {
    let cx = stage(group, cx);
    set(cx, 1);
    click(cx, 26., 26.);
    click(cx, 26., 26.);
    // The third is disabled.
    click(cx, 138., 26.);
    assert_eq!(lines(cx), "a a");
}

#[gpui::test]
fn few_colors_or_none_are_fine(cx: &mut TestAppContext) {
    let cx = stage(group, cx);
    key(cx, "tab");
    key(cx, "up");
    assert_eq!(lines(cx), "a");
    for state in [3, 2, 4] {
        set(cx, state);
        for name in ["down", "space", "tab"] {
            key(cx, name);
        }
        assert_eq!(lines(cx), "", "at state {state}");
    }
}

#[test]
fn hops_bend_up_both_ways_and_short_ones_are_straight() {
    let color = SharedString::from("blue");
    let there = Hop::at_rest(&color, [0., 0.]).next(&color, [0., 0.], [100., 0.], 1.);
    assert_eq!(there.at(0.5), [50., -10.]);
    assert_eq!((there.at(0.), there.at(1.)), ([0., 0.], [100., 0.]));
    assert_eq!(
        there.next(&color, [100., 0.], [0., 0.], 1.).at(0.5),
        [50., -10.]
    );
    assert_eq!(
        there.next(&color, [100., 0.], [90., 0.], 1.).at(0.5),
        [95., 0.]
    );
}

/// `motion` keeps the side of the first hop when the direction changes.
#[test]
fn hops_stay_on_one_side() {
    let color = SharedString::from("blue");
    let down = Hop::at_rest(&color, [0., 0.]).next(&color, [0., 0.], [0., 100.], 1.);
    assert_eq!(down.at(0.5), [10., 50.]);
    let across = Hop::at_rest(&color, [0., 0.]).next(&color, [0., 0.], [100., 0.], 1.);
    assert_eq!(
        across.next(&color, [0., 0.], [0., 100.], 1.).at(0.5),
        [-10., 50.]
    );
}

#[test]
fn the_ring_goes_along_with_a_swatch_that_moves() {
    let color = SharedString::from("blue");
    let hop = Hop::at_rest(&color, [0., 0.]).next(&color, [0., 0.], [100., 0.], 1.);
    let moved = hop.carried([100., 50.]);
    assert_eq!(moved.at(0.5), [50., 40.]);
    assert_eq!((moved.count, moved.to), (hop.count, [100., 50.]));
}

#[gpui::test]
fn a_screen_reader_knows_what_is_asked(cx: &mut TestAppContext) {
    let tree = crate::aria::testing::read(cx, || {
        ColorSelector::new("color")
            .aria_label("Color")
            .required(true)
            .item(ColorSelectorItem::new("red", gpui::red(), "Red").disabled(true))
    });
    assert_eq!(
        tree,
        "RadioGroup \"Color\" required\n  RadioButton \"Red\" disabled off\n"
    );
}
