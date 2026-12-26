//! The results of a search, and the glass behind them.

use super::{
    Choose, MorphingSearchItem,
    motion_parts::{Cursor, highlight},
    state::{RowFocus, Search},
};
use crate::{Filter, Transform, interaction::focus_visible, prelude::*};
use gpui::{Div, Entity, Stateful};

/// How far past its edges the list draws rows.
const OVERSCAN: f32 = 300.;

/// The results, with their highlight.
pub(super) struct List<'a> {
    pub items: &'a [MorphingSearchItem],
    pub active: usize,
    /// Of what is in view.
    pub height: f32,
    pub query: &'a str,
    pub choose: &'a Choose,
}

impl List<'_> {
    pub fn draw(
        self,
        open: bool,
        state: &Entity<Search>,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let theme = *cx.theme();
        let rows: Vec<_> = self
            .items
            .iter()
            .map(|item| (item.id.clone(), item.height()))
            .collect();
        let start: f32 = rows
            .iter()
            .take(self.active)
            .map(|(_, height)| height)
            .sum();
        let [top, height] = highlight(&rows, self.active, 0., false, window, cx);
        let highlight = [top - start, height];
        // Tab has to find the next row, so some past the edges are there too.
        let top = -f32::from(state.read(cx).scroll.offset().y);
        let in_view = top - OVERSCAN..top + self.height + OVERSCAN;
        let end: f32 = rows.iter().map(|(_, height)| height).sum();
        let mut list = div().relative().h(px(end));
        let mut end = 0.;
        for (nth, item) in self.items.iter().enumerate() {
            let start = end;
            end += item.height();
            if end < in_view.start || start > in_view.end {
                continue;
            }
            let active = nth == self.active;
            let id = ElementId::from(item.id.clone());
            let row = window.with_id(id.clone(), |window| {
                let focus = window.use_keyed_state("focus", cx, |window, cx| {
                    RowFocus::new(item.id.clone(), state.downgrade(), window, cx)
                });
                let focus = focus.read(cx).handle.clone();
                let ringed = focus_visible("ringed", &focus, window, cx);
                // GPUI stops a debug build if the focused row is named as well.
                let named = active && !focus.is_focused(window);
                row(item, id)
                    .top(px(start))
                    .track_focus(&focus.tab_stop(open))
                    .aria_selected(active)
                    .aria_position_in_set(nth + 1)
                    .aria_size_of_set(self.items.len())
                    .when(named, |this| this.aria_active_descendant())
                    .when(active, |this| {
                        let [top, height] = highlight;
                        this.child(
                            div()
                                .absolute()
                                .left_0()
                                .right_0()
                                .top(px(top))
                                .h(px(height))
                                .rounded_full()
                                .bg(alpha(theme.foreground, 0.05)),
                        )
                    })
                    .children(ringed.then(|| {
                        let ring = shadow(0., 0., 0., 2., theme.ring).inset();
                        box_shadow(px(item.height() / 2.), [ring])
                    }))
                    .children(contents(item, &theme).into_iter().flatten())
            });
            let cursor = Cursor::at(&item.id, self.query);
            let (state, choose) = (state.downgrade(), self.choose.clone());
            let row = row.when(open, |this| {
                this.on_mouse_move(move |_, _, cx| {
                    state
                        .update(cx, |state, cx| {
                            if state.cursor != cursor {
                                state.cursor = cursor.clone();
                                cx.notify();
                            }
                        })
                        .ok();
                })
                .on_click(move |_, window, cx| choose(nth, window, cx))
            });
            list = list.child(row);
        }
        list
    }
}

fn row(item: &MorphingSearchItem, id: ElementId) -> Stateful<Div> {
    div()
        .id(id)
        .absolute()
        .left_0()
        .flex()
        .w_full()
        .items_center()
        .gap_2p5()
        .rounded_full()
        .px_4()
        .py_2p5()
        .role(gpui::Role::ListBoxOption)
        .aria_label(item.title.clone())
}

fn contents(item: &MorphingSearchItem, theme: &crate::Theme) -> [Option<AnyElement>; 2] {
    let icon = item.icon.map(|icon| {
        icon.size_4()
            .text_color(theme.muted_foreground)
            .into_any_element()
    });
    let words = div()
        .min_w_0()
        .child(
            div()
                .type_sm()
                .medium()
                .text_color(theme.foreground)
                .child(text(item.title.clone()).truncate()),
        )
        .children(item.description.clone().map(|description| {
            div()
                .type_xs()
                .text_color(theme.muted_foreground)
                .child(text(description).truncate())
        }));
    [icon, Some(words.into_any_element())]
}

/// The glass that grows from the field to the panel: laid out at one size and stretched to another,
/// as `motion` does with a `layoutId`, so its corners stretch too.
pub(super) struct Surface {
    pub layout: [f32; 2],
    pub shown: [f32; 2],
    pub radius: f32,
    pub background: Hsla,
    pub ring: Hsla,
    pub blur: f32,
    pub opacity: f32,
}

impl Surface {
    pub fn draw(self) -> impl IntoElement {
        let scale: [f32; 2] = std::array::from_fn(|i| self.shown[i] / self.layout[i].max(1.));
        // `motion` keeps a shadow's spread by the average of both scales.
        let ring = 2. / (scale[0] + scale[1]).max(0.01);
        let radius = px(self.radius);
        let glass = div()
            .relative()
            .w(px(self.layout[0]))
            .h(px(self.layout[1]))
            .rounded(radius)
            .bg(self.background)
            .child(box_shadow(
                radius,
                [shadow(0., 0., 0., ring, self.ring).inset()],
            ));
        effect(glass)
            .rounded(radius)
            .backdrop(Filter::Blur(self.blur))
            .origin(0., 0.)
            .transform(Transform::new().scale_xy(scale[0], scale[1]))
            .opacity(self.opacity)
    }
}
