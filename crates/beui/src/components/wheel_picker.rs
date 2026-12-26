//! Wheel picker.

use crate::{
    Transform,
    interaction::{DragPhase, draggable},
    prelude::*,
    shader,
    shared::tick,
};
use gpui::{CursorStyle, Entity, FocusHandle, Role, ScrollHandle, Toggled, relative};
use std::rc::Rc;

mod drum;

use drum::{Curve, Drum, Phase, SCROLL_SETTLE};

type OnChange = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// A row of a [`WheelPicker`]. A string is both its label and its value; a pair is `(label,
/// value)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WheelPickerOption {
    pub label: SharedString,
    pub value: SharedString,
}

impl From<SharedString> for WheelPickerOption {
    fn from(label: SharedString) -> Self {
        Self {
            value: label.clone(),
            label,
        }
    }
}

impl From<&'static str> for WheelPickerOption {
    fn from(label: &'static str) -> Self {
        SharedString::from(label).into()
    }
}

impl From<String> for WheelPickerOption {
    fn from(label: String) -> Self {
        SharedString::from(label).into()
    }
}

impl<L: Into<SharedString>, V: Into<SharedString>> From<(L, V)> for WheelPickerOption {
    fn from((label, value): (L, V)) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
        }
    }
}

/// A 3D drum of options that coasts when flicked and always comes to rest on one of them.
///
/// Drag it, scroll it, or step it with the arrow keys, Home and End. It fills the width it is
/// given and sets its own height. Put several side by side for dates and times.
///
/// It keeps its own state, starting from [`default_value`](Self::default_value). Pass
/// [`value`](Self::value) to keep the state yourself.
///
/// ```
/// # use beui::{wheel_picker::WheelPicker, prelude::*};
/// WheelPicker::new("size", ["Small", "Medium", "Large"])
///     .aria_label("Size")
///     .default_value("Medium")
///     .on_change(|size, _, _| println!("{size}"));
/// ```
#[derive(IntoElement)]
pub struct WheelPicker {
    id: ElementId,
    options: Rc<[WheelPickerOption]>,
    value: Option<SharedString>,
    default_value: Option<SharedString>,
    visible_count: usize,
    item_height: f32,
    disabled: bool,
    sound: bool,
    aria_label: Option<SharedString>,
    focus: Option<FocusHandle>,
    on_change: Option<OnChange>,
    style: StyleRefinement,
}

impl WheelPicker {
    /// Option values must be unique.
    pub fn new(
        id: impl Into<ElementId>,
        options: impl IntoIterator<Item = impl Into<WheelPickerOption>>,
    ) -> Self {
        Self {
            id: id.into(),
            options: options.into_iter().map(Into::into).collect(),
            value: None,
            default_value: None,
            visible_count: 5,
            item_height: 36.,
            disabled: false,
            sound: false,
            aria_label: None,
            focus: None,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// The selected value, for controlled use. The wheel glides there when it changes.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// The value it starts with when it keeps its own state. The first option by default.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// Called with the new value whenever another row reaches the centre, also during a drag. A
    /// flick only reports the row it comes to rest on.
    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Rows to show, odd. More make a flatter curve. 5 by default.
    pub fn visible_count(mut self, rows: usize) -> Self {
        self.visible_count = rows;
        self
    }

    /// Row height in pixels. 36 by default.
    pub fn item_height(mut self, height: f32) -> Self {
        self.item_height = height.max(1.);
        self
    }

    /// Dims the wheel and stops it from being moved.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Ticks as each row passes the centre.
    pub fn sound(mut self) -> Self {
        self.sound = true;
        self
    }

    /// Names the wheel for assistive technology.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Uses your focus handle, to focus the wheel from code.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }
}

impl Styled for WheelPicker {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What a browser makes of one line of a mouse wheel.
const LINE: f32 = 40.;
const PERSPECTIVE: f32 = 1000.;

struct Wheel {
    drum: Drum,
    /// A frame has been asked for.
    awake: bool,
    /// The value while nobody controls it.
    own: Option<SharedString>,
    /// The value last reported or received.
    known: Option<SharedString>,
    /// What the drum was last turned to from outside.
    shown: (Option<SharedString>, Rc<[WheelPickerOption]>),
    ticked: usize,
    /// The row with the focus, when they are buttons.
    focused: Option<usize>,
    controlled: bool,
    sound: bool,
    on_change: Option<OnChange>,
}

/// Ticks if a row has passed, and reports `row` if it is another one than before.
fn report(state: &Entity<Wheel>, row: Option<usize>, window: &mut Window, cx: &mut App) {
    let (tick, change) = state.update(cx, |wheel, cx| {
        cx.notify();
        let at = wheel.drum.row();
        let tick = wheel.sound && at != wheel.ticked;
        wheel.ticked = at;
        let value = row
            .and_then(|row| wheel.shown.1.get(row))
            .map(|option| option.value.clone())
            .filter(|value| wheel.known.as_ref() != Some(value));
        let change = value.map(|value| {
            wheel.known = Some(value.clone());
            if !wheel.controlled {
                wheel.own = Some(value.clone());
            }
            (value, wheel.on_change.clone())
        });
        (tick, change)
    });
    if tick {
        tick::play(1., cx);
    }
    if let Some((value, Some(on_change))) = change {
        on_change(&value, window, cx);
    }
}

/// Keeps the drum moving, a step in every frame, until it is at rest.
fn wake(state: &Entity<Wheel>, window: &mut Window, cx: &mut App) {
    let moving = state.update(cx, |wheel, _| {
        let moving = matches!(wheel.drum.phase, Phase::Glide { .. } | Phase::Scrolled(_));
        moving && !std::mem::replace(&mut wheel.awake, true)
    });
    if !moving {
        return;
    }
    let state = state.downgrade();
    window.on_next_frame(move |window, cx| {
        let Some(state) = state.upgrade() else {
            return;
        };
        let now = now(cx);
        let row = state.update(cx, |wheel, _| {
            wheel.awake = false;
            wheel.drum.advance(now)
        });
        report(&state, row, window, cx);
        wake(&state, window, cx);
    });
}

fn now(cx: &App) -> f64 {
    motion::now(cx) * 1000.
}

/// The drum's shape.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Geometry {
    /// Degrees from one row to the next.
    angle: f32,
    radius: f32,
    height: f32,
    /// Rows further from the centre than this are behind the horizon.
    horizon: usize,
}

impl Geometry {
    fn new(visible_count: usize, item_height: f32) -> Self {
        let each_side = (visible_count / 2).max(1);
        let horizon = each_side + 1;
        let angle = 90. / horizon as f32;
        let radius = item_height / angle.to_radians().tan();
        let reach = radius * (each_side as f32 * angle).to_radians().sin();
        Self {
            angle,
            radius,
            height: (2. * reach + item_height).round(),
            horizon,
        }
    }

    /// Turns a row at the centre to where it is when it is `rows` below.
    fn turn(&self, rows: f32) -> Transform {
        if rows == 0. {
            return Transform::IDENTITY;
        }
        Transform::new()
            .perspective(PERSPECTIVE)
            .translate_3d(0., 0., -self.radius)
            .rotate_x(-self.angle * rows)
            .translate_3d(0., 0., self.radius)
    }
}

/// Fades the top and bottom 22%.
fn fade() -> impl IntoElement {
    shader(
        "fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
            let y = p.y / size.y;
            return vec4<f32>(0.0, 0.0, 0.0, clamp(min(y, 1.0 - y) / 0.22, 0.0, 1.0));
        }",
    )
    .size_full()
}

/// The rows within `reach` of the centre, turned to their places around the middle of the parent.
fn rows(
    options: &[WheelPickerOption],
    scroll: f32,
    reach: f32,
    geometry: Geometry,
    item_height: f32,
    color: Hsla,
) -> Vec<AnyElement> {
    let first = (scroll - reach).ceil().max(0.) as usize;
    let end = (scroll + reach).floor().max(-1.) + 1.;
    let end = (end as usize).min(options.len());
    (first..end)
        .map(|i| {
            let row = div()
                .absolute()
                .left_0()
                .right_0()
                .top(relative(0.5))
                .mt(px(-item_height / 2.))
                .h(px(item_height))
                .flex()
                .items_center()
                .medium()
                .text_color(color)
                // Centred as text, which is exact, where a centred box is rounded to a pixel.
                .child(
                    div()
                        .w_full()
                        .text_center()
                        .child(text(options[i].label.clone())),
                );
            effect(row)
                .transform(geometry.turn(i as f32 - scroll))
                .into_any_element()
        })
        .collect()
}

impl RenderOnce for WheelPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        window.with_id(self.id.clone(), |window| {
            let index_of = |value: &Option<SharedString>| {
                let is_it = |o: &WheelPickerOption| Some(&o.value) == value.as_ref();
                self.options.iter().position(is_it).unwrap_or(0)
            };
            let state = window.use_keyed_state("wheel", cx, |_, _| {
                let value = self.value.clone().or(self.default_value.clone());
                let at = index_of(&value);
                Wheel {
                    drum: Drum {
                        scroll: at as f32,
                        last: 0,
                        phase: Phase::Rest,
                    },
                    awake: false,
                    own: value.clone(),
                    known: value.clone(),
                    shown: (value, self.options.clone()),
                    ticked: at,
                    focused: None,
                    controlled: false,
                    sound: false,
                    on_change: None,
                }
            });
            let now = now(cx);
            let reduce = motion::reduced_motion(cx);
            let (selected, scroll, grabbing) = state.update(cx, |wheel, _| {
                wheel.controlled = self.value.is_some();
                wheel.sound = self.sound;
                wheel.on_change = self.on_change.clone();
                wheel.drum.last = self.options.len().saturating_sub(1);
                let value = self.value.clone().or(wheel.own.clone());
                let selected = index_of(&value);
                let shown = (value, self.options.clone());
                let grabbing = matches!(wheel.drum.phase, Phase::Drag { .. });
                if wheel.shown != shown && !grabbing {
                    wheel.known = shown.0.clone();
                    wheel.shown = shown;
                    if reduce {
                        wheel.drum.scroll = selected as f32;
                    } else if wheel.drum.scroll.round() != selected as f32 {
                        wheel.drum.glide(selected, 260., Curve::OutCubic, now);
                    }
                }
                (selected, wheel.drum.scroll, grabbing)
            });
            wake(&state, window, cx);
            if reduce {
                self.list(state, selected, window, cx).into_any_element()
            } else {
                self.drum(state, selected, scroll, grabbing, window, cx)
                    .into_any_element()
            }
        })
    }
}

impl WheelPicker {
    fn root(&self, height: f32, cx: &App) -> gpui::Stateful<gpui::Div> {
        let theme = cx.theme();
        let mut root = div()
            .id(self.id.clone())
            .relative()
            .h(px(height))
            .overflow_hidden()
            .rounded_2xl()
            .border_1()
            .border_color(theme.border)
            .bg(theme.card);
        root.style().refine(&self.style);
        root
    }

    fn drum(
        self,
        state: Entity<Wheel>,
        selected: usize,
        scroll: f32,
        grabbing: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let theme = *cx.theme();
        let item_height = self.item_height;
        let geometry = Geometry::new(self.visible_count, item_height);
        // The band is the same drum again, cut to the middle row and drawn crisp.
        let band = div()
            .absolute()
            .left_0()
            .right_0()
            .top(relative(0.5))
            .mt(px(-item_height / 2.))
            .h(px(item_height))
            .overflow_hidden()
            .rounded_md()
            .bg(alpha(theme.foreground, 0.04))
            .children(rows(
                &self.options,
                scroll,
                // Nothing further out reaches into the band, whatever the number of rows.
                1.5,
                geometry,
                item_height,
                theme.foreground,
            ));
        let count = self.options.len();
        let mut root = self
            .root(geometry.height, cx)
            .children(rows(
                &self.options,
                scroll,
                geometry.horizon as f32,
                geometry,
                item_height,
                theme.muted_foreground,
            ))
            .child(band)
            .role(Role::SpinButton)
            .aria_min_numeric_value(1.)
            .aria_max_numeric_value(count as f64)
            .aria_numeric_value(selected as f64 + 1.)
            .when_some(self.options.get(selected), |this, option| {
                this.aria_value(option.label.clone())
            })
            .when_some(self.aria_label.clone(), |this, label| {
                this.aria_label(label)
            });
        if !self.disabled && count > 0 {
            let focus = self.focus.unwrap_or_else(|| {
                window
                    .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
                    .read(cx)
                    .clone()
            });
            let step = {
                let state = state.clone();
                Rc::new(move |rows: isize, window: &mut Window, cx: &mut App| {
                    let now = now(cx);
                    state.update(cx, |wheel, _| wheel.drum.step_by(rows, now));
                    wake(&state, window, cx);
                })
            };
            let (up, down, scrolled) = (step.clone(), step.clone(), state.clone());
            root = root
                .track_focus(&focus.tab_index(0).tab_stop(true))
                .cursor(if grabbing {
                    CursorStyle::ClosedHand
                } else {
                    CursorStyle::OpenHand
                })
                .on_key_down(move |event, window, cx| {
                    let rows = match event.keystroke.key.as_str() {
                        "up" => -1,
                        "down" => 1,
                        "home" => -(count as isize),
                        "end" => count as isize,
                        _ => return,
                    };
                    cx.stop_propagation();
                    step(rows, window, cx);
                })
                .on_a11y_action(gpui::accesskit::Action::Decrement, move |_, window, cx| {
                    up(-1, window, cx)
                })
                .on_a11y_action(gpui::accesskit::Action::Increment, move |_, window, cx| {
                    down(1, window, cx)
                })
                .on_scroll(move |event, window, cx| {
                    cx.stop_propagation();
                    let pixels = -f32::from(event.delta.pixel_delta(px(LINE)).y);
                    let now = now(cx);
                    let row = scrolled.update(cx, |wheel, _| wheel.drum.scrolled(pixels, now));
                    report(&scrolled, Some(row), window, cx);
                    wake(&scrolled, window, cx);
                });
            root = draggable("drag", root, window, cx, move |event, window, cx| {
                let (y, now) = (f32::from(event.position.y), now(cx));
                let row = state.update(cx, |wheel, _| match event.phase {
                    DragPhase::Start => {
                        wheel.drum.grab(y, now);
                        None
                    }
                    DragPhase::Move => wheel.drum.drag(y, item_height, now),
                    DragPhase::End => {
                        wheel.drum.release(item_height, now);
                        None
                    }
                });
                report(&state, row, window, cx);
                wake(&state, window, cx);
            });
        }
        effect(root)
            .mask(fade())
            .opacity(if self.disabled { 0.5 } else { 1. })
    }

    /// Without motion it is a plain list of buttons, the chosen one pressed.
    fn list(
        self,
        state: Entity<Wheel>,
        selected: usize,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let theme = *cx.theme();
        let item_height = self.item_height;
        let height = Geometry::new(self.visible_count, item_height).height;
        let handle = window
            .use_keyed_state("scroll", cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();
        let padding = (height - item_height) / 2.;
        let focuses: Vec<FocusHandle> = (0..self.options.len())
            .map(|i| {
                window
                    .use_keyed_state(("focus", i), cx, |_, cx| cx.focus_handle())
                    .read(cx)
                    .clone()
            })
            .collect();
        let focused = focuses.iter().position(|focus| focus.is_focused(window));
        let (resting, focus_moved) = state.update(cx, |wheel, _| {
            let moved = std::mem::replace(&mut wheel.focused, focused) != focused;
            (wheel.drum.phase == Phase::Rest, moved)
        });
        let view = f32::from(handle.bounds().size.height);
        if view == 0. {
            window.request_animation_frame();
        } else {
            let snapped = |row: f32| padding + (row + 0.5) * item_height - view / 2.;
            let offset = -f32::from(handle.offset().y);
            let to = match focused {
                // As in a browser, focus brings a row that is out of sight into view.
                Some(row) if focus_moved && (snapped(row as f32) - offset).abs() > padding => {
                    row as f32
                }
                _ => ((offset - snapped(0.)) / item_height).round(),
            };
            let last = self.options.len().saturating_sub(1) as f32;
            if resting {
                handle.set_offset(point(px(0.), px(-snapped(to.clamp(0., last)).max(0.))));
            }
        }
        let scrolled = state.clone();
        let ring: Hsla = rgb(if theme.dark { 0x99c8ff } else { 0x005fcc }).into();
        let buttons = self.options.iter().enumerate().map(|(i, option)| {
            let state = state.clone();
            div()
                .id(i)
                .flex()
                .flex_none()
                .w_full()
                .h(px(item_height))
                .items_center()
                .medium()
                .text_color(if i == selected {
                    theme.foreground
                } else {
                    theme.muted_foreground
                })
                .role(Role::Button)
                .aria_label(option.label.clone())
                .aria_toggled(Toggled::from(i == selected))
                .when(!self.disabled, |this| {
                    this.track_focus(&focuses[i].clone().tab_index(0).tab_stop(true))
                        .focus_visible(|style| style.border_2().border_color(ring))
                        .cursor(CursorStyle::PointingHand)
                        .on_click(move |_, window, cx| {
                            state.update(cx, |wheel, _| wheel.drum.scroll = i as f32);
                            report(&state, Some(i), window, cx);
                        })
                })
                .child(
                    div()
                        .w_full()
                        .text_center()
                        .child(text(option.label.clone())),
                )
        });
        let list = div()
            .id("list")
            .role(Role::List)
            .when_some(self.aria_label.clone(), |this, label| {
                this.aria_label(label)
            })
            .size_full()
            .flex()
            .flex_col()
            .py(px(padding))
            .overflow_y_scroll()
            .track_scroll(&handle)
            .on_scroll(move |_, window, cx| {
                // It comes to rest on a row a moment after the last scroll.
                let until = now(cx) + SCROLL_SETTLE;
                scrolled.update(cx, |wheel, _| wheel.drum.phase = Phase::Scrolled(until));
                wake(&scrolled, window, cx);
            })
            .children(buttons);
        let band = div()
            .absolute()
            .left_0()
            .right_0()
            .top(relative(0.5))
            .mt(px(-item_height / 2.))
            .h(px(item_height))
            .border_y_1()
            .border_color(theme.border)
            .bg(alpha(theme.foreground, 0.04));
        let root = self
            .root(height, cx)
            .child(effect(list).mask(fade()))
            .child(band);
        effect(root).opacity(if self.disabled { 0.5 } else { 1. })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_drum_is_as_tall_as_beuis() {
        let geometry = Geometry::new(7, 42.);
        assert_eq!((geometry.angle, geometry.horizon), (22.5, 4));
        assert_eq!(geometry.height, 229.);
        assert_eq!(Geometry::new(0, 36.).horizon, 2);
    }
}
