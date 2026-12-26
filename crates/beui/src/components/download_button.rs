//! Download button.

pub use crate::shared::pill::ButtonHandle;

use crate::work::{Work, work};
use crate::{
    Transform,
    motion::{SPRING_GLIDE, SPRING_PRESS, SPRING_SWAP, keyframes},
    prelude::*,
    shader,
    shared::pill::{self, Action, EXIT, FADE, Look, Pill, Shape, pill_button},
    text_morph::TextMorph,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{AppContext, Entity, Role, Task, WeakEntity};
use std::{fmt::Debug, rc::Rc, time::Duration};

type OnDownload = Rc<dyn Fn(DownloadProgress, &mut Window, &mut App) -> Work>;

/// A download where the whole button is the progress bar. Colour sweeps across it, the label
/// changes colour as the fill passes, and once it is done the pill folds into a round badge with a
/// check before it opens back into the button.
///
/// ```
/// # use beui::{download_button::DownloadButton, prelude::*};
/// # async fn read_chunk(nth: usize) -> std::io::Result<()> { Ok(()) }
/// DownloadButton::new("download").on_download(|progress, _, cx| {
///     cx.spawn(async move |cx| {
///         for chunk in 0..20 {
///             read_chunk(chunk).await?;
///             progress.report((chunk + 1) as f32 / 20., cx);
///         }
///         Ok::<_, std::io::Error>(())
///     })
/// });
/// ```
#[derive(IntoElement)]
pub struct DownloadButton {
    pill: Pill,
    on_download: Option<OnDownload>,
    handle: Option<ButtonHandle>,
    labels: DownloadButtonLabels,
}

/// The words of a [`DownloadButton`].
#[derive(Clone, Debug, PartialEq)]
pub struct DownloadButtonLabels {
    /// Shown while it waits to be pressed, "Download" by default.
    pub download: SharedString,
    /// Shown before the percentage while the download runs, "Downloading" by default.
    pub downloading: SharedString,
    /// Read out by screen readers when the download is done, "Downloaded" by default. The button
    /// shows only a check then.
    pub downloaded: SharedString,
    /// Names the progress for screen readers, "Download progress" by default.
    pub progress: SharedString,
}

impl Default for DownloadButtonLabels {
    fn default() -> Self {
        Self {
            download: "Download".into(),
            downloading: "Downloading".into(),
            downloaded: "Downloaded".into(),
            progress: "Download progress".into(),
        }
    }
}

/// Tells a [`DownloadButton`] how far its download is.
#[derive(Clone)]
pub struct DownloadProgress {
    state: WeakEntity<State>,
    /// The download it belongs to.
    run: usize,
}

impl DownloadProgress {
    /// Moves the fill to `progress`, from 0 to 1. Does nothing once the download is over or the
    /// button is gone.
    pub fn report(&self, progress: f32, cx: &mut impl AppContext) {
        self.state
            .update(cx, |state, cx| {
                if state.run == self.run && state.phase == Phase::Downloading {
                    // Zero of zero bytes is not a number.
                    state.progress = if progress.is_nan() {
                        0.
                    } else {
                        progress.clamp(0., 1.)
                    };
                    cx.notify();
                }
            })
            .ok();
    }
}

impl DownloadButton {
    /// `id` is unique among its siblings: the state of the download is kept under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            pill: Pill::new(id),
            on_download: None,
            handle: None,
            labels: DownloadButtonLabels::default(),
        }
    }

    /// Runs the download, which says how far it is through the [`DownloadProgress`] it is given.
    /// The check shows once the task is done. If the task fails the button is ready again at once,
    /// without the check. The task goes on if the button disappears. Without this a press does
    /// nothing.
    pub fn on_download<E: Debug + 'static>(
        mut self,
        handler: impl Fn(DownloadProgress, &mut Window, &mut App) -> Task<Result<(), E>> + 'static,
    ) -> Self {
        self.on_download = Some(Rc::new(move |progress, window, cx| {
            work(handler(progress, window, cx))
        }));
        self
    }

    /// Lets code press the button. The handle does nothing while the button is disabled or busy.
    pub fn handle(mut self, handle: &ButtonHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }
}

pill_button!(
    DownloadButton,
    DownloadButtonLabels,
    "Plays a tap on start and a chime when done."
);

/// The pill, and the round badge it folds into.
const WIDE: f32 = 192.;
const ROUND: f32 = 40.;
const DONE: Duration = Duration::from_millis(1300);
const DRAIN: Transition = Transition::tween(0.3, Ease::OUT);
/// The check pops in a beat after the pill has folded.
const DRAW: Transition = Transition::tween(0.32, Ease::OUT).delay(0.22);
const POP: Transition = SPRING_PRESS.delay(0.18);
/// An arrow keeps dropping into the tray while it works.
const DROP_SECONDS: f32 = 0.9;
const DROP_TIMES: [f32; 3] = [0., 0.6, 1.];
/// How far the stripes drift in a second.
const DRIFT: f32 = 16. / 0.7;
/// After this far they look the same again. beUI restarts them after 16px, which shows as a jump.
const PERIOD: f32 = 8. * std::f32::consts::SQRT_2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Idle,
    Downloading,
    Done,
}

#[derive(Default)]
struct State {
    phase: Phase,
    /// How often it has been started. A new run begins with an empty fill.
    run: usize,
    progress: f32,
    /// Whether the last run failed, so that its colour goes at once instead of draining.
    failed: bool,
    /// The time until the badge opens.
    timer: Option<Task<()>>,
}

fn download(
    state: &Entity<State>,
    on_download: Option<&OnDownload>,
    sound: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(on_download) = on_download else {
        return;
    };
    if state.read(cx).phase != Phase::Idle {
        return;
    }
    if sound {
        crate::sounds::TAP.play(cx);
    }
    let run = state.update(cx, |state, cx| {
        *state = State {
            phase: Phase::Downloading,
            run: state.run + 1,
            ..State::default()
        };
        cx.notify();
        state.run
    });
    let state = state.downgrade();
    let progress = DownloadProgress {
        state: state.clone(),
        run,
    };
    let work = on_download(progress, window, cx);
    cx.spawn(async move |cx| {
        let failed = work.await.is_err();
        // The button may be gone by now.
        state
            .update(cx, |state, cx| {
                state.failed = failed;
                if failed {
                    state.phase = Phase::Idle;
                } else {
                    state.phase = Phase::Done;
                    state.progress = 1.;
                    if sound {
                        crate::sounds::SUCCESS.play(cx);
                    }
                    state.timer = Some(cx.spawn(async move |state, cx| {
                        cx.background_executor().timer(DONE).await;
                        state
                            .update(cx, |state, cx| {
                                state.phase = Phase::Idle;
                                cx.notify();
                            })
                            .ok();
                    }));
                }
                cx.notify();
            })
            .ok();
    })
    .detach();
}

impl RenderOnce for DownloadButton {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        // The fill and the badge depend on the width it moves between.
        self.pill.style.size.width = None;
        let id = self.pill.id.clone();
        window.with_id(id, |window| {
            let state = window.use_keyed_state("state", cx, |_, _| State::default());
            let &State {
                phase,
                run,
                progress,
                failed,
                ..
            } = state.read(cx);
            let still = motion::reduced_motion(cx);
            let pointer = pointer("pointer", window, cx);
            let hovered = phase == Phase::Idle && self.pill.hovered(&pointer);
            let look = Look {
                border: theme.border,
                background: if hovered {
                    alpha(theme.muted, 0.6)
                } else {
                    theme.background
                },
                color: theme.foreground,
            };
            let instant = |transition| if still { Transition::NONE } else { transition };
            let width = if phase == Phase::Done { ROUND } else { WIDE };
            let width = animated("width", width, instant(SPRING_SWAP), window, cx);
            // The border is outside of everything in it.
            let inside = (width - 2.).max(0.);

            let labels = self.labels;
            let label = match phase {
                Phase::Idle => &labels.download,
                Phase::Downloading => &labels.downloading,
                Phase::Done => &labels.downloaded,
            };
            let content = Content {
                phase,
                run,
                percent: (progress * 100.).round() as u32,
                label: label.clone(),
            };
            let reached = instant(SPRING_GLIDE);
            let reached = animated(("progress", run), progress, reached, window, cx);
            let fill = Fill {
                working: phase == Phase::Downloading,
                reached,
                width: inside,
            };
            let shown = f32::from(u8::from(phase != Phase::Idle));
            let drain = if phase == Phase::Idle && !failed {
                DRAIN
            } else {
                Transition::NONE
            };
            let shown = animated("fill", shown, drain, window, cx);
            let fill = fill.paint(&theme, window, cx);
            let layer = (shown > 0.).then(|| {
                let content = div()
                    .absolute()
                    .left_0()
                    .top_0()
                    .h_full()
                    .w(px(inside))
                    .child(content.clone().element("filled"));
                let content = div()
                    .absolute()
                    .left_0()
                    .top_0()
                    .h_full()
                    .w(px((inside * reached).clamp(0., inside)))
                    .overflow_hidden()
                    .child(content);
                let layer = div()
                    .size_full()
                    .text_color(theme.primary_foreground)
                    .child(fill)
                    .child(content);
                div().cover().child(effect(layer).opacity(shown))
            });
            let check = check(phase == Phase::Done, window, cx);
            let inside = div()
                .size_full()
                .child(content.element("content"))
                .children(layer)
                .children(check.map(|check| check.text_color(theme.primary_foreground)));
            let inside = effect(inside).rounded(px(19.));
            let inside = if run > 0 { inside.clip() } else { inside };
            let said = if phase == Phase::Done {
                labels.downloaded.clone()
            } else {
                SharedString::default()
            };
            let bar = (phase == Phase::Downloading).then(|| {
                div()
                    .id("bar")
                    .absolute()
                    .size(px(1.))
                    .role(Role::ProgressIndicator)
                    .aria_label(labels.progress.clone())
                    .aria_min_numeric_value(0.)
                    .aria_max_numeric_value(100.)
                    .aria_numeric_value(f64::from((progress * 100.).round()))
            });

            let name = label.clone();
            let (sound, on_download) = (self.pill.sound, self.on_download);
            let press: Action = Rc::new(move |window, cx| {
                download(&state, on_download.as_ref(), sound, window, cx);
            });
            if let Some(handle) = &self.handle {
                let ready = phase == Phase::Idle && !self.pill.disabled;
                handle.set(ready.then(|| press.clone()));
            }
            let shape = Shape {
                height: 40.,
                look,
                press: if phase == Phase::Idle { 0.96 } else { 1. },
                gap: false,
            };
            self.pill.busy(phase == Phase::Downloading).show(
                pointer,
                shape,
                press,
                window,
                cx,
                |button| {
                    button
                        .w(px(width))
                        .aria_label(name)
                        .child(div().cover().child(inside))
                        .children(bar)
                        .child(pill::announcement(said))
                },
            )
        })
    }
}

/// The colour over the button as far as the download is, with drifting stripes and a bright edge.
struct Fill {
    working: bool,
    reached: f32,
    width: f32,
}

const FILL: &str = "
fn over(top: vec3<f32>, a: f32, below: vec3<f32>) -> vec3<f32> {
    return mix(below, top, a);
}

fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    let edge = uniforms[2].x;
    let drift = uniforms[2].y;
    let covered = clamp((edge - p.x) / px + 0.5, 0.0, 1.0);
    // `repeating-linear-gradient(-45deg, transparent 0 6px, stripe 6px 8px)` over a box that is
    // 16px wider on either side.
    let toward = vec2<f32>(-0.70710678, -0.70710678);
    let line = (size.x + 32.0 + size.y) * 0.70710678;
    let q = p + vec2<f32>(drift, 0.0) - size * 0.5;
    let along = dot(q, toward) + line * 0.5;
    let within = along - floor(along / 8.0) * 8.0;
    let striped = select(0.0, uniforms[1].a, within >= 6.0);
    let glow = clamp((p.x - edge + 40.0) / 40.0, 0.0, 1.0) * uniforms[2].z;
    var color = over(uniforms[1].rgb, striped, uniforms[0].rgb);
    color = over(vec3<f32>(1.0), glow, color);
    let a = uniforms[0].a * covered;
    return vec4<f32>(color * a, a);
}";

impl Fill {
    fn paint(
        self,
        theme: &crate::Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let shown = f32::from(u8::from(self.working));
        let shown = animated("light", shown, FADE, window, cx);
        let drifting = self.working && !motion::reduced_motion(cx);
        let run_for = if drifting { None } else { Some(0.) };
        let seconds = motion::elapsed("drift", self.working, run_for, window, cx);
        let (drift, back) = if drifting {
            ((seconds * DRIFT) % PERIOD, Transition::NONE)
        } else {
            (0., FADE)
        };
        let drift = animated("drifted", drift, back, window, cx);
        let stripes = if motion::reduced_motion(cx) {
            0.
        } else {
            0.12 * shown
        };
        let rgba = |color: Hsla| {
            let color = gpui::Rgba::from(color);
            [color.r, color.g, color.b, color.a]
        };
        let [r, g, b, a] = rgba(theme.primary_foreground);
        shader(FILL)
            .uniforms([
                rgba(theme.primary),
                [r, g, b, a * stripes],
                [self.reached * self.width, drift, 0.3 * shown, 0.],
            ])
            .cover()
    }
}

/// The icon, the label and the percentage. It is drawn twice: in ink on the button, and in white
/// on the fill, which cuts it off.
#[derive(Clone, IntoElement)]
struct Content {
    phase: Phase,
    run: usize,
    percent: u32,
    label: SharedString,
}

impl Content {
    fn element(self, id: &'static str) -> impl IntoElement {
        div()
            .id(id)
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(self)
    }
}

impl RenderOnce for Content {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let done = self.phase == Phase::Done;
        let fade = if done { FADE } else { FADE.delay(0.12) };
        let shown = f32::from(u8::from(!done));
        let shown = animated("shown", shown, fade, window, cx);
        let small = if done && !motion::reduced_motion(cx) {
            0.9
        } else {
            1.
        };
        let scale = animated("scale", small, fade, window, cx);
        let percent = (self.phase == Phase::Downloading).then(|| {
            let style = window.text_style();
            let zero = text("0").shape(&style, window);
            let zero = zero.clusters.last().map_or(0., |zero| zero.right);
            let shown = animated_from(("percent", self.run), 0., 1., FADE, window, cx);
            div()
                .flex_none()
                // `4ch`: a fixed slot, so that the label stays put as the number grows.
                .w(px(4. * zero))
                .opacity(shown)
                .child(text(format!("{}%", self.percent)).tabular().nowrap())
        });
        let content = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap_2()
            .child(tray(self.phase, window, cx))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap_1()
                    .child(TextMorph::new("label", self.label).centered(true))
                    .children(percent),
            );
        effect(content)
            .transform(Transform::new().scale(scale))
            .opacity(shown)
    }
}

/// The arrow over its tray. While it works the arrow keeps dropping in.
fn tray(phase: Phase, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let dropping = phase == Phase::Downloading && !motion::reduced_motion(cx);
    let run_for = if dropping { None } else { Some(0.) };
    let seconds = motion::elapsed("dropping", dropping, run_for, window, cx);
    let t = (seconds / DROP_SECONDS).fract();
    let (y, opacity, transition) = if dropping {
        (
            keyframes(&[-12., 0., 3.], &DROP_TIMES, Ease::IN, t),
            keyframes(&[0., 1., 0.], &DROP_TIMES, Ease::LINEAR, Ease::IN.at(t)),
            Transition::NONE,
        )
    } else {
        (0., 1., SPRING_PRESS)
    };
    let y = animated("y", y, transition, window, cx);
    let opacity = animated("opacity", opacity, transition, window, cx);
    let part = move |paths: &'static [&'static str], y: f32| {
        drawing(move |bounds, window, _| {
            let color = window.text_style().color;
            let mut at = Placement::fit(bounds, 24., 24.);
            at.origin.y += px(y * at.scale);
            for path in paths {
                SvgPath::parse(path).stroke(Stroke::round(2.), at, color, window);
            }
        })
        .size_full()
    };
    let arrow = part(&["M12 3v11", "M7.5 9.5L12 14l4.5-4.5"], y);
    div()
        .relative()
        .flex_none()
        .size_4()
        .overflow_hidden()
        .child(
            div()
                .cover()
                .child(part(&["M4 15v3a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-3"], 0.)),
        )
        .child(div().cover().child(effect(arrow).opacity(opacity)))
}

/// The badge's check, in the middle of the button.
fn check(done: bool, window: &mut Window, cx: &mut App) -> Option<gpui::Div> {
    let still = motion::reduced_motion(cx);
    let mut faces = pill::faces(done, EXIT, window, cx).into_iter();
    let face = faces.find(|face| face.key)?;
    let (scales, pop, draw, wait) = if still {
        ([1.; 3], Transition::NONE, Transition::NONE, 0.)
    } else {
        ([0.4, 1., 0.6], POP, DRAW, 0.16)
    };
    let scale = face.travel("check scale", scales, pop, window, cx);
    let fade = FADE.delay(wait);
    let opacity = face.travel("check opacity", [0., 1., 0.], fade, window, cx);
    let drawn = animated_from("check", 0., 1., draw, window, cx);
    let icon = pill::check(drawn).stroke_width(2.75).size_5();
    Some(
        div().cover().flex().items_center().justify_center().child(
            effect(icon)
                .transform(Transform::new().scale(scale))
                .opacity(opacity),
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Render, TestAppContext, VisualTestContext};

    struct Stage {
        handle: ButtonHandle,
        /// How long the work takes, and whether it fails.
        work: (u64, bool),
        starts: usize,
        ends: usize,
        shown: bool,
    }

    impl Render for Stage {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let this = cx.entity();
            let button = DownloadButton::new("button")
                .handle(&self.handle)
                .on_download(move |progress, _, cx| {
                    let (takes, fails) = this.update(cx, |this, _| {
                        this.starts += 1;
                        this.work
                    });
                    let work = cx.background_executor().timer(Duration::from_millis(takes));
                    let this = this.clone();
                    cx.spawn(async move |cx| {
                        work.await;
                        progress.report(0.9, cx);
                        this.update(cx, |this, _| this.ends += 1);
                        if fails {
                            return Err(std::io::Error::other("no"));
                        }
                        Ok(())
                    })
                });
            gpui::div().children(self.shown.then_some(button))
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
            starts: 0,
            ends: 0,
            shown: true,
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
    fn downloads_once_and_waits_for_the_task(cx: &mut TestAppContext) {
        assert_eq!(press((5000, false), 4900, cx), (false, 1));
        assert_eq!(press((5000, false), 6200, cx), (false, 1));
        assert_eq!(press((5000, false), 6400, cx), (true, 1));
    }

    #[gpui::test]
    fn a_failed_download_can_be_repeated_at_once(cx: &mut TestAppContext) {
        assert_eq!(press((100, true), 150, cx), (true, 1));
    }

    #[gpui::test]
    fn the_work_goes_on_without_the_button(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let handle = ButtonHandle::default();
        let (stage, cx) = cx.add_window_view(|_, _| Stage {
            handle: handle.clone(),
            work: (500, false),
            starts: 0,
            ends: 0,
            shown: true,
        });
        cx.update(|window, cx| handle.press(window, cx));
        pass(100, cx);
        stage.update(cx, |stage, cx| {
            stage.shown = false;
            cx.notify();
        });
        pass(1000, cx);
        assert_eq!(stage.read_with(cx, |stage, _| stage.ends), 1);
    }

    #[gpui::test]
    fn progress_only_counts_for_its_own_run(cx: &mut TestAppContext) {
        let state = cx.new(|_| State {
            phase: Phase::Downloading,
            run: 2,
            ..State::default()
        });
        let report = |run, progress, cx: &mut TestAppContext| {
            let state = state.downgrade();
            DownloadProgress { state, run }.report(progress, cx);
        };
        let mut after = |run, progress| {
            report(run, progress, cx);
            state.read_with(cx, |state, _| state.progress)
        };
        assert_eq!(after(2, 0.4), 0.4);
        assert_eq!(after(1, 0.9), 0.4);
        assert_eq!(after(2, 7.), 1.);
        assert_eq!(after(2, f32::NAN), 0.);
        state.update(cx, |state, _| state.phase = Phase::Idle);
        report(2, 0.5, cx);
        assert_eq!(state.read_with(cx, |state, _| state.progress), 0.);
    }
}
