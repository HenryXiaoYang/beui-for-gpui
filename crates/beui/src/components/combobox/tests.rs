use super::*;
use crate::shared::listbox::testing::*;
use gpui::TestAppContext;

fn fruit(cx: &mut App) -> AnyElement {
    let (disabled, controlled) = {
        let log = cx.global::<Log>();
        (log.disabled, log.controlled)
    };
    let fruit = |value: &'static str| {
        ComboboxItem::new(value).on_select(|value, _, cx| log(cx, format!("select {value}")))
    };
    let mut combobox = Combobox::new("fruit")
        .disabled(disabled)
        .default_value("pear")
        .on_change(|value, _, cx| log(cx, format!("pick {value}")))
        .on_open_change(|open, _, cx| log(cx, if open { "open" } else { "close" }))
        .on_query_change(|query, _, cx| log(cx, format!("query '{query}'")))
        .entry(fruit("apple"))
        .entry(fruit("pear"))
        .entry(fruit("plum").disabled(true))
        .entry(fruit("peach"));
    if controlled {
        combobox = combobox.value(None::<SharedString>).open(true).query("p");
    }
    combobox.into_any_element()
}

const FIELD: [f32; 2] = [200., 40.];
/// The panel starts 6px below the field, which ends at 60, and its rows 9px further on.
const FIRST_ROW: f32 = 60. + 6. + 9. + 16.;

#[gpui::test]
fn picks_from_the_keyboard(cx: &mut TestAppContext) {
    let cx = stage(fruit, Log::default(), cx);
    keys(cx, "tab");
    assert_eq!(lines(cx), "open", "focus opens it");
    // From the selection past a disabled one, and around the end.
    keys(cx, "down down enter");
    assert_eq!(lines(cx), "select apple, pick apple, close");
    // The field still has the focus.
    keys(cx, "enter");
    assert_eq!(lines(cx), "open");
    keys(cx, "c h enter");
    assert_eq!(
        lines(cx),
        "query 'c', query 'ch', select peach, pick peach, close, query ''"
    );
    keys(cx, "up home end home enter");
    assert_eq!(lines(cx), "open, select apple, pick apple, close");
    keys(cx, "up z enter");
    assert_eq!(lines(cx), "open, query 'z'", "nothing matches");
    keys(cx, "escape");
    assert_eq!(lines(cx), "close, query ''");
}

#[gpui::test]
fn a_new_query_starts_at_its_first_match(cx: &mut TestAppContext) {
    let cx = stage(fruit, Log::default(), cx);
    keys(cx, "tab end a");
    lines(cx);
    // Peach was active and still matches, but the selection comes first.
    keys(cx, "enter");
    assert!(lines(cx).starts_with("select pear"));
}

#[gpui::test]
fn the_pointer_picks_and_dismisses(cx: &mut TestAppContext) {
    let cx = stage(fruit, Log::default(), cx);
    click(cx, FIELD[0], FIELD[1]);
    assert_eq!(lines(cx), "open");
    frames(cx, 40);
    click(cx, 200., FIRST_ROW + 2. * 32.);
    assert_eq!(lines(cx), "", "a disabled one");
    click(cx, 200., FIRST_ROW + 3. * 32.);
    assert_eq!(lines(cx), "select peach, pick peach, close");
    // While it leaves it takes no more.
    click(cx, 200., FIRST_ROW);
    assert_eq!(lines(cx), "");
    keys(cx, "down");
    assert_eq!(lines(cx), "", "that press took the focus");
    click(cx, FIELD[0], FIELD[1]);
    click(cx, 600., 400.);
    assert_eq!(lines(cx), "open, close");
}

#[gpui::test]
fn tab_leaves_and_closes(cx: &mut TestAppContext) {
    let cx = stage(fruit, Log::default(), cx);
    keys(cx, "tab a tab");
    assert_eq!(lines(cx), "open, query 'a', close, query ''");
    assert!(after_focused(cx));
}

#[gpui::test]
fn typing_in_a_closed_one_adds_to_the_label(cx: &mut TestAppContext) {
    let cx = stage(fruit, Log::default(), cx);
    keys(cx, "tab escape s");
    assert_eq!(lines(cx), "open, close, open, query 'pears'");
}

#[gpui::test]
fn switching_windows_changes_nothing(cx: &mut TestAppContext) {
    let cx = stage(fruit, Log::default(), cx);
    let switch = |cx: &mut gpui::VisualTestContext| {
        cx.deactivate_window();
        frames(cx, 2);
        cx.update(|window, _| window.activate_window());
        frames(cx, 2);
    };
    keys(cx, "tab p");
    lines(cx);
    switch(cx);
    assert_eq!(lines(cx), "", "it is still open, on the same query");
    keys(cx, "escape");
    lines(cx);
    switch(cx);
    assert_eq!(lines(cx), "", "it is still closed");
    keys(cx, "tab shift-tab");
    assert_eq!(lines(cx), "open");
}

#[gpui::test]
fn a_disabled_one_does_nothing(cx: &mut TestAppContext) {
    let log = Log {
        disabled: true,
        ..Log::default()
    };
    let cx = stage(fruit, log, cx);
    click(cx, FIELD[0], FIELD[1]);
    keys(cx, "tab down");
    assert_eq!(lines(cx), "");
    assert!(after_focused(cx), "Tab passes it by");
}

#[gpui::test]
fn a_caller_that_controls_it_decides(cx: &mut TestAppContext) {
    let log = Log {
        controlled: true,
        ..Log::default()
    };
    let cx = stage(fruit, log, cx);
    frames(cx, 2);
    keys(cx, "enter");
    assert_eq!(lines(cx), "select apple, pick apple, close, query ''");
    // It is still open, on "p", with nothing selected.
    keys(cx, "down enter");
    assert_eq!(lines(cx), "select pear, pick pear, close, query ''");
    keys(cx, "x");
    assert_eq!(lines(cx), "query 'px'");
}

fn many(cx: &mut App) -> AnyElement {
    let (rows, drawn) = {
        let log = cx.global::<Log>();
        log.drawn.set(0);
        (log.rows, log.drawn.clone())
    };
    Combobox::new("many")
        .default_open(true)
        .on_change(|value, _, cx| log(cx, format!("pick {value}")))
        .entries((0..rows).map(|nth| {
            let drawn = drawn.clone();
            ComboboxItem::new(format!("{nth}")).content(move |_, _| {
                drawn.set(drawn.get() + 1);
                // Every third one is higher.
                div().h(px(if nth % 3 == 0 { 60. } else { 20. }))
            })
        }))
        .into_any_element()
}

#[gpui::test]
fn a_long_list_draws_and_finds_what_is_near_view(cx: &mut TestAppContext) {
    let log = Log {
        rows: 5000,
        ..Log::default()
    };
    let cx = stage(many, log, cx);
    let drawn =
        |cx: &mut gpui::VisualTestContext| cx.update(|_, cx| cx.global::<Log>().drawn.get());
    assert!((1..30).contains(&drawn(cx)));
    // Up goes around to the last one, which a click then finds in view.
    keys(cx, "up");
    frames(cx, 40);
    assert!((1..30).contains(&drawn(cx)));
    click(cx, 200., 60. + 6. + 1. + 256. - 16.);
    assert_eq!(lines(cx), "pick 4999");
}

#[gpui::test]
fn a_screen_reader_hears_the_active_option(cx: &mut TestAppContext) {
    let cx = stage(fruit, Log::default(), cx);
    keys(cx, "tab down");
    let tree = crate::aria::testing::tree(cx);
    for seen in [
        "EditableComboBox \"Search options\"",
        "ListBoxOption \"plum\" disabled unselected",
        "ListBoxOption \"pear\" selected",
        "Label =\"peach\" polite",
    ] {
        assert!(tree.contains(seen), "{seen} is missing in\n{tree}");
    }
    keys(cx, "z");
    let tree = crate::aria::testing::tree(cx);
    assert!(tree.contains("=\"No options found.\" polite"), "{tree}");
}
