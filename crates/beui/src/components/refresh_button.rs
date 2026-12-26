//! Refresh button.

pub use crate::shared::pill::ButtonHandle;

use crate::work::{Work, work};
use crate::{
    Transform,
    motion::{SPRING_PRESS, keyframes},
    prelude::*,
    shared::pill::{self, Action, EXIT, FADE, Face, Look, Pill, Shape, pill_button},
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{Context, Entity, Task};
use std::{fmt::Debug, rc::Rc, time::Duration};

type OnRefresh = Rc<dyn Fn(&mut Window, &mut App) -> Work>;

/// A refresh whose arrows wind back and spin up into a breathing arc, then coast to land upright
/// and hand over to a check as Refresh morphs into Updated.
///
/// ```
/// # use beui::{prelude::*, refresh_button::RefreshButton};
/// RefreshButton::new("refresh").on_refresh(|_, cx| {
///     cx.background_spawn(async {
///         std::fs::read_to_string("feed.json")?;
///         Ok::<_, std::io::Error>(())
///     })
/// });
/// ```
#[derive(IntoElement)]
pub struct RefreshButton {
    pill: Pill,
    on_refresh: Option<OnRefresh>,
    handle: Option<ButtonHandle>,
    labels: RefreshButtonLabels,
}

/// The words of a [`RefreshButton`].
#[derive(Clone, Debug, PartialEq)]
pub struct RefreshButtonLabels {
    /// The text before a press, "Refresh" by default. Also the button's name for assistive
    /// technology.
    pub refresh: SharedString,
    /// The text while the refresh runs, "Refreshing" by default.
    pub refreshing: SharedString,
    /// The text for 1.6 seconds after a refresh that worked, "Updated" by default.
    pub updated: SharedString,
}

impl Default for RefreshButtonLabels {
    fn default() -> Self {
        Self {
            refresh: "Refresh".into(),
            refreshing: "Refreshing".into(),
            updated: "Updated".into(),
        }
    }
}

impl RefreshButton {
    /// `id` is unique among its siblings. Without [`on_refresh`](Self::on_refresh) a press only
    /// plays the animation.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            pill: Pill::new(id),
            on_refresh: None,
            handle: None,
            labels: RefreshButtonLabels::default(),
        }
    }

    /// Runs the refresh. The arrows spin until the task is done, and for 1.1 seconds at least so
    /// that a quick refresh reads as one. If the task fails they come to rest and the button is
    /// ready again at once, without Updated. The task goes on if the button disappears. Return
    /// `Task::ready(Ok::<_, ()>(()))` when there is nothing to wait for.
    pub fn on_refresh<E: Debug + 'static>(
        mut self,
        handler: impl Fn(&mut Window, &mut App) -> Task<Result<(), E>> + 'static,
    ) -> Self {
        self.on_refresh = Some(Rc::new(move |window, cx| work(handler(window, cx))));
        self
    }

    /// Lets code press the button, with a handle that you keep. See [`ButtonHandle`].
    pub fn handle(mut self, handle: &ButtonHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }
}

pill_button!(
    RefreshButton,
    RefreshButtonLabels,
    "Plays a tap on refresh and a crisp select once updated."
);

const REFRESHING: Duration = Duration::from_millis(1100);
const UPDATED: Duration = Duration::from_millis(1600);
const DRAW: Transition = Transition::tween(0.28, Ease::OUT).delay(0.06);
/// A short pull back before it goes, like winding a cord.
const WIND_ANGLE: f32 = -40.;
const WIND_SECONDS: f32 = 0.18;
/// The first turn speeds up from rest. After that it turns evenly.
const SPIN_UP_SECONDS: f32 = 0.5;
const TURN_SECONDS: f32 = 0.6;
const SETTLE_SECONDS: f32 = 0.65;
const BREATHE_SECONDS: f32 = 1.1;
/// The arrowhead clicks back in when the spin has nearly stopped.
const HEAD_DELAY: f32 = 0.3;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Idle,
    Refreshing,
    Settling,
    Updated,
}

/// What turns the arrows. Each starts in the frame in which the one before has ended.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Spin {
    #[default]
    Rest,
    Wind {
        from: f32,
    },
    Up,
    Turn,
    Settle {
        from: f32,
        to: f32,
    },
}

impl Spin {
    /// The angle after `seconds` of it, and what comes next once it is over.
    fn at(self, seconds: f32) -> (f32, Option<Self>) {
        let (from, to, duration, ease, next) = match self {
            Self::Rest => return (0., None),
            Self::Turn => return (360. * (seconds / TURN_SECONDS).fract(), None),
            Self::Wind { from } => (from, WIND_ANGLE, WIND_SECONDS, Ease::OUT, Self::Up),
            Self::Up => (WIND_ANGLE, 360., SPIN_UP_SECONDS, Ease::IN, Self::Turn),
            Self::Settle { from, to } => (from, to, SETTLE_SECONDS, Ease::OUT, Self::Rest),
        };
        if seconds >= duration {
            return (to, Some(next));
        }
        (from + (to - from) * ease.at(seconds / duration), None)
    }

    /// Coasts from `angle` to stand upright, at least half a turn on.
    fn settle(angle: f32) -> Self {
        Self::Settle {
            from: angle,
            to: ((angle + 180.) / 360.).ceil() * 360.,
        }
    }
}

#[derive(Default)]
struct State {
    phase: Phase,
    spin: Spin,
    /// When `spin` began, on the clock of [`motion::now`].
    since: f64,
    angle: f32,
    timer: Option<Task<()>>,
}

impl State {
    fn spin(&mut self, spin: Spin, cx: &App) {
        self.spin = spin;
        self.since = motion::now(cx);
    }

    /// Moves the arrows. Returns whether they have just come to rest after a refresh.
    fn step(&mut self, cx: &App) -> bool {
        let (angle, next) = self.spin.at((motion::now(cx) - self.since) as f32);
        self.angle = angle;
        if let Some(next) = next {
            self.spin(next, cx);
        }
        self.phase == Phase::Settling && self.spin == Spin::Rest
    }

    fn show_updated(&mut self, sound: bool, cx: &mut Context<Self>) {
        self.phase = Phase::Updated;
        if sound {
            crate::sounds::SELECT.play(cx);
        }
        self.timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(UPDATED).await;
            this.update(cx, |this, cx| {
                this.phase = Phase::Idle;
                cx.notify();
            })
            .ok();
        }));
    }
}

fn refresh(
    state: &Entity<State>,
    on_refresh: Option<&OnRefresh>,
    sound: bool,
    window: &mut Window,
    cx: &mut App,
) {
    if state.read(cx).phase != Phase::Idle {
        return;
    }
    if sound {
        crate::sounds::TAP.play(cx);
    }
    state.update(cx, |state, cx| {
        state.phase = Phase::Refreshing;
        if !motion::reduced_motion(cx) {
            // It may still be coasting after a refresh that failed.
            let from = (state.angle + 180.).rem_euclid(360.) - 180.;
            state.spin(Spin::Wind { from }, cx);
        }
        cx.notify();
    });
    let least = cx.background_executor().timer(REFRESHING);
    let work = on_refresh.map(|on_refresh| on_refresh(window, cx));
    let state = state.downgrade();
    cx.spawn(async move |cx| {
        let failed = match work {
            Some(work) => work.await.is_err(),
            None => false,
        };
        if !failed {
            least.await;
        }
        // The button may be gone by now.
        state
            .update(cx, |state, cx| {
                state.phase = if failed { Phase::Idle } else { Phase::Settling };
                if state.spin != Spin::Rest {
                    state.step(cx);
                    state.spin(Spin::settle(state.angle), cx);
                }
                cx.notify();
            })
            .ok();
    })
    .detach();
}

impl RenderOnce for RefreshButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.pill.id.clone();
        window.with_id(id, |window| {
            let state = window.use_keyed_state("state", cx, |_, _| State::default());
            let sound = self.pill.sound;
            let (phase, angle) = state.update(cx, |state, cx| {
                if state.step(cx) {
                    state.show_updated(sound, cx);
                }
                if state.spin != Spin::Rest {
                    window.request_animation_frame();
                }
                (state.phase, state.angle)
            });
            let pointer = pointer("pointer", window, cx);
            let look = match phase {
                Phase::Updated => Look::tinted(cx),
                Phase::Idle => Look {
                    color: theme.foreground,
                    ..Look::quiet(self.pill.hovered(&pointer), cx)
                },
                _ => Look::quiet(false, cx),
            };
            let icon = icon(phase, angle, window, cx);
            let labels = self.labels;
            let word = match phase {
                Phase::Idle => labels.refresh,
                Phase::Updated => labels.updated,
                _ => labels.refreshing,
            };

            let on_refresh = self.on_refresh;
            let press: Action = Rc::new(move |window, cx| {
                refresh(&state, on_refresh.as_ref(), sound, window, cx);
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
            self.pill
                .busy(matches!(phase, Phase::Refreshing | Phase::Settling))
                .show(pointer, shape, press, window, cx, |button| {
                    button
                        .pl_3()
                        .pr_2p5()
                        .aria_label(word.clone())
                        .child(icon)
                        .child(pill::word(word))
                })
        })
    }
}

fn icon(phase: Phase, angle: f32, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let mut slot = div().relative().flex_none().size_4();
    for face in pill::faces(phase == Phase::Updated, EXIT, window, cx) {
        let icon = window.with_id(usize::from(face.key), |window| {
            if face.key {
                pill::done(&face, DRAW, window, cx).into_any_element()
            } else {
                arrows(&face, phase, angle, window, cx).into_any_element()
            }
        });
        slot = slot.child(div().cover().child(icon));
    }
    slot
}

/// The arrow around the circle. While it works its head tucks away and the arc breathes like a
/// spinner.
fn arrows(
    face: &Face<bool>,
    phase: Phase,
    angle: f32,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let still = motion::reduced_motion(cx);
    let working = phase == Phase::Refreshing && !still;
    let small = if still { 1. } else { 0.6 };
    let opacity = face.travel("opacity", [0., 1., 0.], FADE, window, cx);
    let scale = face.travel("scale", [small, 1., small], SPRING_PRESS, window, cx);

    let run_for = if working { None } else { Some(0.) };
    let passed = motion::elapsed("breathe", working, run_for, window, cx);
    let (arc, close) = if working {
        let t = ((passed - WIND_SECONDS).max(0.) / BREATHE_SECONDS).fract();
        let arc = keyframes(&[0.9, 0.3, 0.9], &[], Ease::IN_OUT, t);
        (arc, Transition::NONE)
    } else {
        (1., Transition::tween(0.3, Ease::OUT))
    };
    let arc = animated("arc", arc, close, window, cx);
    let (head, grow, fade) = if working {
        let tuck = Transition::tween(0.14, Ease::IN).delay(WIND_SECONDS);
        ([0.4, 0.], tuck, tuck)
    } else {
        let grow = SPRING_PRESS.delay(HEAD_DELAY);
        ([1., 1.], grow, FADE.delay(HEAD_DELAY))
    };
    let size = animated("head", head[0], grow, window, cx);
    let shown = animated("head shown", head[1], fade, window, cx);

    let icon = drawing(move |bounds, window, _| {
        let color = window.text_style().color;
        let at = Placement::fit(bounds, 24., 24.).rotated(angle);
        let ring = SvgPath::parse("M21 12a9 9 0 1 1-2.64-6.36L21 8");
        ring.stroke(pill::partly(2., arc), at, color, window);
        // `M21 3v5h-5`, grown from its corner.
        let reach = 5. * size;
        let head = SvgPath::builder()
            .move_to(21., 8. - reach)
            .line_to(21., 8.)
            .line_to(21. - reach, 8.)
            .build();
        let color = alpha(color, shown.clamp(0., 1.));
        head.stroke(Stroke::round(2. * size), at, color, window);
    });
    effect(icon.size_full())
        .transform(Transform::new().scale(scale))
        .opacity(opacity)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Render, TestAppContext, VisualTestContext};

    #[test]
    fn the_spin_winds_back_speeds_up_and_lands_upright() {
        let wind = Spin::Wind { from: 0. };
        assert_eq!(wind.at(0.), (0., None));
        assert_eq!(wind.at(WIND_SECONDS), (WIND_ANGLE, Some(Spin::Up)));
        assert_eq!(Spin::Up.at(SPIN_UP_SECONDS), (360., Some(Spin::Turn)));
        assert_eq!(Spin::Turn.at(TURN_SECONDS * 2.5).1, None);
        for angle in [-40., 0., 90., 180., 181., 359.] {
            let settle = Spin::settle(angle);
            let (end, next) = settle.at(SETTLE_SECONDS);
            assert_eq!((settle.at(0.).0, end % 360.), (angle, 0.));
            assert_eq!(next, Some(Spin::Rest));
            assert!(end - angle >= 180.);
        }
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
            let button = RefreshButton::new("button")
                .handle(&self.handle)
                .on_refresh(move |_, cx| {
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
    fn refreshes_once_and_waits_for_the_task(cx: &mut TestAppContext) {
        assert_eq!(press((5000, false), 7200, cx), (false, 1));
        assert_eq!(press((5000, false), 7400, cx), (true, 1));
        assert_eq!(press((0, false), 3200, cx), (false, 1));
        assert_eq!(press((0, false), 3500, cx), (true, 1));
    }

    #[gpui::test]
    fn a_failed_refresh_can_be_repeated_at_once(cx: &mut TestAppContext) {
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
}
