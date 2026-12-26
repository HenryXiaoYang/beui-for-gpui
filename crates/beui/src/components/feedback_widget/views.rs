//! What the panel shows: the form, the thanks, or the apology.

use super::{
    FeedbackLabels,
    state::{Status, Widget},
};
use crate::{
    button::{Button, ButtonSize, ButtonState, ButtonVariant, StatefulButton},
    field::field,
    interaction::focus_visible,
    prelude::*,
    shadow::browser_ring,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{CursorStyle, Entity, Role, accesskit::Live};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Form,
    Sent,
    Error,
}

impl View {
    pub fn id(self) -> &'static str {
        match self {
            Self::Form => "form",
            Self::Sent => "sent",
            Self::Error => "error",
        }
    }
}

pub fn render(
    view: View,
    widget: &Entity<Widget>,
    status: Status,
    labels: &FeedbackLabels,
    reduce: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    match view {
        View::Form => form(widget, status, labels, window, cx).into_any_element(),
        View::Sent => sent(labels, reduce, window, cx).into_any_element(),
        View::Error => error(widget, labels, cx).into_any_element(),
    }
}

/// The tinted box in each view.
fn card(cx: &App) -> gpui::Div {
    div()
        .w_full()
        .rounded(px(20.))
        .bg(alpha(cx.theme().border, 0.6))
        .px_4()
}

fn heading(content: &SharedString, cx: &App) -> gpui::Div {
    div()
        .font_family(crate::font::DISPLAY)
        .type_sm()
        .medium()
        .text_color(cx.theme().foreground)
        .child(text(content.clone()))
}

fn description(content: &SharedString, cx: &App) -> gpui::Div {
    div()
        .type_px(12., 19.5)
        .text_color(cx.theme().muted_foreground)
        .child(text(content.clone()))
}

/// Lines the field shows before it scrolls.
const ROWS: f32 = 3.;

fn form(
    widget: &Entity<Widget>,
    status: Status,
    labels: &FeedbackLabels,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let busy = status.submitted();
    let close = {
        let widget = widget.clone();
        move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
            widget.update(cx, |widget, cx| widget.close(window, cx))
        }
    };
    let mut warm = |id: &'static str, warms: bool| {
        let pointer = pointer(id, window, cx);
        let color = if pointer.hovered && warms {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        let color = animated((id.into(), "color"), color, Transition::CSS, window, cx);
        (pointer, color)
    };
    let (on_cross, cross) = warm("cross", true);
    let (on_cancel, cancel) = warm("cancel", !busy);

    let focus = window
        .use_keyed_state("cross-focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone();
    let ring = focus_visible("cross-ring", &focus, window, cx);
    let cross = div()
        .id("close")
        .relative()
        .flex()
        .flex_none()
        .size_5()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(alpha(theme.foreground, 0.07))
        .text_color(cross)
        .role(Role::Button)
        .aria_label(labels.close.clone())
        .track_focus(&focus)
        .cursor(CursorStyle::PointingHand)
        .on_click(close.clone())
        .when(ring, |this| this.child(browser_ring(px(9999.), 0.)))
        .child(lucide::X.size_3());
    // Tailwind's `md:text-sm`.
    let line = if window.viewport_size().width >= px(768.) {
        (14., 20.)
    } else {
        (16., 24.)
    };
    let (input, scroll) = {
        let widget = widget.read(cx);
        (widget.field.clone(), widget.scroll.clone())
    };
    let message = div()
        .id("message")
        .mt_2()
        .h(px(line.1 * ROWS))
        .overflow_y_scroll()
        .track_scroll(&scroll)
        .type_px(line.0, line.1)
        .text_color(theme.foreground)
        .child(
            field(&input)
                .aria_label(labels.title.clone())
                .keep_caret_in_view(&scroll)
                .placeholder_color(alpha(theme.muted_foreground, 0.6))
                // A press below the text is in the field too.
                .min_h(px(line.1 * ROWS)),
        );
    let card = card(cx).min_h(px(150.)).py_3p5().child(
        div()
            .flex()
            .items_start()
            .justify_between()
            .gap_3()
            .child(heading(&labels.title, cx).min_w_0())
            .child(on_cross.track(cross)),
    );

    let submit = {
        let widget = widget.clone();
        StatefulButton::new("submit")
            .state(if busy {
                ButtonState::Loading
            } else {
                ButtonState::Idle
            })
            .label(labels.submit.clone())
            .loading_text(labels.sending.clone())
            .disabled(busy || !widget.read(cx).has_message(cx))
            .w_full()
            .on_click(move |_, window, cx| {
                widget.update(cx, |widget, cx| widget.submit(window, cx))
            })
    };
    let cancel = Button::new("cancel")
        .variant(ButtonVariant::Secondary)
        .label(labels.cancel.clone())
        .disabled(busy)
        .w_full()
        .bg(theme.border)
        .text_color(cancel)
        .on_click(close);
    // `flex-1` shares out what the borders leave, and only the first button has one.
    let share = |border: f32| div().flex_grow_1().flex_shrink_1().flex_basis(px(border));
    let actions = div()
        .flex()
        .items_center()
        .gap_2()
        .px_1()
        .pt_2()
        .pb_1()
        .child(on_cancel.track(share(2.).id("cancel-place")).child(cancel))
        .child(share(0.).child(submit));
    div().w_full().child(card.child(message)).child(actions)
}

fn error(widget: &Entity<Widget>, labels: &FeedbackLabels, cx: &App) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let widget = widget.clone();
    let words = div()
        .id("apology")
        .announce(
            format!("{}. {}", labels.error_title, labels.error_description),
            Live::Assertive,
        )
        .w_full()
        .child(heading(&labels.error_title, cx))
        .child(description(&labels.error_description, cx).mt_1());
    card(cx)
        .flex()
        .flex_col()
        .items_center()
        .py_5()
        .text_center()
        .child(
            div()
                .flex()
                .flex_none()
                .size_12()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(alpha(theme.destructive, 0.1))
                .text_color(theme.destructive)
                .child(lucide::CIRCLE_ALERT.size_5()),
        )
        .child(words.mt_3())
        .child(
            Button::new("retry")
                .size(ButtonSize::Sm)
                .label(labels.retry.clone())
                .mt_4()
                .on_click(move |_, window, cx| {
                    widget.update(cx, |widget, cx| widget.submit(window, cx))
                }),
        )
}

/// Dots that burst from the check mark.
const SPRINKLES: usize = 8;
const REACH: f32 = 26.;

fn sent(
    labels: &FeedbackLabels,
    reduce: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let since = motion::elapsed("burst", (), Some(1.), window, cx);
    let sprinkles = (0..SPRINKLES).filter(|_| !reduce).map(|nth| {
        let progress = ((since - 0.18 - nth as f32 * 0.02) / 0.6).clamp(0., 1.);
        let (opacity, scale) = (
            // The browser runs this one, and eases the whole of it rather than each step.
            motion::keyframes(&[0., 1., 0.], &[], Ease::LINEAR, Ease::OUT.at(progress)),
            motion::keyframes(&[0., 1., 0.4], &[], Ease::OUT, progress),
        );
        let (sin, cos) = (nth as f32 / SPRINKLES as f32 * TAU).sin_cos();
        let away = REACH * Ease::OUT.at(progress);
        let color = if nth % 2 == 0 {
            theme.success
        } else {
            theme.accent
        };
        let dot = effect(div().size_1p5().rounded_full().bg(color))
            .opacity(opacity)
            .transform(
                crate::Transform::new()
                    .translate(cos * away, sin * away)
                    .scale(scale),
            );
        div().absolute().left(px(21.)).top(px(21.)).child(dot)
    });
    let pop = motion::SPRING_PRESS.delay(0.04);
    let draw = Transition::tween(0.35, Ease::OUT).delay(0.15);
    let (scale, drawn) = if reduce {
        (1., 1.)
    } else {
        (
            animated_from("pop", 0., 1., pop, window, cx),
            animated_from("check", 0., 1., draw, window, cx),
        )
    };
    let check = drawing(move |bounds, window, _| {
        SvgPath::parse("M5 12.5l4.5 4.5L19 7.5").stroke(
            Stroke::round(2.5).trim(0., drawn),
            Placement::fit(bounds, 24., 24.),
            gpui::white(),
            window,
        );
    })
    .size_5();
    // Untransformed, it is no longer painted among the positioned dots but before them.
    let popped = scale == 1.;
    let badge = div()
        .flex()
        .size_full()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(theme.success)
        .child(check);
    card(cx)
        .id("thanks")
        .announce(
            format!("{}. {}", labels.sent_title, labels.sent_description),
            Live::Polite,
        )
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_1p5()
        .py_6()
        .text_center()
        .child(div().relative().mb_1().flex_none().size_12().map(|this| {
            let badge = effect(badge).transform(crate::Transform::new().scale(scale));
            if popped {
                this.child(badge).children(sprinkles)
            } else {
                this.children(sprinkles).child(badge)
            }
        }))
        .child(heading(&labels.sent_title, cx))
        .child(description(&labels.sent_description, cx))
}
