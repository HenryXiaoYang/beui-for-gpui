//! All six sliders in a window, with an app that keeps the value.

use super::*;
use gpui::{
    Context, Entity, Modifiers, MouseButton, MouseMoveEvent, Render, TestAppContext,
    VisualTestContext,
};
use std::time::Duration;

/// The app: what it passes to the slider, and what it does with the answer.
#[derive(Clone)]
struct Stage {
    kind: usize,
    value: Option<f64>,
    range: [f64; 3],
    disabled: bool,
    gone: bool,
    width: f32,
    /// The values it takes. It keeps its own when asked for another.
    accepts: fn(f64) -> Option<f64>,
    heard: Vec<f64>,
}

impl Stage {
    fn new(kind: usize) -> Self {
        Self {
            kind,
            value: Some(40.),
            range: [0., 100., 1.],
            disabled: false,
            gone: false,
            width: 300.,
            accepts: Some,
            heard: Vec::new(),
        }
    }
}

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        macro_rules! slider {
            ($name:ident) => {{
                let [min, max, step] = self.range;
                let app = cx.entity();
                let slider = $name::new("slider")
                    .min(min)
                    .max(max)
                    .step(step)
                    .disabled(self.disabled)
                    .on_change(move |value, _, cx| {
                        app.update(cx, |app, cx| {
                            app.heard.push(*value);
                            if let (Some(_), Some(value)) = (app.value, (app.accepts)(*value)) {
                                app.value = Some(value);
                            }
                            cx.notify();
                        })
                    });
                match self.value {
                    Some(value) => slider.value(value).into_any_element(),
                    None => slider.default_value(40.).into_any_element(),
                }
            }};
        }
        let slider = (!self.gone).then(|| match self.kind {
            0 => slider!(RangeSlider),
            1 => slider!(InlineSlider),
            2 => slider!(FluidSlider),
            3 => slider!(WaveSlider),
            4 => slider!(BubbleSlider),
            _ => slider!(RulerSlider),
        });
        let slider = div().w(px(self.width)).children(slider);
        crate::interaction::browser_focus(div().size_full().child(slider), window, cx)
    }
}

const RULER: usize = 5;

fn open(stage: Stage, cx: &mut TestAppContext) -> (Entity<Stage>, &mut VisualTestContext) {
    cx.update(crate::init);
    let (stage, cx) = cx.add_window_view(|_, _| stage);
    cx.update(|window, _| window.activate_window());
    frames(cx, 2);
    (stage, cx)
}

/// Returns in how many of the frames something waited for the next one.
fn frames(cx: &mut VisualTestContext, count: usize) -> usize {
    let mut busy = 0;
    for _ in 0..count {
        cx.executor().advance_clock(Duration::from_millis(16));
        busy += usize::from(cx.update(|window, cx| window.simulate_next_frame(cx)) > 0);
        cx.run_until_parked();
    }
    busy
}

fn y(kind: usize) -> f32 {
    match kind {
        4 => 56.,
        RULER => 70.,
        _ => 20.,
    }
}

fn press(cx: &mut VisualTestContext, x: f32, y: f32) {
    cx.simulate_mouse_down(point(px(x), px(y)), MouseButton::Left, Modifiers::default());
    frames(cx, 1);
}

fn drag(cx: &mut VisualTestContext, [from, to]: [f32; 2], y: f32) {
    for step in 1..=10 {
        cx.simulate_event(MouseMoveEvent {
            position: point(px(from + (to - from) * step as f32 / 10.), px(y)),
            pressed_button: Some(MouseButton::Left),
            modifiers: Modifiers::default(),
        });
        frames(cx, 1);
    }
}

fn release(cx: &mut VisualTestContext, x: f32, y: f32) {
    cx.simulate_mouse_up(point(px(x), px(y)), MouseButton::Left, Modifiers::default());
}

fn settle(kind: usize, cx: &mut VisualTestContext) {
    frames(cx, 200);
    assert_eq!(frames(cx, 10), 0, "slider {kind} never comes to rest");
}

#[gpui::test]
fn every_slider_drags_and_comes_to_rest(cx: &mut TestAppContext) {
    for kind in 0..=RULER {
        for value in [Some(40.), None] {
            let stage = Stage {
                value,
                ..Stage::new(kind)
            };
            let (stage, cx) = open(stage, cx);
            settle(kind, cx);
            press(cx, 150., y(kind));
            drag(cx, [150., 220.], y(kind));
            release(cx, 220., y(kind));
            settle(kind, cx);
            let heard = stage.read_with(cx, |stage, _| stage.heard.clone());
            let last = heard.last().copied().unwrap();
            assert!(
                if kind == RULER {
                    last < 40.
                } else {
                    last > 60.
                },
                "{kind}: {heard:?}"
            );
        }
    }
}

#[gpui::test]
fn an_app_can_refuse_or_clamp_the_value(cx: &mut TestAppContext) {
    fn refuse(_: f64) -> Option<f64> {
        None
    }
    fn clamp(value: f64) -> Option<f64> {
        Some(value.clamp(35., 50.))
    }
    for (accepts, expected) in [(refuse as fn(f64) -> _, 40.), (clamp, 50.)] {
        for kind in 0..=RULER {
            let stage = Stage {
                accepts,
                ..Stage::new(kind)
            };
            let (stage, cx) = open(stage, cx);
            // The ruler goes the other way.
            let to = if kind == RULER { 10. } else { 290. };
            press(cx, 150., y(kind));
            drag(cx, [150., to], y(kind));
            release(cx, to, y(kind));
            settle(kind, cx);
            stage.read_with(cx, |stage, _| {
                assert_eq!(stage.value, Some(expected), "slider {kind}");
                assert!(
                    stage.heard.iter().any(|value| *value > 50.),
                    "slider {kind}"
                );
            });
        }
    }
}

#[gpui::test]
fn the_range_can_change_during_a_drag(cx: &mut TestAppContext) {
    for kind in 0..=RULER {
        let (stage, cx) = open(Stage::new(kind), cx);
        press(cx, 150., y(kind));
        drag(cx, [150., 200.], y(kind));
        stage.update(cx, |stage, cx| {
            stage.range = [10., 20., 2.5];
            stage.heard.clear();
            cx.notify();
        });
        frames(cx, 1);
        drag(cx, [200., 120.], y(kind));
        release(cx, 120., y(kind));
        settle(kind, cx);
        stage.read_with(cx, |stage, _| {
            assert!(!stage.heard.is_empty(), "slider {kind}");
            for value in &stage.heard {
                // The inline one passes through what is between its stops, with a step's decimals.
                let step = if kind == 1 { 0.1 } else { 2.5 };
                let steps = (value - 10.) / step;
                assert!((10. ..=20.).contains(value), "slider {kind}: {value}");
                assert!(
                    (steps - steps.round()).abs() < 1e-6,
                    "slider {kind}: {value}"
                );
            }
        });
    }
}

#[gpui::test]
fn a_drag_ends_when_the_slider_is_disabled_or_gone(cx: &mut TestAppContext) {
    for kind in 0..=RULER {
        for gone in [false, true] {
            let (stage, cx) = open(Stage::new(kind), cx);
            let change = |on, cx: &mut VisualTestContext| {
                stage.update(cx, |stage, cx| {
                    *(if gone {
                        &mut stage.gone
                    } else {
                        &mut stage.disabled
                    }) = on;
                    stage.heard.clear();
                    cx.notify();
                });
                frames(cx, 1);
            };
            press(cx, 150., y(kind));
            drag(cx, [150., 200.], y(kind));
            change(true, cx);
            drag(cx, [200., 100.], y(kind));
            settle(kind, cx);
            change(false, cx);
            drag(cx, [100., 250.], y(kind));
            release(cx, 250., y(kind));
            settle(kind, cx);
            stage.read_with(cx, |stage, _| {
                assert!(stage.heard.is_empty(), "slider {kind}: {:?}", stage.heard)
            });
        }
    }
}

#[gpui::test]
fn keys_move_it_by_steps_and_to_the_ends(cx: &mut TestAppContext) {
    for kind in [0, 2, 3, 4, RULER] {
        let stage = Stage {
            value: None,
            range: [-20., 100., 10.],
            ..Stage::new(kind)
        };
        let (stage, cx) = open(stage, cx);
        cx.simulate_keystrokes("tab right down left left left left left home pagedown end");
        frames(cx, 1);
        stage.read_with(cx, |stage, _| {
            let expected = [50., 40., 30., 20., 10., 0., -10., -20., -20., 100.];
            assert_eq!(stage.heard, expected, "slider {kind}");
            assert!(stage.heard[5].is_sign_positive());
        });
        settle(kind, cx);
    }
}

#[gpui::test]
fn no_setting_breaks_it(cx: &mut TestAppContext) {
    let ranges = [
        [5., 5., 1.],
        [10., 0., 1.],
        [0., 100., 0.],
        [0., 10., 4.],
        [0., 1., 1e-7],
        [0., 1e12, 1.],
        [-1., 1., f64::INFINITY],
    ];
    for kind in 0..=RULER {
        for range in ranges {
            for (value, width) in [(Some(f64::NAN), 300.), (Some(1e300), 6.), (None, 0.)] {
                let stage = Stage {
                    value,
                    range,
                    width,
                    ..Stage::new(kind)
                };
                let (stage, cx) = open(stage, cx);
                press(cx, 3., y(kind));
                drag(cx, [3., 200.], y(kind));
                release(cx, 200., y(kind));
                cx.simulate_keystrokes("right pageup home");
                frames(cx, 3);
                stage.read_with(cx, |stage, _| {
                    assert!(
                        stage.heard.iter().all(|value| value.is_finite()),
                        "{range:?}"
                    )
                });
            }
        }
    }
}

#[gpui::test]
fn a_screen_reader_hears_that_it_is_disabled(cx: &mut TestAppContext) {
    let slider = || RangeSlider::new("a").aria_label("Volume").disabled(true);
    let tree = crate::aria::testing::read(cx, slider);
    assert!(tree.starts_with("Slider \"Volume\" disabled"), "{tree}");
}
