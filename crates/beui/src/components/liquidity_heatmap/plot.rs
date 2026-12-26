//! The cells, the line and the axes. The cells are painted straight onto one canvas, and only those
//! in view, so a large map can change many times a second.

use super::{
    Model,
    grid::{Grid, Layout, step},
    model::Key,
};
use crate::{
    number::NumberTicker,
    prelude::*,
    shared::xy::{data_table, fill, measured, on_focus_change, placed, scroll_to},
    tooltip::Tooltip,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{
    Bounds, Entity, FocusHandle, HoverListenerMode, LineJoin, MouseButton, Role, ScrollHandle,
};
use std::{rc::Rc, time::Duration};

/// Space on the right for the prices.
const AXIS: f32 = 72.;

/// The cells with their prices and times. It scrolls sideways where there is too little room. Goes
/// inside a [`LiquidityHeatmap`](super::LiquidityHeatmap).
#[derive(IntoElement)]
pub struct LiquidityHeatmapPlot {
    style: StyleRefinement,
}

impl LiquidityHeatmapPlot {
    /// Reads the snapshots from the [`LiquidityHeatmap`](super::LiquidityHeatmap) around it, and
    /// panics without one.
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for LiquidityHeatmapPlot {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

struct State {
    model: Rc<Model>,
    grid: Grid,
    /// The cell with the outline and the tooltip.
    active: Option<Key>,
    /// The cell that the keyboard goes on from.
    cursor: Option<Key>,
    focus: FocusHandle,
    scroll: ScrollHandle,
    focused: bool,
    /// Whether the focus ring shows. Every cell counts as an element of its own here: a press on
    /// another one hides the ring.
    ringed: bool,
    /// Whether the pointer is over the plot, and the cell it was last over.
    pointed: Option<Option<Key>>,
}

impl State {
    fn active(&self) -> Option<[usize; 2]> {
        self.model.data.find(self.active.as_ref()?)
    }

    /// Where the keyboard is, at first in the corner.
    fn cursor(&self) -> [usize; 2] {
        let known = self.cursor.as_ref();
        (known.and_then(|key| self.model.data.find(key))).unwrap_or_default()
    }

    /// Takes the new data in, and what has happened to the focus.
    fn update(&mut self, model: &Rc<Model>, window: &Window, cx: &App) {
        let focused = self.focus.is_focused(window);
        let still = motion::reduced_motion(cx);
        let data = &model.data;
        self.model = model.clone();
        self.grid
            .update(data, model.ceiling, still, motion::now(cx));
        // A cell that has gone doesn't come back to life.
        for key in [&mut self.active, &mut self.cursor] {
            key.take_if(|key| data.find(key).is_none());
        }
        if self.focused != focused {
            self.focused = focused;
            self.active = focused.then(|| data.key(self.cursor()));
        }
        self.ringed = focused && (self.ringed || window.last_input_was_keyboard());
    }

    /// Follows the pointer. Cells that slide under a resting one count, as in a browser.
    fn point(&mut self, cell: Option<[usize; 2]>) -> bool {
        let key = cell.map(|cell| self.model.data.key(cell));
        let moved = self.pointed.as_ref() != Some(&key);
        if moved {
            self.active = key.clone();
            self.pointed = Some(key);
        }
        moved
    }
}

impl RenderOnce for LiquidityHeatmapPlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let model = Model::of_part();
        let data = &model.data;
        if data.is_empty() {
            let mut root = div()
                .py_16()
                .text_center()
                .type_sm()
                .text_color(theme.muted_foreground)
                .child(text(model.labels.empty.clone()).id("empty"));
            root.style().refine(&self.style);
            return root.into_any_element();
        }
        let state = window.use_keyed_state("plot-state", cx, |_, cx| State {
            model: model.clone(),
            grid: Grid::default(),
            active: None,
            cursor: None,
            focus: cx.focus_handle().tab_stop(true),
            scroll: ScrollHandle::new(),
            focused: false,
            ringed: false,
            pointed: None,
        });
        state.update(cx, |state, cx| state.update(&model, window, cx));

        let (columns, rows) = (data.columns.len(), data.prices.len());
        let table = data_table("table", model.labels.table.clone(), Vec::new(), {
            let model = model.clone();
            move || {
                let cells = (0..rows).flat_map(|row| (0..columns).map(move |col| [row, col]));
                cells.map(|cell| vec![model.describe(cell)]).collect()
            }
        });
        let plot = {
            let (model, state) = (model.clone(), state.clone());
            measured("cells", move |bounds, window, cx| {
                plot(&model, &state, bounds, window, cx)
            })
            .h(px(Layout::height(rows)))
        };
        let every = columns.div_ceil(5).max(1);
        let times = (data.columns.iter().enumerate())
            .filter(|(index, _)| index % every == 0 || index + 1 == columns)
            .map(|(_, column)| text(column.label.clone()).nowrap());
        let mut scroller = div()
            .id("scroll")
            .w_full()
            .overflow_x_scroll()
            .track_scroll(&state.read(cx).scroll);
        scroller.style().restrict_scroll_to_axis = Some(true);
        scroller.style().refine(&self.style);
        scroller
            .child(
                div()
                    .relative()
                    .min_w(px((columns as f32 * 24.).max(480.)))
                    .pr(px(AXIS))
                    .child(table)
                    .child(plot)
                    .child(
                        div()
                            .mt_3()
                            .flex()
                            .justify_between()
                            .mono()
                            .type_ratio(11.)
                            .text_color(theme.muted_foreground)
                            .children(times),
                    ),
            )
            .into_any_element()
    }
}

fn plot(
    model: &Rc<Model>,
    state: &Entity<State>,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = *cx.theme();
    let data = &model.data;
    let layout = Layout {
        rows: data.prices.len(),
        columns: data.columns.len(),
        width: bounds.size.width.into(),
    };
    let hit = move |at: gpui::Point<Pixels>| {
        let at = (at - bounds.origin).map(f32::from);
        layout.hit([at.x, at.y])
    };
    let now = motion::now(cx);
    let pointer = window.mouse_position();
    let (moving, active, cursor, focus) = state.update(cx, |state, _| {
        if state.pointed.is_some() {
            state.point(hit(pointer));
        }
        let moving = state.grid.moving(now);
        (moving, state.active(), state.cursor(), state.focus.clone())
    });
    if moving {
        window.request_animation_frame();
    }

    let cell_size = size(px(layout.cell_width()), px(Layout::CELL));
    let cell_bounds = move |cell: [usize; 2]| {
        let [x, y] = layout.origin(cell);
        Bounds::new(bounds.origin + point(px(x), px(y)), cell_size)
    };
    let marks = {
        let state = state.clone();
        drawing(move |_, window, cx| {
            let seen = window.content_mask().bounds.intersect(&bounds);
            let from = (seen.origin - bounds.origin).map(f32::from);
            let [right, bottom] = [seen.size.width, seen.size.height].map(f32::from);
            let [rows, columns] = layout.within([from.x, from.y, from.x + right, from.y + bottom]);
            let state = state.read(cx);
            let round =
                |cell, color: Hsla| gpui::fill(cell_bounds(cell), color).corner_radii(px(2.));
            // In one layer GPUI keeps the order and needn't find out what overlaps, four times as fast.
            window.paint_layer(|window| {
                for cell in rows.flat_map(|row| columns.clone().map(move |column| [row, column])) {
                    let color = state.grid.color(cell, now);
                    if color.is_none_or(|color| color.a < 1.) {
                        window.paint_quad(round(cell, theme.muted.opacity(0.3)));
                    }
                    if let Some(color) = color {
                        window.paint_quad(round(cell, color));
                    }
                }
            });
            let outline = |cell, window: &mut Window| {
                let quad = round(cell, gpui::transparent_black());
                window.paint_quad(quad.border_widths(px(1.)).border_color(gpui::white()));
            };
            if let Some(active) = active {
                outline(active, window);
            }
            let line = trace(&state.grid.trace_at(now), layout);
            let at = Placement::at(bounds.origin, 1.);
            line.stroke(Stroke::new(4.), at, gpui::black().opacity(0.35), window);
            let stroke = Stroke {
                join: LineJoin::Round,
                ..Stroke::new(1.5)
            };
            line.stroke(stroke, at, gpui::white().opacity(0.9), window);
            if state.ringed {
                // The focused cell comes to the front with its ring.
                if let Some(color) = state.grid.color(cursor, now) {
                    window.paint_quad(round(cursor, color));
                }
                if active == Some(cursor) {
                    outline(cursor, window);
                }
                let ring = Bounds {
                    origin: cell_bounds(cursor).origin - point(px(2.), px(2.)),
                    size: cell_size + size(px(4.), px(4.)),
                };
                let ring = gpui::fill(ring, gpui::transparent_black()).corner_radii(px(4.));
                window.paint_quad(ring.border_widths(px(2.)).border_color(theme.foreground));
            }
        })
    };

    let row_height = bounds.size.height / layout.rows as f32;
    let seen = window.content_mask().bounds;
    let beside = |(row, _): &(usize, &f64)| {
        let top = bounds.top() + row_height * *row as f32;
        top <= seen.bottom() && top + row_height >= seen.top()
    };
    let prices = (data.prices.iter().enumerate()).filter(beside);
    let prices = prices.map(|(row, price)| {
        let price = text((model.format_price)(*price)).tabular().nowrap();
        let label = div()
            .w(px(64.))
            .text_right()
            .mono()
            .type_ratio(11.)
            .text_color(theme.muted_foreground)
            .child(price);
        placed(label, move |label, plot, _, _| {
            let y = row_height * (row as f32 + 0.5) - label.height / 2.;
            point(plot.width + px(AXIS) - label.width, y)
        })
    });

    let scroll = state.read(cx).scroll.clone();
    if window.last_input_was_keyboard() {
        let (state, scroll) = (state.clone(), scroll.clone());
        on_focus_change(&focus, window, cx, move |focused, cx| {
            if focused {
                scroll_to(&scroll, cell_bounds(cursor));
                state.update(cx, |_, cx| cx.notify());
            }
        });
    }
    // Assistive technology follows the focus from cell to cell.
    let [x, y] = layout.origin(cursor);
    let target = div()
        .id("cell")
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(cell_size.width)
        .h(cell_size.height)
        .role(Role::Button)
        .aria_label(model.describe(cursor))
        .track_focus(&focus)
        .on_key_down({
            let state = state.clone();
            move |event, _, cx| {
                let modifiers = event.keystroke.modifiers;
                if modifiers.alt || modifiers.control || modifiers.platform {
                    return;
                }
                state.update(cx, |state, cx| {
                    let data = state.model.data.clone();
                    let key = event.keystroke.key.as_str();
                    if key == "escape" {
                        state.active = None;
                        cx.notify();
                        return;
                    }
                    if let Some(next) = step(state.cursor(), key, &data) {
                        scroll_to(&scroll, cell_bounds(next));
                        state.cursor = Some(data.key(next));
                        state.active = state.cursor.clone();
                    } else {
                        return;
                    }
                    cx.stop_propagation();
                    cx.notify();
                });
            }
        });

    let tooltip = active.map(|cell| {
        let state = state.clone();
        Tooltip::new(tooltip_id(model, cell))
            .open(true)
            .anchor(cell_bounds(cell))
            .on_open_change(move |open, _, cx| {
                if !open {
                    state.update(cx, |state, cx| {
                        state.active = None;
                        cx.notify();
                    });
                }
            })
            .content(content(model, cell, theme.muted_foreground))
    });

    let (moving, leaving, pressing) = (state.clone(), state.clone(), state.clone());
    div()
        .id("surface")
        .relative()
        .size_full()
        .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
        .on_mouse_move(move |event, _, cx| {
            moving.update(cx, |state, cx| {
                if state.point(hit(event.position)) {
                    cx.notify();
                }
            });
        })
        .on_hover(move |hovered, _, cx| {
            if !hovered {
                leaving.update(cx, |state, cx| {
                    state.point(None);
                    state.pointed = None;
                    cx.notify();
                });
            }
        })
        .on_mouse_down(MouseButton::Left, move |event, window, cx| {
            let Some(cell) = hit(event.position) else {
                return;
            };
            pressing.update(cx, |state, cx| {
                let key = Some(state.model.data.key(cell));
                state.ringed &= state.cursor == key;
                state.cursor = key;
                state.active = state.cursor.clone();
                window.focus(&state.focus.clone(), cx);
                cx.notify();
            });
            cx.stop_propagation();
            window.prevent_default();
        })
        .child(marks.cover())
        .children(prices)
        .child(target)
        .children(tooltip)
        .into_any_element()
}

/// The line through the middle of the columns, in pieces where the price isn't known.
fn trace(points: &[Option<f32>], layout: Layout) -> SvgPath {
    let mut path = SvgPath::builder();
    let mut connected = false;
    let column = layout.width / layout.columns as f32;
    let row = Layout::height(layout.rows) / layout.rows as f32;
    for (index, point) in points.iter().enumerate() {
        if let Some(y) = point {
            let (x, y) = ((index as f32 + 0.5) * column, y * row);
            path = if connected {
                path.line_to(x, y)
            } else {
                path.move_to(x, y)
            };
        }
        connected = point.is_some();
    }
    path.build()
}

/// Every cell has a tooltip of its own, which starts over when another one is pointed at.
fn tooltip_id(model: &Model, cell: [usize; 2]) -> SharedString {
    let (id, price) = model.data.key(cell);
    format!("{price}-{id}").into()
}

fn content(
    model: &Model,
    cell @ [row, column]: [usize; 2],
    muted: Hsla,
) -> impl IntoElement + use<> {
    let snapshot = &model.data.columns[column];
    let price = model.data.prices[row];
    let selector = format!("{} at {price}", snapshot.id);
    let price = (model.format_price)(price);
    let quiet = |line: SharedString| div().text_color(muted).child(text(line));
    let size = match model.data.size(cell) {
        None => text(model.labels.no_data.clone()).into_any_element(),
        Some(size) => {
            // The ticker would round a fraction away.
            let written = (model.format_size)(size);
            NumberTicker::new("size", size)
                .format(move |_| written.clone())
                .suffix(format!(" {}", model.unit))
                .duration(Duration::from_millis(350))
                .start_on_view(false)
                .into_any_element()
        }
    };
    let market = snapshot.price.map(|price| {
        let price = (model.format_price)(price);
        quiet(fill(&model.labels.market, &[("price", &price)]))
    });
    div()
        .debug_selector(move || selector)
        .flex()
        .flex_col()
        .gap_1()
        .mono()
        .type_xs()
        .child(quiet(format!("{} · {price}", snapshot.label).into()))
        .child(div().flex().items_center().child(size))
        .children(market)
}
