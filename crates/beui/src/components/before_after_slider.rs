//! Before After Slider.

mod divider;
#[cfg(test)]
mod tests;

use crate::{
    Filter, Transform,
    interaction::{DragPhase, draggable, in_view},
    motion::SPRING_PRESS,
    prelude::*,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use divider::Divider;
use gpui::{Bounds, CursorStyle, FocusHandle, KeyDownEvent, LineCap, Point};
use std::rc::Rc;

/// Half the handle, so grabbing it keeps the grab point instead of jumping.
const HANDLE_RADIUS: f32 = 20.;
/// How far the line's ends trail its middle at full bend, as a share of the height.
const BEND_MAX: f32 = 0.12;
/// How much of it has to be in view for the hint.
const HINT_AMOUNT: f32 = 0.6;

type OnChange = Rc<dyn Fn(f32, &mut Window, &mut App)>;
type ValueText = Rc<dyn Fn(i32) -> SharedString>;

/// Compares two images, or any two layers, with a divider between them. Drag the handle or
/// anywhere on the frame, press to glide it there, or use the arrow, page, Home and End keys.
///
/// It is as wide as its parent and three to two. Give both layers its full size.
///
/// ```
/// # use beui::{before_after_slider::BeforeAfterSlider, prelude::*};
/// BeforeAfterSlider::new("edit")
///     .before(gpui::img("raw.jpg").size_full())
///     .after(gpui::img("graded.jpg").size_full())
///     .on_change(|percent, _, _| println!("{percent}% before"));
/// ```
#[derive(IntoElement)]
pub struct BeforeAfterSlider {
    id: ElementId,
    before: Option<AnyElement>,
    after: Option<AnyElement>,
    value: Option<f32>,
    default_value: f32,
    on_change: Option<OnChange>,
    show_labels: bool,
    hint: bool,
    disabled: bool,
    before_label: SharedString,
    after_label: SharedString,
    aria_label: SharedString,
    value_text: ValueText,
    focus: Option<FocusHandle>,
    style: StyleRefinement,
}

impl BeforeAfterSlider {
    /// Starts with the divider in the middle and both layers empty. `id` must be unique among its
    /// siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            before: None,
            after: None,
            value: None,
            default_value: 50.,
            on_change: None,
            show_labels: true,
            hint: true,
            disabled: false,
            before_label: "Before".into(),
            after_label: "After".into(),
            aria_label: "Before and after comparison".into(),
            value_text: Rc::new(|value| format!("{value}% before").into()),
            focus: None,
            style: StyleRefinement::default(),
        }
    }

    /// Shown left of the divider.
    pub fn before(mut self, layer: impl IntoElement) -> Self {
        self.before = Some(layer.into_any_element());
        self
    }

    /// Shown right of the divider.
    pub fn after(mut self, layer: impl IntoElement) -> Self {
        self.after = Some(layer.into_any_element());
        self
    }

    /// The divider's position in percent of the width. Makes it controlled.
    pub fn value(mut self, percent: f32) -> Self {
        self.value = Some(percent);
        self
    }

    /// Where the divider starts, 50 by default.
    pub fn default_value(mut self, percent: f32) -> Self {
        self.default_value = percent;
        self
    }

    /// Called with the new position in percent when the user moves the divider.
    pub fn on_change(mut self, handler: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Whether to name the layers in the top corners, as it does by default.
    pub fn show_labels(mut self, show: bool) -> Self {
        self.show_labels = show;
        self
    }

    /// Whether to sweep the divider once when it first scrolls into view, as it does by default.
    pub fn hint(mut self, hint: bool) -> Self {
        self.hint = hint;
        self
    }

    /// Locks the divider in place.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Text in the top left corner, "Before" by default. It fades out as the divider comes near.
    pub fn before_label(mut self, label: impl Into<SharedString>) -> Self {
        self.before_label = label.into();
        self
    }

    /// Text in the top right corner, "After" by default. It fades out as the divider comes near.
    pub fn after_label(mut self, label: impl Into<SharedString>) -> Self {
        self.after_label = label.into();
        self
    }

    /// Names the divider for screen readers, "Before and after comparison" by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = label.into();
        self
    }

    /// How assistive technology says a position, "50% before" by default.
    pub fn value_text(mut self, text: impl Fn(i32) -> SharedString + 'static) -> Self {
        self.value_text = Rc::new(text);
        self
    }

    /// Uses this handle instead of one of its own, to focus the divider from code.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }
}

impl Styled for BeforeAfterSlider {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

struct State {
    /// The value when nobody controls it.
    value: f32,
    /// The value of the last render.
    shown: f32,
    /// The next change glides there, as after a press or a key, instead of following the pointer.
    glide: bool,
    /// How far from the divider the pointer grabbed it.
    grab: Option<f32>,
    /// How large the handle was last drawn.
    scale: f32,
    focus: FocusHandle,
    divider: Divider,
}

impl State {
    /// Any input ends the hint where the value says the divider is.
    fn stop_hint(&mut self, now: f64) {
        self.divider.hint_done = true;
        if self.divider.hinting() {
            self.divider.jump(self.shown, now);
        }
    }
}

/// Two decimals keep a drag smooth on wide images without a noisy value.
fn clean(value: f32) -> f32 {
    (value.clamp(0., 100.) * 100.).round() / 100.
}

/// Where a key moves the divider from `current`.
fn key_target(event: &KeyDownEvent, current: f32) -> Option<f32> {
    let modifiers = event.keystroke.modifiers;
    if modifiers.control || modifiers.alt || modifiers.platform {
        return None;
    }
    let step = if modifiers.shift { 10. } else { 1. };
    Some(match event.keystroke.key.as_str() {
        "right" | "up" => current + step,
        "left" | "down" => current - step,
        "pageup" => current + 10.,
        "pagedown" => current - 10.,
        "home" => 0.,
        "end" => 100.,
        _ => return None,
    })
}

/// Whether `position` is on the handle of a frame at `bounds`.
fn over_handle(position: Point<Pixels>, bounds: Bounds<Pixels>, at: f32, scale: f32) -> bool {
    let center = point(bounds.size.width * (at / 100.), bounds.size.height / 2.);
    let away = position - bounds.origin - center;
    f32::from(away.x).hypot(away.y.into()) <= HANDLE_RADIUS * scale
}

/// `value` from one range to 0 to 1, as `useTransform` maps it.
fn fade(value: f32, from: f32, to: f32) -> f32 {
    ((value - from) / (to - from)).clamp(0., 1.)
}

/// The divider's line. Its control point is past the middle by as much as the ends trail, so it
/// goes exactly through the divider at half height. `closed` adds everything left of it.
fn curve(middle: f32, trail: f32, height: f32, closed: bool) -> SvgPath {
    let (end, control) = (middle - trail, middle + trail);
    let toward = end + (control - end) * 2. / 3.;
    let path = SvgPath::builder().move_to(end, 0.).cubic_to(
        [toward, height / 3.],
        [toward, height * 2. / 3.],
        [end, height],
    );
    if closed {
        path.line_to(0., height).line_to(0., 0.).close().build()
    } else {
        path.build()
    }
}

impl RenderOnce for BeforeAfterSlider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let reduced = motion::reduced_motion(cx);
            let now = motion::now(cx);
            let (value, hint, disabled) = (self.value, self.hint, self.disabled);
            let start = value.unwrap_or(self.default_value).clamp(0., 100.);
            let state = window.use_keyed_state("state", cx, |_, cx| State {
                value: start,
                shown: start,
                glide: false,
                grab: None,
                scale: 1.,
                focus: cx.focus_handle(),
                divider: Divider::new(start, hint, now),
            });
            let view = in_view("view", HINT_AMOUNT, window, cx);
            let seen = view.seen(cx);
            let (current, at, bend, size, dragging, focus) = state.update(cx, |state, _| {
                let current = value.unwrap_or(state.value).clamp(0., 100.);
                state.divider.step(now, reduced);
                if disabled {
                    state.grab = None;
                }
                if reduced || disabled {
                    state.divider.withdraw_hint(now);
                } else if seen {
                    state.divider.hint(now);
                }
                if current != state.shown || reduced {
                    if reduced {
                        state.divider.jump(current, now);
                    } else if state.glide {
                        state.divider.glide(current, now);
                    } else {
                        state.divider.set(current, now);
                    }
                    state.shown = current;
                    state.glide = false;
                }
                if state.divider.moving() {
                    window.request_animation_frame();
                }
                (
                    current,
                    state.divider.at.get(),
                    state.divider.bend.get(),
                    state.scale,
                    state.grab.is_some(),
                    state.focus.clone(),
                )
            });
            let focus = self.focus.unwrap_or(focus);

            let on_change = self.on_change;
            let changing = state.clone();
            let commit = Rc::new(
                move |next: f32, smooth: bool, window: &mut Window, cx: &mut App| {
                    let next = clean(next);
                    let changed = changing.update(cx, |state, cx| {
                        let current = value.unwrap_or(state.value).clamp(0., 100.);
                        if next == current {
                            return false;
                        }
                        state.glide = smooth;
                        if value.is_none() {
                            state.value = next;
                        }
                        cx.notify();
                        true
                    });
                    if changed && let Some(on_change) = &on_change {
                        on_change(next, window, cx);
                    }
                },
            );

            let bounds = bounds_tracker("bounds", window, cx);
            let inside = pointer("inside", window, cx);
            // The handle can arrive under a pointer that rests, so this isn't left to its events.
            let hovered = inside.hovered
                && bounds
                    .get(cx)
                    .is_some_and(|bounds| over_handle(window.mouse_position(), bounds, at, size));
            // A press focuses it from code, and then browsers show the ring too.
            let ringed = focus.is_focused(window);
            let (scale, split) = match (reduced, dragging, hovered) {
                (true, ..) => (1., 0.),
                (_, true, _) => (1.08, 3.),
                (_, _, true) => (1.04, 1.5),
                _ => (1., 0.),
            };
            let scale = animated("scale", scale, SPRING_PRESS, window, cx);
            state.update(cx, |state, _| state.scale = scale);
            let split = animated("split", split, SPRING_PRESS, window, cx);
            let wider = if dragging && !reduced { 1.5 } else { 0. };
            let wider = animated("wider", wider, SPRING_PRESS, window, cx);

            // Reads the size as it paints, so it is right from the first frame.
            let along = move |size: gpui::Size<Pixels>, closed: bool| {
                let (width, height) = (f32::from(size.width), f32::from(size.height));
                curve(at / 100. * width, bend * BEND_MAX * height, height, closed)
            };
            let cut = drawing(move |bounds, window, _| {
                let shape = along(bounds.size, true);
                shape.fill(Placement::at(bounds.origin, 1.), gpui::black(), window);
            });
            let line = drawing(move |bounds, window, _| {
                let shape = along(bounds.size, false);
                let place = Placement::at(bounds.origin, 1.);
                let mut draw = |width: f32, color: Hsla| {
                    let mut stroke = Stroke::new(width);
                    stroke.cap = LineCap::Square;
                    shape.stroke(stroke, place, color, window);
                };
                draw(4. + wider, gpui::black().opacity(0.14));
                draw(2. + wider, gpui::white());
            });

            let chip = |label: SharedString| {
                div()
                    .rounded_full()
                    .bg(gpui::black().opacity(0.45))
                    .px(px(10.))
                    .py_1()
                    .type_xs()
                    .medium()
                    .text_color(gpui::white())
                    .child(text(label).nowrap())
            };
            let labels = self.show_labels.then(|| {
                [
                    (self.before_label, fade(at, 8., 22.), true),
                    (self.after_label, 1. - fade(at, 78., 92.), false),
                ]
                .map(|(label, opacity, left)| {
                    let corner = div().absolute().top_3();
                    let corner = if left {
                        corner.left_3()
                    } else {
                        corner.right_3()
                    };
                    corner.child(
                        effect(chip(label))
                            .rounded(px(12.))
                            .backdrop(Filter::Blur(8.))
                            .opacity(opacity),
                    )
                })
            });

            let chevron = |icon: Icon, shift: f32| {
                div()
                    .relative()
                    .left(px(shift))
                    .flex()
                    .child(icon.size_3p5().stroke_width(2.5))
            };
            let edge = if ringed {
                vec![
                    ring(2., gpui::black().opacity(0.2)),
                    ring(4., theme.ring),
                    ring(1., gpui::black().opacity(0.12)),
                ]
            } else {
                vec![ring(1., gpui::black().opacity(0.12))]
            };
            let mut handle = div()
                .id("handle")
                .relative()
                .size(px(HANDLE_RADIUS * 2.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(gpui::white())
                .text_color(rgb(0x171717))
                .role(gpui::Role::Slider)
                .aria_label(self.aria_label)
                .aria_orientation(gpui::Orientation::Horizontal)
                .aria_min_numeric_value(0.)
                .aria_max_numeric_value(100.)
                .aria_numeric_value(f64::from(current.round()))
                .aria_value((self.value_text)(current.round() as i32))
                .when(disabled, |this| this.aria(|node| node.set_disabled()))
                .track_focus(&focus.clone().tab_index(0).tab_stop(!disabled))
                .child(box_shadow(px(HANDLE_RADIUS), edge))
                .child(chevron(lucide::CHEVRON_LEFT, -split).mr(px(-4.)))
                .child(chevron(lucide::CHEVRON_RIGHT, split).ml(px(-4.)));
            if !disabled {
                let (keys, commit) = (state.clone(), commit.clone());
                handle = handle.on_key_down(move |event, window, cx| {
                    let Some(next) = key_target(event, value.unwrap_or(keys.read(cx).value)) else {
                        return;
                    };
                    cx.stop_propagation();
                    let now = motion::now(cx);
                    keys.update(cx, |state, cx| {
                        state.stop_hint(now);
                        cx.notify();
                    });
                    commit(next, true, window, cx);
                });
            }

            let mut frame = div()
                .id(id)
                .relative()
                .w_full()
                .aspect_ratio(1.5)
                .overflow_hidden()
                .rounded(px(16.))
                .bg(theme.muted)
                .child(bounds.probe())
                .child(view.probe())
                .child(div().cover().children(self.after))
                .child(effect(div().cover().children(self.before)).mask(cut.size_full()))
                .children(labels.into_iter().flatten())
                .child(line.cover())
                .child(
                    div()
                        .absolute()
                        .top(gpui::relative(0.5))
                        .left(gpui::relative(at / 100.))
                        .mt(px(-HANDLE_RADIUS))
                        .ml(px(-HANDLE_RADIUS))
                        .child(effect(handle).transform(Transform::new().scale(scale))),
                );
            frame.style().refine(&self.style);
            let radius = self.style.corner_radii.top_left;
            let radius = radius.map_or(px(16.), |radius| radius.to_pixels(window.rem_size()));
            let (moved, over) = (state.clone(), bounds.clone());
            let mut frame = inside.track(frame).on_mouse_move(move |event, _, cx| {
                let now = over
                    .get(cx)
                    .is_some_and(|bounds| over_handle(event.position, bounds, at, size));
                if now != hovered {
                    moved.update(cx, |_, cx| cx.notify());
                }
            });
            if !disabled {
                let state = state.clone();
                frame = frame.cursor(if dragging {
                    CursorStyle::ClosedHand
                } else {
                    CursorStyle::ResizeLeftRight
                });
                frame = draggable("drag", frame, window, cx, move |event, window, cx| {
                    let Some(bounds) = bounds.get(cx).filter(|b| b.size.width > px(0.)) else {
                        return;
                    };
                    let width = f32::from(bounds.size.width);
                    let x = f32::from(event.position.x - bounds.origin.x);
                    match event.phase {
                        DragPhase::Start => {
                            let now = motion::now(cx);
                            let grabbed = state.update(cx, |state, cx| {
                                state.stop_hint(now);
                                let away = x - state.divider.at.get() / 100. * width;
                                let grabbed = away.abs() <= HANDLE_RADIUS;
                                state.grab = Some(if grabbed { away } else { 0. });
                                cx.notify();
                                grabbed
                            });
                            window.focus(&focus, cx);
                            window.prevent_default();
                            if !grabbed {
                                commit(x / width * 100., true, window, cx);
                            }
                        }
                        DragPhase::Move => {
                            if let Some(grab) = state.read(cx).grab {
                                commit((x - grab) / width * 100., false, window, cx);
                            }
                        }
                        DragPhase::End => state.update(cx, |state, cx| {
                            state.grab = None;
                            cx.notify();
                        }),
                    }
                });
            }
            effect(frame)
                .rounded(radius)
                .clip()
                .opacity(if disabled { 0.6 } else { 1. })
        })
    }
}
