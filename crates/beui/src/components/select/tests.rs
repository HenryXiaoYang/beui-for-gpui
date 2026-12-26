use super::*;
use gpui::{
    Context, FocusHandle, Global, KeyUpEvent, Keystroke, Modifiers, MouseButton, Render,
    TestAppContext, VisualTestContext,
};
use std::time::Duration;

type Draw = fn(&mut App) -> AnyElement;

struct Stage(Draw);

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let select = (self.0)(cx);
        // Focus goes on to this from the select.
        let next = window.use_keyed_state("next", cx, |_, cx| cx.focus_handle().tab_stop(true));
        let next = next.read(cx).clone();
        cx.global_mut::<Log>().next = Some(next.clone());
        let page = div()
            .size_full()
            .child(div().w(px(200.)).child(select))
            .child(div().track_focus(&next).size(px(10.)));
        crate::interaction::browser_focus(page, window, cx)
    }
}

#[derive(Default)]
struct Log {
    lines: Vec<String>,
    value: SharedString,
    next: Option<FocusHandle>,
}

impl Global for Log {}

fn log(cx: &mut App, line: &str) {
    cx.global_mut::<Log>().lines.push(line.into());
    cx.refresh_windows();
}

fn stage(draw: Draw, cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| {
        if !cx.has_global::<Log>() {
            crate::init(cx);
        }
        cx.set_global(Log::default());
    });
    let (_, cx) = cx.add_window_view(move |_, _| Stage(draw));
    cx.simulate_resize(size(px(640.), px(480.)));
    frames(cx, 1);
    cx
}

fn frames(cx: &mut VisualTestContext, count: usize) {
    for _ in 0..count {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn click(cx: &mut VisualTestContext, x: f32, y: f32) {
    let at = point(px(x), px(y));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    frames(cx, 1);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    frames(cx, 1);
}

fn keys(cx: &mut VisualTestContext, keys: &'static str) {
    for key in keys.split(' ') {
        cx.simulate_keystrokes(key);
        let keystroke = Keystroke::parse(key).expect("a key");
        cx.simulate_event(KeyUpEvent { keystroke });
        frames(cx, 1);
    }
}

/// What happened since the last call.
fn lines(cx: &mut VisualTestContext) -> String {
    cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Log>().lines).join(" "))
}

fn next_focused(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| {
        let next = cx.global::<Log>().next.clone();
        next.is_some_and(|next| next.is_focused(window))
    })
}

fn picked(value: &SharedString, _: &mut Window, cx: &mut App) {
    log(cx, value);
}

fn fruit() -> [SelectItem; 4] {
    [
        SelectItem::new("apple"),
        SelectItem::new("banana").disabled(true),
        SelectItem::new("cherry").label("Sour cherry"),
        SelectItem::new("date"),
    ]
}

/// The button is 40px high, and its options are 32px high from 57 on.
fn select() -> Select {
    Select::new("select")
        .items(fruit())
        .on_change(picked)
        .on_open_change(|open, _, cx| log(cx, if open { "open" } else { "close" }))
}

/// Its options are 32px high from 50 on.
fn morph() -> MorphSelect {
    MorphSelect::new("select").items(fruit()).on_change(picked)
}

#[gpui::test]
fn the_pointer_opens_and_picks(cx: &mut TestAppContext) {
    let cx = stage(|_| select().into_any_element(), cx);
    click(cx, 50., 20.);
    // The disabled option does nothing.
    click(cx, 50., 57. + 48.);
    assert_eq!(lines(cx), "open");
    click(cx, 50., 57. + 80.);
    assert_eq!(lines(cx), "cherry close");
    // What is leaving takes no clicks.
    click(cx, 50., 57. + 16.);
    assert_eq!(lines(cx), "");
    for _ in 0..5 {
        click(cx, 50., 20.);
    }
    assert_eq!(lines(cx), "open close open close open");
    click(cx, 600., 400.);
    assert_eq!(lines(cx), "close");
}

#[gpui::test]
fn a_screen_reader_hears_the_name_the_value_and_the_options(cx: &mut TestAppContext) {
    let cx = stage(|_| select().aria_label("Fruit").into_any_element(), cx);
    keys(cx, "tab enter");
    let tree = crate::aria::testing::tree(cx);
    for line in [
        r#"Button "Fruit" ="Select" opens listbox expanded"#,
        r#"ListBox "Fruit""#,
        r#"ListBoxOption "banana" disabled unselected"#,
    ] {
        assert!(tree.contains(line), "{line} is missing in {tree}");
    }
}

#[gpui::test]
fn the_keyboard_opens_moves_and_picks(cx: &mut TestAppContext) {
    let cx = stage(|_| select().into_any_element(), cx);
    keys(cx, "tab enter down enter");
    assert_eq!(lines(cx), "open cherry close");
    // It opens on the option that is chosen, and stops at the ends.
    keys(cx, "down down down space");
    assert_eq!(lines(cx), "open date close");
    keys(cx, "up home up enter");
    assert_eq!(lines(cx), "open apple close");
    // By its label, not its value.
    keys(cx, "enter s o enter");
    assert_eq!(lines(cx), "open cherry close");
    keys(cx, "space end escape enter enter");
    assert_eq!(lines(cx), "open close open cherry close");
    keys(cx, "enter tab");
    assert_eq!(lines(cx), "open close");
    assert!(next_focused(cx));
}

#[gpui::test]
fn a_controlled_value_waits_for_its_owner(cx: &mut TestAppContext) {
    let cx = stage(
        |cx| {
            let value = cx.global::<Log>().value.clone();
            select().value(Some(value)).into_any_element()
        },
        cx,
    );
    keys(cx, "tab enter end enter enter enter");
    assert_eq!(lines(cx), "open date close open apple close");
    cx.update(|_, cx| {
        cx.global_mut::<Log>().value = "cherry".into();
        cx.refresh_windows();
    });
    keys(cx, "enter enter");
    assert_eq!(lines(cx), "open cherry close");
}

#[gpui::test]
fn a_controlled_list_waits_for_its_owner(cx: &mut TestAppContext) {
    let cx = stage(|_| select().open(true).into_any_element(), cx);
    click(cx, 50., 57. + 16.);
    click(cx, 600., 400.);
    assert_eq!(lines(cx), "apple close close");
    let cx = stage(|_| select().open(false).into_any_element(), cx);
    keys(cx, "tab enter");
    assert_eq!(lines(cx), "open");
}

#[gpui::test]
fn it_takes_no_focus_when_it_starts_open(cx: &mut TestAppContext) {
    let cx = stage(|_| select().default_open(true).into_any_element(), cx);
    frames(cx, 30);
    keys(cx, "enter");
    assert_eq!(lines(cx), "");
    click(cx, 50., 57. + 16.);
    assert_eq!(lines(cx), "apple close");
}

#[gpui::test]
fn a_long_list_scrolls_to_the_chosen_option(cx: &mut TestAppContext) {
    fn long() -> Select {
        Select::new("select")
            .items((0..60).map(|i| SelectItem::new(i.to_string())))
            .default_value("30")
            .on_change(picked)
    }
    // Above a button 60px from the end of the window. In beUI the list has no room under the
    // button the first time it opens, and the option ends up at its top. Then it is in the middle.
    let cx = stage(|_| div().pt(px(420.)).child(long()).into_any_element(), cx);
    keys(cx, "tab enter");
    frames(cx, 2);
    click(cx, 50., 9. + 16.);
    assert_eq!(lines(cx), "30");
    keys(cx, "enter home escape enter");
    frames(cx, 2);
    click(cx, 50., (8. + 412.) / 2.);
    assert_eq!(lines(cx), "30");

    // Under the button there is room, 48px down.
    let cx = stage(|_| long().into_any_element(), cx);
    keys(cx, "tab enter");
    frames(cx, 2);
    click(cx, 50., (48. + 472.) / 2.);
    assert_eq!(lines(cx), "30");
    keys(cx, "enter end");
    frames(cx, 2);
    click(cx, 50., 472. - 9. - 16.);
    assert_eq!(lines(cx), "59");

    let cx = stage(|_| long().list_height(px(96.)).into_any_element(), cx);
    keys(cx, "tab enter");
    frames(cx, 2);
    click(cx, 50., 57. + 48.);
    assert_eq!(lines(cx), "30");
}

#[gpui::test]
fn it_opens_above_when_there_is_more_room(cx: &mut TestAppContext) {
    let cx = stage(
        |_| div().pt(px(400.)).child(select()).into_any_element(),
        cx,
    );
    click(cx, 50., 420.);
    frames(cx, 30);
    // The last option ends 9px above the panel's end, which is 8px above the button.
    click(cx, 50., 400. - 17. - 16.);
    assert_eq!(lines(cx), "open date close");
}

#[gpui::test]
fn nothing_to_choose_from(cx: &mut TestAppContext) {
    let cx = stage(|_| Select::new("select").into_any_element(), cx);
    keys(cx, "tab enter down end x enter escape");
    let cx = stage(|_| MorphSelect::new("select").into_any_element(), cx);
    keys(cx, "tab enter down end x enter escape");
    let cx = stage(|_| select().disabled(true).into_any_element(), cx);
    click(cx, 50., 20.);
    keys(cx, "tab enter");
    assert_eq!(lines(cx), "");
    assert!(next_focused(cx));
}

#[gpui::test]
fn the_morphing_one_opens_and_picks(cx: &mut TestAppContext) {
    let cx = stage(|_| morph().into_any_element(), cx);
    click(cx, 50., 20.);
    frames(cx, 60);
    click(cx, 50., 50. + 80.);
    assert_eq!(lines(cx), "cherry");
    frames(cx, 60);
    // Its button is where the row at the top of the panel was.
    click(cx, 50., 20.);
    frames(cx, 60);
    click(cx, 50., 20.);
    frames(cx, 60);
    click(cx, 50., 50. + 16.);
    assert_eq!(lines(cx), "");
    for _ in 0..5 {
        click(cx, 50., 20.);
    }
    frames(cx, 60);
    click(cx, 50., 50. + 16.);
    assert_eq!(lines(cx), "apple");
}

#[gpui::test]
fn the_keyboard_uses_the_morphing_one(cx: &mut TestAppContext) {
    let cx = stage(|_| morph().into_any_element(), cx);
    keys(cx, "tab enter down enter");
    assert_eq!(lines(cx), "cherry");
    keys(cx, "down d enter up tab");
    assert_eq!(lines(cx), "date");
    assert!(!next_focused(cx));
    keys(cx, "space home escape tab");
    assert_eq!(lines(cx), "");
    assert!(next_focused(cx));
}

#[test]
fn the_edges_go_flat_and_round_off_as_they_part() {
    assert_eq!(near_radii(0.), (20., 0.));
    assert_eq!(near_radii(0.1), (10., 0.));
    assert_eq!(near_radii(0.3), (0., 0.));
    assert_eq!(near_radii(0.7).1.round(), 8.);
    assert_eq!(near_radii(1.1), (20., 16.));
}
