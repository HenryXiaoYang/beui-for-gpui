//! The list of commands: where its rows are, and how they look.

use super::{Choose, CommandItem, CommandPalette, handle, key, state::Palette};
use crate::{interaction::focus_visible, prelude::*};
use gpui::{Div, Entity, FocusHandle};
use std::{
    collections::{HashMap, HashSet},
    ops::Range,
    rc::Rc,
};

const HIGHLIGHT: Transition = Transition::tween(0.15, Ease::OUT);
pub(super) const LIST_PAD: f32 = 8.;
pub(super) const GROUP_LABEL: f32 = 26.;
const GROUP_GAP: f32 = 8.;
pub(super) const ROW: f32 = 36.;
/// Room for the empty state when nothing matches a short list.
pub(super) const LIST_MIN: f32 = 160.;
pub(super) const LIST_MAX: f32 = 352.;
/// How far past its edges the list draws rows.
const OVERSCAN: f32 = 6. * ROW;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Entry {
    /// The heading of a group, by its place among them.
    Label(usize),
    /// A row, by its place among the rows.
    Row(usize),
}

/// The list as headings and rows with their tops, and its whole height.
pub(super) fn arrange(groups: &[Group]) -> (Vec<(Entry, Range<f32>)>, f32) {
    let mut entries = Vec::new();
    let (mut at, mut row) = (LIST_PAD, 0);
    let mut push = |entry, size: f32| {
        entries.push((entry, at..at + size));
        at += size;
    };
    for (nth, (_, items)) in groups.iter().enumerate() {
        let gap = if nth > 0 { GROUP_GAP } else { 0. };
        push(Entry::Label(nth), GROUP_LABEL + gap);
        for _ in items {
            push(Entry::Row(row), ROW);
            row += 1;
        }
    }
    (entries, at + LIST_PAD)
}

/// How tall the list is while nothing is filtered, which it stays while something is.
pub(super) fn full_height(groups: usize, items: usize) -> f32 {
    let gaps = groups.saturating_sub(1) as f32 * GROUP_GAP;
    let content = 2. * LIST_PAD + groups as f32 * GROUP_LABEL + gaps + items as f32 * ROW;
    content.clamp(LIST_MIN, LIST_MAX)
}

/// Where a list of `total` height, scrolled to `top`, goes to show `row` whole. The first row brings
/// its heading along.
pub(super) fn reveal(row: &Range<f32>, first: bool, top: f32, height: f32, total: f32) -> f32 {
    let to = if first {
        0.
    } else if row.end >= total - LIST_PAD {
        total
    } else if row.end >= top + height {
        row.end - height
    } else {
        top.min(row.start)
    };
    to.min(total - height).max(0.)
}

/// The same for a row that takes focus, which a browser centres if none of it was in view.
pub(super) fn reveal_focused(row: &Range<f32>, top: f32, height: f32, total: f32) -> f32 {
    let to = if row.end <= top || row.start >= top + height {
        (row.start + row.end - height) / 2.
    } else {
        top.max(row.end - height).min(row.start)
    };
    to.min(total - height).max(0.)
}

type Group = (SharedString, Vec<usize>);

/// The rows in the order they are shown. It is kept between renders, since it takes a while with
/// thousands of commands.
pub(super) struct Listing {
    of: Source,
    groups: Vec<Group>,
    entries: Vec<(Entry, Range<f32>)>,
    /// How high all of it is.
    total: f32,
    /// How high the list is, which filtering doesn't change.
    pub height: f32,
    pub has_recent: bool,
    /// The place of each row's item among the items, and its id.
    pub order: Vec<usize>,
    pub ids: Rc<[SharedString]>,
}

/// What a [`Listing`] is made from, besides the items.
#[derive(PartialEq)]
struct Source {
    revision: usize,
    recents: Vec<SharedString>,
    limit: usize,
    /// Of the recent commands and of those without a group.
    headings: [SharedString; 2],
}

impl CommandPalette {
    pub(super) fn listing(&self, state: &mut Palette, query: &str) -> Rc<Listing> {
        let items = self.items.iter().map(CommandItem::searchable);
        let found = state.index.search(items, query).to_vec();
        let of = Source {
            revision: state.index.revision,
            recents: if self.recent {
                state.recents.clone()
            } else {
                Vec::new()
            },
            limit: self.recent_limit,
            headings: [self.labels.recent.clone(), self.labels.results.clone()],
        };
        if let Some(listing) = state.listing.as_ref().filter(|listing| listing.of == of) {
            return listing.clone();
        }
        let listing = Rc::new(self.arrange(of, found, query));
        state.listing = Some(listing.clone());
        listing
    }

    fn arrange(&self, of: Source, found: Vec<usize>, query: &str) -> Listing {
        let known = |id: &SharedString| self.items.iter().position(|item| item.id == *id);
        let recent: Vec<usize> = of.recents.iter().filter_map(known).take(of.limit).collect();
        let has_recent = !recent.is_empty();
        let headings: HashSet<_> = self.items.iter().map(|item| &item.group).collect();
        let height = full_height(headings.len() + usize::from(has_recent), self.items.len());

        let mut groups: Vec<Group> = Vec::new();
        // Recent commands show only while the search is empty, and are listed once.
        if has_recent && query.trim().is_empty() {
            groups.push((of.headings[0].clone(), recent));
        }
        let listed: HashSet<usize> = groups
            .iter()
            .flat_map(|(_, items)| items)
            .copied()
            .collect();
        let mut places = HashMap::new();
        for nth in found.into_iter().filter(|nth| !listed.contains(nth)) {
            let name = self.items[nth].group.as_ref().unwrap_or(&of.headings[1]);
            let place = *places.entry(name).or_insert_with(|| {
                groups.push((name.clone(), Vec::new()));
                groups.len() - 1
            });
            groups[place].1.push(nth);
        }
        let order: Vec<usize> = groups
            .iter()
            .flat_map(|(_, items)| items)
            .copied()
            .collect();
        let (entries, total) = arrange(&groups);
        Listing {
            ids: order
                .iter()
                .map(|&nth| self.items[nth].id.clone())
                .collect(),
            of,
            groups,
            entries,
            total,
            height,
            has_recent,
            order,
        }
    }
}

/// What the rows are drawn from.
pub(super) struct List<'a> {
    pub listing: &'a Listing,
    pub active: usize,
    pub height: f32,
    pub query: &'a str,
    pub select: &'a Choose,
}

pub(super) fn empty(message: SharedString, theme: &crate::Theme) -> Div {
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_3()
        .type_sm()
        .text_color(theme.muted_foreground)
        .child(
            div()
                .flex()
                .flex_none()
                .size_10()
                .items_center()
                .justify_center()
                .rounded_full()
                .border_1()
                .border_color(theme.border)
                .child(lucide::SEARCH.size_4()),
        )
        .child(text(message))
}

impl CommandPalette {
    pub(super) fn list(
        &mut self,
        list: List,
        open: bool,
        state: &Entity<Palette>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let List {
            listing,
            active,
            height,
            query,
            select,
        } = list;
        let Listing {
            groups,
            entries,
            total,
            order: rows,
            ..
        } = listing;
        let total = *total;
        let place = entries
            .iter()
            .find(|(entry, _)| *entry == Entry::Row(active))
            .map_or(0. ..0., |(_, place)| place.clone());
        let top = state.update(cx, |state, _| {
            let top = -f32::from(state.scroll.offset().y);
            let shown = Some((active, place.start, rows.len(), query.to_string()));
            if !open || state.shown == shown {
                return top;
            }
            state.shown = shown;
            let to = reveal(&place, active == 0, top, height, total);
            state.scroll.set_offset(point(px(0.), px(-to)));
            to
        });
        let glide = if motion::reduced_motion(cx) {
            Transition::NONE
        } else {
            HIGHLIGHT
        };
        let highlight = animated("highlight", place.start, glide, window, cx);
        let has_icons = self.items.iter().any(|item| item.icon.is_some());

        let first = entries.partition_point(|(_, place)| place.end <= top - OVERSCAN);
        let last = entries.partition_point(|(_, place)| place.start < top + height + OVERSCAN);
        let mut focused = None;
        let mut content = div().relative().w_full().h(px(total));
        for (entry, place) in &entries[first..last.max(first)] {
            let at = div()
                .absolute()
                .left_0()
                .top(px(place.start))
                .w_full()
                .h(px(place.end - place.start))
                .flex()
                .px_3();
            let nth = match *entry {
                Entry::Row(nth) => nth,
                Entry::Label(nth) => {
                    content = content.child(
                        at.items_end()
                            .pb_1()
                            .type_xs()
                            .medium()
                            .text_color(theme.muted_foreground)
                            .child(text(groups[nth].0.clone()).nowrap().id(("group", nth))),
                    );
                    continue;
                }
            };
            let item = &mut self.items[rows[nth]];
            let is_active = nth == active;
            let color = if is_active {
                theme.foreground
            } else {
                theme.muted_foreground
            };
            let row_id = ElementId::from(item.id.clone());
            let row = window.with_id(row_id.clone(), |window| {
                let color = animated("color", color, Transition::CSS, window, cx);
                let focus = handle("focus", window, cx);
                if focus.is_focused(window) {
                    focused = Some((item.id.clone(), place.clone()));
                }
                let ring = focus_ring(&focus, color, window, cx);
                at.id(row_id)
                    .track_focus(&focus.tab_stop(open))
                    .items_center()
                    .gap_3()
                    .rounded_lg()
                    .type_sm()
                    .text_color(color)
                    .role(gpui::Role::ListBoxOption)
                    .aria_label(item.label.clone())
                    .aria_selected(is_active)
                    .aria_position_in_set(nth + 1)
                    .aria_size_of_set(rows.len())
                    .when(is_active, |this| {
                        this.aria_active_descendant().child(
                            div()
                                .absolute()
                                .left_0()
                                .right_0()
                                .h_full()
                                .top(px(highlight - place.start))
                                .rounded_lg()
                                .bg(alpha(theme.foreground, 0.06)),
                        )
                    })
                    .children(ring)
                    .map(|this| match item.icon {
                        Some(icon) => this.child(icon.size_4()),
                        None if has_icons => this.child(div().flex_none().size_4()),
                        None => this,
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .child(text(item.label.clone()).truncate()),
                    )
                    .children(
                        item.badge
                            .take()
                            .map(|badge| div().flex_none().child(badge)),
                    )
                    .children(
                        item.hint
                            .clone()
                            .map(|hint| key(hint, 20. / 14., &theme).bg(theme.background)),
                    )
            });
            let row = row.when(open, |this| {
                let (state, select) = (state.downgrade(), select.clone());
                let cursor = (item.id.clone(), query.to_string());
                this.on_hover(move |hovered, _, cx| {
                    if *hovered {
                        state
                            .update(cx, |state, cx| {
                                state.cursor = Some(cursor.clone());
                                cx.notify();
                            })
                            .ok();
                    }
                })
                .on_click(move |_, window, cx| select(nth, window, cx))
            });
            content = content.child(row);
        }
        state.update(cx, |state, _| {
            let id = focused.as_ref().map(|(id, _)| id.clone());
            if state.focused != id {
                state.focused = id;
                if let Some((_, place)) = focused {
                    let to = reveal_focused(&place, top, height, total);
                    state.scroll.set_offset(point(px(0.), px(-to)));
                }
            }
        });
        content.into_any_element()
    }
}

/// The browser's own focus ring, for a row that Tab has reached, as beUI gives it none.
fn focus_ring(focus: &FocusHandle, color: Hsla, window: &mut Window, cx: &mut App) -> Option<Div> {
    let ringed = focus_visible("ringed", focus, window, cx);
    // `transition-colors` covers the outline, whose color starts as the text's.
    let ring = if ringed { rgb(0x005fcc).into() } else { color };
    let ring = animated("ring", ring, Transition::CSS, window, cx);
    let line = |outset: f32| div().absolute().inset(px(-outset)).rounded(px(8. + outset));
    ringed.then(|| {
        div()
            .cover()
            .child(line(2.).border_1().border_color(gpui::white()))
            .child(line(1.).border_2().border_color(ring))
    })
}
