//! Adaptive Stepper.

mod liquid;

use crate::{
    interaction::focus_visible,
    motion::{Present, presence_list},
    prelude::*,
};
use gpui::{ClickEvent, CursorStyle, FocusHandle, Role, accesskit::Live};
use liquid::{Blob, liquid};
use std::rc::Rc;

type OnChange = Rc<dyn Fn(f64, &mut Window, &mut App)>;
type Format = Box<dyn Fn(f64) -> SharedString>;
type RenderValue = Box<dyn Fn(f64, &mut Window, &mut App) -> AnyElement>;

/// The deliberately elastic curve with which the parts separate.
const SEPARATE: Transition = Transition::tween(0.6, Ease(0.22, 1.3, 0.71, 1.));
const HEIGHT: f32 = 48.;
/// The value's text is this tall, and rolls by a third of it.
const TEXT: f32 = 18.;

/// Every string of an [`AdaptiveStepper`] that only assistive technology reads.
#[derive(Clone, Debug, PartialEq)]
pub struct AdaptiveStepperLabels {
    /// Describes the whole control, "{label}. Current value: {value}" by default. `{label}` is its
    /// `aria_label`.
    pub summary: SharedString,
    /// Name of the minus button for screen readers, "Decrease value" by default.
    pub decrease: SharedString,
    /// Name of the plus button for screen readers, "Increase value" by default.
    pub increase: SharedString,
}

impl Default for AdaptiveStepperLabels {
    fn default() -> Self {
        Self {
            summary: "{label}. Current value: {value}".into(),
            decrease: "Decrease value".into(),
            increase: "Increase value".into(),
        }
    }
}

/// A number between a minus and a plus button. At either end of its range the button that has
/// nothing left to do flows into the number, and the whole keeps its size.
///
/// It keeps its own value, starting from [`default_value`](Self::default_value). Pass
/// [`value`](Self::value) to keep the value yourself.
///
/// ```
/// # use beui::{adaptive_stepper::AdaptiveStepper, prelude::*};
/// AdaptiveStepper::new("guests")
///     .aria_label("Guests")
///     .default_value(2.)
///     .max(3.)
///     .on_change(|guests, _, _| println!("{guests} guests"));
/// ```
#[derive(IntoElement)]
pub struct AdaptiveStepper {
    id: ElementId,
    value: Option<f64>,
    default_value: f64,
    on_change: Option<OnChange>,
    min: f64,
    max: f64,
    step: f64,
    disabled: bool,
    format: Option<Format>,
    render_value: Option<RenderValue>,
    format_value_text: Option<Format>,
    decrease_icon: Option<AnyElement>,
    increase_icon: Option<AnyElement>,
    aria_label: SharedString,
    labels: AdaptiveStepperLabels,
    style: StyleRefinement,
}

impl AdaptiveStepper {
    /// Goes from 0 to 10 in steps of 1, starting at 0. `id` must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: 0.,
            on_change: None,
            min: 0.,
            max: 10.,
            step: 1.,
            disabled: false,
            format: None,
            render_value: None,
            format_value_text: None,
            decrease_icon: None,
            increase_icon: None,
            aria_label: "Quantity".into(),
            labels: AdaptiveStepperLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// The value, for controlled use: it then only changes when you pass another one.
    pub fn value(mut self, value: f64) -> Self {
        self.value = Some(value);
        self
    }

    /// The value it starts from when it keeps its own. 0 by default.
    pub fn default_value(mut self, value: f64) -> Self {
        self.default_value = value;
        self
    }

    /// Called with the new value when a button steps it.
    pub fn on_change(mut self, handler: impl Fn(f64, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// The lowest value. 0 by default.
    pub fn min(mut self, min: f64) -> Self {
        self.min = min;
        self
    }

    /// The highest value. 10 by default.
    pub fn max(mut self, max: f64) -> Self {
        self.max = max;
        self
    }

    /// How much a press adds or removes. A value between two steps goes to the next one. 1 by
    /// default.
    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    /// Dims both buttons and stops them from taking input.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Writes the value another way. It still rolls when it changes.
    pub fn format<S: Into<SharedString>>(mut self, format: impl Fn(f64) -> S + 'static) -> Self {
        self.format = Some(Box::new(move |value| format(value).into()));
        self
    }

    /// Shows an element for the value, such as an icon beside it. It fades when the value changes
    /// instead of rolling.
    pub fn render_value<E: IntoElement>(
        mut self,
        render: impl Fn(f64, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.render_value = Some(Box::new(move |value, window, cx| {
            render(value, window, cx).into_any_element()
        }));
        self
    }

    /// What assistive technology reads for the value, such as "3 guests".
    pub fn format_value_text<S: Into<SharedString>>(
        mut self,
        format: impl Fn(f64) -> S + 'static,
    ) -> Self {
        self.format_value_text = Some(Box::new(move |value| format(value).into()));
        self
    }

    /// Replaces the minus sign.
    pub fn decrease_icon(mut self, icon: impl IntoElement) -> Self {
        self.decrease_icon = Some(icon.into_any_element());
        self
    }

    /// Replaces the plus sign.
    pub fn increase_icon(mut self, icon: impl IntoElement) -> Self {
        self.increase_icon = Some(icon.into_any_element());
        self
    }

    /// Names the stepper for assistive technology. "Quantity" by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = label.into();
        self
    }

    /// Replaces the other strings for assistive technology, which are in English.
    pub fn labels(mut self, labels: AdaptiveStepperLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl Styled for AdaptiveStepper {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Direction {
    Down,
    Up,
}

/// The values it can have, made safe to calculate with.
#[derive(Clone, Copy)]
struct Range {
    min: f64,
    max: f64,
    step: f64,
}

impl Range {
    fn new(min: f64, max: f64, step: f64) -> Self {
        let min = if min.is_finite() { min } else { 0. };
        let max = if max.is_finite() { max.max(min) } else { min };
        let step = if step.is_finite() && step > 0. {
            step
        } else {
            1.
        };
        Self { min, max, step }
    }

    fn clamp(&self, value: f64) -> f64 {
        if value.is_finite() {
            value.max(self.min).min(self.max)
        } else {
            self.min
        }
    }

    /// The next step from the minimum on, so that a value between two of them goes to one.
    fn next(&self, value: f64, direction: Direction) -> f64 {
        let steps = (value - self.min) / self.step;
        let steps = match direction {
            Direction::Up => (steps + 1e-10).floor() + 1.,
            Direction::Down => (steps - 1e-10).ceil() - 1.,
        };
        let next = self.min + steps * self.step;
        // Rounds off what binary fractions add, and turns -0 into 0.
        let next = if next.abs() < 1e5 {
            (next * 1e10).round() / 1e10 + 0.
        } else {
            next
        };
        self.clamp(next)
    }
}

struct State {
    value: f64,
    /// What was last shown, and whether it came from below, 1, or above, -1. 0 at first.
    shown: f64,
    direction: f32,
}

impl RenderOnce for AdaptiveStepper {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let id = self.id.clone();
        let range = Range::new(self.min, self.max, self.step);
        window.with_id(id.clone(), |window| {
            let state = window.use_keyed_state("state", cx, |_, _| {
                let value = range.clamp(self.default_value);
                State {
                    value,
                    shown: range.clamp(self.value.unwrap_or(value)),
                    direction: 0.,
                }
            });
            let (value, direction) = state.update(cx, |state, _| {
                let value = range.clamp(self.value.unwrap_or(state.value));
                if value != state.shown {
                    state.direction = if value > state.shown { 1. } else { -1. };
                    state.shown = value;
                }
                (value, state.direction)
            });
            let (at_min, at_max) = (value <= range.min, value >= range.max);

            let separate = if reduce { Transition::NONE } else { SEPARATE };
            let mut part = |id: &'static str, x: f32, width: f32| {
                let [x, width] = animated(id, [x, width], separate, window, cx);
                Blob { x, width }
            };
            let left = if at_min { 0. } else { 64. };
            let right = if at_max { 216. } else { 152. };
            let blobs = [
                part("decrease-part", if at_min { 32. } else { 0. }, HEIGHT),
                part("value-part", left, right - left),
                part("increase-part", if at_max { 136. } else { 168. }, HEIGHT),
            ];

            let focus = ["decrease-focus", "increase-focus"].map(|id| {
                let focus = window.use_keyed_state(id, cx, |_, cx| cx.focus_handle());
                focus.read(cx).clone()
            });
            let controlled = self.value.is_some();
            let press = {
                let (state, focus, on_change) = (state.clone(), focus.clone(), self.on_change);
                Rc::new(
                    move |direction, event: &ClickEvent, window: &mut Window, cx: &mut App| {
                        // A press can come before the last one has been drawn.
                        let value = if controlled {
                            value
                        } else {
                            range.clamp(state.read(cx).value)
                        };
                        let next = range.next(value, direction);
                        if next == value {
                            return;
                        }
                        if !controlled {
                            state.update(cx, |state, cx| {
                                state.value = next;
                                cx.notify();
                            });
                        }
                        if let Some(on_change) = &on_change {
                            on_change(next, window, cx);
                        }
                        // The button that has just gone can't keep the focus. Someone using the
                        // keyboard goes on with the other one.
                        let keyboard = matches!(event, ClickEvent::Keyboard(_));
                        let ([decrease, increase], state) = (focus.clone(), state.clone());
                        window.on_next_frame(move |window, cx| {
                            let shown = state.read(cx).shown;
                            let (gone, other) = if next == range.max && shown == range.max {
                                (increase, decrease)
                            } else if next == range.min && shown == range.min {
                                (decrease, increase)
                            } else {
                                return;
                            };
                            if keyboard && range.max > range.min {
                                window.focus(&other, cx);
                            } else if gone.is_focused(window) {
                                window.blur(cx);
                            }
                        });
                    },
                )
            };

            let value_text = match &self.format_value_text {
                Some(format) => format(value),
                None => value.to_string().into(),
            };
            let summary = self.labels.summary.replace("{label}", &self.aria_label);
            let summary = summary.replace("{value}", &value_text);

            let rolls = self.render_value.is_none();
            let digits = roll(
                value,
                if rolls { direction } else { 0. },
                reduce,
                window,
                cx,
            );
            let digits: Vec<_> = digits
                .into_iter()
                .map(|digit| {
                    let shown = match (&self.render_value, &self.format) {
                        (Some(render), _) => render(digit.value, window, cx),
                        (None, Some(format)) => words(format(digit.value)),
                        (None, None) => words(digit.value.to_string().into()),
                    };
                    let shown = effect(shown)
                        .opacity(digit.opacity)
                        .blur(digit.blur)
                        .transform(crate::Transform::new().translate(0., digit.y));
                    // What leaves no longer takes up room.
                    let slot = div().flex_none();
                    let slot = if digit.leaving {
                        slot.absolute().left_0().top(px(TEXT * 0.05))
                    } else {
                        slot
                    };
                    slot.child(shown)
                })
                .collect();

            let [decrease_blob, value_blob, increase_blob] = blobs;
            let [decrease_focus, increase_focus] = focus;
            let decrease = Action {
                direction: Direction::Down,
                hidden: at_min,
                disabled: self.disabled,
                focus: decrease_focus,
                label: self.labels.decrease,
                icon: self.decrease_icon.unwrap_or_else(|| sign(lucide::MINUS)),
                press: press.clone(),
            };
            let increase = Action {
                direction: Direction::Up,
                hidden: at_max,
                disabled: self.disabled,
                focus: increase_focus,
                label: self.labels.increase,
                icon: self.increase_icon.unwrap_or_else(|| sign(lucide::PLUS)),
                press,
            };
            let decrease = place(decrease_blob).child(decrease.render("decrease", window, cx));
            let increase = place(increase_blob).child(increase.render("increase", window, cx));
            let mut root = div()
                .id(id)
                .relative()
                .flex_none()
                .h_12()
                .w(px(216.))
                .role(Role::Group)
                .aria_label(summary)
                .child(liquid(blobs.to_vec(), theme.background, theme.foreground))
                .child(decrease)
                .child(
                    place(value_blob)
                        .id("value")
                        .announce(value_text, Live::Polite)
                        .flex()
                        .items_center()
                        .justify_center()
                        .overflow_hidden()
                        .px(px(17.))
                        .text_size(px(18.))
                        .line_height(px(TEXT))
                        .medium()
                        .text_color(theme.foreground)
                        .child(
                            div()
                                .relative()
                                .flex()
                                .items_center()
                                .justify_center()
                                .min_h(px(TEXT * 1.1))
                                .overflow_hidden()
                                .children(digits),
                        ),
                )
                .child(increase);
            root.style().refine(&self.style);
            root
        })
    }
}

/// Where a part's blob is, for what goes on it.
fn place(blob: Blob) -> gpui::Div {
    div()
        .absolute()
        .left(px(blob.x))
        .top_0()
        .w(px(blob.width))
        .h_full()
}

fn sign(icon: Icon) -> AnyElement {
    icon.size_5().stroke_width(2.5).into_any_element()
}

fn words(value: SharedString) -> AnyElement {
    text(value).tabular().nowrap().into_any_element()
}

type Press = Rc<dyn Fn(Direction, &ClickEvent, &mut Window, &mut App)>;

/// The minus or the plus button.
struct Action {
    direction: Direction,
    /// There is nothing left to do in this direction.
    hidden: bool,
    disabled: bool,
    focus: FocusHandle,
    label: SharedString,
    icon: AnyElement,
    press: Press,
}

impl Action {
    fn render(self, id: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let Self {
            direction,
            hidden,
            disabled,
            focus,
            label,
            icon,
            press,
        } = self;
        let live = !hidden && !disabled;
        window.with_id(id, |window| {
            let pointer = pointer("pointer", window, cx);
            let background = if pointer.hovered && live {
                theme.muted
            } else {
                gpui::transparent_black()
            };
            let background = animated("background", background, Transition::CSS, window, cx);
            let scale = if pointer.pressed && live && !reduce {
                0.94
            } else {
                1.
            };
            let scale = animated("scale", scale, motion::SPRING_PRESS, window, cx);
            let fade = if reduce {
                Transition::NONE
            } else {
                Transition::tween(0.15, Ease::OUT)
            };
            let shown = if hidden { 0. } else { 1. };
            let shown = animated("shown", shown, fade, window, cx);
            let ringed = focus_visible("ring", &focus, window, cx) && live;

            let button = div()
                .id(id)
                .relative()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .text_color(theme.foreground)
                .track_focus(&focus.tab_stop(live))
                .when(!hidden, |this| {
                    let button = this.role(Role::Button).aria_label(label);
                    button.aria_disabled(disabled)
                })
                .when(live, |this| {
                    this.cursor(CursorStyle::PointingHand)
                        .on_click(move |event, window, cx| press(direction, event, window, cx))
                })
                .when(ringed, |this| {
                    this.child(box_shadow(px(9999.), [ring(2., theme.ring)]))
                })
                // Inside a border that can't be seen.
                .child(div().absolute().inset(px(1.)).rounded_full().bg(background))
                .child(effect(icon).opacity(shown).blur(2. * (1. - shown)));
            effect(pointer.track(button))
                .opacity(if disabled { 0.5 } else { 1. })
                .transform(crate::Transform::new().scale(scale))
        })
    }
}

/// One of the values that show while one replaces another.
struct Digit {
    value: f64,
    leaving: bool,
    opacity: f32,
    blur: f32,
    y: f32,
}

/// `value` coming in from `direction`, and those it replaces. Each leaves the way it was told to
/// when it came, as beUI's do: `AnimatePresence` hands an element that leaves no news.
fn roll(value: f64, direction: f32, reduce: bool, window: &mut Window, cx: &mut App) -> Vec<Digit> {
    let far = TEXT * 0.32;
    let (enter, exit) = if reduce {
        (Transition::NONE, Transition::NONE)
    } else {
        (
            Transition::tween(0.18, Ease::OUT),
            Transition::tween(0.12, Ease::OUT),
        )
    };
    let values = presence_list("values", &[value], enter, exit, window, cx);
    let values = values.into_iter().map(|item: Present<f64>| {
        let open = item.presence.open;
        window.with_id(("value", item.key.to_bits()), |window| {
            let came = window.use_keyed_state("came", cx, |_, _| direction);
            let came = came.update(cx, |came, _| {
                if open {
                    *came = direction;
                }
                *came
            });
            let first = if item.initial {
                [1., 0., 0.]
            } else {
                [0.35, 2., direction * far]
            };
            let (goal, transition) = if open {
                ([1., 0., 0.], enter)
            } else {
                ([0., 2., -came * far], exit)
            };
            let [opacity, blur, y] = animated_from("look", first, goal, transition, window, cx);
            Digit {
                value: item.key,
                leaving: !open,
                opacity,
                blur,
                y,
            }
        })
    });
    values.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{TestAppContext, VisualTestContext};
    use std::{cell::RefCell, rc::Rc};

    #[test]
    fn steps_count_from_the_minimum_and_stop_at_both_ends() {
        let range = Range::new(1., 10., 4.);
        assert_eq!(range.next(1., Direction::Up), 5.);
        assert_eq!(range.next(9., Direction::Up), 10.);
        assert_eq!(range.next(10., Direction::Up), 10.);
        assert_eq!(range.next(10., Direction::Down), 9.);
        assert_eq!(range.next(6., Direction::Down), 5.);
        assert_eq!(range.next(1., Direction::Down), 1.);
    }

    #[test]
    fn fractions_stay_clean() {
        let range = Range::new(0., 1., 0.1);
        assert_eq!(range.next(0.2, Direction::Up), 0.3);
        assert_eq!(range.next(0.3, Direction::Down), 0.2);
    }

    #[test]
    fn nonsense_becomes_a_range_with_one_value() {
        let range = Range::new(5., 1., 0.);
        assert_eq!((range.min, range.max, range.step), (5., 5., 1.));
        assert_eq!(range.clamp(f64::NAN), 5.);
        assert_eq!(Range::new(f64::NAN, f64::INFINITY, -1.).clamp(3.), 0.);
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

    type Heard = Rc<RefCell<Vec<f64>>>;

    fn stepper(
        make: impl Fn() -> AdaptiveStepper + 'static,
        cx: &mut TestAppContext,
    ) -> (Heard, &mut VisualTestContext) {
        let heard = Heard::default();
        let log = heard.clone();
        let draw = move |_: &mut App| {
            let log = log.clone();
            let stepper = make().on_change(move |value, _, _| log.borrow_mut().push(value));
            stepper.into_any_element()
        };
        (heard, open(draw, cx))
    }

    #[gpui::test]
    fn it_steps_to_an_end_and_rests(cx: &mut TestAppContext) {
        let make = || AdaptiveStepper::new("stepper").default_value(1.).max(3.);
        let (heard, cx) = stepper(make, cx);
        // The button is gone after the second press, and the value is where it was.
        for _ in 0..4 {
            click(cx, 192.);
            frames(cx, 2);
        }
        assert_eq!(*heard.borrow(), [2., 3.]);
        frames(cx, 100);
        assert_eq!(frames(cx, 10), 0, "never comes to rest");
        click(cx, 24.);
        assert_eq!(heard.borrow().last(), Some(&2.));
    }

    #[gpui::test]
    fn an_app_can_refuse_a_step(cx: &mut TestAppContext) {
        let (heard, cx) = stepper(|| AdaptiveStepper::new("stepper").value(2.), cx);
        click(cx, 192.);
        click(cx, 192.);
        assert_eq!(*heard.borrow(), [3., 3.]);
        frames(cx, 100);
        assert_eq!(frames(cx, 10), 0, "never comes to rest");
    }

    #[gpui::test]
    fn the_keyboard_goes_on_with_the_button_that_is_left(cx: &mut TestAppContext) {
        let make = || AdaptiveStepper::new("stepper").default_value(2.).max(3.);
        let (heard, cx) = stepper(make, cx);
        cx.update(|window, cx| {
            window.focus_next(cx);
            window.focus_next(cx);
        });
        for key in ["enter", "enter"] {
            frames(cx, 2);
            cx.simulate_keystrokes(key);
            cx.simulate_event(gpui::KeyUpEvent {
                keystroke: gpui::Keystroke::parse(key).unwrap(),
            });
        }
        assert_eq!(*heard.borrow(), [3., 2.]);
    }

    #[gpui::test]
    fn a_screen_reader_hears_the_value(cx: &mut TestAppContext) {
        let tree = crate::aria::testing::read(cx, || {
            AdaptiveStepper::new("guests")
                .default_value(2.)
                .disabled(true)
        });
        assert!(tree.contains(r#"Label ="2" polite"#), "{tree}");
        assert!(tree.contains("disabled"), "{tree}");
    }
}
