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
    /// Shown in place of the rows when there are none, "No data" by default.
    /// [`Table::empty_state`](super::Table::empty_state) replaces it.
    pub empty: SharedString,
    /// Name of the checkbox in the header for screen readers, "Select all rows" by default.
    pub select_all: SharedString,
    /// Name of a row's checkbox for screen readers, "Select row {row}" by default.
    pub select_row: SharedString,
    /// Name of the field in an editable cell for screen readers, "{column} for row {row}" by
    /// default.
    pub cell_label: SharedString,
    /// Shown in an editable cell without text, "Empty" by default.
    pub cell_placeholder: SharedString,
    /// Name of the handle that opens a column's menu, for screen readers, "{column} column options"
    /// by default.
    pub column_options: SharedString,
    /// Name of the grip that moves a column, for screen readers, "Reorder {column} column" by
    /// default.
    pub reorder_column: SharedString,
    /// Name of the field with a column's title, for screen readers, "Rename {column} column" by
    /// default.
    pub rename_column: SharedString,
    /// Name of the edge that resizes a column, for screen readers, "Resize {column} column" by
    /// default.
    pub resize_column: SharedString,
    /// Name of the handle that opens a row's menu, for screen readers, "Row {row} options" by
    /// default.
    pub row_options: SharedString,
    /// In the menus of rows and columns, for above or to the left, "Insert before" by default.
    pub insert_before: SharedString,
    /// In the menus of rows and columns, for below or to the right, "Insert after" by default.
    pub insert_after: SharedString,
    /// In the menu of a column, "Delete column" by default.
    pub delete_column: SharedString,
    /// In the menu of a row, "Delete row" by default.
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
