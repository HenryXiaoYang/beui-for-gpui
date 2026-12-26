use super::*;
use gpui::{Context, Modifiers, Render, TestAppContext, VisualTestContext};
use std::time::Duration;

#[test]
fn arrow_keys_stop_at_the_edges() {
    assert_eq!(step("right", 0, 5), Some(1));
    assert_eq!(step("down", 1, 5), Some(4));
    assert_eq!(step("down", 2, 5), Some(2));
    assert_eq!(step("up", 2, 5), Some(2));
    assert_eq!(step("left", 3, 5), Some(2));
    assert_eq!(step("end", 0, 5), Some(4));
    assert_eq!(step("home", 4, 5), Some(0));
    assert_eq!(step("a", 4, 5), None);
    assert_eq!(step("right", 0, 0), None);
}

#[test]
fn it_opens_around_the_middle_until_it_is_too_high() {
    assert_eq!(opened(420., 240.), [-138., -98., 420., 240., 24.]);
    assert_eq!(opened(420., 337.)[1], -128.);
}

#[derive(Default)]
struct Log(Vec<SharedString>);

impl gpui::Global for Log {}

struct Page(usize);

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let items = (0..self.0).map(|i| BloomItem::new(format!("Item {i}"), lucide::PLUS));
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                BloomMenu::new("menu")
                    .items(items)
                    .on_select(|label, _, cx| cx.global_mut::<Log>().0.push(label.clone())),
            )
    }
}

fn show(cx: &mut TestAppContext, items: usize) -> (&mut VisualTestContext, gpui::Point<Pixels>) {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Log::default());
    });
    let (_, cx) = cx.add_window_view(|_, _| Page(items));
    wait(cx, 2);
    let view = cx.update(|window, _| window.viewport_size());
    (cx, point(view.width / 2., view.height / 2.))
}

fn wait(cx: &mut VisualTestContext, frames: usize) {
    for _ in 0..frames {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn keys(cx: &mut VisualTestContext, keys: &'static str) {
    for key in keys.split(' ') {
        cx.simulate_keystrokes(key);
        let keystroke = gpui::Keystroke::parse(key).unwrap();
        cx.simulate_event(gpui::KeyUpEvent { keystroke });
        wait(cx, 2);
    }
}

fn picked(cx: &mut VisualTestContext) -> Vec<SharedString> {
    cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Log>().0))
}

#[gpui::test]
fn it_opens_and_picks_by_pointer(cx: &mut TestAppContext) {
    let (cx, middle) = show(cx, 6);
    cx.simulate_click(middle, Modifiers::default());
    wait(cx, 80);
    // The middle column, in the first row, which is above the middle of the menu.
    cx.simulate_click(middle, Modifiers::default());
    assert_eq!(picked(cx), ["Item 1"]);
    // While it closes there is nothing to pick.
    wait(cx, 3);
    cx.simulate_click(middle - point(px(120.), px(0.)), Modifiers::default());
    assert!(picked(cx).is_empty());
}

#[gpui::test]
fn it_works_by_keyboard(cx: &mut TestAppContext) {
    let (cx, middle) = show(cx, 6);
    cx.simulate_click(middle, Modifiers::default());
    wait(cx, 2);
    keys(cx, "right down enter");
    assert_eq!(picked(cx), ["Item 4"]);
    // The trigger has focus again, also halfway through closing.
    keys(cx, "down end enter");
    assert_eq!(picked(cx), ["Item 5"]);
    keys(cx, "enter escape enter home enter");
    assert_eq!(picked(cx), ["Item 0"]);
}

#[gpui::test]
fn it_holds_with_no_items_and_with_many(cx: &mut TestAppContext) {
    let (cx, middle) = show(cx, 0);
    cx.simulate_click(middle, Modifiers::default());
    wait(cx, 80);
    keys(cx, "down escape");
    let (cx, middle) = show(cx, 100);
    cx.simulate_click(middle, Modifiers::default());
    wait(cx, 80);
    keys(cx, "end enter");
    assert_eq!(picked(cx), ["Item 99"]);
}

#[gpui::test]
fn items_may_go_while_it_is_open(cx: &mut TestAppContext) {
    let (cx, _) = show(cx, 6);
    cx.update(|window, cx| window.focus_next(cx));
    keys(cx, "enter end");
    let page = cx.update(|window, _| window.root::<Page>().flatten().unwrap());
    let set = |cx: &mut VisualTestContext, count| {
        page.update(cx, |page, cx| {
            page.0 = count;
            cx.notify();
        });
        wait(cx, 3);
    };
    set(cx, 3);
    keys(cx, "right enter");
    assert_eq!(picked(cx), ["Item 1"]);
    keys(cx, "enter");
    set(cx, 0);
    keys(cx, "escape");
    set(cx, 2);
    keys(cx, "enter right enter");
    assert_eq!(picked(cx), ["Item 1"], "Escape gave focus to the button");
}

#[gpui::test]
fn a_press_beside_it_leaves_the_focus_with_the_button(cx: &mut TestAppContext) {
    let (cx, middle) = show(cx, 6);
    cx.simulate_click(middle, Modifiers::default());
    wait(cx, 80);
    cx.simulate_click(point(px(2.), px(2.)), Modifiers::default());
    wait(cx, 80);
    keys(cx, "enter enter");
    assert_eq!(picked(cx), ["Item 0"]);
}
