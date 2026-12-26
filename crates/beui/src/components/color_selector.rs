//! Color selector.

use crate::{
    interaction::{BoundsTracker, focus_visible},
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
    label: Option<SharedString>,
    aria_label: Option<SharedString>,
    items: Vec<ColorSelectorItem>,
    on_change: Option<OnChange>,
    style: StyleRefinement,
}

impl ColorSelector {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: SharedString::default(),
            disabled: false,
            label: None,
            aria_label: None,
            items: Vec::new(),
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// The picked value, for controlled use: it then only changes when you pass another one. Empty
    /// for none.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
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

    pub fn item(mut self, item: ColorSelectorItem) -> Self {
        self.items.push(item);
        self
    }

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

/// The color Tab reaches: the picked one, or the first if none that can be picked is.
fn tab_stop(enabled: &[bool], picked: Option<usize>) -> Option<usize> {
    picked
        .filter(|&at| enabled[at])
        .or_else(|| enabled.iter().position(|enabled| *enabled))
}

/// The next color an arrow key goes to, wrapping at the ends.
fn neighbor(enabled: &[bool], at: usize, forward: bool) -> Option<usize> {
    let count = enabled.len();
    (1..count)
        .map(|step| (at + if forward { step } else { count - step }) % count)
        .find(|&next| enabled[next])
}

/// The ring's way from one swatch to another: `motion`'s `arc({ strength: -0.2 })`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hop {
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
    fn at_rest(at: [f32; 2]) -> Self {
        Self {
            count: 0,
            from: at,
            control: None,
            to: at,
            size: 1.,
            side: None,
        }
    }

    fn next(self, from: [f32; 2], to: [f32; 2], size: f32) -> Self {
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

    /// Where the ring is and its size, now that it belongs at `home` on a swatch that was picked
    /// at the scale `pressed`.
    fn follow(home: [f32; 2], pressed: f32, window: &mut Window, cx: &mut App) -> ([f32; 2], f32) {
        let glide = if motion::reduced_motion(cx) {
            Transition::NONE
        } else {
            motion::SPRING_LAYOUT_FROM_REST
        };
        let state = window.use_keyed_state("hop", cx, |_, _| Self::at_rest(home));
        let mut hop = *state.read(cx);
        let mut at = |hop: &Self| {
            let t = animated_from(("hop", hop.count), 0., 1., glide, window, cx);
            (hop.at(t), hop.size + (1. - hop.size) * t)
        };
        let mut now = at(&hop);
        if hop.to != home {
            hop = hop.next(now.0, home, 1. / pressed);
            now = at(&hop);
            state.update(cx, |state, _| *state = hop);
        }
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
            let pick: OnChange = Rc::new(move |next, window, cx| {
                if *next == value {
                    return;
                }
                if !controlled {
                    own.write(cx, next.clone());
                }
                if let Some(on_change) = &on_change {
                    on_change(next, window, cx);
                }
            });

            let enabled: Rc<[bool]> = self
                .items
                .iter()
                .map(|item| !item.disabled && !self.disabled)
                .collect();
            let stop = tab_stop(&enabled, picked);
            let options: Rc<[(SharedString, FocusHandle)]> = self
                .items
                .iter()
                .enumerate()
                .map(|(at, item)| {
                    let key = (ElementId::from(item.value.clone()), "focus");
                    let own = window.use_keyed_state(key, cx, |_, cx| cx.focus_handle());
                    let focus = own.read(cx).clone().tab_index(0);
                    (item.value.clone(), focus.tab_stop(stop == Some(at)))
                })
                .collect();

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
                let (at, size) = Hop::follow(home, *pressed.read(cx), window, cx);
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
                    let (on, options) = (enabled.clone(), options.clone());
                    let focus = enabled[at].then(|| options[at].1.clone());
                    let (value, chosen, moved) = (item.value.clone(), pick.clone(), pick.clone());
                    let (item, scale) = item.render(ring, swatch, focus.as_ref(), window, cx);
                    let (pressed, unpressed) = (pressed.clone(), pressed.clone());
                    let Some(focus) = focus else {
                        return item.cursor(CursorStyle::OperationNotAllowed);
                    };
                    item.track_focus(&focus)
                        .cursor(CursorStyle::PointingHand)
                        .on_click(move |event, window, cx| {
                            // As in a native radio button, only Space picks.
                            if !matches!(event, ClickEvent::Keyboard(key) if key.button == KeyboardButton::Enter)
                            {
                                pressed.write(cx, scale);
                                chosen(&value, window, cx);
                            }
                        })
                        .on_key_down(move |event, window, cx| {
                            let forward = match event.keystroke.key.as_str() {
                                "down" | "right" => true,
                                "up" | "left" => false,
                                _ => return,
                            };
                            if let Some(next) = neighbor(&on, at, forward) {
                                let (value, focus) = &options[next];
                                unpressed.write(cx, 1.);
                                window.focus(focus, cx);
                                moved(value, window, cx);
                            }
                            cx.stop_propagation();
                        })
                })
                .collect();
            let name = self.aria_label.or_else(|| self.label.clone());
            let mut root = div()
                .id(id)
                .min_w_0()
                .role(Role::RadioGroup)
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
    /// Returns the swatch's scale too. `ring` is `None` unless this is the picked color, and
    /// `focus` if it can't be picked.
    fn render(
        self,
        ring: Option<Ring>,
        bounds: BoundsTracker,
        focus: Option<&FocusHandle>,
        window: &mut Window,
        cx: &mut App,
    ) -> (gpui::Stateful<gpui::Div>, f32) {
        let theme = *cx.theme();
        let id = ElementId::from(self.value.clone());
        window.with_id(id.clone(), |window| {
            let focus_visible =
                focus.is_some_and(|focus| focus_visible("focus-visible", focus, window, cx));

            let press = pointer("press", window, cx);
            let pressed = press.pressed && focus.is_some() && !motion::reduced_motion(cx);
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
                .role(Role::RadioButton)
                .aria_toggled(Toggled::from(ring.is_some()))
                .aria_label(self.label)
                .child(
                    effect(swatch)
                        .transform(crate::Transform::new().scale(scale))
                        .opacity(if focus.is_some() { 1. } else { 0.4 }),
                );
            (swatch, scale)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_reaches_one_color() {
        assert_eq!(tab_stop(&[true, true, false], Some(1)), Some(1));
        assert_eq!(tab_stop(&[false, true], None), Some(1));
        assert_eq!(tab_stop(&[true, false], Some(1)), Some(0));
        assert_eq!(tab_stop(&[], None), None);
    }

    #[test]
    fn arrows_skip_disabled_colors_and_wrap() {
        let enabled = [true, false, true];
        assert_eq!(neighbor(&enabled, 0, true), Some(2));
        assert_eq!(neighbor(&enabled, 0, false), Some(2));
        assert_eq!(neighbor(&enabled, 2, true), Some(0));
        assert_eq!(neighbor(&[true], 0, true), None);
    }

    #[test]
    fn hops_bend_up_both_ways_and_short_ones_are_straight() {
        let there = Hop::at_rest([0., 0.]).next([0., 0.], [100., 0.], 1.);
        assert_eq!(there.at(0.5), [50., -10.]);
        assert_eq!((there.at(0.), there.at(1.)), ([0., 0.], [100., 0.]));
        assert_eq!(there.next([100., 0.], [0., 0.], 1.).at(0.5), [50., -10.]);
        assert_eq!(there.next([100., 0.], [90., 0.], 1.).at(0.5), [95., 0.]);
    }

    /// `motion` keeps the side of the first hop when the direction changes.
    #[test]
    fn hops_stay_on_one_side() {
        let down = Hop::at_rest([0., 0.]).next([0., 0.], [0., 100.], 1.);
        assert_eq!(down.at(0.5), [10., 50.]);
        let across = Hop::at_rest([0., 0.]).next([0., 0.], [100., 0.], 1.);
        assert_eq!(across.next([0., 0.], [0., 100.], 1.).at(0.5), [-10., 50.]);
    }
}
