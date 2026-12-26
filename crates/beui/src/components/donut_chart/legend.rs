//! The rows beside the ring.

use super::{DonutPlacedSegment, Model};
use crate::{
    format::to_fixed,
    interaction::focus_visible,
    prelude::*,
    vector::{Placement, SvgPath, drawing},
};
use gpui::{CursorStyle, FocusHandle, Role};
use std::rc::Rc;

type Slot = Box<dyn Fn(&DonutPlacedSegment, &mut Window, &mut App) -> AnyElement>;

/// A row with a bar for each segment of a donut chart. Goes inside a
/// [`DonutChart`](super::DonutChart).
#[derive(IntoElement)]
pub struct DonutChartLegend {
    detail: Option<Slot>,
    value: Option<Slot>,
    style: StyleRefinement,
}

impl DonutChartLegend {
    /// Rows with the name, share and value of each segment over a bar. Panics when it is drawn
    /// outside a [`DonutChart`](super::DonutChart).
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {
            detail: None,
            value: None,
            style: StyleRefinement::default(),
        }
    }

    /// Another line under each name, such as terms or a note.
    pub fn detail<E: IntoElement>(
        mut self,
        detail: impl Fn(&DonutPlacedSegment, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.detail = Some(Box::new(move |segment, window, cx| {
            detail(segment, window, cx).into_any_element()
        }));
        self
    }

    /// What ends each row, in place of the share and the value.
    pub fn value<E: IntoElement>(
        mut self,
        value: impl Fn(&DonutPlacedSegment, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.value = Some(Box::new(move |segment, window, cx| {
            value(segment, window, cx).into_any_element()
        }));
        self
    }
}

impl Styled for DonutChartLegend {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl DonutPlacedSegment {
    /// The share as the chart writes it, such as `37.3%`.
    pub(super) fn percent(&self) -> String {
        format!("{}%", to_fixed(self.share * 100., 1))
    }
}

impl RenderOnce for DonutChartLegend {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let mut list = div()
            .id("legend")
            .role(Role::List)
            .flex()
            .flex_col()
            .gap_1();
        list.style().refine(&self.style);
        window.with_id("rows", |window| {
            let handles: Rc<[FocusHandle]> = model
                .placed
                .iter()
                .map(|segment| {
                    let state = window.use_keyed_state(segment.id.clone(), cx, |_, cx| {
                        cx.focus_handle().tab_stop(true)
                    });
                    state.read(cx).clone()
                })
                .collect();
            follow_focus(&model, &handles, window, cx);
            let rows: Vec<_> = (0..model.placed.len())
                .map(|index| {
                    window.with_id(model.placed[index].id.clone(), |window| {
                        self.row(&model, index, handles.clone(), window, cx)
                    })
                })
                .collect();
            list.children(rows)
        })
    }
}

/// Focuses the segment whose row has the keyboard.
fn follow_focus(model: &Rc<Model>, handles: &[FocusHandle], window: &mut Window, cx: &mut App) {
    let row = handles
        .iter()
        .position(|handle| handle.is_focused(window))
        .map(|index| model.placed[index].id.clone());
    let moved = model.focus.update(cx, |focus, _| {
        std::mem::replace(&mut focus.row, row.clone()) != row
    });
    if moved {
        let model = model.clone();
        window.defer(cx, move |window, cx| model.set_active(row, window, cx));
    }
}

impl DonutChartLegend {
    fn row(
        &self,
        model: &Rc<Model>,
        index: usize,
        handles: Rc<[FocusHandle]>,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let segment = &model.placed[index];
        let selected = model.selected.as_ref() == Some(&segment.id);
        let hover = window.use_keyed_state("hover", cx, |_, _| false);
        let background = if model.active.as_ref() == Some(&segment.id) {
            theme.muted
        } else if *hover.read(cx) {
            alpha(theme.muted, 0.6)
        } else {
            gpui::transparent_black()
        };
        let background = animated("background", background, Transition::CSS, window, cx);
        let ring = if focus_visible("ring", &handles[index], window, cx) {
            Some((2., theme.ring))
        } else {
            selected.then_some((1., theme.border))
        };
        let reduce = motion::reduced_motion(cx);
        let share = segment.share as f32;
        let transition = if reduce {
            Transition::NONE
        } else {
            motion::SPRING_LAYOUT.delay(0.2 + index as f32 * 0.06)
        };
        let initial = if reduce { share } else { 0. };
        let filled = animated_from("share", initial, share, transition, window, cx);

        let value = (model.format_value)(segment.value);
        let name = format!("{}, {}, {value}", segment.name, segment.percent());
        let ending = match &self.value {
            Some(ending) => ending(segment, window, cx),
            None => div()
                .flex()
                .gap_2()
                .child(div().medium().child(text(segment.percent()).tabular()))
                .child(
                    div()
                        .text_color(theme.muted_foreground)
                        .child(text(value).tabular()),
                )
                .into_any_element(),
        };
        let detail = self.detail.as_ref().map(|detail| {
            div()
                .mt_0p5()
                .pl(px(22.))
                .type_xs()
                .text_color(theme.muted_foreground)
                .child(detail(segment, window, cx))
        });
        let row = div()
            .id(segment.id.clone())
            .role(Role::Button)
            .aria_label(name)
            .when(model.on_select.is_some(), |this| {
                this.aria_toggled(selected.into())
            })
            .relative()
            .w_full()
            .rounded(px(12.))
            .px_3()
            .py_2()
            .bg(background)
            .cursor(CursorStyle::PointingHand)
            .track_focus(&handles[index])
            .children(ring.map(|(width, color)| {
                div()
                    .absolute()
                    .inset(px(-width))
                    .rounded(px(12. + width))
                    .border(px(width))
                    .border_color(color)
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .type_sm()
                    .child(
                        div()
                            .flex_none()
                            .size(px(10.))
                            .rounded_full()
                            .bg(segment.color),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .medium()
                            .child(text(segment.name.clone()).truncate()),
                    )
                    .child(div().flex_none().child(ending)),
            )
            .children(detail)
            .child(bar(filled, segment.color, theme.muted).mt_2().ml(px(22.)));

        let (id, hovering) = (segment.id.clone(), model.clone());
        let (chosen, selecting) = (segment.id.clone(), model.clone());
        row.hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
            .on_hover(move |hovered, window, cx| {
                hover.write(cx, *hovered);
                if *hovered {
                    hovering.set_active(Some(id.clone()), window, cx);
                } else {
                    hovering.leave(&id, window, cx);
                }
            })
            .on_click(move |_, window, cx| {
                if let Some(on_select) = &selecting.on_select {
                    on_select(&chosen, window, cx);
                }
            })
            .on_key_down(move |event, window, cx| {
                let count = handles.len();
                let next = match event.keystroke.key.as_str() {
                    "down" => (index + 1) % count,
                    "up" => (index + count - 1) % count,
                    _ => return,
                };
                cx.stop_propagation();
                window.focus(&handles[next], cx);
            })
    }
}

/// A bar filled up to `share`, whose fill is as round as one that is squeezed by `scaleX`.
fn bar(share: f32, color: Hsla, track: Hsla) -> gpui::Div {
    let fill = drawing(move |bounds, window, _| {
        let [w, h] = [bounds.size.width, bounds.size.height].map(f32::from);
        let (share, r) = (share.clamp(0., 1.), h / 2.);
        if share <= 0. {
            return;
        }
        let (end, squeezed) = (w * share, r * share);
        let left = r.min(end - squeezed);
        let path = SvgPath::builder()
            .move_to(left, 0.)
            .line_to(end - squeezed, 0.)
            .arc_to(squeezed, r, false, true, [end - squeezed, h])
            .line_to(left, h)
            .arc_to(left, r, false, true, [left, 0.])
            .close()
            .build();
        path.fill(Placement::at(bounds.origin, 1.), color, window);
    });
    div().h_1().rounded_full().bg(track).child(fill.size_full())
}
