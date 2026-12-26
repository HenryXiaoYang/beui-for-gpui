//! Donut Chart.

mod center;
mod legend;
mod model;
mod plot;
#[cfg(test)]
mod tests;

pub use center::DonutChartCenter;
pub use legend::DonutChartLegend;
pub use model::{DonutPlacedSegment, DonutSegment};
pub use plot::DonutChartPlot;

use crate::{
    format::NumberFormat,
    prelude::*,
    shared::xy::{Format, OnActiveChange, context, provide, sm},
};
use gpui::Entity;
use std::rc::Rc;

/// The chart's texts, for translation.
#[derive(Clone, Debug, PartialEq)]
pub struct DonutChartLabels {
    /// Names the chart for screen readers unless it has an [`aria_label`](DonutChart::aria_label),
    /// "Donut chart" by default.
    pub label: SharedString,
    /// Caption under the total in the center while no segment is focused, "Total" by default.
    pub total: SharedString,
}

impl Default for DonutChartLabels {
    fn default() -> Self {
        Self {
            label: "Donut chart".into(),
            total: "Total".into(),
        }
    }
}

type OnSelect = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// A ring of rounded segments with a linked readout in its center and a legend.
///
/// Without children it is a [`DonutChartPlot`] around a [`DonutChartCenter`], and a
/// [`DonutChartLegend`]. Give it these parts as children to arrange them otherwise, among anything
/// else. Pointing at a segment, or at its row in the legend, focuses it everywhere. Tab reaches
/// the rows, and the up and down arrows move between them. A share too small for its round ends is
/// drawn as a dot.
///
/// Ring and legend stand side by side as soon as the window, not the chart, is 640 pixels wide. In a
/// narrow card put them below each other with the parts, or long names and numbers overlap.
///
/// ```
/// # use beui::{donut_chart::{DonutChart, DonutSegment}, format::NumberFormat, prelude::*};
/// DonutChart::new(
///     "revenue",
///     [
///         DonutSegment::new("team", "Team", rgb(0x2563eb), 42_900.),
///         DonutSegment::new("starter", "Starter", rgb(0xfbbf24), 18_400.),
///     ],
/// )
/// .format_value(|value| NumberFormat::new().currency("$").decimals(0).format(value))
/// .aria_label("Monthly revenue by plan");
/// ```
#[derive(IntoElement)]
pub struct DonutChart {
    id: ElementId,
    segments: Vec<DonutSegment>,
    thickness: f32,
    gap: f32,
    active: Option<Option<SharedString>>,
    default_active: Option<SharedString>,
    on_active_change: Option<OnActiveChange>,
    on_select: Option<OnSelect>,
    selected: Option<SharedString>,
    format_value: Format,
    label: Option<SharedString>,
    labels: DonutChartLabels,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl DonutChart {
    /// `segments` clockwise from the top. Those without a positive value are left out.
    pub fn new(id: impl Into<ElementId>, segments: impl IntoIterator<Item = DonutSegment>) -> Self {
        Self {
            id: id.into(),
            segments: segments.into_iter().collect(),
            thickness: 22.,
            gap: 3.,
            active: None,
            default_active: None,
            on_active_change: None,
            on_select: None,
            selected: None,
            format_value: Rc::new(|value| NumberFormat::new().format(value).into()),
            label: None,
            labels: DonutChartLabels::default(),
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// How thick the ring is, 22 by default, where the whole chart is 200 wide.
    pub fn thickness(mut self, thickness: f32) -> Self {
        self.thickness = thickness.clamp(1., 90.);
        self
    }

    /// Degrees of empty space between neighbours, 3 by default.
    pub fn gap(mut self, degrees: f32) -> Self {
        self.gap = degrees.max(0.);
        self
    }

    /// Makes the focused segment controlled: the one with this id, or none for `None`. Change it in
    /// [`on_active_change`](Self::on_active_change), or pointing does nothing.
    pub fn active(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.active = Some(id.map(Into::into));
        self
    }

    /// Id of the segment that is focused until the user points at another.
    pub fn default_active(mut self, id: impl Into<SharedString>) -> Self {
        self.default_active = Some(id.into());
        self
    }

    /// Called with the id of the segment that the pointer or the keyboard focuses, and with `None`
    /// when it leaves.
    pub fn on_active_change(
        mut self,
        handler: impl Fn(Option<&SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_active_change = Some(Rc::new(handler));
        self
    }

    /// Called with the id of a segment when its row in the legend is pressed. Pressing the ring
    /// does nothing. To mark the row, pass the id to [`selected`](Self::selected).
    pub fn on_select(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Id of the segment whose row in the legend has a border, none by default. The chart doesn't
    /// change it itself.
    pub fn selected(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.selected = id.map(Into::into);
        self
    }

    /// Writes values in the center and the legend. With commas and up to three decimals by default.
    pub fn format_value<S: Into<SharedString>>(
        mut self,
        format: impl Fn(f64) -> S + 'static,
    ) -> Self {
        self.format_value = Rc::new(move |value| format(value).into());
        self
    }

    /// Names the chart for screen readers, in place of the one in [`labels`](Self::labels).
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Replaces the chart's own texts, which are in English by default.
    pub fn labels(mut self, labels: DonutChartLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl ParentElement for DonutChart {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Styles the whole chart.
impl Styled for DonutChart {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

struct Focus {
    /// The segment that was last asked for, which a controlled chart needn't show.
    requested: Option<SharedString>,
    /// The segment under the pointer in the ring.
    over: Option<SharedString>,
    /// The row that has the keyboard's focus.
    row: Option<SharedString>,
}

/// What the parts read.
struct Model {
    placed: Vec<DonutPlacedSegment>,
    total: f64,
    radius: f32,
    thickness: f32,
    active: Option<SharedString>,
    focus: Entity<Focus>,
    on_active_change: Option<OnActiveChange>,
    on_select: Option<OnSelect>,
    selected: Option<SharedString>,
    format_value: Format,
    label: SharedString,
    labels: DonutChartLabels,
}

impl Model {
    fn of_part() -> Rc<Self> {
        context().expect("the parts of a donut chart go inside a DonutChart")
    }

    fn set_active(&self, id: Option<SharedString>, window: &mut Window, cx: &mut App) {
        let changed = self.focus.update(cx, |focus, cx| {
            cx.notify();
            std::mem::replace(&mut focus.requested, id.clone()) != id
        });
        if changed && let Some(on_active_change) = &self.on_active_change {
            on_active_change(id.as_ref(), window, cx);
        }
    }

    /// The pointer has left `id`. GPUI may tell of the segment it went to first.
    fn leave(&self, id: &SharedString, window: &mut Window, cx: &mut App) {
        if self.focus.read(cx).requested.as_ref() == Some(id) {
            self.set_active(None, window, cx);
        }
    }
}

impl RenderOnce for DonutChart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let radius = model::radius(self.thickness);
        let (placed, total) = model::place(self.segments, radius, self.thickness, self.gap);
        let id = self.id.clone();
        let focus = window.with_id(id.clone(), |window| {
            window.use_keyed_state("focus", cx, |_, _| Focus {
                requested: self.default_active,
                over: None,
                row: None,
            })
        });
        let requested = focus.update(cx, |focus, _| {
            if let Some(controlled) = self.active {
                focus.requested = controlled;
            }
            focus.requested.clone()
        });
        let model = Rc::new(Model {
            // A segment that left the data clears the focus.
            active: requested.filter(|id| placed.iter().any(|segment| segment.id == *id)),
            placed,
            total,
            radius,
            thickness: self.thickness,
            focus,
            on_active_change: self.on_active_change,
            on_select: self.on_select,
            selected: self.selected,
            format_value: self.format_value,
            label: self.label.unwrap_or_else(|| self.labels.label.clone()),
            labels: self.labels,
        });
        let children = if self.children.is_empty() {
            let wide = sm(window);
            let plot = DonutChartPlot::new().child(DonutChartCenter::new());
            let layout = div()
                .flex()
                .gap_6()
                .map(|this| {
                    if wide {
                        this.items_center()
                    } else {
                        this.flex_col()
                    }
                })
                .child(
                    div()
                        .min_w_0()
                        .map(|this| {
                            if wide {
                                this.w(px(256.))
                            } else {
                                this.w_full()
                            }
                        })
                        .child(plot),
                )
                .child(
                    div()
                        .min_w_0()
                        .when(wide, |this| this.flex_1())
                        .child(DonutChartLegend::new()),
                );
            vec![layout.into_any_element()]
        } else {
            self.children
        };
        let mut root = div().id(id).w_full().children(children);
        root.style().refine(&self.style);
        provide(model, root)
    }
}
