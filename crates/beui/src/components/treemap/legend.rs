//! The outermost nodes by color.

use super::Model;
use crate::prelude::*;
use gpui::Role;

/// Names a treemap's outermost nodes. Goes inside a [`Treemap`](super::Treemap).
#[derive(IntoElement)]
pub struct TreemapLegend {
    show_values: bool,
    style: StyleRefinement,
}

impl TreemapLegend {
    /// A dot and a name for each outermost node. Drawing it panics outside a
    /// [`Treemap`](super::Treemap).
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {
            show_values: false,
            style: StyleRefinement::default(),
        }
    }

    /// Writes each value after its name.
    pub fn show_values(mut self, show_values: bool) -> Self {
        self.show_values = show_values;
        self
    }
}

impl Styled for TreemapLegend {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for TreemapLegend {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let muted = cx.theme().muted_foreground;
        let entries = model.tree.roots.iter().enumerate().map(|(index, root)| {
            let value = self.show_values.then(|| (model.format_value)(root.value));
            let name = match &value {
                Some(value) => format!("{} {value}", root.label).into(),
                None => root.label.clone(),
            };
            div()
                .id(("entry", index))
                .role(Role::ListItem)
                .aria_label(name)
                .flex()
                .items_center()
                .gap_1p5()
                .child(div().flex_none().size_1p5().rounded_full().bg(root.color))
                .child(div().text_color(muted).child(text(root.label.clone())))
                .children(value.map(|value| div().mono().child(text(value).tabular())))
        });
        let mut legend = div()
            .id("legend")
            .role(Role::List)
            .aria_label(model.labels.legend.clone())
            .flex()
            .flex_wrap()
            .gap_x_5()
            .gap_y_2()
            .type_xs()
            .children(entries);
        legend.style().refine(&self.style);
        legend
    }
}
