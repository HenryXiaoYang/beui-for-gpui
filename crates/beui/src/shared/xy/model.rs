//! beUI's `model.ts`, and what line and bar charts keep about their series.

use super::{Format, XYChartLabels, fill};
use crate::prelude::*;
use gpui::Entity;
use std::{collections::HashSet, rc::Rc};

/// One line, or the bars of one color.
#[derive(Clone, Debug, PartialEq)]
pub struct XYSeries {
    /// Tells it apart from the others. Keep it when the values change, and the marks move to them.
    pub id: SharedString,
    /// What the legend, the tooltip and assistive technology call it.
    pub name: SharedString,
    /// The color of its marks, its legend entry and its dot in the tooltip.
    pub color: Hsla,
    /// One for each category. `None` and what isn't a finite number leave a gap.
    pub values: Vec<Option<f64>>,
}

impl XYSeries {
    /// `values` are `f64` or `Option<f64>`, one for each category in order. Other numbers don't
    /// convert: write `f64::from(value)`.
    pub fn new<V: Into<Option<f64>>>(
        id: impl Into<SharedString>,
        name: impl Into<SharedString>,
        color: impl Into<Hsla>,
        values: impl IntoIterator<Item = V>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            color: color.into(),
            values: values.into_iter().map(Into::into).collect(),
        }
    }
}

/// Whether a value has a place on an axis. The distance between two that are larger than this, or
/// the sum of many, may not be a finite number any more.
pub(crate) fn drawable(value: &f64) -> bool {
    value.abs() <= 1e300
}

/// Series that all have one value or gap for each category.
#[derive(Clone)]
pub(crate) struct Table {
    pub rows: Rc<[XYSeries]>,
    pub categories: Rc<[SharedString]>,
}

impl Table {
    /// The first of repeated series and categories wins. Invalid values become gaps, not zeros.
    pub fn new(series: &[XYSeries], categories: &[SharedString], nonnegative: bool) -> Self {
        let mut seen = HashSet::new();
        let columns: Vec<usize> = (0..categories.len())
            .filter(|i| seen.insert(&categories[*i]))
            .collect();
        let mut seen = HashSet::new();
        let rows = series.iter().filter(|series| seen.insert(&series.id));
        let valid = |value: &f64| drawable(value) && (!nonnegative || *value >= 0.);
        Self {
            rows: rows
                .map(|series| XYSeries {
                    values: (columns.iter())
                        .map(|i| series.values.get(*i).copied().flatten().filter(valid))
                        .collect(),
                    ..series.clone()
                })
                .collect(),
            categories: columns.iter().map(|i| categories[*i].clone()).collect(),
        }
    }
}

type OnHiddenChange = Rc<dyn Fn(&[SharedString], &mut Window, &mut App)>;

/// What a table was made from, and the table.
type Source = (Rc<[XYSeries]>, Rc<[SharedString]>, Table);

struct State {
    source: Option<Source>,
    hidden: Vec<SharedString>,
    hovered: Option<SharedString>,
}

/// The series of a chart, and which of them the legend hides or points out.
#[derive(Clone)]
pub(crate) struct Series {
    pub table: Table,
    pub hidden: Rc<[SharedString]>,
    /// The one that the others step back for.
    pub highlight: Option<SharedString>,
    controlled: bool,
    on_change: Option<OnHiddenChange>,
    state: Entity<State>,
}

/// What the owner of a chart says about its series.
pub(crate) struct SeriesInput {
    pub series: Rc<[XYSeries]>,
    pub categories: Rc<[SharedString]>,
    pub nonnegative: bool,
    pub hidden: Option<Vec<SharedString>>,
    pub default_hidden: Vec<SharedString>,
    pub on_hidden_change: Option<OnHiddenChange>,
}

pub(crate) fn use_series(input: SeriesInput, window: &mut Window, cx: &mut App) -> Series {
    let state = window.use_keyed_state("series", cx, |_, _| State {
        source: None,
        hidden: input.default_hidden,
        hovered: None,
    });
    let controlled = input.hidden.is_some();
    let (table, hidden, hovered) = state.update(cx, |state, _| {
        let known = state.source.as_ref().filter(|(series, categories, _)| {
            (Rc::ptr_eq(series, &input.series) || *series == input.series)
                && *categories == input.categories
        });
        let table = match known {
            Some((_, _, table)) => table.clone(),
            None => Table::new(&input.series, &input.categories, input.nonnegative),
        };
        state.source = Some((input.series, input.categories, table.clone()));
        let hidden = input.hidden.unwrap_or_else(|| state.hidden.clone());
        (table, hidden, state.hovered.clone())
    });
    let highlight = hovered
        .filter(|id| !hidden.contains(id) && table.rows.iter().any(|series| series.id == *id));
    Series {
        table,
        hidden: hidden.into(),
        highlight,
        controlled,
        on_change: input.on_hidden_change,
        state,
    }
}

impl Series {
    pub fn shows(&self, id: &SharedString) -> bool {
        !self.hidden.contains(id)
    }

    pub fn visible(&self) -> impl DoubleEndedIterator<Item = &XYSeries> {
        self.table.rows.iter().filter(|row| self.shows(&row.id))
    }

    /// Whether it has to step back for the highlighted one.
    pub fn dimmed(&self, id: &SharedString) -> bool {
        self.highlight.as_ref().is_some_and(|other| other != id)
    }

    pub fn toggle(&self, id: &SharedString, window: &mut Window, cx: &mut App) {
        let mut hidden = self.hidden.to_vec();
        match hidden.iter().position(|hidden| hidden == id) {
            Some(at) => drop(hidden.remove(at)),
            None => hidden.push(id.clone()),
        }
        if let Some(on_change) = &self.on_change {
            on_change(&hidden, window, cx);
        }
        if !self.controlled {
            self.state.update(cx, |state, cx| {
                state.hidden = hidden;
                cx.notify();
            });
        }
    }

    /// The first row of the table for assistive technology.
    pub fn headers(&self, labels: &XYChartLabels) -> Vec<SharedString> {
        let names = self.table.rows.iter().map(|row| row.name.clone());
        [labels.category.clone()].into_iter().chain(names).collect()
    }

    /// Its other rows, one for each category.
    pub fn cells(&self, format: &Format, no_data: &SharedString) -> Vec<Vec<SharedString>> {
        let Table { rows, categories } = &self.table;
        let categories = categories.iter().enumerate();
        categories
            .map(|(i, category)| {
                let cells = rows.iter().map(|row| match row.values[i] {
                    Some(value) => format(value),
                    None => no_data.clone(),
                });
                [category.clone()].into_iter().chain(cells).collect()
            })
            .collect()
    }

    /// What the inspected category says, series by series.
    pub fn spoken(&self, index: usize, format: &Format, labels: &XYChartLabels) -> Vec<String> {
        let Some(category) = self.table.categories.get(index) else {
            return Vec::new();
        };
        let values = self.visible().map(|row| {
            let value =
                row.values[index].map_or_else(|| labels.missing.clone(), |value| format(value));
            fill(
                &labels.series_value,
                &[("name", &row.name), ("value", &value)],
            )
            .to_string()
        });
        [category.to_string()].into_iter().chain(values).collect()
    }

    /// The pointer or the focus came to an entry of the legend, or left one.
    pub fn hover(&self, id: Option<SharedString>, cx: &mut App) {
        let (state, came) = (self.state.clone(), id.is_some());
        let hover = move |cx: &mut App| {
            state.update(cx, |state, cx| {
                if state.hovered != id {
                    state.hovered = id;
                    cx.notify();
                }
            });
        };
        // GPUI may tell of the entry that it came to before the one that it left.
        if came { cx.defer(hover) } else { hover(cx) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_has_no_repeats_and_no_invalid_values() {
        let series = |id: &'static str, values: [Option<f64>; 3]| {
            XYSeries::new(id, id, gpui::black(), values)
        };
        let categories = ["Jan", "Jan", "Feb", "Mar"].map(SharedString::from);
        let data = [
            series("a", [Some(1.), Some(2.), Some(f64::NAN)]),
            series("a", [None; 3]),
            series("b", [Some(-1.), Some(f64::MAX), Some(3.)]),
        ];
        let table = Table::new(&data, &categories, true);
        assert_eq!(*table.categories, ["Jan", "Feb", "Mar"]);
        let values: Vec<_> = table.rows.iter().map(|row| row.values.clone()).collect();
        // February is the third value, and there is none for March.
        assert_eq!(
            values,
            [vec![Some(1.), None, None], vec![None, Some(3.), None]]
        );
        let signed = Table::new(&data, &categories, false);
        assert_eq!(signed.rows[1].values[0], Some(-1.));
    }
}
