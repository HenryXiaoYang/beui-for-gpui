use super::*;
use crate::testing::{Test, click, frames, key, lines, log, press, release, set, stage};
use gpui::{KeyUpEvent, Keystroke, TestAppContext};

/// Two, of which the first is disabled at state 1, gone at state 2 and kept by the app at state 3.
fn pair(cx: &App) -> AnyElement {
    let state = cx.global::<Test>().state;
    let one = Checkbox::new("one")
        .label("One")
        .disabled(state == 1)
        .when(state == 3, |this| this.checked(false))
        .on_change(|on, _, cx| log(cx, format!("one:{on}")));
    let two = Checkbox::new("two")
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
    assert_eq!(lines(cx), "one:true one:false");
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

/// Reports the hover, the press, and whether it comes from a key, of something that has focus.
fn pressed(_: &App) -> AnyElement {
    #[derive(IntoElement)]
    struct Row;
    impl RenderOnce for Row {
        fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
            let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
            let focus = focus.read(cx).clone().tab_stop(true);
            let row = pointer("row", window, cx);
            let state = [row.hovered, row.pressed, row.pressed_by_key()];
            log(cx, state.map(|on| if on { "1" } else { "0" }).concat());
            row.track(div().id("row")).size_10().track_focus(&focus)
        }
    }
    Row.into_any_element()
}

#[gpui::test]
fn a_press_by_key_is_told_from_one_by_pointer(cx: &mut TestAppContext) {
    let cx = stage(pressed, cx);
    click(cx, 400., 300.);
    key(cx, "tab");
    lines(cx);
    cx.simulate_keystrokes("enter");
    frames(cx, 1);
    assert_eq!(lines(cx), "011");
    let keystroke = Keystroke::parse("enter").expect("a key");
    cx.simulate_event(KeyUpEvent { keystroke });
    frames(cx, 1);
    assert_eq!(lines(cx), "000");
    press(cx, 10., 10.);
    assert_eq!(lines(cx), "100 110");
}

#[gpui::test]
fn a_screen_reader_knows_a_disabled_box(cx: &mut TestAppContext) {
    let tree =
        crate::aria::testing::read(cx, || Checkbox::new("terms").label("Terms").disabled(true));
    assert_eq!(tree, "CheckBox \"Terms\" disabled off\n");
}
