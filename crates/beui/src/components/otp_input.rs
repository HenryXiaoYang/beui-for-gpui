//! OTP Input.

mod code;

use crate::{
    Transform,
    field::{Field, FieldEvent, field},
    motion::presence_list,
    palette,
    prelude::*,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use code::{Code, slot_at};
use gpui::{
    Context, Entity, EntityInputHandler as _, KeyDownEvent, MouseButton, MouseDownEvent, Role,
    Subscription,
    accesskit::{Invalid, Live},
};
use std::{rc::Rc, time::Duration};

/// What the caller found out about the code.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OtpStatus {
    /// Nothing yet, as while the user types. Shows the hint.
    #[default]
    Idle,
    /// Turns the slots red, and shakes them as it sets in.
    Error,
    /// Turns the slots green and draws a check after them.
    Success,
}

/// What an [`OtpInput`] says to assistive technology. Words in braces are filled in.
#[derive(Clone, Debug, PartialEq)]
pub struct OtpInputLabels {
    /// Names the input unless it has a [`label`](OtpInput::label). "One-time passcode" by default.
    pub label: SharedString,
    /// How far the code is, for `{progress}` in other texts and after pasting. "{entered} of
    /// {total} digits entered." by default.
    pub progress: SharedString,
    /// Said after a digit is typed. "{digit}. {progress}" by default.
    pub entered: SharedString,
    /// Said for `{digit}` when the digits are masked. "Digit" by default.
    pub masked_digit: SharedString,
    /// Said after a digit is deleted. "Deleted. {progress}" by default.
    pub deleted: SharedString,
    /// Said after the arrow keys move to another slot. "{slot}, digit {position} of {total}." by
    /// default.
    pub position: SharedString,
    /// Said for `{slot}` when it is filled and the digits are masked. "Filled" by default.
    pub filled: SharedString,
    /// Said for `{slot}` when it has no digit. "Empty" by default.
    pub empty: SharedString,
    /// Names the check that shows on success. "Verified" by default.
    pub verified: SharedString,
}

impl Default for OtpInputLabels {
    fn default() -> Self {
        Self {
            label: "One-time passcode".into(),
            progress: "{entered} of {total} digits entered.".into(),
            entered: "{digit}. {progress}".into(),
            masked_digit: "Digit".into(),
            deleted: "Deleted. {progress}".into(),
            position: "{slot}, digit {position} of {total}.".into(),
            filled: "Filled".into(),
            empty: "Empty".into(),
            verified: "Verified".into(),
        }
    }
}

type OnCode = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// A row of slots for a one-time code, which takes typing, a pasted code and arrow keys as one
/// input.
///
/// ```
/// # use beui::{otp_input::{OtpInput, OtpStatus}, prelude::*};
/// OtpInput::new("code")
///     .label("Verification code")
///     .hint("We sent it to your phone.")
///     .status(OtpStatus::Idle)
///     .on_complete(|code, _, _| println!("check {code}"));
/// ```
#[derive(IntoElement)]
pub struct OtpInput {
    id: ElementId,
    length: usize,
    value: Option<SharedString>,
    default_value: SharedString,
    on_change: Option<OnCode>,
    on_complete: Option<OnCode>,
    label: Option<SharedString>,
    hint: Option<SharedString>,
    success_message: Option<SharedString>,
    error_message: Option<SharedString>,
    status: OtpStatus,
    mask: bool,
    disabled: bool,
    auto_focus: bool,
    labels: OtpInputLabels,
    style: StyleRefinement,
}

impl OtpInput {
    /// Six empty slots. `id` is unique among its siblings, and the digits are kept under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            length: 6,
            value: None,
            default_value: SharedString::default(),
            on_change: None,
            on_complete: None,
            label: None,
            hint: None,
            success_message: None,
            error_message: None,
            status: OtpStatus::Idle,
            mask: false,
            disabled: false,
            auto_focus: false,
            labels: OtpInputLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// How many slots there are. 6 by default.
    pub fn length(mut self, length: usize) -> Self {
        self.length = length;
        self
    }

    /// The digits, for keeping them yourself. Pair it with [`on_change`](Self::on_change).
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// The digits at first.
    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = value.into();
        self
    }

    /// Called with the digits after every edit, also one that leaves them the same. Empty slots
    /// between digits are left out.
    pub fn on_change(mut self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Called with the code when the user fills the last empty slot, after
    /// [`on_change`](Self::on_change). A [`value`](Self::value) from the app doesn't call it.
    pub fn on_complete(mut self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_complete = Some(Rc::new(handler));
        self
    }

    /// Text above the slots, which also names the input for assistive technology. A press on it
    /// focuses the input.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Text below the slots while idle.
    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Text below the slots on success.
    pub fn success_message(mut self, message: impl Into<SharedString>) -> Self {
        self.success_message = Some(message.into());
        self
    }

    /// Text below the slots on an error.
    pub fn error_message(mut self, message: impl Into<SharedString>) -> Self {
        self.error_message = Some(message.into());
        self
    }

    /// What the app found out about the code: it colors the slots and picks the text below them.
    /// [`OtpStatus::Idle`] by default.
    pub fn status(mut self, status: OtpStatus) -> Self {
        self.status = status;
        self
    }

    /// Shows dots instead of the digits.
    pub fn mask(mut self, mask: bool) -> Self {
        self.mask = mask;
        self
    }

    /// Fades the slots, and takes no digits and no focus.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Takes the focus when it first shows.
    pub fn auto_focus(mut self, auto_focus: bool) -> Self {
        self.auto_focus = auto_focus;
        self
    }

    /// Replaces what it says to assistive technology.
    pub fn labels(mut self, labels: OtpInputLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl Styled for OtpInput {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What the input needs between frames, with the caller's latest settings.
struct State {
    code: Code,
    /// Takes the keyboard, input methods and autofill. It stays empty: the slots hold the digits.
    field: Entity<Field>,
    value: Option<SharedString>,
    status: OtpStatus,
    /// How many times an error has set in.
    errors: usize,
    announcement: String,
    on_change: Option<OnCode>,
    on_complete: Option<OnCode>,
    mask: bool,
    disabled: bool,
    labels: OtpInputLabels,
    _subscription: Subscription,
}

impl State {
    fn new(input: &OtpInput, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| Field::new(window, cx).accepts(|c| code::digit(c).is_some()));
        if input.auto_focus && !input.disabled {
            let field = field.downgrade();
            window.defer(cx, move |window, cx| {
                if let Some(field) = field.upgrade() {
                    let focus = gpui::Focusable::focus_handle(field.read(cx), cx);
                    focus.focus(window, cx);
                }
            });
        }
        let subscription = cx.subscribe_in(&field, window, |this, field, event, window, cx| {
            if *event != FieldEvent::Change {
                return;
            }
            // An input method may still change its mind, and says so again when it is done.
            if field.update(cx, |field, cx| {
                field.marked_text_range(window, cx).is_some()
            }) {
                return;
            }
            let text = field.read(cx).text().to_string();
            field.update(cx, |field, cx| field.set_text("", cx));
            match text.chars().count() {
                0 => {}
                1 => this.insert(&text, window, cx),
                // Only autofill brings a whole code this way, as pasting has its own.
                count => this.edit(window, cx, |code| {
                    code.fill(&text);
                    code.go_to(count);
                }),
            }
        });
        let seed = input.value.as_ref().unwrap_or(&input.default_value);
        Self {
            code: Code::new(seed, input.length),
            field,
            value: input.value.clone(),
            status: OtpStatus::Idle,
            errors: 0,
            announcement: String::new(),
            on_change: None,
            on_complete: None,
            mask: input.mask,
            disabled: input.disabled,
            labels: input.labels.clone(),
            _subscription: subscription,
        }
    }

    fn sync(&mut self, input: &OtpInput, cx: &mut App) {
        self.code.slots.resize(input.length, None);
        self.code.go_to(self.code.active);
        // The caller echoing the digits must not close up the holes between them.
        if let Some(value) = &input.value
            && self.value.as_ref() != Some(value)
        {
            let incoming = Code::new(value, input.length);
            if incoming.text() != self.code.text() {
                self.code.slots = incoming.slots;
                // Typing goes on where the new digits end.
                self.code.press(self.code.active);
            }
        }
        self.value.clone_from(&input.value);
        if input.status == OtpStatus::Error && self.status != OtpStatus::Error {
            self.errors += 1;
        }
        self.status = input.status;
        self.on_change.clone_from(&input.on_change);
        self.on_complete.clone_from(&input.on_complete);
        self.mask = input.mask;
        self.disabled = input.disabled;
        self.labels.clone_from(&input.labels);
        self.field
            .update(cx, |field, cx| field.set_disabled(input.disabled, cx));
    }

    fn insert(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        if code::digits(text).next().is_some() {
            self.edit(window, cx, |code| {
                code.insert(text);
            });
        }
    }

    /// Changes the code and reports it, also when it comes out the same.
    fn edit(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut Code),
    ) {
        let before = self.code.clone();
        change(&mut self.code);
        self.announce_change(&before);
        cx.notify();
        let text = self.code.text();
        let on_change = self.on_change.clone();
        let completed = !before.is_complete() && self.code.is_complete();
        let on_complete = self.on_complete.clone().filter(|_| completed);
        // The caller may look at or change anything, this input included.
        window.defer(cx, move |window, cx| {
            for report in [on_change, on_complete].into_iter().flatten() {
                report(&text, window, cx);
            }
        });
    }

    fn announce_change(&mut self, before: &Code) {
        let mut changed = before
            .slots
            .iter()
            .zip(&self.code.slots)
            .filter(|(before, now)| before != now)
            .map(|(_, now)| *now);
        let Some(first) = changed.next() else {
            return;
        };
        let progress = self
            .labels
            .progress
            .replace("{entered}", &self.code.entered().to_string())
            .replace("{total}", &self.code.slots.len().to_string());
        let said = match first {
            _ if changed.next().is_some() => progress,
            None => self.labels.deleted.replace("{progress}", &progress),
            Some(digit) => {
                let digit = if self.mask {
                    self.labels.masked_digit.to_string()
                } else {
                    digit.to_string()
                };
                self.labels
                    .entered
                    .replace("{digit}", &digit)
                    .replace("{progress}", &progress)
            }
        };
        self.announce(said);
    }

    /// Says `text`, also when it is what was said last.
    fn announce(&mut self, text: String) {
        self.announcement = if self.announcement == text {
            text + "\u{a0}"
        } else {
            text
        };
    }

    fn go_to(&mut self, at: usize, cx: &mut Context<Self>) {
        self.code.go_to(at);
        let slot = match self.code.active() {
            None => self.labels.empty.to_string(),
            Some(_) if self.mask => self.labels.filled.to_string(),
            Some(digit) => digit.to_string(),
        };
        let said = self
            .labels
            .position
            .replace("{slot}", &slot)
            .replace("{position}", &(self.code.active + 1).to_string())
            .replace("{total}", &self.code.slots.len().to_string());
        self.announce(said);
        cx.notify();
    }

    /// Whether the key meant something here. Digits come through the field.
    fn key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.disabled {
            return false;
        }
        let keys = event.keystroke.modifiers;
        let key = event.keystroke.key.as_str();
        if keys.secondary(cx) && !keys.alt && key == "v" {
            if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                self.insert(&text, window, cx);
            }
            return true;
        }
        if keys.platform || keys.control || keys.alt {
            return false;
        }
        let active = self.code.active;
        match key {
            "backspace" => {
                if active > 0 || self.code.active().is_some() {
                    self.edit(window, cx, |code| {
                        code.backspace();
                    });
                }
            }
            "delete" => self.edit(window, cx, Code::delete),
            "left" => self.go_to(active.saturating_sub(1), cx),
            "right" => self.go_to(active + 1, cx),
            "home" => self.go_to(0, cx),
            "end" => self.go_to(usize::MAX, cx),
            _ => return false,
        }
        true
    }
}

const SLOT_WIDTH: f32 = 48.;
const GAP: f32 = 8.;
const SHAKE: [f32; 7] = [0., -5., 5., -3., 3., -1., 0.];

impl RenderOnce for OtpInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let theme = *cx.theme();
            let reduce = motion::reduced_motion(cx);
            let state =
                window.use_keyed_state("state", cx, |window, cx| State::new(&self, window, cx));
            state.update(cx, |state, cx| state.sync(&self, cx));
            let (code, input, errors, announcement) = {
                let state = state.read(cx);
                let announcement = SharedString::from(state.announcement.clone());
                (
                    state.code.clone(),
                    state.field.clone(),
                    state.errors,
                    announcement,
                )
            };
            let focus = gpui::Focusable::focus_handle(input.read(cx), cx);
            let focused = focus.is_focused(window) && window.is_window_active();

            let run = (errors > 0 && !reduce).then_some(0.45);
            let since = motion::elapsed("shake", errors, run.or(Some(0.)), window, cx);
            let shake = run.map_or(0., |run| {
                motion::keyframes(&SHAKE, &[], Ease::OUT, since / run)
            });

            let slots: Vec<_> = code
                .slots
                .iter()
                .enumerate()
                .map(|(i, digit)| {
                    let slot = Slot {
                        digit: *digit,
                        active: focused && i == code.active,
                        status: self.status,
                        mask: self.mask,
                        disabled: self.disabled,
                    };
                    window.with_id(("slot", i), |window| slot.render(reduce, window, cx))
                })
                .collect();
            let row = div().flex().items_center().gap(px(GAP)).children(slots);

            let bounds = bounds_tracker("bounds", window, cx);
            let check = check(self.status == OtpStatus::Success, reduce, window, cx);
            let (typing, pressing) = (state.clone(), state.clone());
            let press_focus = focus.clone();
            let (message, color) = match self.status {
                OtpStatus::Success => (self.success_message, palette::EMERALD_500.into()),
                OtpStatus::Error => (self.error_message, theme.destructive),
                OtpStatus::Idle => (self.hint, theme.muted_foreground),
            };
            let wrong = self.status == OtpStatus::Error;
            let slots = div()
                .id("slots")
                .relative()
                .flex_none()
                .role(Role::Group)
                .child(bounds.probe())
                .child(effect(row).transform(Transform::new().translate(shake, 0.)))
                .child(
                    // Covers the slots, unseen, to take what the platform types.
                    div().cover().text_color(gpui::transparent_black()).child(
                        field(&input)
                            .aria_label(self.label.clone().unwrap_or(self.labels.label))
                            .aria_description(message.clone().unwrap_or_default())
                            .aria(move |node| {
                                if wrong {
                                    node.set_invalid(Invalid::True);
                                }
                            }),
                    ),
                )
                .children(check.map(|check| {
                    div()
                        .id("check")
                        .role(Role::Image)
                        .aria_label(self.labels.verified)
                        .absolute()
                        .right(px(-28.))
                        .top_1_2()
                        .mt(px(-10.))
                        .child(check)
                }))
                .capture_key_down(move |event, window, cx| {
                    if typing.update(cx, |state, cx| state.key_down(event, window, cx)) {
                        cx.stop_propagation();
                    }
                })
                .map(|this| {
                    if self.disabled {
                        return this.cursor_not_allowed();
                    }
                    this.cursor_text().on_mouse_down(
                        MouseButton::Left,
                        move |event: &MouseDownEvent, window, cx| {
                            let x = bounds.local(event.position, cx).unwrap_or_default().x;
                            pressing.update(cx, |state, cx| {
                                let length = state.code.slots.len();
                                state
                                    .code
                                    .press(slot_at(f32::from(x), SLOT_WIDTH, GAP, length));
                                cx.notify();
                            });
                            press_focus.focus(window, cx);
                            window.prevent_default();
                        },
                    )
                });

            let disabled = self.disabled;
            let mut root = div()
                .id(id)
                .flex()
                .flex_col()
                .flex_none()
                .items_start()
                .gap_2()
                .children(self.label.map(|label| {
                    div()
                        .id("label")
                        .type_sm()
                        .medium()
                        .text_color(theme.foreground)
                        .when(!disabled, |this| {
                            this.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                                focus.focus(window, cx);
                                window.prevent_default();
                            })
                        })
                        .child(text(label))
                }))
                .child(slots)
                .child(crate::aria::announcement("announcement", announcement))
                .children(
                    message
                        .filter(|message| !message.is_empty())
                        .map(|message| {
                            div()
                                .id("message")
                                .announce(message.clone(), Live::Polite)
                                .type_sm()
                                .text_color(color)
                                .child(text(message))
                        }),
                );
            root.style().refine(&self.style);
            root
        })
    }
}

struct Slot {
    digit: Option<char>,
    active: bool,
    status: OtpStatus,
    mask: bool,
    disabled: bool,
}

impl Slot {
    fn render(self, reduce: bool, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let border = match self.status {
            OtpStatus::Success => alpha(palette::EMERALD_500, 0.6),
            OtpStatus::Error => alpha(theme.destructive, 0.6),
            OtpStatus::Idle if self.active => theme.foreground,
            OtpStatus::Idle if self.digit.is_some() => theme.border_strong,
            OtpStatus::Idle => theme.border,
        };
        let color = if self.status == OtpStatus::Idle && self.digit.is_none() {
            theme.muted_foreground
        } else {
            theme.foreground
        };
        let fade = Transition::css(0.2, Ease::TAILWIND);
        let border = animated("border", border, fade, window, cx);
        let color = animated("color", color, fade, window, cx);

        let caret = (self.active && self.status != OtpStatus::Success).then(|| {
            let lit = if reduce { 1. } else { blink(window, cx) };
            div()
                .absolute()
                .top_1_2()
                .mt(px(-12.))
                .h_6()
                .w(px(1.))
                .map(|this| {
                    if self.digit.is_some() {
                        this.right_3()
                    } else {
                        this.left_1_2().ml(px(-0.5))
                    }
                })
                .bg(alpha(theme.foreground, lit))
        });

        let roll = if reduce {
            Transition::NONE
        } else {
            Transition::tween(0.22, Ease::OUT)
        };
        let digits = presence_list("digits", self.digit.as_slice(), roll, roll, window, cx);
        let digits = digits.into_iter().map(|item| {
            // Opacity, height and blur.
            let hidden = |y: f32| if reduce { [0.; 3] } else { [0., y, 4.] };
            let shown = [1., 0., 0.];
            let initial = if item.initial { shown } else { hidden(14.) };
            let target = if item.presence.open {
                shown
            } else {
                hidden(-14.)
            };
            let id = ("digit", item.key as usize);
            let [opacity, y, blur] = animated_from(id, initial, target, roll, window, cx);
            let glyph = if self.mask { '•' } else { item.key };
            let digit = div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(text(glyph.to_string()).tabular());
            div().cover().child(
                effect(digit)
                    .opacity(opacity)
                    .blur(blur)
                    .transform(Transform::new().translate(0., y)),
            )
        });
        div()
            .relative()
            .flex_none()
            .h(px(56.))
            .w(px(SLOT_WIDTH))
            .rounded_full()
            .border_1()
            .border_color(border)
            .type_px(20., 20.)
            .medium()
            .text_color(color)
            .when(self.disabled, |this| this.opacity(0.5))
            .children(caret)
            .children(digits)
    }
}

/// The caret's opacity: lit for a third of each second, and fading out for the next third.
fn blink(window: &mut Window, cx: &mut App) -> f32 {
    let since = motion::elapsed_exact("blink", (), Some(0.), window, cx);
    // A hair before the second is over is the next one, or it would wait for that again and again.
    let since = since.fract() as f32 % 1.;
    if (1. / 3.0..2. / 3.).contains(&since) {
        window.request_animation_frame();
    } else {
        // Nothing moves until the next fade starts or the next second does.
        let next = if since < 0.5 { 1. / 3. } else { 1. };
        let timer = cx
            .background_executor()
            .timer(Duration::from_secs_f32(next - since));
        let view = window.current_view();
        window
            .spawn(cx, async move |cx| {
                timer.await;
                cx.update(|_, cx| cx.notify(view)).ok();
            })
            .detach();
    }
    motion::keyframes(&[1., 1., 0., 0.], &[], Ease::LINEAR, since)
}

/// The check that pops up after the slots and draws itself.
fn check(
    shown: bool,
    reduce: bool,
    window: &mut Window,
    cx: &mut App,
) -> Option<impl IntoElement + use<>> {
    let pop = if reduce {
        Transition::NONE
    } else {
        motion::SPRING_PRESS
    };
    let presence = presence("check", shown, pop, pop, window, cx)?;
    let draw = if reduce {
        Transition::NONE
    } else {
        Transition::tween(0.35, Ease::OUT).delay(0.1)
    };
    let drawn = animated_from("draw", 0., 1., draw, window, cx);
    let mark = drawing(move |bounds, window, _| {
        SvgPath::parse("M5 13l4 4L19 7").stroke(
            // Chrome draws the round caps of a stroke without length as a dot.
            Stroke::round(3.).trim(0., drawn.max(0.001)),
            Placement::fit(bounds, 24., 24.),
            palette::EMERALD_500,
            window,
        );
    });
    let scale = if reduce {
        1.
    } else {
        0.6 + 0.4 * presence.progress
    };
    Some(
        effect(mark.size_5())
            .opacity(presence.progress)
            .transform(Transform::new().scale(scale)),
    )
}

#[cfg(test)]
mod tests;
