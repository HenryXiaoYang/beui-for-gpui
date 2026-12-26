use super::*;
use gpui::{Context, FocusHandle, Global, Modifiers, Render, TestAppContext, VisualTestContext};

struct Stage(fn(&mut App) -> AnyElement);

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let page = div().size_full().child((self.0)(cx));
        crate::interaction::browser_focus(page, window, cx)
    }
}

#[derive(Default)]
struct Log {
    lines: Vec<String>,
    /// What the first tooltip is told.
    disabled: bool,
    gone: bool,
    focus: Vec<FocusHandle>,
}

impl Global for Log {}

/// Three buttons of 60 by 30, 10 apart, 100 down. Their tooltips are called a, b and c.
fn toolbar(cx: &mut App) -> AnyElement {
    let (disabled, gone, focus) = {
        let log = cx.global::<Log>();
        (log.disabled, log.gone, log.focus.clone())
    };
    let button = |nth: usize| {
        let name = ["a", "b", "c"][nth];
        let button = div()
            .id(name)
            .w(px(60.))
            .h(px(30.))
            .track_focus(&focus[nth]);
        Tooltip::new(name)
            .content(
                div()
                    .debug_selector(move || name.into())
                    .w(px(100.))
                    .h(px(20.)),
            )
            .disabled(disabled && nth == 0)
            .on_open_change(move |open, _, cx| {
                let line = format!("{name}{}", if open { "+" } else { "-" });
                cx.global_mut::<Log>().lines.push(line);
            })
            .child(button)
    };
    let skip = usize::from(gone);
    div()
        .flex()
        .gap(px(10.))
        .pt(px(100.))
        .pl(px(100.))
        .children((skip..3).map(button))
        .into_any_element()
}

fn stage(cx: &mut TestAppContext) -> &mut VisualTestContext {
    stage_of(toolbar, cx)
}

fn stage_of(page: fn(&mut App) -> AnyElement, cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        let focus = (0..3).map(|_| cx.focus_handle().tab_stop(true)).collect();
        cx.set_global(Log {
            focus,
            ..Log::default()
        });
    });
    let (_, cx) = cx.add_window_view(|_, _| Stage(page));
    cx.simulate_resize(size(px(640.), px(480.)));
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

fn move_to(cx: &mut VisualTestContext, x: f32, y: f32) {
    cx.simulate_mouse_move(point(px(x), px(y)), None, Modifiers::default());
    frames(cx, 1);
}

fn press(cx: &mut VisualTestContext, x: f32, y: f32) {
    cx.simulate_click(point(px(x), px(y)), Modifiers::default());
    frames(cx, 1);
}

fn change(cx: &mut VisualTestContext, change: fn(&mut Log)) {
    cx.update(|_, cx| {
        change(cx.global_mut::<Log>());
        cx.refresh_windows();
    });
    frames(cx, 1);
}

fn lines(cx: &mut VisualTestContext) -> String {
    cx.update(|_, cx| std::mem::take(&mut cx.global_mut::<Log>().lines).join(" "))
}

#[gpui::test]
fn it_waits_for_a_pointer_that_rests(cx: &mut TestAppContext) {
    let cx = stage(cx);
    move_to(cx, 130., 115.);
    frames(cx, 4);
    move_to(cx, 130., 300.);
    frames(cx, 10);
    assert_eq!(lines(cx), "", "it only crossed");
    move_to(cx, 130., 115.);
    frames(cx, 9);
    assert_eq!(lines(cx), "a+");
    // Its neighbour shows at once, and only one does.
    move_to(cx, 200., 115.);
    assert_eq!(lines(cx), "a- b+");
    // The first move away might be on its way to the tooltip.
    move_to(cx, 200., 300.);
    move_to(cx, 200., 310.);
    assert_eq!(lines(cx), "b-");
}

#[gpui::test]
fn it_stays_while_the_pointer_goes_onto_it(cx: &mut TestAppContext) {
    let cx = stage(cx);
    move_to(cx, 130., 115.);
    frames(cx, 20);
    let tip = cx.debug_bounds("a").expect("drawn").center();
    move_to(cx, 130., 97.);
    move_to(cx, tip.x.into(), tip.y.into());
    frames(cx, 20);
    press(cx, tip.x.into(), tip.y.into());
    assert_eq!(lines(cx), "a+");
    move_to(cx, 400., 300.);
    move_to(cx, 400., 310.);
    assert_eq!(lines(cx), "a-");
}

#[gpui::test]
fn a_press_puts_it_away_until_the_pointer_comes_back(cx: &mut TestAppContext) {
    let cx = stage(cx);
    move_to(cx, 130., 115.);
    frames(cx, 10);
    press(cx, 130., 115.);
    move_to(cx, 132., 115.);
    frames(cx, 40);
    assert_eq!(lines(cx), "a+ a-");
    move_to(cx, 130., 300.);
    move_to(cx, 130., 115.);
    frames(cx, 10);
    assert_eq!(lines(cx), "a+");
}

#[gpui::test]
fn the_keyboard_shows_it_and_escape_hides_it(cx: &mut TestAppContext) {
    let cx = stage(cx);
    cx.simulate_keystrokes("tab");
    frames(cx, 2);
    assert_eq!(lines(cx), "a+");
    cx.simulate_keystrokes("tab");
    frames(cx, 2);
    assert_eq!(lines(cx), "a- b+");
    cx.simulate_keystrokes("escape");
    frames(cx, 2);
    assert_eq!(lines(cx), "b-");
    // Focus by a press shows nothing.
    press(cx, 270., 115.);
    move_to(cx, 270., 300.);
    frames(cx, 40);
    assert_eq!(lines(cx), "");
}

#[gpui::test]
fn switching_windows_hides_it_and_shows_nothing(cx: &mut TestAppContext) {
    let cx = stage(cx);
    cx.simulate_keystrokes("tab");
    frames(cx, 2);
    cx.deactivate_window();
    frames(cx, 2);
    assert_eq!(lines(cx), "a+ a-");
    cx.update(|window, _| window.activate_window());
    frames(cx, 20);
    assert_eq!(lines(cx), "");
    cx.simulate_keystrokes("tab shift-tab");
    frames(cx, 2);
    assert_eq!(lines(cx), "b+ b- a+");
}

#[gpui::test]
fn one_that_is_disabled_or_gone_shows_no_more(cx: &mut TestAppContext) {
    let cx = stage(cx);
    move_to(cx, 130., 115.);
    frames(cx, 20);
    change(cx, |log| log.disabled = true);
    frames(cx, 20);
    assert_eq!(lines(cx), "a+ a-");
    assert!(cx.debug_bounds("a").is_none());
    move_to(cx, 200., 115.);
    frames(cx, 20);
    // The pointer is on b, which moves away from it as a goes.
    change(cx, |log| log.gone = true);
    frames(cx, 20);
    assert_eq!(lines(cx), "b+ b- c+");
}

/// A dialog with a button that listens for Escape and has a tooltip.
fn dialog(cx: &mut App) -> AnyElement {
    let log = |line: &str, cx: &mut App| cx.global_mut::<Log>().lines.push(line.into());
    let button = div()
        .id("button")
        .size(px(60.))
        .track_focus(&cx.global::<Log>().focus[0])
        .on_key_down(move |event, _, cx| log(&event.keystroke.key, cx));
    let button = Tooltip::new("tip").label("Tip").child(button);
    overlay("dialog", div().absolute().top(px(100.)).child(button))
        .on_dismiss(move |_, _, cx| log("dismissed", cx))
        .into_any_element()
}

#[gpui::test]
fn escape_reaches_the_focus_but_no_layer_below(cx: &mut TestAppContext) {
    let cx = stage_of(dialog, cx);
    cx.simulate_keystrokes("tab");
    frames(cx, 2);
    lines(cx);
    for heard in ["escape", "dismissed"] {
        cx.simulate_keystrokes("escape");
        frames(cx, 2);
        assert_eq!(lines(cx), heard);
    }
}
