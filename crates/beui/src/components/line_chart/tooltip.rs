//! A panel in the plot that springs after the inspected point, beside its highest visible value,
//! so that it never covers the dots it describes.

use super::{LineChartTooltipRow, Model};
use crate::{
    overlay::Side,
    prelude::*,
    shared::xy::{TooltipContent, measured, placed},
    tooltip::TooltipSurface,
};
use gpui::{Bounds, deferred};

const GAP: f32 = 16.;
/// How far the panel may reach over the axes on the left and the right.
const BLEED: (f32, f32) = (40., 12.);
/// How far it may reach out at the top and the bottom.
const OVERHANG: f32 = 8.;
/// Softer than the crosshair's: the panel trails a beat behind the point it describes.
const FOLLOW: Transition = Transition::spring(260., 28., 0.7);

/// Where a line chart's tooltip goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LineChartTooltipSide {
    /// Right of the point, left of it near the right end, and above or below it in a plot that is
    /// too narrow for either.
    #[default]
    Auto,
    /// Always left of the point, even where it leaves the plot.
    Left,
    /// Always right of the point, even where it leaves the plot.
    Right,
}

/// The inspected category, as [`LineChartTooltip::content`] gets it.
#[derive(Clone, Debug, PartialEq)]
pub struct LineChartTooltipData {
    /// Name of the inspected category.
    pub category: SharedString,
    /// Its place among the categories, from 0. One that repeats an earlier name isn't counted.
    pub index: usize,
    /// The visible lines.
    pub rows: Vec<LineChartTooltipRow>,
}

type Content = Box<dyn FnOnce(LineChartTooltipData, &mut Window, &mut App) -> AnyElement>;

/// The values of the inspected category, beside its point. Goes inside a
/// [`LineChart`](super::LineChart), after its plot.
#[derive(IntoElement)]
pub struct LineChartTooltip {
    side: LineChartTooltipSide,
    content: Option<Content>,
    style: StyleRefinement,
}

impl LineChartTooltip {
    /// Shows the category and the value of each visible line. Panics when it is drawn outside a
    /// [`LineChart`](super::LineChart).
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {
            side: LineChartTooltipSide::Auto,
            content: None,
            style: StyleRefinement::default(),
        }
    }

    /// Which side of the point it is on, [`LineChartTooltipSide::Auto`] by default.
    pub fn side(mut self, side: LineChartTooltipSide) -> Self {
        self.side = side;
        self
    }

    /// What it shows in place of the category and its values.
    pub fn content<E: IntoElement>(
        mut self,
        content: impl FnOnce(LineChartTooltipData, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.content = Some(Box::new(move |data, window, cx| {
            content(data, window, cx).into_any_element()
        }));
        self
    }
}

/// Styles the tooltip's surface.
impl Styled for LineChartTooltip {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// How the panel goes with its point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Spot {
    pub side: Side,
    /// Its top left corner in the plot.
    pub at: [f32; 2],
}

/// Where a panel of `size` goes for a point at `at` in a plot as large as `area`.
pub(super) fn spot(
    [x, y]: [f32; 2],
    [width, height]: [f32; 2],
    [area_width, area_height]: [f32; 2],
    side: LineChartTooltipSide,
) -> Spot {
    let (min_x, max_x) = (-BLEED.0, area_width + BLEED.1);
    let auto = side == LineChartTooltipSide::Auto;
    let beside_y = {
        let lowest = (area_height + OVERHANG - height).max(-OVERHANG);
        (y - height / 2.).max(-OVERHANG).min(lowest)
    };
    if side == LineChartTooltipSide::Right || auto && x + GAP + width <= max_x {
        return Spot {
            side: Side::Right,
            at: [x + GAP, beside_y],
        };
    }
    if side == LineChartTooltipSide::Left || auto && x - GAP - width >= min_x {
        return Spot {
            side: Side::Left,
            at: [x - GAP - width, beside_y],
        };
    }
    let x = (x - width / 2.).max(min_x).min(max_x - width);
    if y - GAP - height >= 0. {
        Spot {
            side: Side::Top,
            at: [x, y - GAP - height],
        }
    } else {
        Spot {
            side: Side::Bottom,
            at: [x, y + GAP],
        }
    }
}

struct State {
    index: Option<usize>,
    /// It is kept while the tooltip is closed: it barely changes from one point to the next.
    size: [f32; 2],
}

impl RenderOnce for LineChartTooltip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        // It has to be made after the plot has been laid out.
        let panel = measured("tooltip", move |bounds, window, cx| {
            match self.panel(&model, bounds, window, cx) {
                Some(panel) => panel,
                None => gpui::Empty.into_any_element(),
            }
        });
        panel.absolute().top_0().left_0().right_0().h_0()
    }
}

impl LineChartTooltip {
    fn panel(
        self,
        model: &Model,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let table = &model.series.table;
        let active = model.active().filter(|_| model.inspection.open);
        let (enter, exit) = (TooltipSurface::ENTER, TooltipSurface::EXIT);
        let presence = presence("presence", active.is_some(), enter, exit, window, cx);
        let state = window.use_keyed_state("state", cx, |_, _| State {
            index: None,
            size: [224., 96.],
        });
        let presence = presence?;
        let area = model.area.get()?;
        let (index, known_size) = state.update(cx, |state, _| {
            state.index = active.or(state.index);
            (state.index, state.size)
        });
        let index = index.filter(|index| *index < table.categories.len())?;
        let rows: Vec<_> = (model.series.visible())
            .map(|row| LineChartTooltipRow {
                id: row.id.clone(),
                name: row.name.clone(),
                color: row.color,
                value: row.values[index],
            })
            .collect();
        let highest = rows.iter().filter_map(|row| row.value).reduce(f64::max);
        let area_size = [area.size.width, area.size.height].map(f32::from);
        let at = [
            model.along(index) * area_size[0],
            model.depth(highest.unwrap_or(model.domain.max)) * area_size[1],
        ];
        let data = LineChartTooltipData {
            category: table.categories[index].clone(),
            index,
            rows,
        };
        let content = match self.content {
            Some(content) => content(data, window, cx),
            None => TooltipContent {
                title: data.category,
                rows: data.rows,
                format: model.format_value.clone(),
                total: None,
                compact: false,
                labels: model.labels.chart.clone(),
            }
            .into_any_element(),
        };
        let side = self.side;
        let mut surface = TooltipSurface::new()
            .progress(presence.progress)
            .side(spot(at, known_size, area_size, side).side)
            .max_w(px(320.).min(window.viewport_size().width - px(32.)))
            .py_2()
            .child(content);
        surface.style().refine(&self.style);
        let origin = (area.origin - bounds.origin).map(f32::from);
        let panel = placed(surface, move |size, _, window, cx| {
            let size = [size.width, size.height].map(|length| f32::from(length).round());
            let from = spot(at, known_size, area_size, side).at;
            let to = spot(at, size, area_size, side).at;
            if size != known_size {
                state.update(cx, |state, _| state.size = size);
                window.request_animation_frame();
            }
            let follow = if motion::reduced_motion(cx) {
                Transition::NONE
            } else {
                FOLLOW
            };
            let x = animated_from("x", from[0], to[0], follow, window, cx);
            let y = animated_from("y", from[1], to[1], follow, window, cx);
            point(px(origin.x + x), px(origin.y + y))
        });
        let layer = deferred(div().relative().size_full().child(panel));
        Some(div().size_full().child(layer).into_any_element())
    }
}
