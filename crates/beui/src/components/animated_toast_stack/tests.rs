use super::*;
use crate::testing::stroke;
use gpui::{Context, Modifiers, Render, TestAppContext, VisualTestContext};

struct Page;

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(Toaster::new("toaster").sound(true))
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

#[gpui::test]
fn a_toast_that_has_to_stay_lets_go_of_a_swipe(cx: &mut TestAppContext) {
    let (cx, front) = open(cx);
    let none = Modifiers::default();
    let id = show(cx, Toast::new("a").duration(Duration::ZERO));
    point_at(cx, front);
    cx.simulate_mouse_down(front, MouseButton::Left, none);
    for by in [-10., -20., -40.] {
        cx.simulate_mouse_move(front + point(px(by), px(0.)), MouseButton::Left, none);
        wait(cx, 0.016);
    }
    show(cx, Toast::change(&id).dismissible(false));
    cx.simulate_mouse_up(front, MouseButton::Left, none);
    wait(cx, 1.);
    cx.executor().advance_clock(Duration::from_millis(16));
    let waiting = cx.update(|window, cx| window.simulate_next_frame(cx));
    assert_eq!(waiting, 0, "at rest");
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
    stroke(cx, "enter");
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

/// Two windows with a toaster each, of which the second is in front.
fn two_windows(cx: &mut TestAppContext) -> [gpui::AnyWindowHandle; 2] {
    cx.update(crate::init);
    let windows = [0, 1].map(|_| cx.add_window(|_, _| Page).into());
    for window in windows {
        cx.update_window(window, |_, window, _| window.activate_window())
            .unwrap();
        cx.run_until_parked();
    }
    windows
}

fn homes(cx: &mut TestAppContext) -> Vec<Option<gpui::WindowId>> {
    cx.update(|cx| Toast::all(cx).iter().map(|toast| toast.window).collect())
}

#[gpui::test]
fn the_window_in_front_shows_a_toast(cx: &mut TestAppContext) {
    let [back, front] = two_windows(cx);
    let closed = Rc::new(std::cell::Cell::new(0));
    let count_closed = closed.clone();
    cx.update(|cx| {
        Toast::new("a")
            .on_auto_close(move |_, _, _| count_closed.set(count_closed.get() + 1))
            .show(cx)
    });
    cx.run_until_parked();
    assert_eq!(homes(cx), [Some(front.window_id())]);
    cx.update_window(back, |_, window, _| window.activate_window())
        .unwrap();
    cx.update(|cx| Toast::new("b").duration(Duration::ZERO).show(cx));
    assert_eq!(
        homes(cx),
        [Some(front.window_id()), Some(back.window_id())],
        "a toast stays where it is"
    );
    cx.executor().advance_clock(Duration::from_secs(5));
    cx.run_until_parked();
    assert_eq!((homes(cx).len(), closed.get()), (1, 1));
}

#[gpui::test]
fn another_window_takes_over_when_one_closes(cx: &mut TestAppContext) {
    let [left, closing] = two_windows(cx);
    cx.update(|cx| Toast::new("a").show(cx));
    cx.run_until_parked();
    cx.update_window(closing, |_, window, _| window.remove_window())
        .unwrap();
    cx.run_until_parked();
    assert_eq!(homes(cx), [Some(left.window_id())]);
    cx.executor().advance_clock(Duration::from_secs(5));
    cx.run_until_parked();
    assert_eq!(homes(cx), []);
}

#[gpui::test]
fn a_toast_waits_for_the_first_window(cx: &mut TestAppContext) {
    // Not even beUI is there yet.
    cx.update(|cx| Toast::new("a").show(cx));
    cx.executor().advance_clock(Duration::from_secs(60));
    let (cx, _) = open(cx);
    wait(cx, 3.);
    assert_eq!(count(cx), 1, "its time starts when it can be seen");
    wait(cx, 2.);
    assert_eq!(count(cx), 0);
}

#[gpui::test]
fn a_background_task_can_show_one(cx: &mut TestAppContext) {
    let (cx, _) = open(cx);
    cx.update(|_, cx| {
        let work = cx.background_spawn(async { "Exported" });
        cx.spawn(async move |cx| {
            let title = work.await;
            cx.update(|cx| Toast::success(title).show(cx));
        })
        .detach();
    });
    cx.run_until_parked();
    assert_eq!(count(cx), 1);
}

/// What assistive technology sees.
fn tree(cx: &mut VisualTestContext) -> String {
    cx.simulate_accessibility_activation();
    cx.update(|window, _| window.refresh());
    wait(cx, 0.1);
    cx.update(|window, _| window.debug_a11y_tree_json())
        .unwrap_or_default()
}

#[gpui::test]
fn all_toasts_are_read_out(cx: &mut TestAppContext) {
    let (cx, _) = open(cx);
    show(cx, Toast::new("Hidden behind").description("the other"));
    show(cx, Toast::new("In front"));
    let tree = tree(cx);
    assert!(tree.contains("Hidden behind. the other"), "{tree}");
    assert!(tree.contains("In front"), "{tree}");
}

/// A field to come from.
struct Form(gpui::FocusHandle);

impl Render for Form {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .child(div().id("field").size(px(20.)).track_focus(&self.0))
            .child(Toaster::new("toaster").close_button(true))
    }
}

#[gpui::test]
fn focus_goes_back_where_it_was(cx: &mut TestAppContext) {
    cx.update(crate::init);
    let (form, cx) = cx.add_window_view(|_, cx| Form(cx.focus_handle()));
    let field = form.read_with(cx, |form, _| form.0.clone());
    cx.update(|window, cx| {
        window.activate_window();
        field.focus(window, cx);
    });
    let view = cx.update(|window, _| window.viewport_size());
    let in_field = |cx: &mut VisualTestContext| cx.update(|window, _| field.is_focused(window));
    show(cx, Toast::new("a").duration(Duration::ZERO));
    show(cx, Toast::new("b").duration(Duration::ZERO));
    cx.simulate_keystrokes("alt-t");
    wait(cx, 0.3);
    assert!(!in_field(cx));
    cx.simulate_keystrokes("escape");
    wait(cx, 0.3);
    assert!(in_field(cx), "after Escape");

    // The close button of the newest goes, and the stack keeps the focus for the next.
    cx.simulate_keystrokes("alt-t");
    wait(cx, 0.3);
    cx.update(|window, cx| window.focus_next(cx));
    let enter = |cx: &mut VisualTestContext| {
        stroke(cx, "enter");
        wait(cx, 0.5);
    };
    enter(cx);
    assert_eq!(count(cx), 1);
    assert!(cx.update(|window, cx| window.focused(cx).is_some()));
    cx.update(|window, cx| window.focus_next(cx));
    enter(cx);
    assert_eq!(count(cx), 0);
    assert!(in_field(cx), "after the last one");

    let toast = point(view.width / 2., view.height - px(24. + 18.));
    show(cx, Toast::new("c").duration(Duration::ZERO));
    swipe(cx, toast, point(px(90.), px(0.)));
    assert_eq!(count(cx), 0);
    assert!(in_field(cx), "after a swipe");
}

/// Progress a hundred times a second, which must not pile anything up.
#[gpui::test]
fn many_updates_of_one_toast(cx: &mut TestAppContext) {
    let (cx, _) = open(cx);
    let id = show(cx, Toast::loading("Uploading").description("0"));
    for i in 0..500 {
        cx.update(|_, cx| {
            Toast::change(&id)
                .description(format!("{i} of 500"))
                .show(cx)
        });
        cx.executor().advance_clock(Duration::from_millis(10));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
    show(cx, Toast::success("Uploaded").id(&id));
    wait(cx, 4.);
    assert_eq!(count(cx), 0);
}

#[gpui::test]
fn long_texts_stay_in_the_window(cx: &mut TestAppContext) {
    let (cx, _) = open(cx);
    let long = "LongWordWithoutAnySpaces".repeat(200);
    let toast = Toast::error(long.clone())
        .description(long.clone())
        .action(long, |_, _, _| {})
        .close_button(true);
    show(cx, toast);
    show(cx, Toast::new(""));
    assert_eq!(count(cx), 2);
}

/// A toast for a toaster that isn't there waits for it, and costs nothing meanwhile.
#[gpui::test]
fn a_toast_waits_for_its_toaster(cx: &mut TestAppContext) {
    let (cx, _) = open(cx);
    show(cx, Toast::new("a").toaster("elsewhere"));
    let told = Rc::new(std::cell::Cell::new(0));
    let count_told = told.clone();
    let _told = cx.update(|_, cx| {
        let list = toast::store(cx);
        cx.observe(&list, move |_, _| count_told.set(count_told.get() + 1))
    });
    for _ in 0..5 {
        cx.update(|window, _| window.refresh());
        wait(cx, 0.1);
    }
    assert_eq!((count(cx), told.get()), (1, 0));
}
