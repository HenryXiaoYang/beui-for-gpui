//! A picker whose choices run along an arc.

// Shared through the file because this component's feature doesn't turn that one on.
#[allow(clippy::duplicate_mod)]
mod state;

use crate::{
    Transform,
    interaction::{DragEvent, DragPhase, draggable, focus_visible},
    prelude::*,
};
use gpui::{
    CursorStyle, Entity, FocusHandle, Font, FontWeight, KeyDownEvent, Orientation, Role,
    ScrollEvent, Toggled, linear_color_stop, linear_gradient, relative,
};
use state::{Drag, FRAME, Geometry, Picker, Place, ROW, Setup, Wheel, next_choice};
use std::{collections::HashMap, rc::Rc};

/// How far the pointer moves before a press becomes a drag.
const DRAG_THRESHOLD: f32 = 6.;
const BRACKET_GAP: f32 = 4.;
/// How much further out the brackets are while the arc moves.
const BRACKET_EXPANSION: f32 = 6.;
const LINE: f32 = 32.;
const PADDING: f32 = 12.;
/// How much of the arc fades out at each end.
const EDGE: f32 = 0.12;

/// One choice of an [`ArcPicker`].
#[derive(Clone, Debug, PartialEq)]
pub struct ArcPickerOption {
    value: SharedString,
    label: SharedString,
    disabled: bool,
}

impl ArcPickerOption {
    /// `value` must be unique.
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
        }
    }

    /// Fades it. The arc turns past it without picking it.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// The side an [`ArcPicker`] bows toward. `Top` and `Bottom` scroll sideways.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ArcPickerSide {
    /// Choices go sideways, the middle one highest.
    Top,
    /// Choices go sideways, the middle one lowest.
    Bottom,
    /// Choices go downwards and end at the arc, the middle one furthest left.
    Left,
    /// Choices go downwards and start at the arc, the middle one furthest right.
    #[default]
    Right,
}

impl ArcPickerSide {
    fn is_horizontal(self) -> bool {
        matches!(self, Self::Top | Self::Bottom)
    }
}

type OnChange = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Picks one of many choices by turning them past a pair of brackets.
///
/// Drag or flick it, scroll, click a choice, or use the arrow keys, with Shift for bigger steps,
/// Page Up, Page Down, Home and End.
///
/// ```
/// # use beui::{arc_picker::{ArcPicker, ArcPickerOption}, prelude::*};
/// ArcPicker::new("time")
///     .options(["Dawn", "Noon", "Dusk"].map(|label| ArcPickerOption::new(label, label)))
///     .default_value("Noon")
///     .on_change(|value, _, _| println!("{value}"))
///     .aria_label("Time of day");
/// ```
#[derive(IntoElement)]
pub struct ArcPicker {
    id: ElementId,
    options: Vec<ArcPickerOption>,
    value: Option<SharedString>,
    default_value: Option<SharedString>,
    on_change: Option<OnChange>,
    side: ArcPickerSide,
    radius: f32,
    item_height: f32,
    visible_count: usize,
    disabled: bool,
    aria_label: SharedString,
    instructions: Option<SharedString>,
    empty: SharedString,
    style: StyleRefinement,
}

impl ArcPicker {
    /// Says "No options" until it has some. `id` must be unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            options: Vec::new(),
            value: None,
            default_value: None,
            on_change: None,
            side: ArcPickerSide::default(),
            radius: 280.,
            item_height: 48.,
            visible_count: 7,
            disabled: false,
            aria_label: "Choose an option".into(),
            instructions: None,
            empty: "No options".into(),
            style: StyleRefinement::default(),
        }
    }

    /// Adds one choice, as [`options`](Self::options) does for several.
    pub fn option(self, option: ArcPickerOption) -> Self {
        self.options([option])
    }

    /// Adds choices in their order along the arc. Their values must be unique.
    pub fn options(mut self, options: impl IntoIterator<Item = ArcPickerOption>) -> Self {
        self.options.extend(options);
        self
    }

    /// The picked value, for keeping it yourself. Pair it with [`on_change`](Self::on_change).
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// The value picked at first, instead of the first one that isn't disabled.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = Some(value.into());
        self
    }

    /// Called for each choice that passes the brackets, also in the middle of a drag or flick.
    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Which way the arc bows, and so whether it turns up and down or sideways.
    /// [`ArcPickerSide::Right`] by default.
    pub fn side(mut self, side: ArcPickerSide) -> Self {
        self.side = side;
        self
    }

    /// The radius of the arc in pixels, 280 by default and at least 120. A larger one curves less.
    pub fn radius(mut self, radius: impl Into<Pixels>) -> Self {
        self.radius = f32::from(radius.into());
        self
    }

    /// The least space from one choice to the next, 48 by default. Sideways arcs also make room
    /// for the widest label.
    pub fn item_height(mut self, height: impl Into<Pixels>) -> Self {
        self.item_height = f32::from(height.into());
        self
    }

    /// How many choices show, 7 by default.
    pub fn visible_count(mut self, count: usize) -> Self {
        self.visible_count = count;
        self
    }

    /// Fades it, and ignores drags, scrolling, clicks and keys.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Names the picker for assistive technology. "Choose an option" by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = label.into();
        self
    }

    /// Tells assistive technology how to use it, for translations.
    pub fn instructions(mut self, instructions: impl Into<SharedString>) -> Self {
        self.instructions = Some(instructions.into());
        self
    }

    /// Shown when there are no options. "No options" by default.
    pub fn empty_label(mut self, label: impl Into<SharedString>) -> Self {
        self.empty = label.into();
        self
    }
}

impl Styled for ArcPicker {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What the listeners share.
#[derive(Clone)]
struct Controls {
    picker: Entity<Picker>,
    bounds: crate::interaction::BoundsTracker,
    geometry: Geometry,
    widths: Rc<[f32]>,
    handles: Rc<[FocusHandle]>,
    on_change: Option<OnChange>,
}

impl Controls {
    fn report(
        &self,
        news: impl IntoIterator<Item = SharedString>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(on_change) = &self.on_change {
            for value in news {
                on_change(&value, window, cx);
            }
        }
    }

    /// The choice at a position in the window. Choices are turned, which GPUI's own hit testing
    /// doesn't know.
    fn hit(&self, position: gpui::Point<Pixels>, cx: &App) -> Option<usize> {
        let at = self.bounds.local(position, cx)?;
        let picker = self.picker.read(cx);
        let scroll = picker.position.get();
        (0..self.widths.len()).rev().find(|&index| {
            let offset = index as f32 - scroll;
            let place = self.geometry.place(offset, self.widths[index]);
            offset.abs() < self.geometry.shown / 2. && place.contains(at.x.into(), at.y.into())
        })
    }

    fn select(&self, index: usize, keyboard: bool, window: &mut Window, cx: &mut App) {
        let now = motion::now(cx);
        let news = self.picker.update(cx, |picker, cx| {
            cx.notify();
            picker.select(index, keyboard, now)
        });
        if keyboard && let Some(handle) = self.handles.get(index) {
            handle.focus(window, cx);
        }
        self.report(news, window, cx);
    }

    fn drag(&self, event: &DragEvent, window: &mut Window, cx: &mut App) {
        let now = motion::now(cx);
        let horizontal = self.geometry.side.is_horizontal();
        let along =
            |point: gpui::Point<Pixels>| f32::from(if horizontal { point.x } else { point.y });
        let at = along(event.position);
        match event.phase {
            DragPhase::Start => {
                let pressed = self.hit(event.position, cx);
                let focused = self.picker.update(cx, |picker, cx| {
                    if picker.setup.disabled || picker.selected.is_none() {
                        return None;
                    }
                    picker.stop(now);
                    picker.drag = Some(Drag {
                        from: picker.position.get(),
                        last: at,
                        time: now,
                        velocity: 0.,
                        moved: false,
                        pressed,
                    });
                    cx.notify();
                    pressed.filter(|&index| !picker.setup.options[index].disabled)
                });
                if let Some(index) = focused {
                    self.handles[index].focus(window, cx);
                    window.prevent_default();
                }
            }
            DragPhase::Move => {
                let offset = along(event.offset);
                let spacing = self.geometry.spacing;
                let last = self.widths.len().saturating_sub(1) as f32;
                let news = self.picker.update(cx, |picker, cx| {
                    let reduced = picker.setup.reduced;
                    let Some(drag) = &mut picker.drag else {
                        return Vec::new();
                    };
                    if !drag.moved && offset.abs() < DRAG_THRESHOLD {
                        return Vec::new();
                    }
                    drag.moved = true;
                    let elapsed = (now - drag.time).max(0.008) as f32;
                    drag.velocity =
                        drag.velocity * 0.35 + (drag.last - at) / spacing / elapsed * 0.65;
                    drag.last = at;
                    drag.time = now;
                    let to = (drag.from - offset / spacing).clamp(0., last);
                    picker.tracking = true;
                    picker.instant = false;
                    if !reduced {
                        picker.expansion.follow(1., now + FRAME);
                    }
                    picker
                        .position
                        .set(if reduced { to.round() } else { to }, now);
                    cx.notify();
                    picker.track(now)
                });
                self.report(news, window, cx);
            }
            DragPhase::End => {
                let clicked = self.picker.update(cx, |picker, cx| {
                    cx.notify();
                    picker.release(now)
                });
                if let Some(index) = clicked.filter(|_| clicked == self.hit(event.position, cx)) {
                    self.select(index, false, window, cx);
                }
            }
        }
    }

    fn wheel(&self, event: &ScrollEvent, window: &mut Window, cx: &mut App) {
        let delta = event.delta.pixel_delta(window.line_height());
        let (x, y) = (-f32::from(delta.x), -f32::from(delta.y));
        let sideways = x.abs() > y.abs();
        let horizontal = self.geometry.side.is_horizontal();
        if event.modifiers.control || (sideways && !horizontal) {
            return;
        }
        let delta = if sideways { x } else { y };
        let picker = self.picker.read(cx);
        if delta == 0. || picker.setup.disabled || picker.drag.is_some_and(|drag| drag.moved) {
            return;
        }
        let options = picker.setup.options.iter().enumerate();
        let enabled: Vec<usize> = options
            .filter(|(_, option)| !option.disabled)
            .map(|(index, _)| index)
            .collect();
        let (Some(&first), Some(&last)) = (enabled.first(), enabled.last()) else {
            return;
        };
        let (first, last) = (first as f32, last as f32);
        let from = picker
            .wheel
            .map_or(picker.position.get(), |wheel| wheel.target);
        // At an end the page scrolls instead.
        if (from <= first && delta < 0.) || (from >= last && delta > 0.) {
            return;
        }
        cx.stop_propagation();
        if self.picker.read(cx).setup.reduced {
            let picker = self.picker.read(cx);
            let requested = picker.index_of(picker.request.as_ref());
            let at = enabled.iter().position(|index| Some(*index) == requested);
            let at = at.unwrap_or(0);
            let next = if delta > 0. {
                (at + 1).min(enabled.len() - 1)
            } else {
                at.saturating_sub(1)
            };
            return self.select(enabled[next], true, window, cx);
        }
        let now = motion::now(cx);
        let target = (from + delta / self.geometry.spacing).clamp(first, last);
        let news = self.picker.update(cx, |picker, cx| {
            picker.instant = false;
            picker.tracking = true;
            picker.expansion.follow(1., now + FRAME);
            picker.wheel = Some(Wheel { target, at: now });
            picker.position.set(target, now);
            cx.notify();
            picker.track(now)
        });
        self.report(news, window, cx);
    }

    fn key(&self, event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
        let picker = self.picker.read(cx);
        if picker.setup.disabled {
            return;
        }
        let options = picker.setup.options.iter().enumerate();
        let enabled: Vec<usize> = options
            .filter(|(_, option)| !option.disabled)
            .map(|(index, _)| index)
            .collect();
        let requested = picker.index_of(picker.request.as_ref());
        let at = enabled.iter().position(|index| Some(*index) == requested);
        let key = event.keystroke.key.as_str();
        let next = next_choice(
            key,
            event.keystroke.modifiers.shift,
            at.unwrap_or(0),
            enabled.len(),
        );
        if let Some(next) = next {
            cx.stop_propagation();
            self.select(enabled[next], true, window, cx);
        }
    }
}

impl RenderOnce for ArcPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        crate::scope::scoped(id, window, |window| self.render_in_scope(window, cx))
    }
}

impl ArcPicker {
    fn render_in_scope(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = *cx.theme();
        let now = motion::now(cx);
        let horizontal = self.side.is_horizontal();
        let bounds = bounds_tracker("root", window, cx);
        let width = bounds.get(cx).map(|bounds| f32::from(bounds.size.width));

        let known = window.use_keyed_state("known", cx, |_, _| Known::default());
        let (options, labels, handles) = known.update(cx, |known, cx| {
            known.take_in(self.options, window, cx);
            (
                known.options.clone(),
                known.widths.clone(),
                known.handles.clone(),
            )
        });
        let widest = |width: f32| {
            let most = (width - if horizontal { 64. } else { 48. }).max(0.);
            let widths = labels.iter().map(|label| label.min(most).round());
            widths.fold(0., f32::max)
        };
        // Until the width is known, all that shows is the height.
        let geometry = Geometry::new(
            self.side,
            width.unwrap_or(0.),
            width.map_or(0., widest),
            self.radius,
            self.item_height,
            self.visible_count,
        );
        let instructions = self.instructions.clone().unwrap_or_else(|| {
            let how = if horizontal {
                "horizontally"
            } else {
                "vertically"
            };
            format!("Drag {how} or scroll to choose. Use arrow keys to move, Home and End to jump.")
                .into()
        });
        let mut root = div()
            .id("root")
            .relative()
            .w_full()
            .min_w_0()
            .h(px(geometry.size[1]))
            .role(Role::RadioGroup)
            .aria_label(self.aria_label.clone())
            .aria_description(instructions)
            .aria_orientation(if horizontal {
                Orientation::Horizontal
            } else {
                Orientation::Vertical
            })
            .when(self.disabled, |this| this.aria(|node| node.set_disabled()))
            .child(bounds.probe());
        root.style().refine(&self.style);
        if options.is_empty() {
            return root
                .child(
                    div()
                        .cover()
                        .flex()
                        .items_center()
                        .justify_center()
                        .type_sm()
                        .text_color(theme.muted_foreground)
                        .child(text(self.empty).id("empty")),
                )
                .into_any_element();
        }
        if width.is_none() {
            return root.into_any_element();
        }

        let widths: Rc<[f32]> = labels
            .iter()
            .map(|label| label.min(geometry.max_width))
            .collect();
        let setup = Setup {
            options: options.clone(),
            side: self.side,
            spacing: geometry.spacing,
            disabled: self.disabled,
            reduced: motion::reduced_motion(cx),
        };
        let first = self.value.clone().or(self.default_value);
        let picker =
            window.use_keyed_state("picker", cx, |_, _| Picker::new(first, setup.clone(), now));
        let controls = Controls {
            picker: picker.clone(),
            bounds,
            geometry,
            widths: widths.clone(),
            handles: handles.clone(),
            on_change: self.on_change,
        };

        let focused = window.focused(cx);
        let within = focused
            .as_ref()
            .map(|focused| handles.iter().any(|handle| handle == focused));
        let frame = picker.update(cx, |picker, _| {
            // Losing the focus to nothing isn't leaving.
            picker.focus_within = within.unwrap_or(picker.focus_within);
            let news = picker.step(now);
            let moved = picker.update(setup, self.value, now);
            let selected = picker.selected.as_ref().map(|_| picker.index);
            picker.measure(selected.map_or(0., |index| widths[index].round()), now);
            if moved {
                picker.instant = false;
            }
            Frame {
                news,
                scroll: picker.position.get(),
                selected,
                refocus: moved && picker.focus_within && !picker.setup.disabled,
                expansion: picker.expansion.step(now).clamp(0., 1.),
                width: picker.frame.as_mut().map_or(0., |frame| frame.step(now)),
                moving: picker.is_moving(),
                pressed: picker.drag.is_some(),
                hovered: picker.hovered,
            }
        });
        if frame.moving {
            window.request_animation_frame();
        }
        if !frame.news.is_empty() {
            // Owners may change what is being drawn right now.
            let (controls, news) = (controls.clone(), frame.news);
            window.defer(cx, move |window, cx| controls.report(news, window, cx));
        }
        if let Some(index) = frame.selected.filter(|_| frame.refocus)
            && !handles[index].is_focused(window)
        {
            let handle = handles[index].clone();
            window.defer(cx, move |window, cx| handle.focus(window, cx));
        }

        let choices = options.iter().enumerate().filter_map(|(index, option)| {
            let offset = index as f32 - frame.scroll;
            let strength = geometry.opacity(offset);
            if strength <= 0. {
                return None;
            }
            let choice = Choice {
                option,
                place: geometry.place(offset, widths[index]),
                cut: labels[index] > geometry.max_width,
                strength,
                selected: frame.selected == Some(index),
                disabled: self.disabled || option.disabled,
                position: (index, options.len()),
            };
            Some(choice.draw(&handles[index], &controls, window, cx))
        });
        let choices: Vec<AnyElement> = choices.collect();

        let (wheel, keys, moves) = (controls.clone(), controls.clone(), controls.clone());
        // On top of the choices, because this knows where they are when they are turned.
        let surface = div()
            .id("surface")
            .block_mouse_except_scroll()
            .cover()
            .cursor(match () {
                _ if self.disabled => CursorStyle::Arrow,
                _ if frame.hovered => CursorStyle::PointingHand,
                _ if frame.pressed => CursorStyle::ClosedHand,
                _ => CursorStyle::OpenHand,
            })
            .on_mouse_move(move |event, _, cx| {
                let hit = moves.hit(event.position, cx);
                moves.picker.update(cx, |picker, cx| {
                    let moved = picker.drag.is_some_and(|drag| drag.moved);
                    let enabled = |index: usize| !picker.setup.options[index].disabled;
                    let hovered = !moved && hit.is_some_and(enabled);
                    if picker.hovered != hovered {
                        picker.hovered = hovered;
                        cx.notify();
                    }
                });
            });
        let surface = draggable("drag", surface, window, cx, move |event, window, cx| {
            controls.drag(event, window, cx)
        });
        let root = root
            .on_scroll(move |event, window, cx| wheel.wheel(event, window, cx))
            .on_key_down(move |event, window, cx| keys.key(event, window, cx))
            .children(choices)
            .when(frame.selected.is_some() && frame.width > 0., |this| {
                this.children(brackets(
                    &geometry,
                    frame.width,
                    frame.expansion,
                    theme.primary,
                ))
            })
            .child(surface);
        effect(root)
            .opacity(if self.disabled { 0.5 } else { 1. })
            .mask(fading(horizontal))
            .clip()
            .into_any_element()
    }
}

/// What a frame draws.
struct Frame {
    news: Vec<SharedString>,
    scroll: f32,
    selected: Option<usize>,
    refocus: bool,
    expansion: f32,
    width: f32,
    moving: bool,
    pressed: bool,
    hovered: bool,
}

/// What only changes with the options, of which there may be thousands.
#[derive(Default)]
struct Known {
    options: Rc<[ArcPickerOption]>,
    /// How wide each choice is with nothing in its way, in this font.
    widths: Rc<[f32]>,
    font: Option<Font>,
    handles: Rc<[FocusHandle]>,
}

impl Known {
    fn take_in(&mut self, options: Vec<ArcPickerOption>, window: &mut Window, cx: &mut App) {
        let mut style = window.text_style();
        style.font_size = px(24.).into();
        style.line_height = px(LINE).into();
        style.font_weight = FontWeight::LIGHT;
        let font = Some(style.font());
        if *self.options == *options && self.font == font {
            return;
        }
        let before = std::mem::replace(&mut self.options, options.into());
        let before = before.iter().map(|option| option.value.clone());
        let mut handles: HashMap<_, _> = before.zip(self.handles.iter().cloned()).collect();
        let handle = |option: &ArcPickerOption| {
            let kept = handles.remove(&option.value);
            kept.unwrap_or_else(|| cx.focus_handle())
        };
        self.handles = self.options.iter().map(handle).collect();
        self.widths = label_widths(&self.options, &style, window);
        self.font = font;
    }
}

fn label_widths(
    options: &[ArcPickerOption],
    style: &gpui::TextStyle,
    window: &mut Window,
) -> Rc<[f32]> {
    options
        .iter()
        .map(|option| {
            let shaped = text(option.label.clone()).nowrap().shape(style, window);
            let lines = shaped.wrap(None, None);
            lines.iter().fold(0., |most, line| line.width.max(most)) + PADDING * 2.
        })
        .collect()
}

struct Choice<'a> {
    option: &'a ArcPickerOption,
    place: Place,
    /// The label doesn't fit and ends in an ellipsis.
    cut: bool,
    strength: f32,
    selected: bool,
    disabled: bool,
    /// Which choice of how many it is.
    position: (usize, usize),
}

impl Choice<'_> {
    fn draw(
        self,
        focus: &FocusHandle,
        controls: &Controls,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let Place {
            left,
            top,
            angle,
            pivot,
            width,
        } = self.place;
        let id = self.option.value.clone();
        let ring_shown = focus_visible((ElementId::from(id.clone()), "ring"), focus, window, cx);
        let (index, count) = self.position;
        let (whole_left, whole_top) = (left.round(), top.round());
        let label = text(self.option.label.clone());
        let label = if self.cut {
            label.truncate()
        } else {
            label.nowrap()
        };
        let controls = controls.clone();
        let button = div()
            .id(id)
            .relative()
            .w(px(width))
            .h(px(ROW))
            .px(px(PADDING))
            .py_1()
            .rounded_full()
            .type_px(24., LINE)
            .font_weight(FontWeight::LIGHT)
            .text_color(if self.selected {
                theme.primary
            } else {
                theme.muted_foreground
            })
            .role(Role::RadioButton)
            .aria_label(self.option.label.clone())
            .aria_toggled(Toggled::from(self.selected))
            .aria_position_in_set(index + 1)
            .aria_size_of_set(count)
            .when(self.disabled, |this| this.aria(|node| node.set_disabled()))
            .when(!self.disabled, |this| {
                // The surface above takes the pointer, so this is for the keyboard.
                this.track_focus(&focus.clone().tab_stop(self.selected))
                    .on_click(move |_, window, cx| controls.select(index, false, window, cx))
            })
            .when(ring_shown, |this| {
                let rings = [ring(2., gpui::white()), ring(4., theme.ring)];
                this.child(box_shadow(px(ROW / 2.), rings))
            })
            .child(label);
        div()
            .absolute()
            .left(px(whole_left))
            .top(px(whole_top))
            .child(
                effect(button)
                    .origin(pivot, 0.5)
                    .transform(
                        Transform::new()
                            .translate(left - whole_left, top - whole_top)
                            .rotate(angle.to_degrees()),
                    )
                    .opacity(self.strength * if self.disabled { 0.35 } else { 1. }),
            )
            .into_any_element()
    }
}

/// The pair around the picked choice, whose label is `width` wide.
fn brackets(geometry: &Geometry, width: f32, expansion: f32, ink: Hsla) -> [AnyElement; 2] {
    use ArcPickerSide::*;
    let (before, after) = match geometry.side {
        Top | Bottom => (width / 2., width / 2.),
        Left => (width, 0.),
        Right => (0., width),
    };
    let gap = BRACKET_GAP + expansion * BRACKET_EXPANSION;
    let [x, y] = geometry.anchor;
    // Wide enough for either glyph, which sits against the inner edge.
    let room = 24.;
    [("[", x - before - gap - room), ("]", x + after + gap)].map(|(glyph, left)| {
        let (whole_left, whole_top) = (left.round(), (y - LINE / 2.).round());
        let bracket = div()
            .flex()
            .w(px(room))
            .when(glyph == "[", |this| this.justify_end())
            .type_px(24., LINE)
            .font_weight(FontWeight::LIGHT)
            .text_color(ink)
            .child(text(glyph).nowrap());
        div()
            .absolute()
            .left(px(whole_left))
            .top(px(whole_top))
            .child(
                effect(bracket)
                    .transform(
                        Transform::new()
                            .translate(left - whole_left, y - LINE / 2. - whole_top)
                            .scale_xy(1., 1. - expansion * 0.08),
                    )
                    .opacity(0.85),
            )
            .into_any_element()
    })
}

/// A mask that fades both ends of the arc.
fn fading(horizontal: bool) -> impl IntoElement {
    let ink = gpui::black();
    let end = |angle: f32| {
        let end = div().flex_none().bg(linear_gradient(
            angle,
            linear_color_stop(ink.opacity(0.), 0.),
            linear_color_stop(ink, 1.),
        ));
        if horizontal {
            end.h_full().w(relative(EDGE))
        } else {
            end.w_full().h(relative(EDGE))
        }
    };
    let (first, last) = if horizontal { (90., 270.) } else { (180., 0.) };
    div()
        .flex()
        .size_full()
        .when(!horizontal, |this| this.flex_col())
        .child(end(first))
        .child(div().flex_1().bg(ink))
        .child(end(last))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext};
    use std::time::Duration;

    struct Stage {
        choices: usize,
        heard: Vec<SharedString>,
    }

    impl Render for Stage {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let stage = cx.weak_entity();
            let option = |at: usize| ArcPickerOption::new(at.to_string(), format!("Option {at}"));
            let picker = ArcPicker::new("arc")
                .options((0..self.choices).map(option))
                .on_change(move |value, _, cx| {
                    let push = stage.update(cx, |stage, _| stage.heard.push(value.clone()));
                    push.unwrap();
                });
            div().size_full().child(picker)
        }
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

    #[gpui::test]
    fn it_survives_losing_its_choices_in_a_drag(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let (stage, cx) = cx.add_window_view(|_, _| Stage {
            choices: 1000,
            heard: Vec::new(),
        });
        cx.simulate_resize(size(px(400.), px(400.)));
        frames(cx, 3);
        let set = |cx: &mut VisualTestContext, choices| {
            stage.update(cx, |stage, cx| {
                stage.choices = choices;
                cx.notify();
            });
            frames(cx, 1);
        };
        let at = |y: f32| point(px(200.), px(y));
        let left = MouseButton::Left;
        cx.simulate_mouse_down(at(300.), left, Modifiers::default());
        for y in [250., 150., 50.] {
            frames(cx, 1);
            cx.simulate_mouse_move(at(y), left, Modifiers::default());
        }
        let heard = |cx: &mut VisualTestContext| {
            stage.update(cx, |stage, _| std::mem::take(&mut stage.heard))
        };
        assert_eq!(heard(cx), ["1", "2", "3", "4", "5"]);
        for choices in [0, 2, 1] {
            set(cx, choices);
            cx.simulate_mouse_move(at(-400.), left, Modifiers::default());
        }
        cx.simulate_mouse_up(at(-400.), left, Modifiers::default());
        frames(cx, 100);
        assert_eq!(frames(cx, 10), 0, "it rests");

        set(cx, 4);
        heard(cx);
        cx.update(|window, cx| window.focus_next(cx));
        cx.simulate_keystrokes("end down up");
        assert_eq!(heard(cx), ["3", "2"]);
        set(cx, 3);
        cx.simulate_keystrokes("up");
        assert_eq!(heard(cx), ["1"], "the focus stays");
    }
}
