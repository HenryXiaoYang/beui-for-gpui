use super::{
    AgentActivityItem, AgentActivityLabels, AgentActivitySearch, AgentActivityStep,
    AgentActivityTool, AgentActivityTrace, AgentSearchResult, AgentStepStatus,
};
use crate::{
    Transform,
    in_sight::in_sight,
    interaction::{focus_visible, is_web_link, open_web_link},
    motion::SPRING_LAYOUT,
    palette,
    prelude::*,
    shared::agent::{Flow, Origin, gliding, icon_swap},
};
use gpui::{Role, Size, canvas};
use std::{
    cell::Cell,
    collections::HashMap,
    hash::{DefaultHasher, Hash as _, Hasher as _},
    rc::Rc,
};

/// Rows this far out of view are drawn too.
const MARGIN: Pixels = px(400.);
/// Every entrance, and every change in a row, has ended after this many seconds.
const SETTLED_AFTER: f64 = 1.;

/// What is known of a row since it was last drawn.
#[derive(Default)]
struct Drawn {
    /// How far it is from the top of the list.
    top: Rc<Cell<f32>>,
    size: Rc<Cell<Size<Pixels>>>,
    in_view: Rc<Cell<bool>>,
    /// What it said, since when, and whether it said something else before.
    said: Option<u64>,
    since: f64,
    changed: bool,
}

/// A key for each item, which is its id unless another has that too, and the items by it.
fn keyed<T>(
    items: impl IntoIterator<Item = (SharedString, T)>,
) -> (Vec<SharedString>, HashMap<SharedString, T>) {
    let mut known = HashMap::new();
    let mut keys = Vec::new();
    let mut counts = HashMap::new();
    for (id, item) in items {
        // Ids come from models, which repeat themselves.
        let mut key = id.clone();
        while known.contains_key(&key) {
            let count = counts.entry(id.clone()).or_insert(1);
            *count += 1;
            key = format!("{id} {count}").into();
        }
        known.insert(key.clone(), item);
        keys.push(key);
    }
    (keys, known)
}

/// Rows that rise into place, leave upwards, and glide when others do.
///
/// `still` rows were there before, so they don't rise as they are first drawn. Each row learns
/// from `draw`'s last argument whether that holds for what is in it. With `pop`, a leaving row
/// gives up its room at once.
///
/// A row that `says` something and is far out of view is not drawn. It only keeps its room, for as
/// long as it says the same.
#[allow(clippy::too_many_arguments)]
pub(super) fn stack<T: 'static>(
    id: &'static str,
    items: impl IntoIterator<Item = (SharedString, T)>,
    still: bool,
    pop: bool,
    window: &mut Window,
    cx: &mut App,
    says: impl Fn(&T) -> Option<u64>,
    draw: impl Fn(&T, bool, &mut Window, &mut App) -> AnyElement,
) -> gpui::Div {
    let reduce = motion::reduced_motion(cx);
    let (fade, rise) = if reduce {
        (Transition::NONE, Transition::NONE)
    } else {
        (Transition::tween(0.18, Ease::OUT), SPRING_LAYOUT)
    };
    let now = motion::now(cx);
    let origin = Origin::default();
    window.with_id(id, |window| {
        let width = window.use_keyed_state("width", cx, |_, _| Rc::<Cell<Pixels>>::default());
        let width = width.read(cx).clone();
        let list = div().relative().flex().flex_col().gap_0p5();
        let list = list.child(origin.probe()).child(measure(width.clone()));
        let (keys, mut known) = keyed(items);
        let present = motion::presence_list("rows", &keys, fade, fade, window, cx);
        // Rows that leave are drawn as they were last.
        let last = window.use_keyed_state("last", cx, |_, _| HashMap::<SharedString, T>::new());
        let mut last_items = last.update(cx, |last, _| std::mem::take(last));
        let mut rows = Vec::with_capacity(present.len());
        let mut shown = HashMap::with_capacity(present.len());
        for row in present {
            let open = row.presence.open;
            let known = if open { &mut known } else { &mut last_items };
            let Some(item) = known.remove(&row.key) else {
                continue;
            };
            let still = still && row.initial;
            let opacity = if still && open {
                1.
            } else {
                row.presence.progress
            };
            let key = row.key;
            rows.push(window.with_id(key.clone(), |window| {
                let drawn = window.use_keyed_state("drawn", cx, |_, _| Drawn::default());
                let says = says(&item).filter(|_| open);
                let (settled, changed) = drawn.update(cx, |drawn, _| {
                    if says.is_none() || drawn.said != says {
                        drawn.changed = says.is_none() || drawn.said.is_some();
                        (drawn.said, drawn.since) = (says, now);
                    }
                    (now - drawn.since > SETTLED_AFTER, drawn.changed)
                });
                let drawn = drawn.read(cx);
                let (top, size) = (drawn.top.clone(), drawn.size.clone());
                let in_view = drawn.in_view.clone();
                // An entrance doesn't change its size, so one that comes in unseen is left out too.
                let known = size.get().height > px(0.) && size.get().width == width.get();
                // A screen reader only finds what is drawn.
                let away = !in_view.get() && !window.is_a11y_active();
                if (settled || !changed) && known && away {
                    let room = div().h(size.get().height).child(look(size, in_view));
                    return room.into_any_element();
                }
                // One that was away is drawn anew, but has made its entrance.
                let still = still || settled;
                let from = if reduce || still { 0. } else { 6. };
                let to = if open || reduce { 0. } else { -3. };
                let y = animated_from("y", from, to, rise, window, cx);
                let content = div()
                    .id("item")
                    .relative()
                    .role(Role::ListItem)
                    .child(look(size, in_view))
                    .child(draw(&item, still, window, cx))
                    .when(!open, |this| this.child(div().cover().occlude()));
                let content = effect(content)
                    .opacity(opacity)
                    .transform(Transform::new().translate(0., y));
                let row = gliding(key.clone(), &origin, &top, content);
                if pop && !open {
                    let out = div().absolute().left_0().w_full().top(px(top.get()));
                    out.child(row).into_any_element()
                } else {
                    row.into_any_element()
                }
            }));
            shown.insert(key, item);
        }
        last.update(cx, |last, _| *last = shown);
        list.children(rows)
    })
}

/// Notes how wide the list is.
fn measure(width: Rc<Cell<Pixels>>) -> impl IntoElement {
    let probe = canvas(
        move |bounds, window, _| {
            if width.replace(bounds.size.width) != bounds.size.width {
                window.request_animation_frame();
            }
        },
        |_, _, _, _| {},
    );
    probe.absolute().top_0().left_0().w_full().h_0()
}

/// Notes the size of a row, and whether it is in view or near it.
fn look(size: Rc<Cell<Size<Pixels>>>, in_view: Rc<Cell<bool>>) -> impl IntoElement {
    canvas(
        move |bounds, window, _| {
            size.set(bounds.size);
            let near = window.content_mask().bounds.dilate(MARGIN);
            let near = near.intersects(&bounds);
            if !in_view.replace(near) && near {
                window.request_animation_frame();
            }
        },
        |_, _, _, _| {},
    )
    .cover()
}

/// What `item` says, if nothing in it can take focus.
pub(super) fn says(item: &AgentActivityItem) -> Option<u64> {
    let mut hasher = DefaultHasher::new();
    match item {
        AgentActivityItem::Step(item) => (&item.label, &item.meta).hash(&mut hasher),
        AgentActivityItem::Text(item) if item.content.has_links() => return None,
        AgentActivityItem::Text(item) => item.content.as_str().hash(&mut hasher),
        AgentActivityItem::Search(_) => return None,
        AgentActivityItem::Tool(item) => item.target.hash(&mut hasher),
        AgentActivityItem::Trace(item) => (&item.label, &item.detail).hash(&mut hasher),
    }
    Some(hasher.finish())
}

pub(super) fn row(
    item: &AgentActivityItem,
    labels: &AgentActivityLabels,
    still: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    match item {
        AgentActivityItem::Step(item) => step(item, window, cx),
        AgentActivityItem::Text(item) => base()
            .py_1()
            .text_color(cx.theme().muted_foreground)
            .child(Flow::new("text", item.content.clone()))
            .into_any_element(),
        AgentActivityItem::Search(item) => search(item, labels, still, window, cx),
        AgentActivityItem::Tool(item) => tool(item, labels, cx),
        AgentActivityItem::Trace(item) => trace(item, window, cx),
    }
}

fn base() -> gpui::Div {
    div().w_full().px_1p5()
}

fn icon_box() -> gpui::Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size_4()
}

/// A name in monospaced type on a tint, cut to the width that is left.
fn pill(name: &SharedString, cx: &App) -> gpui::Div {
    let theme = cx.theme();
    div()
        .min_w_0()
        .flex_1()
        .rounded_full()
        .bg(alpha(theme.muted, 0.8))
        .px_2p5()
        .py_1()
        .mono()
        .type_xs()
        .text_color(alpha(theme.muted_foreground, 0.7))
        .child(text(name.clone()).truncate().id("name"))
}

fn step(item: &AgentActivityStep, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let key = match item.status {
        AgentStepStatus::Pending => "pending",
        AgentStepStatus::Active => "active",
        AgentStepStatus::Complete => "complete",
    };
    let mark = icon_swap("mark", key, window, cx, |key, window, cx| match key {
        "complete" => lucide::CHECK.size_4().stroke_width(1.8).into_any_element(),
        "active" => {
            let t = motion::elapsed_exact("pulse", (), Some(0.), window, cx);
            let pulse = [0.35, 0.8, 0.35];
            // Browsers ease a fade once from end to end.
            let eased = Ease::CSS_IN_OUT.at((t / 1.5).fract() as f32);
            let pulse = motion::keyframes(&pulse, &[], Ease::LINEAR, eased);
            let mark = div()
                .flex()
                .items_center()
                .justify_center()
                .size_3()
                .rounded_full()
                .bg(alpha(theme.foreground, 0.1 * pulse))
                .child(
                    div()
                        .size_1p5()
                        .rounded_full()
                        .bg(alpha(theme.foreground, 0.6)),
                );
            in_sight(true, mark).into_any_element()
        }
        _ => lucide::CIRCLE.size_3().stroke_width(1.5).into_any_element(),
    });
    let label = if item.status == AgentStepStatus::Pending {
        alpha(theme.muted_foreground, 0.55)
    } else {
        alpha(theme.foreground, 0.9)
    };
    base()
        .flex()
        .min_h_7()
        .items_start()
        .gap_2p5()
        .py_1()
        .child(
            icon_box()
                .mt_0p5()
                .text_color(alpha(theme.muted_foreground, 0.7))
                .child(mark),
        )
        .child(
            div()
                .min_w_0()
                .flex_1()
                .text_color(label)
                .child(text(item.label.clone()).id("label")),
        )
        .children(item.meta.clone().map(|meta| {
            div()
                .flex_none()
                .text_color(alpha(theme.muted_foreground, 0.55))
                .child(text(meta).nowrap().id("meta"))
        }))
        .into_any_element()
}

fn search(
    item: &AgentActivitySearch,
    labels: &AgentActivityLabels,
    still: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = *cx.theme();
    let results = item.results.iter();
    let results = stack(
        "results",
        results.map(|r| (r.id.clone(), r.clone())),
        still,
        true,
        window,
        cx,
        |_| None,
        |r, _, window, cx| result(r, window, cx),
    );
    let more = (item.more > 0).then(|| ("more".into(), item.more));
    let draw_more = |count: &usize, _: bool, _: &mut Window, cx: &mut App| {
        let more = labels.more_results.replace("{count}", &count.to_string());
        div()
            .py_1()
            .pl_8()
            .pr_1p5()
            .text_color(alpha(cx.theme().muted_foreground, 0.55))
            .child(text(more).id("more"))
            .into_any_element()
    };
    let more = stack("more", more, still, false, window, cx, |_| None, draw_more);
    div()
        .flex()
        .flex_col()
        .child(
            base()
                .flex()
                .min_h_7()
                .items_center()
                .gap_2p5()
                .py_1()
                .text_color(theme.muted_foreground)
                .child(
                    div()
                        .flex_none()
                        .child(lucide::SEARCH.size_4().stroke_width(1.7)),
                )
                .child(
                    div()
                        .min_w_0()
                        .child(text(item.query.clone()).truncate().id("query")),
                ),
        )
        // Between the parts, but only those there are.
        .when(!item.results.is_empty(), |this| this.child(div().h_0p5()))
        .child(results.pl_4())
        .when(item.more > 0, |this| this.child(div().h_0p5()))
        .child(more)
        .into_any_element()
}

fn result(item: &AgentSearchResult, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let icon = match &item.icon {
        Some(draw) => draw(window, cx),
        // Lucide renamed Globe2 to Earth.
        None => lucide::EARTH.size_3().into_any_element(),
    };
    let url = item.url.clone().filter(|url| is_web_link(url));
    // A link has a name of its own.
    let words = |id: &'static str, words: &SharedString| {
        let words = text(words.clone()).truncate();
        if url.is_some() { words } else { words.id(id) }
    };
    let content = base()
        .relative()
        .flex()
        .min_h_7()
        .items_center()
        .gap_2()
        .rounded(px(6.))
        .py_1()
        .child(
            icon_box()
                .size_5()
                .text_color(theme.muted_foreground)
                .child(icon),
        )
        .child(
            div()
                .min_w_0()
                .medium()
                .text_color(alpha(theme.foreground, 0.9))
                .child(words("title", &item.title)),
        )
        .children(item.domain.as_ref().map(|domain| {
            div()
                .min_w_0()
                .text_color(alpha(theme.muted_foreground, 0.55))
                .child(words("domain", domain))
        }));
    let Some(url) = url else {
        return content.into_any_element();
    };
    let pointer = pointer("pointer", window, cx);
    let tint = if pointer.hovered { 0.04 } else { 0. };
    let tint = alpha(theme.foreground, tint);
    let tint = animated("tint", tint, Transition::CSS, window, cx);
    let focus = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true));
    let focus = focus.read(cx).clone();
    let ringed = focus_visible("ring", &focus, window, cx);
    pointer
        .track(content.id("result"))
        .track_focus(&focus)
        .role(Role::Link)
        .aria_label(item.title.clone())
        .bg(tint)
        .cursor_pointer()
        .on_click(move |_, _, cx| open_web_link(&url, cx))
        .when(ringed, |this| {
            this.child(box_shadow(px(6.), [ring(2., theme.ring)]))
        })
        .into_any_element()
}

/// `deploy` as `Deploy`.
fn capitalized(word: &str) -> String {
    let mut chars = word.chars();
    let first = chars.next().map(|first| first.to_uppercase().to_string());
    first.unwrap_or_default() + chars.as_str()
}

fn tool(item: &AgentActivityTool, labels: &AgentActivityLabels, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let (icon, action) = match item.action.as_ref() {
        "read" => (lucide::FILE_TEXT, labels.read.clone()),
        "edit" => (lucide::PENCIL_LINE, labels.edit.clone()),
        "write" => (lucide::PENCIL_LINE, labels.write.clone()),
        "run" => (lucide::SQUARE_TERMINAL, labels.run.clone()),
        other => (lucide::WRENCH, capitalized(other).into()),
    };
    let counts = [
        ("+", item.additions, palette::EMERALD_500),
        ("−", item.deletions, palette::ROSE_500),
    ];
    let counts = counts.map(|(sign, count, color)| {
        let count = text(format!("{sign}{}", count?)).tabular().nowrap();
        let count = count.id(sign);
        Some(div().text_color(color).child(count))
    });
    base()
        .flex()
        .min_h_8()
        .items_center()
        .gap_2p5()
        .py_0p5()
        .child(
            icon_box()
                .text_color(alpha(theme.muted_foreground, 0.7))
                .child(icon.size_4()),
        )
        .child(
            div()
                .flex_none()
                .medium()
                .text_color(alpha(theme.foreground, 0.9))
                .child(text(action).nowrap().id("action")),
        )
        .child(pill(&item.target, cx))
        .when(counts.iter().any(Option::is_some), |this| {
            let row = div().flex().flex_none().items_center().gap_2().mono();
            this.child(row.children(counts.into_iter().flatten()))
        })
        .into_any_element()
}

fn trace(item: &AgentActivityTrace, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = *cx.theme();
    let icon = match (&item.icon, item.kind.as_ref()) {
        (Some(draw), _) => draw(window, cx),
        (_, kind) => match kind {
            "thinking" => lucide::BRAIN,
            "message" => lucide::MESSAGE_SQUARE,
            "write" => lucide::PENCIL_LINE,
            "run" => lucide::SQUARE_TERMINAL,
            "read" => lucide::IMAGE,
            _ => lucide::WRENCH,
        }
        .size_4()
        .into_any_element(),
    };
    base()
        .flex()
        .min_h_8()
        .items_center()
        .gap_2p5()
        .py_0p5()
        .child(
            icon_box()
                .text_color(alpha(theme.muted_foreground, 0.7))
                .child(icon),
        )
        .child(
            div()
                .flex_none()
                .medium()
                .text_color(alpha(theme.foreground, 0.9))
                .child(text(item.label.clone()).nowrap().id("label")),
        )
        .children(item.detail.as_ref().map(|detail| pill(detail, cx)))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_that_repeat_get_a_number() {
        let ids = ["a", "a 2", "a", "a"].map(|id| (id.into(), id));
        assert_eq!(keyed(ids).0, ["a", "a 2", "a 3", "a 4"]);
        // Looking for a free number from the start each time takes minutes for these.
        let (keys, items) = keyed((0..30_000).map(|nth| ("same".into(), nth)));
        assert_eq!((keys[29_999].as_ref(), items.len()), ("same 30000", 30_000));
    }
}
