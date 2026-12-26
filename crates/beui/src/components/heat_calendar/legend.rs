//! The dates and the levels below the grid.

use super::{Model, STEPS};
use crate::{interaction::focus_visible, prelude::*, shadow::browser_ring, shared::xy::fill};
use gpui::{CursorStyle, Role};

/// The first and the last day of a heat calendar, and its levels, which filter the grid when they
/// are pointed at. Goes inside a [`HeatCalendar`](super::HeatCalendar).
#[derive(IntoElement)]
pub struct HeatCalendarLegend {
    style: StyleRefinement,
}

impl HeatCalendarLegend {
    /// The first and last date at the left and the five colors at the right. Panics when it is
    /// drawn outside a [`HeatCalendar`](super::HeatCalendar).
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for HeatCalendarLegend {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for HeatCalendarLegend {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let leaving = model.pointed_step.clone();
        let steps: Vec<_> = (0..STEPS.len())
            .map(|index| window.with_id(("step", index), |window| step(&model, index, window, cx)))
            .collect();
        let mut legend = div()
            .mt_3()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap_3()
            .type_xs()
            .text_color(cx.theme().muted_foreground)
            .child(text(model.range(model.days.start, model.days.end)).id("range"))
            .child(
                div()
                    .id("steps")
                    .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
                    .on_hover(move |hovered, _, cx| {
                        if !hovered {
                            leaving.update(cx, |step, cx| {
                                *step = None;
                                cx.notify();
                            });
                        }
                    })
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(div().mr_0p5().child(text(model.labels.less.clone())))
                    .children(steps)
                    .child(div().ml_0p5().child(text(model.labels.more.clone()))),
            );
        legend.style().refine(&self.style);
        legend
    }
}

fn step(
    model: &Model,
    index: usize,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let on = model.step == Some(index);
    let set = {
        let pointed = model.pointed_step.clone();
        move |step: Option<usize>, cx: &mut App| {
            pointed.update(cx, |pointed, cx| {
                *pointed = step;
                cx.notify();
            });
        }
    };
    let focus = window
        .use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone();
    let focused = window.use_keyed_state("focused", cx, |_, _| false);
    let now = focus.is_focused(window);
    if focused.update(cx, |focused, _| std::mem::replace(focused, now) != now) {
        let set = set.clone();
        window.defer(cx, move |_, cx| set(now.then_some(index), cx));
    }
    let ringed = focus_visible("ring", &focus, window, cx);
    let target = if on && !motion::reduced_motion(cx) {
        1.25
    } else {
        1.
    };
    let scale = animated("scale", target, Transition::CSS, window, cx);
    let entering = set.clone();
    let button = div()
        .id(("step", index))
        .relative()
        .flex_none()
        .size_3()
        .rounded(px(3.))
        .bg(model.fill(index))
        .role(Role::Button)
        .aria_label(fill(&model.labels.level, &[("level", &index.to_string())]))
        .aria_toggled(on.into())
        .cursor(CursorStyle::PointingHand)
        .track_focus(&focus)
        .when(ringed, |this| this.child(browser_ring(px(3.), 0.)))
        .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
        .on_hover(move |hovered, _, cx| {
            if *hovered {
                entering(Some(index), cx);
            }
        })
        .on_click(move |_, _, cx| set((!on).then_some(index), cx));
    effect(button).transform(crate::Transform::new().scale(scale))
}
