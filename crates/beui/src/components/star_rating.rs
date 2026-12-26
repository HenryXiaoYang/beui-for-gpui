//! Star rating.

use crate::{
    interaction::focus_visible,
    palette::AMBER_400,
    prelude::*,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{CursorStyle, FocusHandle, Role, Toggled};
use std::rc::Rc;

type OnChange = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// A row of stars to rate something with. A new rating travels along it: each star it lights hops
/// and fills in turn, and the chosen one lands last with a pop and sparks. Lowering it drains the
/// stars from the right. Arrow keys, Home and End change the rating.
///
/// It keeps its own rating unless [`value`](Self::value) is given.
///
/// ```
/// # use beui::{prelude::*, star_rating::StarRating};
/// StarRating::new("rating")
///     .default_value(3)
///     .on_change(|stars, _, _| println!("{stars} stars"));
/// ```
#[derive(IntoElement)]
pub struct StarRating {
    id: ElementId,
    value: Option<usize>,
    default_value: usize,
    max: usize,
    read_only: bool,
    disabled: bool,
    size: f32,
    labels: StarRatingLabels,
    aria_label: Option<SharedString>,
    sound: bool,
    on_change: Option<OnChange>,
    style: StyleRefinement,
}

/// What the parts of a [`StarRating`] are called for assistive technology.
#[derive(Clone, Debug)]
pub struct StarRatingLabels {
    /// Name of the row, "Rating" by default. [`StarRating::aria_label`] replaces it.
    pub rating: SharedString,
    /// Name of a star, "{value} of {max} stars" by default.
    pub star: SharedString,
}

impl Default for StarRatingLabels {
    fn default() -> Self {
        Self {
            rating: "Rating".into(),
            star: "{value} of {max} stars".into(),
        }
    }
}

impl StarRating {
    /// `id` is unique among its siblings: the rating is kept under it. It starts with five empty
    /// stars.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: 0,
            max: 5,
            read_only: false,
            disabled: false,
            size: 20.,
            labels: StarRatingLabels::default(),
            aria_label: None,
            sound: false,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// The stars that are lit, 0 for none, when the caller keeps that. Every change of it plays.
    pub fn value(mut self, value: usize) -> Self {
        self.value = Some(value);
        self
    }

    /// The rating it starts with when it keeps its own.
    pub fn default_value(mut self, value: usize) -> Self {
        self.default_value = value;
        self
    }

    /// Called with the new rating, from 1, when a different star is picked. The user can't go back
    /// to none.
    pub fn on_change(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// How many stars there are, 5 by default.
    pub fn max(mut self, max: usize) -> Self {
        self.max = max;
        self
    }

    /// Shows the rating without taking input. Tab still reaches it.
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// Dims the stars and stops input.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The size of a star in pixels, 20 by default.
    pub fn size(mut self, size: impl Into<Pixels>) -> Self {
        self.size = f32::from(size.into());
        self
    }

    /// Says what is rated, for assistive technology. "Rating" by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Its words, for translation.
    pub fn labels(mut self, labels: StarRatingLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Plays a select whose pitch rises with the rating.
    pub fn sound(mut self, sound: bool) -> Self {
        self.sound = sound;
        self
    }
}

impl Styled for StarRating {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// One beat per star, so that a new rating travels along the row as a wave.
const STAGGER: f32 = 0.06;
const FILL: Transition = Transition::tween(0.28, Ease::OUT);
const DRAIN: Transition = Transition::tween(0.18, Ease::OUT);
const PREVIEW: Transition = Transition::tween(0.12, Ease::OUT);
const HOP_SECONDS: f32 = 0.42;
const SPARK_SECONDS: f32 = 0.45;

/// A change of the rating.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Sweep {
    from: usize,
    to: usize,
}

impl Sweep {
    /// How long a star waits for its turn, in seconds.
    fn delay(self, star: usize) -> f32 {
        let Self { from, to } = self;
        let beats = if star > from && star <= to {
            star - from - 1
        } else if star > to && star <= from {
            from - star
        } else {
            0
        };
        beats as f32 * STAGGER
    }

    /// The stars that hop on the way to the chosen one, and how long each waits.
    fn hops(self) -> impl Iterator<Item = (usize, f32)> {
        let start = self.start();
        (start..self.to).map(move |star| (star, (star - start) as f32 * STAGGER))
    }

    /// How long the chosen star waits before it pops.
    fn pop(self) -> f32 {
        (self.to - self.start()) as f32 * STAGGER
    }

    fn start(self) -> usize {
        self.to.min(self.from.saturating_add(1))
    }
}

/// What a star's face is playing: which change started it, and how long it waits first.
#[derive(Clone, Copy, Default)]
struct Face {
    hop: Option<(usize, f32)>,
    pop: Option<(usize, f32)>,
    /// The pop is newer than the hop, so it has the rotation.
    popped_last: bool,
}

/// Sparks around a star, and how long they wait.
#[derive(Clone, Copy)]
struct Burst {
    id: usize,
    star: usize,
    delay: f32,
}

struct State {
    /// Its own rating, when the caller doesn't keep it.
    own: usize,
    /// The rating in the last frame.
    seen: usize,
    hover: Option<usize>,
    /// The last change, until a hover, whose preview doesn't wait.
    sweep: Option<Sweep>,
    plays: usize,
    burst: Option<Burst>,
    faces: Vec<Face>,
}

impl State {
    fn play(&mut self, change: Sweep, reduce: bool) {
        self.plays += 1;
        let id = self.plays;
        self.burst = (change.to > 0).then(|| Burst {
            id,
            star: change.to,
            delay: self.sweep.map_or(0., |sweep| sweep.delay(change.to)),
        });
        if reduce || change.to == 0 {
            return;
        }
        for (star, delay) in change.hops().take(self.faces.len()) {
            if let Some(face) = self.faces.get_mut(star - 1) {
                face.hop = Some((id, delay));
                face.popped_last = false;
            }
        }
        if let Some(face) = self.faces.get_mut(change.to - 1) {
            face.pop = Some((id, change.pop()));
            face.popped_last = true;
        }
    }
}

impl RenderOnce for StarRating {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let interactive = !self.read_only && !self.disabled;
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let start = self.value.unwrap_or(self.default_value);
            let state = window.use_keyed_state("state", cx, |_, _| State {
                own: start,
                seen: start,
                hover: None,
                sweep: None,
                plays: 0,
                burst: None,
                faces: Vec::new(),
            });
            let (value, hover, sweep, burst, faces) = state.update(cx, |state, _| {
                state.faces.resize(self.max, Face::default());
                let value = self.value.unwrap_or(state.own);
                let hover = state.hover.filter(|_| interactive);
                if state.seen != value {
                    // The wave starts from what was lit, which a preview may have added to.
                    let from = hover.map_or(state.seen, |hover| hover.min(state.seen));
                    let change = Sweep { from, to: value };
                    state.seen = value;
                    state.sweep = Some(change);
                    state.play(change, reduce);
                }
                (value, hover, state.sweep, state.burst, state.faces.clone())
            });
            let shown = hover.unwrap_or(value);

            let tab_stop = value.min(self.max).max(1);
            let handles: Rc<[FocusHandle]> = (1..=self.max)
                .map(|star| {
                    let handle =
                        window.use_keyed_state(("focus", star), cx, |_, cx| cx.focus_handle());
                    let tabbed = star == tab_stop && !self.disabled;
                    handle.read(cx).clone().tab_stop(tabbed)
                })
                .collect();

            let (max, sound, controlled) = (self.max, self.sound, self.value.is_some());
            let on_change = self.on_change;
            let chosen = state.clone();
            let select = Rc::new(move |next: usize, window: &mut Window, cx: &mut App| {
                if !interactive {
                    return;
                }
                // Two clicks can arrive before the next frame.
                let value = if controlled {
                    value
                } else {
                    chosen.read(cx).own
                };
                if sound {
                    // About a semitone per star, so that the rating can be heard.
                    let pitch = 2f32.powf((next - 1) as f32 / 12.);
                    crate::sounds::SELECT.play_with(1., pitch, cx);
                }
                chosen.update(cx, |state, cx| {
                    if next == value {
                        state.play(
                            Sweep {
                                from: value,
                                to: value,
                            },
                            reduce,
                        );
                    } else if !controlled {
                        state.own = next;
                    }
                    cx.notify();
                });
                if next != value
                    && let Some(on_change) = &on_change
                {
                    on_change(next, window, cx);
                }
            });

            let stars = (1..=self.max).zip(faces).map(|(star, face)| {
                window.with_id(star, |window| {
                    let filled = star <= shown;
                    let fade = match hover {
                        _ if reduce => Transition::NONE,
                        Some(_) => PREVIEW,
                        None => {
                            let delay = sweep.map_or(0., |sweep| sweep.delay(star));
                            if filled { FILL } else { DRAIN }.delay(delay)
                        }
                    };
                    let fill = if filled { 1. } else { 0. };
                    let fill = animated("fill", fill, fade, window, cx);
                    let paler = if hover.is_some() && shown != value {
                        1.
                    } else {
                        0.
                    };
                    let color = amber(animated("color", paler, Transition::CSS, window, cx));
                    let lifted = hover == Some(star) && !reduce;
                    let lift = if lifted { -3. } else { 0. };
                    let lift = animated("lift", lift, motion::SPRING_PRESS, window, cx);
                    let pose = pose(face, lift, window, cx);

                    let sparks = burst
                        .filter(|burst| burst.star == star && !reduce)
                        .and_then(|burst| sparks(burst, self.size, window, cx));
                    let focus = handles[star - 1].clone();
                    let ringed = focus_visible("ringed", &focus, window, cx) && !self.disabled;
                    let label = (self.labels.star)
                        .replace("{value}", &star.to_string())
                        .replace("{max}", &max.to_string());
                    let button = div()
                        .id(star)
                        .relative()
                        .flex_none()
                        .p_0p5()
                        .rounded_full()
                        .role(Role::RadioButton)
                        .aria_label(label)
                        .aria_toggled(Toggled::from(star == value))
                        .aria_position_in_set(star)
                        .aria_size_of_set(max)
                        .when(ringed, |this| {
                            let radius = px(self.size / 2. + 2.);
                            this.child(box_shadow(radius, [ring(2., alpha(theme.ring, 0.5))]))
                        })
                        .children(sparks)
                        .child(
                            div()
                                .relative()
                                .size(px(self.size))
                                .child(star_face(pose, self.size, fill, color, &theme)),
                        );
                    // Disabled with the focus, it keeps its place for Tab.
                    let button = button.track_focus(&focus);
                    if self.disabled {
                        return button.aria(|node| node.set_disabled());
                    }
                    let (click, handles) = (select.clone(), handles.clone());
                    let select = select.clone();
                    let hovering = state.clone();
                    button
                        .on_key_down(move |event, window, cx| {
                            let next = match event.keystroke.key.as_str() {
                                "right" | "up" => star + 1,
                                "left" | "down" => star - 1,
                                "home" => 1,
                                "end" => max,
                                _ => return,
                            };
                            cx.stop_propagation();
                            let next = next.clamp(1, max);
                            window.focus(&handles[next - 1], cx);
                            select(next, window, cx);
                        })
                        .when(interactive, |this| {
                            this.cursor(CursorStyle::PointingHand)
                                .hover_listener_mode(
                                    gpui::HoverListenerMode::InputModalityIndependent,
                                )
                                .on_hover(move |hovered, _, cx| {
                                    if *hovered {
                                        hovering.update(cx, |state, cx| {
                                            state.hover = Some(star);
                                            state.sweep = None;
                                            cx.notify();
                                        });
                                    }
                                })
                                .on_click(move |_, window, cx| click(star, window, cx))
                        })
                })
            });
            let stars: Vec<_> = stars.collect();
            let mut row = div()
                .id(id)
                .flex()
                .flex_none()
                .items_center()
                .role(Role::RadioGroup)
                .aria_label(self.aria_label.unwrap_or(self.labels.rating))
                .aria(move |node| {
                    if self.disabled {
                        node.set_disabled();
                    }
                    if self.read_only {
                        node.set_read_only();
                    }
                })
                .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
                .on_hover(move |hovered, _, cx| {
                    if !hovered {
                        state.update(cx, |state, cx| {
                            state.hover = None;
                            cx.notify();
                        });
                    }
                })
                .children(stars);
            row.style().refine(&self.style);
            effect(row).opacity(if self.disabled { 0.5 } else { 1. })
        })
    }
}

/// Amber 400, going to amber 300 as `t` goes to 1. Both are more vivid than a screen shows, so CSS
/// passes through other colors than [`mix`] does between the ones they are clipped to.
fn amber(t: f32) -> Hsla {
    let [from, to] = [(0.828, 0.189, 84.429_f32), (0.879, 0.169, 91.605)].map(|(l, c, h)| {
        let (sin, cos) = h.to_radians().sin_cos();
        [l, c * cos, c * sin]
    });
    let [l, a, b] = std::array::from_fn(|i| from[i] + (to[i] - from[i]) * t);
    crate::color::oklch(l, a.hypot(b), b.atan2(a).to_degrees()).into()
}

/// How a star is moved, turned in degrees and scaled.
#[derive(Clone, Copy)]
struct Pose {
    y: f32,
    turn: f32,
    scale: f32,
}

fn pose(face: Face, lift: f32, window: &mut Window, cx: &mut App) -> Pose {
    let mut pose = Pose {
        y: lift,
        turn: 0.,
        scale: 1.,
    };
    if let Some((id, delay)) = face.hop {
        let run_for = Some(delay + HOP_SECONDS);
        let seconds = motion::elapsed(("hop", id), (), run_for, window, cx);
        let t = ((seconds - delay) / HOP_SECONDS).clamp(0., 1.);
        let up = motion::keyframes(&[0., 1., 0.], &[], Ease::OUT, t);
        pose.y -= 6. * up;
        pose.turn = -12. * up;
    }
    if let Some((id, delay)) = face.pop {
        let spring = motion::SPRING_PRESS.delay(delay);
        pose.scale = animated_from(("pop", id), 0.6, 1., spring, window, cx);
        let turn = animated_from(("turn", id), -20., 0., spring, window, cx);
        if face.popped_last {
            pose.turn = turn;
        }
    }
    pose
}

/// A star, and over it a lit one that shows as far as `fill` of 0 to 1 from its middle.
fn star_face(pose: Pose, size: f32, fill: f32, lit: Hsla, theme: &crate::Theme) -> gpui::Div {
    let (muted, outline) = (theme.muted, alpha(theme.muted_foreground, 0.3));
    let scale = size / 24. * pose.scale;
    // Room for a star to hop and turn in, because a mask ends at the edge of its box.
    let room = 8. + size / 4.;
    let place = move |bounds: gpui::Bounds<Pixels>| {
        let origin = bounds.center() + point(px(-12. * scale), px(pose.y - 12. * scale));
        Placement {
            pivot: [12., 12.],
            ..Placement::at(origin, scale).rotated(pose.turn)
        }
    };
    let star = move |fill: Hsla, stroke: Hsla| {
        drawing(move |bounds, window, _| {
            let at = place(bounds);
            for path in lucide::STAR.paths() {
                let path = SvgPath::parse(path);
                path.fill(at, fill, window);
                path.stroke(Stroke::round(2.), at, stroke, window);
            }
        })
        .size_full()
    };
    let lit = (fill > 0.).then(|| {
        let star = star(lit, lit);
        if fill == 1. {
            return star.into_any_element();
        }
        // `circle(75% at 50% 55%)`, whose percentages are of the diagonal over the root of two.
        let mask = drawing(move |bounds, window, _| {
            let radius = 0.75 * 24. * fill;
            SvgPath::builder()
                .move_to(12. - radius, 13.2)
                .arc_to(radius, radius, false, true, [12. + radius, 13.2])
                .arc_to(radius, radius, false, true, [12. - radius, 13.2])
                .close()
                .build()
                .fill(place(bounds), gpui::black(), window);
        });
        effect(star).mask(mask.size_full()).into_any_element()
    });
    div()
        .absolute()
        .inset(px(-room))
        .child(div().cover().child(star(muted, outline)))
        .children(lit.map(|lit| div().cover().child(lit)))
}

/// Six sparks that fly off, near and far in turn. `None` once they are gone.
fn sparks(burst: Burst, size: f32, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let delay = burst.delay + 0.05;
    let run_for = delay + SPARK_SECONDS;
    let seconds = motion::elapsed(("sparks", burst.id), (), Some(run_for), window, cx);
    if seconds >= run_for {
        return None;
    }
    let t = ((seconds - delay) / SPARK_SECONDS).clamp(0., 1.);
    let reach = size * Ease::OUT.at(t);
    let color = alpha(
        AMBER_400,
        motion::keyframes(&[0., 1., 0.], &[], Ease::LINEAR, Ease::OUT.at(t)),
    );
    let sparks = drawing(move |bounds, window, _| {
        let center = bounds.center();
        for index in 0..6 {
            let angle = (index as f32 / 6. * 360. - 90.).to_radians();
            let (reach, radius) = if index % 2 == 0 {
                (reach, 2.)
            } else {
                (reach * 0.72, 1.5)
            };
            let at = center + point(px(angle.cos() * reach), px(angle.sin() * reach));
            SvgPath::parse("M-1 0a1 1 0 1 0 2 0a1 1 0 1 0-2 0Z").fill(
                Placement::at(at, radius),
                color,
                window,
            );
        }
    });
    Some(sparks.cover().into_any_element())
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Render, TestAppContext, VisualTestContext};
    use std::{
        cell::{Cell, RefCell},
        time::Duration,
    };

    #[test]
    fn a_rating_waves_up_and_drains_down() {
        let beats = |from, to| {
            let sweep = Sweep { from, to };
            [1, 2, 3, 4, 5].map(|star| (sweep.delay(star) / STAGGER).round() as usize)
        };
        assert_eq!(beats(0, 4), [0, 1, 2, 3, 0]);
        assert_eq!(beats(1, 4), [0, 0, 1, 2, 0]);
        assert_eq!(beats(5, 2), [0, 0, 2, 1, 0]);
        assert_eq!(beats(3, 3), [0; 5]);
    }

    #[test]
    fn amber_ends_at_the_palette() {
        for (t, expected) in [(0., AMBER_400), (1., crate::palette::AMBER_300)] {
            let (color, expected) = (gpui::Rgba::from(amber(t)), expected);
            for (a, b) in [
                (color.r, expected.r),
                (color.g, expected.g),
                (color.b, expected.b),
            ] {
                assert!((a - b).abs() < 0.004, "{color:?} is not {expected:?}");
            }
        }
    }

    #[test]
    fn only_newly_lit_stars_hop() {
        let hops = |from, to| {
            let sweep = Sweep { from, to };
            (sweep.hops().map(|(star, _)| star).collect(), sweep.pop())
        };
        assert_eq!(hops(1, 4), (vec![2, 3], 2. * STAGGER));
        assert_eq!(hops(4, 2), (vec![], 0.));
        assert_eq!(hops(2, 2), (vec![], 0.));
        assert_eq!(hops(3, 0), (vec![], 0.));
    }

    struct Page(Rc<dyn Fn() -> AnyElement>);

    impl Render for Page {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let page = div().size_full().child((self.0)());
            crate::interaction::browser_focus(page, window, cx)
        }
    }

    fn stage(
        cx: &mut TestAppContext,
        draw: impl Fn() -> AnyElement + 'static,
    ) -> &mut VisualTestContext {
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(move |_, _| Page(Rc::new(draw)));
        cx.simulate_resize(size(px(400.), px(400.)));
        cx.update(|window, _| window.activate_window());
        frames(cx, 2);
        cx
    }

    /// Lets frames of 16ms pass, and says how many asked for another one.
    fn frames(cx: &mut VisualTestContext, count: usize) -> usize {
        (0..count)
            .filter(|_| {
                cx.executor().advance_clock(Duration::from_millis(16));
                let asked = cx.update(|window, cx| window.simulate_next_frame(cx));
                cx.run_until_parked();
                asked > 0
            })
            .count()
    }

    fn click(cx: &mut VisualTestContext, x: f32, y: f32) {
        cx.simulate_click(point(px(x), px(y)), gpui::Modifiers::default());
        frames(cx, 1);
    }

    #[gpui::test]
    fn picking_reports_each_change_once(cx: &mut TestAppContext) {
        let log = Rc::new(RefCell::new(Vec::new()));
        let seen = log.clone();
        let cx = stage(cx, move || {
            let log = log.clone();
            let stars = StarRating::new("stars").default_value(2);
            let stars = stars.on_change(move |value, _, _| log.borrow_mut().push(value));
            div().flex().child(stars).into_any_element()
        });
        // Each is 24px wide.
        let at = point(px(84.), px(12.));
        for _ in 0..2 {
            cx.simulate_click(at, gpui::Modifiers::default());
        }
        frames(cx, 1);
        cx.simulate_keystrokes("right right left home");
        assert_eq!(*seen.borrow(), [4, 5, 4, 1]);
        assert!(frames(cx, 120) < 119, "it comes to rest");
    }

    #[gpui::test]
    fn disabled_with_the_focus_it_keeps_its_place(cx: &mut TestAppContext) {
        let disabled = Rc::new(Cell::new(false));
        let now = disabled.clone();
        let cx = stage(cx, move || {
            let stars = |id: &'static str| StarRating::new(id).default_value(3);
            let row = div().flex().child(stars("one"));
            row.child(stars("two").disabled(now.get()))
                .child(stars("three"))
                .into_any_element()
        });
        cx.simulate_keystrokes("tab tab");
        let before = cx.update(|window, cx| window.focused(cx));
        disabled.set(true);
        redraw(cx);
        assert!(before.is_some());
        assert_eq!(cx.update(|window, cx| window.focused(cx)), before);
        cx.simulate_keystrokes("tab");
        let third = cx.update(|window, cx| window.focused(cx));
        cx.simulate_keystrokes("shift-tab");
        assert_ne!(cx.update(|window, cx| window.focused(cx)), third);
        assert_ne!(cx.update(|window, cx| window.focused(cx)), before);
    }

    #[gpui::test]
    fn values_beyond_the_stars_do_no_harm(cx: &mut TestAppContext) {
        let value = Rc::new(Cell::new(usize::MAX));
        let now = value.clone();
        let cx = stage(cx, move || {
            let stars = StarRating::new("stars").value(now.get()).max(3);
            let none = StarRating::new("none").value(now.get()).max(0);
            div().flex().child(stars).child(none).into_any_element()
        });
        for next in [0, usize::MAX, 2, 7] {
            value.set(next);
            redraw(cx);
            click(cx, 12., 12.);
        }
    }

    fn redraw(cx: &mut VisualTestContext) {
        cx.update(|window, _| window.refresh());
        frames(cx, 1);
    }
}
