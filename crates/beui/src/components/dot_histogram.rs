//! Dot Histogram.

mod dots;
mod model;
mod paint;
mod plot;
mod simulation;
#[cfg(test)]
mod tests;

use crate::{
    button::{Button, ButtonSize, ButtonVariant},
    format::NumberFormat,
    prelude::*,
    shared::xy::{Format, data_table, fill, measured, sm},
};
use dots::Dots;
use gpui::{Entity, FocusHandle, Role};
use jiff::civil::DateTime;
use model::Model;
use plot::{Drag, Grip};
use std::rc::Rc;

/// One event, such as one trading day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DotHistogramPoint {
    /// Places it on the x axis, such as a daily change in percent. Points without a finite value
    /// are skipped.
    pub value: f64,
    /// When it happened. The timeline stacks points by its year.
    pub date: DateTime,
}

impl DotHistogramPoint {
    /// `value` places the dot in a column, and the timeline goes by the year of `date`.
    pub fn new(value: f64, date: impl Into<DateTime>) -> Self {
        Self {
            value,
            date: date.into(),
        }
    }
}

/// A selected range of values.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DotHistogramRange {
    /// Its lower edge. The start of the axis when it includes the lowest column, which also holds
    /// every value below.
    pub low: f64,
    /// Its upper edge. The end of the axis when it includes the highest column, which also holds
    /// every value above.
    pub high: f64,
    /// How many points it holds.
    pub count: usize,
}

/// What a new drag selects. Either edge can be moved afterwards.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DotHistogramBrush {
    /// From where the drag starts to where it ends.
    #[default]
    Range,
    /// From the lowest value up to the pointer.
    Below,
}

/// The chart's texts, for translation. Names in braces are filled in.
#[derive(Clone, Debug, PartialEq)]
pub struct DotHistogramLabels {
    /// Shown in place of the chart when it has no points, "No data" by default.
    pub empty: SharedString,
    /// Hint for [`DotHistogramBrush::Below`] under the title while nothing is selected, "Drag
    /// across the pile to take everything this low or lower" by default.
    pub hint: SharedString,
    /// Hint for [`DotHistogramBrush::Range`] under the title while nothing is selected, "Drag
    /// across the dots to pick a range" by default.
    pub hint_range: SharedString,
    /// Shown under the title while a selection is on the pile, "Drag an edge or the whole box to
    /// change it" by default.
    pub hint_adjust: SharedString,
    /// Tooltip and name of the button that clears the selection, "Clear selection" by default.
    pub clear: SharedString,
    /// Shown under the title while the timeline is open, "About {perYear} a year, {count} {unit} in
    /// all" by default.
    pub answer: SharedString,
    /// Shown under the title for less than one dot a year, "About once every {years} years, {count}
    /// {unit} in all" by default.
    pub answer_rare: SharedString,
    /// Text of the button that sends the selected dots to the timeline, "Show by year" by default.
    pub show_timeline: SharedString,
    /// Text of the button that closes the timeline, "Put back" by default.
    pub put_back: SharedString,
    /// Value of the figure "How often" while nothing is selected, "All" by default.
    pub all: SharedString,
    /// Writes a range that starts at the lowest column, "Below {value}" by default.
    pub below: SharedString,
    /// Writes a range that ends at the highest column, "Above {value}" by default.
    pub above: SharedString,
    /// Writes a range that touches neither end of the axis, "{low} to {high}" by default.
    pub between: SharedString,
    /// Writes a range over the whole axis, "Every value" by default.
    pub everything: SharedString,
    /// Text on the selection's own label, "{range} · {count} {unit}" by default.
    pub range_chip: SharedString,
    /// Second line of the card at the column under the pointer, "{count} {unit} · {share}" by
    /// default.
    pub count_share: SharedString,
    /// Name of the first figure below the plot, how many dots are selected or there are. "Count" by
    /// default.
    pub count: SharedString,
    /// Name of the second figure below the plot, the selected part of all dots. "How often" by
    /// default.
    pub often: SharedString,
    /// Value of the figure "How often" for less than half of the dots, "1 in {n}" by default. From
    /// half on it is a percentage.
    pub often_value: SharedString,
    /// Name of the third figure below the plot, "Average" by default.
    pub average: SharedString,
    /// Name of the fourth figure while there is a selection, "Busiest year" by default.
    pub peak: SharedString,
    /// Value of the figure for the busiest year, "{year} · {count}" by default.
    pub peak_value: SharedString,
    /// Name of the fourth figure while nothing is selected, "Years" by default.
    pub span: SharedString,
    /// First and last year of the data, as the value of `span`. "{from} to {to}" by default.
    pub span_value: SharedString,
    /// Name of the lower edge of the selection for screen readers, "{label}: range start" by
    /// default. `{label}` is the chart's [`aria_label`](DotHistogram::aria_label).
    pub range_start: SharedString,
    /// Name of the upper edge of the selection for screen readers, "{label}: range end" by default.
    pub range_end: SharedString,
    /// Name of the table of all columns that only screen readers get, "{label} data" by default.
    pub caption: SharedString,
    /// Header over the ranges in the table for screen readers, "Range" by default. It isn't read
    /// out at present, as each row starts with its range.
    pub range_header: SharedString,
    /// Read out before the count in each row of the table for screen readers, "Count" by default.
    pub count_header: SharedString,
}

impl Default for DotHistogramLabels {
    fn default() -> Self {
        Self {
            empty: "No data".into(),
            hint: "Drag across the pile to take everything this low or lower".into(),
            hint_range: "Drag across the dots to pick a range".into(),
            hint_adjust: "Drag an edge or the whole box to change it".into(),
            clear: "Clear selection".into(),
            answer: "About {perYear} a year, {count} {unit} in all".into(),
            answer_rare: "About once every {years} years, {count} {unit} in all".into(),
            show_timeline: "Show by year".into(),
            put_back: "Put back".into(),
            all: "All".into(),
            below: "Below {value}".into(),
            above: "Above {value}".into(),
            between: "{low} to {high}".into(),
            everything: "Every value".into(),
            range_chip: "{range} · {count} {unit}".into(),
            count_share: "{count} {unit} · {share}".into(),
            count: "Count".into(),
            often: "How often".into(),
            often_value: "1 in {n}".into(),
            average: "Average".into(),
            peak: "Busiest year".into(),
            peak_value: "{year} · {count}".into(),
            span: "Years".into(),
            span_value: "{from} to {to}".into(),
            range_start: "{label}: range start".into(),
            range_end: "{label}: range end".into(),
            caption: "{label} data".into(),
            range_header: "Range".into(),
            count_header: "Count".into(),
        }
    }
}

/// Selected columns, the end not included.
type BinRange = (usize, usize);
type OnSelectionChange = Rc<dyn Fn(Option<&DotHistogramRange>, &mut Window, &mut App)>;

/// Every event as one dot, piled up by value. Drag across the pile to select a range, and the
/// selected dots fly into a timeline by year.
///
/// Tab reaches both edges of the range, which the arrow keys move and Escape clears.
///
/// ```
/// # use beui::{dot_histogram::{DotHistogram, DotHistogramPoint}, prelude::*};
/// # use jiff::civil::date;
/// let days = vec![
///     DotHistogramPoint::new(0.4, date(2024, 3, 1)),
///     DotHistogramPoint::new(-1.2, date(2025, 8, 9)),
/// ];
/// DotHistogram::new("moves", days).title("Daily moves").unit("days");
/// ```
#[derive(IntoElement)]
pub struct DotHistogram {
    id: ElementId,
    data: Rc<[DotHistogramPoint]>,
    title: Option<SharedString>,
    label: SharedString,
    unit: SharedString,
    bins: usize,
    domain: Option<(f64, f64)>,
    brush: DotHistogramBrush,
    color: Hsla,
    format_value: Format,
    auto_release: bool,
    on_selection_change: Option<OnSelectionChange>,
    plot_height: Option<Pixels>,
    labels: DotHistogramLabels,
    style: StyleRefinement,
}

impl DotHistogram {
    /// `data` in any order. Pass a clone of one `Rc` rather than a new `Vec` on every render, and
    /// the chart needn't compare the points to see that they are the same.
    pub fn new(id: impl Into<ElementId>, data: impl Into<Rc<[DotHistogramPoint]>>) -> Self {
        Self {
            id: id.into(),
            data: data.into(),
            title: None,
            label: "Dot histogram".into(),
            unit: "points".into(),
            bins: 48,
            domain: None,
            brush: DotHistogramBrush::default(),
            color: rgb(0xef4444).into(),
            format_value: Rc::new(|value| NumberFormat::new().max_decimals(2).format(value).into()),
            auto_release: true,
            on_selection_change: None,
            plot_height: None,
            labels: DotHistogramLabels::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Heading above the plot, none by default. It doesn't name the chart for screen readers: see
    /// [`aria_label`](Self::aria_label).
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Names the chart for screen readers, "Dot histogram" by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// The plural noun for a point, shown after counts. "points" by default.
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.unit = unit.into();
        self
    }

    /// About how many columns to make: 48 by default, changed so that each spans a round step.
    pub fn bins(mut self, bins: usize) -> Self {
        self.bins = bins;
        self
    }

    /// Fixes the ends of the axis. By default it leaves out the farthest half percent on each
    /// side and rounds outwards. Outliers join the columns at the ends.
    pub fn domain(mut self, low: f64, high: f64) -> Self {
        self.domain = Some((low, high));
        self
    }

    /// What dragging across the dots selects, from where the drag starts to where it ends by
    /// default.
    pub fn brush(mut self, brush: DotHistogramBrush) -> Self {
        self.brush = brush;
        self
    }

    /// The color of selected dots, red by default.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = color.into();
        self
    }

    /// Writes values on the axis, in ranges and in the average. Up to two decimals by default.
    pub fn format_value<S: Into<SharedString>>(
        mut self,
        format: impl Fn(f64) -> S + 'static,
    ) -> Self {
        self.format_value = Rc::new(move |value| format(value).into());
        self
    }

    /// Whether a new selection flies to the timeline as soon as its drag ends, as it does by
    /// default. One that is adjusted waits for the button.
    pub fn auto_release(mut self, auto_release: bool) -> Self {
        self.auto_release = auto_release;
        self
    }

    /// Called with the selected range as it changes, and with `None` when it is cleared.
    pub fn on_selection_change(
        mut self,
        handler: impl Fn(Option<&DotHistogramRange>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_change = Some(Rc::new(handler));
        self
    }

    /// The height of the plot, 288px by default.
    pub fn plot_height(mut self, height: impl Into<Pixels>) -> Self {
        self.plot_height = Some(height.into());
        self
    }

    /// Replaces the chart's own texts, which are in English by default.
    pub fn labels(mut self, labels: DotHistogramLabels) -> Self {
        self.labels = labels;
        self
    }
}

/// Styles the whole chart.
impl Styled for DotHistogram {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Which dots are selected, and what beUI says about them.
#[derive(Default)]
struct Selection {
    mask: Vec<bool>,
    /// From 0 for the oldest selected dot to 1 for the newest.
    rank: Vec<f32>,
    count: usize,
    sum: f64,
    /// The year with the most, and how many.
    peak: Option<(i32, usize)>,
}

impl Selection {
    fn new(model: &Model, range: Option<BinRange>) -> Self {
        let mask: Vec<bool> = model
            .dots
            .iter()
            .map(|dot| range.is_some_and(|(low, high)| (low..high).contains(&dot.bin)))
            .collect();
        let count = mask.iter().filter(|selected| **selected).count();
        let mut this = Self {
            rank: vec![0.; mask.len()],
            mask,
            count,
            ..Default::default()
        };
        let mut seen = 0;
        let (mut year, mut in_year) = (0, 0);
        for (i, dot) in model.dots.iter().enumerate() {
            if !this.mask[i] {
                continue;
            }
            // The dots are sorted by date.
            this.rank[i] = seen as f32 / (count - 1).max(1) as f32;
            seen += 1;
            this.sum += dot.value;
            if dot.year() != year {
                (year, in_year) = (dot.year(), 0);
            }
            in_year += 1;
            if this.peak.is_none_or(|(_, most)| in_year > most) {
                this.peak = Some((year, in_year));
            }
        }
        this
    }
}

/// What the model was made from.
type Source = (Rc<[DotHistogramPoint]>, usize, Option<(f64, f64)>);

struct State {
    source: Source,
    model: Rc<Model>,
    range: Option<BinRange>,
    selection: Rc<Selection>,
    /// The selected dots are laid out by year.
    released: bool,
    /// The column under the pointer.
    hover: Option<usize>,
    drag: Option<Drag>,
    grip: Grip,
    dots: Dots,
    /// What the label of the selection said last, while it fades out.
    chip: Option<(BinRange, usize)>,
    /// The column that the hover card showed last.
    card: Option<usize>,
    card_open: bool,
    /// Focus of the range's start and end.
    ends: [FocusHandle; 2],
}

impl State {
    fn new(source: Source, cx: &mut App) -> Self {
        let model = Rc::new(Model::new(&source.0, source.1, source.2));
        Self {
            source,
            selection: Rc::new(Selection::new(&model, None)),
            model,
            range: None,
            released: false,
            hover: None,
            drag: None,
            grip: Grip::New,
            dots: Dots::default(),
            chip: None,
            card: None,
            card_open: false,
            ends: [cx.focus_handle(), cx.focus_handle()],
        }
    }

    /// New data means new columns, so a selection made against the old ones goes.
    fn sync(&mut self, source: Source, cx: &mut App) {
        // Bit by bit, so that a value that isn't a number doesn't make the data new every time.
        let bits = |point: &DotHistogramPoint| (point.value.to_bits(), point.date);
        let same_data = Rc::ptr_eq(&self.source.0, &source.0)
            || self.source.0.iter().map(bits).eq(source.0.iter().map(bits));
        if same_data && (self.source.1, self.source.2) == (source.1, source.2) {
            return;
        }
        let ends = self.ends.clone();
        *self = Self {
            ends,
            ..Self::new(source, cx)
        };
    }

    fn select(&mut self, range: Option<BinRange>) {
        self.range = range;
        self.selection = Rc::new(Selection::new(&self.model, range));
    }
}

/// A chart as one frame shows it, for its listeners.
#[derive(Clone)]
struct View {
    props: Rc<DotHistogram>,
    model: Rc<Model>,
    state: Entity<State>,
}

impl View {
    fn commit(&self, next: Option<BinRange>, window: &mut Window, cx: &mut App) {
        let changed = self.state.update(cx, |state, cx| {
            // A drag can outlive the data it started on.
            let stale = !Rc::ptr_eq(&state.model, &self.model);
            if stale || state.range == next {
                return false;
            }
            state.select(next);
            cx.notify();
            true
        });
        if !changed {
            return;
        }
        if let Some(on_selection_change) = &self.props.on_selection_change {
            let range = next.map(|(low, high)| DotHistogramRange {
                low: self.model.bins[low].low,
                high: self.model.bins[high - 1].high,
                count: self.model.bins[low..high].iter().map(|bin| bin.count).sum(),
            });
            on_selection_change(range.as_ref(), window, cx);
        }
    }

    fn release(&self, released: bool, cx: &mut App) {
        self.state.update(cx, |state, cx| {
            state.released = released;
            cx.notify();
        });
    }

    fn describe(&self, (low, high): BinRange) -> SharedString {
        let (labels, bins) = (&self.props.labels, &self.model.bins);
        let from = (self.props.format_value)(bins[low].low);
        let to = (self.props.format_value)(bins[high - 1].high);
        match (low == 0, high == bins.len()) {
            (true, true) => labels.everything.clone(),
            (true, false) => fill(&labels.below, &[("value", &to)]),
            (false, true) => fill(&labels.above, &[("value", &from)]),
            (false, false) => fill(&labels.between, &[("low", &from), ("high", &to)]),
        }
    }

    /// `template` with a count of points in it.
    fn counted(&self, template: &str, count: usize, name: &str, value: &str) -> SharedString {
        // Without commas, as beUI writes numbers inside a text.
        let count = count.to_string();
        let unit = &self.props.unit;
        fill(
            template,
            &[("count", &count), ("unit", unit), (name, value)],
        )
    }

    /// The line under the title, and which of its three kinds it is.
    fn line(&self, state: &State) -> (usize, SharedString) {
        let labels = &self.props.labels;
        if state.range.is_some() && state.released {
            let count = state.selection.count;
            let per_year = count as f64 / self.model.year_count() as f64;
            let answer = if per_year >= 1. || count == 0 {
                self.counted(
                    &labels.answer,
                    count,
                    "perYear",
                    &per_year.round().to_string(),
                )
            } else {
                let years = (1. / per_year).round().to_string();
                self.counted(&labels.answer_rare, count, "years", &years)
            };
            (0, answer)
        } else if state.range.is_some() && state.drag.is_none() {
            (1, labels.hint_adjust.clone())
        } else {
            let hint = match self.props.brush {
                DotHistogramBrush::Below => &labels.hint,
                DotHistogramBrush::Range => &labels.hint_range,
            };
            (2, hint.clone())
        }
    }

    fn figures(&self, state: &State) -> [(SharedString, SharedString); 4] {
        let labels = &self.props.labels;
        let (total, none) = (self.model.dots.len(), SharedString::from("–"));
        let (count, sum) = match state.range {
            Some(_) => (state.selection.count, state.selection.sum),
            None => (total, self.model.dots.iter().map(|dot| dot.value).sum()),
        };
        let share = count as f64 / total as f64;
        let often = match state.range {
            None => labels.all.clone(),
            Some(_) if count == 0 => none.clone(),
            Some(_) if share >= 0.5 => format!("{}%", (share * 100.).round()).into(),
            Some(_) => fill(
                &labels.often_value,
                &[("n", &(1. / share).round().to_string())],
            ),
        };
        let average = match count {
            0 => none.clone(),
            count => (self.props.format_value)(sum / count as f64),
        };
        let years = match (state.range, state.selection.peak) {
            (None, _) => {
                let (from, to) = self.model.years;
                let values = [("from", &*from.to_string()), ("to", &*to.to_string())];
                (labels.span.clone(), fill(&labels.span_value, &values))
            }
            (Some(_), None) => (labels.peak.clone(), none),
            (Some(_), Some((year, count))) => {
                let (year, count) = (year.to_string(), count.to_string());
                let values = [("year", &*year), ("count", &*count)];
                (labels.peak.clone(), fill(&labels.peak_value, &values))
            }
        };
        [
            (labels.count.clone(), whole(count as f64).into()),
            (labels.often.clone(), often),
            (labels.average.clone(), average),
            years,
        ]
    }
}

/// A whole number with commas.
fn whole(value: f64) -> String {
    NumberFormat::new().format(value)
}

const FADE: Transition = Transition::tween(0.12, Ease::OUT);

impl RenderOnce for DotHistogram {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id.clone();
        let mut root = div()
            .id(id.clone())
            .relative()
            .role(Role::Region)
            .aria_label(self.label.clone())
            .min_w_0()
            .w_full();
        window.with_id(id, |window| {
            let source = (self.data.clone(), self.bins, self.domain);
            let state = window.use_keyed_state("state", cx, {
                let source = source.clone();
                |_, cx| State::new(source, cx)
            });
            state.update(cx, |state, cx| state.sync(source, cx));
            let props = Rc::new(self);
            let view = View {
                model: state.read(cx).model.clone(),
                props: props.clone(),
                state: state.clone(),
            };
            if view.model.dots.is_empty() {
                let empty = div()
                    .py_12()
                    .type_sm()
                    .text_center()
                    .text_color(theme.muted_foreground)
                    .child(text(props.labels.empty.clone()));
                root.style().refine(&props.style);
                return root.child(empty);
            }

            let now = state.read(cx);
            let (range, released) = (now.range, now.released);
            let (kind, line) = view.line(now);
            let figures = view.figures(now);
            let wide = sm(window);
            let shown = animated_from(
                ("line", kind),
                0.,
                1.,
                Transition::tween(0.25, Ease::OUT),
                window,
                cx,
            );
            let line = div()
                .min_h(px(if wide { 16. } else { 32. }))
                .type_xs()
                .text_color(theme.muted_foreground)
                .child(effect(div().child(text(line).id("status").live())).opacity(shown));
            let heading = div()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_1()
                .children(
                    (props.title.clone()).map(|title| div().type_sm().medium().child(text(title))),
                )
                .child(line);
            let toggle = {
                let view = view.clone();
                Button::new("timeline")
                    .size(ButtonSize::Sm)
                    .variant(ButtonVariant::Outline)
                    .min_w_24()
                    .label(if released {
                        props.labels.put_back.clone()
                    } else {
                        props.labels.show_timeline.clone()
                    })
                    .disabled(range.is_none())
                    .on_click(move |_, _, cx| view.release(!released, cx))
            };
            let height = props.plot_height.unwrap_or(px(288.));
            let plot = {
                let view = view.clone();
                measured("plot", move |bounds, window, cx| {
                    view.plot(bounds, window, cx)
                })
                .h(height)
            };
            let table = {
                let view = view.clone();
                let labels = &props.labels;
                data_table(
                    "data",
                    fill(&labels.caption, &[("label", &props.label)]),
                    vec![labels.range_header.clone(), labels.count_header.clone()],
                    move || {
                        let bins = view.model.bins.iter().enumerate();
                        bins.map(|(i, bin)| {
                            vec![view.describe((i, i + 1)), bin.count.to_string().into()]
                        })
                        .collect()
                    },
                )
            };
            let figures = figures.into_iter().enumerate().map(|(i, (name, value))| {
                div()
                    .id(("figure", i))
                    .role(Role::Definition)
                    .aria_label(format!("{name}: {value}"))
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .child(div().text_color(theme.muted_foreground).child(text(name)))
                    .child(div().mono().medium().child(text(value).tabular()))
            });
            root = root
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    div()
                        .flex()
                        .items_start()
                        .justify_between()
                        .gap_3()
                        .child(heading)
                        .child(toggle),
                )
                .child(div().pb_6().child(plot))
                .child(
                    div()
                        .grid()
                        .grid_cols(if wide { 4 } else { 2 })
                        .gap_4()
                        .border_t_1()
                        .border_color(theme.border)
                        .pt_4()
                        .type_xs()
                        .children(figures),
                )
                .child(table);
            root.style().refine(&props.style);
            root
        })
    }
}
