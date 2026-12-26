use super::*;
use crate::prelude::*;
use gpui::{
    Context, Modifiers, MouseButton, Render, ScrollDelta, ScrollEvent, TestAppContext,
    VisualTestContext,
};
use std::time::Duration;

/// Ten steps of 100px in a box that shows 200px of them.
struct Stage {
    horizontal: bool,
    steps: usize,
    handle: SmoothScrollHandle,
}

impl Render for Stage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let step = |n: usize| {
            let step = div().flex_none().size(px(100.));
            scroll_target(SharedString::from(format!("step-{n}")), step)
        };
        let steps = div()
            .flex()
            .when(!self.horizontal, |this| this.flex_col())
            .children((0..self.steps).map(step));
        let mut scroll = SmoothScroll::new("scroll")
            .track_scroll(&self.handle)
            .size(px(202.))
            .border_1();
        if self.horizontal {
            scroll = scroll.horizontal(true);
        }
        div().child(
            scroll.child(steps).pinned(
                ScrollTo::new("link")
                    .to("#step-5")
                    .offset(px(-20.))
                    .absolute()
                    .top_0()
                    .left_0()
                    .size(px(20.)),
            ),
        )
    }
}

fn stage(
    horizontal: bool,
    cx: &mut TestAppContext,
) -> (
    SmoothScrollHandle,
    gpui::Entity<Stage>,
    &mut VisualTestContext,
) {
    cx.update(crate::init);
    let handle = SmoothScrollHandle::new();
    let (view, cx) = cx.add_window_view(|_, _| Stage {
        horizontal,
        steps: 10,
        handle: handle.clone(),
    });
    pass(cx, 16);
    (handle, view, cx)
}

fn pass(cx: &mut VisualTestContext, ms: u64) {
    for _ in 0..ms.div_ceil(16) {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn wheel(cx: &mut VisualTestContext, x: f32, y: f32, source: gpui::ScrollSource) {
    cx.simulate_event(ScrollEvent {
        position: point(px(100.), px(100.)),
        delta: ScrollDelta::Pixels(point(px(-x), px(-y))),
        source,
        ..Default::default()
    });
}

fn at(handle: &SmoothScrollHandle, cx: &mut VisualTestContext) -> f32 {
    cx.update(|_, cx| f32::from(handle.scroll(cx)))
}

const POINTER: gpui::ScrollSource = gpui::ScrollSource::Pointer;

#[gpui::test]
fn wheel_glides_and_adds_up(cx: &mut TestAppContext) {
    let (handle, _, cx) = stage(false, cx);
    wheel(cx, 0., 300., POINTER);
    assert_eq!(at(&handle, cx), 0.);
    pass(cx, 160);
    let middle = at(&handle, cx);
    assert!(middle > 100. && middle < 300., "{middle}");
    assert!(cx.update(|_, cx| handle.velocity(cx)) > 0.);
    wheel(cx, 0., 100., POINTER);
    wheel(cx, 0., 100., POINTER);
    pass(cx, 1300);
    assert_eq!(at(&handle, cx), 500.);
    pass(cx, 32);
    assert_eq!(cx.update(|_, cx| handle.velocity(cx)), 0.);
    // Sideways movement isn't for it.
    wheel(cx, 90., 0., POINTER);
    wheel(cx, 0., 9000., POINTER);
    pass(cx, 1300);
    assert_eq!(at(&handle, cx), 800.);
    assert_eq!(cx.update(|_, cx| handle.progress(cx)), 1.);
}

#[gpui::test]
fn touch_follows_the_finger(cx: &mut TestAppContext) {
    let (handle, _, cx) = stage(false, cx);
    wheel(cx, 0., 300., POINTER);
    pass(cx, 64);
    let before = at(&handle, cx);
    wheel(cx, 0., 30., gpui::ScrollSource::Touch);
    assert_eq!(at(&handle, cx), before + 30.);
    pass(cx, 1300);
    assert_eq!(at(&handle, cx), before + 30.);
}

#[gpui::test]
fn horizontal_takes_either_direction_of_wheel(cx: &mut TestAppContext) {
    let (handle, _, cx) = stage(true, cx);
    wheel(cx, 100., 0., POINTER);
    wheel(cx, 0., 50., POINTER);
    pass(cx, 1300);
    assert_eq!(at(&handle, cx), 150.);
}

#[gpui::test]
fn keys_work_once_it_was_pressed(cx: &mut TestAppContext) {
    let (handle, _, cx) = stage(false, cx);
    cx.simulate_keystrokes("end");
    pass(cx, 1300);
    assert_eq!(at(&handle, cx), 0.);
    cx.simulate_mouse_down(
        point(px(100.), px(100.)),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.simulate_mouse_up(
        point(px(100.), px(100.)),
        MouseButton::Left,
        Modifiers::default(),
    );
    for (keys, expected) in [
        ("down down up", 40.),
        ("pagedown", 220.),
        ("shift-space", 40.),
        ("end", 800.),
        ("home", 0.),
        ("ctrl-end", 0.),
    ] {
        cx.simulate_keystrokes(keys);
        pass(cx, 1300);
        assert_eq!(at(&handle, cx), expected, "after {keys}");
    }
}

#[gpui::test]
fn links_go_to_names_and_yield_to_the_wheel(cx: &mut TestAppContext) {
    let (handle, _, cx) = stage(false, cx);
    cx.simulate_click(point(px(10.), px(10.)), Modifiers::default());
    pass(cx, 1300);
    // One more for the border, as in beUI.
    assert_eq!(at(&handle, cx), 481.);
    cx.update(|window, cx| {
        handle.scroll_to(px(0.), ScrollToOptions::default(), window, cx);
        handle.scroll_to("nowhere", ScrollToOptions::default(), window, cx);
    });
    pass(cx, 96);
    let middle = at(&handle, cx);
    wheel(cx, 0., 10., POINTER);
    pass(cx, 1300);
    assert!((at(&handle, cx) - middle - 10.).abs() < 0.1);
}

#[gpui::test]
fn less_content_ends_a_glide_early(cx: &mut TestAppContext) {
    let (handle, view, cx) = stage(false, cx);
    wheel(cx, 0., 700., POINTER);
    pass(cx, 64);
    view.update(cx, |stage, cx| {
        stage.steps = 3;
        cx.notify();
    });
    pass(cx, 1300);
    assert_eq!(at(&handle, cx), 100.);
}

#[gpui::test]
fn reduced_motion_jumps(cx: &mut TestAppContext) {
    let (handle, _, cx) = stage(false, cx);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    wheel(cx, 0., 300., POINTER);
    assert_eq!(at(&handle, cx), 300.);
    cx.simulate_click(point(px(10.), px(10.)), Modifiers::default());
    assert_eq!(at(&handle, cx), 480.);
}

#[gpui::test]
fn a_link_works_by_keyboard(cx: &mut TestAppContext) {
    let (handle, _, cx) = stage(false, cx);
    cx.update(|window, cx| window.focus_next(cx));
    pass(cx, 16);
    cx.simulate_keystrokes("enter");
    // The click comes with the release.
    cx.simulate_event(gpui::KeyUpEvent {
        keystroke: gpui::Keystroke::parse("enter").unwrap(),
    });
    pass(cx, 1300);
    assert_eq!(at(&handle, cx), 481.);
}

#[gpui::test]
fn more_content_during_a_glide_can_be_scrolled_to(cx: &mut TestAppContext) {
    let (handle, view, cx) = stage(false, cx);
    let grow = |steps: usize, cx: &mut VisualTestContext| {
        view.update(cx, |stage, cx| {
            stage.steps = steps;
            cx.notify();
        });
    };
    wheel(cx, 0., 9000., POINTER);
    pass(cx, 160);
    let before = at(&handle, cx);
    grow(1000, cx);
    pass(cx, 16);
    let after = at(&handle, cx);
    assert!(after > before && after < 800., "{before} to {after}");
    // The wheel goes on from where the glide was heading, past the old end.
    wheel(cx, 0., 500., POINTER);
    for steps in 1001..1050 {
        grow(steps, cx);
        pass(cx, 16);
    }
    pass(cx, 1300);
    assert_eq!(at(&handle, cx), 1300.);
}

/// 200 reveals of 100px in a box that shows five of them.
struct Reveals(SmoothScrollHandle);

impl Render for Reveals {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let reveal = |n: usize| ScrollReveal::new(("reveal", n)).h(px(100.));
        SmoothScroll::new("scroll")
            .track_scroll(&self.0)
            .size(px(500.))
            .children((0..200).map(reveal))
    }
}

#[gpui::test]
fn a_page_of_reveals_comes_to_rest(cx: &mut TestAppContext) {
    cx.update(crate::init);
    let handle = SmoothScrollHandle::new();
    let (_, cx) = cx.add_window_view(|_, _| Reveals(handle.clone()));
    let rests = |cx: &mut VisualTestContext| {
        pass(cx, 3000);
        cx.update(|window, cx| window.simulate_next_frame(cx)) == 0
    };
    assert!(rests(cx));
    wheel(cx, 0., 19_500., POINTER);
    assert!(rests(cx));
    assert_eq!(at(&handle, cx), 19_500.);
}
