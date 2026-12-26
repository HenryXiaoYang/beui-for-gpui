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

/// Three tabs of 100 pixels, the second disabled, and a last one.
fn four() -> Tabs {
    ["a", "b", "c", "d"]
        .into_iter()
        .fold(Tabs::new("tabs"), |tabs, name| {
            tabs.tab(Tab::new(name, name).disabled(name == "b").w(px(100.)))
        })
        .list_style(|style| style.gap_0().p_0())
        .on_change(|value, _, cx| log(cx, value))
}

#[gpui::test]
fn keys_pick_and_skip_what_is_disabled(cx: &mut TestAppContext) {
    let cx = stage(|| four().default_value("b").into_any_element(), cx);
    click(cx, 150., 10.);
    assert_eq!(lines(cx), "", "disabled");
    // The selected tab can't have the focus, so the first one does.
    key(cx, "tab");
    for name in ["right", "right", "right", "left", "home", "end", "alt-left"] {
        key(cx, name);
    }
    assert_eq!(lines(cx), "c d a d a d");
    click(cx, 250., 10.);
    click(cx, 250., 10.);
    key(cx, "left");
    assert_eq!(lines(cx), "c c a");
    frames(cx, 120);
    assert!(at_rest(cx));
}

#[gpui::test]
fn an_app_that_keeps_the_value_decides(cx: &mut TestAppContext) {
    let cx = stage(|| four().value("a").into_any_element(), cx);
    click(cx, 350., 10.);
    key(cx, "left");
    // Focus went on to "c", but "a" stays selected and is where Tab goes.
    assert_eq!(lines(cx), "d c");
    key(cx, "tab");
    key(cx, "tab");
    key(cx, "right");
    assert_eq!(lines(cx), "c");
}

#[gpui::test]
fn odd_rows_are_fine(cx: &mut TestAppContext) {
    let cx = stage(
        || {
            let many = (0..500).fold(Tabs::new("many"), |tabs, at| {
                tabs.tab(Tab::new(at.to_string(), format!("Tab {at}")))
            });
            div()
                .w(px(300.))
                .child(Tabs::new("none"))
                .child(Tabs::new("unknown").value("x").tab(Tab::new("a", "")))
                .child(
                    Tabs::new("long")
                        .default_value("a")
                        .icons(TabsIcons::Selected)
                        .tab(Tab::new("a", "word ".repeat(200)).icon(|| lucide::BELL.size_3p5())),
                )
                .child(many.default_value("400").variant(TabsVariant::Underline))
                .into_any_element()
        },
        cx,
    );
    frames(cx, 120);
    assert!(at_rest(cx));
}

#[gpui::test]
fn a_screen_reader_knows_a_disabled_tab(cx: &mut TestAppContext) {
    let tree = crate::aria::testing::read(cx, || {
        Tabs::new("tabs")
            .default_value("a")
            .tab(Tab::new("a", "A"))
            .tab(Tab::new("b", "B").disabled(true))
    });
    assert!(tree.contains(r#"Tab "A" selected"#), "{tree}");
    assert!(tree.contains(r#"Tab "B" disabled unselected"#), "{tree}");
}
