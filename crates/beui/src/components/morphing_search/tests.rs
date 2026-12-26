use super::*;
use gpui::{Context, Global, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext};
use std::time::Duration;

type Draw = fn(&mut Window, &mut App) -> AnyElement;

struct Stage(Draw);

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = (self.0)(window, cx);
        crate::interaction::browser_focus(div().size_full().child(page), window, cx)
    }
}

/// What happened, and what the page passes.
#[derive(Default)]
struct Log {
    open: Option<bool>,
    opened: Vec<bool>,
    queries: Vec<String>,
    chosen: Vec<SharedString>,
    chips: Vec<SharedString>,
    controlled_chips: Option<Vec<SharedString>>,
    recents: Vec<SharedString>,
    other: Option<Entity<Field>>,
}

impl Global for Log {}

fn stage(draw: Draw, cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Log::default());
    });
    let (_, cx) = cx.add_window_view(move |_, _| Stage(draw));
    cx.update(|window, cx| {
        // Focus events only come to an active window.
        window.activate_window();
        let other = cx.new(|cx| Field::new(window, cx));
        cx.global_mut::<Log>().other = Some(other);
        cx.refresh_windows();
    });
    frames(cx, 2);
    cx
}

fn frames(cx: &mut VisualTestContext, count: usize) {
    for _ in 0..count {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn keys(cx: &mut VisualTestContext, keys: &'static str) {
    for key in keys.split(' ') {
        cx.simulate_keystrokes(key);
        // Enter clicks a focused button as it comes up.
        let keystroke = gpui::Keystroke::parse(key).unwrap();
        cx.simulate_event(gpui::KeyUpEvent { keystroke });
        frames(cx, 1);
    }
}

fn click(cx: &mut VisualTestContext, x: f32, y: f32) {
    let at = point(px(x), px(y));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    frames(cx, 2);
}

fn log<R>(cx: &mut VisualTestContext, read: impl FnOnce(&mut Log) -> R) -> R {
    let read = cx.update(|_, cx| {
        let read = read(cx.global_mut::<Log>());
        cx.refresh_windows();
        read
    });
    frames(cx, 1);
    read
}

/// The search is at 0, 0 and another field under where its panel goes.
fn search(_: &mut Window, cx: &mut App) -> AnyElement {
    let log = cx.global::<Log>();
    let mut search = MorphingSearch::new("search")
        .items(["Files", "Folders", "Settings"].map(|title| {
            MorphingSearchItem::new(title, title)
                .description("Opens")
                .keywords([format!("{title} alias")])
        }))
        .on_open_change(|open, _, cx| cx.global_mut::<Log>().opened.push(open))
        .on_query_change(|query, _, cx| cx.global_mut::<Log>().queries.push(query.to_string()))
        .on_select(|id, _, cx| cx.global_mut::<Log>().chosen.push(id.clone()));
    search.open = log.open;
    let other = log.other.clone();
    div()
        .child(search)
        .child(
            div()
                .absolute()
                .top(px(500.))
                .w(px(200.))
                .children(other.as_ref().map(field)),
        )
        .into_any_element()
}

#[gpui::test]
fn a_search_opens_and_chooses_from_the_keyboard(cx: &mut TestAppContext) {
    let cx = stage(search, cx);
    keys(cx, "f");
    assert_eq!(log(cx, |log| log.opened.clone()), [true]);
    // The key that opened it isn't typed.
    assert_eq!(log(cx, |log| log.queries.clone()), [""]);
    keys(cx, "f o down enter");
    assert_eq!(log(cx, |log| log.chosen.clone()), ["Folders"]);
    assert_eq!(log(cx, |log| log.opened.clone()), [true, false]);
    assert_eq!(log(cx, |log| log.queries.clone()), ["", "f", "fo", ""]);

    // It starts afresh, though the panel is still on its way out.
    keys(cx, "f down enter");
    assert_eq!(
        log(cx, |log| log.chosen.last().cloned()).unwrap(),
        "Folders"
    );
    // Tab makes a row the active one.
    keys(cx, "f tab tab tab enter");
    assert_eq!(
        log(cx, |log| log.chosen.last().cloned()).unwrap(),
        "Settings"
    );
    keys(cx, "f tab tab tab tab x");
    let query = log(cx, |log| log.queries.last().cloned());
    assert_eq!(query.unwrap(), "x", "Tab goes round to the field");
    keys(cx, "enter escape");
    assert_eq!(log(cx, |log| log.chosen.len()), 3, "nothing matches");
    assert_eq!(log(cx, |log| log.opened.last().copied()), Some(false));
}

#[gpui::test]
fn the_shortcut_leaves_other_fields_alone(cx: &mut TestAppContext) {
    let cx = stage(search, cx);
    click(cx, 20., 505.);
    keys(cx, "f");
    let typed = cx.update(|_, cx| {
        let other = cx.global::<Log>().other.clone().unwrap();
        other.read(cx).text().to_string()
    });
    assert_eq!(typed, "f");
    assert_eq!(log(cx, |log| log.opened.len()), 0);
    keys(cx, "cmd-f");
    assert_eq!(log(cx, |log| log.opened.len()), 0);
}

#[gpui::test]
fn a_search_follows_the_pointer(cx: &mut TestAppContext) {
    let cx = stage(search, cx);
    click(cx, 100., 24.);
    assert_eq!(log(cx, |log| log.opened.clone()), [true]);
    click(cx, 100., 24.);
    assert_eq!(log(cx, |log| log.opened.len()), 1, "a click on the field");
    click(cx, 700., 700.);
    assert_eq!(log(cx, |log| log.opened.clone()), [true, false]);
    // The trigger is back at once, under the panel that leaves.
    click(cx, 100., 24.);
    assert_eq!(log(cx, |log| log.opened.len()), 3);
    frames(cx, 40);
    click(cx, 100., 48. + 8. + 56. + 28.);
    assert_eq!(log(cx, |log| log.chosen.clone()), ["Folders"]);
}

#[gpui::test]
fn a_caller_that_controls_a_search_decides(cx: &mut TestAppContext) {
    let cx = stage(search, cx);
    log(cx, |log| log.open = Some(false));
    keys(cx, "f f");
    assert_eq!(log(cx, |log| log.opened.clone()), [true, true]);
    log(cx, |log| log.open = Some(true));
    keys(cx, "escape");
    assert_eq!(log(cx, |log| log.opened.clone()), [true, true, false]);
}

/// Its bar is at 0, 400 and 576 wide.
fn chips(_: &mut Window, cx: &mut App) -> AnyElement {
    let log = cx.global::<Log>();
    let mut search = MorphingSearchChips::new("chips")
        .default_recents(["one", "two"])
        .suggestions(["alpha", "beta", "alphabet"])
        .max_chips(3)
        .on_open_change(|open, _, cx| cx.global_mut::<Log>().opened.push(open))
        .on_query_change(|query, _, cx| cx.global_mut::<Log>().queries.push(query.to_string()))
        .on_recents_change(|recents, _, cx| {
            cx.global_mut::<Log>().recents = recents.to_vec();
        })
        .on_chips_change(|chips, _, cx| cx.global_mut::<Log>().chips = chips.to_vec());
    if let Some(chips) = log.controlled_chips.clone() {
        search = search.chips(chips);
    }
    let other = log.other.clone();
    div()
        .pt(px(400.))
        .child(div().w(px(576.)).child(search))
        .child(
            div()
                .absolute()
                .top(px(500.))
                .w(px(200.))
                .children(other.as_ref().map(field)),
        )
        .into_any_element()
}

#[gpui::test]
fn chips_come_and_go_by_keyboard(cx: &mut TestAppContext) {
    let cx = stage(chips, cx);
    click(cx, 288., 428.);
    assert_eq!(log(cx, |log| log.opened.clone()), [true]);
    keys(cx, "a l down enter");
    assert_eq!(log(cx, |log| log.chips.clone()), ["alpha"]);
    assert_eq!(log(cx, |log| log.recents.clone()), ["alpha", "one", "two"]);
    assert_eq!(log(cx, |log| log.queries.last().cloned()).unwrap(), "");
    // The first recent search is active, and is a chip already.
    keys(cx, "enter down enter down down enter");
    assert_eq!(log(cx, |log| log.chips.clone()), ["alpha", "one", "two"]);
    keys(cx, "x enter");
    assert_eq!(log(cx, |log| log.chips.len()), 3, "it is full");
    assert_eq!(log(cx, |log| log.queries.last().cloned()).unwrap(), "x");

    keys(cx, "backspace backspace");
    assert_eq!(
        log(cx, |log| log.chips.len()),
        3,
        "the first press only marks"
    );
    keys(cx, "left backspace");
    assert_eq!(log(cx, |log| log.chips.clone()), ["alpha", "two"]);
    // Right past the last chip lets go of it, and so does typing.
    keys(cx, "left right backspace y backspace");
    assert_eq!(log(cx, |log| log.chips.len()), 2);
    keys(cx, "backspace backspace backspace delete backspace");
    assert_eq!(log(cx, |log| log.chips.len()), 0);
}

#[gpui::test]
fn escape_undoes_one_thing_at_a_time(cx: &mut TestAppContext) {
    let cx = stage(chips, cx);
    click(cx, 288., 428.);
    keys(cx, "z enter z escape");
    assert_eq!(log(cx, |log| log.queries.last().cloned()).unwrap(), "");
    keys(cx, "backspace escape backspace");
    assert_eq!(log(cx, |log| log.chips.len()), 1, "the mark was gone");
    keys(cx, "escape");
    assert_eq!(log(cx, |log| log.opened.clone()), [true]);
    keys(cx, "escape");
    assert_eq!(log(cx, |log| log.opened.clone()), [true, false]);
    // The field still has focus, and any use of it opens the card again.
    keys(cx, "down");
    assert_eq!(log(cx, |log| log.opened.len()), 3);
    keys(cx, "delete");
    assert_eq!(log(cx, |log| log.recents.clone()), ["one", "two"]);
}

#[gpui::test]
fn the_card_closes_when_focus_leaves(cx: &mut TestAppContext) {
    let cx = stage(chips, cx);
    keys(cx, "tab");
    assert_eq!(log(cx, |log| log.opened.clone()), [true], "focus opens it");
    // On to Clear, which is part of it, and then to the other field.
    frames(cx, 40);
    click(cx, 20., 505.);
    assert_eq!(log(cx, |log| log.opened.clone()), [true, false]);
    frames(cx, 40);
    // Where the card was.
    click(cx, 100., 370.);
    assert_eq!(log(cx, |log| log.chips.len()), 0);
}

#[gpui::test]
fn the_card_takes_clicks(cx: &mut TestAppContext) {
    let cx = stage(chips, cx);
    click(cx, 288., 428.);
    frames(cx, 40);
    // The card ends 8px over the bar, with 8px under its last row.
    click(cx, 100., 400. - 16. - 20.);
    assert_eq!(log(cx, |log| log.chips.clone()), ["two"]);
    frames(cx, 40);
    click(cx, 576. - 8. - 12. - 14., 400. - 16. - 20.);
    assert_eq!(log(cx, |log| log.recents.clone()), ["two"], "its cross");
    assert_eq!(log(cx, |log| log.chips.len()), 1);
    assert_eq!(log(cx, |log| log.opened.clone()), [true]);
}

#[gpui::test]
fn a_caller_that_controls_the_chips_decides(cx: &mut TestAppContext) {
    let cx = stage(chips, cx);
    log(cx, |log| log.controlled_chips = Some(vec!["fixed".into()]));
    click(cx, 288., 428.);
    keys(cx, "z enter");
    assert_eq!(log(cx, |log| log.chips.clone()), ["fixed", "z"]);
    keys(cx, "backspace backspace");
    assert_eq!(log(cx, |log| log.chips.len()), 0);
    keys(cx, "z enter");
    assert_eq!(log(cx, |log| log.chips.clone()), ["fixed", "z"]);
}

fn many(_: &mut Window, _: &mut App) -> AnyElement {
    MorphingSearch::new("search")
        .items((0..3000).map(|nth| {
            let item = MorphingSearchItem::new(format!("{nth}"), format!("Row {nth}"));
            if nth % 2 == 0 {
                item.description("Even")
            } else {
                item
            }
        }))
        .on_select(|id, window, cx| {
            // Focus has left the panel already.
            let id = if window.focused(cx).is_some() {
                id.clone()
            } else {
                "lost".into()
            };
            cx.global_mut::<Log>().chosen.push(id);
        })
        .into_any_element()
}

#[gpui::test]
fn thousands_of_results(cx: &mut TestAppContext) {
    let cx = stage(many, cx);
    click(cx, 100., 24.);
    for _ in 0..60 {
        cx.simulate_keystrokes("down");
    }
    keys(cx, "enter");
    assert_eq!(log(cx, |log| log.chosen.clone()), ["60"]);
    frames(cx, 60);
    click(cx, 100., 24.);
    for _ in 0..30 {
        keys(cx, "tab");
    }
    keys(cx, "enter");
    assert_eq!(log(cx, |log| log.chosen.last().cloned()).unwrap(), "29");
    // Far down, where only those rows are drawn.
    frames(cx, 60);
    click(cx, 100., 24.);
    keys(cx, "2 9 9 9");
    frames(cx, 60);
    click(cx, 100., 48. + 8. + 20.);
    assert_eq!(log(cx, |log| log.chosen.last().cloned()).unwrap(), "2999");
}

#[gpui::test]
fn it_is_read_out(cx: &mut TestAppContext) {
    let cx = stage(chips, cx);
    cx.simulate_accessibility_activation();
    click(cx, 288., 428.);
    let mut says = |keyed: &'static str, expected: &str| {
        keys(cx, keyed);
        frames(cx, 2);
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        assert!(tree.contains(expected), "{expected} is missing in {tree}");
    };
    says("a l enter", "Added filter al");
    says(
        "backspace",
        "al selected. Press Backspace again to remove it.",
    );
    says("backspace", "Removed filter al");
}
