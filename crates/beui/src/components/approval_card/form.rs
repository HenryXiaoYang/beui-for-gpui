//! How the card looks.

use super::{
    ApprovalAnswer, ApprovalCardLabels, ApprovalQuestion, ApprovalStatus, OnAction, counted,
    flow::Flow,
};
use crate::{
    Transform,
    action_swap::ActionSwapText,
    button::{Button, ButtonSize, ButtonVariant},
    checkbox::Checkbox,
    input::Input,
    interaction::focus_visible,
    motion::SPRING_SWAP,
    palette,
    prelude::*,
    radio::{RadioGroup, RadioGroupItem},
    shared::agent::{icon_swap, spinner},
    tooltip::Tooltip,
};
use gpui::Role;
use std::rc::Rc;

// The leaving question goes faster than the new one arrives.
const ENTER: Transition = Transition::tween(0.2, Ease::OUT);
const LEAVE: Transition = Transition::tween(0.12, Ease::OUT);

/// What the card shows.
pub(super) struct Face {
    pub title: Option<SharedString>,
    pub description: Option<SharedString>,
    pub children: Vec<AnyElement>,
    pub on_approve: Option<OnAction>,
    pub on_reject: Option<OnAction>,
    pub on_request_changes: Option<OnAction>,
    pub on_dismiss: Option<OnAction>,
    pub result: Option<SharedString>,
    pub labels: ApprovalCardLabels,
    pub flow: Flow,
}

/// The color of a settled status, in its text and as a tint: 600, 400 and 500 of a palette.
fn tones(status: ApprovalStatus) -> [Hsla; 3] {
    use palette::*;
    match status {
        ApprovalStatus::Pending | ApprovalStatus::ChangesRequested => {
            [AMBER_600.into(), AMBER_400.into(), AMBER_500.into()]
        }
        ApprovalStatus::Submitting => [BLUE_600.into(), BLUE_400.into(), BLUE_500.into()],
        ApprovalStatus::Approved | ApprovalStatus::Answered => {
            [EMERALD_600.into(), EMERALD_400.into(), EMERALD_500.into()]
        }
        ApprovalStatus::Rejected => [ROSE_600.into(), ROSE_400.into(), ROSE_500.into()],
    }
}

fn key(status: ApprovalStatus) -> &'static str {
    match status {
        ApprovalStatus::Pending => "pending",
        ApprovalStatus::Submitting => "submitting",
        ApprovalStatus::Approved => "approved",
        ApprovalStatus::Rejected => "rejected",
        ApprovalStatus::ChangesRequested => "changes-requested",
        ApprovalStatus::Answered => "answered",
    }
}

impl Face {
    pub(super) fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let card = self.flow.card(cx);
        let status = card.status;
        let asks = !card.questions.is_empty();
        let [text_light, text_dark, _] = tones(status);
        let icon_color = match (status.interactive(), theme.dark) {
            (true, _) => theme.muted_foreground,
            (_, true) => text_dark,
            _ => text_light,
        };
        let icon = match status {
            ApprovalStatus::Submitting => "busy",
            ApprovalStatus::Pending => "ask",
            status => key(status),
        };
        let icon = icon_swap("status", icon, window, cx, |icon, window, cx| match icon {
            "busy" => spinner(16., window, cx).into_any_element(),
            "ask" if asks => lucide::CIRCLE_QUESTION_MARK.size_4().into_any_element(),
            "ask" => lucide::MESSAGE_SQUARE_TEXT.size_4().into_any_element(),
            "rejected" => lucide::X.size_4().into_any_element(),
            _ => lucide::CHECK.size_4().into_any_element(),
        });
        let title = self.title(cx);
        let header = self.header(title.clone(), window, cx);
        let body = self.body(window, cx);
        div()
            .id("card")
            .role(Role::Group)
            .aria_label(title)
            .aria(move |node| {
                if status == ApprovalStatus::Submitting {
                    node.set_busy();
                }
            })
            .w_full()
            .p_4()
            .type_sm()
            .flex()
            .items_start()
            .gap_3()
            .child(
                div()
                    .flex()
                    .flex_none()
                    .size_5()
                    .items_center()
                    .justify_center()
                    .text_color(icon_color)
                    .child(icon),
            )
            .child(div().min_w_0().flex_1().child(header).child(body))
    }

    fn title(&self, cx: &App) -> SharedString {
        let card = self.flow.card(cx);
        let question = card.questions.get(self.flow.step(cx));
        question
            .map(|question| question.title.clone())
            .or(self.title.clone())
            .unwrap_or(self.labels.title.clone())
    }

    fn header(
        &self,
        title: SharedString,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let card = self.flow.card(cx);
        let step = self.flow.step(cx);
        let (status, total) = (card.status, card.questions.len());
        let question = card.questions.get(step);
        let title_key = question.map_or(key(status).into(), |question| question.id.clone());
        let end = if total > 0 && status.interactive() {
            (total > 1).then(|| {
                div()
                    .flex_none()
                    .type_xs()
                    .text_color(alpha(theme.muted_foreground, 0.65))
                    .child(
                        text(counted(&self.labels.step_count, step, total))
                            .tabular()
                            .nowrap()
                            .id("count"),
                    )
                    .into_any_element()
            })
        } else {
            Some(self.badge(status, window, cx).into_any_element())
        };
        div()
            .flex()
            .min_w_0()
            .items_start()
            .gap_3()
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .font_family(crate::font::DISPLAY)
                    .type_px(16., 20.)
                    .medium()
                    .text_color(theme.foreground)
                    .child(ActionSwapText::new("title", title_key, title).roll()),
            )
            .children(end)
            .children(self.dismiss(window, cx))
    }

    fn badge(
        &self,
        status: ApprovalStatus,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let [light, dark, tint] = tones(status);
        let color = if cx.theme().dark { dark } else { light };
        let color = animated("badge-color", color, Transition::CSS, window, cx);
        let tint = animated("badge-tint", tint, Transition::CSS, window, cx);
        div()
            .flex_none()
            .rounded_full()
            .border_1()
            .border_color(alpha(tint, 0.3))
            .bg(alpha(tint, 0.1))
            .px_2()
            .py_0p5()
            // 15.71px in CSS, where Chrome paints what follows as after 15.5px.
            .type_px(11., 15.5)
            .medium()
            .text_color(color)
            .child(ActionSwapText::new("badge", key(status), self.labels.status(status)).roll())
    }

    fn dismiss(&self, window: &mut Window, cx: &mut App) -> Option<impl IntoElement + use<>> {
        let on_dismiss = self.on_dismiss.clone()?;
        let theme = *cx.theme();
        let pointer = pointer("dismiss-pointer", window, cx);
        let color = if pointer.hovered {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        let color = animated("dismiss-color", color, Transition::CSS, window, cx);
        let focus = window.use_keyed_state("dismiss-focus", cx, |_, cx| {
            cx.focus_handle().tab_stop(true)
        });
        let focus = focus.read(cx).clone();
        let ringed = focus_visible("dismiss-ring", &focus, window, cx);
        let button = pointer
            .track(div().id("dismiss"))
            .relative()
            .flex()
            .flex_none()
            .size_5()
            .items_center()
            .justify_center()
            .rounded_full()
            .cursor_pointer()
            .text_color(color)
            .role(Role::Button)
            .aria_label(self.labels.dismiss.clone())
            .track_focus(&focus)
            .on_click(move |_, window, cx| on_dismiss(window, cx))
            .when(ringed, |this| {
                this.child(box_shadow(px(10.), [ring(2., theme.ring)]))
            })
            .child(lucide::X.size_4());
        Some(
            Tooltip::new("dismiss-tip")
                .label(self.labels.dismiss.clone())
                .child(button),
        )
    }

    /// The form, or the result over the form that fades.
    fn body(self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let status = self.flow.card(cx).status;
        let open = status.interactive();
        let first = window.use_keyed_state("settled", cx, |_, _| (open, false));
        let (was_busy, came) = first.update(cx, |(busy, came), _| {
            // It settles while it is shown, so the result fades in.
            *came |= open;
            if open {
                *busy = status == ApprovalStatus::Submitting;
            }
            (*busy, *came)
        });
        let fade = if open {
            Transition::NONE
        } else {
            Transition::tween(0.14, Ease::OUT)
        };
        let shown = animated("form", f32::from(u8::from(open)), fade, window, cx);
        let result = self.result.clone();
        let result = result.unwrap_or_else(|| self.labels.status(status));
        let muted = cx.theme().muted_foreground;
        let result = (!open).then(|| {
            let shown = if came {
                let fade = Transition::tween(0.2, Ease::OUT).delay(0.06);
                animated_from("result", 0., 1., fade, window, cx)
            } else {
                1.
            };
            let result = div()
                .mt_1()
                .text_color(muted)
                .child(text(result).id("result"));
            effect(result).opacity(shown)
        });
        // What fades looks as it did last.
        let form = (shown > 0.).then(|| {
            let form = self.form(was_busy, window, cx);
            div()
                .when(!open, |this| this.absolute().top_0().left_0().right_0())
                .child(effect(form).opacity(shown))
                .when(!open, |this| this.child(div().cover().occlude()))
        });
        div().relative().children(result).children(form)
    }

    fn form(self, busy: bool, window: &mut Window, cx: &mut App) -> gpui::Div {
        let card = self.flow.card(cx);
        if card.questions.is_empty() {
            return self.review(busy, window, cx);
        }
        let step = self.flow.step(cx);
        let last = step + 1 == card.questions.len();
        let current = &card.questions[step];
        let ready = self.flow.answer_to(&current.id, cx).given();
        let labels = &self.labels;
        let (back, on) = (self.flow.clone(), self.flow.clone());
        let steps = (card.questions.len() > 1).then(|| {
            let previous = Button::new("previous")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Icon)
                .aria_label(labels.previous_question.clone())
                .disabled(busy || step == 0)
                .on_click(move |_, window, cx| {
                    let step = back.step(cx);
                    back.go(step.saturating_sub(1), window, cx);
                })
                .child(lucide::ARROW_LEFT.size_4());
            let progress = counted(&labels.question_progress, step, card.questions.len());
            [
                Tooltip::new("previous-tip")
                    .label(labels.previous_question.clone())
                    .child(previous)
                    .into_any_element(),
                dots(step, card.questions.len(), progress, window, cx).into_any_element(),
            ]
        });
        let name = if last {
            labels.submit.clone()
        } else {
            labels.next_question.clone()
        };
        let next = Button::new("next")
            .size(if last {
                ButtonSize::Sm
            } else {
                ButtonSize::Icon
            })
            .ml_auto()
            .disabled(busy || !ready)
            .on_click(move |_, window, cx| on.go_on(window, cx))
            .aria_label(name.clone())
            .map(|this| match (busy, last) {
                (true, _) => this.child(spinner(16., window, cx)),
                (_, true) => this
                    .label(name.clone())
                    .child(lucide::ARROW_RIGHT.size_3p5()),
                _ => this.child(lucide::ARROW_RIGHT.size_4()),
            });
        div().child(self.question(busy, window, cx)).child(
            div()
                .mt_4()
                .flex()
                .items_center()
                .gap_3()
                .children(steps.into_iter().flatten())
                // The last button carries its own text.
                .child(
                    Tooltip::new("next-tip")
                        .label(name)
                        .disabled(last)
                        .child(next),
                ),
        )
    }

    /// The current question, once the last one has left. Forward slides in from the right and back
    /// from the left, so that the steps read as a row the card moves along.
    fn question(&self, busy: bool, window: &mut Window, cx: &mut App) -> AnyElement {
        let card = self.flow.card(cx);
        let current = &card.questions[self.flow.step(cx)];
        let direction = self.flow.direction(cx);
        let reduce = motion::reduced_motion(cx);
        let shown = window.use_keyed_state("question", cx, |_, _| (current.id.clone(), 0_usize));
        let (mut id, mut turn) = shown.read(cx).clone();
        let still = |transition| if reduce { Transition::NONE } else { transition };
        if id != current.id {
            let gone = [0., -8. * direction];
            let [opacity, x] =
                animated_from(("turn", turn), [1., 0.], gone, still(LEAVE), window, cx);
            let left = card.questions.iter().find(|question| question.id == id);
            if let Some(left) = left.filter(|_| opacity > 0.) {
                let left = self.fields(left, busy, cx);
                let left = left.child(div().cover().occlude());
                return moved(left, opacity, x).into_any_element();
            }
            (id, turn) = (current.id.clone(), turn + 1);
            shown.update(cx, |shown, _| *shown = (id.clone(), turn));
        }
        let from = if turn == 0 || reduce {
            [1., 0.]
        } else {
            [0., 10. * direction]
        };
        let [opacity, x] = animated_from(("turn", turn), from, [1., 0.], still(ENTER), window, cx);
        moved(self.fields(current, busy, cx), opacity, x).into_any_element()
    }

    fn fields(
        &self,
        question: &ApprovalQuestion,
        busy: bool,
        cx: &App,
    ) -> gpui::Stateful<gpui::Div> {
        let answer = self.flow.answer_to(&question.id, cx);
        let theme = *cx.theme();
        let row = |this: StyleRefinement| this.min_h_9().rounded_lg().px_1p5().py_1();
        let change = {
            let (flow, question) = (self.flow.clone(), question.clone());
            Rc::new(
                move |answer: ApprovalAnswer, window: &mut Window, cx: &mut App| {
                    flow.answer(&question, answer, window, cx)
                },
            )
        };
        let options = if question.options.is_empty() {
            None
        } else if question.multiple {
            let boxes = question.options.iter().map(|option| {
                let (flow, change) = (self.flow.clone(), change.clone());
                let (id, value) = (question.id.clone(), option.value.clone());
                let mut element = Checkbox::new(option.value.clone())
                    .checked(answer.selected.contains(&option.value))
                    .disabled(busy || option.disabled)
                    .label(option.label.clone())
                    .on_change(move |checked, window, cx| {
                        let mut answer = flow.answer_to(&id, cx);
                        answer.selected.retain(|picked| *picked != value);
                        if *checked {
                            answer.selected.push(value.clone());
                        }
                        change(answer, window, cx);
                    });
                if let Some(description) = &option.description {
                    element = element.description(description.clone());
                }
                *element.style() = row(std::mem::take(element.style()));
                element
            });
            let boxes = div().flex().flex_col().gap_0p5().children(boxes);
            Some(boxes.into_any_element())
        } else {
            let items = question.options.iter().map(|option| {
                let mut item = RadioGroupItem::new(option.value.clone())
                    .label(option.label.clone())
                    .disabled(busy || option.disabled);
                if let Some(description) = &option.description {
                    item = item.description(description.clone());
                }
                *item.style() = row(std::mem::take(item.style()));
                item
            });
            let (flow, change) = (self.flow.clone(), change.clone());
            let group = RadioGroup::new("options")
                .aria_label(question.title.clone())
                .value(answer.selected.first().cloned().unwrap_or_default())
                .items(items)
                .gap_0p5()
                .on_change(move |value, window, cx| {
                    let answer = ApprovalAnswer {
                        selected: vec![value.clone()],
                        custom: SharedString::default(),
                    };
                    change(answer, window, cx);
                    flow.picked(window, cx);
                });
            Some(group.into_any_element())
        };
        let custom = question.custom.then(|| {
            let placeholder = question.custom_placeholder.clone();
            let placeholder = placeholder.unwrap_or(self.labels.custom_placeholder.clone());
            let (flow, id, multiple) = (self.flow.clone(), question.id.clone(), question.multiple);
            Input::new("reply")
                .value(answer.custom)
                .placeholder(placeholder)
                .aria_label(question.title.clone())
                .disabled(busy)
                .box_style(|style| style.h_10().border_color(theme.border))
                .text_style(|style| style.px_4().type_sm())
                .p_0p5()
                .when(options.is_some(), |this| this.mt_1p5())
                .on_change(move |custom, window, cx| {
                    let selected = if multiple {
                        flow.answer_to(&id, cx).selected
                    } else {
                        Vec::new()
                    };
                    let custom = custom.to_owned().into();
                    change(ApprovalAnswer { selected, custom }, window, cx);
                })
        });
        div()
            // The next question's controls are others.
            .id(question.id.clone())
            .relative()
            .children(question.description.clone().map(|description| {
                div()
                    .mt_1()
                    .text_color(theme.muted_foreground)
                    .child(text(description).id("description"))
            }))
            .child(div().mt_3().children(options).children(custom))
    }

    fn review(self, busy: bool, window: &mut Window, cx: &mut App) -> gpui::Div {
        let theme = *cx.theme();
        let labels = self.labels;
        let button = |id: &'static str, label: SharedString, on_click: Option<OnAction>| {
            Button::new(id)
                .size(ButtonSize::Sm)
                .label(label)
                .disabled(busy)
                .on_click(move |_, window, cx| {
                    if let Some(on_click) = &on_click {
                        on_click(window, cx);
                    }
                })
        };
        let changes = self.on_request_changes.map(|on_click| {
            button("changes", labels.request_changes, Some(on_click))
                .variant(ButtonVariant::Secondary)
        });
        let reject = self.on_reject.map(|on_click| {
            let pointer = pointer("reject-pointer", window, cx);
            let color = match (pointer.hovered && !busy, theme.dark) {
                (false, _) => theme.muted_foreground,
                (_, false) => palette::ROSE_600.into(),
                (_, true) => palette::ROSE_400.into(),
            };
            let color = animated("reject-color", color, Transition::CSS, window, cx);
            let button = button("reject", labels.reject, Some(on_click))
                .variant(ButtonVariant::Ghost)
                .text_color(color);
            pointer.track(div().id("reject-hover")).child(button)
        });
        div()
            .children(self.description.map(|description| {
                div()
                    .mt_1()
                    .text_color(theme.muted_foreground)
                    .child(text(description).id("description"))
            }))
            .when(!self.children.is_empty(), |this| {
                this.child(div().mt_3().children(self.children))
            })
            .child(
                div()
                    .mt_4()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(button("approve", labels.approve, self.on_approve))
                    .children(changes)
                    .children(reject),
            )
    }
}

fn moved(question: gpui::Stateful<gpui::Div>, opacity: f32, x: f32) -> crate::Effect {
    effect(question)
        .opacity(opacity)
        .transform(Transform::new().translate(x, 0.))
}

/// How far the questions have come.
fn dots(
    step: usize,
    total: usize,
    label: SharedString,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let color = cx.theme().foreground;
    let reduce = motion::reduced_motion(cx);
    let dots = (0..total).map(|at| {
        let scale = if reduce || at == step { 1. } else { 0.75 };
        let opacity = if at <= step { 1. } else { 0.35 };
        let look = animated(("dot", at), [scale, opacity], SPRING_SWAP, window, cx);
        div()
            .flex()
            .size_1p5()
            .items_center()
            .justify_center()
            .child(
                div()
                    .flex_none()
                    .size(px(6. * look[0]))
                    .rounded_full()
                    .bg(alpha(color, look[1].clamp(0., 1.))),
            )
    });
    let dots: Vec<_> = dots.collect();
    div()
        .id("progress")
        .role(Role::Label)
        .aria_label(label)
        .flex()
        .flex_none()
        .gap_1p5()
        .children(dots)
}
