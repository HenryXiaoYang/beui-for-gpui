//! Wheel picker.

use crate::{
    Transform,
    interaction::{DragPhase, draggable, focus_visible},
    prelude::*,
    shader,
    shadow::browser_ring,
    shared::tick,
};
use gpui::{CursorStyle, Entity, FocusHandle, Role, ScrollHandle, Toggled, relative};
use std::{mem::take, rc::Rc};

mod drum;

use drum::{Curve, Drum, Phase, SCROLL_SETTLE};

type OnChange = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// A row of a [`WheelPicker`]. A string becomes one with itself as both value and label.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WheelPickerOption {
    /// The text on the row.
    pub label: SharedString,
    /// What [`WheelPicker::value`] and [`WheelPicker::on_change`] call it. It has to be unique in
    /// the wheel.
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

impl WheelPickerOption {
    /// `value` is what the app gets, and `label` is what the row says.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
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
    /// `options` go from top to bottom, and their values must be unique. `id` is unique among its
    /// siblings, as the selection is kept under it.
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

    /// How many rows show, 5 by default. An even number shows one more, and 3 is the least. More
    /// rows make a flatter curve.
    pub fn visible_count(mut self, rows: usize) -> Self {
        self.visible_count = rows;
        self
    }

    /// Row height in pixels. 36 by default.
    pub fn item_height(mut self, height: impl Into<Pixels>) -> Self {
        self.item_height = f32::from(height.into()).max(1.);
        self
    }

    /// Dims the wheel and stops it from being moved.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Ticks as each row passes the centre.
    pub fn sound(mut self, sound: bool) -> Self {
        self.sound = sound;
        self
    }

    /// Names the wheel for assistive technology. It has no name by default.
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
            let (selected, scroll, grabbing, chosen) = state.update(cx, |wheel, _| {
                wheel.controlled = self.value.is_some();
                wheel.sound = self.sound;
                wheel.on_change = self.on_change.clone();
                wheel.drum.last = self.options.len().saturating_sub(1);
                let value = self.value.clone().or(wheel.own.clone());
                let selected = index_of(&value);
                let shown = (value, self.options.clone());
                if self.disabled && matches!(wheel.drum.phase, Phase::Drag { .. }) {
                    wheel.drum.release(self.item_height, now);
                }
                let grabbing = matches!(wheel.drum.phase, Phase::Drag { .. });
                // The app catching up with what was reported must not stop a flick, and one that
                // didn't take the new value gets its own back.
                let caught_up = shown.0 == wheel.known && shown.1 == wheel.shown.1;
                let refused = wheel.controlled && wheel.drum.phase == Phase::Rest;
                if !grabbing && (wheel.shown != shown && !caught_up || refused) {
                    wheel.known = shown.0.clone();
                    if reduce {
                        wheel.drum.scroll = selected as f32;
                    } else if wheel.drum.scroll.round() != selected as f32 {
                        wheel.drum.glide(selected, 260., Curve::OutCubic, now);
                    }
                }
                if !grabbing || caught_up {
                    wheel.shown = shown;
                }
                let chosen = wheel.shown.0.is_some();
                (selected, wheel.drum.scroll, grabbing, chosen)
            });
            wake(&state, window, cx);
            if reduce {
                self.list(state, chosen.then_some(selected), window, cx)
                    .into_any_element()
            } else {
                self.drum(state, selected, scroll, grabbing, window, cx)
                    .into_any_element()
            }
        })
    }
}

impl WheelPicker {
    /// The element itself, and what is drawn in it. beUI fades both, and with them the focus ring.
    fn root(&self, height: f32, cx: &App) -> (gpui::Stateful<gpui::Div>, gpui::Div) {
        let theme = cx.theme();
        let mut style = self.style.clone();
        let look = StyleRefinement {
            background: style.background.take(),
            border_color: style.border_color.take(),
            border_widths: take(&mut style.border_widths),
            corner_radii: take(&mut style.corner_radii),
            ..Default::default()
        };
        let mut face = div()
            .relative()
            .size_full()
            .overflow_hidden()
            .rounded_2xl()
            .border_1()
            .border_color(theme.border)
            .bg(theme.card);
        face.style().refine(&look);
        let mut root = div().id(self.id.clone()).relative().h(px(height));
        root.style().refine(&style);
        (root, face)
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
        let (root, mut face) = self.root(geometry.height, cx);
        let radius = face.style().corner_radii.top_left;
        let face = face
            .children(rows(
                &self.options,
                scroll,
                geometry.horizon as f32,
                geometry,
                item_height,
                theme.muted_foreground,
            ))
            .child(band);
        let face = effect(face)
            .mask(fade())
            .opacity(if self.disabled { 0.5 } else { 1. });
        let mut root = root
            .child(face)
            .role(Role::SpinButton)
            .when(self.disabled, |this| this.aria(|node| node.set_disabled()))
            .aria_min_numeric_value(1.)
            .aria_max_numeric_value(count as f64)
            .aria_numeric_value(selected as f64 + 1.)
            .when_some(self.options.get(selected), |this, option| {
                this.aria_value(option.label.clone())
            })
            .when_some(self.aria_label.clone(), |this, label| {
                this.aria_label(label)
            });
        let focus = self.focus.unwrap_or_else(|| {
            window
                .use_keyed_state("focus", cx, |_, cx| cx.focus_handle())
                .read(cx)
                .clone()
        });
        let live = !self.disabled && count > 0;
        root = root.track_focus(&focus.clone().tab_index(0).tab_stop(live));
        if live {
            if focus_visible("ring", &focus, window, cx) {
                let radius = radius.map_or(px(0.), |r| r.to_pixels(window.rem_size()));
                let ring = ring(2., alpha(theme.foreground, 0.2));
                root = root.child(box_shadow(radius, [ring]));
            }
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
        root
    }

    /// Without motion it is a plain list of buttons, the chosen one pressed.
    fn list(
        self,
        state: Entity<Wheel>,
        selected: Option<usize>,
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
        // Only rows in and around the view are there, and those that Tab reaches next.
        let had_focus = state.read(cx).focused;
        let top = (-f32::from(handle.offset().y) - padding) / item_height;
        let view = height / item_height;
        let drawn: Vec<(usize, FocusHandle)> = (0..self.options.len())
            .filter(|&i| {
                (top - view..top + 2. * view).contains(&(i as f32))
                    || had_focus.is_some_and(|row| row.abs_diff(i) <= 1)
            })
            .map(|i| {
                let focus = window.use_keyed_state(("focus", i), cx, |_, cx| cx.focus_handle());
                (i, focus.read(cx).clone())
            })
            .collect();
        let focused = drawn.iter().find(|(_, focus)| focus.is_focused(window));
        let ringed = focused.is_some_and(|(_, focus)| focus_visible("ring", focus, window, cx));
        let focused = focused.map(|(row, _)| *row);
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
        let count = self.options.len();
        let buttons = drawn.iter().map(|(i, focus)| {
            let (i, option, state) = (*i, &self.options[*i], state.clone());
            div()
                .id(i)
                .absolute()
                .top(px(i as f32 * item_height))
                .flex()
                .w_full()
                .h(px(item_height))
                .items_center()
                .medium()
                .text_color(if selected == Some(i) {
                    theme.foreground
                } else {
                    theme.muted_foreground
                })
                .role(Role::Button)
                .aria_label(option.label.clone())
                .aria_position_in_set(i + 1)
                .aria_size_of_set(count)
                .when(self.disabled, |this| this.aria(|node| node.set_disabled()))
                .aria_toggled(Toggled::from(selected == Some(i)))
                .when(!self.disabled, |this| {
                    this.track_focus(&focus.clone().tab_index(0).tab_stop(true))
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
                .when(ringed && focused == Some(i), |this| {
                    this.child(browser_ring(px(0.), 0.))
                })
        });
        let list = div()
            .id("list")
            .role(Role::List)
            .when_some(self.aria_label.clone(), |this, label| {
                this.aria_label(label)
            })
            .size_full()
            .py(px(padding))
            .overflow_y_scroll()
            .track_scroll(&handle)
            .on_scroll(move |_, window, cx| {
                // It comes to rest on a row a moment after the last scroll.
                let until = now(cx) + SCROLL_SETTLE;
                scrolled.update(cx, |wheel, _| wheel.drum.phase = Phase::Scrolled(until));
                wake(&scrolled, window, cx);
            })
            .child(
                div()
                    .relative()
                    .h(px(count as f32 * item_height))
                    .children(buttons),
            );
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
        let (root, face) = self.root(height, cx);
        let face = face.child(effect(list).mask(fade())).child(band);
        root.child(effect(face).opacity(if self.disabled { 0.5 } else { 1. }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{
        Context, Entity, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext,
    };
    use std::time::Duration;

    struct Stage {
        rows: usize,
        /// What the app passes in, if it controls the wheel.
        value: Option<&'static str>,
        takes: bool,
        disabled: bool,
        heard: Vec<SharedString>,
    }

    impl Render for Stage {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let stage = cx.weak_entity();
            let options = (0..self.rows).map(|row| row.to_string());
            let mut wheel = WheelPicker::new("wheel", options)
                .disabled(self.disabled)
                .on_change(move |value, _, cx| {
                    let heard = |stage: &mut Stage, cx: &mut Context<Stage>| {
                        stage.heard.push(value.clone());
                        if stage.takes && stage.value.is_some() {
                            stage.value = Some(value.to_string().leak());
                        }
                        cx.notify();
                    };
                    stage.update(cx, heard).unwrap();
                });
            wheel.value = self.value.map(Into::into);
            div().size_full().child(wheel)
        }
    }

    fn open<'a>(
        rows: usize,
        value: Option<&'static str>,
        cx: &'a mut TestAppContext,
    ) -> (Entity<Stage>, &'a mut VisualTestContext) {
        cx.update(crate::init);
        let (stage, cx) = cx.add_window_view(|_, _| Stage {
            rows,
            value,
            takes: true,
            disabled: false,
            heard: Vec::new(),
        });
        cx.simulate_resize(size(px(200.), px(200.)));
        frames(cx, 2);
        (stage, cx)
    }

    /// Returns in how many of the frames something waited for the next one.
    fn frames(cx: &mut VisualTestContext, count: usize) -> usize {
        let mut busy = 0;
        for _ in 0..count {
            cx.executor().advance_clock(Duration::from_millis(16));
            busy += usize::from(cx.update(|window, cx| window.simulate_next_frame(cx)) > 0);
            cx.run_until_parked();
        }
        busy
    }

    fn drag(cx: &mut VisualTestContext, ys: &[f32]) {
        let at = |y: f32| point(px(100.), px(y));
        cx.simulate_mouse_down(at(ys[0]), MouseButton::Left, Modifiers::default());
        for y in &ys[1..] {
            frames(cx, 1);
            cx.simulate_mouse_move(at(*y), MouseButton::Left, Modifiers::default());
        }
    }

    fn release(cx: &mut VisualTestContext, y: f32) {
        cx.simulate_mouse_up(
            point(px(100.), px(y)),
            MouseButton::Left,
            Modifiers::default(),
        );
    }

    fn heard(stage: &Entity<Stage>, cx: &mut VisualTestContext) -> Vec<SharedString> {
        stage.update(cx, |stage, _| std::mem::take(&mut stage.heard))
    }

    #[gpui::test]
    fn a_controlled_wheel_coasts_as_far_as_a_free_one(cx: &mut TestAppContext) {
        let flick = [100., 70., 30., -30., -90.];
        let mut rested = Vec::new();
        for value in [None, Some("0")] {
            let mut own = cx.clone();
            let (stage, cx) = open(5000, value, &mut own);
            drag(cx, &flick);
            // The next frame can come before the release is drawn.
            let executor = cx.executor();
            cx.update(|window, cx| {
                let up = gpui::MouseUpEvent {
                    button: MouseButton::Left,
                    position: point(px(100.), px(-90.)),
                    ..Default::default()
                };
                window.dispatch_event(gpui::PlatformInput::MouseUp(up), cx);
                executor.advance_clock(Duration::from_millis(16));
                window.simulate_next_frame(cx);
            });
            frames(cx, 130);
            assert_eq!(frames(cx, 10), 0, "it rests");
            rested.push(heard(&stage, cx).pop());
        }
        assert_eq!(rested[0], rested[1]);
        let row: usize = rested[0].as_ref().unwrap().parse().unwrap();
        assert!(row > 10, "{row}");
    }

    #[gpui::test]
    fn without_motion_tab_goes_through_every_row(cx: &mut TestAppContext) {
        cx.update(|cx| cx.set_reduce_motion(true));
        let (stage, cx) = open(1000, None, cx);
        for _ in 0..200 {
            cx.update(|window, cx| window.focus_next(cx));
            frames(cx, 2);
        }
        cx.simulate_keystrokes("enter");
        let keystroke = gpui::Keystroke::parse("enter").unwrap();
        cx.simulate_event(gpui::KeyUpEvent { keystroke });
        assert_eq!(heard(&stage, cx), ["199"]);
        cx.simulate_event(gpui::ScrollEvent {
            position: point(px(100.), px(60.)),
            delta: gpui::ScrollDelta::Pixels(point(px(0.), px(9000.))),
            ..Default::default()
        });
        frames(cx, 20);
        cx.update(|window, cx| window.focus_prev(cx));
        frames(cx, 2);
        cx.simulate_click(point(px(100.), px(60.)), Modifiers::default());
        assert_eq!(heard(&stage, cx), ["198"]);
        assert_eq!(frames(cx, 10), 0, "it rests");
    }

    #[gpui::test]
    fn an_app_that_keeps_its_value_gets_the_wheel_back(cx: &mut TestAppContext) {
        let (stage, cx) = open(9, Some("4"), cx);
        stage.update(cx, |stage, _| stage.takes = false);
        for _ in 0..2 {
            drag(cx, &[100., 80., 64.]);
            release(cx, 64.);
            frames(cx, 100);
            assert_eq!(heard(&stage, cx).last().unwrap(), "6");
        }
        assert_eq!(frames(cx, 10), 0, "it rests");
    }

    #[gpui::test]
    fn it_survives_losing_its_rows_and_being_disabled_in_a_drag(cx: &mut TestAppContext) {
        let (stage, cx) = open(9, None, cx);
        let change = |cx: &mut VisualTestContext, change: fn(&mut Stage)| {
            stage.update(cx, |stage, cx| {
                change(stage);
                cx.notify();
            });
            frames(cx, 1);
        };
        drag(cx, &[100., 70., 20.]);
        change(cx, |stage| stage.disabled = true);
        cx.simulate_mouse_move(
            point(px(100.), px(-90.)),
            MouseButton::Left,
            Modifiers::default(),
        );
        release(cx, -90.);
        frames(cx, 130);
        assert_eq!(frames(cx, 10), 0, "it rests");
        change(cx, |stage| {
            stage.disabled = false;
            stage.rows = 0;
        });
        drag(cx, &[100., 70., 20.]);
        change(cx, |stage| stage.rows = 1);
        release(cx, 20.);
        frames(cx, 130);
        assert_eq!(frames(cx, 10), 0, "it rests");
    }

    #[test]
    fn the_drum_is_as_tall_as_beuis() {
        let geometry = Geometry::new(7, 42.);
        assert_eq!((geometry.angle, geometry.horizon), (22.5, 4));
        assert_eq!(geometry.height, 229.);
        assert_eq!(Geometry::new(0, 36.).horizon, 2);
    }
}
