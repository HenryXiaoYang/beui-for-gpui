//! Heat Calendar.

mod grid;
mod legend;
mod model;
mod tooltip;

pub use grid::HeatCalendarGrid;
pub use legend::HeatCalendarLegend;
pub use model::{HeatCalendarCell, HeatCalendarSelection};
pub use tooltip::{HeatCalendarTooltip, HeatCalendarTooltipData};

use crate::{
    interaction::BoundsTracker,
    prelude::*,
    shared::xy::{Cells, Tip, context, provide},
};
use gpui::Entity;
use jiff::{civil::Date, tz::TimeZone};
use model::Days;
use std::rc::Rc;

/// How strong the color is on each level. 0 is an empty cell.
const STEPS: [f32; 5] = [0., 0.24, 0.46, 0.7, 0.94];
const CELL: f32 = 16.;
const GAP: f32 = 4.;
const MONTH_ROW: f32 = 12.;

/// The chart's texts, for translation. Names in braces are filled in.
#[derive(Clone, Debug, PartialEq)]
pub struct HeatCalendarLabels {
    /// Follows every count unless there is a [`unit`](HeatCalendar::unit), "commits" by default.
    pub unit: SharedString,
    /// Read out by screen readers for a day, "{count} {unit} on {date}" by default.
    pub cell: SharedString,
    /// First and last date, in the legend and in the tooltip of a range. "{start} – {end}" by
    /// default.
    pub range: SharedString,
    /// Length of a range in its tooltip, "{days} days" by default.
    pub days: SharedString,
    /// Before the faintest color in the legend, "less" by default.
    pub less: SharedString,
    /// After the strongest color in the legend, "more" by default.
    pub more: SharedString,
    /// Read out by screen readers for a color in the legend, "Show activity level {level}" by
    /// default. `{level}` goes from 0 to 4.
    pub level: SharedString,
}

impl Default for HeatCalendarLabels {
    fn default() -> Self {
        Self {
            unit: "commits".into(),
            cell: "{count} {unit} on {date}".into(),
            range: "{start} – {end}".into(),
            days: "{days} days".into(),
            less: "less".into(),
            more: "more".into(),
            level: "Show activity level {level}".into(),
        }
    }
}

/// How much of a date a heat calendar writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeatCalendarDateStyle {
    /// The month above its first column: "Oct".
    Month,
    /// An end of a range: "Oct 7".
    Short,
    /// A day in the tooltip and for assistive technology: "Wed, Oct 7".
    Long,
}

type FormatDate = Rc<dyn Fn(Date, HeatCalendarDateStyle) -> SharedString>;
type OnSelectionChange = Rc<dyn Fn(Option<HeatCalendarSelection>, &mut Window, &mut App)>;

/// Weeks of activity in strengths of one color, a column for each week.
///
/// Pointing at a day tells its count. A click anchors a range there, which then follows the pointer
/// and adds up its days, a second click ends it, and a third one or Escape clears it. Tab reaches
/// every day.
///
/// Without children it is a [`HeatCalendarGrid`] with a [`HeatCalendarTooltip`], and a
/// [`HeatCalendarLegend`]. Give it these parts as children to arrange them otherwise, among
/// anything else.
///
/// ```
/// # use beui::heat_calendar::HeatCalendar;
/// HeatCalendar::new("activity", [vec![0.2, 0.9, 0.], vec![0.5, 1., 0.4]])
///     .weeks(2)
///     .max_count(20.)
///     .unit("ships")
///     .end_date(jiff::civil::date(2026, 10, 7));
/// ```
#[derive(IntoElement)]
pub struct HeatCalendar {
    id: ElementId,
    values: Vec<Vec<f32>>,
    unit: Option<SharedString>,
    weeks: usize,
    max_count: f64,
    end_date: Option<Date>,
    color: Option<Hsla>,
    selection: Option<Option<HeatCalendarSelection>>,
    default_selection: Option<HeatCalendarSelection>,
    on_selection_change: Option<OnSelectionChange>,
    format_date: FormatDate,
    labels: HeatCalendarLabels,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl HeatCalendar {
    /// `values` from 0 to 1, for each week from the oldest one and in it for each day from Monday.
    /// Missing ones are 0.
    pub fn new(id: impl Into<ElementId>, values: impl IntoIterator<Item = Vec<f32>>) -> Self {
        Self {
            id: id.into(),
            values: values.into_iter().collect(),
            unit: None,
            weeks: 16,
            max_count: 14.,
            end_date: None,
            color: None,
            selection: None,
            default_selection: None,
            on_selection_change: None,
            format_date: Rc::new(english),
            labels: HeatCalendarLabels::default(),
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// The noun after every count, "commits" by default.
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// The number of columns, 16 by default.
    pub fn weeks(mut self, weeks: usize) -> Self {
        self.weeks = weeks.max(1);
        self
    }

    /// The count that a value of 1 stands for, 14 by default.
    pub fn max_count(mut self, count: f64) -> Self {
        self.max_count = count;
        self
    }

    /// The last day, by default today in UTC.
    pub fn end_date(mut self, date: Date) -> Self {
        self.end_date = Some(date);
        self
    }

    /// The color at full strength, the theme's accent by default.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// Makes the selection controlled: this day or range, or `None` for none. One with a day
    /// outside the calendar doesn't show.
    pub fn selection(mut self, selection: Option<HeatCalendarSelection>) -> Self {
        self.selection = Some(selection);
        self
    }

    /// What is selected at first. One with a day outside the calendar is dropped.
    pub fn default_selection(mut self, selection: HeatCalendarSelection) -> Self {
        self.default_selection = Some(selection);
        self
    }

    /// Called with the new selection, or `None` when it is cleared.
    pub fn on_selection_change(
        mut self,
        handler: impl Fn(Option<HeatCalendarSelection>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_change = Some(Rc::new(handler));
        self
    }

    /// Writes every date. They are in English by default, whatever the user's language.
    pub fn format_date<S: Into<SharedString>>(
        mut self,
        format: impl Fn(Date, HeatCalendarDateStyle) -> S + 'static,
    ) -> Self {
        self.format_date = Rc::new(move |date, style| format(date, style).into());
        self
    }

    /// Replaces the chart's own texts, which are in English by default. Dates come from
    /// [`format_date`](Self::format_date).
    pub fn labels(mut self, labels: HeatCalendarLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl ParentElement for HeatCalendar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Styles the whole chart, which is as wide as its content.
impl Styled for HeatCalendar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

type State = Cells<HeatCalendarCell, HeatCalendarSelection>;

/// What the parts read.
struct Model {
    days: Days,
    unit: SharedString,
    color: Hsla,
    empty: Hsla,
    selection: Option<HeatCalendarSelection>,
    hover: Option<HeatCalendarCell>,
    /// The only level that isn't dimmed, and where the legend keeps it.
    step: Option<usize>,
    pointed_step: Entity<Option<usize>>,
    state: Entity<State>,
    controlled: bool,
    on_selection_change: Option<OnSelectionChange>,
    format_date: FormatDate,
    labels: HeatCalendarLabels,
    /// Where the grid is, for the tooltip.
    grid: BoundsTracker,
}

impl Model {
    fn of_part() -> Rc<Self> {
        context().expect("the parts of a heat calendar go inside a HeatCalendar")
    }

    fn pinned(&self) -> Option<HeatCalendarCell> {
        self.selection.map(|selection| selection.start)
    }

    fn range_end(&self) -> Option<HeatCalendarCell> {
        self.selection.and_then(|selection| selection.end)
    }

    /// The first and the last cell of the range, which follows the pointer until it is ended.
    fn span(&self) -> Option<(usize, usize)> {
        let start = self.pinned()?;
        let end = self.range_end().or(self.hover).unwrap_or(start);
        let (start, end) = (start.index(), end.index());
        Some((start.min(end), start.max(end)))
    }

    /// The cell that the others make room for.
    fn hot(&self) -> Option<HeatCalendarCell> {
        self.hover.or(self.range_end()).or(self.pinned())
    }

    /// The cell with the tooltip, and whether it shows.
    fn tip(&self, cx: &App) -> Option<(HeatCalendarCell, Tip, bool)> {
        let state = self.state.read(cx);
        state.tip(self.range_end(), self.hover, self.pinned())
    }

    fn fill(&self, level: usize) -> Hsla {
        match level {
            0 => self.empty,
            level => alpha(self.color, STEPS[level]),
        }
    }

    fn select(&self, next: Option<HeatCalendarSelection>, window: &mut Window, cx: &mut App) {
        if next == self.selection {
            return;
        }
        let controlled = self.controlled;
        self.state
            .update(cx, |state, cx| state.select(next, controlled, cx));
        if let Some(on_selection_change) = &self.on_selection_change {
            on_selection_change(next, window, cx);
        }
    }

    fn range(&self, first: Date, last: Date) -> SharedString {
        let short = |date| (self.format_date)(date, HeatCalendarDateStyle::Short);
        let (start, end) = (short(first), short(last));
        let values = [("start", &*start), ("end", &*end)];
        crate::shared::xy::fill(&self.labels.range, &values)
    }
}

fn english(date: Date, style: HeatCalendarDateStyle) -> SharedString {
    let format = match style {
        HeatCalendarDateStyle::Month => "%b",
        HeatCalendarDateStyle::Short => "%b %-d",
        HeatCalendarDateStyle::Long => "%a, %b %-d",
    };
    date.strftime(format).to_string().into()
}

impl RenderOnce for HeatCalendar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let today = || crate::env::now(cx).with_time_zone(TimeZone::UTC).date();
        let end = self.end_date.unwrap_or_else(today);
        let days = Days::new(self.weeks, self.values, self.max_count, end);
        let id = self.id.clone();
        let (state, pointed_step, grid) = window.with_id(id.clone(), |window| {
            let state =
                window.use_keyed_state("state", cx, |_, _| State::new(self.default_selection));
            let step = window.use_keyed_state("step", cx, |_, _| None);
            (state, step, bounds_tracker("grid-bounds", window, cx))
        });
        let (selection, hover) = state.update(cx, |state, _| {
            state.hover = state.hover.filter(|cell| days.has(*cell));
            state.selection = state.selection.filter(|selection| days.holds(selection));
            let selection = match self.selection {
                Some(controlled) => controlled.filter(|selection| days.holds(selection)),
                None => state.selection,
            };
            (selection, state.hover)
        });
        let model = Rc::new(Model {
            days,
            unit: self.unit.unwrap_or_else(|| self.labels.unit.clone()),
            color: self.color.unwrap_or(theme.accent),
            empty: alpha(theme.foreground, 0.06),
            selection,
            hover,
            step: *pointed_step.read(cx),
            pointed_step,
            state,
            controlled: self.selection.is_some(),
            on_selection_change: self.on_selection_change,
            format_date: self.format_date,
            labels: self.labels,
            grid,
        });
        let children = if self.children.is_empty() {
            vec![
                HeatCalendarGrid::new()
                    .child(HeatCalendarTooltip::new())
                    .into_any_element(),
                HeatCalendarLegend::new().into_any_element(),
            ]
        } else {
            self.children
        };
        let mut root = div().id(id).max_w_full().children(children);
        root.style().refine(&self.style);
        // A row lets it be as wide as its content.
        provide(model, div().flex().max_w_full().child(root))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Render, TestAppContext};

    struct Stage(usize);

    impl Render for Stage {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            // One week, no values and a selection that isn't there; then data; then less of it.
            let data: [(usize, Vec<Vec<f32>>); 3] =
                [(1, vec![]), (6, vec![vec![1.; 9]; 8]), (2, vec![vec![]])];
            let (weeks, values) = data[self.0].clone();
            let chart = HeatCalendar::new("chart", values)
                .weeks(weeks)
                .end_date(jiff::civil::date(2026, 10, 7))
                .default_selection(HeatCalendarSelection::new(HeatCalendarCell::new(5, 1)));
            crate::interaction::browser_focus(div().size_full().child(chart), window, cx)
        }
    }

    #[gpui::test]
    fn data_can_change_under_the_focus(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let (stage, cx) = cx.add_window_view(|_, _| Stage(0));
        for data in [0, 1, 2, 0, 1] {
            stage.update(cx, |stage, cx| {
                stage.0 = data;
                cx.notify();
            });
            // Anchors a range, ends it and clears it.
            cx.simulate_keystrokes("tab enter shift-tab enter tab tab enter escape");
            cx.run_until_parked();
        }
    }
}
