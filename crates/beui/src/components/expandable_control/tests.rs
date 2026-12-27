use super::*;
use crate::testing::{frames, key, lines, log, press, release, stage};
use gpui::TestAppContext;

#[gpui::test]
fn controls_toggle_and_actions_collapse(cx: &mut TestAppContext) {
    let cx = stage(
        |_| {
            div()
                .flex()
                .flex_col()
                .items_start()
                .child(
                    ExpandableButton::new("button")
                        .icon(lucide::BELL)
                        .label("Notifications")
                        .on_expanded_change(|open, _, cx| log(cx, open)),
                )
                .child(
                    ExpandableChip::new("chip")
                        .label("React")
                        .action(lucide::X, "Remove")
                        .default_expanded(true)
                        .on_action(|_, cx| log(cx, "action"))
                        .on_expanded_change(|open, _, cx| log(cx, open)),
                )
                .into_any_element()
        },
        cx,
    );
    // Rapidly, while it is still moving.
    for _ in 0..3 {
        press(cx, 20., 22.);
        release(cx, 20., 22.);
    }
    assert_eq!(lines(cx), "true false true");
    frames(cx, 80);
    // The chip's label is about 37 pixels wide, and its action follows.
    press(cx, 70., 64.);
    release(cx, 70., 64.);
    assert_eq!(lines(cx), "action false");
    frames(cx, 80);
    key(cx, "enter");
    assert_eq!(lines(cx), "true", "the chip got the focus back");
}

#[gpui::test]
fn controlled_and_disabled_controls_stay(cx: &mut TestAppContext) {
    let cx = stage(
        |_| {
            div()
                .flex()
                .flex_col()
                .items_start()
                .child(
                    ExpandableButton::new("controlled")
                        .expanded(false)
                        .on_expanded_change(|open, _, cx| log(cx, open)),
                )
                .child(
                    ExpandableButton::new("disabled")
                        .disabled(true)
                        .on_expanded_change(|_, _, cx| log(cx, "never")),
                )
                .into_any_element()
        },
        cx,
    );
    for y in [22., 22., 66.] {
        press(cx, 20., y);
        release(cx, 20., y);
    }
    assert_eq!(lines(cx), "true true");
}
