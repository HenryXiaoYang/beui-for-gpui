//! beUI's `legend.tsx`.

use super::Series;
use crate::{interaction::focus_visible, prelude::*};
use gpui::{CursorStyle, FocusHandle, HoverListenerMode, Role};

/// Every series as a toggle, which is on while the series is drawn.
pub(crate) fn legend(
    series: &Series,
    label: SharedString,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Stateful<gpui::Div> {
    let entries: Vec<_> = (0..series.table.rows.len())
        .map(|index| entry(series, index, window, cx))
        .collect();
    div()
        .id("legend")
        .role(Role::List)
        .aria_label(label)
        .flex()
        .flex_wrap()
        .items_center()
        .gap_1()
        .type_xs()
        .children(entries)
}

fn entry(
    series: &Series,
    index: usize,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let row = &series.table.rows[index];
    let (id, shown) = (row.id.clone(), series.shows(&row.id));
    window.with_id(id.clone(), |window| {
        let focus = window
            .use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
            .read(cx)
            .clone();
        {
            let (series, id) = (series.clone(), id.clone());
            on_focus_change(&focus, window, cx, move |focused, cx| {
                if shown || !focused {
                    series.hover(focused.then_some(id), cx);
                }
            });
        }
        let ringed = focus_visible("ring", &focus, window, cx);
        let hovered = window.use_keyed_state("hovered", cx, |_, _| false);
        let color = if *hovered.read(cx) {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        let color = animated("color", color, Transition::CSS, window, cx);
        let opacity = if shown { 1. } else { 0.5 };
        let opacity = animated("opacity", opacity, Transition::CSS, window, cx);
        let fill = row.color.opacity(if shown { row.color.a } else { 0. });
        let fill = animated("fill", fill, Transition::CSS, window, cx);
        let name = div()
            .relative()
            .child(text(row.name.clone()))
            .when(!shown, |this| {
                let line = div().absolute().left_0().right_0().top(px(8.)).h(px(1.));
                this.child(line.bg(theme.muted_foreground.opacity(0.6)))
            });
        let (hover, toggle) = (series.clone(), series.clone());
        let toggled = id.clone();
        let button = div()
            .id(("series", index))
            .role(Role::Button)
            .aria_label(row.name.clone())
            .aria_toggled(shown.into())
            .track_focus(&focus)
            .cursor(CursorStyle::PointingHand)
            .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
            .on_hover(move |over, _, cx| {
                hovered.update(cx, |hovered, cx| {
                    *hovered = *over;
                    cx.notify();
                });
                if shown || !over {
                    hover.hover(over.then(|| id.clone()), cx);
                }
            })
            .on_click(move |_, window, cx| toggle.toggle(&toggled, window, cx))
            .relative()
            .flex()
            .min_h_9()
            .items_center()
            .gap_2()
            .rounded_md()
            .px_2()
            .text_color(color)
            .when(ringed, |this| {
                let ring = div().absolute().inset(px(-4.)).rounded(px(10.));
                this.child(ring.border_2().border_color(theme.ring))
            })
            .child(
                div()
                    .flex_none()
                    .size_2p5()
                    .rounded_full()
                    .border_2()
                    .border_color(row.color)
                    .bg(fill),
            )
            .child(name);
        effect(button).opacity(opacity)
    })
}

/// Calls `react` when `focus` has been gained or lost since the last frame.
pub(crate) fn on_focus_change(
    focus: &FocusHandle,
    window: &mut Window,
    cx: &mut App,
    react: impl FnOnce(bool, &mut App) + 'static,
) {
    let focused = window.use_keyed_state("focused", cx, |_, _| false);
    let now = focus.is_focused(window);
    if focused.update(cx, |focused, _| std::mem::replace(focused, now) != now) {
        // GPUI is drawing, when a change wouldn't be drawn.
        window.defer(cx, move |_, cx| react(now, cx));
    }
}
