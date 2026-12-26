use super::*;
use crate::shared::agent::stage::{change, click, frames, press, stage};
use gpui::{Global, ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext};
use std::cell::{Cell, RefCell};

#[test]
fn blocks_split_like_the_changes() {
    assert_eq!(added_blocks(2, 1), 3);
    assert_eq!(added_blocks(1, 1), 3);
    assert_eq!(added_blocks(0, 9), 0);
    assert_eq!(added_blocks(9, 0), 5);
}

thread_local! {
    /// Whether the pointer is over the lines, and how far they are scrolled.
    pub(super) static HOVERED: Cell<bool> = const { Cell::new(false) };
    pub(super) static SCROLL: RefCell<Option<ScrollHandle>> = const { RefCell::new(None) };
}

#[derive(Clone, Default)]
struct Demo {
    count: usize,
    status: FileDiffStatus,
    said: Vec<bool>,
    copies: usize,
}

impl Global for Demo {}

fn page(demo: &Demo, _: &mut Window, _: &mut App) -> AnyElement {
    let line = |i: usize| FileDiffLine::added(i.to_string(), format!("const line = {i};"));
    FileDiff::new("diff", "a.ts")
        .lines((0..demo.count).map(line))
        .status(demo.status)
        .max_height(100.)
        .on_copy(|_, cx| change(cx, |demo: &mut Demo| demo.copies += 1))
        .on_open_change(|open, _, cx| change(cx, |demo: &mut Demo| demo.said.push(open)))
        .into_any_element()
}

fn scrolled(cx: &mut VisualTestContext) -> f32 {
    let scroll = SCROLL.with_borrow(|scroll| scroll.clone().unwrap());
    cx.update(|_, _| f32::from(-scroll.offset().y))
}

#[gpui::test]
fn it_follows_new_lines_but_lets_the_reader_scroll_away(cx: &mut TestAppContext) {
    let demo = Demo {
        count: 50,
        ..Demo::default()
    };
    let cx = stage(demo, page, cx);
    frames(cx, 60);
    assert_eq!(scrolled(cx), 900.);
    cx.simulate_event(ScrollEvent {
        position: point(px(100.), px(80.)),
        delta: ScrollDelta::Pixels(point(px(0.), px(400.))),
        ..ScrollEvent::default()
    });
    frames(cx, 30);
    assert_eq!(scrolled(cx), 500.);
    cx.update(|_, cx| change(cx, |demo: &mut Demo| demo.count = 60));
    frames(cx, 3);
    let on_the_way = scrolled(cx);
    assert!((500.0..1100.).contains(&on_the_way), "{on_the_way}");
    frames(cx, 60);
    assert_eq!(scrolled(cx), 1100.);
}

#[gpui::test]
fn it_folds_when_complete_and_opens_when_it_starts_again(cx: &mut TestAppContext) {
    let cx = stage(Demo::default(), page, cx);
    let status = |cx: &mut VisualTestContext, status| {
        cx.update(|_, cx| change(cx, |demo: &mut Demo| demo.status = status));
        frames(cx, 30);
        cx.update(|_, cx| cx.global::<Demo>().said.clone())
    };
    assert_eq!(status(cx, FileDiffStatus::Complete), [false]);
    assert_eq!(status(cx, FileDiffStatus::Streaming), [false, true]);
    // The caller hears of clicks too, and not of a change that was made already.
    click(cx, 100., 18.);
    assert_eq!(status(cx, FileDiffStatus::Complete), [false, true, false]);
    click(cx, 100., 18.);
    press(cx, "space");
    cx.update(|_, cx| assert_eq!(cx.global::<Demo>().said[3..], [true, false]));
}

#[gpui::test]
fn a_diff_that_folds_under_the_pointer_opens_without_its_button(cx: &mut TestAppContext) {
    let demo = Demo {
        count: 3,
        ..Demo::default()
    };
    let cx = stage(demo, page, cx);
    // Then it is gone in one frame, with no time to notice the pointer.
    cx.update(|_, cx| cx.set_reduce_motion(true));
    let hovered = |y: f32, status, cx: &mut VisualTestContext| {
        cx.simulate_mouse_move(point(px(100.), px(y)), None, gpui::Modifiers::default());
        cx.update(|_, cx| change(cx, |demo: &mut Demo| demo.status = status));
        frames(cx, 30);
        HOVERED.get()
    };
    assert!(hovered(70., FileDiffStatus::Streaming, cx));
    hovered(70., FileDiffStatus::Complete, cx);
    assert!(!hovered(18., FileDiffStatus::Streaming, cx));
}

#[gpui::test]
fn the_copy_button_works_from_the_keyboard(cx: &mut TestAppContext) {
    let demo = Demo {
        count: 3,
        ..Demo::default()
    };
    let cx = stage(demo, page, cx);
    press(cx, "tab tab enter");
    cx.update(|_, cx| assert_eq!(cx.global::<Demo>().copies, 1));
}

#[gpui::test]
fn a_line_with_the_id_of_another_still_comes_to_rest(cx: &mut TestAppContext) {
    let page = |demo: &Demo, _: &mut Window, _: &mut App| {
        FileDiff::new("diff", "a.ts")
            .lines((0..demo.count).map(|_| FileDiffLine::added("same", "\ta\n\tb")))
            .status(FileDiffStatus::Complete)
            .into_any_element()
    };
    let cx = stage(Demo::default(), page, cx);
    cx.update(|_, cx| change(cx, |demo: &mut Demo| demo.count = 2));
    frames(cx, 30);
    assert_eq!(cx.update(|window, cx| window.simulate_next_frame(cx)), 0);
}
