//! beUI's `messages.ts`.

use gpui::SharedString;

/// The texts that charts with axes have in common, for translation. Names in braces are filled in.
#[derive(Clone, Debug, PartialEq)]
pub struct XYChartLabels {
    pub no_data: SharedString,
    /// Spoken in place of a missing value.
    pub missing: SharedString,
    pub data_caption: SharedString,
    pub category: SharedString,
    pub total: SharedString,
    pub series: SharedString,
    pub series_value: SharedString,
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
