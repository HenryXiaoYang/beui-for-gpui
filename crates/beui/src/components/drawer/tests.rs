use super::*;
use gpui::{
    Context, Div, Global, Modifiers, MouseButton, Render, Stateful, TestAppContext,
    VisualTestContext,
};
use std::time::Duration;

type Draw = fn(&mut Window, &mut App) -> AnyElement;

struct Stage(Draw);

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = (self.0)(window, cx);
        crate::interaction::browser_focus(div().size_full().child(page), window, cx)
    }
}

/// What happened, and what the page shows.
#[derive(Default)]
struct Log {
    open: bool,
    nested: bool,
    dismissible: bool,
    clicks: usize,
    clicks_behind: usize,
    closes: usize,
    handles: Vec<gpui::FocusHandle>,
}

impl Global for Log {}

fn stage(draw: Draw, cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        let handles = (0..4).map(|_| cx.focus_handle()).collect();
        cx.set_global(Log {
            dismissible: true,
            handles,
            ..Log::default()
        });
    });
    let (_, cx) = cx.add_window_view(move |_, _| Stage(draw));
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
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    frames(cx, 1);
}

fn focused(cx: &mut VisualTestContext) -> Option<usize> {
    cx.update(|window, cx| {
        let handles = &cx.global::<Log>().handles;
        handles.iter().position(|handle| handle.is_focused(window))
    })
}

fn stop(nth: usize, cx: &App) -> Stateful<Div> {
    let handle = cx.global::<Log>().handles[nth].clone().tab_stop(true);
    div().id(("stop", nth)).size(px(40.)).track_focus(&handle)
}

fn change(cx: &mut App, change: impl FnOnce(&mut Log)) {
    change(cx.global_mut::<Log>());
    cx.refresh_windows();
}

/// Stop 0 opens the drawer. It holds stops 1 and 2, and covers stop 3.
fn page(_: &mut Window, cx: &mut App) -> AnyElement {
    let log = cx.global::<Log>();
    div()
        .child(stop(0, cx).on_click(|_, _, cx| change(cx, |log| log.open = true)))
        .child(
            stop(3, cx)
                .absolute()
                .top_0()
                .right(px(270.))
                .on_click(|_, _, cx| change(cx, |log| log.clicks_behind += 1)),
        )
        .child(
            Drawer::new("drawer")
                .open(log.open)
                .dismissible(log.dismissible)
                .on_open_change(|open, _, cx| {
                    change(cx, |log| {
                        log.open = open;
                        log.closes += 1;
                    })
                })
                .child(stop(1, cx).on_click(|_, _, cx| {
                    change(cx, |log| {
                        log.clicks += 1;
                        log.open = false;
                    })
                }))
                .child(stop(2, cx)),
        )
        .into_any_element()
}

fn empty(_: &mut Window, cx: &mut App) -> AnyElement {
    div()
        .child(stop(0, cx).on_click(|_, _, cx| change(cx, |log| log.open = true)))
        .child(Drawer::new("drawer").open(cx.global::<Log>().open))
        .into_any_element()
}

#[gpui::test]
fn focus_goes_in_round_and_back(cx: &mut TestAppContext) {
    let cx = stage(page, cx);
    click(cx, 20., 20.);
    frames(cx, 2);
    assert_eq!(focused(cx), Some(1), "the first stop in the panel");
    let mut seen = Vec::new();
    for key in ["tab", "tab", "shift-tab", "shift-tab"] {
        cx.simulate_keystrokes(key);
        seen.push(focused(cx));
    }
    assert_eq!(seen, [2, 1, 2, 1].map(Some));
    cx.update(|window, cx| window.blur(cx));
    frames(cx, 2);
    assert_eq!(focused(cx), Some(1), "taken back when nothing has it");
    cx.simulate_keystrokes("escape");
    frames(cx, 1);
    assert_eq!(
        focused(cx),
        Some(0),
        "back while the panel still slides out"
    );
    // Reopened halfway out.
    click(cx, 20., 20.);
    frames(cx, 2);
    assert_eq!(focused(cx), Some(1));
    cx.simulate_keystrokes("escape");
    frames(cx, 40);
    assert_eq!(focused(cx), Some(0));
}

#[gpui::test]
fn an_empty_panel_keeps_focus(cx: &mut TestAppContext) {
    let cx = stage(empty, cx);
    click(cx, 20., 20.);
    frames(cx, 2);
    for key in ["tab", "shift-tab"] {
        cx.simulate_keystrokes(key);
        assert_eq!(focused(cx), None, "{key} left the panel");
    }
}

#[gpui::test]
fn dismissal(cx: &mut TestAppContext) {
    let cx = stage(page, cx);
    let view = cx.update(|window, _| window.viewport_size());
    let (width, height) = (f32::from(view.width), f32::from(view.height));
    let open = |cx: &mut VisualTestContext| cx.update(|_, cx| cx.global::<Log>().open);
    click(cx, 20., 20.);
    frames(cx, 40);
    click(cx, width - 20., height - 20.);
    assert!(open(cx), "a click on the panel closed it");
    click(cx, 100., height - 20.);
    assert!(!open(cx), "a click on the scrim did not close it");
    frames(cx, 40);

    cx.update(|_, cx| change(cx, |log| (log.dismissible, log.open) = (false, true)));
    frames(cx, 40);
    click(cx, 100., height - 20.);
    cx.simulate_keystrokes("escape");
    assert!(open(cx));
    // The scrim still covers the page.
    cx.update(|_, cx| change(cx, |log| log.closes = 0));
    click(cx, 20., 20.);
    assert_eq!(cx.update(|_, cx| cx.global::<Log>().closes), 0);
}

#[gpui::test]
fn a_leaving_panel_lets_clicks_through(cx: &mut TestAppContext) {
    let cx = stage(page, cx);
    let width = cx.update(|window, _| f32::from(window.viewport_size().width));
    click(cx, 20., 20.);
    frames(cx, 40);
    for _ in 0..3 {
        click(cx, width - 290., 20.);
    }
    let clicks = cx.update(|_, cx| {
        let log = cx.global::<Log>();
        (log.clicks, log.clicks_behind)
    });
    assert_eq!(clicks, (1, 2));
    // Nor does it hold on to the page or to Escape.
    click(cx, 20., 20.);
    assert!(cx.update(|_, cx| cx.global::<Log>().open));
}

fn nested(_: &mut Window, cx: &mut App) -> AnyElement {
    let log = cx.global::<Log>();
    Drawer::new("drawer")
        .open(log.open)
        .on_open_change(|open, _, cx| change(cx, |log| log.open = open))
        .child(stop(1, cx))
        .when(log.nested, |this| {
            this.child(
                overlay("menu", stop(2, cx))
                    .on_dismiss(|_, _, cx| change(cx, |log| log.nested = false)),
            )
        })
        .into_any_element()
}

#[gpui::test]
fn escape_closes_the_top_layer_first(cx: &mut TestAppContext) {
    let cx = stage(nested, cx);
    cx.update(|_, cx| change(cx, |log| log.open = true));
    frames(cx, 40);
    cx.update(|_, cx| change(cx, |log| log.nested = true));
    frames(cx, 2);
    let state = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| (cx.global::<Log>().open, cx.global::<Log>().nested))
    };
    cx.simulate_keystrokes("escape");
    frames(cx, 1);
    assert_eq!(state(cx), (true, false));
    cx.simulate_keystrokes("escape");
    assert_eq!(state(cx), (false, false));
}

/// A popover that stop 0 is in, under a drawer with stop 1.
fn over_a_popover(window: &mut Window, cx: &mut App) -> AnyElement {
    let log = cx.global::<Log>();
    let (open, nested) = (log.open, log.nested);
    let bounds = bounds_tracker("popover", window, cx);
    div()
        .when(nested, |this| {
            let panel = div().relative().size(px(40.)).child(bounds.probe());
            this.child(
                overlay("popover", panel)
                    .panel(&bounds)
                    .on_dismiss(|_, _, cx| change(cx, |log| log.nested = false)),
            )
        })
        .child(
            Drawer::new("drawer")
                .open(open)
                .on_open_change(|open, _, cx| change(cx, |log| log.open = open))
                .child(stop(1, cx)),
        )
        .into_any_element()
}

#[gpui::test]
fn a_press_in_the_panel_is_not_outside_of_what_is_under_it(cx: &mut TestAppContext) {
    let cx = stage(over_a_popover, cx);
    cx.update(|_, cx| change(cx, |log| log.nested = true));
    frames(cx, 2);
    cx.update(|_, cx| change(cx, |log| log.open = true));
    frames(cx, 40);
    let width = cx.update(|window, _| f32::from(window.viewport_size().width));
    let state = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| (cx.global::<Log>().open, cx.global::<Log>().nested))
    };
    click(cx, width - 100., 100.);
    assert_eq!(state(cx), (true, true));
    // Pressing the scrim only closes the drawer when it is let go.
    let scrim = point(px(100.), px(100.));
    cx.simulate_mouse_move(scrim, None, Modifiers::default());
    cx.simulate_mouse_down(scrim, MouseButton::Left, Modifiers::default());
    assert_eq!(state(cx), (true, false));
    cx.simulate_mouse_up(scrim, MouseButton::Left, Modifiers::default());
    assert_eq!(state(cx), (false, false));
}

/// Keeps itself whether it is open. Stop 0 opens it, and stop 1 in it closes it.
fn on_its_own(_: &mut Window, cx: &mut App) -> AnyElement {
    let (trigger, close) = (stop(0, cx), stop(1, cx));
    Drawer::new("drawer")
        .on_open_change(|open, _, cx| change(cx, |log| log.open = open))
        .trigger(move |drawer, _, _| {
            let drawer = drawer.clone();
            trigger.on_click(move |_, window, cx| drawer.toggle(window, cx))
        })
        .content(move |drawer, _, _| {
            let drawer = drawer.clone();
            close.on_click(move |_, window, cx| drawer.close(window, cx))
        })
        .into_any_element()
}

#[gpui::test]
fn it_needs_no_state_in_the_app(cx: &mut TestAppContext) {
    let cx = stage(on_its_own, cx);
    let open = |cx: &mut VisualTestContext| cx.update(|_, cx| cx.global::<Log>().open);
    let view = cx.update(|window, _| window.viewport_size());
    for how in ["escape", "scrim", "content"] {
        click(cx, 20., 20.);
        frames(cx, 40);
        assert!(open(cx));
        assert_eq!(focused(cx), Some(1), "{how}");
        match how {
            "escape" => cx.simulate_keystrokes("escape"),
            "scrim" => click(cx, 20., 300.),
            _ => click(cx, f32::from(view.width) - 300., 20.),
        }
        frames(cx, 40);
        assert!(!open(cx), "{how}");
        assert_eq!(focused(cx), Some(0), "{how}");
    }
}

#[gpui::test]
fn it_can_start_open(cx: &mut TestAppContext) {
    let draw: Draw = |_, cx| {
        let drawer = Drawer::new("drawer").default_open(true);
        drawer.child(stop(1, cx)).into_any_element()
    };
    let cx = stage(draw, cx);
    frames(cx, 40);
    assert_eq!(focused(cx), Some(1));
    cx.simulate_keystrokes("escape");
    frames(cx, 40);
    assert_eq!(focused(cx), None);
}
