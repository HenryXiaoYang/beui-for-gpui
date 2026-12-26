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
fn picking_reports_and_disabled_items_do_not(cx: &mut TestAppContext) {
    let cx = stage(
        || {
            BounceSidebar::new("sections")
                .item(BounceSidebarItem::new("a", "A"))
                .item(BounceSidebarItem::new("b", "B").disabled(true))
                .item(BounceSidebarItem::new("c", "C"))
                .on_change(|id, _, cx| log(cx, id))
                .w(px(200.))
                .into_any_element()
        },
        cx,
    );
    for y in [102., 60., 18.] {
        press(cx, 100., y);
        release(cx, 100., y);
    }
    assert_eq!(lines(cx), "c a");
    key(cx, "tab");
    key(cx, "enter");
    assert_eq!(lines(cx), "c", "Tab skips what is disabled");
}

#[gpui::test]
fn no_items_and_unknown_values_are_fine(cx: &mut TestAppContext) {
    let cx = stage(
        || {
            div()
                .child(BounceSidebar::new("empty"))
                .child(
                    BounceSidebar::new("lost")
                        .item(BounceSidebarItem::new("a", "word ".repeat(40)))
                        .value("nowhere")
                        .w(px(120.)),
                )
                .into_any_element()
        },
        cx,
    );
    frames(cx, 3);
}

#[test]
fn the_dot_bulges_left_both_ways_and_no_further_than_twenty() {
    let start = Hop::still("a".into(), 15.);
    for (to, bulge) in [(57., -5.46), (183., -20.), (-27., -5.46)] {
        let hop = start.next("b".into(), to);
        assert_eq!(hop.point(0.), [0., 15.]);
        assert_eq!(hop.point(1.), [0., to]);
        let [x, y] = hop.point(0.5);
        assert!((x - bulge).abs() < 0.01, "{x} on the way to {to}");
        assert!((y - (15. + to) / 2.).abs() < 1e-3);
    }
}

#[test]
fn an_interrupted_hop_goes_on_from_where_the_dot_is() {
    let mut hop = Hop::still("a".into(), 0.).next("b".into(), 42.);
    hop.at = hop.point(0.5);
    let back = hop.next("a".into(), 0.);
    assert_eq!(back.point(0.), hop.at);
    assert_eq!(back.point(1.), [0., 0.]);
}

struct Growing(Vec<&'static str>);

impl Render for Growing {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let items = self.0.iter().map(|&id| BounceSidebarItem::new(id, id));
        BounceSidebar::new("sections")
            .items(items)
            .on_change(|id, _, cx| log(cx, id))
            .w(px(200.))
    }
}

#[gpui::test]
fn items_may_come_and_go(cx: &mut TestAppContext) {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Log::default());
    });
    let (stage, cx) = cx.add_window_view(|_, _| Growing(vec!["a", "b"]));
    frames(cx, 2);
    press(cx, 100., 60.);
    release(cx, 100., 60.);
    // Halfway through a hop.
    for items in [vec!["c", "a", "b"], vec!["c", "a"], vec![], vec!["d"]] {
        stage.update(cx, |stage, cx| {
            stage.0 = items;
            cx.notify();
        });
        frames(cx, 3);
    }
    frames(cx, 90);
    cx.executor().advance_clock(Duration::from_millis(16));
    let waiting = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!((waiting, lines(cx).as_str()), (0, "b"));
}

#[gpui::test]
fn a_screen_reader_knows_the_current_page(cx: &mut TestAppContext) {
    let tree = crate::aria::testing::read(cx, || {
        BounceSidebar::new("nav")
            .default_value("home")
            .item(BounceSidebarItem::new("home", "Home"))
            .item(BounceSidebarItem::new("team", "Team").disabled(true))
    });
    assert!(tree.contains(r#"Button "Home" current page"#), "{tree}");
    assert!(tree.contains(r#"Button "Team" disabled"#), "{tree}");
}
