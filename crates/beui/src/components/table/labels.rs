use gpui::SharedString;

/// Everything a table says by itself. `{row}` and `{column}` stand for the row's number and the
/// column's key.
///
/// ```
/// # use beui::table::TableLabels;
/// TableLabels {
///     empty: "No invoices yet".into(),
///     ..Default::default()
/// };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableLabels {
    pub empty: SharedString,
    pub select_all: SharedString,
    pub select_row: SharedString,
    pub cell_label: SharedString,
    pub cell_placeholder: SharedString,
    pub column_options: SharedString,
    pub reorder_column: SharedString,
    pub rename_column: SharedString,
    pub resize_column: SharedString,
    pub row_options: SharedString,
    pub insert_before: SharedString,
    pub insert_after: SharedString,
    pub delete_column: SharedString,
    pub delete_row: SharedString,
}

impl Default for TableLabels {
    fn default() -> Self {
        Self {
            empty: "No data".into(),
            select_all: "Select all rows".into(),
            select_row: "Select row {row}".into(),
            cell_label: "{column} for row {row}".into(),
            cell_placeholder: "Empty".into(),
            column_options: "{column} column options".into(),
            reorder_column: "Reorder {column} column".into(),
            rename_column: "Rename {column} column".into(),
            resize_column: "Resize {column} column".into(),
            row_options: "Row {row} options".into(),
            insert_before: "Insert before".into(),
            insert_after: "Insert after".into(),
            delete_column: "Delete column".into(),
            delete_row: "Delete row".into(),
        }
    }
}

/// Fills in a label for the row at `index` and the column with `key`.
pub(super) fn fill(label: &SharedString, index: Option<usize>, key: &str) -> SharedString {
    let row = index.map_or(String::new(), |index| (index + 1).to_string());
    // The key goes last, since it can hold anything.
    label.replace("{row}", &row).replace("{column}", key).into()
}
