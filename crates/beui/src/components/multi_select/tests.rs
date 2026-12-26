use super::*;
use crate::shared::listbox::testing::*;
use gpui::TestAppContext;

fn teams(cx: &mut App) -> AnyElement {
    let mut select = MultiSelect::new("teams")
        .default_value(["b", "gone"])
        .on_change(|values, _, cx| log(cx, format!("[{}]", values.join(" "))))
        .on_open_change(|open, _, cx| log(cx, if open { "open" } else { "close" }))
        .on_query_change(|query, _, cx| log(cx, format!("query '{query}'")))
        .entries(["a", "b", "c"].map(MultiSelectItem::new));
    if cx.global::<Log>().controlled {
        select = select.value(["a"]);
    }
    select.into_any_element()
}

#[gpui::test]
fn adds_and_removes_from_the_keyboard(cx: &mut TestAppContext) {
    let cx = stage(teams, Log::default(), cx);
    // Two chips come before the field.
    keys(cx, "tab tab");
    assert_eq!(lines(cx), "", "a chip's button doesn't open it");
    keys(cx, "tab");
    assert_eq!(lines(cx), "open");
    keys(cx, "down enter enter");
    assert_eq!(lines(cx), "[b gone c], [b gone]", "it stays open");
    keys(cx, "a enter");
    assert_eq!(lines(cx), "query 'a', [b gone a], query ''");
    keys(cx, "a backspace");
    assert_eq!(lines(cx), "query 'a', query ''", "that removed a letter");
    keys(cx, "backspace backspace backspace backspace");
    assert_eq!(lines(cx), "[b gone], [b], []");
    keys(cx, "escape");
    assert_eq!(lines(cx), "close");
}

#[gpui::test]
fn a_chips_button_removes_it_and_gives_the_field_focus(cx: &mut TestAppContext) {
    let cx = stage(teams, Log::default(), cx);
    keys(cx, "tab enter");
    assert_eq!(lines(cx), "[gone], open");
    keys(cx, "shift-tab");
    assert_eq!(lines(cx), "", "focus is still in the component");
    keys(cx, "space escape");
    assert_eq!(lines(cx), "[], close");
    keys(cx, "tab");
    assert!(after_focused(cx));
}

#[gpui::test]
fn the_pointer_toggles(cx: &mut TestAppContext) {
    let cx = stage(teams, Log::default(), cx);
    click(cx, 280., 42.);
    assert_eq!(lines(cx), "open");
    frames(cx, 40);
    let row = |nth: f32| 64. + 6. + 9. + 16. + nth * 32.;
    click(cx, 200., row(1.));
    click(cx, 200., row(1.));
    click(cx, 200., row(2.));
    assert_eq!(lines(cx), "[gone], [gone b], [gone b c]");
    click(cx, 600., 440.);
    assert_eq!(lines(cx), "close");
}

#[gpui::test]
fn a_caller_that_controls_it_decides(cx: &mut TestAppContext) {
    let log = Log {
        controlled: true,
        ..Log::default()
    };
    let cx = stage(teams, log, cx);
    keys(cx, "tab tab backspace backspace");
    assert_eq!(lines(cx), "open, [], []");
}
