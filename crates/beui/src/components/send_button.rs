//! Send button.

pub use crate::shared::pill::ButtonHandle;

use crate::work::{Work, work};
use crate::{
    Transform,
    motion::{SPRING_SWAP, keyframes},
    prelude::*,
    shared::pill::{self, Action, EXIT, FADE, Face, Look, Pill, Shape, pill_button},
    vector::{Placement, SvgPath, drawing},
};
use gpui::{Entity, Task};
use std::{fmt::Debug, rc::Rc, time::Duration};

type OnSend = Rc<dyn Fn(&mut Window, &mut App) -> Work>;

/// A send you can watch go: the paper plane winds up and takes off with a contrail, dots bounce
/// while it sends, a check pops in for Sent, and the plane flies back in.
///
/// ```
/// # use beui::{prelude::*, send_button::SendButton};
/// SendButton::new("send").on_send(|_, cx| {
///     cx.background_spawn(async { std::fs::write("outbox.txt", "Hello") })
/// });
/// ```
#[derive(IntoElement)]
pub struct SendButton {
    pill: Pill,
    on_send: Option<OnSend>,
    handle: Option<ButtonHandle>,
    labels: SendButtonLabels,
}

/// The words of a [`SendButton`].
#[derive(Clone, Debug, PartialEq)]
pub struct SendButtonLabels {
    /// The text before a press, "Send" by default. Also the button's name for assistive technology.
    pub send: SharedString,
    /// The text while the task runs, "Sending" by default.
    pub sending: SharedString,
    /// The text for 1.8 seconds after the task worked, "Sent" by default.
    pub sent: SharedString,
}

impl Default for SendButtonLabels {
    fn default() -> Self {
        Self {
            send: "Send".into(),
            sending: "Sending".into(),
            sent: "Sent".into(),
        }
    }
}

impl SendButton {
    /// `id` is unique among its siblings. Without [`on_send`](Self::on_send) a press only plays the
    /// animation.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            pill: Pill::new(id),
            on_send: None,
            handle: None,
            labels: SendButtonLabels::default(),
        }
    }

    /// Runs the send. Sending shows until the task is done, and for a second at least so that the
    /// flight reads. If the task fails the button is ready again at once, without Sent. The task
    /// goes on if the button disappears. Return `Task::ready(Ok::<_, ()>(()))` when there is nothing
    /// to wait for.
    pub fn on_send<E: Debug + 'static>(
        mut self,
        handler: impl Fn(&mut Window, &mut App) -> Task<Result<(), E>> + 'static,
    ) -> Self {
        self.on_send = Some(Rc::new(move |window, cx| work(handler(window, cx))));
        self
    }

    /// Lets code press the button, with a handle that you keep. See [`ButtonHandle`].
    pub fn handle(mut self, handle: &ButtonHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }
}

pill_button!(
    SendButton,
    SendButtonLabels,
    "Plays a swish as the plane leaves and a chime once sent."
);

const SENDING: Duration = Duration::from_millis(1000);
const SENT: Duration = Duration::from_millis(1800);
const DRAW: Transition = Transition::tween(0.28, Ease::OUT).delay(0.08);
const LAUNCH_SECONDS: f32 = 0.55;
/// When the wind-up ends and the flight begins.
const WOUND_UP: f32 = 0.22;
const TRAIL_SECONDS: f32 = 0.8;
/// The contrail starts as the plane leaves the wind-up.
const TRAIL_DELAY: f32 = 0.14;
const TRAIL: &str = "M14 26 Q 22 22 40 4";
/// The dots wait for the plane to clear the pill.
const DOTS_DELAY: f32 = 0.32;
const DOTS_STAGGER: f32 = 0.12;
const BOUNCE_SECONDS: f32 = 0.6;
const BOUNCE_REST: f32 = 0.1;
const PLANE: Icon = Icon::new(&["M21 3L10.5 13.5", "M21 3l-6.5 18-4-7.5L3 9.5 21 3z"]);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Idle,
    Sending,
    Sent,
}

#[derive(Default)]
struct State {
    phase: Phase,
    /// How often it has sent, each of which leaves a contrail.
    flights: usize,
}

fn send(
    state: &Entity<State>,
    on_send: Option<&OnSend>,
    sound: bool,
    window: &mut Window,
    cx: &mut App,
) {
    if state.read(cx).phase != Phase::Idle {
        return;
    }
    if sound {
        crate::sounds::NAVIGATE.play(cx);
    }
    state.update(cx, |state, cx| {
        state.phase = Phase::Sending;
        state.flights += 1;
        cx.notify();
    });
    let least = cx.background_executor().timer(SENDING);
    let work = on_send.map(|on_send| on_send(window, cx));
    let state = state.downgrade();
    // The button may be gone by the time any of this happens.
    let set = move |phase, cx: &mut App| {
        let set = state.update(cx, |state, cx| {
            state.phase = phase;
            cx.notify();
        });
        set.is_ok()
    };
    cx.spawn(async move |cx| {
        if let Some(work) = work
            && work.await.is_err()
        {
            cx.update(|cx| set(Phase::Idle, cx));
            return;
        }
        least.await;
        let there = cx.update(|cx| {
            let there = set(Phase::Sent, cx);
            if there && sound {
                crate::sounds::SUCCESS.play(cx);
            }
            there
        });
        if there {
            cx.background_executor().timer(SENT).await;
            cx.update(|cx| set(Phase::Idle, cx));
        }
    })
    .detach();
}

impl RenderOnce for SendButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.pill.id.clone();
        window.with_id(id, |window| {
            let state = window.use_keyed_state("state", cx, |_, _| State::default());
            let State { phase, flights } = *state.read(cx);
            let pointer = pointer("pointer", window, cx);
            let look = if phase == Phase::Sent {
                Look::tinted(cx)
            } else {
                Look::solid(self.pill.hovered(&pointer), cx)
            };
            let icon = icon(phase, flights, window, cx);
            let labels = self.labels;
            let word = match phase {
                Phase::Idle => labels.send,
                Phase::Sending => labels.sending,
                Phase::Sent => labels.sent,
            };

            let (sound, on_send) = (self.pill.sound, self.on_send);
            let press: Action = Rc::new(move |window, cx| {
                send(&state, on_send.as_ref(), sound, window, cx);
            });
            if let Some(handle) = &self.handle {
                let ready = phase == Phase::Idle && !self.pill.disabled;
                handle.set(ready.then(|| press.clone()));
            }
            let shape = Shape {
                height: 36.,
                look,
                press: if phase == Phase::Idle { 0.95 } else { 1. },
                gap: false,
            };
            let row = div()
                .flex()
                .items_center()
                .h_full()
                .pl_3()
                .pr_2p5()
                .child(icon)
                .child(pill::word(word.clone()));
            self.pill.busy(phase == Phase::Sending).show(
                pointer,
                shape,
                press,
                window,
                cx,
                |button| {
                    // The pill cuts the plane off, so it leaves and comes back through the edge.
                    let row = effect(row).rounded(px(17.));
                    let row = if flights > 0 { row.clip() } else { row };
                    button.aria_label(word).child(row)
                },
            )
        })
    }
}

/// The plane, the dots or the check, and the contrail behind them.
fn icon(
    phase: Phase,
    flights: usize,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let still = motion::reduced_motion(cx);
    // Only the plane leaves for the dots.
    let exit = if phase == Phase::Sending && !still {
        Transition::tween(LAUNCH_SECONDS, Ease::LINEAR)
    } else {
        EXIT
    };
    let trail = (flights > 0 && !still)
        .then(|| trail(flights, window, cx))
        .flatten();
    let faces = pill::faces(phase, exit, window, cx);
    let faces: Vec<_> = faces
        .into_iter()
        .map(|face| {
            let icon = window.with_id(face.key as usize, |window| match face.key {
                Phase::Idle => plane(&face, still, window, cx).into_any_element(),
                Phase::Sending => dots(&face, still, window, cx).into_any_element(),
                Phase::Sent => pill::done(&face, DRAW, window, cx).into_any_element(),
            });
            div().cover().child(icon)
        })
        .collect();
    div()
        .relative()
        .flex_none()
        .size_4()
        .children(trail)
        .children(faces)
}

/// Where the plane is at `t` of its take-off: right, down and turned.
fn launch(t: f32) -> [f32; 3] {
    const WIND_UP: [f32; 3] = [-2., 2., -12.];
    if t < WOUND_UP {
        keyframes(&[[0.; 3], WIND_UP], &[], Ease::OUT, t / WOUND_UP)
    } else {
        let t = (t - WOUND_UP) / (1. - WOUND_UP);
        keyframes(&[WIND_UP, [30., -30., 0.]], &[], Ease::IN, t)
    }
}

fn plane(
    face: &Face<Phase>,
    still: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    if still {
        let opacity = face.travel("opacity", [0., 1., 0.], FADE, window, cx);
        return effect(PLANE.size_4()).opacity(opacity);
    }
    let run_for = Some(if face.open { 0. } else { LAUNCH_SECONDS });
    let t = motion::elapsed("launch", face.open, run_for, window, cx) / LAUNCH_SECONDS;
    let start = face.start([-18., 18., 0.], [0.; 3]);
    let shown = face.start(0., 1.);
    let gone = if t < WOUND_UP {
        1.
    } else {
        1. - Ease::IN.at((t - WOUND_UP) / (1. - WOUND_UP))
    };
    let ((pose, spring), (opacity, fade)) = if face.open {
        (([0.; 3], SPRING_SWAP), (1., FADE))
    } else {
        ((launch(t), Transition::NONE), (gone, Transition::NONE))
    };
    let [x, y, turn] = animated_from("pose", start, pose, spring, window, cx);
    let opacity = animated_from("opacity", shown, opacity, fade, window, cx);
    effect(PLANE.size_4())
        .transform(Transform::new().translate(x, y).rotate(turn))
        .opacity(opacity)
}

/// Three dots that bounce in a wave.
fn dots(
    face: &Face<Phase>,
    still: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let delay = if still { 0. } else { DOTS_DELAY };
    let opacity = face.travel("opacity", [0., 1., 0.], FADE.delay(delay), window, cx);
    let seconds = if still {
        0.
    } else {
        motion::elapsed("bounce", (), None, window, cx)
    };
    let dots = drawing(move |bounds, window, _| {
        let color = window.text_style().color;
        for dot in 0..3 {
            let passed = (seconds - DOTS_DELAY - dot as f32 * DOTS_STAGGER).max(0.);
            let t = (passed % (BOUNCE_SECONDS + BOUNCE_REST)) / BOUNCE_SECONDS;
            let up = keyframes(&[0., -3., 0.], &[], Ease::IN_OUT, t);
            let at = point(px(3. + 5. * dot as f32), px(8. + up));
            SvgPath::parse("M-1 0a1 1 0 1 0 2 0a1 1 0 1 0-2 0Z").fill(
                Placement::at(bounds.origin + at, 1.5),
                color,
                window,
            );
        }
    });
    effect(dots.size_full()).opacity(opacity)
}

/// The line behind the plane, which draws itself and is then taken back from its tail. `None` once
/// that has happened.
fn trail(nth: usize, window: &mut Window, cx: &mut App) -> Option<impl IntoElement + use<>> {
    let run_for = TRAIL_DELAY + TRAIL_SECONDS;
    let passed = motion::elapsed(("trail", nth), (), Some(run_for), window, cx);
    if passed >= run_for {
        return None;
    }
    let t = ((passed - TRAIL_DELAY) / TRAIL_SECONDS).max(0.) * 2.;
    let (drawn, erased) = (Ease::IN.at(t), Ease::OUT.at(t - 1.));
    let line = drawing(move |bounds, window, _| {
        let color = alpha(window.text_style().color, 0.5 * (1. - erased));
        let stroke = pill::partly(1.5, drawn).trim(erased, drawn.max(0.001));
        SvgPath::parse(TRAIL).stroke(stroke, Placement::at(bounds.origin, 1.), color, window);
    });
    Some(line.absolute().size_10().left(px(-12.)).top(px(-12.)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Render, TestAppContext, VisualTestContext};

    #[test]
    fn the_plane_winds_up_before_it_leaves() {
        assert_eq!(launch(0.), [0.; 3]);
        assert_eq!(launch(WOUND_UP), [-2., 2., -12.]);
        assert_eq!(launch(1.), [30., -30., 0.]);
    }

    #[derive(Default)]
    struct Stage {
        handle: ButtonHandle,
        /// How long the work takes, and whether it fails.
        work: (u64, bool),
        starts: usize,
        /// Whether the work has come to its end.
        ended: bool,
        gone: bool,
    }

    impl Render for Stage {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let gone = self.gone;
            let this = cx.entity();
            let button = SendButton::new("button")
                .handle(&self.handle)
                .on_send(move |_, cx| {
                    let (takes, fails) = this.update(cx, |this, _| {
                        this.starts += 1;
                        this.work
                    });
                    let work = cx.background_executor().timer(Duration::from_millis(takes));
                    let this = this.clone();
                    cx.spawn(async move |cx| {
                        work.await;
                        this.update(cx, |this, _| this.ended = true);
                        if fails {
                            return Err(std::io::Error::other("no"));
                        }
                        Ok(())
                    })
                });
            div().children((!gone).then_some(button))
        }
    }

    /// Presses it three times at once and waits. Returns whether it can be pressed again, and how
    /// often the work started.
    fn press(work: (u64, bool), wait: u64, cx: &mut TestAppContext) -> (bool, usize) {
        cx.update(crate::init);
        let handle = ButtonHandle::default();
        let (stage, cx) = cx.add_window_view(|_, _| Stage {
            handle: handle.clone(),
            work,
            ..Default::default()
        });
        cx.update(|window, cx| {
            for _ in 0..3 {
                handle.press(window, cx);
            }
        });
        pass(wait, cx);
        (
            handle.is_ready(),
            stage.read_with(cx, |stage, _| stage.starts),
        )
    }

    /// Runs the clock for `ms`, a frame at a time.
    fn pass(ms: u64, cx: &mut VisualTestContext) {
        for _ in 0..ms.div_ceil(16) {
            cx.executor().advance_clock(Duration::from_millis(16));
            cx.update(|window, cx| window.simulate_next_frame(cx));
            cx.run_until_parked();
        }
    }

    #[gpui::test]
    fn sends_once_and_waits_for_the_task(cx: &mut TestAppContext) {
        assert_eq!(press((5000, false), 4900, cx), (false, 1));
        assert_eq!(press((5000, false), 6700, cx), (false, 1));
        assert_eq!(press((5000, false), 6900, cx), (true, 1));
        // A quick one still shows for a second.
        assert_eq!(press((0, false), 2700, cx), (false, 1));
        assert_eq!(press((0, false), 2900, cx), (true, 1));
    }

    #[gpui::test]
    fn a_failed_send_can_be_repeated_at_once(cx: &mut TestAppContext) {
        assert_eq!(press((100, true), 150, cx), (true, 1));
    }
    #[gpui::test]
    fn the_work_goes_on_when_the_button_disappears(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let handle = ButtonHandle::default();
        let (stage, cx) = cx.add_window_view(|_, _| Stage {
            handle: handle.clone(),
            work: (500, false),
            ..Default::default()
        });
        cx.update(|window, cx| handle.press(window, cx));
        pass(100, cx);
        stage.update(cx, |stage, cx| {
            stage.gone = true;
            cx.notify();
        });
        pass(5000, cx);
        assert!(stage.read_with(cx, |stage, _| stage.ended));
        // Nothing is left to press.
        assert!(!handle.is_ready());
        cx.update(|window, cx| handle.press(window, cx));
        assert_eq!(stage.read_with(cx, |stage, _| stage.starts), 1);
    }

    #[gpui::test]
    fn a_handle_lets_go_of_a_button_that_was_never_pressed(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let handle = ButtonHandle::default();
        let (stage, cx) = cx.add_window_view(|_, _| Stage {
            handle: handle.clone(),
            ..Default::default()
        });
        pass(32, cx);
        assert!(handle.is_ready());
        stage.update(cx, |stage, cx| {
            stage.gone = true;
            cx.notify();
        });
        pass(32, cx);
        assert!(!handle.is_ready());
    }

    #[gpui::test]
    fn a_screen_reader_knows_a_disabled_button(cx: &mut TestAppContext) {
        let tree = crate::aria::testing::read(cx, || SendButton::new("send").disabled(true));
        assert!(tree.contains(r#"Button "Send" disabled"#), "{tree}");
    }
}
