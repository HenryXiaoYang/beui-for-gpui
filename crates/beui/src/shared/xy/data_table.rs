//! What a chart shows, for assistive technology.

use crate::prelude::*;
use gpui::{Role, accesskit};

/// Every value as text, in a table that takes no space and paints nothing. It costs nothing until
/// assistive technology is in use. The first cell of a row names it.
pub(crate) fn data_table(
    id: impl Into<ElementId>,
    caption: impl Into<SharedString>,
    headers: Vec<SharedString>,
    rows: impl FnOnce() -> Vec<Vec<SharedString>> + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .absolute()
        .size(px(1.))
        .role(Role::Table)
        .aria_label(caption)
        .a11y_synthetic_children(move |tree| {
            for (index, row) in rows().into_iter().enumerate() {
                // A synthetic node can't have children, so a row reads out its cells.
                let mut node = accesskit::Node::new(Role::Row);
                node.set_row_index(index);
                node.set_label(row_text(&headers, &row));
                let id = tree.synthetic_node_id(("row", index));
                tree.push_child(id, node);
            }
        })
}

fn row_text(headers: &[SharedString], row: &[SharedString]) -> String {
    let Some((name, cells)) = row.split_first() else {
        return String::new();
    };
    let mut out = name.to_string();
    for (header, cell) in headers.iter().skip(1).zip(cells) {
        if !cell.is_empty() {
            out.push_str(&format!(", {header}: {cell}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_read_out_their_cells() {
        let texts = |texts: &[&'static str]| -> Vec<SharedString> {
            texts.iter().map(|text| SharedString::from(*text)).collect()
        };
        assert_eq!(
            row_text(
                &texts(&["Period", "Status", "Details"]),
                &texts(&["Oct 7", "Outage", ""])
            ),
            "Oct 7, Status: Outage"
        );
    }
}
