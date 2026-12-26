//! Volume Profile.

mod model;
mod plot;
mod summary;
mod tooltip;

pub use model::{VolumeProfileBin, VolumeProfileRow};
pub use plot::VolumeProfilePlot;
pub use summary::VolumeProfileSummary;
pub use tooltip::VolumeProfileTooltip;

use crate::{
    format::{NumberFormat, to_fixed},
    prelude::*,
    shared::xy::{
        Format, Inspection, OnActiveChange, context, data_table, fill, provide, use_inspection,
    },
};
use gpui::{Bounds, Role};
use model::Profile;
use std::{cell::Cell, rc::Rc};

/// The chart's texts, for translation. Names in braces are filled in.
#[derive(Clone, Debug, PartialEq)]
pub struct VolumeProfileLabels {
    /// Names the chart when it has no [`label`](VolumeProfile::label).
    pub label: SharedString,
    /// Said after volumes when there is no [`unit`](VolumeProfile::unit).
    pub unit: SharedString,
    pub empty: SharedString,
    pub inspect: SharedString,
    pub caption: SharedString,
    pub price_range: SharedString,
    pub volume: SharedString,
    pub share: SharedString,
    pub level: SharedString,
    pub range: SharedString,
    pub amount: SharedString,
    pub share_of_total: SharedString,
    pub poc: SharedString,
    pub poc_badge: SharedString,
    pub inside: SharedString,
    pub outside: SharedString,
    pub total_volume: SharedString,
    pub value_area: SharedString,
    pub share_of_volume: SharedString,
}

impl Default for VolumeProfileLabels {
    fn default() -> Self {
        Self {
            label: "Volume profile".into(),
            unit: "units".into(),
            empty: "No volume data".into(),
            inspect: "{label}: inspect price level".into(),
            caption: "{label} data".into(),
            price_range: "Price range".into(),
            volume: "Volume ({unit})".into(),
            share: "Share".into(),
            level: "Level".into(),
            range: "{low} to {high}".into(),
            amount: "{volume} {unit}".into(),
            share_of_total: "{share} of total volume".into(),
            poc: "Point of control".into(),
            poc_badge: "POC".into(),
            inside: "Inside value area".into(),
            outside: "Outside value area".into(),
            total_volume: "Total volume".into(),
            value_area: "Value area · {target}% target".into(),
            share_of_volume: "{share} of volume".into(),
        }
    }
}

/// How much was traded at each price, from the lowest at the bottom to the highest at the top. It
/// marks the price with the most volume, the point of control, and the value area around it.
///
/// It has a [`VolumeProfilePlot`], a [`VolumeProfileTooltip`] and a [`VolumeProfileSummary`],
/// unless it is given children.
///
/// ```
/// # use beui::{prelude::*, volume_profile::{VolumeProfile, VolumeProfileBin}};
/// let bins = [12., 40., 31.].into_iter().enumerate().map(|(i, volume)| {
///     let low = 100. + i as f64;
///     VolumeProfileBin::new(format!("{low}"), low, low + 1., volume)
/// });
/// VolumeProfile::new("session", bins).label("Today's volume").unit("BTC");
/// ```
#[derive(IntoElement)]
pub struct VolumeProfile {
    id: ElementId,
    data: Vec<VolumeProfileBin>,
    label: Option<SharedString>,
    unit: Option<SharedString>,
    format_price: Format,
    format_volume: Format,
    value_area: Option<f64>,
    color: Hsla,
    poc_color: Hsla,
    active_id: Option<Option<SharedString>>,
    default_active_id: Option<SharedString>,
    on_active_change: Option<OnActiveChange>,
    labels: VolumeProfileLabels,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl VolumeProfile {
    /// `data` in any order. The ranges can differ in size and leave gaps. Those that aren't valid,
    /// overlap a lower one or repeat its id are left out.
    pub fn new(id: impl Into<ElementId>, data: impl IntoIterator<Item = VolumeProfileBin>) -> Self {
        let written = |value| NumberFormat::new().max_decimals(2).format(value).into();
        Self {
            id: id.into(),
            data: data.into_iter().collect(),
            label: None,
            unit: None,
            format_price: Rc::new(written),
            format_volume: Rc::new(written),
            value_area: Some(0.7),
            color: rgb(0x0285f7).into(),
            poc_color: rgb(0xf59e0b).into(),
            active_id: None,
            default_active_id: None,
            on_active_change: None,
            labels: VolumeProfileLabels::default(),
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Names the chart for assistive technology.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Said after volumes, such as "BTC".
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// Writes prices. Up to two decimals by default.
    pub fn format_price<S: Into<SharedString>>(
        mut self,
        format: impl Fn(f64) -> S + 'static,
    ) -> Self {
        self.format_price = Rc::new(move |price| format(price).into());
        self
    }

    /// Writes volumes. Up to two decimals by default.
    pub fn format_volume<S: Into<SharedString>>(
        mut self,
        format: impl Fn(f64) -> S + 'static,
    ) -> Self {
        self.format_volume = Rc::new(move |volume| format(volume).into());
        self
    }

    /// The part of the volume that the value area should have, 0.7 by default, or `None` to leave
    /// it out. It takes whole ranges, so it may have less, and always has the point of control.
    pub fn value_area(mut self, target: impl Into<Option<f64>>) -> Self {
        self.value_area = target.into();
        self
    }

    /// The color of the bars, blue by default.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = color.into();
        self
    }

    /// The color of the point of control, amber by default.
    pub fn poc_color(mut self, color: impl Into<Hsla>) -> Self {
        self.poc_color = color.into();
        self
    }

    /// Makes the inspected range controlled.
    pub fn active_id(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.active_id = Some(id.map(Into::into));
        self
    }

    /// The range that is inspected at first.
    pub fn default_active_id(mut self, id: impl Into<SharedString>) -> Self {
        self.default_active_id = Some(id.into());
        self
    }

    /// Called with the id of the range that is now inspected.
    pub fn on_active_change(
        mut self,
        handler: impl Fn(Option<&SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_active_change = Some(Rc::new(handler));
        self
    }

    pub fn labels(mut self, labels: VolumeProfileLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl ParentElement for VolumeProfile {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Styles the whole chart.
impl Styled for VolumeProfile {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What the parts read.
struct Model {
    profile: Profile,
    ids: Rc<[SharedString]>,
    inspection: Inspection,
    label: SharedString,
    unit: SharedString,
    format_price: Format,
    format_volume: Format,
    color: Hsla,
    poc_color: Hsla,
    labels: VolumeProfileLabels,
    /// Where the bars were last. The tooltip goes by it.
    area: Rc<Cell<Option<Bounds<Pixels>>>>,
}

fn percent(share: f64) -> String {
    format!("{}%", to_fixed(share * 100., 1))
}

impl Model {
    fn of_part() -> Rc<Self> {
        context().expect("the parts of a volume profile go inside a VolumeProfile")
    }

    fn range(&self, row: &VolumeProfileRow) -> SharedString {
        let low = (self.format_price)(row.bin.price_low);
        let high = (self.format_price)(row.bin.price_high);
        fill(&self.labels.range, &[("low", &low), ("high", &high)])
    }

    fn amount(&self, volume: f64) -> SharedString {
        let volume = (self.format_volume)(volume);
        let values = [("volume", &*volume), ("unit", &*self.unit)];
        fill(&self.labels.amount, &values)
    }

    /// Everything about a row in words.
    fn describe(&self, row: &VolumeProfileRow) -> SharedString {
        let share = percent(row.share);
        let mut out = vec![
            self.range(row),
            self.amount(row.bin.volume),
            fill(&self.labels.share_of_total, &[("share", &share)]),
        ];
        if row.is_poc {
            out.push(self.labels.poc.clone());
        } else if row.in_value_area {
            out.push(self.labels.inside.clone());
        }
        out.join(". ").into()
    }

    fn cells(&self) -> Vec<Vec<SharedString>> {
        let row = |row: &VolumeProfileRow| {
            let level = if row.is_poc {
                self.labels.poc.clone()
            } else if row.in_value_area {
                self.labels.inside.clone()
            } else if self.profile.value_area.is_some() {
                self.labels.outside.clone()
            } else {
                "–".into()
            };
            vec![
                self.range(row),
                (self.format_volume)(row.bin.volume),
                percent(row.share).into(),
                level,
            ]
        };
        self.profile.rows.iter().map(row).collect()
    }
}

impl RenderOnce for VolumeProfile {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let profile = Profile::new(self.data, self.value_area);
        let ids: Rc<[SharedString]> = (profile.rows.iter())
            .map(|row| row.bin.id.clone())
            .collect();
        let (inspection, area) = window.with_id(id.clone(), |window| {
            let inspection = use_inspection(
                &ids,
                self.active_id,
                self.default_active_id,
                self.on_active_change,
                window,
                cx,
            );
            let area = window.use_keyed_state("area", cx, |_, _| Rc::new(Cell::new(None)));
            (inspection, area.read(cx).clone())
        });
        let label = self.label.unwrap_or_else(|| self.labels.label.clone());
        let model = Rc::new(Model {
            profile,
            ids,
            inspection,
            label: label.clone(),
            unit: self.unit.unwrap_or_else(|| self.labels.unit.clone()),
            format_price: self.format_price,
            format_volume: self.format_volume,
            color: self.color,
            poc_color: self.poc_color,
            labels: self.labels,
            area,
        });
        let children = if self.children.is_empty() {
            vec![
                VolumeProfilePlot::new().into_any_element(),
                VolumeProfileTooltip::new().into_any_element(),
                VolumeProfileSummary::new().into_any_element(),
            ]
        } else {
            self.children
        };
        let labels = &model.labels;
        let headers = vec![
            labels.price_range.clone(),
            fill(&labels.volume, &[("unit", &model.unit)]),
            labels.share.clone(),
            labels.level.clone(),
        ];
        // The empty box takes the gap that beUI has before its table.
        let table = div().child(data_table(
            "data",
            fill(&labels.caption, &[("label", &label)]),
            headers,
            {
                let model = model.clone();
                move || model.cells()
            },
        ));
        let mut root = div()
            .id(id)
            .relative()
            .role(Role::Region)
            .aria_label(label)
            .min_w_0()
            .w_full()
            .flex()
            .flex_col()
            .gap_5()
            .children(children)
            .child(table);
        root.style().refine(&self.style);
        provide(model, root)
    }
}
