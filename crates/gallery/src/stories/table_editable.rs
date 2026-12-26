use beui::{
    prelude::*,
    switch::Switch,
    table::{InsertPosition, Table, TableColumn},
};
use gpui::{Entity, Role};
use std::rc::Rc;

#[derive(Clone)]
struct Row {
    id: SharedString,
    cells: Vec<(SharedString, SharedString)>,
}

impl Row {
    fn get(&self, key: &str) -> SharedString {
        let cell = self.cells.iter().find(|(k, _)| k.as_ref() == key);
        cell.map(|(_, value)| value.clone()).unwrap_or_default()
    }

    fn set(&mut self, key: &SharedString, value: SharedString) {
        match self.cells.iter_mut().find(|(k, _)| k == key) {
            Some(cell) => cell.1 = value,
            None => self.cells.push((key.clone(), value)),
        }
    }
}

struct Sheet {
    rows: Rc<[Row]>,
    columns: Vec<(SharedString, SharedString)>,
    next_row: usize,
    next_column: usize,
    editable: bool,
}

impl Sheet {
    fn new() -> Self {
        let columns = [("name", "Name"), ("role", "Role"), ("team", "Team")];
        let rows = [
            ["Ava Cole", "Owner", "Design"],
            ["Leo Frost", "Admin", "Growth"],
            ["Mia Vale", "Member", "Design"],
            ["Kai Reyes", "Member", "Platform"],
        ];
        let row = |(i, cells): (usize, &[&'static str; 3])| Row {
            id: format!("r{}", i + 1).into(),
            cells: columns
                .iter()
                .zip(cells)
                .map(|((key, _), value)| ((*key).into(), (*value).into()))
                .collect(),
        };
        Self {
            rows: rows.iter().enumerate().map(row).collect(),
            columns: columns
                .map(|(key, label)| (key.into(), label.into()))
                .into(),
            next_row: 5,
            next_column: 1,
            editable: true,
        }
    }

    fn edit(&mut self, id: &SharedString, key: &SharedString, value: &str) {
        let mut rows = self.rows.to_vec();
        if let Some(row) = rows.iter_mut().find(|row| row.id == *id) {
            row.set(key, value.to_string().into());
        }
        self.rows = rows.into();
    }

    fn insert_row(&mut self, index: usize, position: InsertPosition) {
        let mut rows = self.rows.to_vec();
        let row = Row {
            id: format!("r{}", self.next_row).into(),
            cells: Vec::new(),
        };
        rows.insert(at(index, position).min(rows.len()), row);
        self.rows = rows.into();
        self.next_row += 1;
    }

    fn insert_column(&mut self, index: usize, position: InsertPosition) {
        let n = self.next_column;
        let column = (format!("field{n}").into(), format!("Field {n}").into());
        let at = at(index, position).min(self.columns.len());
        self.columns.insert(at, column);
        self.next_column += 1;
    }
}

fn at(index: usize, position: InsertPosition) -> usize {
    match position {
        InsertPosition::Before => index,
        InsertPosition::After => index + 1,
    }
}

fn change(sheet: &Entity<Sheet>, cx: &mut App, change: impl FnOnce(&mut Sheet)) {
    sheet.update(cx, |sheet, cx| {
        change(sheet);
        cx.notify();
    });
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let sheet = window.use_keyed_state("sheet", cx, |_, _| Sheet::new());
    let now = sheet.read(cx);
    let editable = now.editable;
    let hint = if editable {
        "Click a cell to edit. Use the column and row handles to insert or delete."
    } else {
        "Read-only."
    };
    let columns = now.columns.iter().enumerate().map(|(i, (key, label))| {
        let read = key.clone();
        let column = TableColumn::new(key.clone(), label.clone())
            .text(move |row: &Row| row.get(&read))
            .editable(editable);
        if i == 0 {
            column
        } else {
            column.width(px(180.))
        }
    });
    let mut table = Table::new("sheet", now.rows.clone())
        .columns(columns)
        .row_id(|row, _| row.id.clone())
        .height(px(now.rows.len().clamp(1, 6) as f32 * 48.));
    if editable {
        let on = || sheet.clone();
        let (edit, rename) = (on(), on());
        let (insert_row, delete_row) = (on(), on());
        let (insert_column, delete_column) = (on(), on());
        table = table
            .on_cell_edit(move |id, key, value, _, cx| {
                change(&edit, cx, |sheet| sheet.edit(id, key, value))
            })
            .on_column_rename(move |key, value, _, cx| {
                change(&rename, cx, |sheet| {
                    for column in &mut sheet.columns {
                        if column.0 == *key {
                            column.1 = value.to_string().into();
                        }
                    }
                })
            })
            .on_insert_row(move |index, position, _, cx| {
                change(&insert_row, cx, |sheet| sheet.insert_row(index, position))
            })
            .on_delete_row(move |id, _, _, cx| {
                change(&delete_row, cx, |sheet| {
                    let rows = sheet.rows.iter().filter(|row| row.id != *id);
                    sheet.rows = rows.cloned().collect();
                })
            })
            .on_insert_column(move |index, position, _, cx| {
                change(&insert_column, cx, |sheet| {
                    sheet.insert_column(index, position)
                })
            })
            .on_delete_column(move |key, _, _, cx| {
                change(&delete_column, cx, |sheet| {
                    sheet.columns.retain(|column| column.0 != *key)
                })
            });
    }
    let (first, toggle) = (sheet.clone(), sheet);
    let hovered = pointer("insert", window, cx);
    let ground = if hovered.hovered {
        theme.muted
    } else {
        gpui::transparent_black()
    };
    let ground = animated("insert-ground", ground, Transition::CSS, window, cx);
    div()
        .flex()
        .flex_col()
        .w_full()
        .gap_3()
        .p_4()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .type_xs()
                        .text_color(theme.muted_foreground)
                        .child(text(hint)),
                )
                .child(
                    Switch::new("editable")
                        .checked(editable)
                        .on_change(move |on, _, cx| {
                            change(&toggle, cx, |sheet| sheet.editable = *on)
                        })
                        .label("Editable"),
                ),
        )
        .child(
            table.empty_state(
                hovered
                    .track(div().id("insert"))
                    .rounded_full()
                    .border_1()
                    .border_color(theme.border)
                    .px_3()
                    .py_1p5()
                    .medium()
                    .type_xs()
                    .text_color(theme.foreground)
                    .bg(ground)
                    .cursor_pointer()
                    .tab_index(0)
                    .role(Role::Button)
                    .on_click(move |_, _, cx| {
                        change(&first, cx, |sheet| {
                            sheet.insert_row(0, InsertPosition::Before)
                        })
                    })
                    .child(text("Insert first row")),
            ),
        )
        .into_any_element()
}
