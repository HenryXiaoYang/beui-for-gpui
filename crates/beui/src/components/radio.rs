//! Radio groups.

use crate::{
    interaction::{BoundsTracker, Roving, focus_visible},
    motion::Animatable as _,
    prelude::*,
};
use gpui::{Axis, CursorStyle, FocusHandle, Role, Toggled, accesskit::Invalid};
use std::rc::Rc;

type OnChange = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Options of which one is picked, with a dot that glides to it.
///
/// Tab reaches the picked option, and the arrow keys move from there and pick as they go.
///
/// It keeps its own state, starting from [`default_value`](Self::default_value). Pass
/// [`value`](Self::value) to keep the state yourself.
///
/// ```
/// # use beui::{radio::{RadioGroup, RadioGroupItem}, prelude::*};
/// RadioGroup::new("plan")
///     .aria_label("Plan")
///     .default_value("pro")
///     .item(RadioGroupItem::new("starter").label("Starter, free"))
///     .item(RadioGroupItem::new("pro").label("Pro, $12/mo"))
///     .on_change(|plan, _, _| println!("picked {plan}"));
/// ```
#[derive(IntoElement)]
pub struct RadioGroup {
    id: ElementId,
    value: Option<SharedString>,
    default_value: SharedString,
    orientation: Axis,
    items: Vec<RadioGroupItem>,
    aria_label: Option<SharedString>,
    aria_description: Option<SharedString>,
    required: bool,
    invalid: bool,
    on_change: Option<OnChange>,
    style: StyleRefinement,
}

impl RadioGroup {
    /// `id` is unique among its siblings: the picked value is kept under it. Nothing is picked at
    /// first.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: SharedString::default(),
            orientation: Axis::Vertical,
            items: Vec::new(),
            aria_label: None,
            aria_description: None,
            required: false,
            invalid: false,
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

    /// Called with an option's value when it is picked, controlled or not.
    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Adds an option after the ones that are there.
    pub fn item(mut self, item: RadioGroupItem) -> Self {
        self.items.push(item);
        self
    }

    /// Adds options after the ones that are there.
    pub fn items(mut self, items: impl IntoIterator<Item = RadioGroupItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Stacks the options, which is the default, or wraps them in a row.
    pub fn orientation(mut self, orientation: Axis) -> Self {
        self.orientation = orientation;
        self
    }

    /// Names the group for assistive technology.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Announces a message shown elsewhere, such as a form error, with the group.
    pub fn aria_description(mut self, description: impl Into<SharedString>) -> Self {
        self.aria_description = Some(description.into());
        self
    }

    /// Has assistive technology say that an option must be picked.
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Has assistive technology say that something is wrong with the choice.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
}

impl Styled for RadioGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// An option of a [`RadioGroup`].
pub struct RadioGroupItem {
    value: SharedString,
    label: Option<SharedString>,
    description: Option<SharedString>,
    disabled: bool,
    focus: Option<FocusHandle>,
    style: StyleRefinement,
}

impl RadioGroupItem {
    /// `value` is what the group takes when this is picked. It must be unique in the group.
    pub fn new(value: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: None,
            description: None,
            disabled: false,
            focus: None,
            style: StyleRefinement::default(),
        }
    }

    /// Text beside the circle, which also names it for assistive technology.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Supporting text under the label, announced after the name.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Dims the option and stops it from being picked.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Uses your focus handle, to focus the option from code.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }
}

impl Styled for RadioGroupItem {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The dot's way to the picked option. Boxes that move without another pick take the dot along.
struct Trip {
    to: SharedString,
    /// How many there have been.
    count: usize,
    from: [f32; 2],
    at: [f32; 2],
}

impl Trip {
    /// Where the dot is, now that it belongs at `home` in the option `to`.
    fn follow(to: &SharedString, home: [f32; 2], window: &mut Window, cx: &mut App) -> [f32; 2] {
        let trip = window.use_keyed_state("trip", cx, |_, _| Self {
            to: to.clone(),
            count: 0,
            from: home,
            at: home,
        });
        let (count, from) = trip.update(cx, |trip, _| {
            if trip.to != *to {
                trip.to = to.clone();
                trip.count += 1;
                trip.from = trip.at;
            }
            (trip.count, trip.from)
        });
        let glide = if motion::reduced_motion(cx) {
            Transition::NONE
        } else {
            motion::SPRING_LAYOUT_FROM_REST
        };
        // `motion` runs it from 0 to 1000, which decides when the spring has settled.
        let start = if count == 0 { 1000. } else { 0. };
        let progress = animated_from(("trip", count), start, 1000., glide, window, cx);
        let at = if count == 0 {
            home
        } else {
            from.between(&home, progress / 1000.)
        };
        trip.update(cx, |trip, _| trip.at = at);
        at
    }
}

impl RenderOnce for RadioGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let own = window.use_keyed_state("value", cx, |_, _| self.default_value);
            let value = self.value.clone().unwrap_or_else(|| own.read(cx).clone());
            let (controlled, on_change) = (self.value.is_some(), self.on_change);
            let pick: OnChange = Rc::new(move |value, window, cx| {
                if !controlled {
                    own.write(cx, value.clone());
                }
                if let Some(on_change) = &on_change {
                    on_change(value, window, cx);
                }
            });

            let picked = self.items.iter().position(|item| item.value == value);
            let handles = self.items.iter().map(|item| {
                let focus = item.focus.clone().unwrap_or_else(|| {
                    let key = (ElementId::from(item.value.clone()), "focus");
                    let own = window.use_keyed_state(key, cx, |_, cx| cx.focus_handle());
                    own.read(cx).clone()
                });
                (focus, !item.disabled)
            });
            let focus = Roving::new(handles, picked);
            let values: Rc<[_]> = self.items.iter().map(|item| item.value.clone()).collect();

            // The dot moves relative to the group, so that it stays put when the group moves.
            let group = bounds_tracker("group", window, cx);
            let circles: Vec<_> = self
                .items
                .iter()
                .map(|item| {
                    let key = (ElementId::from(item.value.clone()), "circle");
                    bounds_tracker(key, window, cx)
                })
                .collect();
            let mut dot = [0.; 2];
            if let Some(circle) = picked.and_then(|at| circles[at].get(cx))
                && let Some(home) = group.local(circle.origin, cx)
            {
                let home = [home.x, home.y].map(f32::from);
                let at = Trip::follow(&value, home, window, cx);
                dot = [at[0] - home[0], at[1] - home[1]];
            }

            let items: Vec<_> = self
                .items
                .into_iter()
                .zip(circles)
                .enumerate()
                .map(|(at, (item, circle))| {
                    let dot = (picked == Some(at)).then_some(dot);
                    let (values, pick) = (values.clone(), pick.clone());
                    item.render(dot, circle, at, &focus, values, pick, window, cx)
                })
                .collect();
            let mut root = div()
                .id(id)
                .relative()
                .flex()
                .gap_3()
                .map(|this| match self.orientation {
                    Axis::Vertical => this.flex_col(),
                    Axis::Horizontal => this.flex_row().flex_wrap(),
                })
                .role(Role::RadioGroup)
                .aria(move |node| {
                    if self.required {
                        node.set_required();
                    }
                    if self.invalid {
                        node.set_invalid(Invalid::True);
                    }
                })
                .when_some(self.aria_label, |this, label| this.aria_label(label))
                .when_some(self.aria_description, |this, description| {
                    this.aria_description(description)
                })
                .child(group.probe())
                .children(items);
            root.style().refine(&self.style);
            root
        })
    }
}

impl RadioGroupItem {
    /// `dot` is how far from its place the dot is, if this is the picked option. `at` is its place
    /// among `values`.
    #[allow(clippy::too_many_arguments)]
    fn render(
        self,
        dot: Option<[f32; 2]>,
        circle: BoundsTracker,
        at: usize,
        focus: &Roving,
        values: Rc<[SharedString]>,
        pick: OnChange,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let id = ElementId::from(self.value.clone());
        window.with_id(id.clone(), |window| {
            let handle = focus.handle(at);
            let focus_visible =
                focus_visible("focus-visible", handle, window, cx) && !self.disabled;

            // The label passes its hover on to the circle, but not the press.
            let row = pointer("row", window, cx);
            let press = pointer("press", window, cx);
            let border = if dot.is_some() {
                theme.primary
            } else if row.hovered || row.pressed && !row.pressed_by_key() {
                theme.muted_foreground
            } else {
                alpha(theme.muted_foreground, 0.5)
            };
            let fade = Transition::css(0.2, Ease::TAILWIND);
            let border = animated("border", border, fade, window, cx);
            let pressed = press.pressed || row.pressed_by_key();
            let pressed = pressed && !self.disabled && !motion::reduced_motion(cx);
            let scale = if pressed { 0.92 } else { 1. };
            let scale = animated("scale", scale, motion::SPRING_PRESS, window, cx);

            let button = div()
                .id("button")
                .relative()
                .flex_none()
                .size_5()
                .when(focus_visible, |this| {
                    let rings = [ring(2., theme.background), ring(4., theme.ring)];
                    this.child(box_shadow(px(10.), rings))
                })
                // A border of the button itself would be painted over the dot.
                .child(div().cover().rounded_full().border_2().border_color(border))
                .child(circle.probe())
                .children(dot.map(|[x, y]| {
                    div()
                        .absolute()
                        .left(px(6. + x))
                        .top(px(6. + y))
                        .size_2()
                        .rounded_full()
                        .bg(theme.primary)
                }));
            let button = effect(press.track(button))
                .transform(crate::Transform::new().scale(scale))
                .opacity(if self.disabled { 0.6 } else { 1. });

            let described = self.description.is_some();
            let words = (self.label.is_some() || described).then(|| {
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .gap_0p5()
                    .when(self.disabled, |this| this.opacity(0.6))
                    .children(self.label.clone().map(|label| {
                        div()
                            .type_px(14., if described { 16. } else { 20. })
                            .text_color(theme.foreground)
                            .child(text(label))
                    }))
                    .children(self.description.clone().map(|description| {
                        div()
                            .type_xs()
                            .text_color(theme.muted_foreground)
                            .child(text(description))
                    }))
            });
            let mut root = row
                .track(div().id(id))
                .flex()
                .gap_3()
                .map(|this| {
                    if described {
                        this.items_start()
                    } else {
                        this.items_center()
                    }
                })
                .role(Role::RadioButton)
                .aria_disabled(self.disabled)
                .aria_toggled(Toggled::from(dot.is_some()))
                .aria_position_in_set(at + 1)
                .aria_size_of_set(values.len())
                .track_focus(handle)
                .when_some(self.label, |this, label| this.aria_label(label))
                .when_some(self.description, |this, description| {
                    this.aria_description(description)
                })
                .child(button)
                .children(words);
            root.style().refine(&self.style);
            if self.disabled {
                return root
                    .cursor(CursorStyle::OperationNotAllowed)
                    .into_any_element();
            }
            let (own, focus) = (values[at].clone(), focus.clone());
            let click = pick.clone();
            root.cursor(CursorStyle::PointingHand)
                .on_click(move |_, window, cx| click(&own, window, cx))
                .on_key_down(move |event, window, cx| {
                    if let Some(next) = focus.arrow(at, None, event, window, cx) {
                        pick(&values[next], window, cx);
                    }
                })
                .into_any_element()
        })
    }
}

#[cfg(test)]
mod tests;
