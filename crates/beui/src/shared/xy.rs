//! Axes, scales, legends and the inspector of the charts.

mod axis;
#[cfg(any(feature = "heat-calendar", feature = "returns-calendar"))]
mod cells;
mod context;
mod data_table;
mod glide;
mod inspection;
mod inspector;
mod labels;
mod legend;
mod model;
mod path;
mod points;
mod range;
mod scale;
mod shape;
mod template;
#[cfg(any(feature = "bar-chart", feature = "line-chart"))]
mod tooltip_content;
mod width;

pub(crate) use axis::{Axis, Tick, paint_grid, spring, tick_labels, ticks};
#[cfg(any(feature = "heat-calendar", feature = "returns-calendar"))]
pub(crate) use cells::{
    Cells, Fills, Part, Tip, appeared, cell_outline, cell_tooltip, focus_handles, follow_focus,
    over,
};
pub(crate) use context::{context, provide};
pub(crate) use data_table::data_table;
pub(crate) use glide::glide;
pub(crate) use inspection::{Inspection, OnActiveChange, use_inspection};
pub(crate) use inspector::{Inspector, LAST, Reactions, Snap};
pub use labels::XYChartLabels;
pub(crate) use legend::{legend, on_focus_change};
pub use model::XYSeries;
pub(crate) use model::{Series, SeriesInput, use_series};
pub use path::XYCurve;
pub(crate) use path::{Area, PathPoint, line_path, paint_line};
pub(crate) use points::{Plan, Way, animated_points, resized};
pub(crate) use range::{RangeInput, range_key};
pub(crate) use scale::{DomainOptions, XYDomain, label_stride, nice_domain};
pub(crate) use shape::{backdrop, rounded_rect};
pub(crate) use template::{Format, fill};
#[cfg(any(feature = "bar-chart", feature = "line-chart"))]
pub(crate) use tooltip_content::TooltipContent;
#[cfg(any(feature = "bar-chart", feature = "line-chart"))]
pub use tooltip_content::XYTooltipRow;
pub(crate) use width::{Placed, in_view, measured, placed, sm};
