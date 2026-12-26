//! Task check.

use crate::{
    interaction::focus_visible,
    prelude::*,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{Bounds, ClickEvent, ContentMask, CursorStyle, FocusHandle, KeyboardButton, Role};

type OnChange = Box<dyn Fn(&bool, &mut Window, &mut App)>;

const CHECK: &str = "M6 12.5l4 4L18 8";
// Checking runs as one beat: the fill pops in from the center, the mark springs in as it draws, a
// ring ripples out, then the pen strikes across the text. Unchecking mirrors it faster.
const FILL_IN: Transition = Transition::spring(520., 14., 0.6);
const FILL_OUT: Transition = Transition::tween(0.14, Ease::OUT).delay(0.08);
const MARK_SPRING: Transition = Transition::spring(600., 13., 0.5).delay(0.06);
const MARK_IN: Transition = Transition::tween(0.22, Ease::OUT).delay(0.06);
const MARK_OUT: Transition = Transition::tween(0.12, Ease::OUT).delay(0.04);
const RIPPLE: Transition = Transition::tween(0.45, Ease::OUT);
const STRIKE_IN: Transition = Transition::tween(0.3, Ease::OUT).delay(0.16);
const STRIKE_OUT: Transition = Transition::tween(0.16, Ease::OUT);
/// Once drawn, the wavy stroke settles straight.
const STRAIGHTEN: Transition = Transition::spring(260., 11., 0.6).delay(0.42);
/// The text gives a small nudge as the strike passes through it.
const NUDGE: Transition = Transition::tween(0.36, Ease::LINEAR).delay(0.2);

/// A to-do row. Checking it fills the round box, then strikes a pen stroke through the text.
///
/// It keeps its own state, starting from [`default_checked`](Self::default_checked). Pass
/// [`checked`](Self::checked) to keep the state yourself.
///
/// ```
/// # use beui::{task_check::TaskCheck, prelude::*};
/// TaskCheck::new("release")
///     .label("Ship the update")
///     .on_change(|done, _, _| println!("done: {done}"));
/// ```
#[derive(IntoElement)]
pub struct TaskCheck {
    id: ElementId,
    checked: Option<bool>,
    default_checked: bool,
    disabled: bool,
    sound: bool,
    aria_label: Option<SharedString>,
    focus: Option<FocusHandle>,
    children: Vec<AnyElement>,
    on_change: Option<OnChange>,
    style: StyleRefinement,
}

impl TaskCheck {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            checked: None,
            default_checked: false,
            disabled: false,
            sound: false,
            aria_label: None,
            focus: None,
            children: Vec::new(),
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Whether the task is done, for controlled use: it then only changes when you pass another
    /// value.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Whether the task starts done when it keeps its own state.
    pub fn default_checked(mut self, checked: bool) -> Self {
        self.default_checked = checked;
        self
    }

    /// Called with the new state when it is toggled, controlled or not.
    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Box::new(handler));
        self
    }

    /// The task, cut to one line. It also names the checkbox for assistive technology.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        let label = label.into();
        self.aria_label.get_or_insert_with(|| label.clone());
        self.child(text(label).truncate())
    }

    /// Names a row that has no [`label`](Self::label). "Task" by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Plays a check on done and a light tap on undo.
    pub fn sound(mut self) -> Self {
        self.sound = true;
        self
    }

    /// Uses your focus handle, to focus the row from code.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }
}

impl ParentElement for TaskCheck {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for TaskCheck {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for TaskCheck {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let own = window.use_keyed_state("checked", cx, |_, _| self.default_checked);
            let checked = self.checked.unwrap_or(*own.read(cx));

            let focus = self.focus.unwrap_or_else(|| {
                let own = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
                own.read(cx).clone()
            });
            let focus_visible = focus_visible("focus-visible", &focus, window, cx);

            // The whole row presses the box.
            let press = pointer("press", window, cx);
            let pressed = press.pressed && !self.disabled && !reduce;
            let scale = if pressed { 0.9 } else { 1. };
            let scale = animated("scale", scale, motion::SPRING_PRESS, window, cx);
            let (border, color) = if checked {
                (theme.primary, theme.muted_foreground)
            } else {
                (alpha(theme.muted_foreground, 0.5), theme.foreground)
            };
            let fade = Transition::css(0.2, Ease::TAILWIND);
            let border = animated("border", border, fade, window, cx);
            // The text dims as the strike lands, and brightens at once on undo.
            let dim = fade.delay(if checked && !reduce { 0.16 } else { 0. });
            let color = animated("color", color, dim, window, cx);

            // Counts checks by the user, so that each one plays the ripple again.
            let ripples = window.use_keyed_state("ripples", cx, |_, _| 0usize);
            let ripple = Some(*ripples.read(cx))
                .filter(|&count| count > 0 && !reduce)
                .map(|count| animated_from(("ripple", count), 0., 1., RIPPLE, window, cx))
                .filter(|&t| t < 1.)
                .map(|t| {
                    let circle = div().cover().rounded_full();
                    effect(circle.border_2().border_color(theme.primary))
                        .transform(crate::Transform::new().scale(1. + t))
                        .opacity(0.5 * (1. - t))
                });
            let square = div()
                .relative()
                .flex_none()
                .size_5()
                .when(focus_visible, |this| {
                    let rings = [ring(2., theme.background), ring(4., theme.ring)];
                    this.child(box_shadow(px(10.), rings))
                })
                // A border of the box itself would be painted over the fill.
                .child(
                    div()
                        .cover()
                        .rounded_full()
                        .border_2()
                        .border_color(border),
                )
                .children(ripple)
                .children(fill(checked, window, cx))
                .children(mark(checked, window, cx));

            let nudge = if checked && !reduce {
                NUDGE
            } else {
                Transition::NONE
            };
            let nudge = animated("nudge", f32::from(u8::from(checked)), nudge, window, cx);
            let nudge = motion::keyframes(&[0., 2., 0.], &[0., 0.4, 1.], Ease::OUT, nudge);
            let words = (!self.children.is_empty()).then(|| {
                let words = div()
                    .relative()
                    .min_w_0()
                    .overflow_hidden()
                    .text_color(color)
                    .children(self.children)
                    .children(strike(checked, color, window, cx));
                effect(words).transform(crate::Transform::new().translate(nudge, 0.))
            });

            let mut root = press
                .track(div().id(id))
                .flex()
                .items_center()
                .gap_3()
                .max_w_full()
                .min_w_0()
                .type_sm()
                .role(Role::CheckBox)
                .aria_toggled(gpui::Toggled::from(checked))
                .aria_label(self.aria_label.unwrap_or_else(|| "Task".into()))
                .child(effect(square).transform(crate::Transform::new().scale(scale)))
                .children(words);
            root.style().refine(&self.style);
            if self.disabled {
                return effect(root.cursor(CursorStyle::OperationNotAllowed)).opacity(0.6);
            }
            effect(
                root.track_focus(&focus.tab_index(0).tab_stop(true))
                    .cursor(CursorStyle::PointingHand)
                    .on_click(move |event, window, cx| {
                        // As in a native checkbox, only Space toggles.
                        if matches!(event, ClickEvent::Keyboard(key) if key.button == KeyboardButton::Enter)
                        {
                            return;
                        }
                        let next = !checked;
                        if self.sound {
                            if next {
                                crate::sounds::CHECK.play(cx);
                            } else {
                                crate::sounds::TAP.play(cx);
                            }
                        }
                        if next {
                            ripples.update(cx, |count, cx| {
                                *count += 1;
                                cx.notify();
                            });
                        }
                        if self.checked.is_none() {
                            own.write(cx, next);
                        }
                        if let Some(on_change) = &self.on_change {
                            on_change(&next, window, cx);
                        }
                    }),
            )
        })
    }
}

/// The disc that pops in from the center, over the box's border.
fn fill(checked: bool, window: &mut Window, cx: &mut App) -> Option<crate::Effect> {
    let color = cx.theme().primary;
    let shown = f32::from(u8::from(checked));
    let (scale, grow, fade) = if motion::reduced_motion(cx) {
        (1., Transition::NONE, Transition::tween(0.2, Ease::OUT))
    } else if checked {
        (1., FILL_IN, Transition::tween(0.08, Ease::CSS_OUT))
    } else {
        (0., FILL_OUT, FILL_OUT)
    };
    let scale = animated("fill", scale, grow, window, cx);
    let opacity = animated("fill-opacity", shown, fade, window, cx);
    (opacity > 0.).then(|| {
        effect(div().cover().rounded_full().bg(color))
            .transform(crate::Transform::new().scale(scale))
            .opacity(opacity)
    })
}

fn mark(checked: bool, window: &mut Window, cx: &mut App) -> Option<crate::Effect> {
    let color = cx.theme().primary_foreground;
    let reduce = motion::reduced_motion(cx);
    let shown = f32::from(u8::from(checked));
    let draw = if checked { MARK_IN } else { MARK_OUT };
    let spring = if checked && !reduce {
        MARK_SPRING
    } else {
        MARK_OUT
    };
    let scale = if reduce || checked { 1. } else { 0.4 };
    let scale = animated("mark", scale, spring, window, cx);
    let opacity = animated("mark-opacity", shown, draw, window, cx);
    let drawn = if reduce { 1. } else { opacity };
    (opacity > 0.).then(|| {
        let mark = drawing(move |bounds, window, _| {
            SvgPath::parse(CHECK).stroke(
                Stroke::round(3.).trim(0., drawn),
                Placement::fit(bounds, 24., 24.),
                color,
                window,
            );
        });
        effect(mark.absolute().inset(px(3.)))
            .transform(crate::Transform::new().scale(scale))
            .opacity(opacity)
    })
}

/// The pen stroke: it wipes in wavy from the left, then settles straight.
fn strike(
    checked: bool,
    color: Hsla,
    window: &mut Window,
    cx: &mut App,
) -> Option<impl IntoElement + use<>> {
    let reduce = motion::reduced_motion(cx);
    let shown = f32::from(u8::from(checked));
    let there = f32::from(u8::from(checked || reduce));
    let (wipe, fade, straighten) = if reduce {
        let fade = Transition::tween(0.2, Ease::OUT);
        (fade, fade, Transition::NONE)
    } else if checked {
        let fade = Transition::tween(0.05, Ease::OUT).delay(0.16);
        (STRIKE_IN, fade, STRAIGHTEN)
    } else {
        // Back to wavy only once it has fully retracted.
        let fade = Transition::tween(0.04, Ease::OUT).delay(0.12);
        (STRIKE_OUT, fade, Transition::NONE.delay(0.2))
    };
    let wiped = animated("wipe", there, wipe, window, cx);
    let opacity = animated("strike-opacity", shown, fade, window, cx);
    let straight = animated("straight", there, straighten, window, cx);
    (opacity > 0.).then(|| {
        drawing(move |bounds, window, _| {
            let width = bounds.size.width;
            // Only the wipe clips: the round ends reach past the text, which cuts them itself.
            let reach = size(width * wiped + px(2.), bounds.size.height + px(4.));
            let mask = ContentMask {
                bounds: Bounds::new(bounds.origin - point(px(2.), px(2.)), reach),
            };
            window.with_content_mask(Some(mask), |window| {
                pen(width.into(), 1. - straight).stroke(
                    Stroke {
                        cap: gpui::LineCap::Round,
                        ..Stroke::new(1.25)
                    },
                    Placement::at(bounds.origin, 1.),
                    alpha(color, opacity),
                    window,
                );
            });
        })
        .absolute()
        .left_0()
        .right_0()
        .top(gpui::relative(0.5))
        .mt(px(-2.5))
        .h_1p5()
    })
}

/// beUI's `M0 3C8 0.6 17 5.4 25 3S42 0.6 50 3S67 5.4 75 3S92 0.6 100 3` stretched to `width`,
/// with its waves scaled by `wave`.
fn pen(width: f32, wave: f32) -> SvgPath {
    let at = |x: f32, y: f32| [x * width / 100., 3. + y * 2.4 * wave];
    SvgPath::builder()
        .move_to(0., 3.)
        .cubic_to(at(8., -1.), at(17., 1.), at(25., 0.))
        .cubic_to(at(33., -1.), at(42., -1.), at(50., 0.))
        .cubic_to(at(58., 1.), at(67., 1.), at(75., 0.))
        .cubic_to(at(83., -1.), at(92., -1.), at(100., 0.))
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pen_draws_beuis_paths() {
        let wavy = SvgPath::parse("M0 3C8 0.6 17 5.4 25 3S42 0.6 50 3S67 5.4 75 3S92 0.6 100 3");
        let flat = SvgPath::parse("M0 3C8 3 17 3 25 3S42 3 50 3S67 3 75 3S92 3 100 3");
        for (path, wave) in [(wavy, 1.), (flat, 0.)] {
            for i in 0..=10 {
                let at = i as f32 / 10.;
                let (ours, theirs) = (pen(100., wave).point_at(at), path.point_at(at));
                let (Some((a, _)), Some((b, _))) = (ours, theirs) else {
                    panic!("no point at {at}");
                };
                assert!((a[0] - b[0]).hypot(a[1] - b[1]) < 1e-3, "{a:?} {b:?}");
            }
        }
    }
}
