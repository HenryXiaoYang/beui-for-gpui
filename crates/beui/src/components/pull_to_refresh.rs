//! Pull to refresh.

use crate::work::Work;
use crate::{
    Transform,
    interaction::{DragPhase, draggable},
    motion::{MotionValue, keyframes},
    prelude::*,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{CursorStyle, ScrollHandle, Task};
use std::{fmt::Debug, rc::Rc};

type OnRefresh = Rc<dyn Fn(&mut Window, &mut App) -> Work>;

/// A scrolling area that refreshes its content when it is pulled down at the top.
///
/// The pull meets more resistance the further it goes. Letting go beyond the threshold starts a
/// refresh, and an indicator stays at the top until that has finished. Give it a height, and
/// style it as the scrolling element.
///
/// ```
/// # use beui::{pull_to_refresh::PullToRefresh, prelude::*};
/// PullToRefresh::new("feed")
///     .aria_label("Activity feed")
///     .h(px(480.))
///     .on_refresh(|_, cx| {
///         cx.background_spawn(async {
///             // Load what is new.
///             Ok::<_, std::io::Error>(())
///         })
///     })
///     .child(text("Nothing new"));
/// ```
#[derive(IntoElement)]
pub struct PullToRefresh {
    id: ElementId,
    on_refresh: Option<OnRefresh>,
    refreshing: bool,
    disabled: bool,
    threshold: f32,
    max_pull: f32,
    hold_distance: f32,
    pulling_label: SharedString,
    release_label: SharedString,
    refreshing_label: SharedString,
    aria_label: SharedString,
    scroll: Option<ScrollHandle>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl PullToRefresh {
    /// `id` is unique among its siblings. It fills the width of its parent and needs a height of
    /// its own, or there is nothing to scroll.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            on_refresh: None,
            refreshing: false,
            disabled: false,
            threshold: 76.,
            max_pull: 132.,
            hold_distance: 68.,
            pulling_label: "Pull to refresh".into(),
            release_label: "Release to refresh".into(),
            refreshing_label: "Refreshing".into(),
            aria_label: "Refreshable content".into(),
            scroll: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Called when the content is let go beyond the threshold. The refresh is over when the
    /// returned task is, and an error is logged. Dropping the element drops the task.
    pub fn on_refresh<E: Debug + 'static>(
        mut self,
        handler: impl Fn(&mut Window, &mut App) -> Task<Result<(), E>> + 'static,
    ) -> Self {
        self.on_refresh = Some(Rc::new(move |window, cx| {
            let refresh = handler(window, cx);
            Box::pin(async move {
                refresh
                    .await
                    .map_err(|error| log::error!("a refresh failed: {error:?}"))
            })
        }));
        self
    }

    /// Shows the indicator while a refresh runs that something else started.
    pub fn refreshing(mut self, refreshing: bool) -> Self {
        self.refreshing = refreshing;
        self
    }

    /// Turns off pulling. The content still scrolls, and [`refreshing`](Self::refreshing) still
    /// shows.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// How far the content has to move to refresh, in pixels. 76 by default, and at least 24.
    pub fn threshold(mut self, distance: impl Into<Pixels>) -> Self {
        self.threshold = f32::from(distance.into());
        self
    }

    /// How far the content can move at most, in pixels. 132 by default, and always at least 24
    /// more than the threshold.
    pub fn max_pull(mut self, distance: impl Into<Pixels>) -> Self {
        self.max_pull = f32::from(distance.into());
        self
    }

    /// Where the content waits during a refresh, in pixels. 68 by default, and at most the
    /// threshold.
    pub fn hold_distance(mut self, distance: impl Into<Pixels>) -> Self {
        self.hold_distance = f32::from(distance.into());
        self
    }

    /// Shown while a pull is short of the threshold, "Pull to refresh" by default.
    pub fn pulling_label(mut self, label: impl Into<SharedString>) -> Self {
        self.pulling_label = label.into();
        self
    }

    /// Shown while a pull is beyond the threshold, "Release to refresh" by default.
    pub fn release_label(mut self, label: impl Into<SharedString>) -> Self {
        self.release_label = label.into();
        self
    }

    /// Shown under the indicator during a refresh, "Refreshing" by default.
    pub fn refreshing_label(mut self, label: impl Into<SharedString>) -> Self {
        self.refreshing_label = label.into();
        self
    }

    /// Names the scrolling area for assistive technology, "Refreshable content" by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = label.into();
        self
    }

    /// Follows and controls the scrolling, such as for a header that sticks to the top.
    pub fn track_scroll(mut self, handle: &ScrollHandle) -> Self {
        self.scroll = Some(handle.clone());
        self
    }
}

impl ParentElement for PullToRefresh {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for PullToRefresh {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// How long the character takes for a round and a blink.
const LOOP: f32 = 0.9;
/// The calmer rhythm for reduced motion.
const PULSE: f64 = 1.2;
const LABEL_SWAP: Transition = Transition::tween(0.16, Ease::OUT);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Status {
    #[default]
    Idle,
    Pulling,
    Ready,
    Refreshing,
}

/// The distances in effect.
#[derive(Clone, Copy)]
struct Limits {
    threshold: f32,
    max: f32,
    hold: f32,
}

impl Limits {
    fn new(threshold: f32, max: f32, hold: f32) -> Self {
        let threshold = threshold.max(24.);
        Self {
            threshold,
            max: max.max(threshold + 24.),
            hold: hold.max(0.).min(threshold),
        }
    }

    /// Where the content is after the pointer moved by `distance`.
    fn resist(self, distance: f32) -> f32 {
        self.max * (1. - (-distance.max(0.) / self.max).exp())
    }

    fn status(self, y: f32) -> Status {
        if y >= self.threshold {
            Status::Ready
        } else {
            Status::Pulling
        }
    }
}

/// Sets off for `target`, unless it is on its way or there already.
fn go(value: &mut MotionValue, target: f32, transition: Transition, now: f64) {
    if value.target() != Some(target) {
        value.animate(target, transition, now);
    }
}

/// The pose of the character.
struct Buddy {
    bob: MotionValue,
    tilt: MotionValue,
    scale: MotionValue,
    orbit: MotionValue,
    eyes: MotionValue,
    /// When it started going round, and its scale then.
    round: Option<(f64, f32)>,
}

impl Default for Buddy {
    fn default() -> Self {
        Self {
            bob: MotionValue::new(0., 0.),
            tilt: MotionValue::new(0., 0.),
            scale: MotionValue::new(1., 0.),
            orbit: MotionValue::new(-35., 0.),
            eyes: MotionValue::new(1., 0.),
            round: None,
        }
    }
}

impl Buddy {
    /// Returns whether it is moving.
    fn step(&mut self, status: Status, now: f64) -> bool {
        if status == Status::Refreshing {
            self.round.get_or_insert((now, self.scale.get()));
        }
        if let Some((since, scale)) = self.round {
            let progress = ((now - since) / f64::from(LOOP)).fract() as f32;
            let at = |frames: &[f32]| keyframes(frames, &[], Ease::IN_OUT, progress);
            self.bob.set(at(&[0., -2., 0.]), now);
            self.tilt.set(at(&[-3., 3., -3.]), now);
            self.scale.set(at(&[scale, 1.]), now);
            self.orbit.set(at(&[0., 360.]), now);
            self.eyes.set(at(&[1., 1., 0.15, 1., 1.]), now);
        }
        if status == Status::Refreshing {
            return true;
        }
        self.round = None;
        let ready = status == Status::Ready;
        let pose = |ready_at: f32, rest: f32| if ready { ready_at } else { rest };
        [
            (&mut self.bob, 0.),
            (&mut self.tilt, 0.),
            (&mut self.scale, pose(1.08, 1.)),
            (&mut self.orbit, pose(0., -35.)),
            (&mut self.eyes, pose(1.18, 1.)),
        ]
        .into_iter()
        .fold(false, |moving, (value, target)| {
            go(value, target, motion::SPRING_SWAP, now);
            value.step(now);
            value.is_moving() || moving
        })
    }
}

struct Pull {
    held: bool,
    status: Status,
    /// Where the content is.
    y: MotionValue,
    buddy: Buddy,
    /// The refresh that a pull started.
    task: Option<Task<()>>,
}

impl Default for Pull {
    fn default() -> Self {
        Self {
            held: false,
            status: Status::Idle,
            y: MotionValue::new(0., 0.),
            buddy: Buddy::default(),
            task: None,
        }
    }
}

/// The value at `x` on a line through `points`, which stays level beyond them.
fn interpolate(points: &[(f32, f32)], x: f32) -> f32 {
    let mut last = points[0];
    for &(at, value) in points {
        if x <= at {
            let t = if at > last.0 {
                (x - last.0) / (at - last.0)
            } else {
                1.
            };
            return last.1 + (value - last.1) * t.max(0.);
        }
        last = (at, value);
    }
    last.1
}

impl RenderOnce for PullToRefresh {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let now = motion::now(cx);
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let limits = Limits::new(self.threshold, self.max_pull, self.hold_distance);
            let own_scroll = window.use_keyed_state("scroll", cx, |_, _| ScrollHandle::new());
            let scroll = self.scroll.unwrap_or_else(|| own_scroll.read(cx).clone());
            let state = window.use_keyed_state("pull", cx, |_, _| Pull::default());
            let (external, disabled) = (self.refreshing, self.disabled);
            let (y, status, moving, pose) = state.update(cx, |pull, _| {
                let refreshing = external || pull.task.is_some();
                let status = if refreshing {
                    Status::Refreshing
                } else {
                    pull.status
                };
                if refreshing {
                    go(&mut pull.y, limits.hold, motion::SPRING_PANEL, now);
                } else if !pull.held {
                    go(&mut pull.y, 0., motion::SPRING_PANEL, now);
                }
                if reduce && let Some(target) = pull.y.target() {
                    pull.y.jump(target, now);
                }
                pull.y.step(now);
                let moving = pull.buddy.step(status, now) | pull.y.is_moving();
                let buddy = &pull.buddy;
                let pose = [
                    buddy.bob.get(),
                    buddy.tilt.get(),
                    buddy.scale.get(),
                    buddy.orbit.get(),
                    buddy.eyes.get(),
                ];
                (pull.y.get(), status, moving, pose)
            });
            if moving {
                window.request_animation_frame();
            }

            let label = match status {
                Status::Refreshing => self.refreshing_label,
                Status::Ready => self.release_label,
                Status::Idle | Status::Pulling => self.pulling_label,
            };
            let label = status_label(status, label, reduce, window, cx);
            let marks = Marks::new(status, window, cx);
            let pulse = motion::elapsed_exact("pulse", status, Some(0.), window, cx) / PULSE;
            let indicator = (y > 0.).then(|| {
                let progress = (y / limits.threshold).min(1.);
                let transform = if reduce {
                    Transform::IDENTITY
                } else {
                    let [bob, tilt, scale, ..] = pose;
                    let stretch = interpolate(&[(0., 0.68), (0.55, 1.1), (1., 0.92)], progress);
                    // Around the feet, and what is inside of that around the middle.
                    Transform::new()
                        .translate(0., 18. - 7. * (1. - progress))
                        .scale_xy(1., stretch)
                        .rotate(-10. * (1. - progress))
                        .translate(0., -18. + bob)
                        .scale(scale)
                        .rotate(tilt)
                };
                let (orbit, eyes) = if reduce { (0., 1.) } else { (pose[3], pose[4]) };
                let opacity = if reduce && status == Status::Refreshing {
                    keyframes(
                        &[0.55, 1., 0.55],
                        &[],
                        Ease::LINEAR,
                        Ease::IN_OUT.at(pulse.fract() as f32),
                    )
                } else {
                    1.
                };
                let clear = |a| alpha(theme.background, a);
                let shade = |from, to| {
                    gpui::linear_gradient(
                        180.,
                        gpui::linear_color_stop(clear(from), 0.),
                        gpui::linear_color_stop(clear(to), 1.),
                    )
                };
                effect(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .h(px(68.))
                        .child(
                            div()
                                .cover()
                                .child(div().h(px(34.)).bg(shade(1., 0.95)))
                                .child(div().h(px(34.)).bg(shade(0.95, 0.))),
                        )
                        .child(
                            div()
                                .relative()
                                .size_full()
                                .flex()
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .gap_0p5()
                                .type_ratio(11.)
                                .medium()
                                .text_color(theme.muted_foreground)
                                .child(
                                    effect(marks.draw(orbit, eyes, &theme))
                                        .transform(transform)
                                        .opacity(opacity),
                                )
                                .child(label),
                        ),
                )
                .opacity(interpolate(
                    &[(0., 0.), (10., 0.45), (limits.threshold, 1.)],
                    y,
                ))
                .transform(Transform::new().scale(if reduce { 1. } else { 0.86 + 0.14 * progress }))
            });

            // GPUI puts text on whole device pixels, so the rest of the way is an effect.
            let shift = if reduce { 0. } else { y };
            let scale = window.scale_factor();
            let whole = (shift * scale).round() / scale;
            let mut root = div()
                .id(id)
                .relative()
                .w_full()
                .overflow_y_scroll()
                .track_scroll(&scroll)
                .bg(theme.background)
                .role(gpui::Role::Region)
                .aria_label(self.aria_label)
                .when(status == Status::Refreshing, |this| {
                    this.aria(|node| node.set_busy())
                })
                .cursor(match status {
                    _ if disabled => CursorStyle::Arrow,
                    Status::Idle => CursorStyle::OpenHand,
                    Status::Pulling | Status::Ready => CursorStyle::ClosedHand,
                    Status::Refreshing => CursorStyle::Arrow,
                })
                .child(
                    effect(
                        div()
                            .relative()
                            .top(px(whole))
                            .min_h_full()
                            .bg(theme.background)
                            .children(self.children),
                    )
                    .transform(Transform::new().translate(0., shift - whole)),
                )
                .children(indicator);
            root.style().refine(&self.style);
            let on_refresh = self.on_refresh;
            draggable("drag", root, window, cx, move |event, window, cx| {
                let now = motion::now(cx);
                let blocked = disabled || external || state.read(cx).task.is_some();
                if event.phase == DragPhase::Start {
                    let held = !blocked && scroll.offset().y >= px(0.);
                    state.update(cx, |pull, _| pull.held = held);
                    return;
                }
                if !state.read(cx).held {
                    return;
                }
                if event.phase == DragPhase::Move {
                    let (dx, dy) = (f32::from(event.offset.x), f32::from(event.offset.y));
                    if !blocked && dy >= 0. && dx.abs() <= dy {
                        state.update(cx, |pull, cx| {
                            pull.y.set(limits.resist(dy), now);
                            pull.status = limits.status(pull.y.get());
                            cx.notify();
                        });
                    }
                    return;
                }
                let refresh = state.update(cx, |pull, cx| {
                    cx.notify();
                    pull.held = false;
                    pull.status = Status::Idle;
                    let refresh = !blocked && pull.y.get() >= limits.threshold;
                    let target = if refresh { limits.hold } else { 0. };
                    if refresh {
                        // beUI starts this spring twice, and the second time it is at rest.
                        pull.y.set(pull.y.get(), now);
                    }
                    go(&mut pull.y, target, motion::SPRING_PANEL, now);
                    refresh
                });
                if refresh && let Some(on_refresh) = &on_refresh {
                    let work = on_refresh(window, cx);
                    let weak = state.downgrade();
                    let task = window.spawn(cx, async move |cx| {
                        let _ = work.await;
                        weak.update(cx, |pull, cx| {
                            pull.task = None;
                            if !external {
                                go(&mut pull.y, 0., motion::SPRING_PANEL, motion::now(cx));
                            }
                            cx.notify();
                        })
                        .ok();
                    });
                    state.update(cx, |pull, _| pull.task = Some(task));
                }
            })
        })
    }
}

/// The label of the status. The old one leaves before the new one comes, even when they say the
/// same.
fn status_label(
    status: Status,
    label: SharedString,
    reduce: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    // Opacity, and pixels down.
    const HERE: [f32; 2] = [1., 0.];
    let shift = if reduce { 0. } else { 3. };
    let gone = [0., -shift];
    let shown = window.use_keyed_state("shown", cx, |_, _| (status, label.clone()));
    let mut present = shown.read(cx).0 == status;
    let target = if present { HERE } else { gone };
    let mut place = animated_from("label", HERE, target, LABEL_SWAP, window, cx);
    if !present && place == gone {
        present = true;
        let below = [0., shift];
        animated_from("label", HERE, below, Transition::NONE, window, cx);
        place = animated_from("label", HERE, HERE, LABEL_SWAP, window, cx);
    }
    if present {
        shown.update(cx, |shown, _| *shown = (status, label));
    }
    let label = shown.read(cx).1.clone();
    let [opacity, y] = place;
    div().relative().h_4().w_24().child(
        effect(
            div()
                .absolute()
                .left_0()
                .top_0()
                // A label that doesn't fit runs over to the right.
                .min_w_full()
                .text_center()
                .child(text(label).nowrap().id("label").live()),
        )
        .opacity(opacity)
        .transform(Transform::new().translate(0., y)),
    )
}

/// How visible the parts of the character that come and go are.
struct Marks {
    orbit: f32,
    calm: f32,
    smile: f32,
    gasp: f32,
}

impl Marks {
    fn new(status: Status, window: &mut Window, cx: &mut App) -> Self {
        let (ready, refreshing) = (status == Status::Ready, status == Status::Refreshing);
        let mut fade = |id: &'static str, shown: bool| {
            let target = if shown { 1. } else { 0. };
            animated(id, target, Transition::CSS, window, cx)
        };
        Self {
            orbit: fade("orbit", ready || refreshing),
            calm: fade("calm", !ready && !refreshing),
            smile: fade("smile", ready),
            gasp: fade("gasp", refreshing),
        }
    }

    fn draw(self, orbit: f32, eyes: f32, theme: &crate::Theme) -> impl IntoElement + use<> {
        let theme = *theme;
        drawing(move |bounds, window, _| {
            let at = Placement::fit(bounds, 36., 36.);
            let line = Stroke::round(1.5);
            let turned = Placement {
                pivot: [25.75, 7.45],
                ..at
            }
            .rotated(orbit);
            let ring = SvgPath::parse("M18 2.5a15.5 15.5 0 0 1 12.7 6.6");
            ring.stroke(
                line,
                turned,
                alpha(theme.muted_foreground, self.orbit),
                window,
            );
            circle(31.3, 10.2, 2.2, 2.2).fill(turned, alpha(theme.foreground, self.orbit), window);
            SvgPath::parse(
                "M16 7h4a9 9 0 0 1 9 9v4a9 9 0 0 1-9 9h-4a9 9 0 0 1-9-9v-4a9 9 0 0 1 9-9z",
            )
            .fill(at, theme.foreground, window);
            for x in [14.2, 21.8] {
                circle(x, 16., 1.45, 1.45 * eyes).fill(at, theme.background, window);
            }
            let ink = |opacity| alpha(theme.background, opacity);
            SvgPath::parse("M14.5 21h7").stroke(line, at, ink(self.calm), window);
            SvgPath::parse("M14 20.5c1 2.4 7 2.4 8 0").stroke(line, at, ink(self.smile), window);
            circle(18., 21., 1.6, 1.6).fill(at, ink(self.gasp), window);
        })
        .size_9()
    }
}

fn circle(x: f32, y: f32, rx: f32, ry: f32) -> SvgPath {
    SvgPath::builder()
        .move_to(x - rx, y)
        .arc_to(rx, ry, false, true, [x + rx, y])
        .arc_to(rx, ry, false, true, [x - rx, y])
        .close()
        .build()
}

#[cfg(test)]
mod tests;
