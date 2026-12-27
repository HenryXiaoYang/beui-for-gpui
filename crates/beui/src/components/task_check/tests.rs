use super::*;
use crate::testing::{Test, click, key, lines, log, press, release, set, stage};
use gpui::TestAppContext;

/// Two, of which the first is disabled at state 1, gone at state 2 and kept by the app at state 3.
fn pair(cx: &App) -> AnyElement {
    let state = cx.global::<Test>().state;
    let one = TaskCheck::new("one")
        .label("One")
        .disabled(state == 1)
        .when(state == 3, |this| this.checked(false))
        .on_change(|on, _, cx| log(cx, format!("one:{on}")));
    let two = TaskCheck::new("two")
        .label("Two")
        .default_checked(true)
        .on_change(|on, _, cx| log(cx, format!("two:{on}")));
    div()
        .flex()
        .flex_col()
        .children((state != 2).then_some(one))
        .child(two)
        .into_any_element()
}

#[gpui::test]
fn it_toggles_by_label_and_key(cx: &mut TestAppContext) {
    let cx = stage(pair, cx);
    click(cx, 10., 10.);
    click(cx, 40., 10.);
    assert_eq!(lines(cx), "one:true one:false");
    key(cx, "space");
    key(cx, "enter");
    assert_eq!(lines(cx), "one:true");
    for _ in 0..20 {
        click(cx, 10., 10.);
    }
    assert_eq!(lines(cx).split(' ').count(), 20);
    // A press that ends elsewhere is no click.
    press(cx, 10., 10.);
    release(cx, 400., 300.);
    assert_eq!(lines(cx), "");
}

#[gpui::test]
fn the_app_can_keep_the_state(cx: &mut TestAppContext) {
    let cx = stage(pair, cx);
    set(cx, 3);
    for _ in 0..3 {
        click(cx, 10., 10.);
    }
    assert_eq!(lines(cx), "one:true one:true one:true");
}

#[gpui::test]
fn tab_goes_on_from_one_that_was_disabled_or_removed(cx: &mut TestAppContext) {
    for state in [1, 2] {
        let cx = stage(pair, cx);
        key(cx, "tab");
        key(cx, "space");
        assert_eq!(lines(cx), "one:true");
        // Halfway through its animation.
        set(cx, state);
        key(cx, "space");
        if state == 1 {
            click(cx, 10., 10.);
        }
        assert_eq!(lines(cx), "");
        key(cx, "tab");
        key(cx, "space");
        assert_eq!(lines(cx), "two:false");
    }
}

#[test]
fn the_pen_draws_beuis_paths() {
    let wavy = SvgPath::parse("M0 3C8 0.6 17 5.4 25 3S42 0.6 50 3S67 5.4 75 3S92 0.6 100 3");
    let flat = SvgPath::parse("M0 3C8 3 17 3 25 3S42 3 50 3S67 3 75 3S92 3 100 3");
    for (path, wave) in [(wavy, 1.), (flat, 0.)] {
        for i in 0..=10 {
            let at = i as f32 / 10.;
            let (ours, theirs) = (pen(100., wave).point_at(at), path.point_at(at));
            let (Some((a, _)), Some((b, _))) = (ours, theirs) else {
                panic!("no point at {at}");
            };
            assert!((a[0] - b[0]).hypot(a[1] - b[1]) < 1e-3, "{a:?} {b:?}");
        }
    }
}

#[gpui::test]
fn a_screen_reader_knows_a_disabled_task(cx: &mut TestAppContext) {
    let tree =
        crate::aria::testing::read(cx, || TaskCheck::new("task").label("Write").disabled(true));
    assert_eq!(tree, "CheckBox \"Write\" disabled off\n");
}
