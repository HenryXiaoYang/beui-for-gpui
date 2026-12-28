//! The card of recent searches and suggestions that grows out of the bar.

use super::{
    MorphingSearchChipsLabels, RADIUS, glass,
    logic::{Kind, Row, matched},
    state::{Actions, Chips, Shown},
};
use crate::{
    Transform,
    components::morphing_search::motion_parts::{Cursor, highlight, reveal},
    in_sight::in_sight,
    interaction::focus_visible,
    prelude::*,
};
use gpui::{Div, Entity, Stateful};
use std::rc::Rc;

/// Lands with a soft overshoot, and folds back faster than it grew.
const GROW: Transition = Transition::spring(380., 28., 0.8);
const FOLD: Transition = Transition::spring(520., 40., 0.6);
const GLASS_IN: Transition = Transition::tween(0.1, Ease::CSS_OUT);
const GLASS_OUT: Transition = Transition::tween(0.12, Ease::CSS_OUT).delay(0.1);
/// The content waits for the shape to arrive and leaves before it goes.
const CONTENT_IN: Transition = Transition::tween(0.18, Ease::OUT).delay(0.12);
const CONTENT_OUT: Transition = Transition::tween(0.08, Ease::OUT);
/// The pill the card starts from, tucked halfway behind the bar.
const SEED: [f32; 2] = [112., 40.];
const TUCK: f32 = 28.;

const PAD: f32 = 8.;
const HEADING: f32 = 36.;
const ROW: f32 = 40.;
const LIST_MAX: f32 = 320.;

/// Where the card is on its way in or out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Growth {
    size: [f32; 2],
    y: f32,
    glass: f32,
    content: f32,
}

/// Call it on every render, with the size of the open card. `None` while there is nothing to draw.
pub(super) fn growth(
    open: bool,
    size: [f32; 2],
    below: bool,
    window: &mut Window,
    cx: &mut App,
) -> Option<Growth> {
    let reduce = motion::reduced_motion(cx);
    let tuck = if below { -TUCK } else { TUCK };
    let shown = if open { 1. } else { 0. };
    let (target, y) = if open || reduce {
        (size, 0.)
    } else {
        (SEED, tuck)
    };
    let shape = match (reduce, open) {
        (true, _) => Transition::NONE,
        (_, true) => GROW,
        (_, false) => FOLD,
    };
    let (glass, content) = match (reduce, open) {
        (true, true) => (Transition::NONE, Transition::tween(0.15, Ease::CSS_OUT)),
        (true, false) => (Transition::tween(0.12, Ease::CSS_OUT), CONTENT_OUT),
        (false, true) => (GLASS_IN, CONTENT_IN),
        (false, false) => (GLASS_OUT, CONTENT_OUT),
    };
    let growth = Growth {
        size: [
            animated("width", target[0], shape, window, cx),
            animated("height", target[1], shape, window, cx),
        ],
        y: animated("y", y, shape, window, cx),
        glass: animated("glass", shown, glass, window, cx),
        content: animated("content", shown, content, window, cx),
    };
    let gone = growth.size == target && growth.glass == 0. && growth.content == 0.;
    (open || !gone).then_some(growth)
}

/// The height of the card's content, when it is made of nothing but rows.
pub(super) fn natural_height(rows: usize, loading: bool, view: f32) -> f32 {
    let loading = if loading { ROW } else { 0. };
    2. * PAD + HEADING + list_height(rows, view) + loading
}

fn list_height(rows: usize, view: f32) -> f32 {
    (rows as f32 * ROW).min(LIST_MAX).min(view * 0.45)
}

pub(super) struct Panel<'a> {
    pub shown: Shown,
    pub has_recents: bool,
    pub open: bool,
    /// Of the bar's footprint, which the content fills.
    pub width: f32,
    pub height: f32,
    pub growth: Growth,
    pub empty_state: Option<AnyElement>,
    pub labels: &'a MorphingSearchChipsLabels,
    pub actions: &'a Rc<Actions>,
    pub state: &'a Entity<Chips>,
}

impl Panel<'_> {
    pub(super) fn draw(self, window: &mut Window, cx: &mut App) -> Div {
        let below = self.state.read(cx).below;
        let growth = self.growth;
        let reduce = motion::reduced_motion(cx);
        // Only on the way in: it stays put as it leaves.
        let from = if self.state.read(cx).came_from_below {
            -6.
        } else {
            6.
        };
        let shift = if reduce {
            0.
        } else {
            animated_from("shift", from, 0., CONTENT_IN, window, cx)
        };
        let [width, height] = growth.size;
        let card = div()
            .absolute()
            .left(px((self.width - width) / 2.))
            .map(|this| {
                if below {
                    this.top(px(growth.y))
                } else {
                    this.bottom(px(-growth.y))
                }
            })
            .child(glass([width, height], cx).opacity(growth.glass));
        let (open, height) = (self.open, self.height);
        let content = self.content(window, cx);
        div()
            .absolute()
            .left_0()
            .right_0()
            .map(|this| {
                if below {
                    this.top_full().mt_2()
                } else {
                    this.bottom_full().mb_2()
                }
            })
            .child(card)
            .child(
                effect(
                    div()
                        .id("content")
                        .relative()
                        .w_full()
                        .min_h(px(height))
                        .p_2()
                        .when(open, |this| this.occlude())
                        .child(content),
                )
                .opacity(growth.content)
                .transform(Transform::new().translate(0., shift)),
            )
    }

    fn content(self, window: &mut Window, cx: &mut App) -> Div {
        let theme = *cx.theme();
        let searching = !self.shown.query.is_empty();
        let labels = self.labels;
        let heading = if searching {
            &labels.suggestions
        } else {
            &labels.recent
        };
        let clear = (!searching && self.has_recents).then(|| self.clear(window, cx));
        let mut content = div().flex().flex_col().child(
            div()
                .flex()
                .flex_none()
                .h_9()
                .items_center()
                .justify_between()
                .px_3()
                .child(
                    div()
                        .type_xs()
                        .medium()
                        .text_color(theme.muted_foreground)
                        .child(text(heading.clone()).nowrap()),
                )
                .children(clear),
        );
        if !self.shown.rows.is_empty() {
            let name = if searching {
                &labels.suggestions
            } else {
                &labels.recent_searches
            };
            let height = list_height(
                self.shown.rows.len(),
                f32::from(window.viewport_size().height),
            );
            content = content.child(
                div()
                    .id("list")
                    .role(gpui::Role::ListBox)
                    .aria_label(name.clone())
                    .h(px(height))
                    .flex_none()
                    .overflow_y_scroll()
                    .track_scroll(&self.state.read(cx).list)
                    .child(self.rows(height, window, cx)),
            );
        } else if let Some(empty) = self.empty_state.filter(|_| !searching) {
            content = content.child(
                div()
                    .px_3()
                    .pb_2()
                    .pt_1()
                    .type_sm()
                    .text_color(theme.muted_foreground)
                    .child(empty),
            );
        }
        content.when(self.shown.loading, |this| {
            let still = motion::reduced_motion(cx);
            let turn = if still {
                0.
            } else {
                360. * motion::elapsed_exact("spin", (), Some(0.), window, cx).fract() as f32
            };
            let spinner = lucide::LOADER_CIRCLE.size_4().rotate(turn);
            this.child(
                div()
                    .flex()
                    .flex_none()
                    .h_10()
                    .items_center()
                    .gap_3()
                    .px_3()
                    .type_sm()
                    .text_color(theme.muted_foreground)
                    .child(in_sight(!still, spinner))
                    .child(text(labels.searching.clone()).nowrap()),
            )
        })
    }

    fn clear(&self, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let theme = *cx.theme();
        let pointer = pointer("clear-pointer", window, cx);
        let color = if pointer.hovered {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        let color = animated("clear-color", color, Transition::CSS, window, cx);
        let focus = super::handle("clear-focus", window, cx);
        let ringed = focus_visible("clear-ring", &focus, window, cx);
        let actions = self.actions.clone();
        pointer
            .track(div().id("clear").track_focus(&focus.tab_stop(self.open)))
            .relative()
            .rounded_full()
            .px_2()
            .py_0p5()
            .type_xs()
            .text_color(color)
            .role(gpui::Role::Button)
            .aria_label(self.labels.clear.clone())
            .when(ringed, |this| {
                this.child(box_shadow(px(10.), [ring(2., theme.ring)]))
            })
            .child(text(self.labels.clear.clone()).nowrap())
            .when(self.open, |this| {
                this.on_click(move |_, window, cx| actions.clear_recents(window, cx))
            })
    }

    fn rows(&self, height: f32, window: &mut Window, cx: &mut App) -> Div {
        let Shown { query, rows, .. } = &self.shown;
        let ids: Vec<SharedString> = rows.iter().map(|row| row.id.clone()).collect();
        let active = self.state.update(cx, |state, _| {
            let active = state.cursor.settle(&ids, query);
            let revealed = Some((active, query.clone()));
            if state.revealed != revealed {
                state.revealed = revealed;
                let (start, top) = (active as f32 * ROW, -f32::from(state.list.offset().y));
                let top = reveal(start, start + ROW, top, height);
                state.list.set_offset(point(px(0.), px(-top)));
            }
            active
        });
        // The list goes up as the card grows, unless that is under the bar.
        let list_top = if self.state.read(cx).below {
            0.
        } else {
            -self.height
        };
        let heights: Vec<_> = ids.into_iter().map(|id| (id, ROW)).collect();
        let [top, _] = highlight(&heights, active, list_top, true, window, cx);
        let mut list = div().flex().flex_col();
        for (nth, row) in rows.iter().enumerate() {
            let id = ElementId::from(row.id.clone());
            let highlight = (nth == active).then_some(top - nth as f32 * ROW);
            let row = window.with_id(id.clone(), |window| {
                self.row(row, id, highlight, window, cx)
                    .aria_position_in_set(nth + 1)
                    .aria_size_of_set(rows.len())
            });
            list = list.child(row);
        }
        list
    }

    fn row(
        &self,
        row: &Row,
        id: ElementId,
        highlight: Option<f32>,
        window: &mut Window,
        cx: &mut App,
    ) -> Stateful<Div> {
        let theme = *cx.theme();
        let query = &self.shown.query;
        let label = match matched(&row.label, query).filter(|_| row.kind != Kind::Query) {
            Some(at) => rich_text([
                span(row.label[..at.start].to_string()),
                span(row.label[at.clone()].to_string()).weight(gpui::FontWeight::MEDIUM),
                span(row.label[at.end..].to_string()),
            ]),
            None => text(row.label.clone()),
        };
        let recent = row.kind == Kind::Recent;
        let icon = if recent {
            lucide::CLOCK
        } else {
            lucide::SEARCH
        };
        let remove = recent.then(|| self.remove(row, window, cx));
        div()
            .id(id)
            .relative()
            .flex()
            .flex_none()
            .w_full()
            .h_10()
            .items_center()
            .gap_3()
            .rounded_full()
            .px_3()
            .type_sm()
            .text_color(theme.foreground)
            .cursor_pointer()
            .role(gpui::Role::ListBoxOption)
            .aria_label(row.label.clone())
            .aria_selected(highlight.is_some())
            .when_some(highlight, |this, top| {
                this.aria_active_descendant().child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .top(px(top))
                        .h_full()
                        .rounded_full()
                        .bg(alpha(theme.foreground, 0.06)),
                )
            })
            .child(icon.size_4().text_color(theme.muted_foreground))
            .child(div().min_w_0().flex_1().child(label.truncate()))
            .children(remove)
            // The field keeps focus.
            .on_mouse_down(gpui::MouseButton::Left, |_, window, _| {
                window.prevent_default()
            })
            .when(self.open, |this| {
                let cursor = Cursor::at(&row.id, query);
                let (state, actions) = (self.state.downgrade(), self.actions.clone());
                let term = row.label.clone();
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
                .on_click(move |_, window, cx| actions.add_chip(&term, window, cx))
            })
    }

    /// For the pointer only: Delete does the same from the keyboard.
    fn remove(&self, row: &Row, window: &mut Window, cx: &mut App) -> Stateful<Div> {
        let (actions, term) = (self.actions.clone(), row.label.clone());
        super::cross("remove", cx.theme().muted_foreground, window, cx).when(self.open, |this| {
            this.on_click(move |_, window, cx| {
                cx.stop_propagation();
                actions.remove_recent(&term, window, cx);
            })
        })
    }
}

/// The corners of the card, which stay round however small it is.
pub(super) fn corners(size: [f32; 2]) -> Pixels {
    px(RADIUS.min(size[0] / 2.).min(size[1] / 2.).max(0.))
}
