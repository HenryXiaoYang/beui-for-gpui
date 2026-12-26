use beui::{
    format::NumberFormat,
    palette,
    prelude::*,
    table::{Table, TableColumn, TableSort},
};
use gpui::TextAlign;
use std::rc::Rc;

pub struct Person {
    pub id: usize,
    pub name: SharedString,
    pub email: SharedString,
    pub role: &'static str,
    pub status: Status,
    pub mrr: usize,
}

#[derive(Clone, Copy)]
pub enum Status {
    Active,
    Invited,
    Suspended,
}

const FIRST: [&str; 10] = [
    "Ava", "Leo", "Mia", "Kai", "Zoe", "Eli", "Noa", "Ren", "Ivy", "Jude",
];
const LAST: [&str; 10] = [
    "Cole", "Frost", "Vale", "Reyes", "Okafor", "Sato", "Lund", "Marsh", "Bose", "Quinn",
];
const ROLES: [&str; 4] = ["Owner", "Admin", "Member", "Viewer"];
const STATUSES: [Status; 3] = [Status::Active, Status::Invited, Status::Suspended];

pub fn person(i: usize) -> Person {
    let (first, last) = (FIRST[i % 10], LAST[i * 7 % 10]);
    Person {
        id: i,
        name: format!("{first} {last}").into(),
        email: format!("{first}.{last}{i}@beui.dev").to_lowercase().into(),
        role: ROLES[i * 3 % 4],
        status: STATUSES[i * 5 % 3],
        mrr: 12 + i * 37 % 488,
    }
}

pub fn badge(status: Status, dark: bool) -> impl IntoElement {
    let (label, ground, light_ink, dark_ink) = match status {
        Status::Active => (
            "Active",
            palette::EMERALD_500,
            palette::EMERALD_600,
            palette::EMERALD_400,
        ),
        Status::Invited => (
            "Invited",
            palette::AMBER_500,
            palette::AMBER_600,
            palette::AMBER_400,
        ),
        Status::Suspended => (
            "Suspended",
            palette::ROSE_500,
            palette::ROSE_600,
            palette::ROSE_400,
        ),
    };
    // Where an inline box with smaller text sits in its line.
    div()
        .relative()
        .top(px(1.25))
        .h(px(18.5))
        .rounded_full()
        .px_2()
        .pt(px(1.5))
        .medium()
        .type_xs()
        .bg(alpha(ground, 0.1))
        .text_color(if dark { dark_ink } else { light_ink })
        .child(text(label).nowrap().id("status"))
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let rows = window
        .use_keyed_state("rows", cx, |_, _| -> Rc<[Person]> {
            (0..10_000).map(person).collect()
        })
        .read(cx)
        .clone();
    let selected = window.use_keyed_state("selected", cx, |_, _| Rc::<[SharedString]>::from([]));
    let ids = selected.read(cx).clone();
    let count = NumberFormat::new().format(ids.len() as f64);
    div()
        .flex()
        .flex_col()
        .w_full()
        .gap_2()
        .p_4()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .px_1()
                .type_xs()
                .text_color(theme.muted_foreground)
                .child(text("10,000 rows"))
                .when(!ids.is_empty(), |this| {
                    this.child(text(format!("{count} selected")))
                }),
        )
        .child(
            Table::new("people", rows)
                .column(
                    TableColumn::new("name", "Name")
                        .sortable(true)
                        .sort_by(|p: &Person| p.name.clone())
                        .cell(|p, _, _| {
                            div()
                                .min_w_0()
                                .medium()
                                .child(text(p.name.clone()).truncate().id("name"))
                        }),
                )
                .column(TableColumn::new("email", "Email").text(|p: &Person| p.email.clone()))
                .column(
                    TableColumn::new("role", "Role")
                        .sortable(true)
                        .width(px(120.))
                        .text(|p: &Person| p.role),
                )
                .column(
                    TableColumn::new("status", "Status")
                        .width(px(130.))
                        .cell(|p: &Person, _, cx| badge(p.status, cx.theme().dark)),
                )
                .column(
                    TableColumn::new("mrr", "MRR")
                        .sortable(true)
                        .align(TextAlign::Right)
                        .width(px(110.))
                        .sort_by(|p: &Person| p.mrr)
                        .cell(|p, _, _| {
                            div()
                                .w_full()
                                .child(text(format!("${}", p.mrr)).tabular().id("mrr"))
                        }),
                )
                .row_id(|p, _| p.id.to_string())
                .selectable(true)
                .resizable(true)
                .reorderable(true)
                .selection(ids)
                .on_selection_change(move |ids, _, cx| {
                    selected.update(cx, |selected, cx| {
                        *selected = ids.clone();
                        cx.notify();
                    })
                })
                .default_sort(TableSort::descending("mrr"))
                .height(px(420.))
                .row_height(px(52.))
                .rounded(px(16.)),
        )
        .into_any_element()
}
