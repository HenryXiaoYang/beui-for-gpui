use super::{
    AgentActivityItem, AgentActivityLabels, AgentActivitySearch, AgentActivityStep,
    AgentActivityTool, AgentActivityTrace, AgentSearchResult, AgentStepStatus,
};
use crate::{
    Transform,
    interaction::focus_visible,
    motion::SPRING_LAYOUT,
    palette,
    prelude::*,
    shared::agent::{Flow, Origin, gliding, icon_swap},
};
use gpui::Role;
use std::{cell::Cell, rc::Rc};

/// Rows that rise into place, leave upwards, and glide when others do.
///
/// `still` rows were there before, so they don't rise as they are first drawn. Each row learns
/// from `draw`'s last argument whether that holds for what is in it. With `pop`, a leaving row
/// gives up its room at once.
pub(super) fn stack<T: Clone + 'static>(
    id: &'static str,
    items: &[(SharedString, T)],
    still: bool,
    pop: bool,
    window: &mut Window,
    cx: &mut App,
    draw: impl Fn(&T, bool, &mut Window, &mut App) -> AnyElement,
) -> gpui::Div {
    let reduce = motion::reduced_motion(cx);
    let (fade, rise) = if reduce {
        (Transition::NONE, Transition::NONE)
    } else {
        (Transition::tween(0.18, Ease::OUT), SPRING_LAYOUT)
    };
    let origin = Origin::default();
    let list = div().relative().flex().flex_col().gap_0p5();
    let list = list.child(origin.probe());
    window.with_id(id, |window| {
        let keys: Vec<_> = items.iter().map(|(key, _)| key.clone()).collect();
        let present = motion::presence_list("rows", &keys, fade, fade, window, cx);
        // Rows that leave are drawn as they were last.
        let last = window.use_keyed_state("last", cx, |_, _| Vec::<(SharedString, T)>::new());
        let before = last.read(cx).clone();
        let mut shown = Vec::new();
        let rows = present.into_iter().filter_map(|row| {
            let open = row.presence.open;
            let known = if open { items } else { &before };
            let (key, item) = known.iter().find(|(key, _)| *key == row.key)?;
            shown.push((key.clone(), item.clone()));
            let still = still && row.initial;
            let opacity = if still && open {
                1.
            } else {
                row.presence.progress
            };
            Some(window.with_id(key.clone(), |window| {
                let place = window.use_keyed_state("place", cx, |_, _| Rc::<Cell<f32>>::default());
                let place = place.read(cx).clone();
                let from = if reduce || still { 0. } else { 6. };
                let to = if open || reduce { 0. } else { -3. };
                let y = animated_from("y", from, to, rise, window, cx);
                let content = div()
                    .id("item")
                    .relative()
                    .role(Role::ListItem)
                    .child(draw(item, still, window, cx))
                    .when(!open, |this| this.child(div().cover().occlude()));
                let moved = effect(content)
                    .opacity(opacity)
                    .transform(Transform::new().translate(0., y));
                let row = gliding(key.clone(), &origin, &place, moved);
                if pop && !open {
                    let out = div().absolute().left_0().w_full().top(px(place.get()));
                    out.child(row).into_any_element()
                } else {
                    row.into_any_element()
                }
            }))
        });
        let rows: Vec<_> = rows.collect();
        last.update(cx, |last, _| *last = shown);
        list.children(rows)
    })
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
        .child(text(name.clone()).truncate())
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
            let t = motion::elapsed("pulse", (), None, window, cx);
            let pulse = [0.35, 0.8, 0.35];
            let pulse = motion::keyframes(&pulse, &[], Ease::CSS_IN_OUT, (t / 1.5).fract());
            div()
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
                )
                .into_any_element()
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
                .child(text(item.label.clone())),
        )
        .children(item.meta.clone().map(|meta| {
            div()
                .flex_none()
                .text_color(alpha(theme.muted_foreground, 0.55))
                .child(text(meta).nowrap())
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
    let results: Vec<_> = results.map(|r| (r.id.clone(), r.clone())).collect();
    let results = stack(
        "results",
        &results,
        still,
        true,
        window,
        cx,
        |r, _, window, cx| result(r, window, cx),
    );
    let more: &[_] = &[("more".into(), item.more)];
    let more = if item.more > 0 { more } else { &[] };
    let more = stack("more", more, still, false, window, cx, |count, _, _, cx| {
        let more = labels.more_results.replace("{count}", &count.to_string());
        div()
            .py_1()
            .pl_8()
            .pr_1p5()
            .text_color(alpha(cx.theme().muted_foreground, 0.55))
            .child(text(more))
            .into_any_element()
    });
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
                .child(div().min_w_0().child(text(item.query.clone()).truncate())),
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
                .child(text(item.title.clone()).truncate()),
        )
        .children(item.domain.clone().map(|domain| {
            div()
                .min_w_0()
                .text_color(alpha(theme.muted_foreground, 0.55))
                .child(text(domain).truncate())
        }));
    let Some(url) = item.url.clone() else {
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
        .on_click(move |_, _, cx| cx.open_url(&url))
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
                .child(text(action).nowrap()),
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
                .child(text(item.label.clone()).nowrap()),
        )
        .children(item.detail.as_ref().map(|detail| pill(detail, cx)))
        .into_any_element()
}
