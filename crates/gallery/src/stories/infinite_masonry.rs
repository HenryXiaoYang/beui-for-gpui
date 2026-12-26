use beui::{infinite_masonry::InfiniteMasonry, prelude::*, text::tracking};
use gpui::{Entity, ObjectFit, img};
use std::time::Duration;

const PAGE_SIZE: usize = 6;
const MAX_ITEMS: usize = 42;

struct Source {
    title: &'static str,
    category: &'static str,
    photo: &'static str,
    height: f32,
}

const fn source(
    title: &'static str,
    category: &'static str,
    photo: &'static str,
    height: f32,
) -> Source {
    Source {
        title,
        category,
        photo,
        height,
    }
}

const SOURCES: [Source; 6] = [
    source(
        "Soft geometry",
        "ARCHITECTURE",
        "1511818966892-d7d671e672a2",
        260.,
    ),
    source(
        "Open horizon",
        "LANDSCAPE",
        "1500530855697-b586d89ba3ee",
        190.,
    ),
    source(
        "Working rhythm",
        "WORKSPACE",
        "1497366754035-f200968a6e72",
        230.,
    ),
    source("Shared table", "STUDIO", "1524758631624-e2822e304c36", 300.),
    source("In session", "PEOPLE", "1521737711867-e3b97375f902", 210.),
    source("After hours", "OFFICE", "1504384308090-c894fdcc538d", 280.),
];

struct Gallery {
    count: usize,
    loading: bool,
}

pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let gallery = window.use_keyed_state("gallery", cx, |_, _| Gallery {
        count: 12,
        loading: false,
    });
    let (count, loading) = {
        let gallery = gallery.read(cx);
        (gallery.count, gallery.loading)
    };
    let heading = div()
        .child(
            div()
                .type_sm()
                .medium()
                .text_color(theme.foreground)
                .child(text("Visual index")),
        )
        .child(
            div()
                .mt_0p5()
                .type_xs()
                .text_color(theme.muted_foreground)
                .child(text("Scroll to load the next page")),
        );
    let total = div()
        .mono()
        .type_xs()
        .text_color(theme.muted_foreground)
        .child(text(format!("{count} items")).tabular());
    div()
        .w_full()
        .max_w(px(1024.))
        .child(
            div()
                .mb_3()
                .flex()
                .items_end()
                .justify_between()
                .gap_4()
                .px_1()
                .child(heading)
                .child(total),
        )
        .child(
            InfiniteMasonry::new("feed", count, |index, _, cx| card(index, cx))
                .item_key(|index| ("gallery", index))
                .estimate_size(|index| SOURCES[index % SOURCES.len()].height + 66.)
                .on_load_more(move |window, cx| load_more(&gallery, window, cx))
                .has_more(count < MAX_ITEMS)
                .loading(loading)
                .aria_label("Visual inspiration gallery")
                .h(px(544.))
                // Chrome keeps 15px free for a scrollbar, which GPUI doesn't draw.
                .pr(px(27.)),
        )
        .child(
            div()
                .mt_3()
                .grid()
                .grid_cols(2)
                .gap_3()
                .child(small_feed(window, cx))
                .child(InfiniteMasonry::new("empty", 0, |_, _, cx| blank(cx)).h_72()),
        )
        .into_any_element()
}

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Failed,
    Loading,
    Loaded,
}

/// Fails to load its second page the first time.
fn small_feed(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let page = window.use_keyed_state("page", cx, |_, _| Page::Failed);
    let now = *page.read(cx);
    let count = if now == Page::Loaded { 2 } else { 1 };
    let feed = InfiniteMasonry::new("small", count, |_, _, cx| blank(cx))
        .has_more(now != Page::Loaded)
        .loading(now == Page::Loading)
        .on_retry(move |_, window, cx| {
            page.write(cx, Page::Loading);
            let page = page.downgrade();
            window
                .spawn(cx, async move |cx| {
                    cx.background_executor()
                        .timer(Duration::from_millis(650))
                        .await;
                    page.update(cx, |page, cx| {
                        *page = Page::Loaded;
                        cx.notify();
                    })
                })
                .detach_and_log_err(cx);
        })
        .end_state(text("You're all caught up"))
        .h_72()
        .pr(px(27.));
    if now == Page::Failed {
        feed.error(text(
            "The connection was lost. Check your network and try again.",
        ))
    } else {
        feed
    }
}

fn blank(cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    div()
        .h_20()
        .rounded(px(16.))
        .border_1()
        .border_color(theme.border)
        .bg(theme.card)
        .into_any_element()
}

fn load_more(gallery: &Entity<Gallery>, window: &mut Window, cx: &mut App) {
    gallery.update(cx, |gallery, cx| {
        gallery.loading = true;
        cx.notify();
    });
    let gallery = gallery.downgrade();
    window
        .spawn(cx, async move |cx| {
            cx.background_executor()
                .timer(Duration::from_millis(650))
                .await;
            gallery.update(cx, |gallery, cx| {
                gallery.count = (gallery.count + PAGE_SIZE).min(MAX_ITEMS);
                gallery.loading = false;
                cx.notify();
            })
        })
        .detach_and_log_err(cx);
}

fn card(index: usize, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let source = &SOURCES[index % SOURCES.len()];
    let title = format!("{} {}", source.title, index / SOURCES.len() + 1);
    let photo = format!(
        "https://images.unsplash.com/photo-{}?auto=format&fit=crop&w=720&q=80",
        source.photo
    );
    div()
        .rounded(px(16.))
        .border_1()
        .border_color(theme.border)
        .bg(theme.card)
        .child(
            div()
                .relative()
                .w_full()
                .h(px(source.height))
                .overflow_hidden()
                .child(
                    img(photo)
                        .absolute()
                        .size_full()
                        .min_h_0()
                        .rounded_tl(px(15.))
                        .rounded_tr(px(15.))
                        .object_fit(ObjectFit::Cover),
                ),
        )
        .child(
            div()
                .flex()
                .items_start()
                .justify_between()
                .gap_3()
                .p_3()
                .child(
                    div()
                        .type_sm()
                        .medium()
                        .text_color(theme.foreground)
                        .child(text(title)),
                )
                .child(
                    div()
                        .flex_none()
                        .type_ratio(11.)
                        .text_color(theme.muted_foreground)
                        .child(text(source.category).tracking(tracking::WIDER).nowrap()),
                ),
        )
        .into_any_element()
}
