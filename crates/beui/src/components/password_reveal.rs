//! Password field that can show its text.

mod eye;
mod run;

use crate::{
    Transform,
    field::{Field, field},
    interaction::focus_visible,
    motion::SPRING_PRESS,
    prelude::*,
    tooltip::Tooltip,
};
use gpui::{CursorStyle, Entity, Focusable as _, MouseButton, Role};
use run::Run;
use std::rc::Rc;

type OnVisibleChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// A password field with an eye that shows and hides the text. Each dot bursts and its letter
/// bounces in from left to right, and hiding squashes the letters back into dots. The eye follows
/// the pointer and glances at the caret while it is open.
///
/// The [`Field`] holds the password. Whether that shows it keeps to itself unless
/// [`visible`](Self::visible) is given. It is as wide as its parent.
///
/// ```
/// # use beui::{field::Field, password_reveal::PasswordReveal, prelude::*};
/// # use gpui::Context;
/// # fn new(window: &mut Window, cx: &mut Context<()>) {
/// let password = cx.new(|cx| Field::new(window, cx).placeholder("Password").masked());
/// # }
/// # fn render(password: gpui::Entity<Field>) {
/// PasswordReveal::new(&password);
/// # }
/// ```
#[derive(IntoElement)]
pub struct PasswordReveal {
    field: Entity<Field>,
    visible: Option<bool>,
    default_visible: bool,
    on_visible_change: Option<OnVisibleChange>,
    disabled: bool,
    labels: PasswordRevealLabels,
    sound: bool,
    style: StyleRefinement,
}

/// The words of a [`PasswordReveal`].
#[derive(Clone, Debug, PartialEq)]
pub struct PasswordRevealLabels {
    /// Names the field for assistive technology.
    pub password: SharedString,
    pub show: SharedString,
    pub hide: SharedString,
}

impl Default for PasswordRevealLabels {
    fn default() -> Self {
        Self {
            password: "Password".into(),
            show: "Show password".into(),
            hide: "Hide password".into(),
        }
    }
}

impl PasswordReveal {
    pub fn new(field: &Entity<Field>) -> Self {
        Self {
            field: field.clone(),
            visible: None,
            default_visible: false,
            on_visible_change: None,
            disabled: false,
            labels: PasswordRevealLabels::default(),
            sound: false,
            style: StyleRefinement::default(),
        }
    }

    /// Whether the text shows, when the caller keeps that.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = Some(visible);
        self
    }

    /// Whether the text shows at first, when it keeps its own state.
    pub fn default_visible(mut self, visible: bool) -> Self {
        self.default_visible = visible;
        self
    }

    /// Called with the new state on each press of the eye.
    pub fn on_visible_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_visible_change = Some(Rc::new(handler));
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Its words, for translation.
    pub fn labels(mut self, labels: PasswordRevealLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Plays a glassy reveal on show and a light tap on hide.
    pub fn sound(mut self) -> Self {
        self.sound = true;
        self
    }
}

impl Styled for PasswordReveal {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What is beside the text: its border and padding, and on the right the eye.
const LEFT: f32 = 14.;
const RIGHT: f32 = 40.;

struct State {
    /// Its own state, when the caller doesn't keep it.
    own: bool,
    /// What it was in the last frame.
    seen: bool,
    runs: usize,
    run: Option<Run>,
}

impl RenderOnce for PasswordReveal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let still = motion::reduced_motion(cx);
        let id = ElementId::from(("password", self.field.entity_id()));
        window.with_id(id.clone(), |window| {
            let start = self.visible.unwrap_or(self.default_visible);
            let state = window.use_keyed_state("state", cx, |_, _| State {
                own: start,
                seen: start,
                runs: 0,
                run: None,
            });
            let visible = self.visible.unwrap_or(state.read(cx).own);
            self.field.update(cx, |field, cx| {
                field.set_disabled(self.disabled, cx);
                field.set_masked(!visible, cx);
            });
            let bounds = bounds_tracker("bounds", window, cx);
            let text = SharedString::from(self.field.read(cx).text().to_string());
            let turned = state.update(cx, |state, _| {
                std::mem::replace(&mut state.seen, visible) != visible
            });
            if turned {
                let room = bounds.get(cx).map_or(0., |b| f32::from(b.size.width));
                let run = (!still)
                    .then(|| Run::new(&text, visible, room - LEFT - RIGHT, window))
                    .flatten();
                state.update(cx, |state, _| {
                    state.runs += 1;
                    state.run = run;
                });
            }
            // An edit ends the run at once.
            let run = state.update(cx, |state, _| {
                state.run.take_if(|run| run.text != text);
                state.run.clone().map(|run| (state.runs, run))
            });
            let layer = run.and_then(|(nth, run)| {
                window.with_id(("run", nth), |window| run.layer(window, cx))
            });
            if layer.is_none() {
                state.update(cx, |state, _| state.run = None);
            }

            let focus = self.field.focus_handle(cx);
            let focused = focus.is_focused(window);
            let color = if layer.is_some() {
                gpui::transparent_black()
            } else {
                theme.foreground
            };
            let input = div()
                .relative()
                .h_9()
                .flex()
                .items_center()
                .rounded_full()
                .border_1()
                .border_color(theme.border)
                .bg(theme.background)
                .pl(px(LEFT))
                .pr(px(RIGHT))
                .type_sm()
                // The placeholder isn't a password.
                .when(!text.is_empty(), |this| this.mono())
                .text_color(color)
                .child(bounds.probe())
                .when(focused, |this| {
                    let rings = [ring(2., theme.background), ring(4., theme.ring)];
                    this.child(box_shadow(px(18.), rings).border(1.))
                })
                .child(field(&self.field))
                .children(layer);
            let input = if self.disabled {
                input.cursor(CursorStyle::OperationNotAllowed)
            } else {
                // The field itself is only as high as its line.
                input.cursor(CursorStyle::IBeam).on_mouse_down(
                    MouseButton::Left,
                    move |event, window, cx| {
                        let eye = bounds.get(cx).map(|b| b.right() - px(RIGHT));
                        let beside = eye.is_some_and(|eye| event.position.x >= eye);
                        if !beside && !focus.is_focused(window) {
                            window.focus(&focus, cx);
                        }
                    },
                )
            };

            let eye = self.eye(visible, state, window, cx);
            let mut root = div()
                .id(id)
                .relative()
                .w_full()
                .role(Role::Group)
                .aria_label(self.labels.password)
                .child(effect(input).opacity(if self.disabled { 0.5 } else { 1. }))
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .right_1()
                        .flex()
                        .items_center()
                        .child(eye),
                );
            root.style().refine(&self.style);
            root
        })
    }
}

impl PasswordReveal {
    fn eye(
        &self,
        visible: bool,
        state: Entity<State>,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let still = motion::reduced_motion(cx);
        let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
        let focus = focus.read(cx).clone();
        let pointer = pointer("pointer", window, cx);
        let (background, color) = if pointer.hovered && !self.disabled {
            (alpha(theme.muted, 0.6), theme.foreground)
        } else {
            (gpui::transparent_black(), theme.muted_foreground)
        };
        let fade = Transition::css(0.2, Ease::TAILWIND);
        let background = animated("background", background, fade, window, cx);
        let color = animated("color", color, fade, window, cx);
        let pressed = pointer.pressed && !self.disabled && !still;
        let scale = if pressed { 0.88 } else { 1. };
        let scale = animated("scale", scale, SPRING_PRESS, window, cx);
        let ringed = focus_visible("ringed", &focus, window, cx);
        let icon = eye::eye(visible, &self.field, window, cx);

        let mut button = div()
            .id("button")
            .relative()
            .flex()
            .flex_none()
            .size_7()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(background)
            .text_color(color)
            .role(Role::Button)
            .aria_label(self.labels.show.clone())
            .aria_toggled(visible.into())
            .when(ringed, |this| {
                let rings = [ring(2., theme.background), ring(4., theme.ring)];
                this.child(box_shadow(px(14.), rings))
            })
            .child(icon);
        if !self.disabled {
            let (sound, controlled) = (self.sound, self.visible.is_some());
            let on_visible_change = self.on_visible_change.clone();
            button = pointer
                .track(button)
                .track_focus(&focus.tab_stop(true))
                .cursor(CursorStyle::PointingHand)
                .on_click(move |_, window, cx| {
                    let next = !visible;
                    if sound && next {
                        crate::sounds::REVEAL.play(cx);
                    } else if sound {
                        crate::sounds::TAP.play(cx);
                    }
                    if !controlled {
                        state.update(cx, |state, cx| {
                            state.own = next;
                            cx.notify();
                        });
                    }
                    if let Some(on_visible_change) = &on_visible_change {
                        on_visible_change(next, window, cx);
                    }
                });
        }
        let button = effect(button)
            .transform(Transform::new().scale(scale))
            .opacity(if self.disabled { 0.5 } else { 1. });
        let label = if visible {
            self.labels.hide.clone()
        } else {
            self.labels.show.clone()
        };
        Tooltip::new("tooltip").label(label).child(button)
    }
}
