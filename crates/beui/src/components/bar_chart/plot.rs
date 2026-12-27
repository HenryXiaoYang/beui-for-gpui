//! The bars. They grow out of the baseline one after the other once the chart scrolls into view.
//! Sorting glides categories to their new rank, and a hidden series collapses into the baseline
//! while the axis rescales.

use super::{BarChartLayout, BarChartOrientation, Model};
use crate::{
    prelude::*,
    shared::xy::{
        Axis, Inspector, LAST, Plan, Reactions, Snap, Way, XYSeries, animated_points, fill,
        label_stride, measured, paint_grid, placed, spring, tick_labels, ticks,
    },
    vector::{Placement, SvgPath, SvgPathBuilder, drawing},
};
use gpui::{Bounds, ContentMask};
use std::rc::Rc;

/// The gutter for the values of vertical bars.
const VALUE_AXIS: f32 = 44.;
const TOP: f32 = 12.;
const RIGHT: f32 = 12.;
/// How much of its slot a category's bars take.
const FILL: f32 = 0.7;
const GAP: f32 = 3.;
const MAX_BAR: f32 = 32.;
const MAX_STACK: f32 = 56.;
const RADIUS: f32 = 4.;
/// What stands for no length, as in beUI.
const NONE: f32 = 0.0001;
/// How long after they come into view bars wait for those before them.
const INTRO: f64 = 0.9;
/// The labels under the plot, and the space above them.
const ROW: f32 = 16.;
const ROW_GAP: f32 = 8.;

/// The bars of a chart with their axes. Goes inside a [`BarChart`](super::BarChart).
#[derive(IntoElement)]
pub struct BarChartPlot {
    height: Option<Pixels>,
    label_width: f32,
    grid: bool,
    style: StyleRefinement,
}

impl BarChartPlot {
    /// Panics when it is drawn outside a [`BarChart`](super::BarChart). One with children only has
    /// bars if this is one.
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {
            height: None,
            label_width: 96.,
            grid: true,
            style: StyleRefinement::default(),
        }
    }

    /// Its height without the labels under it: 288px by default, and 36px for each category when
    /// bars are horizontal.
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = Some(height.into());
        self
    }

    /// The width of the categories beside horizontal bars, 96px by default.
    pub fn label_width(mut self, width: impl Into<Pixels>) -> Self {
        self.label_width = width.into().into();
        self
    }

    /// Whether lines cross the plot at the values on the axis, as they do by default.
    pub fn grid(mut self, grid: bool) -> Self {
        self.grid = grid;
        self
    }
}

impl Styled for BarChartPlot {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for BarChartPlot {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let count = model.series.table.categories.len();
        let vertical = model.orientation == BarChartOrientation::Vertical;
        let height = self.height.map(f32::from).unwrap_or(if vertical {
            288.
        } else {
            (count as f32 * 36.).max(160.)
        });
        let mut root = div().min_w_0();
        root = if count == 0 || model.series.table.rows.is_empty() {
            root.child(
                div()
                    .h(px(height))
                    .flex()
                    .items_center()
                    .justify_center()
                    .type_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child(text(model.labels.chart.no_data.clone()).id("no-data")),
            )
        } else {
            let (label_width, grid) = (self.label_width, self.grid);
            let id = if vertical { "vertical" } else { "horizontal" };
            root.child(
                measured(id, move |bounds, window, cx| {
                    let frame = Frame::new(model, label_width, height, bounds);
                    frame.plot(grid, window, cx)
                })
                .h(px(height + ROW_GAP + ROW)),
            )
        };
        root.style().refine(&self.style);
        root
    }
}

/// The plot at the size it has in this frame. Categories go along the band axis, and values along
/// the other one.
struct Frame {
    model: Rc<Model>,
    bounds: Bounds<Pixels>,
    vertical: bool,
    width: f32,
    height: f32,
    label_width: f32,
    band_start: f32,
    band_length: f32,
    value_start: f32,
    value_length: f32,
    /// What each category has of the band axis.
    slot: f32,
    thickness: f32,
    /// All bars of a category with the gaps between them.
    group: f32,
    radius: f32,
}

/// The bars of one series: where each starts and how long it is.
struct Bars {
    /// Across the band, along the values, and the length without the round end.
    bodies: Vec<Option<[f32; 3]>>,
    /// The round ends, across and along.
    caps: Vec<Option<[f32; 2]>>,
    opacity: Vec<Option<[f32; 1]>>,
}

impl Frame {
    fn new(model: Rc<Model>, label_width: f32, height: f32, bounds: Bounds<Pixels>) -> Self {
        let vertical = model.orientation == BarChartOrientation::Vertical;
        let width = f32::from(bounds.size.width);
        let (band_start, band_length) = if vertical {
            (VALUE_AXIS, (width - VALUE_AXIS - RIGHT).max(0.))
        } else {
            (0., height)
        };
        let (value_start, value_length) = if vertical {
            (height, (height - TOP).max(0.))
        } else {
            (label_width, (width - label_width - RIGHT * 2.).max(0.))
        };
        let slot = band_length / model.order.len() as f32;
        let grouped = model.layout == BarChartLayout::Grouped;
        let count = model.series.visible().count().max(1) as f32;
        let gaps = (count - 1.) * GAP;
        let thickness = if grouped {
            ((slot * FILL - gaps) / count).clamp(1., MAX_BAR)
        } else {
            (slot * FILL).clamp(1., MAX_STACK)
        };
        Self {
            model,
            bounds,
            vertical,
            width,
            height,
            label_width,
            band_start,
            band_length,
            value_start,
            value_length,
            slot,
            thickness,
            group: if grouped {
                count * thickness + gaps
            } else {
                thickness
            },
            radius: RADIUS.min(thickness / 2.),
        }
    }

    fn length(&self, value: f64) -> f32 {
        self.model.reach(value) * self.value_length
    }

    /// Where a value is on its axis.
    fn at(&self, value: f64) -> f32 {
        if self.vertical {
            self.value_start - self.length(value)
        } else {
            self.value_start + self.length(value)
        }
    }

    /// The plot without its axes, in the window.
    fn area(&self) -> Bounds<Pixels> {
        let (x, y, w, h) = if self.vertical {
            (self.band_start, TOP, self.band_length, self.value_length)
        } else {
            (self.value_start, 0., self.value_length, self.band_length)
        };
        Bounds {
            origin: self.bounds.origin + point(px(x), px(y)),
            size: size(px(w), px(h)),
        }
    }

    fn plot(self, grid: bool, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = *cx.theme();
        let model = self.model.clone();
        model.area.set(Some(self.area()));
        let axis = if self.vertical { Axis::Y } else { Axis::X };
        let ticks = ticks(&model.domain.ticks, |value| self.at(value), window, cx);
        let grid = grid.then(|| {
            let ends = if self.vertical {
                (self.band_start, self.band_start + self.band_length)
            } else {
                (0., self.height)
            };
            let ticks = ticks.clone();
            drawing(move |bounds, window, _| {
                paint_grid(&ticks, axis, ends, bounds, theme.muted_foreground, window);
            })
            .cover()
        });
        let view = crate::interaction::in_view("in-view", 0.3, window, cx);
        let probe = div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .h(px(self.height))
            .child(view.probe());
        let band = self.band(window, cx);
        let slots = self.slots(window, cx);
        let bars = self.bars(view.seen(cx), &slots, window, cx);
        let gutter = if self.vertical {
            VALUE_AXIS
        } else {
            self.height + ROW_GAP
        };
        let values = tick_labels(
            &ticks,
            axis,
            gutter,
            &model.format_tick,
            theme.muted_foreground,
        );
        let area = self.area();
        let at = area.origin - self.bounds.origin;
        let inspector = self.inspector(window, cx);
        div()
            .relative()
            .size_full()
            .child(probe)
            .children(grid)
            .child(band)
            .child(bars)
            .children(values)
            .children(self.categories(&slots, theme.muted_foreground))
            .child(
                div()
                    .absolute()
                    .left(at.x)
                    .top(at.y)
                    .w(area.size.width)
                    .h(area.size.height)
                    .child(inspector),
            )
            .into_any_element()
    }

    /// A soft band behind the inspected category, as deep as the plot.
    fn band(&self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let rank = self.model.rank();
        let shown = self.model.inspection.open && rank.is_some();
        let along = rank.unwrap_or(0) as f32 * self.slot;
        let along = animated("band", along, spring(cx), window, cx);
        let fade = Transition::tween(0.1, Ease::OUT);
        let opacity = if shown { 0.05 } else { 0. };
        let opacity = animated("band-opacity", opacity, fade, window, cx);
        let shape = if self.vertical {
            [self.band_start + along, TOP, self.slot, self.value_length]
        } else {
            let depth = self.value_length + RIGHT;
            [self.value_start, along, depth, self.slot]
        };
        let color = cx.theme().foreground.opacity(opacity);
        drawing(move |bounds, window, _| {
            if color.a > 0. {
                let radius = 4f32.min(shape[2] / 2.);
                SvgPath::builder()
                    .rounded_rect(shape, [radius; 2])
                    .build()
                    .fill(Placement::at(bounds.origin, 1.), color, window);
            }
        })
        .cover()
    }

    /// Where the slot of each category starts.
    fn slots(&self, window: &mut Window, cx: &mut App) -> Vec<f32> {
        let mut targets = vec![Some([0.]); self.model.order.len()];
        for (rank, index) in self.model.order.iter().enumerate() {
            targets[*index] = Some([self.band_start + rank as f32 * self.slot]);
        }
        let categories = &self.model.series.table.categories;
        let slots = animated_points("slots", categories, &targets, way(cx), window, cx);
        slots.into_iter().flatten().map(|[at]| at).collect()
    }

    fn bars(
        &self,
        seen: bool,
        slots: &[f32],
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let model = &self.model;
        let still = motion::reduced_motion(cx);
        let revealed = seen || still;
        let now = motion::now(cx);
        let since = window.use_keyed_state("revealed", cx, |_, _| None);
        let since = since.update(cx, |since, _| {
            if seen && since.is_none() {
                *since = Some(now);
            }
            *since
        });
        let intro = !still && since.is_none_or(|since| now - since < INTRO);
        let categories = model.series.table.categories.len();
        let mut ranks = vec![0; categories];
        for (rank, index) in model.order.iter().enumerate() {
            ranks[*index] = rank;
        }
        // How far each category is stacked, and the series that has its round end.
        let mut stacks = vec![0f64; categories];
        let mut tops: Vec<Option<&SharedString>> = vec![None; categories];
        for row in model.series.visible() {
            for (top, value) in tops.iter_mut().zip(&row.values) {
                if value.is_some_and(|value| value > 0.) {
                    *top = Some(&row.id);
                }
            }
        }
        let mut shown = 0;
        let mut moved = Vec::new();
        for row in model.series.table.rows.iter() {
            let bars = self.targets(row, revealed, shown, &mut stacks, &tops);
            shown += usize::from(model.series.shows(&row.id));
            let delay = |index: usize| {
                if intro {
                    (ranks[index] as f32 * 0.035).min(0.4)
                } else {
                    0.
                }
            };
            let names = &model.series.table.categories;
            window.with_id(row.id.clone(), |window| {
                let (way, fade) = (way(cx), Way::Fade(0.15));
                let delay = &delay;
                let bodies = Plan {
                    way,
                    initial: None,
                    delay,
                };
                let caps = Plan {
                    way,
                    initial: None,
                    delay,
                };
                let bodies = animated_points("bodies", names, &bars.bodies, bodies, window, cx);
                let caps = animated_points("caps", names, &bars.caps, caps, window, cx);
                let opacity = animated_points("opacity", names, &bars.opacity, fade, window, cx);
                let bars = Bars {
                    bodies,
                    caps,
                    opacity,
                };
                moved.push((bars, row.color));
            });
        }
        // Categories that pass each other are painted whole, one after the other.
        // shortcut: only for as many as can be told apart; draw by category always if a chart with
        // more has to look right while it is sorted.
        let sorting = categories <= 200
            && (model.order.iter().enumerate()).any(|(rank, index)| {
                let place = self.band_start + rank as f32 * self.slot;
                slots.get(*index).is_some_and(|at| *at != place)
            });
        let mut paths = Vec::new();
        let shown = self.distinct();
        for group in shown.chunks(if sorting { 1 } else { categories }) {
            for (bars, color) in &moved {
                self.draw(bars, slots, group, *color, &mut paths);
            }
        }
        let vertical = self.vertical;
        let (width, height, start) = (self.width, self.height, self.value_start);
        drawing(move |bounds, window, _| {
            // The round ends of short bars would show past the baseline.
            let (from, extent) = if vertical {
                (point(px(0.), px(-16.)), size(px(width), px(start + 16.)))
            } else {
                (point(px(start), px(0.)), size(px(width), px(height)))
            };
            let mask = ContentMask {
                bounds: Bounds {
                    origin: bounds.origin + from,
                    size: extent,
                },
            };
            window.with_content_mask(Some(mask), |window| {
                let at = Placement::at(bounds.origin, 1.);
                for (path, color) in paths {
                    path.build().fill(at, color, window);
                }
            });
        })
        .cover()
    }

    /// Where the bars of a series belong. `shown` is how many visible series come before it.
    fn targets(
        &self,
        row: &XYSeries,
        revealed: bool,
        shown: usize,
        stacks: &mut [f64],
        tops: &[Option<&SharedString>],
    ) -> Bars {
        let model = &self.model;
        let grouped = model.layout == BarChartLayout::Grouped;
        let hidden = !model.series.shows(&row.id);
        let visible = model.series.visible().count().max(1) as f32;
        let strength = if model.series.dimmed(&row.id) {
            0.25
        } else {
            1.
        };
        let place = if hidden {
            (visible - 1.) / 2.
        } else {
            shown as f32
        };
        let place = if grouped {
            place * (self.thickness + GAP)
        } else {
            0.
        };
        let across = (self.slot - self.group) / 2. + place;
        let mut bars = Bars {
            bodies: Vec::with_capacity(row.values.len()),
            caps: Vec::with_capacity(row.values.len()),
            opacity: Vec::with_capacity(row.values.len()),
        };
        for ((value, stack), top) in row.values.iter().zip(stacks).zip(tops) {
            let value = value.filter(|_| !hidden).unwrap_or(0.);
            let length = if revealed { self.length(value) } else { 0. };
            let start = if grouped || !revealed {
                0.
            } else {
                self.length(*stack)
            };
            if !hidden {
                *stack += value;
            }
            let capped = grouped || *top == Some(&row.id);
            let inset = if capped { self.radius } else { 0. };
            let end = start + length;
            let (body, cap) = if self.vertical {
                let end = self.value_start - end;
                (end + inset, end)
            } else {
                let end = self.value_start + end;
                (self.value_start + start, end - self.radius * 2.)
            };
            let opacity = if value > 0. { strength } else { 0. };
            bars.bodies
                .push(Some([across, body, (length - inset).max(NONE)]));
            bars.caps.push(capped.then_some([across, cap]));
            bars.opacity.push(Some([opacity]));
        }
        bars
    }

    /// The categories to draw, as they are ordered. Of many in one pixel only the largest shows.
    fn distinct(&self) -> Vec<usize> {
        let model = &self.model;
        if self.slot >= 0.5 {
            return model.order.to_vec();
        }
        let ranks: Vec<usize> = (0..model.order.len()).collect();
        let pixel = |rank: &usize| (*rank as f32 * self.slot) as usize;
        ranks
            .chunk_by(|a, b| pixel(a) == pixel(b))
            .filter_map(|ranks| {
                let categories = ranks.iter().map(|rank| model.order[*rank]);
                categories.max_by(|a, b| model.totals[*a].total_cmp(&model.totals[*b]))
            })
            .collect()
    }

    /// Adds the bars of some categories to `paths`, one for all that look the same. The round ends
    /// are apart, because they overlap the bodies, which shows in a bar that has stepped back.
    fn draw(
        &self,
        bars: &Bars,
        slots: &[f32],
        group: &[usize],
        color: Hsla,
        paths: &mut Vec<(SvgPathBuilder, Hsla)>,
    ) {
        let (mut bodies, mut caps) = (Vec::new(), Vec::new());
        let placed = |across: f32, along: f32, length: f32| {
            if self.vertical {
                [across, along, self.thickness, length]
            } else {
                [along, across, length, self.thickness]
            }
        };
        for index in group {
            let (body, cap) = (bars.bodies[*index], bars.caps[*index]);
            let (opacity, slot) = (bars.opacity[*index], slots[*index]);
            let Some([opacity]) = opacity.filter(|[opacity]| *opacity > 0.) else {
                continue;
            };
            if let Some([across, along, length]) = body {
                let shape = placed(slot + across, along, length);
                into(&mut bodies, opacity, shape, 0.);
            }
            if let Some([across, along]) = cap {
                let shape = placed(slot + across, along, self.radius * 2.);
                into(&mut caps, opacity, shape, self.radius);
            }
        }
        bodies.append(&mut caps);
        paths.extend((bodies.into_iter()).map(|(path, opacity)| (path, color.opacity(opacity))));
    }

    fn inspector(&self, window: &mut Window, cx: &mut App) -> AnyElement {
        let model = &self.model;
        let labels = &model.labels.chart;
        let categories = model.series.table.categories.clone();
        let rank = model.rank();
        let last = model.order.len().saturating_sub(1);
        let index = model.order.get(rank.unwrap_or(last)).copied().unwrap_or(0);
        let mut spoken = model.series.spoken(index, &model.format_value, labels);
        if model.layout == BarChartLayout::Stacked && model.series.visible().count() > 1 {
            let total = (model.format_value)(model.totals[index]);
            spoken.push(fill(&labels.total_value, &[("value", &total)]).to_string());
        }
        let inspector = Inspector {
            count: model.order.len(),
            active: rank,
            label: fill(&model.labels.inspect, &[("label", &model.label)]),
            value_text: spoken.join(". ").into(),
            rest: LAST,
            snap: Snap::Band,
            axis: if self.vertical { Axis::X } else { Axis::Y },
            click_holds: false,
            ring_offset: 4.,
        };
        let (inspection, opening) = (model.inspection.clone(), model.inspection.clone());
        let order = model.order.clone();
        let reactions = Reactions {
            inspect: Rc::new(move |rank, window, cx| {
                let index = order.get(rank).copied();
                let category = index.and_then(|index| categories.get(index));
                inspection.set_active(category.cloned(), window, cx);
            }),
            set_open: Rc::new(move |open, cx| opening.set_open(open, cx)),
        };
        inspector.over(self.area(), reactions, window, cx)
    }

    /// The names of the categories, as many as fit: under vertical bars and left of horizontal
    /// ones.
    fn categories(&self, slots: &[f32], color: Hsla) -> Vec<AnyElement> {
        let model = &self.model;
        let names = &model.series.table.categories;
        let gap = if self.vertical { 56. } else { 18. };
        let stride = label_stride(names.len(), self.band_length, gap);
        let shown = model.order.iter().step_by(stride);
        let label = |index: &usize| {
            let (name, slot) = (text(names[*index].clone()).truncate(), slots[*index]);
            if self.vertical {
                // They borrow the slots of the hidden ones around them.
                let width = self.slot * stride as f32;
                let top = self.height + ROW_GAP;
                let label = div()
                    .w(px(width))
                    .px_0p5()
                    .type_ratio(11.)
                    .text_center()
                    .text_color(color)
                    .child(name);
                let left = slot + (self.slot - width) / 2.;
                placed(label, move |_, _, _, _| point(px(left), px(top))).into_any_element()
            } else {
                let label = div()
                    .w(px(self.label_width))
                    .pr_3()
                    .type_px(12., self.slot)
                    .text_right()
                    .text_color(color)
                    .child(name);
                placed(label, move |_, _, _, _| point(px(0.), px(slot))).into_any_element()
            }
        };
        shown.map(label).collect()
    }
}

fn way(cx: &App) -> Way {
    if motion::reduced_motion(cx) {
        Way::Jump
    } else {
        Way::Spring
    }
}

/// Adds a box to the path of its `opacity`.
fn into(paths: &mut Vec<(SvgPathBuilder, f32)>, opacity: f32, shape: [f32; 4], radius: f32) {
    let at = match paths.iter().position(|(_, known)| *known == opacity) {
        Some(at) => at,
        None => {
            paths.push((SvgPath::builder(), opacity));
            paths.len() - 1
        }
    };
    let path = std::mem::take(&mut paths[at].0);
    let [x, y, w, h] = shape;
    // Smaller corners don't show.
    paths[at].0 = if radius > 0.5 {
        path.rounded_rect(shape, [radius; 2])
    } else {
        path.move_to(x, y)
            .line_to(x + w, y)
            .line_to(x + w, y + h)
            .line_to(x, y + h)
            .close()
    };
}
