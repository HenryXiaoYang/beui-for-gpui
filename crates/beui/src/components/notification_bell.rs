//! Notification bell.

use crate::{
    Transform,
    interaction::focus_visible,
    number::DigitSwap,
    prelude::*,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{CursorStyle, FocusHandle};

type OnCountChange = Box<dyn Fn(usize, &mut Window, &mut App)>;

/// A bell that rings when its unread count goes up. Pressing it clears the count.
///
/// It keeps its own count unless [`count`](Self::count) is given.
///
/// ```
/// # use beui::{notification_bell::NotificationBell, prelude::*};
/// # let unread = 3;
/// NotificationBell::new("bell")
///     .count(unread)
///     .on_count_change(|count, _, _| println!("{count} left"));
/// ```
#[derive(IntoElement)]
pub struct NotificationBell {
    id: ElementId,
    count: Option<usize>,
    default_count: usize,
    max: usize,
    labels: NotificationBellLabels,
    sound: bool,
    disabled: bool,
    focus: Option<FocusHandle>,
    on_count_change: Option<OnCountChange>,
    style: StyleRefinement,
}

/// What a [`NotificationBell`] is called for assistive technology.
#[derive(Clone, Debug)]
pub struct NotificationBellLabels {
    /// Name of the button for screen readers with nothing unread. "Notifications" by default.
    pub notifications: SharedString,
    /// Name of the button for screen readers with something unread. `{count}` is how many.
    /// "Notifications, {count} unread" by default.
    pub unread: SharedString,
}

impl Default for NotificationBellLabels {
    fn default() -> Self {
        Self {
            notifications: "Notifications".into(),
            unread: "Notifications, {count} unread".into(),
        }
    }
}

impl NotificationBell {
    /// A 40px round button with nothing unread. `id` is unique among its siblings, and its own
    /// count is kept under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            count: None,
            default_count: 0,
            max: 9,
            labels: NotificationBellLabels::default(),
            sound: false,
            disabled: false,
            focus: None,
            on_count_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// The unread count, when the caller keeps it.
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }

    /// The unread count it starts with, when it keeps its own.
    pub fn default_count(mut self, count: usize) -> Self {
        self.default_count = count;
        self
    }

    /// Called with 0 when a press clears the count.
    pub fn on_count_change(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_count_change = Some(Box::new(handler));
        self
    }

    /// Counts above this show as "9+". 9 by default.
    pub fn max(mut self, max: usize) -> Self {
        self.max = max;
        self
    }

    /// Its words, for translation.
    pub fn labels(mut self, labels: NotificationBellLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Plays a small bell when the count goes up, and a tap when a press clears it.
    pub fn sound(mut self, sound: bool) -> Self {
        self.sound = sound;
        self
    }

    /// Dims it and takes it out of the Tab order. It can't be pressed, but still rings when its
    /// count goes up.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Uses this handle instead of one of its own, to focus the button from code.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }
}

/// `border_color` changes its outline.
impl Styled for NotificationBell {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Degrees: wide at first, each pass a little smaller.
const SWING: [f32; 7] = [0., 18., -14., 10., -6., 3., 0.];
/// The clapper lags the bell, so it swings the other way.
const CLAPPER: [f32; 6] = [0., -2.5, 2.2, -1.4, 0.8, 0.];
const RING_SECONDS: f32 = 0.8;
/// A small nod, as if the bell were acknowledged.
const NOD: [f32; 4] = [0., -7., 3., 0.];
const NOD_SECONDS: f32 = 0.4;
const BUMP_SECONDS: f32 = 0.32;
const WAVE_SECONDS: f32 = 0.6;
const EXIT: Transition = Transition::tween(0.18, Ease::IN);

struct State {
    /// Its own count, when the caller doesn't keep it.
    own: usize,
    moves: Moves,
}

/// How often each motion has started.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Moves {
    /// The count in the last frame.
    seen: usize,
    rings: usize,
    bumps: usize,
    nods: usize,
    /// Whether the bell's last motion was a nod.
    nodding: bool,
}

impl Moves {
    /// Whether the new count rings the bell.
    fn see(&mut self, count: usize) -> bool {
        let rings = count > self.seen;
        if rings {
            self.rings += 1;
            self.bumps += usize::from(self.seen > 0);
            self.nodding = false;
        } else if count == 0 && self.seen > 0 {
            self.nods += 1;
            self.nodding = true;
        }
        self.seen = count;
        rings
    }
}

impl RenderOnce for NotificationBell {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let start = self.count.unwrap_or(self.default_count);
            let state = window.use_keyed_state("state", cx, |_, _| State {
                own: start,
                moves: Moves {
                    seen: start,
                    ..Moves::default()
                },
            });
            let (count, moves, rang) = state.update(cx, |state, _| {
                let count = self.count.unwrap_or(state.own);
                let rang = state.moves.see(count);
                (count, state.moves, rang)
            });
            if rang && self.sound {
                crate::sounds::NOTIFY.play(cx);
            }
            let focus = self.focus.unwrap_or_else(|| {
                window
                    .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
                    .read(cx)
                    .clone()
            });
            let pointer = pointer("pointer", window, cx);
            let background = if pointer.hovered && !self.disabled {
                alpha(theme.muted, 0.6)
            } else {
                gpui::transparent_black()
            };
            let background = animated("background", background, Transition::CSS, window, cx);
            let pressed = pointer.pressed && !self.disabled && !reduce;
            let scale = if pressed { 0.92 } else { 1. };
            let scale = animated("scale", scale, motion::SPRING_PRESS, window, cx);

            let bell = Bell::new(moves, reduce, window, cx);
            let shown = if count > self.max {
                format!("{}+", self.max)
            } else {
                count.to_string()
            };
            let badge = badge(count > 0, shown.into(), moves.bumps, reduce, window, cx);
            let label = if count > 0 {
                self.labels
                    .unread
                    .replace("{count}", &count.to_string())
                    .into()
            } else {
                self.labels.notifications
            };
            let ringed = focus_visible("ringed", &focus, window, cx) && !self.disabled;
            // GPUI paints an element's own border over its children, and this one passes under the
            // badge.
            let border = self.style.border_color.take().unwrap_or(theme.border);
            let outline = div().cover().rounded_full().border_1().border_color(border);
            let mut button = div()
                .id(id)
                .relative()
                .flex()
                .flex_none()
                .size_10()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(background)
                .text_color(theme.foreground)
                .role(gpui::Role::Button)
                .aria_disabled(self.disabled)
                .aria_label(label)
                .when(ringed, |this| {
                    let ring = ring(2., alpha(theme.ring, 0.5));
                    this.child(box_shadow(px(20.), [ring]))
                })
                .child(outline)
                .child(bell.element())
                .children(badge)
                .track_focus(&focus.tab_stop(!self.disabled));
            button = pointer.track(button);
            if !self.disabled {
                let (sound, controlled) = (self.sound, self.count.is_some());
                let on_count_change = self.on_count_change;
                button = button
                    .cursor(CursorStyle::PointingHand)
                    .on_click(move |_, window, cx| {
                        // A press can come before the last one has been drawn.
                        let count = if controlled {
                            count
                        } else {
                            state.read(cx).own
                        };
                        if count == 0 {
                            return;
                        }
                        if sound {
                            crate::sounds::TAP.play(cx);
                        }
                        if !controlled {
                            state.update(cx, |state, cx| {
                                state.own = 0;
                                cx.notify();
                            });
                        }
                        if let Some(on_count_change) = &on_count_change {
                            on_count_change(0, window, cx);
                        }
                    });
            }
            button.style().refine(&self.style);
            effect(button)
                .transform(Transform::new().scale(scale))
                .opacity(if self.disabled { 0.5 } else { 1. })
        })
    }
}

/// The bell at one moment, in the units of its 24 by 24 box.
struct Bell {
    /// Degrees around the middle of its top edge.
    turn: f32,
    clapper: f32,
    /// How far the waves at its sides are drawn, their opacity and how far out they are.
    waves: Option<(f32, f32, f32)>,
}

impl Bell {
    fn new(moves: Moves, reduce: bool, window: &mut Window, cx: &mut App) -> Self {
        let mut bell = Self {
            turn: 0.,
            clapper: 0.,
            waves: None,
        };
        if moves.rings > 0 {
            let run_for = Some(RING_SECONDS);
            let t = motion::elapsed("ring", moves.rings, run_for, window, cx);
            if !reduce && t < RING_SECONDS {
                let progress = t / RING_SECONDS;
                bell.clapper = motion::keyframes(&CLAPPER, &[], Ease::OUT, progress);
                if !moves.nodding {
                    bell.turn = motion::keyframes(&SWING, &[], Ease::OUT, progress);
                }
            }
            if !reduce && t < WAVE_SECONDS {
                let progress = t / WAVE_SECONDS;
                let times = [0., 0.35, 1.];
                bell.waves = Some((
                    Ease::OUT.at(t / 0.3),
                    motion::keyframes(&[0., 0.8, 0.], &times, Ease::LINEAR, Ease::OUT.at(progress)),
                    1.5 * Ease::OUT.at(progress),
                ));
            }
        }
        if moves.nods > 0 {
            let t = motion::elapsed("nod", moves.nods, Some(NOD_SECONDS), window, cx);
            if !reduce && moves.nodding && t < NOD_SECONDS {
                bell.turn = motion::keyframes(&NOD, &[], Ease::OUT, t / NOD_SECONDS);
            }
        }
        bell
    }

    fn element(self) -> impl IntoElement {
        drawing(move |bounds, window, _| {
            let color = window.text_style().color;
            let still = Placement::fit(bounds, 24., 24.);
            // `x` units to the right, before the turn.
            let moved = |at: Placement, x: f32| {
                let (sin, cos) = at.rotate.to_radians().sin_cos();
                Placement {
                    origin: at.origin + point(px(x * cos * at.scale), px(x * sin * at.scale)),
                    ..at
                }
            };
            let swung = Placement {
                pivot: [12., 2.],
                rotate: self.turn,
                ..still
            };
            let mut stroke = |path, at, color, drawn| {
                SvgPath::parse(path).stroke(Stroke::round(2.).trim(0., drawn), at, color, window)
            };
            stroke(
                "M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9",
                swung,
                color,
                1.,
            );
            let clapper = moved(swung, self.clapper);
            stroke("M10.3 21a1.94 1.94 0 0 0 3.4 0", clapper, color, 1.);
            if let Some((drawn, opacity, out)) = self.waves {
                let color = alpha(color, opacity);
                stroke("M3.5 3.5A9 9 0 0 0 1.5 9", moved(still, -out), color, drawn);
                stroke(
                    "M20.5 3.5A9 9 0 0 1 22.5 9",
                    moved(still, out),
                    color,
                    drawn,
                );
            }
        })
        .flex_none()
        .size_5()
    }
}

/// The count on the bell's shoulder, also while it shrinks back into the bell.
fn badge(
    open: bool,
    count: SharedString,
    bumps: usize,
    reduce: bool,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let theme = *cx.theme();
    let (grow, fade) = if open {
        (motion::SPRING_PRESS, Transition::tween(0.12, Ease::OUT))
    } else {
        (EXIT, EXIT)
    };
    let (shown, away) = if open { (1., 0.) } else { (0., 6.) };
    let opacity = animated("badge-opacity", shown, fade, window, cx);
    let scale = animated("badge-scale", shown, grow, window, cx);
    let away = animated("badge-away", away, grow, window, cx);
    let bump = if bumps > 0 {
        let t = motion::elapsed("bump", bumps, Some(BUMP_SECONDS), window, cx) / BUMP_SECONDS;
        motion::keyframes(&[1., 1.25, 1.], &[], Ease::OUT, t)
    } else {
        1.
    };
    // The badge that shrinks away keeps its last count.
    let last = window.use_keyed_state("badge-count", cx, |_, _| count.clone());
    if open {
        last.update(cx, |last, _| *last = count);
    }
    if !open && opacity == 0. {
        return None;
    }
    let last = last.read(cx).clone();
    let pill = div()
        .relative()
        .flex()
        .h(px(18.))
        .min_w(px(18.))
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(theme.destructive)
        .px_1()
        .type_px(11., 11.)
        .medium()
        .text_color(gpui::white())
        .child(box_shadow(px(9.), [ring(2., theme.background)]))
        .child(DigitSwap::new("digits", last));
    let still = Transform::new();
    let (bumped, placed) = if reduce {
        (still, still)
    } else {
        (still.scale(bump), still.translate(-away, away).scale(scale))
    };
    // In beUI the pill sits on the baseline of a 24px line, whose corner it grows out of.
    let line = div().h_6().pt(px(4.55));
    let badge = effect(line.child(effect(pill).transform(bumped)))
        .origin(0., 1.)
        .transform(placed)
        .opacity(opacity);
    Some(
        div()
            .absolute()
            .top(px(-1.))
            .right(px(-1.))
            .child(badge)
            .into_any_element(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{TestAppContext, VisualTestContext};
    use std::{cell::Cell, rc::Rc};

    #[test]
    fn counts_ring_bump_and_nod() {
        let mut moves = Moves::default();
        assert!(!moves.see(0));
        assert!(moves.see(1));
        assert_eq!((moves.rings, moves.bumps, moves.nods), (1, 0, 0));
        assert!(moves.see(3));
        assert_eq!((moves.rings, moves.bumps, moves.nods), (2, 1, 0));
        assert!(!moves.see(2), "fewer unread is no news");
        assert!(!moves.see(0));
        assert_eq!((moves.rings, moves.bumps, moves.nods), (2, 1, 1));
        assert!(moves.nodding);
        assert!(moves.see(1));
        assert_eq!((moves.bumps, moves.nodding), (1, false));
    }

    struct Stage(Box<dyn Fn(&mut App) -> AnyElement>);

    impl gpui::Render for Stage {
        fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
            div().size_full().p_5().child((self.0)(cx))
        }
    }

    fn open(
        draw: impl Fn(&mut App) -> AnyElement + 'static,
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
            cx.executor()
                .advance_clock(std::time::Duration::from_millis(16));
            busy += usize::from(cx.update(|window, cx| window.simulate_next_frame(cx)) > 0);
            cx.run_until_parked();
        }
        busy
    }

    fn click(cx: &mut VisualTestContext, x: f32) {
        cx.simulate_click(point(px(20. + x), px(36.)), gpui::Modifiers::default());
    }

    fn redraw(cx: &mut VisualTestContext) {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }

    #[gpui::test]
    fn it_comes_to_rest_whatever_the_count_does(cx: &mut TestAppContext) {
        let count = Rc::new(Cell::new(0));
        let shown = count.clone();
        let cx = open(
            move |_| {
                let cleared = shown.clone();
                NotificationBell::new("bell")
                    .count(shown.get())
                    .on_count_change(move |count, _, _| cleared.set(count))
                    .into_any_element()
            },
            cx,
        );
        assert_eq!(frames(cx, 10), 0);
        for (next, wait) in [(1, 3), (2, 3), (12, 40), (0, 3), (1, 3), (usize::MAX, 0)] {
            count.set(next);
            redraw(cx);
            frames(cx, wait);
        }
        frames(cx, 100);
        assert_eq!(frames(cx, 10), 0, "never comes to rest");
        click(cx, 20.);
        assert_eq!(count.get(), 0);
        redraw(cx);
        assert!(frames(cx, 5) > 0);
        frames(cx, 100);
        assert_eq!(frames(cx, 10), 0, "never comes to rest");
    }

    #[gpui::test]
    fn it_clears_its_own_count_once(cx: &mut TestAppContext) {
        let heard = Rc::new(Cell::new(0));
        let log = heard.clone();
        let cx = open(
            move |_| {
                let log = log.clone();
                NotificationBell::new("bell")
                    .default_count(3)
                    .on_count_change(move |_, _, _| log.set(log.get() + 1))
                    .into_any_element()
            },
            cx,
        );
        click(cx, 20.);
        click(cx, 20.);
        assert_eq!(heard.get(), 1);
    }

    #[gpui::test]
    fn a_screen_reader_knows_a_disabled_bell(cx: &mut TestAppContext) {
        let tree = crate::aria::testing::read(cx, || NotificationBell::new("bell").disabled(true));
        assert_eq!(tree, "Button \"Notifications\" disabled\n");
    }
}
