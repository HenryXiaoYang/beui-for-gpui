//! The funnel itself.

use super::{
    FunnelChartDirection, Model,
    model::{Outline, Row},
    percent,
};
use crate::{
    interaction::focus_visible,
    number::NumberTicker,
    prelude::*,
    shared::xy::fill,
    tooltip::Tooltip,
    vector::{Placement, SvgPath, drawing},
};
use gpui::{CursorStyle, Role, Size};
use std::time::Duration;

const COLORS: [u32; 5] = [0x1d4ed8, 0x0285f7, 0x0ea5e9, 0x06b6d4, 0x14b8a6];

/// The stages of a funnel chart with their tooltips, and a line that names them. Goes inside a
/// [`FunnelChart`](super::FunnelChart). It scrolls sideways where there is too little room.
#[derive(IntoElement)]
pub struct FunnelChartPlot {
    style: StyleRefinement,
}

impl FunnelChartPlot {
    /// 300px high when it narrows to the right, else 72px for each stage and 320px at least. Panics
    /// when it is drawn outside a [`FunnelChart`](super::FunnelChart).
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

impl Styled for FunnelChartPlot {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for FunnelChartPlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let model = Model::of_part();
        let rows = &model.data.rows;
        let mut root = div();
        if rows.is_empty() {
            root = root
                .py_16()
                .text_center()
                .type_sm()
                .text_color(theme.muted_foreground)
                .child(text(model.labels.empty.clone()));
            root.style().refine(&self.style);
            return root;
        }
        let color = |index: usize| {
            let own = rows[index].stage.color;
            own.unwrap_or_else(|| rgb(COLORS[index % COLORS.len()]).into())
        };
        let transition = if motion::reduced_motion(cx) {
            Transition::NONE
        } else {
            Transition::tween(0.28, Ease::OUT)
        };
        let shapes: Vec<_> = (0..rows.len())
            .map(|index| {
                let target = model.data.outline(index, model.direction);
                let id = rows[index].stage.id.clone();
                let outline = window.with_id("outlines", |window| {
                    animated(id, target, transition, window, cx)
                });
                (outline, color(index))
            })
            .collect();
        let shapes = drawing(move |bounds, window, _| {
            let at = Placement::at(bounds.origin, 1.);
            for (outline, color) in shapes {
                path(&outline, bounds.size.map(f32::from)).fill(at, color, window);
            }
        });
        let stages: Vec<_> = (0..rows.len())
            .map(|index| {
                window.with_id(rows[index].stage.id.clone(), |window| {
                    stage(&model, index, window, cx)
                })
            })
            .collect();
        let count = rows.len() as f32;
        let (height, width) = match model.direction {
            FunnelChartDirection::Horizontal => (300., count * 110.),
            FunnelChartDirection::Vertical => ((count * 72.).max(320.), 240.),
        };
        let stages = div()
            .id("stages")
            .role(Role::List)
            .aria_label(model.labels.stages.clone())
            .cover()
            .flex()
            .when(model.direction == FunnelChartDirection::Vertical, |this| {
                this.flex_col()
            })
            .children(stages);
        let names = rows.iter().enumerate().map(|(index, row)| {
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().flex_none().size_2().rounded_full().bg(color(index)))
                .child(text(row.stage.label.clone()))
                .child(
                    div()
                        .mono()
                        .type_px(11., 44. / 3.)
                        .text_color(theme.muted_foreground)
                        .child(text(percent(row.conversion))),
                )
        });
        let mut scroller = div().id("scroll").w_full().overflow_x_scroll();
        scroller.style().restrict_scroll_to_axis = Some(true);
        root = root
            .flex()
            .flex_col()
            .gap_5()
            .child(
                scroller.child(
                    div()
                        .relative()
                        .w_full()
                        .h(px(height))
                        .min_w(px(width))
                        .child(shapes.cover())
                        .child(stages),
                ),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .justify_center()
                    .gap_x_6()
                    .gap_y_3()
                    .type_xs()
                    .children(names),
            );
        root.style().refine(&self.style);
        root
    }
}

fn path(outline: &Outline, size: Size<f32>) -> SvgPath {
    let at = |index: usize| {
        [
            outline[index * 2] * size.width,
            outline[index * 2 + 1] * size.height,
        ]
    };
    let ([x, y], [left, bottom]) = (at(0), at(7));
    SvgPath::builder()
        .move_to(x, y)
        .cubic_to(at(1), at(2), at(3))
        .cubic_to(at(4), at(5), at(6))
        .line_to(left, bottom)
        .cubic_to(at(8), at(9), at(10))
        .cubic_to(at(11), at(12), at(13))
        .close()
        .build()
}

/// The part of the plot that belongs to one stage: its count, and what tells more about it.
fn stage(
    model: &Model,
    index: usize,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let row = &model.data.rows[index];
    let value = (model.format_value)(row.stage.value);
    let label = fill(
        &model.labels.stage,
        &[
            ("stage", &row.stage.label),
            ("value", &value),
            ("unit", &model.unit),
            ("percent", &percent(row.conversion)),
        ],
    );
    let pointer = pointer("pointer", window, cx);
    let background = if pointer.hovered {
        alpha(theme.foreground, 0.05)
    } else {
        gpui::transparent_black()
    };
    let background = animated("background", background, Transition::CSS, window, cx);
    let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true));
    let focus = focus.read(cx).clone();
    let ringed = focus_visible("ring", &focus, window, cx);
    let button = div()
        .id(row.stage.id.clone())
        .role(Role::Button)
        .aria_label(label)
        .relative()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .bg(background)
        .cursor(CursorStyle::PointingHand)
        .track_focus(&focus)
        .child(
            div()
                .rounded_full()
                .bg(alpha(theme.background, 0.85))
                .px_2()
                .py_1()
                .mono()
                .type_xs()
                .medium()
                .child(text(value.clone()).tabular()),
        )
        .when(ringed, |this| {
            this.child(div().cover().border_2().border_color(theme.ring))
        });
    let tooltip = Tooltip::new("tooltip")
        .content(content(model, index, row, value, theme.muted_foreground))
        .child(pointer.track(button));
    div()
        .id(("stage", index))
        .role(Role::ListItem)
        .flex_1()
        .min_w_0()
        .min_h_0()
        .child(tooltip)
}

fn content(
    model: &Model,
    index: usize,
    row: &Row,
    value: SharedString,
    muted: Hsla,
) -> impl IntoElement + use<> {
    let labels = &model.labels;
    let quiet = |line: SharedString| div().text_color(muted).child(text(line));
    let change = if row.change > 0. {
        &labels.gained
    } else {
        &labels.dropped
    };
    let difference = (model.format_value)(row.change.abs());
    let share = |template, value| fill(template, &[("percent", &percent(value))]);
    div()
        .flex()
        .flex_col()
        .gap_1p5()
        .type_xs()
        .child(quiet(row.stage.label.clone()))
        .child(
            NumberTicker::new("value", row.stage.value)
                .format(move |_| value)
                .suffix(format!(" {}", model.unit))
                .duration(Duration::from_millis(350))
                .start_on_view(false)
                .mono(),
        )
        .when(index > 0, |this| {
            this.child(text(share(&labels.from_previous, row.step)))
                .child(quiet(fill(change, &[("value", &difference)])))
        })
        .child(quiet(share(&labels.of_start, row.conversion)))
}
