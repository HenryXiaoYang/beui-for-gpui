//! Add to cart button.

use crate::{
    Transform,
    interaction::focus_visible,
    number::{DigitSwap, DigitSwapDirection},
    prelude::*,
};
use gpui::{CursorStyle, Entity, FocusHandle, Role};
use std::rc::Rc;

type OnQuantityChange = Rc<dyn Fn(u32, &mut Window, &mut App)>;

/// An add to cart button that morphs into a quantity stepper: the pill resizes, the label folds
/// away, and minus and plus open out from the centre around a rolling count. Removing the last item
/// folds it back.
///
/// It keeps its own quantity unless [`quantity`](Self::quantity) is given.
///
/// ```
/// # use beui::{add_to_cart::AddToCart, prelude::*};
/// AddToCart::new("mug")
///     .max(10)
///     .on_quantity_change(|quantity, _, _| println!("{quantity} mugs"));
/// ```
#[derive(IntoElement)]
pub struct AddToCart {
    id: ElementId,
    quantity: Option<u32>,
    default_quantity: u32,
    on_quantity_change: Option<OnQuantityChange>,
    max: u32,
    disabled: bool,
    labels: AddToCartLabels,
    sound: bool,
    morph_width: bool,
    style: StyleRefinement,
}

/// The words of an [`AddToCart`]. All but `add` are only for assistive technology.
#[derive(Clone, Debug, PartialEq)]
pub struct AddToCartLabels {
    pub add: SharedString,
    pub increase: SharedString,
    pub decrease: SharedString,
    pub remove: SharedString,
    /// `{count}` stands for how many are in the cart.
    pub quantity: SharedString,
}

impl Default for AddToCartLabels {
    fn default() -> Self {
        Self {
            add: "Add to cart".into(),
            increase: "Add one".into(),
            decrease: "Remove one".into(),
            remove: "Remove from cart".into(),
            quantity: "{count} in cart".into(),
        }
    }
}

impl AddToCart {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            quantity: None,
            default_quantity: 0,
            on_quantity_change: None,
            max: 99,
            disabled: false,
            labels: AddToCartLabels::default(),
            sound: false,
            morph_width: true,
            style: StyleRefinement::default(),
        }
    }

    /// Items in the cart, when the caller keeps that. 0 shows the add button.
    pub fn quantity(mut self, quantity: u32) -> Self {
        self.quantity = Some(quantity);
        self
    }

    /// Items in the cart to start with, when it keeps its own quantity.
    pub fn default_quantity(mut self, quantity: u32) -> Self {
        self.default_quantity = quantity;
        self
    }

    /// Called with the new quantity when an item is added or removed.
    pub fn on_quantity_change(
        mut self,
        handler: impl Fn(u32, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_quantity_change = Some(Rc::new(handler));
        self
    }

    /// The most items one cart line can hold. 99 by default.
    pub fn max(mut self, max: u32) -> Self {
        self.max = max;
        self
    }

    /// Blocks adding and stepping, and dims the button.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn labels(mut self, labels: AddToCartLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Plays a drop on add, a tick per step and a crumple on remove.
    pub fn sound(mut self) -> Self {
        self.sound = true;
        self
    }

    /// Whether the pill resizes to fit what it shows. On by default. Turn it off and give it a
    /// width, for example `w_full()`, to keep one size.
    pub fn morph_width(mut self, morph: bool) -> Self {
        self.morph_width = morph;
        self
    }
}

impl Styled for AddToCart {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

const EXIT: Transition = Transition::tween(0.14, Ease::OUT);
const FADE_IN: Transition = Transition::tween(0.12, Ease::OUT);
/// [`motion::SPRING_SWAP`] as `motion` plays it for a CSS string such as `"blur(3px)"`: from rest.
const SWAP_FROM_REST: Transition = Transition::Spring {
    stiffness: 460.,
    damping: 30.,
    mass: 0.55,
    delay: 0.,
    cutoff: Some(1.),
};
/// How far toward the centre the controls start.
const SPREAD: f32 = 10.;
const BLUR: f32 = 3.;

struct State {
    /// Its own quantity, when the caller doesn't keep it.
    own: u32,
    direction: DigitSwapDirection,
    /// Whether a press is swapping the faces, so focus has to follow.
    move_focus: bool,
    /// Whether the stepper showed in the last frame.
    seen: bool,
}

/// The two faces of the pill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Face {
    Add,
    Stepper,
}

/// What a press does.
#[derive(Clone)]
struct Change {
    state: Entity<State>,
    quantity: u32,
    max: u32,
    controlled: bool,
    sound: bool,
    on_quantity_change: Option<OnQuantityChange>,
}

impl Change {
    fn to(&self, next: u32, window: &mut Window, cx: &mut App) {
        let next = next.min(self.max);
        if next == self.quantity {
            return;
        }
        let more = next > self.quantity;
        if self.sound {
            match (self.quantity, next) {
                (0, _) => crate::sounds::DROP.play(cx),
                (_, 0) => crate::sounds::DELETE.play(cx),
                _ => crate::sounds::TICK.play_with(1., if more { 1.1 } else { 0.9 }, cx),
            }
        }
        self.state.update(cx, |state, cx| {
            state.move_focus |= (next > 0) != (self.quantity > 0);
            state.direction = if more {
                DigitSwapDirection::Up
            } else {
                DigitSwapDirection::Down
            };
            if !self.controlled {
                state.own = next;
            }
            cx.notify();
        });
        if let Some(on_quantity_change) = &self.on_quantity_change {
            on_quantity_change(next, window, cx);
        }
    }
}

impl RenderOnce for AddToCart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        window.with_id(self.id.clone(), |window| {
            let start = self.quantity.unwrap_or(self.default_quantity);
            let state = window.use_keyed_state("state", cx, |_, _| State {
                own: start,
                direction: DigitSwapDirection::Up,
                move_focus: false,
                seen: start > 0,
            });
            let quantity = self.quantity.unwrap_or(state.read(cx).own);
            let in_cart = quantity > 0;
            let focus = |id, window: &mut Window, cx: &mut App| {
                window
                    .use_keyed_state(id, cx, |_, cx| cx.focus_handle())
                    .read(cx)
                    .clone()
            };
            let handles = Handles {
                add: focus("add-focus", window, cx),
                decrease: focus("decrease-focus", window, cx),
                increase: focus("increase-focus", window, cx),
            };
            let (direction, follow) = state.update(cx, |state, _| {
                let follow = state.seen != in_cart && std::mem::take(&mut state.move_focus);
                state.seen = in_cart;
                (state.direction, follow)
            });
            if follow {
                let to = if in_cart {
                    &handles.increase
                } else {
                    &handles.add
                };
                let to = to.clone();
                window.defer(cx, move |window, cx| window.focus(&to, cx));
            }

            let change = Change {
                state,
                quantity,
                max: self.max,
                controlled: self.quantity.is_some(),
                sound: self.sound,
                on_quantity_change: self.on_quantity_change.clone(),
            };
            let shown = if in_cart { Face::Stepper } else { Face::Add };
            let width = self.morph_width.then(|| {
                // In whole pixels, as the DOM's `offsetWidth` that beUI reads.
                let width = self.face_width(shown, quantity, window).round();
                let resize = if reduce {
                    Transition::NONE
                } else {
                    motion::SPRING_SWAP
                };
                animated("width", px(width), resize, window, cx)
            });

            let pill_bounds = bounds_tracker("pill", window, cx);
            let present =
                motion::presence_list("faces", &[shown], motion::SPRING_SWAP, EXIT, window, cx);
            let faces: Vec<_> = present
                .into_iter()
                .map(|item| {
                    let open = item.presence.open;
                    let face = item.key;
                    let id = if face == Face::Add { "add" } else { "stepper" };
                    window.with_id(id, |window| {
                        let bounds = bounds_tracker("bounds", window, cx);
                        // A face that leaves stays where it was, as wide as it was.
                        let popped = window.use_keyed_state("popped", cx, |_, _| None);
                        let last = pill_bounds.get(cx).zip(bounds.get(cx));
                        let popped = popped.update(cx, |popped, _| {
                            if open {
                                *popped = None;
                            } else if popped.is_none() {
                                *popped = last.map(|(pill, face)| {
                                    let left = face.left() - pill.left();
                                    (left.round(), face.size.width.round())
                                });
                            }
                            *popped
                        });
                        let element = Side {
                            open,
                            start_in: item.initial,
                            reduce,
                            ink: theme.primary_foreground,
                        };
                        let element = match face {
                            Face::Add => self.add_face(element, &handles, &change, window, cx),
                            Face::Stepper => {
                                self.stepper(element, direction, &handles, &change, window, cx)
                            }
                        };
                        let mut place = div().flex_none().child(bounds.probe()).child(element);
                        if open {
                            place = place.relative();
                        } else {
                            place = place.absolute().top_0();
                            if let Some((left, width)) = popped {
                                place = place.left(left).w(width);
                            }
                        }
                        place
                    })
                })
                .collect();

            let mut pill = div()
                .id(self.id)
                .relative()
                .flex()
                .flex_none()
                .h_10()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(theme.primary)
                .type_sm()
                .medium()
                .text_color(theme.primary_foreground)
                .child(pill_bounds.probe())
                .children(faces);
            pill.style().refine(&self.style);
            if let Some(width) = width {
                pill = pill.w(width);
            }
            effect(pill)
                .rounded(px(20.))
                .clip()
                .opacity(if self.disabled { 0.5 } else { 1. })
        })
    }
}

struct Handles {
    add: FocusHandle,
    decrease: FocusHandle,
    increase: FocusHandle,
}

/// How a face or a part of one comes and goes.
#[derive(Clone, Copy)]
struct Side {
    open: bool,
    /// It was there from the first frame.
    start_in: bool,
    reduce: bool,
    ink: Hsla,
}

impl Side {
    /// Opacity, how much of its offset is left, and blur radius.
    fn come_and_go(
        self,
        id: &'static str,
        fade: Transition,
        window: &mut Window,
        cx: &mut App,
    ) -> (f32, f32, f32) {
        window.with_id(id, |window| {
            let go = |enter| if self.open { enter } else { EXIT };
            let there = if self.open { 1. } else { 0. };
            let start = if self.start_in { 1. } else { 0. };
            let opacity = animated_from("opacity", start, there, go(fade), window, cx);
            // In hundredths, for `motion`'s idea of when a spring rests.
            let (away, start) = (100. - there * 100., 100. - start * 100.);
            let swap = go(motion::SPRING_SWAP);
            let away_now = animated_from("away", start, away, swap, window, cx) / 100.;
            let blur = animated_from("blur", start, away, go(SWAP_FROM_REST), window, cx) / 100.;
            if self.reduce {
                (opacity, 0., 0.)
            } else {
                (opacity, away_now, (blur * BLUR).max(0.))
            }
        })
    }
}

impl AddToCart {
    /// How wide a face is.
    fn face_width(&self, face: Face, quantity: u32, window: &mut Window) -> f32 {
        let content = match face {
            Face::Add => text(self.labels.add.clone()),
            Face::Stepper => text("0".repeat(quantity.to_string().len())).tabular(),
        };
        let mut base = div().type_sm().medium();
        base.style().text.refine(&self.style.text);
        let mut style = window.text_style();
        style.refine(&base.style().text);
        let shaped = content.nowrap().shape(&style, window);
        let content = shaped.clusters.last().map_or(0., |last| last.right);
        match face {
            Face::Add => 20. + 16. + 8. + content + 20.,
            Face::Stepper => 4. + 32. + 4. + content.max(32.) + 4. + 32. + 4.,
        }
    }

    fn add_face(
        &self,
        side: Side,
        handles: &Handles,
        change: &Change,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let (opacity, away, blur) = side.come_and_go("face", FADE_IN, window, cx);
        let ringed = focus_visible("ringed", &handles.add, window, cx);
        // Centred with a fraction of a pixel, GPUI would put it half a pixel further left than Chrome.
        let width = self.face_width(Face::Add, 0, window).round();
        let mut button = div()
            .id("button")
            .relative()
            .flex()
            .flex_none()
            .h_10()
            .items_center()
            .gap_2()
            .rounded_full()
            .px_5()
            .w(px(width))
            .role(Role::Button)
            .when(ringed && side.open, |this| {
                let ring = ring(2., alpha(side.ink, 0.6)).inset();
                this.child(box_shadow(px(20.), [ring]))
            })
            .child(lucide::SHOPPING_BAG.size_4())
            .child(text(self.labels.add.clone()).nowrap());
        if side.open && !self.disabled {
            let change = change.clone();
            button = button
                .track_focus(&handles.add.clone().tab_stop(true))
                .cursor(CursorStyle::PointingHand)
                .on_click(move |_, window, cx| change.to(1, window, cx));
        }
        effect(button)
            .transform(Transform::new().scale(1. - 0.08 * away))
            .blur(blur)
            .opacity(opacity)
            .into_any_element()
    }

    fn stepper(
        &self,
        side: Side,
        direction: DigitSwapDirection,
        handles: &Handles,
        change: &Change,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        // While it leaves it still shows what it had.
        let quantity = window.use_keyed_state("quantity", cx, |_, _| change.quantity);
        if side.open {
            quantity.update(cx, |quantity, _| *quantity = change.quantity);
        }
        let quantity = *quantity.read(cx);
        let last = quantity <= 1;
        let decrease = StepButton {
            id: "decrease",
            label: if last {
                self.labels.remove.clone()
            } else {
                self.labels.decrease.clone()
            },
            offset: SPREAD,
            enabled: !self.disabled,
            focus: &handles.decrease,
        };
        let bin = side.bin_or_minus(last, window, cx);
        let decrease = decrease.element(side, bin, change, quantity.saturating_sub(1), window, cx);
        let increase = StepButton {
            id: "increase",
            label: self.labels.increase.clone(),
            offset: -SPREAD,
            enabled: !self.disabled && quantity < self.max,
            focus: &handles.increase,
        };
        let plus = lucide::PLUS.size_4().into_any_element();
        let increase = increase.element(side, plus, change, quantity.saturating_add(1), window, cx);
        let (opacity, _, blur) = side.come_and_go("count", motion::SPRING_SWAP, window, cx);
        let label = self
            .labels
            .quantity
            .replace("{count}", &quantity.to_string());
        let count = div()
            .id("quantity")
            .role(Role::Status)
            .aria_label(label)
            .flex()
            .flex_none()
            .min_w_8()
            .justify_center()
            .child(DigitSwap::new("count", quantity.to_string()).direction(direction));
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap_1()
            .px_1()
            .h_10()
            .child(decrease)
            .child(effect(count).blur(blur).opacity(opacity.clamp(0., 1.)))
            .child(increase)
            .into_any_element()
    }
}

impl Side {
    /// A bin for the last item, a minus for more, trading places.
    fn bin_or_minus(self, last: bool, window: &mut Window, cx: &mut App) -> AnyElement {
        let present =
            motion::presence_list("icons", &[last], motion::SPRING_SWAP, EXIT, window, cx);
        let icons = present.into_iter().map(|item| {
            let id = if item.key { "bin" } else { "minus" };
            let side = Self {
                open: item.presence.open,
                start_in: item.initial,
                ..self
            };
            let (opacity, away, blur) = side.come_and_go(id, motion::SPRING_SWAP, window, cx);
            let icon = if item.key {
                lucide::TRASH_2
            } else {
                lucide::MINUS
            };
            let y = if side.open { 6. } else { -6. } * away;
            div().cover().child(
                effect(icon.size_4())
                    .transform(Transform::new().translate(0., y))
                    .blur(blur)
                    .opacity(opacity.clamp(0., 1.)),
            )
        });
        let icons: Vec<_> = icons.collect();
        div().relative().size_4().children(icons).into_any_element()
    }
}

/// Minus or plus.
struct StepButton<'a> {
    id: &'static str,
    label: SharedString,
    /// How far to the right it is when it is away.
    offset: f32,
    enabled: bool,
    focus: &'a FocusHandle,
}

impl StepButton<'_> {
    fn element(
        self,
        side: Side,
        icon: AnyElement,
        change: &Change,
        next: u32,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        window.with_id(self.id, |window| {
            let (opacity, away, blur) = side.come_and_go("side", FADE_IN, window, cx);
            let ringed = focus_visible("ringed", self.focus, window, cx);
            let pointer = pointer("pointer", window, cx);
            let background = if pointer.hovered && self.enabled {
                alpha(side.ink, 0.15)
            } else {
                gpui::transparent_black()
            };
            let background = animated("background", background, Transition::CSS, window, cx);
            let mut button = div()
                .id(self.id)
                .relative()
                .flex()
                .flex_none()
                .size_8()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(background)
                .role(Role::Button)
                .aria_label(self.label)
                .when(ringed && side.open, |this| {
                    let ring = ring(2., alpha(side.ink, 0.6)).inset();
                    this.child(box_shadow(px(16.), [ring]))
                })
                .child(icon);
            if side.open && self.enabled {
                let change = change.clone();
                button = pointer
                    .track(button)
                    .track_focus(&self.focus.clone().tab_stop(true))
                    .cursor(CursorStyle::PointingHand)
                    .on_click(move |_, window, cx| change.to(next, window, cx));
            }
            effect(button)
                .transform(Transform::new().translate(self.offset * away, 0.))
                .blur(blur)
                .opacity(opacity)
        })
    }
}
