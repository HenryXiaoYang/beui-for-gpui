use super::{Button, ButtonSize, ButtonVariant};
use crate::{
    aria::announcement,
    in_sight::in_sight,
    motion::{Present, SPRING_SWAP, presence_list},
    prelude::*,
    text::{Shaped, paint_line},
    vector::drawing,
};
use beui_enhance::without_font_smoothing;
use gpui::{ClickEvent, FocusHandle};
use std::rc::Rc;
use unicode_segmentation::UnicodeSegmentation as _;

/// What a [`StatefulButton`] is doing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonState {
    /// Shows the label, followed by the icon if there is one.
    #[default]
    Idle,
    /// Shows a spinner before the loading text, and disables the button.
    Loading,
    /// Shows a check before the success text. The button takes clicks again, and stays like this
    /// until you set another state.
    Success,
    /// Shows a cross before the error text. The button takes clicks again, so that the user can
    /// retry.
    Error,
}

/// A [`Button`] that shows the progress of what it started: its label rolls over letter by letter
/// and an icon joins in as [`state`](Self::state) changes. Labels are plain text here, where
/// beUI's can be any element.
///
/// ```
/// # use beui::{button::{ButtonState, StatefulButton}, prelude::*};
/// # let state = ButtonState::Idle;
/// StatefulButton::new("save")
///     .state(state)
///     .label("Save changes")
///     .loading_text("Saving")
///     .success_text("Saved")
///     .icon(lucide::ARROW_RIGHT);
/// ```
#[derive(IntoElement)]
pub struct StatefulButton {
    button: Button,
    state: ButtonState,
    label: SharedString,
    loading_text: SharedString,
    success_text: SharedString,
    error_text: SharedString,
    icon: Option<AnyElement>,
}

impl StatefulButton {
    /// An idle button without a label. `id` must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            button: Button::new(id),
            state: ButtonState::Idle,
            label: SharedString::default(),
            loading_text: "Loading".into(),
            success_text: "Done".into(),
            error_text: "Try again".into(),
            icon: None,
        }
    }

    /// What to show. [`ButtonState::Idle`] by default.
    pub fn state(mut self, state: ButtonState) -> Self {
        self.state = state;
        self
    }

    /// The text while idle.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// The text while loading, "Loading" by default.
    pub fn loading_text(mut self, text: impl Into<SharedString>) -> Self {
        self.loading_text = text.into();
        self
    }

    /// The text after a success, "Done" by default.
    pub fn success_text(mut self, text: impl Into<SharedString>) -> Self {
        self.success_text = text.into();
        self
    }

    /// The text after an error, "Try again" by default.
    pub fn error_text(mut self, text: impl Into<SharedString>) -> Self {
        self.error_text = text.into();
        self
    }

    /// Follows the label while idle.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }
}

forward!(StatefulButton:
    aria_label(label: impl Into<SharedString>),
    variant(variant: ButtonVariant),
    size(size: ButtonSize),
    press_scale(scale: f32),
    ripple(ripple: bool),
    sound(sound: bool),
    disabled(disabled: bool),
    aria_disabled(disabled: bool),
    toggled(on: bool),
    track_focus(focus: &FocusHandle),
    on_click(handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static),
);

impl Styled for StatefulButton {
    fn style(&mut self) -> &mut StyleRefinement {
        self.button.style()
    }
}

impl RenderOnce for StatefulButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            mut button,
            state,
            label,
            loading_text,
            success_text,
            error_text,
            icon,
        } = self;
        let label = match state {
            ButtonState::Idle => label,
            ButtonState::Loading => loading_text,
            ButtonState::Success => success_text,
            ButtonState::Error => error_text,
        };
        button.aria_label.get_or_insert_with(|| label.clone());
        button.busy = state == ButtonState::Loading;
        button.disabled |= button.busy;
        let news = (state != ButtonState::Idle).then(|| announcement("news", label.clone()));
        button.child(Content { state, label, icon }).children(news)
    }
}

/// Everything inside the button. A component of its own, so that it measures text in the button's
/// style.
#[derive(IntoElement)]
struct Content {
    state: ButtonState,
    label: SharedString,
    icon: Option<AnyElement>,
}

/// The icon before the label: which one, and how many there were before it.
struct Lead {
    state: ButtonState,
    nth: usize,
}

const FAREWELL: f32 = 0.16;
const STAGGER: f32 = 0.025;
const BLUR: f32 = 6.;
/// How everything fades with reduced motion.
const FADE: Transition = Transition::tween(0.15, Ease::CSS_OUT);

impl RenderOnce for Content {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { state, label, icon } = self;
        let lead = window.use_keyed_state("lead", cx, |_, _| Lead { state, nth: 0 });
        // Going from one of these states to another replaces the icon at once.
        let (shown, nth) = lead.update(cx, |lead, _| {
            if state != ButtonState::Idle && state != lead.state {
                *lead = Lead {
                    state,
                    nth: lead.nth + 1,
                };
            }
            (lead.state, lead.nth)
        });
        let busy = state != ButtonState::Idle;
        let lead = (shown != ButtonState::Idle)
            .then(|| icon_look(("lead", nth), busy, nth == 0, window, cx))
            .flatten()
            .map(|look| {
                let still = motion::reduced_motion(cx);
                let (spins, icon) = match shown {
                    ButtonState::Success => (false, lucide::CHECK.size_4()),
                    ButtonState::Error => (false, lucide::X.size_4()),
                    _ => {
                        let turns = if still {
                            0.
                        } else {
                            motion::elapsed(("spin", nth), (), Some(0.), window, cx)
                        };
                        let icon = lucide::LOADER_CIRCLE.size_4();
                        (!still, icon.rotate(turns.fract() * 360.))
                    }
                };
                look.show(in_sight(spins, icon))
            });
        let trail = icon.and_then(|icon| {
            let look = icon_look("trail", !busy, !busy, window, cx)?;
            Some(look.show(icon))
        });
        let label = labels(state, label, window, cx);
        div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .children(lead)
            .child(label)
            .children(trail)
    }
}

/// An icon on its way in or out, which makes and gives back its own room.
struct IconLook {
    /// `None` leaves the icon its own width.
    width: Option<f32>,
    opacity: f32,
    scale: f32,
    blur: f32,
}

impl IconLook {
    fn show(self, icon: impl IntoElement) -> AnyElement {
        let slot = div()
            .flex()
            .flex_none()
            .overflow_hidden()
            .when_some(self.width, |this, width| this.w(px(width)))
            .child(
                // Centred once there is room for it, and cut on the right until then.
                div()
                    .flex()
                    .flex_none()
                    .min_w_full()
                    .justify_center()
                    .child(icon),
            );
        effect(slot)
            .transform(crate::Transform::new().scale(self.scale))
            .opacity(self.opacity)
            .blur(self.blur)
            .into_any_element()
    }
}

/// `None` once it has left. `still` starts it where it is going.
fn icon_look(
    id: impl Into<ElementId>,
    open: bool,
    still: bool,
    window: &mut Window,
    cx: &mut App,
) -> Option<IconLook> {
    window.with_id(id, |window| {
        let reduced = motion::reduced_motion(cx);
        let transition = match (reduced, open) {
            (true, _) => FADE,
            (false, true) => SPRING_SWAP,
            (false, false) => Transition::tween(FAREWELL, Ease::OUT),
        };
        let target = f32::from(u8::from(open));
        let from = if still { target } else { 0. };
        let shown = animated_from("shown", from, target, transition, window, cx);
        // Apart, because a spring over pixels stops sooner than one over fractions.
        let width = animated_from("width", from * 24., target * 24., transition, window, cx);
        if !open && shown == 0. {
            return None;
        }
        let (scale, blur) = if reduced {
            (1., 0.)
        } else {
            (0.7 + 0.3 * shown, (BLUR * (1. - shown)).max(0.))
        };
        Some(IconLook {
            width: (!reduced).then_some(width.max(0.)),
            opacity: shown,
            scale,
            blur,
        })
    })
}

/// A label set letter by letter, without kerning, as inline blocks are.
struct Letters {
    letters: Vec<(Shaped, f32)>,
    width: f32,
}

impl Letters {
    fn new(label: &str, window: &mut Window) -> Rc<Self> {
        let style = window.text_style();
        let mut width = 0.;
        let mut letters = Vec::new();
        for letter in label.graphemes(true) {
            let shaped = text(letter.to_string()).shape(&style, window);
            let advance = shaped.clusters.last().map_or(0., |cluster| cluster.right);
            letters.push((shaped, width));
            // Chromium's boxes are whole 1/64 pixels.
            width += (advance * 64.).ceil() / 64.;
        }
        Rc::new(Self { letters, width })
    }

    fn element(self: &Rc<Self>, nth: usize) -> impl IntoElement + use<> {
        let this = self.clone();
        drawing(move |bounds, window, _| {
            let Some((shaped, x)) = this.letters.get(nth) else {
                return;
            };
            let origin = bounds.origin + point(px(*x), px(shaped.baseline));
            let style = window.text_style();
            without_font_smoothing(|| {
                for line in shaped.wrap(None, None) {
                    paint_line(shaped, &line, origin, &style, window);
                }
            });
        })
        .cover()
    }
}

/// The label and those it is taking over from, in a box that glides to the label's width.
fn labels(
    state: ButtonState,
    label: SharedString,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let reduced = motion::reduced_motion(cx);
    let height = f32::from(window.text_style().line_height_in_pixels(window.rem_size()));
    // The width is the browser's `offsetWidth`, a whole number.
    let width = if reduced {
        let shaped = text(label.clone()).shape(&window.text_style(), window);
        shaped.clusters.last().map_or(0., |cluster| cluster.right)
    } else {
        Letters::new(&label, window).width
    }
    .round();
    let glide = if reduced {
        Transition::NONE
    } else {
        SPRING_SWAP
    };
    let width = animated("width", width, glide, window, cx);

    let last = window.use_keyed_state("last", cx, |_, _| (label.clone(), 0));
    let leaving = last.update(cx, |(last, leaving), _| {
        if *last != label {
            *leaving = last.graphemes(true).count();
            *last = label.clone();
        }
        *leaving
    });
    // Until the last letter of the label that leaves has gone.
    let exit = if reduced {
        FADE
    } else {
        let wait = leaving.saturating_sub(1) as f32 * STAGGER * 0.5;
        Transition::tween(FAREWELL + wait, Ease::LINEAR)
    };
    let layers = presence_list("labels", &[(state as usize, label)], FADE, exit, window, cx);
    div()
        .relative()
        .flex_none()
        .w(px(width.max(0.)))
        .h(px(height))
        .overflow_hidden()
        .children(layers.into_iter().map(|layer| {
            let (state, label) = &layer.key;
            let id = ElementId::NamedInteger(label.clone(), *state as u64);
            window.with_id(id, |window| {
                if reduced {
                    let opacity = if layer.initial && layer.presence.open {
                        1.
                    } else {
                        layer.presence.progress
                    };
                    return effect(div().cover().child(text(label.clone()).nowrap()))
                        .opacity(opacity)
                        .into_any_element();
                }
                letters(&layer, height, window, cx)
            })
        }))
}

fn letters(
    layer: &Present<(usize, SharedString)>,
    height: f32,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let set = Letters::new(&layer.key.1, window);
    // Opacity, offset as a percentage of the height, and blur.
    const SHOWN: [f32; 3] = [1., 0., 0.];
    let letters = (0..set.letters.len()).map(|nth| {
        let delay = nth as f32 * STAGGER;
        let (target, transition) = if layer.presence.open {
            (SHOWN, SPRING_SWAP.delay(delay))
        } else {
            let exit = Transition::tween(FAREWELL, Ease::OUT).delay(delay * 0.5);
            ([0., -105., BLUR], exit)
        };
        let from = if layer.initial {
            SHOWN
        } else {
            [0., 105., BLUR]
        };
        let [opacity, y, blur] =
            animated_from(("letter", nth), from, target, transition, window, cx);
        effect(set.element(nth))
            .transform(crate::Transform::new().translate(0., y / 100. * height))
            .opacity(opacity)
            .blur(blur.max(0.))
    });
    div()
        .cover()
        .children(letters.collect::<Vec<_>>())
        .into_any_element()
}
