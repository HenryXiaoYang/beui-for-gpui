//! Data tables.

mod body;
mod collate;
mod column;
mod header;
mod labels;
mod menu;
mod state;

pub use column::{SortValue, TableColumn};
pub use labels::TableLabels;

use crate::prelude::*;
use column::Widths;
use gpui::{AbsoluteLength, Length, Role, canvas};
use state::State;
use std::rc::Rc;

/// Which end of a sorted column comes first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortDirection {
    /// Smallest first.
    Ascending,
    /// Largest first.
    Descending,
}

/// The column a table is sorted by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableSort {
    /// The key of the column, as given to [`TableColumn::new`]. With one the table doesn't have,
    /// nothing is sorted.
    pub key: SharedString,
    /// Whether the smallest or the largest comes first. Equal rows stay in the order of the data.
    pub direction: SortDirection,
}

impl TableSort {
    /// Sorts by the column with this key, smallest first.
    pub fn ascending(key: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            direction: SortDirection::Ascending,
        }
    }

    /// Sorts by the column with this key, largest first.
    pub fn descending(key: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            direction: SortDirection::Descending,
        }
    }
}

/// On which side of a row or column to insert another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InsertPosition {
    /// Above the row, or to the left of the column.
    Before,
    /// Below the row, or to the right of the column.
    After,
}

type RowId<T> = Box<dyn Fn(&T, usize) -> SharedString>;
type OnSort = Box<dyn Fn(Option<&TableSort>, &mut Window, &mut App)>;
type OnKeys = Box<dyn Fn(&Rc<[SharedString]>, &mut Window, &mut App)>;
type OnWidths = Box<dyn Fn(&Rc<[(SharedString, Pixels)]>, &mut Window, &mut App)>;
type OnResize = Box<dyn Fn(&SharedString, Pixels, &mut Window, &mut App)>;
type OnCell = Box<dyn Fn(&SharedString, &SharedString, &str, &mut Window, &mut App)>;
type OnRename = Box<dyn Fn(&SharedString, &str, &mut Window, &mut App)>;
type OnInsert = Box<dyn Fn(usize, InsertPosition, &mut Window, &mut App)>;
type OnDelete = Box<dyn Fn(&SharedString, usize, &mut Window, &mut App)>;
type OnEnd = Rc<dyn Fn(&mut Window, &mut App)>;

/// A table of your own data with a header that stays in place. Its rows can be sorted and
/// selected and its columns resized and reordered, each only if you turn it on.
///
/// It only draws the rows in view, so it scrolls through tens of thousands as smoothly as through
/// ten. All rows are [`row_height`](Self::row_height) high for that.
///
/// Keep the rows in an `Rc<[T]>` and pass a clone, which costs nothing. The table goes through all
/// of them again when it gets another one, so don't make one from a `Vec` on every render. To
/// change some, use `Rc::make_mut(&mut rows)`.
///
/// It keeps its sorting, selection, column widths and column order itself, starting from
/// `default_*`. Pass the value without `default_` to keep it yourself: it then only changes when
/// you pass another.
///
/// ```
/// # use beui::{prelude::*, table::{Table, TableColumn, TableSort}};
/// struct Person { id: u64, name: SharedString, mrr: u32 }
///
/// fn people(rows: std::rc::Rc<[Person]>) -> Table<Person> {
///     Table::new("people", rows)
///         .column(TableColumn::new("name", "Name").text(|p: &Person| p.name.clone()).sortable(true))
///         .column(
///             TableColumn::new("mrr", "MRR")
///                 .width(px(110.))
///                 .text(|p: &Person| format!("${}", p.mrr))
///                 .sort_by(|p| p.mrr)
///                 .sortable(true),
///         )
///         .row_id(|person, _| person.id.to_string())
///         .default_sort(TableSort::descending("mrr"))
///         .selectable(true)
///         .on_selection_change(|ids, _, _| println!("{} selected", ids.len()))
///         .rounded(px(16.))
/// }
/// ```
#[derive(IntoElement)]
pub struct Table<T: 'static> {
    id: ElementId,
    rows: Rc<[T]>,
    columns: Vec<TableColumn<T>>,
    row_id: Option<RowId<T>>,
    selectable: bool,
    selection: Option<Rc<[SharedString]>>,
    default_selection: Rc<[SharedString]>,
    on_selection_change: Option<OnKeys>,
    sort: Option<Option<TableSort>>,
    default_sort: Option<TableSort>,
    on_sort_change: Option<OnSort>,
    resizable: bool,
    min_column_width: Pixels,
    widths: Option<Widths>,
    default_widths: Widths,
    on_column_resize: Option<OnResize>,
    on_column_widths_change: Option<OnWidths>,
    reorderable: bool,
    order: Option<Rc<[SharedString]>>,
    default_order: Rc<[SharedString]>,
    on_column_order_change: Option<OnKeys>,
    on_cell_edit: Option<OnCell>,
    on_column_rename: Option<OnRename>,
    on_insert_row: Option<OnInsert>,
    on_delete_row: Option<OnDelete>,
    on_insert_column: Option<OnInsert>,
    on_delete_column: Option<OnDelete>,
    row_height: Pixels,
    height: Length,
    overscan: usize,
    on_end_reached: Option<OnEnd>,
    loading: bool,
    skeleton_rows: usize,
    empty_state: Option<AnyElement>,
    labels: TableLabels,
    aria_label: Option<SharedString>,
    style: StyleRefinement,
}

impl<T: 'static> Table<T> {
    /// A table of `rows`, which shows nothing of them until it has columns. `id` is unique among
    /// its siblings, as the sorting, the selection and the widths are kept under it.
    pub fn new(id: impl Into<ElementId>, rows: impl Into<Rc<[T]>>) -> Self {
        Self {
            id: id.into(),
            rows: rows.into(),
            columns: Vec::new(),
            row_id: None,
            selectable: false,
            selection: None,
            default_selection: Rc::new([]),
            on_selection_change: None,
            sort: None,
            default_sort: None,
            on_sort_change: None,
            resizable: false,
            min_column_width: px(64.),
            widths: None,
            default_widths: Rc::new([]),
            on_column_resize: None,
            on_column_widths_change: None,
            reorderable: false,
            order: None,
            default_order: Rc::new([]),
            on_column_order_change: None,
            on_cell_edit: None,
            on_column_rename: None,
            on_insert_row: None,
            on_delete_row: None,
            on_insert_column: None,
            on_delete_column: None,
            row_height: px(48.),
            height: px(440.).into(),
            overscan: 10,
            on_end_reached: None,
            loading: false,
            skeleton_rows: 3,
            empty_state: None,
            labels: TableLabels::default(),
            aria_label: None,
            style: StyleRefinement::default(),
        }
    }

    /// Adds a column behind the ones before it.
    pub fn column(mut self, column: TableColumn<T>) -> Self {
        self.columns.push(column);
        self
    }

    /// Adds columns to the right of the ones before them.
    pub fn columns(mut self, columns: impl IntoIterator<Item = TableColumn<T>>) -> Self {
        self.columns.extend(columns);
        self
    }

    /// A stable, unique id for each row, by default its index. Without one, a selection stays with
    /// the index when the data changes.
    pub fn row_id<S: Into<SharedString>>(mut self, id: impl Fn(&T, usize) -> S + 'static) -> Self {
        self.row_id = Some(Box::new(move |row, index| id(row, index).into()));
        self
    }

    /// Starts each row with a checkbox, and the header with one for all rows.
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// The ids of the selected rows, for controlled use.
    pub fn selection(mut self, ids: impl Into<Rc<[SharedString]>>) -> Self {
        self.selection = Some(ids.into());
        self
    }

    /// The ids of the rows that are selected at first.
    pub fn default_selection(mut self, ids: impl Into<Rc<[SharedString]>>) -> Self {
        self.default_selection = ids.into();
        self
    }

    /// Called with the ids of all selected rows when the user selects or deselects some.
    pub fn on_selection_change(
        mut self,
        handler: impl Fn(&Rc<[SharedString]>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_change = Some(Box::new(handler));
        self
    }

    /// The column to sort by, or `None` for the order of the data, for controlled use.
    pub fn sort(mut self, sort: Option<TableSort>) -> Self {
        self.sort = Some(sort);
        self
    }

    /// What the table is sorted by at first, instead of the order of the data. Ignored with
    /// [`sort`](Self::sort).
    pub fn default_sort(mut self, sort: TableSort) -> Self {
        self.default_sort = Some(sort);
        self
    }

    /// Called when a click on a header moves on from ascending to descending to unsorted.
    pub fn on_sort_change(
        mut self,
        handler: impl Fn(Option<&TableSort>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_sort_change = Some(Box::new(handler));
        self
    }

    /// Lets the user drag the right edge of a header to resize its column. From then on every
    /// column keeps its width in pixels.
    pub fn resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }

    /// The least width the user can give a column, 64px by default.
    pub fn min_column_width(mut self, width: impl Into<Pixels>) -> Self {
        self.min_column_width = width.into();
        self
    }

    /// Widths by column key, which win over [`TableColumn::width`], for controlled use.
    pub fn column_widths(mut self, widths: impl Into<Rc<[(SharedString, Pixels)]>>) -> Self {
        self.widths = Some(widths.into());
        self
    }

    /// Widths by column key to start from, such as ones you saved.
    pub fn default_column_widths(
        mut self,
        widths: impl Into<Rc<[(SharedString, Pixels)]>>,
    ) -> Self {
        self.default_widths = widths.into();
        self
    }

    /// Called with the key of a column and its new width when the user has resized it.
    pub fn on_column_resize(
        mut self,
        handler: impl Fn(&SharedString, Pixels, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_column_resize = Some(Box::new(handler));
        self
    }

    /// Called with the widths of all columns when the user has resized one. This is what
    /// [`column_widths`](Self::column_widths) takes.
    pub fn on_column_widths_change(
        mut self,
        handler: impl Fn(&Rc<[(SharedString, Pixels)]>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_column_widths_change = Some(Box::new(handler));
        self
    }

    /// Gives each header a grip to drag its column to another place.
    pub fn reorderable(mut self, reorderable: bool) -> Self {
        self.reorderable = reorderable;
        self
    }

    /// The keys of the columns in the order to show them, for controlled use.
    pub fn column_order(mut self, keys: impl Into<Rc<[SharedString]>>) -> Self {
        self.order = Some(keys.into());
        self
    }

    /// The keys of the columns in the order to start with.
    pub fn default_column_order(mut self, keys: impl Into<Rc<[SharedString]>>) -> Self {
        self.default_order = keys.into();
        self
    }

    /// Called with the keys of all columns in their new order when the user has moved one.
    pub fn on_column_order_change(
        mut self,
        handler: impl Fn(&Rc<[SharedString]>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_column_order_change = Some(Box::new(handler));
        self
    }

    /// Called with a row's id, a column's key and the new text as the user types in an
    /// [`editable`](TableColumn::editable) cell. The cell shows what the data says next.
    pub fn on_cell_edit(
        mut self,
        handler: impl Fn(&SharedString, &SharedString, &str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_cell_edit = Some(Box::new(handler));
        self
    }

    /// Turns the titles of columns that can't be sorted into fields, and is called with a column's
    /// key and its new title as the user types in one.
    pub fn on_column_rename(
        mut self,
        handler: impl Fn(&SharedString, &str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_column_rename = Some(Box::new(handler));
        self
    }

    /// Offers to insert rows in a menu at the left edge of the row under the pointer. Called with
    /// the index of that row as shown.
    pub fn on_insert_row(
        mut self,
        handler: impl Fn(usize, InsertPosition, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_insert_row = Some(Box::new(handler));
        self
    }

    /// Offers to delete the row in its menu. Called with its id and its index as shown.
    pub fn on_delete_row(
        mut self,
        handler: impl Fn(&SharedString, usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_delete_row = Some(Box::new(handler));
        self
    }

    /// Offers to insert columns in a menu above the column under the pointer. Called with the
    /// index of that column as shown.
    pub fn on_insert_column(
        mut self,
        handler: impl Fn(usize, InsertPosition, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_insert_column = Some(Box::new(handler));
        self
    }

    /// Offers to delete the column in its menu. Called with its key and its index as shown.
    pub fn on_delete_column(
        mut self,
        handler: impl Fn(&SharedString, usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_delete_column = Some(Box::new(handler));
        self
    }

    /// The height of every row and the header, 48px by default.
    pub fn row_height(mut self, height: impl Into<Pixels>) -> Self {
        self.row_height = height.into().max(px(1.));
        self
    }

    /// The height of the part that scrolls, with the header, 440px by default. Use this and not
    /// GPUI's `h`, which only sets the box around it, so that the rows run over its edge. For a table
    /// that fills its parent use `.height(relative(1.)).h_full()`.
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// How many rows above and below the ones in view count for the width of a column that has
    /// none of its own. 10 by default.
    pub fn overscan(mut self, rows: usize) -> Self {
        self.overscan = rows;
        self
    }

    /// Called once when the user scrolls near the end, and not again until there are other rows or
    /// [`loading`](Self::loading) is over. For loading the next page. The first one has to be longer
    /// than the table is high, or there is nothing to scroll.
    pub fn on_end_reached(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_end_reached = Some(Rc::new(handler));
        self
    }

    /// Shows pulsing rows under the data, or a table full of them if there is none.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// How many pulsing rows to show under the data, 3 by default.
    pub fn skeleton_rows(mut self, rows: usize) -> Self {
        self.skeleton_rows = rows;
        self
    }

    /// Shown in place of the rows when there are none.
    pub fn empty_state(mut self, element: impl IntoElement) -> Self {
        self.empty_state = Some(element.into_any_element());
        self
    }

    /// Replaces the texts that the table brings along.
    pub fn labels(mut self, labels: TableLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Names the table for assistive technology.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }
}

impl<T: 'static> Styled for Table<T> {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl<T: 'static> RenderOnce for Table<T> {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let state = window.use_keyed_state("state", cx, |_, _| State::new(&self));
            state.update(cx, |state, _| state.sync(&self));
            let mut root = div()
                .id(id)
                .w_full()
                .border_1()
                .border_color(theme.border)
                .bg(theme.background)
                .text_color(theme.foreground)
                .type_sm()
                .role(Role::Table)
                .aria_row_count(self.rows.len() + 1)
                .aria_column_count(self.columns.len() + usize::from(self.selectable))
                .when_some(self.aria_label.take(), |this, label| this.aria_label(label))
                .when(self.loading, |this| this.aria(|node| node.set_busy()));
            root.style().refine(&self.style);
            let corners = root.style().corner_radii.clone();
            let rem = window.rem_size();
            // Inside the border.
            let radius = |corner: Option<AbsoluteLength>| {
                corner.map_or(px(0.), |radius| {
                    (radius.to_pixels(rem) - px(1.)).max(px(0.))
                })
            };
            let corners = gpui::Corners {
                top_left: radius(corners.top_left),
                top_right: radius(corners.top_right),
                bottom_right: radius(corners.bottom_right),
                bottom_left: radius(corners.bottom_left),
            };
            let height = self.height;
            // Which rows are in view and how wide the columns are depends on the table's size, so
            // the rest is only built once that is known.
            let content = canvas(
                move |bounds, window, cx| {
                    let mut content = body::body(self, state, bounds, window, cx);
                    content.prepaint_as_root(
                        bounds.origin,
                        bounds.size.map(Into::into),
                        window,
                        cx,
                    );
                    content
                },
                |_, mut content, window, cx| content.paint(window, cx),
            )
            .size_full();
            let frame = div().w_full().h(height);
            root.child(if corners.max() > px(0.) {
                frame.child(effect(content).rounded(corners).clip())
            } else {
                frame.overflow_hidden().child(content)
            })
        })
    }
}

#[cfg(test)]
mod tests;
