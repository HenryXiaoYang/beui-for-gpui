//! Pin button.

use crate::{
    Transform,
    motion::keyframes,
    overlay::Side,
    prelude::*,
    shared::pill::{self, Action, Look, Pill, Shape, pill_button},
    tooltip::Tooltip,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use std::rc::Rc;

type OnPinnedChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// A pin toggle. Pinning lifts and leans the pin, then drops it into place with a bounce while a
/// ring pulses at its tip and the head fills. Unpinning pops it up and back to the outline.
///
/// It keeps its own state unless [`pinned`](Self::pinned) is given.
///
/// ```
/// # use beui::{pin_button::PinButton, prelude::*};
/// PinButton::new("pin")
///     .name("Launch checklist")
///     .on_pinned_change(|pinned, _, _| println!("pinned: {pinned}"));
/// ```
#[derive(IntoElement)]
pub struct PinButton {
    pill: Pill,
    pinned: Option<bool>,
    default_pinned: bool,
    on_pinned_change: Option<OnPinnedChange>,
    icon_only: bool,
    name: Option<SharedString>,
    labels: PinButtonLabels,
}

/// The words of a [`PinButton`].
#[derive(Clone, Debug, PartialEq)]
pub struct PinButtonLabels {
    /// Stands beside the pin while it is out, and names the button unless it has a
    /// [`name`](PinButton::name). "Pin" by default.
    pub pin: SharedString,
    /// Stands beside the pin while it is in. "Pinned" by default.
    pub pinned: SharedString,
    /// Names the button when it has a [`name`](PinButton::name), which replaces `{name}`. "Pin
    /// {name}" by default.
    pub pin_name: SharedString,
}

impl Default for PinButtonLabels {
    fn default() -> Self {
        Self {
            pin: "Pin".into(),
            pinned: "Pinned".into(),
            pin_name: "Pin {name}".into(),
        }
    }
}

impl PinButton {
    /// An unpinned button with a word beside the pin. `id` is unique among its siblings, and its
    /// own state is kept under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            pill: Pill::new(id),
            pinned: None,
            default_pinned: false,
            on_pinned_change: None,
            icon_only: false,
            name: None,
            labels: PinButtonLabels::default(),
        }
    }

    /// Whether the item is pinned, when the caller keeps that.
    pub fn pinned(mut self, pinned: bool) -> Self {
        self.pinned = Some(pinned);
        self
    }

    /// Whether it starts pinned, when it keeps its own state.
    pub fn default_pinned(mut self, pinned: bool) -> Self {
        self.default_pinned = pinned;
        self
    }

    /// Called with the new state on each press.
    pub fn on_pinned_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_pinned_change = Some(Rc::new(handler));
        self
    }

    /// Shows its name in a tooltip instead of Pin and Pinned next to the icon.
    pub fn icon_only(mut self, icon_only: bool) -> Self {
        self.icon_only = icon_only;
        self
    }

    /// What is being pinned, for the tooltip and assistive technology.
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }
}

pill_button!(
    PinButton,
    PinButtonLabels,
    "Plays a snap on pin and a soft lift on unpin."
);

/// How high the pin lifts and how far it leans before it drops.
const LIFT: f32 = -7.;
const LEAN: f32 = -22.;
/// And when it is pulled out.
const POP: f32 = -6.;
const POP_LEAN: f32 = 18.;
const WIND_UP_SECONDS: f32 = 0.12;
const WIND_UP: Transition = Transition::tween(WIND_UP_SECONDS, Ease::OUT);
/// Underdamped, so that the pin bounces as it seats.
const LAND: Transition = Transition::spring(640., 12., 0.6);
const SHADOW_LAND_SECONDS: f32 = 0.14;
const SHADOW_LAND: Transition = Transition::tween(SHADOW_LAND_SECONDS, Ease::OUT);
const SHADOW_OUT: Transition = Transition::tween(0.3, Ease::OUT).delay(0.12);
const UNPIN_SECONDS: f32 = 0.24;
const UNPIN_TIMES: [f32; 3] = [0., 0.4, 1.];
const RING_SECONDS: f32 = 0.4;
const RING_DELAY: f32 = 0.06;
/// Until the ring and the shadow are over.
const LANDED_SECONDS: f32 = 0.7;
const FILL: Transition = Transition::tween(0.2, Ease::OUT);
const DRAIN: Transition = Transition::tween(0.12, Ease::OUT);

/// What the pin is doing. Each step starts in the frame in which the one before has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Rest,
    WindUp,
    Land,
    Unpin,
}

struct State {
    /// Its own state, when the caller doesn't keep it.
    own: bool,
    /// What it was in the last frame.
    seen: bool,
    step: Step,
    /// How many steps there have been.
    steps: usize,
}

impl State {
    fn new(pinned: bool) -> Self {
        Self {
            own: pinned,
            seen: pinned,
            step: Step::Rest,
            steps: 0,
        }
    }

    fn go(&mut self, step: Step) {
        self.step = step;
        self.steps += 1;
    }
}

impl RenderOnce for PinButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.pill.id.clone();
        window.with_id(id.clone(), |window| {
            let start = self.pinned.unwrap_or(self.default_pinned);
            let state = window.use_keyed_state("state", cx, |_, _| State::new(start));
            let still = motion::reduced_motion(cx);
            let pinned = state.update(cx, |state, _| {
                let pinned = self.pinned.unwrap_or(state.own);
                if state.seen != pinned {
                    state.seen = pinned;
                    state.go(match pinned {
                        _ if still => Step::Rest,
                        true => Step::WindUp,
                        false => Step::Unpin,
                    });
                }
                pinned
            });
            let pointer = pointer("pointer", window, cx);
            let look = if pinned {
                Look::tinted(cx)
            } else {
                Look::quiet(self.pill.hovered(&pointer), cx)
            };
            let icon = icon(&state, pinned, window, cx);
            let labels = self.labels;
            let name = pill::named(self.name, &labels.pin_name, &labels.pin);
            let word = if pinned { labels.pinned } else { labels.pin };

            let (sound, controlled) = (self.pill.sound, self.pinned.is_some());
            let on_pinned_change = self.on_pinned_change;
            let press: Action = Rc::new(move |window, cx| {
                // A press can come before the last one has been drawn.
                let pinned = if controlled {
                    pinned
                } else {
                    state.read(cx).own
                };
                let next = !pinned;
                if sound && next {
                    crate::sounds::SNAP.play(cx);
                } else if sound {
                    crate::sounds::LIFT.play(cx);
                }
                if !controlled {
                    state.update(cx, |state, cx| {
                        state.own = next;
                        cx.notify();
                    });
                }
                if let Some(on_pinned_change) = &on_pinned_change {
                    on_pinned_change(next, window, cx);
                }
            });
            let shape = Shape {
                height: 32.,
                look,
                press: 0.95,
                gap: true,
            };
            let icon_only = self.icon_only;
            let label = name.clone();
            let button = self.pill.show(pointer, shape, press, window, cx, |button| {
                let button = button
                    .aria_label(label)
                    .aria_toggled(pinned.into())
                    .child(icon);
                if icon_only {
                    button.w_8().justify_center()
                } else {
                    button.pl_2p5().pr_2().child(pill::word(word))
                }
            });
            if icon_only {
                let tooltip = Tooltip::new(id).label(name).side(Side::Top);
                tooltip.child(button).into_any_element()
            } else {
                button.into_any_element()
            }
        })
    }
}

/// The pin, over its shadow and the ring where its tip lands.
fn icon(
    state: &gpui::Entity<State>,
    pinned: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let still = motion::reduced_motion(cx);
    let State { step, steps, .. } = *state.read(cx);
    let length = match step {
        Step::Rest => 0.,
        Step::WindUp => WIND_UP_SECONDS,
        Step::Land => LANDED_SECONDS,
        Step::Unpin => UNPIN_SECONDS,
    };
    let mut seconds = motion::elapsed("step", steps, Some(length), window, cx);
    let mut step = step;
    if step == Step::WindUp && seconds >= WIND_UP_SECONDS {
        step = Step::Land;
        let steps = state.update(cx, |state, _| {
            state.go(step);
            state.steps
        });
        seconds = motion::elapsed("step", steps, Some(LANDED_SECONDS), window, cx);
    }

    let t = seconds / UNPIN_SECONDS;
    let (y, lean, transition) = match step {
        Step::Rest => (0., 0., Transition::NONE),
        Step::WindUp => (LIFT, LEAN, WIND_UP),
        Step::Land => (0., 0., LAND),
        Step::Unpin => {
            let pop = |to| keyframes(&[0., to, 0.], &UNPIN_TIMES, Ease::OUT, t);
            (pop(POP), pop(POP_LEAN), Transition::NONE)
        }
    };
    let y = animated("y", y, transition, window, cx);
    let lean = animated("lean", lean, transition, window, cx);

    let (size, shown, transition) = match step {
        Step::Rest => (1., 0., Transition::NONE),
        Step::WindUp => (0.5, 0.25, WIND_UP),
        Step::Land if seconds < SHADOW_LAND_SECONDS => (1., 0.6, SHADOW_LAND),
        Step::Land => (1., 0., SHADOW_OUT),
        Step::Unpin => {
            let out = Ease::OUT.at(t);
            // The browser takes the middle one of beUI's three times for the end of the fade.
            let shown = 0.5 * (1. - out / UNPIN_TIMES[1]).max(0.);
            (1. - 0.6 * out, shown, Transition::NONE)
        }
    };
    let size = animated("shadow", size, transition, window, cx);
    let shown = animated("shadow shown", shown, transition, window, cx);
    // As with the ring, a drawing can be between pixels where an element can't.
    let shadow = drawing(move |bounds, window, _| {
        let color = window.text_style().color;
        let at = Placement::at(bounds.origin + point(px(8.), px(8. + 0.94 * 16.)), 1.);
        SvgPath::parse("M-3-2h6a2 2 0 0 1 0 4h-6a2 2 0 0 1 0-4z").fill(at, color, window);
    });
    let shadow = (shown > 0.).then(|| {
        // The blur shrinks with it.
        let shadow = effect(shadow.size_full())
            .blur(1.)
            .origin(0.25, 0.25 + 0.94 / 2.)
            .transform(Transform::new().scale(size))
            .opacity(shown);
        div()
            .absolute()
            .left_0()
            .top(px(-8.))
            .size(px(32.))
            .child(shadow)
    });

    let primary = cx.theme().primary;
    let out = Ease::OUT.at((seconds - RING_DELAY) / RING_SECONDS);
    let ring = (step == Step::Land && out < 1.).then(|| {
        drawing(move |bounds, window, _| {
            let scale = 0.4 + 2.2 * out;
            let at = Placement::at(bounds.origin + point(px(8.), px(0.92 * 16.)), scale);
            let ring = SvgPath::parse("M-2.5 0a2.5 2.5 0 1 0 5 0a2.5 2.5 0 1 0-5 0Z");
            let color = alpha(primary, 0.9 * (1. - out));
            ring.stroke(Stroke::new(1.), at, color, window);
        })
        .cover()
    });

    let fill = match pinned {
        true if still => FILL,
        true => FILL.delay(0.12),
        false => DRAIN,
    };
    let fill = animated("fill", f32::from(u8::from(pinned)), fill, window, cx);
    let pin = move |filled: bool| {
        drawing(move |bounds, window, _| {
            let color = window.text_style().color;
            let mut at = Placement::fit(bounds, 24., 24.).rotated(lean);
            // It leans about the tip, which stays over the spot it lands on.
            at.pivot = [12., 0.92 * 24.];
            at.origin.y += px(y);
            for path in lucide::PIN.paths() {
                let path = SvgPath::parse(path);
                if filled {
                    path.fill(at, color, window);
                }
                path.stroke(Stroke::round(2.), at, color, window);
            }
        })
        .size_full()
    };
    let filled = (fill > 0.).then(|| div().cover().child(effect(pin(true)).opacity(fill)));
    div()
        .relative()
        .flex_none()
        .size_4()
        .children(shadow)
        .children(ring)
        .child(div().cover().child(pin(false)))
        .children(filled)
}
