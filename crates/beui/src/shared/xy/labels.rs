//! beUI's `messages.ts`.

use gpui::SharedString;

/// The texts that charts with axes have in common, for translation. Names in braces are filled in.
#[derive(Clone, Debug, PartialEq)]
pub struct XYChartLabels {
    /// Shown in the tooltip where a value is missing, "No data" by default.
    pub no_data: SharedString,
    /// Spoken in place of a missing value. "no data" by default.
    pub missing: SharedString,
    /// Names the table that screen readers get in place of the drawing, "{label} data" by default.
    pub data_caption: SharedString,
    /// Heads the first column of that table, "Category" by default.
    pub category: SharedString,
    /// Stands before the sum in the tooltip, "Total" by default.
    pub total: SharedString,
    /// Heads the column with the names of the series where a chart has one, "Series" by default.
    pub series: SharedString,
    /// Spoken for each series of the inspected category, "{name} {value}" by default.
    pub series_value: SharedString,
    /// Spoken after them for the sum, "Total {value}" by default.
    pub total_value: SharedString,
}

impl Default for XYChartLabels {
    fn default() -> Self {
        Self {
            no_data: "No data".into(),
            missing: "no data".into(),
            data_caption: "{label} data".into(),
            category: "Category".into(),
            total: "Total".into(),
            series: "Series".into(),
            series_value: "{name} {value}".into(),
            total_value: "Total {value}".into(),
        }
    }
}
