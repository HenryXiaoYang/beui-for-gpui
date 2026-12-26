use super::*;
use gpui::{Context, Entity, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext};
use std::time::Duration;

struct Stage {
    path: &'static str,
    settled: usize,
}

impl Render for Stage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let stage = cx.entity();
        let icon = ParticleIcon::new(SvgPath::parse(self.path), "Shape");
        let morph = ParticleMorph::new("morph", icon)
            .on_settled(move |_, cx| stage.update(cx, |stage, _| stage.settled += 1));
        div().size_full().child(morph)
    }
}

const SQUARE: &str = "M4 4h16v16H4z";
const BAR: &str = "M2 10h20v4H2z";

/// Lets frames of 16ms pass, and says how many asked for another one.
fn wait(cx: &mut VisualTestContext, frames: usize) -> usize {
    (0..frames)
        .filter(|_| {
            cx.executor().advance_clock(Duration::from_millis(16));
            let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
            cx.run_until_parked();
            asked > 0
        })
        .count()
}

fn show(stage: &Entity<Stage>, cx: &mut VisualTestContext, path: &'static str) {
    stage.update(cx, |stage, cx| {
        stage.path = path;
        cx.notify();
    });
    cx.run_until_parked();
}

#[gpui::test]
fn the_dots_sleep_once_they_rest_and_say_so_once(cx: &mut TestAppContext) {
    cx.update(crate::init);
    let (stage, cx) = cx.add_window_view(|_, _| Stage {
        path: SQUARE,
        settled: 0,
    });
    cx.simulate_resize(size(px(400.), px(400.)));
    wait(cx, 4);
    assert_eq!(wait(cx, 10), 0, "at rest");

    show(&stage, cx, BAR);
    assert_eq!(wait(cx, 10), 10, "flying");
    show(&stage, cx, SQUARE);
    wait(cx, 300);
    assert_eq!(wait(cx, 10), 0, "at rest in the new shape");
    assert_eq!(stage.read_with(cx, |stage, _| stage.settled), 1);

    // A dot whose place is right under a resting pointer circles around it, as in beUI, so they
    // only sleep once it has left.
    let middle = point(px(200.), px(80.));
    cx.simulate_mouse_move(middle, None, Modifiers::default());
    assert_eq!(wait(cx, 5), 5, "pushed apart");
    cx.simulate_mouse_down(middle, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(middle, MouseButton::Left, Modifiers::default());
    assert_eq!(wait(cx, 5), 5, "thrown");
    cx.simulate_event(gpui::MouseExitEvent {
        position: point(px(-5.), px(80.)),
        ..Default::default()
    });
    wait(cx, 300);
    assert_eq!(wait(cx, 10), 0, "closed again");
    assert_eq!(stage.read_with(cx, |stage, _| stage.settled), 1);
}
