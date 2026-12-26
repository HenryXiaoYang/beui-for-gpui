//! Clap button.

pub use crate::shared::pill::ButtonHandle;

use crate::{
    Transform,
    interaction::{BoundsTracker, focus_visible},
    number::DigitSwap,
    prelude::*,
    scope::scoped,
    shared::pill::Action,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{ClickEvent, CursorStyle, Entity, FocusHandle, MouseButton, Task, relative};
use std::{rc::Rc, time::Duration};

type OnChange = Rc<dyn Fn(u64, &mut Window, &mut App)>;

/// A clap button with a count. Each tap smacks the hands together, fans out a small burst of lines
/// and kicks a +N bubble with this streak's claps, while the total rolls up. Holding it claps at a
/// steady rate. At the cap the hands shake instead and the bubble shows the cap.
///
/// It keeps its own numbers unless [`count`](Self::count) and [`claps`](Self::claps) are given.
///
/// ```
/// # use beui::{clap_button::ClapButton, prelude::*};
/// ClapButton::new("clap")
///     .default_count(128)
///     .on_claps_change(|claps, _, _| println!("clapped {claps} times"));
/// ```
#[derive(IntoElement)]
pub struct ClapButton {
    id: ElementId,
    count: Option<u64>,
    default_count: u64,
    on_count_change: Option<OnChange>,
    claps: Option<u64>,
    default_claps: u64,
    on_claps_change: Option<OnChange>,
    max_claps: u64,
    labels: ClapButtonLabels,
    sound: bool,
    disabled: bool,
    focus: Option<FocusHandle>,
    handle: Option<ButtonHandle>,
    style: StyleRefinement,
}

/// The words of a [`ClapButton`].
#[derive(Clone, Debug, PartialEq)]
pub struct ClapButtonLabels {
    /// Its name for assistive technology, where `{count}` stands for the total. "Clap, {count}
    /// claps" by default.
    pub label: SharedString,
    /// Its name for assistive technology once the viewer can't clap any more, where `{count}`
    /// stands for the total. "Clap, {count} claps, limit reached" by default.
    pub label_max: SharedString,
    /// The bubble during a streak of `{count}`. "+{count}" by default.
    pub streak: SharedString,
    /// The bubble at the cap of `{max}`. "{max} max" by default.
    pub max: SharedString,
}

impl Default for ClapButtonLabels {
    fn default() -> Self {
        Self {
            label: "Clap, {count} claps".into(),
            label_max: "Clap, {count} claps, limit reached".into(),
            streak: "+{count}".into(),
            max: "{max} max".into(),
        }
    }
}

impl ClapButton {
    /// Starts at a count of 0. The claps and the streak are kept under `id`, so it must be unique
    /// among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            count: None,
            default_count: 0,
            on_count_change: None,
            claps: None,
            default_claps: 0,
            on_claps_change: None,
            max_claps: 50,
            labels: ClapButtonLabels::default(),
            sound: false,
            disabled: false,
            focus: None,
            handle: None,
            style: StyleRefinement::default(),
        }
    }

    /// Claps from everyone, the viewer's included, when the caller keeps them.
    pub fn count(mut self, count: u64) -> Self {
        self.count = Some(count);
        self
    }

    /// Claps from everyone to start with, when it keeps its own total.
    pub fn default_count(mut self, count: u64) -> Self {
        self.default_count = count;
        self
    }

    /// Called with the new total after each clap.
    pub fn on_count_change(
        mut self,
        handler: impl Fn(u64, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_count_change = Some(Rc::new(handler));
        self
    }

    /// Claps from this viewer, when the caller keeps them.
    pub fn claps(mut self, claps: u64) -> Self {
        self.claps = Some(claps);
        self
    }

    /// Claps from this viewer to start with, when it keeps them itself.
    pub fn default_claps(mut self, claps: u64) -> Self {
        self.default_claps = claps;
        self
    }

    /// Called with the viewer's new number of claps after each clap.
    pub fn on_claps_change(
        mut self,
        handler: impl Fn(u64, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_claps_change = Some(Rc::new(handler));
        self
    }

    /// The most claps one viewer can give. 50 by default. A press at the cap shakes the hands.
    pub fn max_claps(mut self, max: u64) -> Self {
        self.max_claps = max;
        self
    }

    /// Replaces the texts of the bubble and the name for screen readers, for translation. The count
    /// itself is always plain digits.
    pub fn labels(mut self, labels: ClapButtonLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Plays a pop per clap, higher as the streak grows, and a low tap at the cap.
    pub fn sound(mut self, sound: bool) -> Self {
        self.sound = sound;
        self
    }

    /// Dims it and stops it from being clapped, by the pointer, by a key and by its
    /// [`handle`](Self::handle). It is left out of the Tab order.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Uses your focus handle instead of one of its own, to focus the button from code.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// Lets code press the button.
    pub fn handle(mut self, handle: &ButtonHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }
}

impl Styled for ClapButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// How long the bubble stays after the last clap.
const STREAK_IDLE: Duration = Duration::from_millis(1000);
/// How long it is held before it claps on its own, and how often it does then.
const HOLD_DELAY: Duration = Duration::from_millis(380);
const HOLD_RATE: Duration = Duration::from_millis(120);

const POP_SECONDS: f32 = 0.26;
const SMACK_SECONDS: f32 = 0.24;
const KICK_SECONDS: f32 = 0.22;
const SHAKE_SECONDS: f32 = 0.32;
const RAY_SECONDS: f32 = 0.36;
/// Degrees and pixels a hand swings in.
const SWING: f32 = 14.;
const CLOSE: f32 = 1.8;
/// Degrees from straight up of the lines that fan out of a clap.
const RAYS: [f32; 5] = [-64., -32., 0., 32., 64.];
const BUBBLE_SPRING: Transition = Transition::spring(520., 15., 0.6);
const BUBBLE_IN: Transition = Transition::tween(0.24, Ease::OUT);
const BUBBLE_OUT: Transition = Transition::tween(0.16, Ease::OUT);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Bubble {
    Streak(u64),
    Max(u64),
}

/// How the hands as a whole are moved: scale, degrees and pixels to the right.
type Pose = [f32; 3];
const STILL: Pose = [1., 0., 0.];

/// The last thing the hands did. Times are on [`motion::now`]'s clock.
#[derive(Clone, Copy, Debug)]
struct Act {
    shake: bool,
    at: f64,
    /// Where the act before left them.
    from: Pose,
}

impl Act {
    fn next(before: Option<Self>, shake: bool, at: f64) -> Self {
        let from = before.map_or(STILL, |act| act.pose(at));
        Self { shake, at, from }
    }

    fn pose(&self, now: f64) -> Pose {
        let seconds = (now - self.at) as f32;
        let [scale, turn, x] = self.from;
        if self.shake {
            let t = (seconds / SHAKE_SECONDS).min(1.);
            let shaken = motion::keyframes(&[0., -2.5, 2.5, -1.5, 1.5, 0.], &[], Ease::OUT, t);
            let eased = Ease::OUT.at(t);
            [scale + (1. - scale) * eased, turn * (1. - eased), shaken]
        } else {
            let t = (seconds / POP_SECONDS).min(1.);
            [
                motion::keyframes(&[1., 1.14, 1.], &[], Ease::OUT, t),
                motion::keyframes(&[0., -6., 0.], &[], Ease::OUT, t),
                x * (1. - Ease::OUT.at(t)),
            ]
        }
    }
}

/// The parts of the props that timers need.
#[derive(Clone)]
struct Latest {
    count: u64,
    claps: u64,
    max_claps: u64,
    sound: bool,
    reduce: bool,
    on_count_change: Option<OnChange>,
    on_claps_change: Option<OnChange>,
}

struct State {
    /// Its own numbers, when the caller doesn't keep them.
    own_count: u64,
    own_claps: u64,
    latest: Latest,
    streak: u64,
    bubble: Option<Bubble>,
    act: Option<Act>,
    clapped: Option<f64>,
    kicked: Option<f64>,
    /// Set once a hold has clapped, so that the click on release adds no other.
    held: bool,
    idle: Option<Task<()>>,
    hold: Option<Task<()>>,
}

fn clap(state: &Entity<State>, window: &mut Window, cx: &mut App) {
    let weak = state.downgrade();
    let idle = window.spawn(cx, async move |cx| {
        cx.background_executor().timer(STREAK_IDLE).await;
        // It fails when the button is gone.
        let _ = weak.update(cx, |state, cx| {
            state.streak = 0;
            state.bubble = None;
            cx.notify();
        });
    });
    let now = motion::now(cx);
    let (latest, streak) = state.update(cx, |state, cx| {
        cx.notify();
        state.idle = Some(idle);
        let latest = state.latest.clone();
        let capped = latest.claps >= latest.max_claps;
        if !latest.reduce {
            state.act = Some(Act::next(state.act, capped, now));
        }
        if capped {
            state.hold = None;
            state.bubble = Some(Bubble::Max(latest.max_claps));
            return (latest, None);
        }
        state.streak += 1;
        state.bubble = Some(Bubble::Streak(state.streak));
        if !latest.reduce {
            state.clapped = Some(now);
            if state.streak > 1 {
                state.kicked = Some(now);
            }
        }
        state.own_claps = latest.claps + 1;
        state.own_count = latest.count.saturating_add(1);
        // Seen by the next clap of a hold if that comes before the next frame.
        state.latest.claps = state.own_claps;
        state.latest.count = state.own_count;
        (latest, Some(state.streak))
    });
    match streak {
        None if latest.sound => crate::sounds::TAP.play_with(1., 0.7, cx),
        Some(streak) => {
            if latest.sound {
                let pitch = 1. + streak.min(12) as f32 * 0.025;
                crate::sounds::POP.play_with(1., pitch, cx);
            }
            if let Some(on_claps_change) = &latest.on_claps_change {
                on_claps_change(latest.claps + 1, window, cx);
            }
            if let Some(on_count_change) = &latest.on_count_change {
                on_count_change(latest.count.saturating_add(1), window, cx);
            }
        }
        None => {}
    }
}

/// Claps again and again until the task is dropped or the pointer leaves `button`.
fn hold(state: &Entity<State>, button: BoundsTracker, window: &mut Window, cx: &mut App) {
    let weak = state.downgrade();
    let task = window.spawn(cx, async move |cx| {
        let mut wait = HOLD_DELAY;
        loop {
            cx.background_executor().timer(wait).await;
            wait = HOLD_RATE;
            let clapped = cx.update(|window, cx| {
                let state = weak.upgrade()?;
                if !button.get(cx)?.contains(&window.mouse_position()) {
                    return None;
                }
                state.update(cx, |state, _| state.held = true);
                clap(&state, window, cx);
                Some(())
            });
            if !matches!(clapped, Ok(Some(()))) {
                break;
            }
        }
    });
    state.update(cx, |state, _| {
        state.held = false;
        state.hold = Some(task);
    });
}

impl RenderOnce for ClapButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let id = self.id.clone();
        scoped(id.clone(), window, |window| {
            let latest = Latest {
                count: self.count.unwrap_or(self.default_count),
                claps: self.claps.unwrap_or(self.default_claps),
                max_claps: self.max_claps,
                sound: self.sound,
                reduce,
                on_count_change: self.on_count_change,
                on_claps_change: self.on_claps_change,
            };
            let state = window.use_keyed_state("state", cx, |_, _| State {
                own_count: latest.count,
                own_claps: latest.claps,
                latest: latest.clone(),
                streak: 0,
                bubble: None,
                act: None,
                clapped: None,
                kicked: None,
                held: false,
                idle: None,
                hold: None,
            });
            let pointer = pointer("pointer", window, cx);
            let hovered = pointer.hovered && !self.disabled;
            let (count, claps, bubble, moves) = state.update(cx, |state, _| {
                let count = self.count.unwrap_or(state.own_count);
                let claps = self.claps.unwrap_or(state.own_claps);
                state.latest = Latest {
                    count,
                    claps,
                    ..latest
                };
                if !hovered {
                    state.hold = None;
                }
                let moves = (state.act, state.clapped, state.kicked);
                (count, claps, state.bubble, moves)
            });
            let pressed = state.clone();
            let press: Action = Rc::new(move |window, cx| clap(&pressed, window, cx));
            if let Some(handle) = &self.handle {
                handle.set((!self.disabled).then(|| press.clone()));
            }
            let focus = self.focus.unwrap_or_else(|| {
                window
                    .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
                    .read(cx)
                    .clone()
            });

            let clapped = claps > 0;
            let (color, border, background) = match (clapped, hovered) {
                (true, _) => (
                    theme.primary,
                    alpha(theme.primary, 0.3),
                    alpha(theme.primary, 0.1),
                ),
                (_, true) => (theme.foreground, theme.border, alpha(theme.muted, 0.6)),
                _ => (
                    theme.muted_foreground,
                    theme.border,
                    gpui::transparent_black(),
                ),
            };
            let fade = Transition::css(0.2, Ease::TAILWIND);
            let color = animated("color", color, fade, window, cx);
            let border = animated("border", border, fade, window, cx);
            let background = animated("background", background, fade, window, cx);
            let palm = if clapped { 0.2 } else { 0. };
            let palm = animated("palm", palm, fade, window, cx);
            let pressed = pointer.pressed && !self.disabled && !reduce;
            let scale = if pressed { 0.95 } else { 1. };
            let scale = animated("scale", scale, motion::SPRING_PRESS, window, cx);

            let now = motion::now(cx);
            let (act, clapped_at, kicked_at) = moves;
            // Everything that a clap sets off is over by then.
            let busy = |at: f64| now - at < RAY_SECONDS.into();
            if [act.map(|act| act.at), clapped_at, kicked_at]
                .into_iter()
                .flatten()
                .any(busy)
            {
                window.request_animation_frame();
            }
            let since = |at: Option<f64>| at.map_or(f32::INFINITY, |at| (now - at) as f32);
            let hands = hands(
                act.map_or(STILL, |act| act.pose(now)),
                since(clapped_at),
                palm,
                theme.primary,
            );
            let bubble = self.labels.bubble(bubble);
            let bubble = speech(bubble, since(kicked_at), reduce, window, cx);

            let total = SharedString::from(count.to_string());
            let label = if claps >= self.max_claps {
                &self.labels.label_max
            } else {
                &self.labels.label
            };
            let ringed = focus_visible("ringed", &focus, window, cx) && !self.disabled;
            let bounds = bounds_tracker("bounds", window, cx);
            let mut button = div()
                .id(id)
                .relative()
                .flex()
                .flex_none()
                .h_9()
                .items_center()
                .gap_1p5()
                .rounded_full()
                .border_1()
                .border_color(border)
                .pr_3p5()
                .pl_3()
                .type_sm()
                .medium()
                .text_color(color)
                .bg(background)
                .role(gpui::Role::Button)
                .aria_label(label.replace("{count}", &total))
                .when(self.disabled, |this| this.aria(|node| node.set_disabled()))
                .when(ringed, |this| {
                    let rings = [ring(2., theme.background), ring(4., theme.ring)];
                    this.child(box_shadow(px(18.), rings).border(1.))
                })
                .child(bounds.probe())
                .child(hands)
                .child(DigitSwap::new("count", total))
                .track_focus(&focus.tab_stop(!self.disabled));
            button = pointer.track(button);
            if !self.disabled {
                let (down, up) = (state.clone(), state.clone());
                button = button
                    .cursor(CursorStyle::PointingHand)
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        hold(&down, bounds.clone(), window, cx)
                    })
                    .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                        up.update(cx, |state, _| state.hold = None)
                    })
                    .on_click(move |event, window, cx| {
                        let held = state.update(cx, |state, _| std::mem::take(&mut state.held));
                        if !held || matches!(event, ClickEvent::Keyboard(_)) {
                            press(window, cx);
                        }
                    });
            }
            button.style().refine(&self.style);
            let button = effect(button)
                .transform(Transform::new().scale(scale))
                .opacity(if self.disabled { 0.5 } else { 1. });
            div()
                .relative()
                .flex()
                .flex_none()
                .child(button)
                .children(bubble)
        })
    }
}

impl ClapButtonLabels {
    fn bubble(&self, bubble: Option<Bubble>) -> Option<String> {
        bubble.map(|bubble| match bubble {
            Bubble::Streak(claps) => self.streak.replace("{count}", &claps.to_string()),
            Bubble::Max(max) => self.max.replace("{max}", &max.to_string()),
        })
    }
}

/// The bubble over the button, which stays up while there is something to say.
fn speech(
    words: Option<String>,
    kicked: f32,
    reduce: bool,
    window: &mut Window,
    cx: &mut App,
) -> Option<impl IntoElement + use<>> {
    let theme = *cx.theme();
    let open = words.is_some();
    let fade = motion::presence("bubble", open, BUBBLE_IN, BUBBLE_OUT, window, cx)?;
    window.with_id("bubble", |window| {
        let last = window.use_keyed_state("words", cx, |_, _| String::new());
        if let Some(words) = words {
            last.update(cx, |last, _| *last = words);
        }
        let words = last.read(cx).clone();
        let (y, scale) = if open { (0., 1.) } else { (-6., 1.) };
        let spring = if open { BUBBLE_SPRING } else { BUBBLE_OUT };
        let y = animated_from("y", 8., y, spring, window, cx);
        let scale = animated_from("scale", 0.6, scale, BUBBLE_SPRING, window, cx);
        let kick = |to: f32, rest: f32| {
            let times = [0., 0.35, 1.];
            motion::keyframes(
                &[rest, to, rest],
                &times,
                Ease::OUT,
                (kicked / KICK_SECONDS).min(1.),
            )
        };
        let transform = if reduce {
            Transform::new()
        } else {
            Transform::new()
                .translate(0., y)
                .scale(scale)
                .translate(0., kick(-4., 0.))
                .scale(kick(1.1, 1.))
        };
        // A small tail, so that it reads as the button speaking.
        let tail = drawing(move |bounds, window, _| {
            SvgPath::parse("M2 0H6A2 2 0 0 1 8 2V6A2 2 0 0 1 6 8H2A2 2 0 0 1 0 6V2A2 2 0 0 1 2 0Z")
                .fill(
                    Placement::fit(bounds, 8., 8.).rotated(45.),
                    theme.primary,
                    window,
                );
        });
        let bubble = div()
            .relative()
            .flex()
            .flex_none()
            .h_7()
            .items_center()
            .rounded_full()
            .px_2p5()
            .bg(theme.primary)
            .text_color(theme.primary_foreground)
            .type_px(13., 19.5)
            .semibold()
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom(px(-3.))
                    .flex()
                    .justify_center()
                    .child(tail.flex_none().size_2()),
            )
            .child(DigitSwap::new("words", words).tracking(-0.025));
        Some(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom(relative(1.))
                .mb_2()
                .flex()
                .justify_center()
                .child(
                    effect(bubble)
                        .origin(0.5, 1.)
                        .transform(transform)
                        .opacity(fade.progress),
                ),
        )
    })
}

/// Turns, scales evenly and moves points: they go to `at` plus themselves, turned and scaled.
#[derive(Clone, Copy, Debug)]
struct Motion {
    scale: f32,
    degrees: f32,
    at: [f32; 2],
}

impl Motion {
    /// Turns and scales around `centre` and then moves `x` to the right.
    fn around(centre: [f32; 2], scale: f32, degrees: f32, x: f32) -> Self {
        let still = Self {
            scale,
            degrees,
            at: [0., 0.],
        };
        let [cx, cy] = still.apply(centre);
        Self {
            at: [centre[0] - cx + x, centre[1] - cy],
            ..still
        }
    }

    fn apply(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        let (sin, cos) = self.degrees.to_radians().sin_cos();
        [
            self.at[0] + self.scale * (x * cos - y * sin),
            self.at[1] + self.scale * (x * sin + y * cos),
        ]
    }

    fn then(self, outer: Self) -> Self {
        Self {
            scale: self.scale * outer.scale,
            degrees: self.degrees + outer.degrees,
            at: outer.apply(self.at),
        }
    }
}

/// Lucide's hand, and its mirror image.
const LEFT_HAND: &[&str] = lucide::HAND.paths();
const RIGHT_HAND: &[&str] = &[
    "M6 11V6a2 2 0 0 1 2-2a2 2 0 0 1 2 2",
    "M10 10V4a2 2 0 0 1 2-2a2 2 0 0 1 2 2v2",
    "M14 10.5V6a2 2 0 0 1 2-2a2 2 0 0 1 2 2v8",
    "M6 8a2 2 0 1 0-4 0v6a8 8 0 0 0 8 8h2c2.8 0 4.5-.86 5.99-2.34l3.6-3.6a2 2 0 0 0-2.83-2.82L17 15",
];

/// Two open palms leaning in, `clapped` seconds after a clap, with the lines that fly off it.
fn hands(pose: Pose, clapped: f32, palm: f32, spark: Hsla) -> impl IntoElement {
    let times = [0., 0.3, 1.];
    let smack = (clapped / SMACK_SECONDS).min(1.);
    let smack = motion::keyframes(&[0., 1., 0.], &times, Ease::OUT, smack);
    let [scale, degrees, x] = pose;
    let whole = Motion::around([8., 8.], scale, degrees, x);
    drawing(move |bounds, window, _| {
        if clapped < RAY_SECONDS {
            rays(clapped / RAY_SECONDS, bounds.center(), spark, window);
        }
        let color = window.text_style().color;
        for (paths, side) in [(LEFT_HAND, 1.), (RIGHT_HAND, -1.)] {
            // The icon is 14px wide, 5px off the middle, leaning in.
            let centre = [8. - 5. * side, 9.];
            let icon = Motion {
                scale: 14. / 24.,
                degrees: 0.,
                at: [centre[0] - 7., 2.],
            };
            let wrist = [8. - 3.2 * side, 16.];
            let hand = icon
                .then(Motion::around(centre, 1., -18. * side, 0.))
                .then(Motion::around(
                    wrist,
                    1.,
                    SWING * smack * side,
                    CLOSE * smack * side,
                ))
                .then(whole);
            let origin = bounds.origin + point(px(hand.at[0]), px(hand.at[1]));
            let at = Placement::at(origin, hand.scale).rotated(hand.degrees);
            for path in paths.iter().map(|path| SvgPath::parse(path)) {
                if palm > 0. {
                    path.fill(at, alpha(color, palm), window);
                }
                path.stroke(Stroke::round(2.), at, color, window);
            }
        }
    })
    .flex_none()
    .size_4()
}

/// Five short lines flying off, `progress` of the way.
fn rays(progress: f32, centre: gpui::Point<Pixels>, color: Hsla, window: &mut Window) {
    let out = Ease::OUT.at(progress);
    let opacity = motion::keyframes(&[0., 1., 0.], &[], Ease::LINEAR, Ease::OUT.at(progress));
    let distance = 9. + 6. * out;
    // Half of what lies between the round ends.
    let half = 2.5 * (0.4 + 0.6 * out) - 0.75;
    let line = SvgPath::builder()
        .move_to(0., -distance - half)
        .line_to(0., -distance + half)
        .build();
    for angle in RAYS {
        let at = Placement::at(centre, 1.).rotated(angle);
        line.stroke(Stroke::round(1.5), at, alpha(color, opacity), window);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Modifiers, TestAppContext, VisualTestContext};
    use std::cell::RefCell;

    type Log<T> = Rc<RefCell<Vec<T>>>;

    struct Stage(Box<dyn Fn() -> AnyElement>);

    impl gpui::Render for Stage {
        fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
            div().size_full().pt(px(100.)).child((self.0)())
        }
    }

    fn open(
        draw: impl Fn() -> AnyElement + 'static,
        cx: &mut TestAppContext,
    ) -> &mut VisualTestContext {
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, _| Stage(Box::new(draw)));
        cx.update(|window, _| window.activate_window());
        frames(cx, 2);
        cx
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

    #[gpui::test]
    fn holding_claps_until_the_pointer_leaves(cx: &mut TestAppContext) {
        let heard: Log<u64> = Rc::default();
        let log = heard.clone();
        let draw = move || {
            let log = log.clone();
            ClapButton::new("clap")
                .max_claps(9)
                .on_claps_change(move |claps, _, _| log.borrow_mut().push(claps))
                .into_any_element()
        };
        let cx = open(draw, cx);
        let (inside, outside) = (point(px(20.), px(118.)), point(px(20.), px(20.)));
        let (left, none) = (MouseButton::Left, Modifiers::default());
        cx.simulate_mouse_move(inside, None, none);
        cx.simulate_mouse_down(inside, left, none);
        // 380ms, and then every 120ms.
        frames(cx, 40);
        assert_eq!(*heard.borrow(), [1, 2, 3]);
        cx.simulate_mouse_move(outside, left, none);
        frames(cx, 40);
        assert_eq!(*heard.borrow(), [1, 2, 3]);
        cx.simulate_mouse_up(outside, left, none);
        cx.simulate_click(inside, none);
        assert_eq!(heard.take(), [1, 2, 3, 4]);
        cx.simulate_mouse_down(inside, left, none);
        frames(cx, 120);
        cx.simulate_mouse_up(inside, left, none);
        assert_eq!(*heard.borrow(), [5, 6, 7, 8, 9]);
        frames(cx, 100);
        assert_eq!(frames(cx, 10), 0, "it rests");
    }

    #[test]
    fn a_shake_takes_over_from_a_clap_where_it_is() {
        let clap = Act::next(None, false, 10.);
        assert_eq!(clap.pose(10.), STILL);
        assert_eq!(clap.pose(11.), STILL);
        let shake = Act::next(Some(clap), true, 10.1);
        let (before, after) = (clap.pose(10.1), shake.pose(10.1));
        assert!(before[0] > 1.05 && before[1] < -2.);
        assert_eq!(before, after);
        assert_eq!(shake.pose(12.), STILL);
    }

    #[test]
    fn motions_turn_around_their_centre() {
        let quarter = Motion::around([8., 16.], 2., 90., 3.);
        let [x, y] = quarter.apply([8., 16.]);
        assert!((x - 11.).abs() < 1e-4 && (y - 16.).abs() < 1e-4);
        let [x, y] = quarter.apply([9., 16.]);
        assert!((x - 11.).abs() < 1e-4 && (y - 18.).abs() < 1e-4);
        let back = quarter.then(Motion::around([11., 16.], 0.5, -90., -3.));
        let [x, y] = back.apply([9., 16.]);
        assert!((x - 9.).abs() < 1e-4 && (y - 16.).abs() < 1e-4);
    }

    #[test]
    fn the_bubble_says_what_it_counts() {
        let labels = ClapButtonLabels::default();
        assert_eq!(
            labels.bubble(Some(Bubble::Streak(3))).as_deref(),
            Some("+3")
        );
        assert_eq!(
            labels.bubble(Some(Bubble::Max(1200))).as_deref(),
            Some("1200 max")
        );
        assert_eq!(labels.bubble(None), None);
    }

    #[gpui::test]
    fn a_handle_lets_go_of_one_that_is_gone(cx: &mut TestAppContext) {
        let handle = ButtonHandle::default();
        let gone = Rc::new(std::cell::Cell::new(false));
        let (own, off) = (handle.clone(), gone.clone());
        let draw = move || {
            let button = ClapButton::new("button").handle(&own);
            div()
                .children((!off.get()).then_some(button))
                .into_any_element()
        };
        let cx = open(draw, cx);
        assert!(handle.is_ready());
        gone.set(true);
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        frames(cx, 2);
        assert!(!handle.is_ready());
    }
}
