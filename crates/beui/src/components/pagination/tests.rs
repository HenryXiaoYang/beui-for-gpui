use super::*;
use gpui::{
    Context, Global, KeyUpEvent, Keystroke, Modifiers, MouseButton, Render, TestAppContext,
    VisualTestContext,
};
use std::time::Duration;

struct Stage(fn() -> AnyElement);

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = div().size_full().flex().flex_col().items_start();
        crate::interaction::browser_focus(page.child((self.0)()), window, cx)
    }
}

#[derive(Default)]
struct Log(Vec<String>);

impl Global for Log {}

fn log(cx: &mut App, line: impl ToString) {
    cx.global_mut::<Log>().0.push(line.to_string());
}

/// What happened since the last call.
fn lines(cx: &mut VisualTestContext) -> String {
    cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Log>().0).join(" "))
}

fn stage(draw: fn() -> AnyElement, cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Log::default());
    });
    let (_, cx) = cx.add_window_view(move |_, _| Stage(draw));
    cx.simulate_resize(size(px(800.), px(480.)));
    cx.update(|window, _| window.activate_window());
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

fn press(cx: &mut VisualTestContext, x: f32, y: f32) {
    let at = point(px(x), px(y));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    frames(cx, 1);
}

fn release(cx: &mut VisualTestContext, x: f32, y: f32) {
    cx.simulate_mouse_up(point(px(x), px(y)), MouseButton::Left, Modifiers::default());
    frames(cx, 1);
}

fn key(cx: &mut VisualTestContext, key: &'static str) {
    cx.simulate_keystrokes(key);
    let keystroke = Keystroke::parse(key).expect("a key");
    cx.simulate_event(KeyUpEvent { keystroke });
    frames(cx, 1);
}

#[gpui::test]
fn pages_change_by_pointer_and_keyboard(cx: &mut TestAppContext) {
    let cx = stage(
        || {
            Pagination::new("pages", 20)
                .default_page(6)
                .on_page_change(|page, _, cx| log(cx, page))
                .into_any_element()
        },
        cx,
    );
    // 40 pixels each: previous, 1, ellipsis, 5, 6, 7, ellipsis, 20, next.
    let click = |cx: &mut VisualTestContext, nth: f32| {
        press(cx, nth * 40. + 18., 18.);
        release(cx, nth * 40. + 18., 18.);
    };
    click(cx, 4.);
    assert_eq!(lines(cx), "", "already there");
    click(cx, 5.);
    click(cx, 6.);
    // Rapidly, while everything is still moving.
    click(cx, 0.);
    click(cx, 0.);
    assert_eq!(lines(cx), "7 12 11 10");
    click(cx, 7.);
    assert_eq!(lines(cx), "20");
    frames(cx, 60);
    // From page 20, which has the focus, back to 19.
    key(cx, "shift-tab");
    key(cx, "enter");
    assert_eq!(lines(cx), "19");
    click(cx, 7.);
    click(cx, 8.);
    assert_eq!(lines(cx), "20", "there is no page after the last");
}

#[gpui::test]
fn odd_totals_are_fine(cx: &mut TestAppContext) {
    let cx = stage(
        || {
            div()
                .child(Pagination::new("none", 0))
                .child(Pagination::new("beyond", 3).page(9))
                .child(Pagination::new("many", 123_456).default_page(99_999))
                .into_any_element()
        },
        cx,
    );
    frames(cx, 3);
}

fn row(page: usize, total: usize, siblings: usize, boundaries: usize) -> String {
    let name = |item: Item| match item {
        Item::Page(page) => page.to_string(),
        Item::Back => "<".into(),
        Item::Forward => ">".into(),
    };
    let items = items(page, total, siblings, boundaries).into_iter();
    items.map(name).collect::<Vec<_>>().join(" ")
}

#[test]
fn gaps_become_ellipses_and_the_length_stays() {
    assert_eq!(row(1, 1, 1, 1), "1");
    assert_eq!(row(3, 7, 1, 1), "1 2 3 4 5 6 7");
    assert_eq!(row(1, 20, 1, 1), "1 2 3 4 5 > 20");
    assert_eq!(row(4, 20, 1, 1), "1 2 3 4 5 > 20");
    assert_eq!(row(5, 20, 1, 1), "1 < 4 5 6 > 20");
    assert_eq!(row(17, 20, 1, 1), "1 < 16 17 18 19 20");
    assert_eq!(row(10, 20, 2, 0), "< 8 9 10 11 12 >");
    for page in 1..=20 {
        assert_eq!(items(page, 20, 1, 1).len(), 7);
        assert!(items(page, 20, 1, 1).contains(&Item::Page(page)));
    }
}

#[gpui::test]
fn the_focus_goes_on_from_an_arrow_that_has_no_further_page(cx: &mut TestAppContext) {
    let cx = stage(
        || {
            Pagination::new("pages", 3)
                .default_page(2)
                .on_page_change(|page, _, cx| log(cx, page))
                .into_any_element()
        },
        cx,
    );
    key(cx, "shift-tab");
    key(cx, "enter");
    key(cx, "enter");
    assert_eq!(lines(cx), "3");
    key(cx, "shift-tab");
    key(cx, "shift-tab");
    key(cx, "enter");
    assert_eq!(lines(cx), "2");
    frames(cx, 120);
    cx.executor().advance_clock(Duration::from_millis(16));
    let waiting = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(waiting, 0, "at rest");
}

#[gpui::test]
fn a_screen_reader_hears_the_current_page(cx: &mut TestAppContext) {
    let tree = crate::aria::testing::read(cx, || Pagination::new("pages", 3));
    for line in [
        r#"Button "Previous page" disabled"#,
        r#"Button "Page 1" current page"#,
        "Button \"Page 2\"\n",
    ] {
        assert!(tree.contains(line), "{line} is missing in {tree}");
    }
}
