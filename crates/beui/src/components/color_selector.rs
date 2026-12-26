//! Color selector.

use crate::{
    interaction::{BoundsTracker, Roving, focus_visible},
    prelude::*,
};
use gpui::{ClickEvent, CursorStyle, FocusHandle, KeyboardButton, Role, Toggled};
use std::rc::Rc;

type OnChange = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Swatches of which one is picked, with a ring that hops to it over a low arc.
///
/// Tab reaches the picked color, and the arrow keys move from there and pick as they go.
///
/// It keeps its own state, starting from [`default_value`](Self::default_value). Pass
/// [`value`](Self::value) to keep the state yourself.
///
/// ```
/// # use beui::{color_selector::{ColorSelector, ColorSelectorItem}, prelude::*};
/// ColorSelector::new("accent")
///     .label("Accent")
///     .default_value("blue")
///     .item(ColorSelectorItem::new("blue", rgb(0x3478f6), "Blue"))
///     .item(ColorSelectorItem::new("pink", rgb(0xe66aa4), "Pink"))
///     .on_change(|color, _, _| println!("picked {color}"));
/// ```
#[derive(IntoElement)]
pub struct ColorSelector {
    id: ElementId,
    value: Option<SharedString>,
    default_value: SharedString,
    disabled: bool,
    required: bool,
    label: Option<SharedString>,
    aria_label: Option<SharedString>,
    items: Vec<ColorSelectorItem>,
    on_change: Option<OnChange>,
    style: StyleRefinement,
}

impl ColorSelector {
    /// A selector without colors and with none picked. The pick is kept under `id`, so it must be
    /// unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: SharedString::default(),
            disabled: false,
            required: false,
            label: None,
            aria_label: None,
            items: Vec::new(),
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// The picked value, for controlled use: it then only changes when you pass another one.
    pub fn value(mut self, value: Option<impl Into<SharedString>>) -> Self {
        self.value = Some(value.map(Into::into).unwrap_or_default());
        self
    }

    /// The value it starts with when it keeps its own state. None by default.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = value.into();
        self
    }

    /// Called with a color's value when another one is picked, controlled or not.
    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Dims every color and stops them from being picked.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Has assistive technology say that a color must be picked.
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Text above the swatches, which also names them for assistive technology.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Names a selector that has no visible label.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Adds one color at the end of the row.
    pub fn item(mut self, item: ColorSelectorItem) -> Self {
        self.items.push(item);
        self
    }

    /// Adds colors at the end of the row, after those that are already there.
    pub fn items(mut self, items: impl IntoIterator<Item = ColorSelectorItem>) -> Self {
        self.items.extend(items);
        self
    }
}

impl Styled for ColorSelector {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// A color of a [`ColorSelector`]. Styles go to its swatch.
pub struct ColorSelectorItem {
    value: SharedString,
    color: Hsla,
    label: SharedString,
    disabled: bool,
    style: StyleRefinement,
}

impl ColorSelectorItem {
    /// `value` is what the selector takes when this is picked, and must be unique in it. `label`
    /// is the color's name for assistive technology.
    pub fn new(
        value: impl Into<SharedString>,
        color: impl Into<Hsla>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            value: value.into(),
            color: color.into(),
            label: label.into(),
            disabled: false,
            style: StyleRefinement::default(),
        }
    }

    /// Dims the color and stops it from being picked.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl Styled for ColorSelectorItem {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The ring's way from one swatch to another: `motion`'s `arc({ strength: -0.2 })`.
#[derive(Clone, Debug, PartialEq)]
struct Hop {
    /// The color it goes to.
    color: SharedString,
    /// How many there have been.
    count: usize,
    from: [f32; 2],
    /// What the way bends towards. Short ways are straight.
    control: Option<[f32; 2]>,
    to: [f32; 2],
    /// Its size as it leaves. `motion` measures the swatch while it is still pressed, and starts
    /// the ring larger by as much as the swatch is smaller.
    size: f32,
    /// Which way hops bend, up or left for -1, which the first one decides.
    side: Option<f32>,
}

impl Hop {
    fn at_rest(color: &SharedString, at: [f32; 2]) -> Self {
        Self {
            color: color.clone(),
            count: 0,
            from: at,
            control: None,
            to: at,
            size: 1.,
            side: None,
        }
    }

    /// Swatches that move without another pick take the ring along.
    fn carried(&self, home: [f32; 2]) -> Self {
        let by = [home[0] - self.to[0], home[1] - self.to[1]];
        let carry = |at: [f32; 2]| [at[0] + by[0], at[1] + by[1]];
        Self {
            from: carry(self.from),
            control: self.control.map(carry),
            to: home,
            ..self.clone()
        }
    }

    fn next(&self, color: &SharedString, from: [f32; 2], to: [f32; 2], size: f32) -> Self {
        let [dx, dy] = [to[0] - from[0], to[1] - from[1]];
        let mut side = self.side;
        let control = (dx.hypot(dy) >= 20.).then(|| {
            let vertical = dx.abs() < dy.abs();
            let side = *side.get_or_insert(if vertical { 1. } else { -1. });
            let across = if vertical { -dy } else { dx };
            let bend = 0.2 * side * across.signum();
            [
                (from[0] + to[0]) / 2. - dy * bend,
                (from[1] + to[1]) / 2. + dx * bend,
            ]
        });
        Self {
            color: color.clone(),
            count: self.count + 1,
            from,
            control,
            to,
            size,
            side,
        }
    }

    fn at(&self, t: f32) -> [f32; 2] {
        let u = 1. - t;
        std::array::from_fn(|i| match self.control {
            Some(control) => u * u * self.from[i] + 2. * u * t * control[i] + t * t * self.to[i],
            None => u * self.from[i] + t * self.to[i],
        })
    }

    /// Where the ring is and its size, now that it belongs at `home` on the swatch of `color`,
    /// which was picked at the scale `pressed`.
    fn follow(
        color: &SharedString,
        home: [f32; 2],
        pressed: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> ([f32; 2], f32) {
        let glide = if motion::reduced_motion(cx) {
            Transition::NONE
        } else {
            motion::SPRING_LAYOUT_FROM_REST
        };
        let state = window.use_keyed_state("hop", cx, |_, _| Self::at_rest(color, home));
        let mut hop = state.read(cx).clone();
        let mut at = |hop: &Self| {
            let start = if hop.count == 0 { 1. } else { 0. };
            let t = animated_from(("hop", hop.count), start, 1., glide, window, cx);
            (hop.at(t), hop.size + (1. - hop.size) * t)
        };
        if hop.color == *color && hop.to == home {
            return at(&hop);
        }
        if hop.color == *color {
            hop = hop.carried(home);
        } else {
            let (from, _) = at(&hop);
            hop = hop.next(color, from, home, 1. / pressed);
        }
        let now = at(&hop);
        state.update(cx, |state, _| *state = hop);
        now
    }
}

/// The ring as its swatch draws it.
#[derive(Clone, Copy)]
struct Ring {
    /// How far it is from its place.
    shift: [f32; 2],
    size: f32,
}

impl RenderOnce for ColorSelector {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let own = window.use_keyed_state("value", cx, |_, _| self.default_value);
            let value = self.value.clone().unwrap_or_else(|| own.read(cx).clone());
            let picked = self.items.iter().position(|item| item.value == value);
            // How far the swatch was pressed in as it was picked.
            let pressed = window.use_keyed_state("pressed", cx, |_, _| 1f32);
            let (controlled, on_change) = (self.value.is_some(), self.on_change);
            let current = value.clone();
            let pick: OnChange = Rc::new(move |next, window, cx| {
                if *next == current {
                    return;
                }
                if !controlled {
                    own.write(cx, next.clone());
                }
                if let Some(on_change) = &on_change {
                    on_change(next, window, cx);
                }
            });

            let handles = self.items.iter().map(|item| {
                let key = (ElementId::from(item.value.clone()), "focus");
                let own = window.use_keyed_state(key, cx, |_, cx| cx.focus_handle());
                (own.read(cx).clone(), !item.disabled && !self.disabled)
            });
            let focus = Roving::new(handles, picked);
            let values: Rc<[_]> = self.items.iter().map(|item| item.value.clone()).collect();

            // The ring moves relative to the group, so that it stays put when the group moves.
            let group = bounds_tracker("group", window, cx);
            let swatches: Vec<_> = self
                .items
                .iter()
                .map(|item| {
                    let key = (ElementId::from(item.value.clone()), "swatch");
                    bounds_tracker(key, window, cx)
                })
                .collect();
            let mut ring = Ring { shift: [0.; 2], size: 1. };
            if let Some(swatch) = picked.and_then(|at| swatches[at].get(cx))
                && let Some(home) = group.local(swatch.origin, cx)
            {
                let home = [home.x, home.y].map(f32::from);
                let (at, size) = Hop::follow(&value, home, *pressed.read(cx), window, cx);
                let shift = [at[0] - home[0], at[1] - home[1]];
                ring = Ring { shift, size };
            }

            let items: Vec<_> = self
                .items
                .into_iter()
                .zip(swatches)
                .enumerate()
                .map(|(at, (item, swatch))| {
                    let ring = (picked == Some(at)).then_some(ring);
                    let disabled = item.disabled || self.disabled;
                    let (item, scale) =
                        item.render(ring, swatch, focus.handle(at), disabled, window, cx);
                    let item = item
                        .aria_position_in_set(at + 1)
                        .aria_size_of_set(values.len());
                    if disabled {
                        return item.cursor(CursorStyle::OperationNotAllowed);
                    }
                    let (chosen, moved) = (pick.clone(), pick.clone());
                    let (pressed, unpressed) = (pressed.clone(), pressed.clone());
                    let (own, values, focus) = (values[at].clone(), values.clone(), focus.clone());
                    item.cursor(CursorStyle::PointingHand)
                        .on_click(move |event, window, cx| {
                            // As in a native radio button, only Space picks.
                            if !matches!(event, ClickEvent::Keyboard(key) if key.button == KeyboardButton::Enter)
                            {
                                pressed.write(cx, scale);
                                chosen(&own, window, cx);
                            }
                        })
                        .on_key_down(move |event, window, cx| {
                            if let Some(next) = focus.arrow(at, None, event, window, cx) {
                                unpressed.write(cx, 1.);
                                moved(&values[next], window, cx);
                            }
                        })
                })
                .collect();
            let name = self.aria_label.or_else(|| self.label.clone());
            let mut root = div()
                .id(id)
                .min_w_0()
                .role(Role::RadioGroup)
                .aria(move |node| {
                    if self.disabled {
                        node.set_disabled();
                    }
                    if self.required {
                        node.set_required();
                    }
                })
                .when_some(name, |this, name| this.aria_label(name))
                .children(self.label.map(|label| {
                    div()
                        .mb_3()
                        .type_sm()
                        .medium()
                        .text_color(theme.muted_foreground)
                        .child(text(label))
                }))
                .child(
                    div()
                        .relative()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_3()
                        .p_1()
                        .child(group.probe())
                        .children(items),
                );
            root.style().refine(&self.style);
            root
        })
    }
}

impl ColorSelectorItem {
    /// Returns the swatch's scale too. `ring` is `None` unless this is the picked color.
    fn render(
        self,
        ring: Option<Ring>,
        bounds: BoundsTracker,
        focus: &FocusHandle,
        disabled: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> (gpui::Stateful<gpui::Div>, f32) {
        let theme = *cx.theme();
        let id = ElementId::from(self.value.clone());
        window.with_id(id.clone(), |window| {
            let focus_visible = focus_visible("focus-visible", focus, window, cx) && !disabled;

            let press = pointer("press", window, cx);
            let pressed = press.pressed
                && !press.pressed_by_key()
                && !disabled
                && !motion::reduced_motion(cx);
            let scale = if pressed { 0.94 } else { 1. };
            let scale = animated("scale", scale, motion::SPRING_PRESS, window, cx);
            let round = |inset: f32| div().absolute().inset(px(inset)).rounded_full().border_2();
            let mut swatch = div()
                .relative()
                .size_11()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .border_1()
                .border_color(alpha(theme.foreground, 0.1))
                .bg(alpha(theme.muted, 0.6))
                .child(bounds.probe())
                // Outside the border by the outline's offset and width.
                .when(focus_visible, |this| {
                    this.child(round(-7.).border_color(theme.foreground))
                })
                .children(ring.map(|ring| {
                    let [x, y] = ring.shift;
                    effect(
                        round(-4.)
                            .left(px(-4. + x))
                            .right(px(-4. - x))
                            .top(px(-4. + y))
                            .bottom(px(-4. - y))
                            .border_color(alpha(self.color, 0.65)),
                    )
                    .transform(crate::Transform::new().scale(ring.size))
                }))
                .child(
                    div()
                        .flex_none()
                        .size_5()
                        .rounded_full()
                        .border_1()
                        .border_color(alpha(gpui::black(), 0.05))
                        .bg(self.color),
                );
            swatch.style().refine(&self.style);
            let swatch = press
                .track(div().id(id))
                .flex_none()
                // Also while disabled, so that Tab goes on from here if it had focus.
                .track_focus(focus)
                .role(Role::RadioButton)
                .aria_toggled(Toggled::from(ring.is_some()))
                .aria_label(self.label)
                .aria_disabled(disabled)
                .child(
                    effect(swatch)
                        .transform(crate::Transform::new().scale(scale))
                        .opacity(if disabled { 0.4 } else { 1. }),
                );
            (swatch, scale)
        })
    }
}

#[cfg(test)]
mod tests;
