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

fn click(cx: &mut VisualTestContext, x: f32, y: f32) {
    press(cx, x, y);
    release(cx, x, y);
}

/// Whether nothing asks for another frame any more.
fn at_rest(cx: &mut VisualTestContext) -> bool {
    cx.executor().advance_clock(Duration::from_millis(16));
    cx.update(|window, cx| window.simulate_next_frame(cx)) == 0
}

fn bar(id: &'static str, ids: &[&'static str]) -> ExpandableTabs {
    ids.iter()
        .fold(ExpandableTabs::new(id), |bar, &id| {
            bar.item(
                ExpandableTabsItem::new(id, id)
                    .icon(lucide::INBOX.size_4())
                    .content(|_, _| div().w(px(300.)).h(px(100.))),
            )
        })
        .on_change(|id, _, cx| log(cx, id.map_or("none", |id| id)))
}

#[gpui::test]
fn a_panel_closes_like_a_menu(cx: &mut TestAppContext) {
    let cx = stage(|| bar("bar", &["a", "b", "c"]).into_any_element(), cx);
    // Closed, the tabs are 36 pixels apart.
    let tab = |nth: f32| 9. + nth * 36. + 16.;
    click(cx, tab(0.), 27.);
    frames(cx, 90);
    assert!(at_rest(cx));
    // Open, the bar is below the panel.
    press(cx, 100., 50.);
    release(cx, 100., 50.);
    assert_eq!(lines(cx), "a", "a press in the panel");
    click(cx, 25., 145.);
    assert_eq!(lines(cx), "none", "a press on the open tab");
    // At once, while it is still closing.
    click(cx, 25., 145.);
    click(cx, 700., 400.);
    assert_eq!(lines(cx), "a none", "a press outside");
    key(cx, "tab");
    key(cx, "enter");
    key(cx, "escape");
    frames(cx, 90);
    key(cx, "escape");
    assert_eq!(lines(cx), "a none", "nothing is left to close");
    // The tab that opened it still has the focus.
    key(cx, "space");
    assert_eq!(lines(cx), "a");
}

#[gpui::test]
fn odd_bars_are_fine(cx: &mut TestAppContext) {
    let cx = stage(
        || {
            div()
                .child(ExpandableTabs::new("none"))
                .child(bar("gone", &["a"]).value(Some("gone")))
                .child(bar("open", &["a", "b"]).value(Some("b")))
                .into_any_element()
        },
        cx,
    );
    frames(cx, 90);
    assert!(at_rest(cx));
}

#[test]
fn the_shell_fits_the_bar_and_the_largest_panel() {
    let closed = closed_size(5);
    assert_eq!(closed, [194., 54.]);
    assert_eq!(closed_size(0), [18., 54.]);
    assert_eq!(open_size([], closed), closed);
    assert_eq!(
        open_size([[274., 168.], [100., 200.]], closed),
        [292., 266.]
    );
    assert_eq!(open_size([[50., 10.]], closed)[0], 194.);
}
