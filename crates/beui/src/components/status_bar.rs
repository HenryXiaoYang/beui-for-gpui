//! Status Bar.

mod plot;
#[cfg(test)]
mod tests;

pub use plot::StatusBarPlot;

use crate::{
    interaction::BoundsTracker,
    overlay::Side,
    prelude::*,
    shared::xy::{Inspection, OnActiveChange, context, data_table, fill, provide, use_inspection},
    tooltip::Tooltip,
};
use gpui::Role;
use std::{collections::HashSet, rc::Rc};

/// One period of the history.
#[derive(Clone, Debug, PartialEq)]
pub struct StatusBarDatum {
    /// Keep it when a period's status changes. Of periods with the same id the first one shows.
    pub id: SharedString,
    /// The period, date or event, as it should read.
    pub label: SharedString,
    /// The id of a [`StatusBarStatus`].
    pub status: SharedString,
    /// Shown under the status in the tooltip, such as an incident note.
    pub description: Option<SharedString>,
}

impl StatusBarDatum {
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        status: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            status: status.into(),
            description: None,
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// A state that a period can be in.
#[derive(Clone, Debug, PartialEq)]
pub struct StatusBarStatus {
    pub id: SharedString,
    /// Its name in the legend and the tooltip.
    pub label: SharedString,
    pub color: Hsla,
}

impl StatusBarStatus {
    pub fn new(
        id: impl Into<SharedString>,
        label: impl Into<SharedString>,
        color: impl Into<Hsla>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            color: color.into(),
        }
    }

    /// The states a chart knows unless it is given others: `operational`, `degraded`, `outage`,
    /// `maintenance` and `unknown`.
    pub fn defaults(cx: &App) -> [Self; 5] {
        StatusBarLabels::default().statuses(cx)
    }
}

/// The chart's texts, for translation. Names in braces are filled in.
#[derive(Clone, Debug, PartialEq)]
pub struct StatusBarLabels {
    /// Names the chart unless it has an [`aria_label`](StatusBar::aria_label).
    pub label: SharedString,
    pub table_caption: SharedString,
    pub period: SharedString,
    pub status: SharedString,
    pub details: SharedString,
    pub legend: SharedString,
    pub inspect: SharedString,
    pub empty: SharedString,
    pub operational: SharedString,
    pub degraded: SharedString,
    pub outage: SharedString,
    pub maintenance: SharedString,
    pub unknown: SharedString,
}

impl Default for StatusBarLabels {
    fn default() -> Self {
        Self {
            label: "Status history".into(),
            table_caption: "{label} data".into(),
            period: "Period".into(),
            status: "Status".into(),
            details: "Details".into(),
            legend: "Status legend".into(),
            inspect: "{label}: inspect period".into(),
            empty: "No status data".into(),
            operational: "Operational".into(),
            degraded: "Degraded".into(),
            outage: "Outage".into(),
            maintenance: "Maintenance".into(),
            unknown: "No data".into(),
        }
    }
}

impl StatusBarLabels {
    fn statuses(&self, cx: &App) -> [StatusBarStatus; 5] {
        let status = |id: &'static str, label: &SharedString, color: u32| {
            StatusBarStatus::new(id, label.clone(), rgb(color))
        };
        [
            status("operational", &self.operational, 0x059669),
            status("degraded", &self.degraded, 0xd97706),
            status("outage", &self.outage, 0xe11d48),
            status("maintenance", &self.maintenance, 0x2563eb),
            StatusBarStatus::new("unknown", self.unknown.clone(), cx.theme().muted_foreground),
        ]
    }
}

/// A history of states as a row of bars, each with a tooltip.
///
/// Without children it is a [`StatusBarPlot`], a [`StatusBarTooltip`] and a [`StatusBarLegend`].
/// Give it these parts as children to arrange them otherwise, among anything else. Tab reaches the
/// plot, whose periods the arrow keys walk through.
///
/// ```
/// # use beui::{prelude::*, status_bar::{StatusBar, StatusBarDatum}};
/// StatusBar::new(
///     "api",
///     [
///         StatusBarDatum::new("oct-6", "Oct 6", "operational"),
///         StatusBarDatum::new("oct-7", "Oct 7", "outage").description("Down for 4 minutes."),
///     ],
/// )
/// .aria_label("API status");
/// ```
#[derive(IntoElement)]
pub struct StatusBar {
    id: ElementId,
    data: Vec<StatusBarDatum>,
    statuses: Option<Vec<StatusBarStatus>>,
    label: Option<SharedString>,
    active: Option<Option<SharedString>>,
    default_active: Option<SharedString>,
    on_active_change: Option<OnActiveChange>,
    labels: StatusBarLabels,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl StatusBar {
    /// `data` in the order to show it.
    pub fn new(id: impl Into<ElementId>, data: impl IntoIterator<Item = StatusBarDatum>) -> Self {
        Self {
            id: id.into(),
            data: data.into_iter().collect(),
            statuses: None,
            label: None,
            active: None,
            default_active: None,
            on_active_change: None,
            labels: StatusBarLabels::default(),
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// One of the [`statuses`](Self::statuses).
    pub fn status(self, status: StatusBarStatus) -> Self {
        self.statuses([status])
    }

    /// Replaces the [default](StatusBarStatus::defaults) states. A period whose status isn't among
    /// them shows in gray, named by the status's id.
    pub fn statuses(mut self, statuses: impl IntoIterator<Item = StatusBarStatus>) -> Self {
        self.statuses.get_or_insert_default().extend(statuses);
        self
    }

    /// Names the chart for assistive technology.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Makes the inspected period controlled. `None` is none.
    pub fn active(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.active = Some(id.map(Into::into));
        self
    }

    /// The period that is inspected at first.
    pub fn default_active(mut self, id: impl Into<SharedString>) -> Self {
        self.default_active = Some(id.into());
        self
    }

    /// Called with the id of the period that is now inspected.
    pub fn on_active_change(
        mut self,
        handler: impl Fn(Option<&SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_active_change = Some(Rc::new(handler));
        self
    }

    pub fn labels(mut self, labels: StatusBarLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl ParentElement for StatusBar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Styles the whole chart.
impl Styled for StatusBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What the parts read.
struct Model {
    rows: Vec<(StatusBarDatum, StatusBarStatus)>,
    ids: Rc<[SharedString]>,
    statuses: Vec<StatusBarStatus>,
    label: SharedString,
    labels: StatusBarLabels,
    inspection: Inspection,
    /// Where the bars are, for the tooltip.
    plot: BoundsTracker,
}

impl Model {
    fn active(&self) -> Option<usize> {
        self.inspection.active_index
    }

    fn of_part() -> Rc<Self> {
        context().expect("the parts of a status bar go inside a StatusBar")
    }
}

/// Pairs each period with its state.
fn rows(
    data: Vec<StatusBarDatum>,
    statuses: &[StatusBarStatus],
    unknown: Hsla,
) -> Vec<(StatusBarDatum, StatusBarStatus)> {
    let mut seen = HashSet::new();
    data.into_iter()
        .filter(|datum| seen.insert(datum.id.clone()))
        .map(|datum| {
            let known = statuses.iter().find(|status| status.id == datum.status);
            let status = known.cloned().unwrap_or_else(|| {
                StatusBarStatus::new(datum.status.clone(), datum.status.clone(), unknown)
            });
            (datum, status)
        })
        .collect()
}

impl RenderOnce for StatusBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let statuses = self
            .statuses
            .unwrap_or_else(|| self.labels.statuses(cx).to_vec());
        let rows = rows(self.data, &statuses, theme.muted_foreground);
        let ids: Rc<[_]> = rows.iter().map(|(datum, _)| datum.id.clone()).collect();
        let id = self.id.clone();
        let (inspection, plot) = window.with_id(id.clone(), |window| {
            let inspection = use_inspection(
                &ids,
                self.active,
                self.default_active,
                self.on_active_change,
                window,
                cx,
            );
            (inspection, bounds_tracker("plot-bounds", window, cx))
        });
        let label = self.label.unwrap_or_else(|| self.labels.label.clone());
        let model = Rc::new(Model {
            rows,
            ids,
            statuses,
            label: label.clone(),
            labels: self.labels,
            inspection,
            plot,
        });
        let children = if self.children.is_empty() {
            vec![
                StatusBarPlot::new().into_any_element(),
                StatusBarTooltip::new().into_any_element(),
                StatusBarLegend::new().into_any_element(),
            ]
        } else {
            self.children
        };
        let labels = &model.labels;
        let table = data_table(
            "data",
            fill(&labels.table_caption, &[("label", &label)]),
            vec![
                labels.period.clone(),
                labels.status.clone(),
                labels.details.clone(),
            ],
            {
                let model = model.clone();
                move || {
                    let rows = model.rows.iter();
                    rows.map(|(datum, status)| {
                        let details = datum.description.clone().unwrap_or_default();
                        vec![datum.label.clone(), status.label.clone(), details]
                    })
                    .collect()
                }
            },
        );
        let mut root = div()
            .id(id)
            .relative()
            .role(Role::Region)
            .aria_label(label)
            .min_w_0()
            .w_full()
            .flex()
            .flex_col()
            .gap_3()
            .children(children)
            .child(table);
        root.style().refine(&self.style);
        provide(model, root)
    }
}

/// Names a status bar's states. Goes inside a [`StatusBar`].
#[derive(IntoElement)]
pub struct StatusBarLegend {
    show_counts: bool,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl StatusBarLegend {
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {
            show_counts: false,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Says after each name how many periods have that status.
    pub fn show_counts(mut self, show_counts: bool) -> Self {
        self.show_counts = show_counts;
        self
    }
}

/// Replaces the entries.
impl ParentElement for StatusBarLegend {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for StatusBarLegend {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for StatusBarLegend {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let mut legend = div()
            .id("legend")
            .role(Role::List)
            .aria_label(model.labels.legend.clone())
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x_4()
            .gap_y_2()
            .type_xs()
            .text_color(cx.theme().muted_foreground);
        legend.style().refine(&self.style);
        if !self.children.is_empty() {
            return legend.children(self.children);
        }
        legend.children(model.statuses.iter().enumerate().map(|(index, status)| {
            let count = self.show_counts.then(|| {
                let of_status = model.rows.iter().filter(|(_, known)| known.id == status.id);
                format!("({})", of_status.count())
            });
            let name = match &count {
                Some(count) => format!("{} {count}", status.label).into(),
                None => status.label.clone(),
            };
            div()
                .id(("status", index))
                .role(Role::ListItem)
                .aria_label(name)
                .flex()
                .items_center()
                .gap_1p5()
                .child(
                    div()
                        .flex_none()
                        .h_3()
                        .w_1p5()
                        .rounded_full()
                        .bg(status.color),
                )
                .child(text(status.label.clone()))
                .children(count.map(|count| text(count).tabular()))
        }))
    }
}

/// The inspected period, as [`StatusBarTooltip::content`] gets it.
#[derive(Clone, Copy, Debug)]
pub struct StatusBarTooltipData<'a> {
    pub datum: &'a StatusBarDatum,
    pub status: &'a StatusBarStatus,
    pub index: usize,
}

type Content = Box<dyn FnOnce(StatusBarTooltipData, &mut Window, &mut App) -> AnyElement>;

/// Says what the inspected period of a status bar was like. Goes inside a [`StatusBar`].
#[derive(IntoElement)]
pub struct StatusBarTooltip {
    side: Side,
    content: Option<Content>,
    style: StyleRefinement,
}

impl StatusBarTooltip {
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {
            side: Side::Top,
            content: None,
            style: StyleRefinement::default(),
        }
    }

    /// The side it prefers, [`Side::Top`] by default.
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// What it shows in place of the period, the status and the description.
    pub fn content<E: IntoElement>(
        mut self,
        content: impl FnOnce(StatusBarTooltipData, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.content = Some(Box::new(move |data, window, cx| {
            content(data, window, cx).into_any_element()
        }));
        self
    }
}

/// Styles the tooltip's surface.
impl Styled for StatusBarTooltip {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for StatusBarTooltip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        // It stays to fade out, saying what it said.
        let shown = window.use_keyed_state("tooltip-row", cx, |_, _| None);
        let active = shown.update(cx, |shown, _| {
            *shown = model
                .active()
                .or(*shown)
                .filter(|index| *index < model.rows.len());
            *shown
        });
        let content = active.map(|index| {
            let (datum, status) = &model.rows[index];
            let data = StatusBarTooltipData {
                datum,
                status,
                index,
            };
            match self.content {
                Some(content) => content(data, window, cx),
                None => default_content(data, cx),
            }
        });
        let open = model.inspection.open && model.active().is_some();
        let count = model.rows.len().max(1) as f32;
        let inspection = model.inspection.clone();
        let mut tooltip = Tooltip::new("tooltip")
            .side(self.side)
            .anchor_point((active.unwrap_or(0) as f32 + 0.5) / count, 0.1)
            .open(open)
            .on_open_change(move |open, _, cx| inspection.set_open(open, cx))
            .max_w(px(256.));
        if let Some(bounds) = model.plot.get(cx) {
            tooltip = tooltip.anchor(bounds);
        }
        if let Some(content) = content {
            tooltip = tooltip.content(content);
        }
        tooltip.style().refine(&self.style);
        tooltip
    }
}

fn default_content(data: StatusBarTooltipData, cx: &App) -> AnyElement {
    let muted = cx.theme().muted_foreground;
    div()
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .text_color(muted)
                .child(text(data.datum.label.clone())),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .medium()
                .child(
                    div()
                        .flex_none()
                        .size_1p5()
                        .rounded_full()
                        .bg(data.status.color),
                )
                .child(text(data.status.label.clone())),
        )
        .children(
            (data.datum.description.clone())
                .map(|description| div().text_color(muted).child(text(description))),
        )
        .into_any_element()
}
