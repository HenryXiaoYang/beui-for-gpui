//! The rows of the list, of which only those near view are drawn.

use super::{
    glide::Glide,
    options::{Key, Line, ListItem, Shown},
    panel::Look,
    state::State,
};
use crate::{aria::announcement, prelude::*, shared::menu::item_row};
use gpui::{Bounds, Entity, Point, ScrollHandle, accesskit::Live, fill};
use std::{cell::RefCell, collections::HashMap, ops::Range, rc::Rc};

pub(super) const MAX_HEIGHT: f32 = 256.;
const PADDING: f32 = 8.;
/// Shorter lists are drawn whole.
const LONG: usize = 100;
/// How far past its edges a long list draws rows.
const OVERSCAN: f32 = 200.;

/// Where things are in the list, as last drawn.
#[derive(Default)]
pub(super) struct Scroll {
    handle: ScrollHandle,
    layout: Rc<RefCell<Layout>>,
    /// The active option that was last scrolled into view.
    revealed: Option<SharedString>,
    /// The lines in view and their tops.
    seen: Vec<(Key, f32)>,
}

#[derive(Default)]
struct Layout {
    heights: HashMap<Key, f32>,
    /// The height of the option measured last, which is a guess for the others.
    item: Option<f32>,
    active: Option<Bounds<Pixels>>,
    /// The corner of the panel at the field, which stays when the panel grows.
    corner: Point<Pixels>,
    /// How far the list has scrolled by itself, which the highlight glides over. Scrolling by the
    /// user takes it along.
    jumped: f32,
    /// Nothing was measured yet, so the highlight isn't where it belongs.
    fresh: bool,
    highlight: Glide<SharedString>,
}

impl Scroll {
    /// Says where the panel's corner at the field is, before the list is painted.
    pub(super) fn pin(&self, corner: Point<Pixels>) {
        self.layout.borrow_mut().corner = corner;
    }

    pub(super) fn closed(&mut self) {
        self.revealed = None;
    }
}

impl Layout {
    /// The top of every line and the end of the last one.
    fn tops(&mut self, lines: &[(Key, Line)]) -> Vec<f32> {
        // Options that are gone don't pile up.
        if self.heights.len() > 2 * lines.len() + 10 * LONG {
            self.heights.clear();
        }
        self.fresh = self.heights.is_empty();
        let mut at = PADDING;
        let mut tops = Vec::with_capacity(lines.len() + 1);
        for (key, line) in lines {
            tops.push(at);
            at += self.heights.get(key).copied().unwrap_or(match line {
                Line::Item(_) => self.item.unwrap_or(32.),
                Line::Label(_) => 28.5,
                Line::Separator(_) => 9.,
                Line::Pad => 2.,
                Line::Empty(_) => 84.,
            });
        }
        tops.push(at);
        tops
    }
}

/// Where a list scrolled to `top` goes when its lines change: the first of those that were `seen`
/// and are still there stays in place. Browsers call it scroll anchoring.
fn anchored(seen: &[(Key, f32)], lines: &[(Key, Line)], tops: &[f32], top: f32) -> f32 {
    if top == 0. {
        return top;
    }
    let moved = seen.iter().find_map(|(key, was)| {
        let at = lines.iter().position(|(line, _)| line == key)?;
        Some(tops[at] - was)
    });
    top + moved.unwrap_or(0.)
}

/// Where a list of this `height`, scrolled to `top`, goes to show the whole of `row`.
fn reveal(row: Range<f32>, top: f32, height: f32) -> f32 {
    if row.start < top {
        row.start
    } else {
        top.max(row.end - height)
    }
}

/// The lines to draw of a list with these `tops`.
fn in_view(tops: &[f32], top: f32, height: f32) -> Range<usize> {
    let lines = tops.len() - 1;
    if lines <= LONG {
        return 0..lines;
    }
    let first = tops[1..].partition_point(|end| *end < top - OVERSCAN);
    let last = tops[..lines].partition_point(|start| *start < top + height + OVERSCAN);
    first..last.max(first)
}

pub(super) struct List {
    pub state: Entity<State>,
    pub shown: Shown,
    pub look: Look,
    pub open: bool,
    pub label: SharedString,
    pub max_height: f32,
}

impl List {
    pub(super) fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let Self {
            state,
            shown,
            look,
            open,
            label,
            max_height,
        } = self;
        let theme = *cx.theme();
        let (active, values) = state.update(cx, |state, _| {
            state.enable(shown.enabled);
            let active = state.active().map(|at| state.enabled[at].0.clone());
            (active, state.values.clone())
        });
        let at = shown
            .lines
            .iter()
            .position(|(key, _)| matches!(key, Key::Item(value) if Some(value) == active.as_ref()));
        let layout = state.read(cx).scroll.layout.clone();
        let tops = layout.borrow_mut().tops(&shown.lines);
        let total = tops[shown.lines.len()] + PADDING;
        let height = total.min(max_height);
        let top = state.update(cx, |state, _| {
            let scroll = &mut state.scroll;
            let top = -f32::from(scroll.handle.offset().y);
            let to = anchored(&scroll.seen, &shown.lines, &tops, top);
            let mut to = to.min(total - height).max(0.);
            if open
                && scroll.revealed != active
                && let Some(at) = at
            {
                to = reveal(tops[at]..tops[at + 1], to, height);
                // Until it is measured, its place is a guess.
                if layout.borrow().heights.contains_key(&shown.lines[at].0) {
                    scroll.revealed.clone_from(&active);
                }
            }
            if to != top {
                layout.borrow_mut().jumped += to - top;
                scroll.handle.set_offset(point(px(0.), px(-to)));
            }
            let first = tops[1..].partition_point(|end| *end <= to);
            scroll.seen = std::iter::zip(&shown.lines, &tops)
                .skip(first)
                .take_while(|(_, start)| **start < to + height)
                .filter(|((_, line), _)| !matches!(line, Line::Pad))
                .map(|((key, _), start)| (key.clone(), *start))
                .collect();
            to
        });

        let spoken = match at.map(|at| &shown.lines[at].1) {
            Some(Line::Item(item)) => item.text().clone(),
            _ => SharedString::default(),
        };
        let options = shown.lines.iter();
        let options = options.filter(|(key, _)| matches!(key, Key::Item(_)));
        let options: HashMap<_, _> = options.map(|(key, _)| key.clone()).zip(1..).collect();
        let active = active.zip(at.map(|at| tops[at]..tops[at + 1]));
        let is_active = |value: &SharedString| active.as_ref().is_some_and(|(at, _)| at == value);
        let view = in_view(&tops, top, height);
        let last = shown.lines.len();
        let space = |lines: Range<usize>| {
            let height = tops[lines.end] - tops[lines.start];
            (height > 0.).then(|| div().flex_none().h(px(height)))
        };
        let (before, after) = (space(0..view.start), space(view.end..last));
        let rows = shown
            .lines
            .into_iter()
            .skip(view.start)
            .take(view.len())
            .map(|(key, line)| {
                let content = match line {
                    Line::Item(item) => {
                        let row = Row {
                            state: &state,
                            place: (options[&key], options.len()),
                            active: is_active(&item.value),
                            selected: values.contains(&item.value),
                            open,
                            look,
                        };
                        row.render(item, &layout, window, cx)
                    }
                    Line::Label(label) => {
                        let mut element = div()
                            .w_full()
                            .px_3()
                            .py_1p5()
                            .type_ratio(11.)
                            .medium()
                            .text_color(theme.muted_foreground)
                            .child(
                                text(label.text.to_uppercase())
                                    .tracking(0.12)
                                    .id(format!("{key:?}")),
                            );
                        element.style().refine(&label.style);
                        element.into_any_element()
                    }
                    Line::Separator(separator) => {
                        let mut element = div().mx(px(-4.)).my_1().h_px().bg(theme.border);
                        element.style().refine(&separator.0);
                        element.into_any_element()
                    }
                    Line::Pad => div().h(px(2.)).into_any_element(),
                    Line::Empty(message) => div()
                        .id("empty")
                        .announce(message.clone(), Live::Polite)
                        .px_3()
                        .py_8()
                        .text_center()
                        .type_sm()
                        .text_color(theme.muted_foreground)
                        .child(text(message))
                        .into_any_element(),
                };
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .w_full()
                    .child(content)
                    .child(measure(key, layout.clone()))
            })
            .collect::<Vec<_>>();
        let (handle, multiple) = {
            let state = state.read(cx);
            (state.scroll.handle.clone(), state.rules.multiple)
        };
        let list = div()
            .id("list")
            .role(gpui::Role::ListBox)
            .aria_label(label)
            .when(multiple, |this| {
                this.aria(|node| node.set_multiselectable())
            })
            .w_full()
            .max_h(px(max_height))
            .overflow_y_scroll()
            .track_scroll(&handle)
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .p(px(PADDING))
                    .child(highlight(
                        active.clone(),
                        handle.clone(),
                        layout,
                        look.highlight,
                    ))
                    .children(before)
                    .children(rows)
                    .children(after),
            );
        div().child(list).child(announcement("active", spoken))
    }
}

/// Reports the height of the line it is in.
fn measure(key: Key, layout: Rc<RefCell<Layout>>) -> impl IntoElement {
    gpui::canvas(
        move |bounds, window, _| {
            let height = f32::from(bounds.size.height);
            let mut layout = layout.borrow_mut();
            if matches!(key, Key::Item(_)) {
                layout.item = Some(height);
            }
            if layout.heights.get(&key) != Some(&height) {
                layout.heights.insert(key, height);
                window.request_animation_frame();
            }
        },
        |_, _, _, _| {},
    )
    .cover()
}

/// One highlight for the whole list, behind the text of every row it glides over. `active` is the
/// option it belongs to and its top and end.
fn highlight(
    active: Option<(SharedString, Range<f32>)>,
    scroll: ScrollHandle,
    layout: Rc<RefCell<Layout>>,
    color: Hsla,
) -> impl IntoElement {
    gpui::canvas(
        |_, _, _| {},
        move |content, _, window, cx| {
            let mut layout = layout.borrow_mut();
            let drawn = layout.active.take();
            let Some((active, place)) = active else {
                return;
            };
            let row = drawn.unwrap_or_else(|| {
                Bounds::new(
                    content.origin + point(px(PADDING), px(place.start)),
                    size(
                        content.size.width - px(2. * PADDING),
                        px(place.end - place.start),
                    ),
                )
            });
            let corner = layout.corner;
            let place =
                |at: Point<Pixels>| [at.x, at.y, row.size.width, row.size.height].map(f32::from);
            // Where the row would be if the user hadn't scrolled.
            let still = row.origin - content.origin + scroll.bounds().origin
                - corner
                - point(px(0.), px(layout.jumped));
            let at = place(row.origin - corner);
            let [x, y, width, height] =
                layout
                    .highlight
                    .follow(active, place(still), at, window, cx);
            let bounds = Bounds::new(corner + point(px(x), px(y)), size(px(width), px(height)));
            window.paint_quad(fill(bounds, color).corner_radii(px(8.)));
            if layout.fresh {
                layout.highlight = Glide::default();
            }
        },
    )
    .cover()
}

struct Row<'a> {
    state: &'a Entity<State>,
    /// Which option it is, from one, and of how many.
    place: (usize, usize),
    active: bool,
    selected: bool,
    open: bool,
    look: Look,
}

impl Row<'_> {
    fn render(
        self,
        item: ListItem,
        layout: &Rc<RefCell<Layout>>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let id = ElementId::from(item.value.clone());
        window.with_id(id.clone(), |window| {
            let lit = self.active || (self.look.lights_selected && self.selected);
            let color = if lit {
                theme.foreground
            } else {
                theme.muted_foreground
            };
            let color = animated("color", color, Transition::CSS, window, cx);
            let check = if motion::reduced_motion(cx) {
                Transition::NONE
            } else {
                Transition::tween(0.14, Ease::OUT)
            };
            let target = if self.selected { 1. } else { 0. };
            let check = animated("check", target, check, window, cx);
            let label = item.text().clone();
            let content = match item.content {
                Some(content) => content(window, cx),
                None => text(label.clone()).into_any_element(),
            };
            let mut row = item_row(id)
                .gap_2()
                .text_color(color)
                .role(gpui::Role::ListBoxOption)
                .aria_label(label)
                .aria_selected(self.selected)
                .aria_position_in_set(self.place.0)
                .aria_size_of_set(self.place.1)
                .when(item.disabled, |this| {
                    this.opacity(0.45).aria(|node| node.set_disabled())
                })
                .when(self.active, |this| {
                    let layout = layout.clone();
                    this.aria_active_descendant().child(
                        gpui::canvas(
                            move |bounds, _, _| layout.borrow_mut().active = Some(bounds),
                            |_, _, _, _| {},
                        )
                        .cover(),
                    )
                })
                .child(div().flex_1().min_w_0().child(content))
                .child(
                    div()
                        .flex()
                        .flex_none()
                        .size_5()
                        .items_center()
                        .justify_center()
                        .text_color(theme.foreground)
                        .when(check > 0., |this| {
                            let scale = crate::Transform::new().scale(0.82 + 0.18 * check);
                            let icon = effect(lucide::CHECK.size_4());
                            this.child(icon.opacity(check).transform(scale))
                        }),
                );
            if self.open && !item.disabled {
                let (pointed, picked) = (self.state.downgrade(), self.state.downgrade());
                let (value, on_select) = (item.value, item.on_select);
                let hovered = value.clone();
                row = row
                    .on_mouse_move(move |_, _, cx| {
                        pointed
                            .update(cx, |state, cx| state.point_at(&hovered, cx))
                            .ok();
                    })
                    .on_click(move |_, window, cx| {
                        let (value, on_select) = (value.clone(), on_select.clone());
                        picked
                            .update(cx, |state, cx| state.pick(value, on_select, window, cx))
                            .ok();
                    });
            }
            if let Some(style) = &item.style {
                row.style().refine(style);
            }
            row.into_any_element()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reveals_a_row_by_the_shortest_way() {
        assert_eq!(reveal(40. ..72., 0., 100.), 0.);
        assert_eq!(reveal(90. ..122., 0., 100.), 22.);
        assert_eq!(reveal(40. ..72., 60., 100.), 40.);
        assert_eq!(reveal(10. ..200., 0., 100.), 100., "taller than the list");
    }

    #[test]
    fn what_is_in_view_stays_when_others_go() {
        let lines = |values: &[&'static str]| {
            let line = |value: &&'static str| {
                (
                    Key::Item((*value).into()),
                    Line::Item(ListItem::new(*value)),
                )
            };
            values.iter().map(line).collect::<Vec<_>>()
        };
        let seen = [("c", 72.), ("d", 104.)].map(|(value, top)| (Key::Item(value.into()), top));
        let tops = [8., 40., 72., 104.];
        let all = |values: &[&'static str], top| anchored(&seen, &lines(values), &tops, top);
        assert_eq!(all(&["a", "c", "d"], 80.), 48.);
        assert_eq!(all(&["a", "d"], 80.), 16., "the next one that is left");
        assert_eq!(all(&["a", "b"], 80.), 80.);
        assert_eq!(all(&["c"], 0.), 0., "at the top it stays there");
    }

    #[test]
    fn a_long_list_draws_what_is_near_view() {
        let tops = |lines: usize| (0..=lines).map(|n| 8. + 32. * n as f32).collect::<Vec<_>>();
        assert_eq!(in_view(&tops(100), 0., 256.), 0..100);
        assert_eq!(in_view(&tops(5000), 0., 256.), 0..14);
        let middle = in_view(&tops(5000), 32_008., 256.);
        assert_eq!(middle, 993..1015);
        assert_eq!(in_view(&tops(5000), 159_760., 256.).end, 5000);
    }
}
