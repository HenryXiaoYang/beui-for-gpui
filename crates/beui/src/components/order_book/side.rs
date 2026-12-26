//! The levels of one side. All bars of a side are a few paths, and levels that are scrolled out of
//! view aren't built, so a deep book can change many times a second.

use super::{
    ActiveLevel, BookSide, DepthLevel, Model,
    parts::{SPRING, ink},
};
use crate::{
    interaction::focus_visible,
    prelude::*,
    shared::xy::{data_table, measured},
    vector::{Placement, SvgPath, SvgPathBuilder, drawing},
};
use gpui::{Bounds, Entity, FocusHandle, HoverListenerMode, Role, relative};
use std::{collections::HashMap, rc::Rc};

const ROW: f32 = 32.;
const RISE: f32 = 0.08;
const FADE: f32 = 0.2;

/// The levels of one side with the best price next to the other side: the asks end with it, the
/// bids start with it. Goes inside an [`OrderBook`](super::OrderBook).
#[derive(IntoElement)]
pub struct OrderBookSide {
    side: BookSide,
    style: StyleRefinement,
}

impl OrderBookSide {
    /// One of the two sides, which it reads from the [`OrderBook`](super::OrderBook) around it.
    /// Panics without one.
    pub fn new(side: BookSide) -> Self {
        Self {
            side,
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for OrderBookSide {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What is known of a level from one draw to the next.
struct Row {
    /// Not drawn before.
    fresh: bool,
    size: f64,
    changed: Option<f64>,
    focus: FocusHandle,
}

#[derive(Default)]
struct State {
    /// By the bits of the price.
    rows: HashMap<u64, Row>,
    /// The row under the pointer, and the price that was last reported for it.
    pointed: Option<(usize, u64)>,
    /// The level whose button has the focus, and its row.
    focused: Option<(u64, usize)>,
}

/// What the parts of a side draw from.
struct Rows {
    model: Rc<Model>,
    side: BookSide,
    /// From top to bottom.
    levels: Vec<DepthLevel>,
    state: Entity<State>,
}

impl Rows {
    /// How far the row is from the best price.
    fn depth(&self, row: usize) -> usize {
        match self.side {
            BookSide::Ask => self.levels.len() - 1 - row,
            BookSide::Bid => row,
        }
    }

    fn inspect(&self, price: Option<f64>, window: &mut Window, cx: &mut App) {
        let side = self.side;
        match price {
            Some(price) => {
                let level = ActiveLevel { side, price };
                self.model.set_active(Some(level), window, cx);
            }
            None => self.model.leave(side, window, cx),
        }
    }

    fn point(&self, row: Option<usize>, window: &mut Window, cx: &mut App) {
        let price = row.and_then(|row| Some(self.levels.get(row)?.price));
        let pointed = row.zip(price.map(f64::to_bits));
        let moved = self.state.update(cx, |state, cx| {
            let moved = state.pointed != pointed;
            if moved {
                state.pointed = pointed;
                cx.notify();
            }
            moved
        });
        if moved {
            self.inspect(price, window, cx);
        }
    }

    /// Takes in the new levels, and follows the focus and what is now under the pointer.
    fn update(self: &Rc<Self>, still: bool, window: &mut Window, cx: &mut App) {
        let now = motion::now(cx);
        let (point, focus) = self.state.update(cx, |state, cx| {
            let was = state.focused;
            let mut rows = std::mem::take(&mut state.rows);
            for level in &self.levels {
                let bits = level.price.to_bits();
                let known = rows.remove(&bits).map(|row| Row {
                    fresh: false,
                    ..row
                });
                let mut row = known.unwrap_or_else(|| Row {
                    fresh: true,
                    size: level.size,
                    changed: None,
                    focus: cx.focus_handle().tab_stop(true),
                });
                if row.size != level.size {
                    row.size = level.size;
                    row.changed = (!still).then_some(now);
                }
                state.rows.insert(bits, row);
            }
            // A level that leaves the book hands its focus to the one in its place.
            if let Some((bits, row)) = was
                && rows
                    .get(&bits)
                    .is_some_and(|row| row.focus.is_focused(window))
                && let Some(next) = self.levels.get(row).or(self.levels.last())
            {
                window.focus(&state.rows[&next.price.to_bits()].focus, cx);
            }
            let focused = |(row, level): (usize, &DepthLevel)| {
                let bits = level.price.to_bits();
                let focused = state.rows[&bits].focus.is_focused(window);
                focused.then_some((bits, row))
            };
            state.focused = self.levels.iter().enumerate().find_map(focused);
            let focus = (was.map(|was| was.0) != state.focused.map(|now| now.0))
                .then_some(state.focused.map(|now| f64::from_bits(now.0)));
            // As in a browser, a level that slides under a resting pointer is pointed at.
            let point = state.pointed.filter(|(row, bits)| {
                (self.levels.get(*row)).is_none_or(|level| level.price.to_bits() != *bits)
            });
            (point.map(|(row, _)| row), focus)
        });
        if point.is_none() && focus.is_none() {
            return;
        }
        let rows = self.clone();
        window.defer(cx, move |window, cx| {
            if let Some(price) = focus {
                rows.inspect(price, window, cx);
            }
            if let Some(row) = point {
                let row = Some(row).filter(|row| *row < rows.levels.len());
                rows.point(row, window, cx);
            }
        });
    }
}

impl RenderOnce for OrderBookSide {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let model = Model::of_part();
        let labels = &model.labels;
        let (id, name, none) = match self.side {
            BookSide::Ask => ("asks", &labels.asks_table, &labels.no_asks),
            BookSide::Bid => ("bids", &labels.bids_table, &labels.no_bids),
        };
        let mut levels = model.book.side(self.side).to_vec();
        if self.side == BookSide::Ask {
            levels.reverse();
        }
        let still = motion::reduced_motion(cx);
        let rows = Rc::new(Rows {
            side: self.side,
            levels,
            state: window.use_keyed_state(id, cx, |_, _| State::default()),
            model: model.clone(),
        });
        rows.update(still, window, cx);

        let count = rows.levels.len();
        let table = data_table(
            "table",
            name.clone(),
            [
                (&labels.price, &model.quote_symbol),
                (&labels.size, &model.base_symbol),
                (&labels.cumulative_total, &model.base_symbol),
            ]
            .map(|(name, symbol)| format!("{name} {symbol}").trim_end().to_string().into())
            .to_vec(),
            {
                let rows = rows.clone();
                move || {
                    let cells = |level: &DepthLevel| {
                        let [size, total] = [level.size, level.total].map(&*rows.model.format_size);
                        vec![(rows.model.format_price)(level.price), size, total]
                    };
                    rows.levels.iter().map(cells).collect()
                }
            },
        );
        let (moving, leaving) = (rows.clone(), rows.clone());
        let bounds = bounds_tracker(("bounds", self.side as usize), window, cx);
        let probe = bounds.probe();
        let mut root = div()
            .id(id)
            .relative()
            .w_full()
            .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
            .on_mouse_move(move |event, window, cx| {
                if let Some(at) = bounds.local(event.position, cx) {
                    let row = (f32::from(at.y).max(0.) / ROW) as usize;
                    let row = (count > 0).then(|| row.min(count - 1));
                    moving.point(row, window, cx);
                }
            })
            .on_hover(move |hovered, window, cx| {
                if !hovered {
                    leaving.point(None, window, cx);
                }
            })
            .child(probe)
            .child(table);
        root = if count == 0 {
            root.px_4()
                .py_6()
                .text_center()
                .text_color(theme.muted_foreground)
                .child(text(none.clone()).id("none"))
        } else {
            let build = move |bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App| {
                draw(&rows, bounds, still, window, cx)
            };
            root.child(measured("rows", build).h(px(ROW * count as f32)))
        };
        root.style().refine(&self.style);
        root
    }
}

fn draw(
    rows: &Rc<Rows>,
    bounds: Bounds<Pixels>,
    still: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = *cx.theme();
    let model = &rows.model;
    let now = motion::now(cx);
    let width = f32::from(bounds.size.width);
    let color = ink(rows.side, cx);
    let most = [BookSide::Bid, BookSide::Ask]
        .map(|side| model.book.total(side))
        .into_iter()
        .fold(0., f64::max);
    let seen = window.content_mask().bounds;
    let pointed = rows.state.read(cx).pointed.map(|(row, _)| row);

    let mut tints = Tints::default();
    let mut lines = Vec::new();
    for (index, level) in rows.levels.iter().enumerate() {
        let top = ROW * index as f32;
        let bits = level.price.to_bits();
        let (fresh, changed, focus) = {
            let row = &rows.state.read(cx).rows[&bits];
            let changed = row.changed.map(|at| (now - at) as f32);
            (row.fresh, changed, row.focus.clone())
        };
        let y = bounds.top() + px(top);
        let hidden = y > seen.bottom() || y + px(ROW) < seen.top();
        if hidden && !focus.is_focused(window) {
            continue;
        }
        let depth = rows.depth(index);
        let line = window.with_id(("level", bits), |window| {
            // The first ones come in one after the other. A level that is scrolled back into view
            // has been there all along.
            let delay = if fresh {
                depth.min(8) as f32 * 0.025
            } else {
                0.
            };
            let arrival = if still { 0. } else { delay };
            let opacity = if fresh { 0. } else { 1. };
            let fade = Transition::tween(0.18, Ease::OUT).delay(arrival);
            let opacity = animated_from("opacity", opacity, 1., fade, window, cx);

            // Without a total there is no share.
            let share = (level.total / most).max(0.) as f32;
            let (spring, from) = match (still, fresh) {
                (true, _) => (Transition::NONE, [share, 1.]),
                (_, true) => (SPRING.delay(delay), [share * 0.85, 0.]),
                (_, false) => (SPRING, [share, 1.]),
            };
            let shown = animated_from("bar", from[1], 1., spring, window, cx);
            let share = animated_from("share", from[0], share, spring, window, cx);
            let mut tint = |tint: f32, share: f32| tints.add(tint * opacity, share, top, width);
            tint(0.12 * shown, share);
            if let Some(changed) = changed.filter(|changed| *changed < 2. * (RISE + FADE)) {
                let (target, duration) = if changed < RISE {
                    (0.1, RISE)
                } else {
                    (0., FADE)
                };
                let flash = Transition::tween(duration, Ease::OUT);
                tint(animated_from("flash", 0., target, flash, window, cx), 1.);
            }
            let inside =
                (model.active).is_some_and(|(side, last)| side == rows.side && depth <= last);
            let target = match (inside, pointed == Some(index)) {
                (true, _) => 0.08,
                (_, true) => 0.05,
                _ => 0.,
            };
            tint(animated("range", target, Transition::CSS, window, cx), 1.);

            let price = (model.format_price)(level.price);
            let price = match &model.on_level_select {
                None => text(price).tabular().nowrap().into_any_element(),
                Some(select) => {
                    let ringed = focus_visible("ring", &focus, window, cx);
                    let (select, level, side) = (select.clone(), *level, rows.side);
                    div()
                        .id(("price", bits))
                        .role(Role::Button)
                        .aria_label(price.clone())
                        .track_focus(&focus)
                        .relative()
                        .flex_none()
                        .rounded(px(4.))
                        .hover(|style| style.underline())
                        .on_click(move |_, window, cx| select(&level, side, window, cx))
                        .when(ringed, |this| {
                            this.child(box_shadow(px(4.), [ring(2., theme.ring)]))
                        })
                        .child(text(price).tabular().nowrap())
                        .into_any_element()
                }
            };
            let [size, total] = [level.size, level.total].map(&*model.format_size);
            let cell = || div().w(relative(1. / 3.)).px_4();
            let number = |value: SharedString, color: Hsla| {
                let value = text(value).tabular().nowrap();
                cell().text_right().text_color(color).child(value)
            };
            div()
                .absolute()
                .top(px(top))
                .w_full()
                .h(px(ROW))
                .flex()
                .items_center()
                .opacity(opacity)
                .child(cell().flex().text_color(color).child(price))
                .child(number(size, theme.foreground))
                .child(number(total, theme.muted_foreground))
        });
        lines.push(line);
    }
    let bars = drawing(move |bounds, window, _| {
        let at = Placement::at(bounds.origin, 1.);
        for (tint, path) in tints.0 {
            path.build().fill(at, color.opacity(tint), window);
        }
    });
    div()
        .relative()
        .size_full()
        .child(bars.cover())
        .children(lines)
        .into_any_element()
}

/// One path for all bars that are equally strong.
#[derive(Default)]
struct Tints(Vec<(f32, SvgPathBuilder)>);

impl Tints {
    /// Tints `share` of a row from the right. The bar's left corners are squeezed with it.
    fn add(&mut self, tint: f32, share: f32, top: f32, width: f32) {
        if tint <= 0. || share <= 0. {
            return;
        }
        let at = match self.0.iter().position(|(known, _)| *known == tint) {
            Some(at) => at,
            None => {
                self.0.push((tint, SvgPath::builder()));
                self.0.len() - 1
            }
        };
        const RADIUS: f32 = 4.;
        let (top, bottom, right) = (top + 1., top + ROW - 1., width - RADIUS);
        let left = right - (width - 2. * RADIUS) * share;
        let squeezed = RADIUS * share.min(1.);
        let path = std::mem::take(&mut self.0[at].1);
        self.0[at].1 = path
            .move_to(left + squeezed, top)
            .line_to(right - RADIUS, top)
            .arc_to(RADIUS, RADIUS, false, true, [right, top + RADIUS])
            .line_to(right, bottom - RADIUS)
            .arc_to(RADIUS, RADIUS, false, true, [right - RADIUS, bottom])
            .line_to(left + squeezed, bottom)
            .arc_to(squeezed, RADIUS, false, true, [left, bottom - RADIUS])
            .line_to(left, top + RADIUS)
            .arc_to(squeezed, RADIUS, false, true, [left + squeezed, top])
            .close();
    }
}
