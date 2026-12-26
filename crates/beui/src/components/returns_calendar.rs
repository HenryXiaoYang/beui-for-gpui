//! Returns Calendar.

mod grid;
mod model;
mod tooltip;

pub use grid::ReturnsCalendarGrid;
pub use model::{ReturnsCalendarCell, ReturnsCalendarSelection};
pub use tooltip::{ReturnsCalendarTooltip, ReturnsCalendarTooltipData};

use crate::{
    color::cap_lightness,
    interaction::BoundsTracker,
    prelude::*,
    shared::xy::{Cells, Tip, context, provide},
};
use gpui::Entity;
use model::{Returns, Span};
use std::rc::Rc;

/// The chart's texts, for translation. Names in braces are filled in.
#[derive(Clone, Debug, PartialEq)]
pub struct ReturnsCalendarLabels {
    /// Above the column of totals, "Year" by default.
    pub year: SharedString,
    /// The names of the months in tooltips and for screen readers, "Jan" to "Dec" by default.
    pub month_names: [SharedString; 12],
    /// The names of the months above their columns, "J" to "D" by default.
    pub month_initials: [SharedString; 12],
    /// What a screen reader says of a month, "{month} {year} {value}%" by default.
    pub month_cell: SharedString,
    /// What a screen reader says of a total, "{year} {value}% for the year" by default.
    pub year_cell: SharedString,
    /// In the tooltip of a range of totals, "{count} years" by default.
    pub years: SharedString,
    /// In the tooltip of a range of months, "{count} months" by default.
    pub months: SharedString,
    /// In the tooltip of a single total, "for the year" by default.
    pub for_year: SharedString,
}

impl Default for ReturnsCalendarLabels {
    fn default() -> Self {
        const NAMES: [&str; 12] = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        Self {
            year: "Year".into(),
            month_names: NAMES.map(SharedString::from),
            month_initials: NAMES.map(|name| name[..1].into()),
            month_cell: "{month} {year} {value}%".into(),
            year_cell: "{year} {value}% for the year".into(),
            years: "{count} years".into(),
            months: "{count} months".into(),
            for_year: "for the year".into(),
        }
    }
}

type OnSelectionChange = Rc<dyn Fn(Option<ReturnsCalendarSelection>, &mut Window, &mut App)>;

/// Monthly returns, a row for each year with its compounded total at the end.
///
/// Pointing at a month or a total tells its value. A click anchors a range there, which then
/// follows the pointer and compounds its months, a second click ends it, and a third one or Escape
/// clears it. Tab reaches every cell.
///
/// Without children it is a [`ReturnsCalendarGrid`] with a [`ReturnsCalendarTooltip`]. Give it
/// these parts as children to arrange them otherwise, among anything else.
///
/// ```
/// # use beui::returns_calendar::ReturnsCalendar;
/// ReturnsCalendar::new(
///     "returns",
///     [
///         (2025, vec![1.2, -0.4, 3.1, 0.8, 2.2, -1.9, 0.3, 4.4, -2.6, 1.7, 0.9, 2.8]),
///         (2026, vec![-3.2, 5.1, 0.6]),
///     ],
/// );
/// ```
#[derive(IntoElement)]
pub struct ReturnsCalendar {
    id: ElementId,
    returns: Returns,
    selection: Option<Option<ReturnsCalendarSelection>>,
    default_selection: Option<ReturnsCalendarSelection>,
    on_selection_change: Option<OnSelectionChange>,
    labels: ReturnsCalendarLabels,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl ReturnsCalendar {
    /// `years` from the top, each with its returns in percent from January. Missing ones and what
    /// isn't a finite number are 0.
    pub fn new(id: impl Into<ElementId>, years: impl IntoIterator<Item = (i32, Vec<f64>)>) -> Self {
        Self {
            id: id.into(),
            returns: Returns::new(years),
            selection: None,
            default_selection: None,
            on_selection_change: None,
            labels: ReturnsCalendarLabels::default(),
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// The selected cell or range, for controlled use. `None` selects nothing.
    pub fn selection(mut self, selection: Option<ReturnsCalendarSelection>) -> Self {
        self.selection = Some(selection);
        self
    }

    /// The cell or range that is selected at first. None by default.
    pub fn default_selection(mut self, selection: ReturnsCalendarSelection) -> Self {
        self.default_selection = Some(selection);
        self
    }

    /// Called with the new selection, or `None` when it is cleared.
    pub fn on_selection_change(
        mut self,
        handler: impl Fn(Option<ReturnsCalendarSelection>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_change = Some(Rc::new(handler));
        self
    }

    /// The chart's texts in another language. English by default.
    pub fn labels(mut self, labels: ReturnsCalendarLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl ParentElement for ReturnsCalendar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Styles the whole chart, which is 480px wide if it has room.
impl Styled for ReturnsCalendar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

type State = Cells<ReturnsCalendarCell, ReturnsCalendarSelection>;

/// What the parts read.
struct Model {
    returns: Returns,
    selection: Option<ReturnsCalendarSelection>,
    hover: Option<ReturnsCalendarCell>,
    span: Option<Span>,
    state: Entity<State>,
    controlled: bool,
    on_selection_change: Option<OnSelectionChange>,
    labels: ReturnsCalendarLabels,
    /// Where the grid is, for the tooltip.
    grid: BoundsTracker,
}

impl Model {
    fn of_part() -> Rc<Self> {
        context().expect("the parts of a returns calendar go inside a ReturnsCalendar")
    }

    fn pinned(&self) -> Option<ReturnsCalendarCell> {
        self.selection.map(|selection| selection.start)
    }

    fn range_end(&self) -> Option<ReturnsCalendarCell> {
        self.selection.and_then(|selection| selection.end)
    }

    /// The cell that the others step back for.
    fn hot(&self) -> Option<ReturnsCalendarCell> {
        self.hover.or(self.range_end()).or(self.pinned())
    }

    /// The cell with the tooltip, and whether it shows.
    fn tip(&self, cx: &App) -> Option<(ReturnsCalendarCell, Tip, bool)> {
        let state = self.state.read(cx);
        state.tip(self.range_end(), self.hover, self.pinned())
    }

    fn select(&self, next: Option<ReturnsCalendarSelection>, window: &mut Window, cx: &mut App) {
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
}

/// The color of a gain or a loss.
fn hue(value: f64, cx: &App) -> Hsla {
    let theme = cx.theme();
    if value >= 0. {
        theme.success
    } else {
        theme.destructive
    }
}

/// The same for text, dark enough to read on a light page.
fn ink(value: f64, cx: &App) -> Hsla {
    let color = hue(value, cx);
    if cx.theme().dark {
        color
    } else {
        cap_lightness(color, 0.5)
    }
}

/// `+1.2` or `−1.2`.
fn signed(value: f64, decimals: usize) -> String {
    let sign = if value >= 0. { "+" } else { "−" };
    format!("{sign}{}", crate::format::to_fixed(value.abs(), decimals))
}

impl RenderOnce for ReturnsCalendar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let returns = self.returns;
        let id = self.id.clone();
        let (state, grid) = window.with_id(id.clone(), |window| {
            let state =
                window.use_keyed_state("state", cx, |_, _| State::new(self.default_selection));
            (state, bounds_tracker("grid-bounds", window, cx))
        });
        let (selection, hover) = state.update(cx, |state, _| {
            state.hover = state.hover.filter(|cell| returns.has(*cell));
            state.selection = state.selection.filter(|selection| returns.holds(selection));
            let selection = match self.selection {
                Some(controlled) => controlled.filter(|selection| returns.holds(selection)),
                None => state.selection,
            };
            (selection, state.hover)
        });
        let model = Rc::new(Model {
            returns,
            selection,
            hover,
            span: selection.map(|selection| Span::new(selection, hover)),
            state,
            controlled: self.selection.is_some(),
            on_selection_change: self.on_selection_change,
            labels: self.labels,
            grid,
        });
        let children = if self.children.is_empty() {
            let grid = ReturnsCalendarGrid::new().child(ReturnsCalendarTooltip::new());
            vec![grid.into_any_element()]
        } else {
            self.children
        };
        let mut root = div().id(id).w(px(480.)).max_w_full().children(children);
        root.style().refine(&self.style);
        provide(model, root)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Render, TestAppContext};

    struct Stage(usize);

    impl Render for Stage {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            // Nothing; short and long years; then fewer.
            let years = [
                vec![],
                vec![(2024, vec![1.; 20]), (2025, vec![f64::NAN]), (7, vec![])],
                vec![(2025, vec![-100.; 12])],
            ];
            let chart = ReturnsCalendar::new("chart", years[self.0].clone()).default_selection(
                ReturnsCalendarSelection::new(ReturnsCalendarCell::total(2))
                    .end(ReturnsCalendarCell::new(0, 3)),
            );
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
            cx.simulate_keystrokes("tab enter shift-tab enter tab tab enter escape");
            cx.run_until_parked();
        }
    }
}
