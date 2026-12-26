use super::table::{Person, badge, person};
use beui::{
    format::NumberFormat,
    prelude::*,
    table::{Table, TableColumn},
};
use gpui::{Entity, TextAlign};
use std::{rc::Rc, time::Duration};

const PAGE_SIZE: usize = 20;
const MAX_PAGES: usize = 8;

#[derive(Default)]
struct People {
    rows: Rc<[Person]>,
    loading: bool,
}

impl People {
    fn done(&self) -> bool {
        self.rows.len() >= PAGE_SIZE * MAX_PAGES
    }
}

fn load_more(people: &Entity<People>, window: &mut Window, cx: &mut App) {
    if people.read(cx).loading || people.read(cx).done() {
        return;
    }
    people.update(cx, |people, cx| {
        people.loading = true;
        cx.notify();
    });
    let people = people.downgrade();
    window
        .spawn(cx, async move |cx| {
            // Stands in for a request.
            cx.background_executor()
                .timer(Duration::from_millis(700))
                .await;
            people
                .update(cx, |people, cx| {
                    let count = people.rows.len() + PAGE_SIZE;
                    people.rows = (0..count).map(person).collect();
                    people.loading = false;
                    cx.notify();
                })
                .ok();
        })
        .detach();
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let people = window.use_keyed_state("people", cx, |_, _| People::default());
    if people.read(cx).rows.is_empty() {
        load_more(&people, window, cx);
    }
    let now = people.read(cx);
    let (rows, loading) = (now.rows.clone(), now.loading);
    let status = match (loading, now.done()) {
        (true, _) => "Loading…",
        (_, true) => "All loaded",
        _ => "Scroll for more",
    };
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
                .child(text(format!("{} loaded", rows.len())))
                .child(text(status)),
        )
        .child(
            Table::new("people", rows)
                .column(TableColumn::new("name", "Name").cell(|p: &Person, _, _| {
                    div()
                        .min_w_0()
                        .medium()
                        .child(text(p.name.clone()).truncate())
                }))
                .column(
                    TableColumn::new("email", "Email")
                        .width(px(220.))
                        .text(|p: &Person| p.email.clone()),
                )
                .column(
                    TableColumn::new("role", "Role")
                        .width(px(110.))
                        .text(|p: &Person| p.role),
                )
                .column(
                    TableColumn::new("status", "Status")
                        .width(px(120.))
                        .cell(|p: &Person, _, cx| badge(p.status, cx.theme().dark)),
                )
                .column(
                    TableColumn::new("mrr", "MRR")
                        .align(TextAlign::Right)
                        .width(px(100.))
                        .cell(|p: &Person, _, _| {
                            let mrr = NumberFormat::new().format(p.mrr as f64);
                            div().w_full().child(text(format!("${mrr}")).tabular())
                        }),
                )
                .row_id(|p, _| p.id.to_string())
                .height(px(420.))
                .row_height(px(52.))
                .on_end_reached(move |window, cx| load_more(&people, window, cx))
                .loading(loading)
                .rounded(px(16.)),
        )
        .into_any_element()
}
