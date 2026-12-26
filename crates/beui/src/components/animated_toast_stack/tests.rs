use super::*;
use gpui::{Context, Modifiers, Render, TestAppContext, VisualTestContext};

struct Page;

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(Toaster::new("toaster").sound())
    }
}

/// A window with a toaster, and the middle of the pill nearest its bottom edge.
fn open(cx: &mut TestAppContext) -> (&mut VisualTestContext, gpui::Point<Pixels>) {
    cx.update(crate::init);
    let (_, cx) = cx.add_window_view(|_, _| Page);
    cx.update(|window, _| window.activate_window());
    let view = cx.update(|window, _| window.viewport_size());
    (cx, point(view.width / 2., view.height - px(24. + 18.)))
}

fn wait(cx: &mut VisualTestContext, seconds: f32) {
    for _ in 0..(seconds / 0.016).ceil() as usize {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn show(cx: &mut VisualTestContext, toast: Toast) -> ToastId {
    let id = cx.update(|_, cx| toast.show(cx));
    wait(cx, 0.4);
    id
}

fn count(cx: &mut VisualTestContext) -> usize {
    cx.update(|_, cx| Toast::all(cx).len())
}

fn point_at(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    cx.simulate_mouse_move(at, None, Modifiers::default());
}

fn swipe(cx: &mut VisualTestContext, from: gpui::Point<Pixels>, by: gpui::Point<Pixels>) {
    let none = Modifiers::default();
    point_at(cx, from);
    cx.simulate_mouse_down(from, MouseButton::Left, none);
    for i in 1..=10 {
        cx.simulate_mouse_move(from + by * (i as f32 / 10.), MouseButton::Left, none);
        wait(cx, 0.016);
    }
    cx.simulate_mouse_up(from + by, MouseButton::Left, none);
    point_at(cx, point(px(1.), px(1.)));
    wait(cx, 0.5);
}

#[gpui::test]
fn a_toast_closes_when_its_time_is_up(cx: &mut TestAppContext) {
    let (cx, _) = open(cx);
    let closed = Rc::new(std::cell::Cell::new(0));
    let count_closed = closed.clone();
    let toast =
        Toast::new("a").on_auto_close(move |_, _, _| count_closed.set(count_closed.get() + 1));
    show(cx, toast);
    show(cx, Toast::loading("b"));
    wait(cx, 3.);
    assert_eq!((count(cx), closed.get()), (2, 0));
    wait(cx, 0.8);
    assert_eq!((count(cx), closed.get()), (1, 1));
    wait(cx, 60.);
    assert_eq!(count(cx), 1);
}

#[gpui::test]
fn reading_holds_every_countdown(cx: &mut TestAppContext) {
    let (cx, front) = open(cx);
    show(cx, Toast::new("a"));
    show(cx, Toast::new("b"));
    point_at(cx, front);
    wait(cx, 20.);
    assert_eq!(count(cx), 2);
    // Across the gap to the toast above, which the open list has there.
    point_at(cx, front - point(px(0.), px(22.)));
    wait(cx, 0.05);
    point_at(cx, front - point(px(0.), px(44.)));
    wait(cx, 20.);
    assert_eq!(count(cx), 2);
    point_at(cx, point(px(1.), px(1.)));
    wait(cx, 3.);
    assert_eq!(count(cx), 2);
    wait(cx, 1.);
    assert_eq!(count(cx), 0);
}

#[gpui::test]
fn swiping_throws_a_toast_away(cx: &mut TestAppContext) {
    let (cx, front) = open(cx);
    show(cx, Toast::new("a").duration(Duration::ZERO));
    swipe(cx, front, point(px(20.), px(0.)));
    swipe(cx, front, point(px(0.), px(-90.)));
    assert_eq!(count(cx), 1);
    swipe(cx, front, point(px(-90.), px(0.)));
    assert_eq!(count(cx), 0);
    show(
        cx,
        Toast::new("b").duration(Duration::ZERO).dismissible(false),
    );
    swipe(cx, front, point(px(-90.), px(0.)));
    assert_eq!(count(cx), 1);
}

/// beUI keeps the stack open for good here, because what had focus went away with the toast.
#[gpui::test]
fn the_next_toast_closes_after_the_last_one_was_swiped(cx: &mut TestAppContext) {
    let (cx, front) = open(cx);
    show(cx, Toast::new("a"));
    swipe(cx, front, point(px(90.), px(0.)));
    assert_eq!(count(cx), 0);
    show(cx, Toast::new("b"));
    wait(cx, 4.);
    assert_eq!(count(cx), 0);
}

#[gpui::test]
fn it_works_by_keyboard(cx: &mut TestAppContext) {
    let (cx, _) = open(cx);
    show(cx, Toast::new("a").close_button(true));
    cx.simulate_keystrokes("alt-t");
    wait(cx, 10.);
    assert_eq!(count(cx), 1);
    cx.simulate_keystrokes("escape");
    wait(cx, 1.);
    assert_eq!(count(cx), 1);
    cx.simulate_keystrokes("alt-t");
    wait(cx, 0.1);
    cx.update(|window, cx| window.focus_next(cx));
    wait(cx, 0.1);
    cx.simulate_keystrokes("enter");
    let keystroke = Keystroke::parse("enter").unwrap();
    cx.simulate_event(gpui::KeyUpEvent { keystroke });
    wait(cx, 0.5);
    assert_eq!(count(cx), 0);
}

#[gpui::test]
fn buttons_close_unless_told_not_to(cx: &mut TestAppContext) {
    let (cx, front) = open(cx);
    let forever = Duration::ZERO;
    show(
        cx,
        Toast::new("")
            .action("Keep it here", |press, _, _| press.keep_open())
            .duration(forever),
    );
    cx.simulate_click(front + point(px(10.), px(0.)), Modifiers::default());
    wait(cx, 0.5);
    assert_eq!(count(cx), 1);
    cx.update(|_, cx| Toast::dismiss_all(cx));
    wait(cx, 0.5);
    // It is pressed twice before it can go.
    let pressed = Rc::new(std::cell::Cell::new(0));
    let count_pressed = pressed.clone();
    let press = move |_: &ToastPress, _: &mut Window, _: &mut App| {
        count_pressed.set(count_pressed.get() + 1)
    };
    show(
        cx,
        Toast::new("")
            .action("Close it now", press)
            .duration(forever),
    );
    cx.simulate_click(front + point(px(10.), px(0.)), Modifiers::default());
    cx.simulate_click(front + point(px(10.), px(0.)), Modifiers::default());
    wait(cx, 0.5);
    assert_eq!((count(cx), pressed.get()), (0, 1));
}

#[gpui::test]
fn many_toasts_at_once(cx: &mut TestAppContext) {
    let (cx, front) = open(cx);
    cx.update(|_, cx| {
        for i in 0..200 {
            Toast::new(format!("Toast {i}")).show(cx);
        }
    });
    wait(cx, 0.1);
    point_at(cx, front);
    wait(cx, 1.);
    cx.update(|_, cx| Toast::dismiss("toast-200", cx));
    wait(cx, 0.1);
    point_at(cx, point(px(1.), px(1.)));
    wait(cx, 0.1);
    assert_eq!(count(cx), 199);
    wait(cx, 5.);
    assert_eq!(count(cx), 0);
}

/// A dialog in the middle of the window, opened before or after the toasts.
struct Dialog(Rc<std::cell::Cell<usize>>);

impl Render for Dialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let panel = bounds_tracker("panel", window, cx);
        let dismissed = self.0.clone();
        let body = div().size(px(50.)).child(panel.probe());
        div().size_full().child(Toaster::new("toaster")).child(
            overlay("dialog", body)
                .panel(&panel)
                .modal()
                .on_dismiss(move |_, _, _| dismissed.set(dismissed.get() + 1)),
        )
    }
}

#[gpui::test]
fn a_press_on_a_toast_leaves_a_dialog_open(cx: &mut TestAppContext) {
    cx.update(crate::init);
    let dismissed = Rc::new(std::cell::Cell::new(0));
    let (_, cx) = cx.add_window_view(|_, _| Dialog(dismissed.clone()));
    cx.update(|window, _| window.activate_window());
    let view = cx.update(|window, _| window.viewport_size());
    let toast = point(view.width / 2., view.height - px(24. + 18.));
    show(cx, Toast::new("a"));

    swipe(cx, toast, point(px(0.), px(120.)));
    assert_eq!(
        (count(cx), dismissed.get()),
        (0, 0),
        "the toast was reached, the dialog left alone"
    );
    cx.simulate_click(toast, Modifiers::default());
    assert_eq!(dismissed.get(), 1, "without a toast there it is outside");
}
