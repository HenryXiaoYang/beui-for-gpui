//! Back to top button.

pub use crate::shared::pill::ButtonHandle;

use crate::{
    Transform,
    interaction::focus_visible,
    motion::{Presence, SPRING_PRESS, keyframes},
    overlay::Side,
    prelude::*,
    shared::pill::Action,
    tooltip::Tooltip,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{CursorStyle, Entity, FocusHandle, Role, ScrollHandle};
use std::rc::Rc;

type OnPress = Rc<dyn Fn(&mut Window, &mut App)>;

/// A round back to top button whose ring fills as something scrolls. It springs in past a
/// [`threshold`](Self::threshold), and a press launches its arrow and scrolls smoothly to the top,
/// unless the user scrolls meanwhile.
///
/// Give it the scroll handle of what it scrolls, and put it in the same view, over the content:
/// `.absolute().right_3().bottom_3()`.
///
/// ```
/// # use beui::{back_to_top::BackToTop, prelude::*};
/// # let scroll = gpui::ScrollHandle::new();
/// div()
///     .relative()
///     .child(div().id("page").size_full().overflow_y_scroll().track_scroll(&scroll))
///     .child(BackToTop::new("top", &scroll).absolute().right_3().bottom_3());
/// ```
#[derive(IntoElement)]
pub struct BackToTop {
    id: ElementId,
    scroll: ScrollHandle,
    threshold: Pixels,
    label: SharedString,
    sound: bool,
    disabled: bool,
    focus: Option<FocusHandle>,
    handle: Option<ButtonHandle>,
    on_press: Option<OnPress>,
    style: StyleRefinement,
}

impl BackToTop {
    /// `scroll` is the handle that the content has from `track_scroll`. `id` must be unique among
    /// its siblings.
    pub fn new(id: impl Into<ElementId>, scroll: &ScrollHandle) -> Self {
        Self {
            id: id.into(),
            scroll: scroll.clone(),
            threshold: px(300.),
            label: "Back to top".into(),
            sound: false,
            disabled: false,
            focus: None,
            handle: None,
            on_press: None,
            style: StyleRefinement::default(),
        }
    }

    /// How far the content must have scrolled before the button shows, 300px by default.
    pub fn threshold(mut self, threshold: impl Into<Pixels>) -> Self {
        self.threshold = threshold.into();
        self
    }

    /// Its name, "Back to top" by default. A tooltip shows it.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Plays a rising lift when pressed.
    pub fn sound(mut self, sound: bool) -> Self {
        self.sound = sound;
        self
    }

    /// Fades it, and takes no presses and no focus. It still shows, and its ring still fills.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Uses this handle instead of one of its own, to focus the button from code while it shows.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// Lets code press the button while it shows.
    pub fn handle(mut self, handle: &ButtonHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }

    /// Called on each press, as it starts to scroll.
    pub fn on_press(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_press = Some(Rc::new(handler));
        self
    }
}

impl Styled for BackToTop {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// It springs up this far into place, and sinks back.
const RISE: f32 = 14.;
/// Looser than the shared springs, so that the overshoot reads over so short a way.
const POP: Transition = Transition::spring(420., 15., 0.7);
const FADE: Transition = Transition::tween(0.18, Ease::OUT);
const EXIT: Transition = Transition::tween(0.15, Ease::OUT);
/// A press launches the arrow out of the button, then a fresh one springs up from below.
const LAUNCH_SECONDS: f32 = 0.16;
const LAUNCH: Transition = Transition::tween(LAUNCH_SECONDS, Ease::IN);
const LAUNCH_HEIGHT: f32 = -22.;
const REFILL_FROM: f32 = 14.;
const REFILL: Transition = Transition::spring(520., 14., 0.6);
/// The arrow hops once when the ring completes.
const HOP_SECONDS: f32 = 0.36;
const DONE_AT: f32 = 0.995;

#[derive(Default)]
struct State {
    glide: Option<Glide>,
}

/// A smooth scroll to the top.
struct Glide {
    from: f32,
    since: f64,
    /// Where it last put the content. If that is somewhere else now, the user has scrolled.
    last: Pixels,
}

impl Glide {
    /// Where the content is after `seconds`. `None` once it is at the top. Curve and duration were
    /// measured in Chrome.
    fn at(from: f32, seconds: f32) -> Option<f32> {
        let duration = (from.sqrt() / 60.).min(1.5);
        (seconds < duration).then(|| from * (1. - Ease(0.4, 0., 0., 1.).at(seconds / duration)))
    }
}

/// Moves the content on. Returns how far it is scrolled, and how far it can be.
fn scroll(
    handle: &ScrollHandle,
    state: &Entity<State>,
    window: &mut Window,
    cx: &mut App,
) -> [f32; 2] {
    let now = motion::now(cx);
    state.update(cx, |state, _| {
        let offset = handle.offset();
        let Some(glide) = &mut state.glide else {
            return;
        };
        if offset.y != glide.last {
            state.glide = None;
            return;
        }
        let at = Glide::at(glide.from, (now - glide.since) as f32);
        glide.last = px(-at.unwrap_or(0.));
        handle.set_offset(point(offset.x, glide.last));
        if at.is_none() {
            state.glide = None;
        }
        window.request_animation_frame();
    });
    [-handle.offset().y, handle.max_offset().y].map(f32::from)
}

/// `flag` as it was a frame ago, `false` at first: beUI hears of a scroll once it is on screen.
fn a_frame_late(id: &'static str, flag: bool, window: &mut Window, cx: &mut App) -> bool {
    let now = motion::now(cx);
    let state = window.use_keyed_state(id, cx, |_, _| (false, false, now));
    let shown = state.update(cx, |(shown, coming, since), _| {
        if *coming != flag {
            (*coming, *since) = (flag, now);
        }
        if now > *since {
            *shown = flag;
        }
        *shown
    });
    if shown != flag {
        window.request_animation_frame();
    }
    shown
}

impl RenderOnce for BackToTop {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        // Where the caller puts it is up to the outermost element.
        let mut place = div();
        place.style().position = self.style.position.take();
        place.style().inset = std::mem::take(&mut self.style.inset);
        place.style().margin = std::mem::take(&mut self.style.margin);
        window.with_id(id.clone(), |window| {
            let state = window.use_keyed_state("state", cx, |_, _| State::default());
            let [scrolled, length] = scroll(&self.scroll, &state, window, cx);
            let progress = if length > 0. {
                (scrolled / length).clamp(0., 1.)
            } else {
                0.
            };
            // The content may be laid out after this, and only then is its length known.
            let watch = {
                let scroll = self.scroll.clone();
                let watch = move |_, window: &mut Window, _: &mut App| {
                    if f32::from(scroll.max_offset().y) != length {
                        window.request_animation_frame();
                    }
                };
                gpui::canvas(watch, |_, _, _, _| {}).absolute().size_0()
            };

            let open = scrolled > f32::from(self.threshold);
            let open = a_frame_late("open", open, window, cx);
            let presence = presence("presence", open, FADE, EXIT, window, cx);
            let button =
                presence.map(|presence| self.button(presence, progress, &state, window, cx));
            place.children(button).child(watch)
        })
    }
}

impl BackToTop {
    fn button(
        self,
        presence: Presence,
        progress: f32,
        state: &Entity<State>,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let still = motion::reduced_motion(cx);
        let usable = presence.open && !self.disabled;
        let focus = self.focus.unwrap_or_else(|| {
            let own = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
            own.read(cx).clone()
        });
        if !presence.open && focus.is_focused(window) {
            window.blur(cx);
        }
        let pointer = pointer("pointer", window, cx);
        let color = if pointer.hovered && usable {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        let recolor = Transition::css(0.2, Ease::TAILWIND);
        let done = a_frame_late("done", progress >= DONE_AT, window, cx);
        let tint = if done { theme.primary } else { color };
        let tint = animated("tint", tint, recolor, window, cx);
        let color = animated("color", color, recolor, window, cx);
        let pressed = pointer.pressed && usable && !still;
        let scale = if pressed { 0.92 } else { 1. };
        let scale = animated("scale", scale, SPRING_PRESS, window, cx);
        let rise = if still { 0. } else { RISE };
        let (y, spring) = if presence.open {
            (0., POP)
        } else {
            (rise, EXIT)
        };
        let y = animated_from("y", rise, y, spring, window, cx);
        let ringed = focus_visible("ringed", &focus, window, cx);

        let arrow = window.use_keyed_state("arrow", cx, |_, _| Arrow::default());
        arrow.update(cx, |arrow, _| {
            if done && !arrow.done && !still {
                arrow.go(Step::Hop);
            }
            arrow.done = done;
        });
        let icon = icon(&arrow, tint, window, cx);

        let press: Action = {
            let (scroll, state) = (self.scroll.clone(), state.clone());
            let (sound, on_press) = (self.sound, self.on_press);
            Rc::new(move |window, cx| {
                if sound {
                    crate::sounds::LIFT.play(cx);
                }
                let offset = scroll.offset();
                if still {
                    scroll.set_offset(point(offset.x, px(0.)));
                } else {
                    arrow.update(cx, |arrow, _| arrow.go(Step::Launch));
                    let since = motion::now(cx);
                    state.update(cx, |state, _| {
                        state.glide = Some(Glide {
                            from: f32::from(-offset.y),
                            since,
                            last: offset.y,
                        });
                    });
                }
                window.refresh();
                if let Some(on_press) = &on_press {
                    on_press(window, cx);
                }
            })
        };
        if let Some(handle) = &self.handle {
            handle.set(usable.then(|| press.clone()));
        }

        let mut button = div()
            .id("button")
            .relative()
            .flex_none()
            .size_10()
            .rounded_full()
            .bg(theme.background)
            .text_color(color)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .when(ringed, |this| {
                let rings = [ring(2., theme.background), ring(4., theme.ring)];
                this.child(box_shadow(px(20.), rings))
            })
            .child(ring_drawing(progress, theme.border, theme.primary))
            .child(icon);
        button = pointer.track(button);
        if usable {
            button = button
                .track_focus(&focus.tab_stop(true))
                .cursor(CursorStyle::PointingHand)
                .on_click(move |_, window, cx| press(window, cx));
        }
        button.style().refine(&self.style);
        let faded = if self.disabled { 0.5 } else { 1. };
        let button = effect(button)
            .transform(Transform::new().translate(0., y).scale(scale))
            .opacity(presence.progress * faded);
        Tooltip::new(self.id)
            .label(self.label)
            .side(Side::Left)
            .child(button)
    }
}

/// The ring on the button's edge, filled from the top.
fn ring_drawing(progress: f32, track: Hsla, color: Hsla) -> impl IntoElement {
    drawing(move |bounds, window, _| {
        let at = Placement::at(bounds.center(), f32::from(bounds.size.width) / 40.);
        let circle = SvgPath::parse("M0-19a19 19 0 0 1 0 38a19 19 0 0 1 0-38Z");
        circle.stroke(Stroke::round(2.), at, track, window);
        // A round end shows as a dot when there is nothing before it.
        let stroke = Stroke::round(2.).trim(0., progress.max(0.001));
        circle.stroke(stroke, at, color, window);
    })
    .cover()
}

/// What the arrow is doing. Each step starts in the frame in which the one before has ended.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Step {
    #[default]
    Rest,
    Hop,
    Launch,
    Refill,
}

#[derive(Default)]
struct Arrow {
    step: Step,
    /// How many steps there have been.
    steps: usize,
    /// Whether the ring was full in the last frame.
    done: bool,
}

impl Arrow {
    fn go(&mut self, step: Step) {
        self.step = step;
        self.steps += 1;
    }
}

fn icon(
    arrow: &Entity<Arrow>,
    color: Hsla,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let Arrow {
        mut step, steps, ..
    } = *arrow.read(cx);
    let length = match step {
        Step::Rest | Step::Refill => 0.,
        Step::Hop => HOP_SECONDS,
        Step::Launch => LAUNCH_SECONDS,
    };
    let mut steps = steps;
    let seconds = motion::elapsed("step", steps, Some(length), window, cx);
    if step == Step::Launch && seconds >= LAUNCH_SECONDS {
        step = Step::Refill;
        steps = arrow.update(cx, |arrow, _| {
            arrow.go(step);
            arrow.steps
        });
    }
    let (y, shown, transition) = match step {
        Step::Rest => (0., 1., Transition::NONE),
        Step::Hop => {
            let t = seconds / HOP_SECONDS;
            let hop = keyframes(&[0., -4., 0.], &[0., 0.4, 1.], Ease::OUT, t);
            (hop, 1., Transition::NONE)
        }
        Step::Launch => (LAUNCH_HEIGHT, 0., LAUNCH),
        Step::Refill => {
            let y = animated_from(("refill", steps), REFILL_FROM, 0., REFILL, window, cx);
            let shown = animated_from(("refill shown", steps), 0., 1., FADE, window, cx);
            (y, shown, Transition::NONE)
        }
    };
    let y = animated("arrow y", y, transition, window, cx);
    let shown = animated("arrow shown", shown, transition, window, cx);
    // Cut off inside the ring, so that the arrow leaves through the top of the button.
    let arrow = drawing(move |bounds, window, _| {
        let corner = bounds.center() + point(px(-8.), px(y - 8.));
        let at = Placement::at(corner, 16. / 24.);
        for path in lucide::ARROW_UP.paths() {
            let color = alpha(color, shown);
            SvgPath::parse(path).stroke(Stroke::round(2.25), at, color, window);
        }
    });
    let arrow = effect(arrow.size_full()).rounded(px(17.));
    let arrow = if y == 0. { arrow } else { arrow.clip() };
    div().absolute().inset(px(3.)).child(arrow)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Modifiers, Render, TestAppContext, VisualTestContext};
    use std::time::Duration;

    struct Page(ScrollHandle);

    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let content = div().w_full().h(px(5000.)).flex_none();
            let page = div()
                .id("page")
                .size_full()
                .overflow_y_scroll()
                .track_scroll(&self.0)
                .child(content);
            let button = BackToTop::new("top", &self.0).absolute().top_3().right_3();
            div()
                .relative()
                .flex()
                .size(px(200.))
                .child(page)
                .child(button)
        }
    }

    fn open(scrolled: f32, cx: &mut TestAppContext) -> (ScrollHandle, &mut VisualTestContext) {
        cx.update(crate::init);
        let scroll = ScrollHandle::new();
        let (page, cx) = cx.add_window_view(|_, _| Page(scroll.clone()));
        scroll.set_offset(point(px(0.), px(-scrolled)));
        page.update(cx, |_, cx| cx.notify());
        pass(1000, cx);
        (scroll, cx)
    }

    /// Runs the clock for `ms`, a frame at a time. Returns whether it still moves.
    fn pass(ms: u64, cx: &mut VisualTestContext) -> bool {
        let mut callbacks = 0;
        for _ in 0..ms.div_ceil(16) {
            cx.executor().advance_clock(Duration::from_millis(16));
            callbacks = cx.update(|window, cx| window.simulate_next_frame(cx));
            cx.run_until_parked();
        }
        callbacks > 0
    }

    /// In the corner that the page puts the button in.
    fn click(cx: &mut VisualTestContext) {
        cx.simulate_click(point(px(168.), px(32.)), Modifiers::default());
    }

    #[gpui::test]
    fn a_press_scrolls_to_the_top_and_then_it_rests(cx: &mut TestAppContext) {
        let (scroll, cx) = open(2000., cx);
        click(cx);
        assert!(pass(160, cx));
        assert!(scroll.offset().y > px(-2000.) && scroll.offset().y < px(0.));
        assert!(!pass(3000, cx));
        assert_eq!(scroll.offset().y, px(0.));
    }

    #[gpui::test]
    fn it_only_shows_past_the_threshold(cx: &mut TestAppContext) {
        let (scroll, cx) = open(300., cx);
        click(cx);
        pass(1000, cx);
        assert_eq!(scroll.offset().y, px(-300.));
    }

    #[gpui::test]
    fn the_user_can_stop_it_by_scrolling(cx: &mut TestAppContext) {
        let (scroll, cx) = open(2000., cx);
        click(cx);
        pass(160, cx);
        let stopped = scroll.offset().y - px(50.);
        scroll.set_offset(point(px(0.), stopped));
        assert!(!pass(3000, cx));
        assert_eq!(scroll.offset().y, stopped);
    }

    #[test]
    fn a_glide_ends_at_the_top_and_long_ones_take_no_longer() {
        assert_eq!(Glide::at(400., 0.), Some(400.));
        // Chrome was halfway up 1000px after 0.148 seconds.
        assert!((Glide::at(1000., 0.148).unwrap() - 500.).abs() < 20.);
        assert_eq!(Glide::at(400., 0.34), None);
        assert!(Glide::at(1e6, 1.49).is_some());
        assert_eq!(Glide::at(1e6, 1.51), None);
        assert_eq!(Glide::at(0., 0.), None);
    }
}
