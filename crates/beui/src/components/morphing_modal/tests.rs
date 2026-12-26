use super::*;
use gpui::{
    Context, FocusHandle, Global, Modifiers, MouseButton, Render, Stateful, TestAppContext,
    VisualTestContext,
};
use std::time::Duration;

#[derive(Default)]
struct Log {
    view: Option<SharedString>,
    clicks: Vec<usize>,
    handles: Vec<FocusHandle>,
}

impl Global for Log {}

struct Stage;

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let modal = MorphingModal::new("modal", |view, _, cx| match view.as_ref() {
            "short" => stop(1, Some("tall"), cx).into_any_element(),
            _ => div()
                .child(stop(2, Some("short"), cx))
                .child(stop(3, None, cx))
                .into_any_element(),
        })
        .view_id(cx.global::<Log>().view.clone())
        .on_close(|_, cx| show(cx, None));
        let page = div()
            .size_full()
            // Under the panel.
            .child(stop(0, Some("short"), cx).absolute().inset_0().size_full())
            .child(modal);
        crate::interaction::browser_focus(page, window, cx)
    }
}

fn show(cx: &mut App, view: Option<&'static str>) {
    cx.global_mut::<Log>().view = view.map(Into::into);
    cx.refresh_windows();
}

/// A control, 40px high, that shows another view.
fn stop(nth: usize, to: Option<&'static str>, cx: &App) -> Stateful<gpui::Div> {
    let handle = cx.global::<Log>().handles[nth].clone().tab_stop(true);
    div()
        .id(("stop", nth))
        .h(px(40.))
        .track_focus(&handle)
        .on_click(move |_, _, cx| {
            cx.global_mut::<Log>().clicks.push(nth);
            show(cx, to);
        })
}

fn stage(cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        let handles = (0..4).map(|_| cx.focus_handle()).collect();
        cx.set_global(Log {
            handles,
            ..Log::default()
        });
    });
    let (_, cx) = cx.add_window_view(|_, _| Stage);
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

/// Clicks this far above the panel's first control, whose bottom is 53px above the window's.
fn click(cx: &mut VisualTestContext, above: f32) {
    let view = cx.update(|window, _| window.viewport_size());
    let at = point(view.width / 2., view.height - px(73. + above));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    frames(cx, 3);
}

fn focused(cx: &mut VisualTestContext) -> Option<usize> {
    cx.update(|window, cx| {
        let handles = &cx.global::<Log>().handles;
        handles.iter().position(|handle| handle.is_focused(window))
    })
}

fn clicks(cx: &mut VisualTestContext) -> Vec<usize> {
    cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Log>().clicks))
}

#[gpui::test]
fn focus_follows_the_view(cx: &mut TestAppContext) {
    let cx = stage(cx);
    click(cx, 0.);
    assert_eq!(focused(cx), Some(1));
    cx.simulate_keystrokes("enter");
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").expect("a key"),
    });
    frames(cx, 2);
    assert_eq!(focused(cx), Some(2), "while the old view still fades");
    let mut seen = Vec::new();
    for key in ["tab", "tab", "shift-tab"] {
        cx.simulate_keystrokes(key);
        seen.push(focused(cx));
    }
    assert_eq!(seen, [3, 2, 3].map(Some));
    cx.simulate_keystrokes("escape");
    frames(cx, 1);
    assert_eq!(focused(cx), Some(0));
}

#[gpui::test]
fn a_leaving_panel_lets_the_pointer_through(cx: &mut TestAppContext) {
    let cx = stage(cx);
    click(cx, 0.);
    frames(cx, 60);
    assert_eq!(clicks(cx), [0]);
    click(cx, 0.);
    assert_eq!(clicks(cx), [1], "the control in the panel");
    frames(cx, 60);
    click(cx, 400.);
    assert_eq!(cx.update(|_, cx| cx.global::<Log>().view.clone()), None);
    // Halfway out, the page is back.
    click(cx, 0.);
    assert_eq!(clicks(cx), [0]);
}

#[gpui::test]
fn views_can_change_faster_than_they_fade(cx: &mut TestAppContext) {
    let cx = stage(cx);
    cx.update(|_, cx| show(cx, Some("short")));
    frames(cx, 60);
    for view in ["tall", "short", "tall", "tall", "short"] {
        cx.update(|_, cx| show(cx, Some(view)));
        frames(cx, 1);
    }
    frames(cx, 60);
    click(cx, 0.);
    assert_eq!(
        clicks(cx),
        [1],
        "after changing views faster than they fade"
    );
}
