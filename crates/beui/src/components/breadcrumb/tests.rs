use super::*;
use gpui::{
    Context, Global, KeyUpEvent, Keystroke, Modifiers, MouseButton, Render, TestAppContext,
    VisualTestContext,
};
use std::time::Duration;

fn steps(count: usize) -> Vec<BreadcrumbItem> {
    (0..count)
        .map(|nth| {
            let label = format!("step {nth}");
            if nth + 1 == count {
                return BreadcrumbItem::page(label.clone(), label);
            }
            BreadcrumbItem::link(label.clone(), label, move |_, cx| go(nth, cx))
        })
        .collect()
}

#[test]
fn the_middle_goes_behind_a_button() {
    let shown = |count, max_items| {
        let slots = slots(steps(count), max_items).into_iter();
        let names = slots.map(|slot| match slot {
            Slot::Item(item) => item.label.replace("step ", ""),
            Slot::Hidden(items) => format!("({})", items.len()),
        });
        names.collect::<Vec<_>>().join(" ")
    };
    assert_eq!(shown(0, 3), "");
    assert_eq!(shown(1, 3), "0");
    assert_eq!(shown(4, 4), "0 1 2 3");
    assert_eq!(shown(5, 4), "0 (2) 3 4");
    assert_eq!(shown(6, 3), "0 (4) 5");
    assert_eq!(shown(50, usize::MAX).split(' ').count(), 50);
}

#[derive(Default)]
struct Path {
    count: usize,
    gone: Vec<usize>,
}

impl Global for Path {}

fn go(nth: usize, cx: &mut App) {
    let path = cx.global_mut::<Path>();
    path.count = nth + 1;
    path.gone.push(nth);
    cx.refresh_windows();
}

struct Stage;

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let path = steps(cx.global::<Path>().count);
        let page = Breadcrumb::new("path").max_items(3).items(path);
        let page = div().size_full().child(page).child(
            // Something that takes the focus after the path.
            div().id("after").size_8().tab_index(0),
        );
        crate::interaction::browser_focus(page, window, cx)
    }
}

fn stage(count: usize, cx: &mut TestAppContext) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_global(Path {
            count,
            ..Path::default()
        });
    });
    let (_, cx) = cx.add_window_view(|_, _| Stage);
    cx.simulate_resize(size(px(640.), px(480.)));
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

fn keys(cx: &mut VisualTestContext, keys: &'static str) {
    for key in keys.split(' ') {
        cx.simulate_keystrokes(key);
        let keystroke = Keystroke::parse(key).expect("a key");
        cx.simulate_event(KeyUpEvent { keystroke });
        frames(cx, 2);
    }
}

fn gone(cx: &mut VisualTestContext) -> Vec<usize> {
    cx.update(|_, cx| cx.global::<Path>().gone.clone())
}

#[gpui::test]
fn the_steps_left_out_can_be_reached_with_the_keyboard(cx: &mut TestAppContext) {
    let cx = stage(6, cx);
    keys(cx, "tab tab down");
    frames(cx, 20);
    keys(cx, "tab enter");
    assert_eq!(gone(cx), [2]);
    // Now all three fit. The link that was followed is gone, so Tab starts again.
    frames(cx, 30);
    cx.update(|window, cx| window.blur(cx));
    frames(cx, 1);
    keys(cx, "tab tab enter");
    assert_eq!(gone(cx), [2, 1]);
}

#[gpui::test]
fn enter_opens_the_steps_left_out_and_tab_leaves_them(cx: &mut TestAppContext) {
    let cx = stage(4, cx);
    keys(cx, "tab tab enter");
    frames(cx, 20);
    keys(cx, "enter");
    assert_eq!(gone(cx), [1]);
}

#[gpui::test]
fn the_pointer_can_cross_to_the_panel(cx: &mut TestAppContext) {
    let cx = stage(6, cx);
    // After "step 0" and a chevron.
    let button = point(px(104.), px(16.));
    let to = |cx: &mut VisualTestContext, y: f32| {
        let at = button + point(px(10.), px(y));
        cx.simulate_mouse_move(at, None, Modifiers::default());
        frames(cx, 1);
        at
    };
    to(cx, 0.);
    frames(cx, 20);
    // Through the gap, and a while on the panel.
    to(cx, 19.);
    let link = to(cx, 40.);
    frames(cx, 30);
    cx.simulate_mouse_down(link, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(link, MouseButton::Left, Modifiers::default());
    frames(cx, 1);
    assert_eq!(gone(cx), [1]);
}
