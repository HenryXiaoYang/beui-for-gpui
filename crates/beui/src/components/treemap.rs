//! Treemap.

mod legend;
mod model;
mod plot;
mod tooltip;

pub use legend::TreemapLegend;
pub use model::{TreemapItem, TreemapNode};
pub use plot::TreemapPlot;
pub use tooltip::TreemapTooltip;

use crate::{
    format::{NumberFormat, to_fixed},
    interaction::BoundsTracker,
    prelude::*,
    shared::xy::{
        Format, Inspection, OnActiveChange, context, data_table, fill, provide, use_inspection,
    },
};
use gpui::Role;
use model::Tree;
use std::rc::Rc;

/// The chart's texts, for translation. Names in braces are filled in.
#[derive(Clone, Debug, PartialEq)]
pub struct TreemapLabels {
    /// Names the chart unless it has a [`label`](Treemap::label).
    pub label: SharedString,
    pub table_caption: SharedString,
    pub item: SharedString,
    pub value: SharedString,
    pub share: SharedString,
    pub details: SharedString,
    pub legend: SharedString,
    pub tiles: SharedString,
    pub of_total: SharedString,
    pub no_positive: SharedString,
    pub empty: SharedString,
}

impl Default for TreemapLabels {
    fn default() -> Self {
        Self {
            label: "Treemap".into(),
            table_caption: "{label} data".into(),
            item: "Item".into(),
            value: "Value".into(),
            share: "Share of total".into(),
            details: "Details".into(),
            legend: "Treemap legend".into(),
            tiles: "Treemap tiles".into(),
            of_total: "{share}% of total".into(),
            no_positive: "No positive values".into(),
            empty: "No treemap data".into(),
        }
    }
}

/// Parts of a whole as tiles whose areas stand for their values, side by side with their group.
///
/// Without children it is a [`TreemapPlot`], a [`TreemapTooltip`] and a [`TreemapLegend`]. Give it
/// these parts as children to arrange them otherwise, among anything else. Tiles move and grow when
/// the data changes. Tab reaches the tiles, and the arrow keys move between them.
///
/// ```
/// # use beui::{prelude::*, treemap::{Treemap, TreemapNode}};
/// Treemap::new(
///     "disk",
///     [
///         TreemapNode::group(
///             "media",
///             "Media",
///             [
///                 TreemapNode::leaf("photos", "Photos", 48.),
///                 TreemapNode::leaf("music", "Music", 12.),
///             ],
///         ),
///         TreemapNode::leaf("apps", "Apps", 31.).color(rgb(0x0f766e)),
///     ],
/// )
/// .format_value(|value| format!("{value} GB"))
/// .label("Disk usage");
/// ```
#[derive(IntoElement)]
pub struct Treemap {
    id: ElementId,
    data: Vec<TreemapNode>,
    label: Option<SharedString>,
    format_value: Format,
    colors: Vec<Hsla>,
    text_color: Hsla,
    active_id: Option<Option<SharedString>>,
    default_active_id: Option<SharedString>,
    on_active_change: Option<OnActiveChange>,
    labels: TreemapLabels,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl Treemap {
    pub fn new(id: impl Into<ElementId>, data: impl IntoIterator<Item = TreemapNode>) -> Self {
        Self {
            id: id.into(),
            data: data.into_iter().collect(),
            label: None,
            format_value: Rc::new(|value| NumberFormat::new().max_decimals(2).format(value).into()),
            colors: model::default_colors(),
            text_color: gpui::white(),
            active_id: None,
            default_active_id: None,
            on_active_change: None,
            labels: TreemapLabels::default(),
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Names the chart for assistive technology.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Writes values in the tiles, the tooltip and the legend. Up to two decimals by default.
    pub fn format_value<S: Into<SharedString>>(
        mut self,
        format: impl Fn(f64) -> S + 'static,
    ) -> Self {
        self.format_value = Rc::new(move |value| format(value).into());
        self
    }

    /// Replaces the colors of the outermost nodes that have none, which take them in turn.
    pub fn colors<C: Into<Hsla>>(mut self, colors: impl IntoIterator<Item = C>) -> Self {
        let colors: Vec<_> = colors.into_iter().map(Into::into).collect();
        if !colors.is_empty() {
            self.colors = colors;
        }
        self
    }

    /// The color of the texts in tiles that have none, white by default.
    pub fn text_color(mut self, color: impl Into<Hsla>) -> Self {
        self.text_color = color.into();
        self
    }

    /// Makes the inspected tile controlled. `None` is none.
    pub fn active_id(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.active_id = Some(id.map(Into::into));
        self
    }

    /// The tile that is inspected at first.
    pub fn default_active_id(mut self, id: impl Into<SharedString>) -> Self {
        self.default_active_id = Some(id.into());
        self
    }

    /// Called with the id of the tile that is now inspected.
    pub fn on_active_change(
        mut self,
        handler: impl Fn(Option<&SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_active_change = Some(Rc::new(handler));
        self
    }

    pub fn labels(mut self, labels: TreemapLabels) -> Self {
        self.labels = labels;
        self
    }
}

impl ParentElement for Treemap {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Styles the whole chart.
impl Styled for Treemap {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What the parts read.
struct Model {
    tree: Tree,
    format_value: Format,
    labels: TreemapLabels,
    inspection: Inspection,
    /// Where the plot is, for the tooltip.
    plot: BoundsTracker,
}

impl Model {
    fn of_part() -> Rc<Self> {
        context().expect("the parts of a treemap go inside a Treemap")
    }
}

impl TreemapItem {
    /// The share as the chart writes it, such as `12.5`.
    fn percent(&self) -> String {
        to_fixed(self.share * 100., 1)
    }
}

impl RenderOnce for Treemap {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tree = Tree::new(self.data, &self.colors, self.text_color);
        let ids: Vec<_> = tree.shown().map(|item| item.id.clone()).collect();
        let id = self.id.clone();
        let (inspection, plot) = window.with_id(id.clone(), |window| {
            let inspection = use_inspection(
                &ids,
                self.active_id,
                self.default_active_id,
                self.on_active_change,
                window,
                cx,
            );
            (inspection, bounds_tracker("plot-bounds", window, cx))
        });
        let label = self.label.unwrap_or_else(|| self.labels.label.clone());
        let model = Rc::new(Model {
            tree,
            format_value: self.format_value,
            labels: self.labels,
            inspection,
            plot,
        });
        let children = if self.children.is_empty() {
            vec![
                TreemapPlot::new().into_any_element(),
                TreemapTooltip::new().into_any_element(),
                TreemapLegend::new().into_any_element(),
            ]
        } else {
            self.children
        };
        let labels = &model.labels;
        let table = data_table(
            "data",
            fill(&labels.table_caption, &[("label", &label)]),
            vec![
                labels.item.clone(),
                labels.value.clone(),
                labels.share.clone(),
                labels.details.clone(),
            ],
            {
                let model = model.clone();
                move || {
                    let row = |item: &TreemapItem| {
                        vec![
                            item.path.join(" / ").into(),
                            (model.format_value)(item.value),
                            format!("{}%", item.percent()).into(),
                            item.description.clone().unwrap_or_default(),
                        ]
                    };
                    model.tree.items.iter().map(row).collect()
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
            .gap_4()
            .children(children)
            .child(table);
        root.style().refine(&self.style);
        provide(model, root)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Render, TestAppContext};
    use std::cell::RefCell;

    struct Stage(usize, Rc<RefCell<Vec<Option<SharedString>>>>);

    impl Render for Stage {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let leaf = |id: &'static str, value| TreemapNode::leaf(id, id, value);
            let data = match self.0 {
                0 => vec![],
                1 => vec![leaf("a", 0.)],
                2 => vec![leaf("a", 3.), TreemapNode::group("g", "G", [leaf("b", 2.)])],
                _ => vec![leaf("c", 1.)],
            };
            let reported = self.1.clone();
            let chart = Treemap::new("chart", data).on_active_change(move |id, _, _| {
                reported.borrow_mut().push(id.cloned());
            });
            crate::interaction::browser_focus(div().size_full().child(chart), window, cx)
        }
    }

    #[gpui::test]
    fn focus_goes_on_when_its_tile_leaves(cx: &mut TestAppContext) {
        let reported = Rc::new(RefCell::new(Vec::new()));
        let log = reported.clone();
        cx.update(crate::init);
        let (stage, cx) = cx.add_window_view(|_, _| Stage(0, log));
        let mut show = |data: usize, keys: &str| {
            stage.update(cx, |stage, cx| {
                stage.0 = data;
                cx.notify();
            });
            cx.run_until_parked();
            cx.simulate_keystrokes(keys);
            cx.run_until_parked();
        };
        show(0, "tab right");
        show(1, "tab end");
        assert!(reported.borrow().is_empty());
        show(2, "tab end");
        show(3, "left");
        let ids = reported
            .borrow()
            .iter()
            .flatten()
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(ids, ["a", "b", "c"]);
        show(0, "tab");
    }
}
