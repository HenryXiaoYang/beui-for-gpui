use super::*;
use gpui::{Context, Entity, Modifiers, Render, TestAppContext, VisualTestContext};
use std::time::Duration;

const SIZE: [f32; 2] = [300., 400.];

#[test]
fn a_wave_leaves_from_the_press_or_its_own_edge() {
    let origin = |kind, from| Course::new(kind, SIZE, from, 1.6).origin;
    let press = Some([40., 380.]);
    assert_eq!(origin(WaveRevealType::Vertical, press), [40., 380.]);
    assert_eq!(origin(WaveRevealType::Vertical, None), [150., 400.]);
    assert_eq!(origin(WaveRevealType::Horizontal, None), [0., 200.]);
    assert_eq!(origin(WaveRevealType::Center, press), [150., 200.]);
}

#[test]
fn the_front_leaves_every_corner_behind() {
    for kind in [
        WaveRevealType::Vertical,
        WaveRevealType::Horizontal,
        WaveRevealType::Center,
    ] {
        let course = Course::new(kind, SIZE, Some([290., 10.]), 1.6);
        let end = Moment::new(&course, course.length());
        let [x, y] = course.origin;
        for [cx, cy] in [[0., 0.], [300., 0.], [0., 400.], [300., 400.]] {
            let away = ((cx - x) / course.arc[0]).hypot((cy - y) / course.arc[1]);
            assert!(end.radius >= away + OVERSHOOT - 0.01);
        }
        assert_eq!((end.band, end.core, end.rim, end.energy), (0., 0., 0., 0.));
    }
}

#[test]
fn nothing_shows_before_the_wave_leaves_but_the_light() {
    let course = Course::new(WaveRevealType::Vertical, SIZE, None, 0.);
    let start = Moment::new(&course, 0.2);
    assert_eq!((start.radius, start.band, start.rim), (0.5, 0., 0.));
    assert!(start.gather > 0.);
    assert!(Moment::new(&course, 0.6).radius.is_finite());
}

#[derive(Default)]
struct Stage {
    revealed: bool,
    gone: bool,
    log: Vec<&'static str>,
}

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let screen = |name: &'static str| {
            let stage = cx.entity();
            let button = div().id(name).tab_index(0).size_full();
            div().size(px(200.)).child(
                button.on_click(move |_, _, cx| stage.update(cx, |stage, _| stage.log.push(name))),
            )
        };
        let stage = cx.entity();
        let wave = WaveReveal::new("wave")
            .revealed(self.revealed)
            .child(screen("first"))
            .revealed_content(screen("second"))
            .on_reveal_complete(move |revealed, _, cx| {
                let name = if revealed { "revealed" } else { "back" };
                stage.update(cx, |stage, _| stage.log.push(name));
            });
        let page = crate::interaction::browser_focus(div().size_full(), window, cx);
        page.children((!self.gone).then_some(wave))
    }
}

fn stage(cx: &mut TestAppContext) -> (Entity<Stage>, &mut VisualTestContext) {
    cx.update(crate::init);
    let (stage, cx) = cx.add_window_view(|_, _| Stage::default());
    cx.simulate_resize(size(px(400.), px(400.)));
    cx.update(|window, _| window.activate_window());
    wait(cx, 0.1);
    assert_eq!(wait(cx, 0.1), 0, "at rest");
    (stage, cx)
}

/// Lets frames of 16ms pass, and says how many asked for another one.
fn wait(cx: &mut VisualTestContext, seconds: f32) -> usize {
    (0..(seconds / 0.016) as usize)
        .filter(|_| {
            cx.executor().advance_clock(Duration::from_millis(16));
            let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
            cx.run_until_parked();
            asked > 0
        })
        .count()
}

fn change(stage: &Entity<Stage>, cx: &mut VisualTestContext, change: impl FnOnce(&mut Stage)) {
    stage.update(cx, |stage, cx| {
        change(stage);
        cx.notify();
    });
    cx.run_until_parked();
}

fn heard(stage: &Entity<Stage>, cx: &mut VisualTestContext) -> Vec<&'static str> {
    stage.update(cx, |stage, _| std::mem::take(&mut stage.log))
}

fn enter(cx: &mut VisualTestContext) {
    cx.simulate_keystrokes("enter");
    let keystroke = gpui::Keystroke::parse("enter").expect("a key");
    cx.simulate_event(gpui::KeyUpEvent { keystroke });
}

#[gpui::test]
fn the_incoming_screen_takes_the_pointer_and_the_focus_at_once(cx: &mut TestAppContext) {
    let (stage, cx) = stage(cx);
    cx.simulate_keystrokes("tab");
    enter(cx);
    assert_eq!(heard(&stage, cx), ["first"]);
    change(&stage, cx, |stage| stage.revealed = true);
    wait(cx, 0.5);
    cx.simulate_click(point(px(100.), px(100.)), Modifiers::default());
    enter(cx);
    assert_eq!(heard(&stage, cx), ["second", "second"]);
    // The leaving screen is still drawn, but Tab passes it by.
    for _ in 0..3 {
        cx.simulate_keystrokes("tab");
        enter(cx);
    }
    assert_eq!(heard(&stage, cx), ["second"; 3]);
    wait(cx, 3.);
    assert_eq!(heard(&stage, cx), ["revealed"]);
    assert_eq!(wait(cx, 0.1), 0, "at rest again");
    // The screen that has gone can't be reached.
    for _ in 0..3 {
        cx.simulate_keystrokes("tab");
        enter(cx);
    }
    assert_eq!(heard(&stage, cx), ["second"; 3]);
}

#[gpui::test]
fn a_wave_that_is_turned_around_only_reports_where_it_ends(cx: &mut TestAppContext) {
    let (stage, cx) = stage(cx);
    change(&stage, cx, |stage| stage.revealed = true);
    wait(cx, 1.);
    change(&stage, cx, |stage| stage.revealed = false);
    wait(cx, 3.5);
    assert_eq!(heard(&stage, cx), ["back"]);
    cx.simulate_click(point(px(100.), px(100.)), Modifiers::default());
    assert_eq!(heard(&stage, cx), ["first"]);

    // Taken away on the way it says nothing, and comes back settled.
    change(&stage, cx, |stage| stage.revealed = true);
    wait(cx, 1.);
    change(&stage, cx, |stage| stage.gone = true);
    assert!(wait(cx, 3.) <= 1, "only the frame that was due");
    change(&stage, cx, |stage| stage.gone = false);
    assert!(wait(cx, 0.1) <= 1);
    assert_eq!(heard(&stage, cx), [""; 0]);
}

#[gpui::test]
fn with_reduced_motion_it_is_a_short_fade(cx: &mut TestAppContext) {
    let (stage, cx) = stage(cx);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    change(&stage, cx, |stage| stage.revealed = true);
    wait(cx, 0.3);
    assert_eq!(heard(&stage, cx), ["revealed"]);
}
