//! Password field that can show its text.

mod eye;
mod run;

use crate::{
    Transform,
    field::{Field, OnText, Watched, field},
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
/// It keeps the text itself. To read or change it at any time, create a [`Field`] and pass it to
/// [`field`](Self::field). Whether the text shows it keeps to itself too, unless
/// [`visible`](Self::visible) is given. It is as wide as its parent.
///
/// ```
/// # use beui::{password_reveal::PasswordReveal, prelude::*};
/// PasswordReveal::new("password")
///     .placeholder("Password")
///     .on_change(|password, _, _| println!("{} letters", password.len()));
/// ```
#[derive(IntoElement)]
pub struct PasswordReveal {
    id: ElementId,
    text: Watched,
    placeholder: Option<SharedString>,
    aria_label: Option<SharedString>,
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
    /// Names the field for assistive technology, unless [`PasswordReveal::aria_label`] does.
    /// "Password" by default.
    pub password: SharedString,
    /// Tooltip of the eye while the text is hidden, and its name for assistive technology in either
    /// state. "Show password" by default.
    pub show: SharedString,
    /// Tooltip of the eye while the text shows. "Hide password" by default.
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
    /// An empty field with its text hidden. `id` is unique among its siblings, and the text and
    /// whether it shows are kept under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            text: Watched::default(),
            placeholder: None,
            aria_label: None,
            visible: None,
            default_visible: false,
            on_visible_change: None,
            disabled: false,
            labels: PasswordRevealLabels::default(),
            sound: false,
            style: StyleRefinement::default(),
        }
    }

    /// Shows and edits this field instead of one of its own.
    pub fn field(mut self, field: &Entity<Field>) -> Self {
        self.text.field = Some(field.clone());
        self
    }

    /// The text, for controlled use: it changes only when this does.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.text.value = Some(value.into());
        self
    }

    /// The text to start with when it isn't controlled. A [`field`](Self::field) has its own.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.text.default_value = value.into();
        self
    }

    /// Called with the new text on every edit.
    pub fn on_change(mut self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        let handler: OnText = Rc::new(handler);
        self.text.on_change = Some(handler);
        self
    }

    /// Shown while there is no text.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Names the field for assistive technology. "Password" by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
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

    /// Fades it, and takes no text, no focus and no press on the eye.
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
    pub fn sound(mut self, sound: bool) -> Self {
        self.sound = sound;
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
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let still = motion::reduced_motion(cx);
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let password = std::mem::take(&mut self.text).field(window, cx);
            let start = self.visible.unwrap_or(self.default_visible);
            let state = window.use_keyed_state("state", cx, |_, _| State {
                own: start,
                seen: start,
                runs: 0,
                run: None,
            });
            let visible = self.visible.unwrap_or(state.read(cx).own);
            password.update(cx, |field, cx| {
                if let Some(placeholder) = self.placeholder.take() {
                    field.set_placeholder(placeholder, cx);
                }
                field.set_disabled(self.disabled, cx);
                field.set_masked(!visible, cx);
            });
            let bounds = bounds_tracker("bounds", window, cx);
            let text = SharedString::from(password.read(cx).text().to_string());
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

            let focus = password.focus_handle(cx);
            let focused = focus.is_focused(window);
            let color = if layer.is_some() {
                gpui::transparent_black()
            } else {
                theme.foreground
            };
            let name = self.aria_label.take();
            let name = name.unwrap_or_else(|| self.labels.password.clone());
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
                .child(field(&password).aria_label(name))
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

            let eye = self.eye(visible, &password, state, window, cx);
            let mut root = div()
                .id(id)
                .relative()
                .w_full()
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
        password: &Entity<Field>,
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
        let icon = eye::eye(visible, password, window, cx);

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
            .aria_disabled(self.disabled)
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

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Modifiers, Render, TestAppContext, VisualTestContext};
    use std::{cell::Cell, time::Duration};

    struct Form {
        password: Entity<Field>,
        visible: Option<bool>,
        asked: Rc<Cell<Option<bool>>>,
    }

    impl Render for Form {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let asked = self.asked.clone();
            let mut password = PasswordReveal::new("password")
                .field(&self.password)
                .on_visible_change(move |visible, _, _| asked.set(Some(visible)));
            password.visible = self.visible;
            div().w(px(256.)).child(password)
        }
    }

    fn open<'a>(
        text: &str,
        visible: Option<bool>,
        cx: &'a mut TestAppContext,
    ) -> (Entity<Form>, &'a mut VisualTestContext) {
        cx.update(crate::init);
        let text = text.to_string();
        let (form, cx) = cx.add_window_view(|window, cx| Form {
            password: cx.new(|cx| Field::new(window, cx).with_text(text)),
            visible,
            asked: Rc::default(),
        });
        pass(100, cx);
        (form, cx)
    }

    /// Runs the clock for `ms`, a frame at a time. Returns whether it still moves.
    fn pass(ms: u64, cx: &mut VisualTestContext) -> bool {
        let mut callbacks = 0;
        for _ in 0..ms.div_ceil(16) {
            cx.executor().advance_clock(Duration::from_millis(16));
            callbacks = cx.update(|window, cx| window.simulate_next_frame(cx));
            cx.run_until_parked();
        }
        callbacks > 0
    }

    /// Presses the eye. Returns the state it asked for.
    fn press(form: &Entity<Form>, cx: &mut VisualTestContext) -> Option<bool> {
        cx.simulate_click(point(px(238.), px(18.)), Modifiers::default());
        form.read_with(cx, |form, _| form.asked.take())
    }

    #[gpui::test]
    fn keeps_its_own_state_unless_told(cx: &mut TestAppContext) {
        let (form, cx) = open("secret", None, cx);
        assert_eq!(press(&form, cx), Some(true));
        assert_eq!(press(&form, cx), Some(false));
        form.update(cx, |form, cx| {
            form.visible = Some(true);
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(press(&form, cx), Some(false));
        assert_eq!(press(&form, cx), Some(false));
    }

    #[gpui::test]
    fn keeps_its_own_text_unless_given_a_field(cx: &mut TestAppContext) {
        struct Page(Rc<Cell<usize>>);
        impl Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                let letters = self.0.clone();
                PasswordReveal::new("password")
                    .default_value("abc")
                    .on_change(move |text, _, _| letters.set(text.len()))
            }
        }
        cx.update(crate::init);
        let letters = Rc::new(Cell::new(0));
        let (_, cx) = cx.add_window_view(|_, _| Page(letters.clone()));
        cx.simulate_click(point(px(60.), px(18.)), Modifiers::default());
        cx.simulate_input("d");
        assert_eq!(letters.get(), 4);
    }

    #[gpui::test]
    fn rests_after_an_edit_and_quick_presses(cx: &mut TestAppContext) {
        for text in ["", "secret", &"long ".repeat(400), "naïve"] {
            let (form, cx) = open(text, None, cx);
            for _ in 0..5 {
                press(&form, cx);
                pass(48, cx);
            }
            let password = form.read_with(cx, |form, _| form.password.clone());
            password.update(cx, |field, cx| field.insert("x", cx));
            assert!(!pass(3000, cx), "{} letters", text.len());
        }
    }
}
