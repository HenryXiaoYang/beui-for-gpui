//! The lines. They draw in from left to right once the chart scrolls into view, and fade out at
//! both ends of the plot. New data, a hidden line and a new scale move every point on a spring; a
//! resize doesn't.
//!
//! Inspecting moves a crosshair, dots, and a pill on the category axis that rolls to its label.
//! What is right of the crosshair recedes, so that the line reads "up to here".

use super::{LineChartVariant, Model};
use crate::{
    prelude::*,
    shared::xy::{
        Axis, Inspector, LAST, PathPoint, Reactions, Snap, Way, XYCurve, XYSeries, animated_points,
        area_path, backdrop, fill, label_stride, line_path, measured, paint_grid, placed, resized,
        spring, tick_labels, ticks,
    },
    text_animation::TextShimmer,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{Bounds, Role, linear_color_stop, linear_gradient};
use std::rc::Rc;

/// The left gutter for the values.
const AXIS: f32 = 44.;
const TOP: f32 = 12.;
const RIGHT: f32 = 16.;
const BOTTOM: f32 = 8.;
/// The categories, and the space above them.
const ROW: f32 = 20.;
const ROW_GAP: f32 = 8.;
/// Categories closer than this to the inspected one hide behind its pill.
const PILL_CLEAR: f32 = 40.;
/// How much the lines right of the crosshair recede.
const RECEDE: f32 = 0.6;
/// How far lines may reach out of the plot at the top and bottom.
const BLEED: f32 = 16.;
/// What `motion` fades with when it is only told how long.
const APPEAR: Transition = Transition::tween(0.12, Ease::CSS_OUT);

/// Everything beUI does to the lines with a clip path and masks: draws them in, fades their ends,
/// and dims them right of the crosshair. With a pulse, a highlight travels along a faint line.
const VEIL: &str = "
fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    let left = uniforms[0].x;
    let width = uniforms[0].y;
    let fade = uniforms[0].z;
    let ends = uniforms[0].w;
    let t = (p.x - left) / max(width, 0.001);
    let inside = clamp(min(t, 1.0 - t) / max(fade, 0.0001), 0.0, 1.0);
    let edges = mix(ends, 1.0, inside);
    let cross = clamp((p.x - uniforms[1].x) / px + 0.5, 0.0, 1.0);
    let recede = 1.0 - cross * uniforms[1].y;
    let drawn = clamp((uniforms[1].z - p.x) / px + 0.5, 0.0, 1.0);
    let base = uniforms[2].x;
    let middle = uniforms[2].y;
    let reach = uniforms[2].z;
    let band = clamp(1.0 - abs(p.x - middle) / max(reach, 0.001), 0.0, 1.0);
    let strength = 1.0 - (1.0 - base) * (1.0 - uniforms[2].w * band);
    return sample(p) * (edges * recede * drawn * strength * uniforms[1].w);
}";

/// The lines of a chart with their axes. Goes inside a [`LineChart`](super::LineChart).
#[derive(IntoElement)]
pub struct LineChartPlot {
    height: Pixels,
    stroke_width: f32,
    grid: bool,
    fade_edges: bool,
    style: StyleRefinement,
}

impl LineChartPlot {
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {
            height: px(288.),
            stroke_width: 2.,
            grid: true,
            fade_edges: true,
            style: StyleRefinement::default(),
        }
    }

    /// Its height without the categories, 288px by default.
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = height.into();
        self
    }

    /// How thick the lines are, 2px by default.
    pub fn stroke_width(mut self, width: f32) -> Self {
        self.stroke_width = width;
        self
    }

    /// Whether lines cross the plot at the values on the axis, as they do by default.
    pub fn grid(mut self, grid: bool) -> Self {
        self.grid = grid;
        self
    }

    /// Whether lines and areas fade out at the left and right end, as they do by default.
    pub fn fade_edges(mut self, fade: bool) -> Self {
        self.fade_edges = fade;
        self
    }
}

impl Styled for LineChartPlot {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for LineChartPlot {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let table = &model.series.table;
        let empty = table.rows.is_empty() || table.categories.is_empty();
        let mut root = div().min_w_0();
        root = if empty && !model.loading {
            root.child(
                div()
                    .h(self.height)
                    .flex()
                    .items_center()
                    .justify_center()
                    .type_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child(text(model.labels.chart.no_data.clone())),
            )
        } else {
            let height = f32::from(self.height);
            let look = Look {
                height,
                stroke_width: self.stroke_width,
                grid: self.grid,
                fade_edges: self.fade_edges,
            };
            root.child(
                measured("plot", move |bounds, window, cx| {
                    Frame::new(model, look, bounds).plot(window, cx)
                })
                .h(px(height + ROW_GAP + ROW)),
            )
        };
        root.style().refine(&self.style);
        root
    }
}

#[derive(Clone, Copy)]
struct Look {
    height: f32,
    stroke_width: f32,
    grid: bool,
    fade_edges: bool,
}

/// Which way the pill's label rolls.
#[derive(Clone, Copy, Default)]
struct Roll {
    active: Option<usize>,
    backwards: bool,
}

/// The plot at the size it has in this frame.
struct Frame {
    model: Rc<Model>,
    look: Look,
    bounds: Bounds<Pixels>,
    width: f32,
    plot_width: f32,
    inner_height: f32,
}

impl Frame {
    fn new(model: Rc<Model>, look: Look, bounds: Bounds<Pixels>) -> Self {
        let width = f32::from(bounds.size.width);
        Self {
            model,
            look,
            bounds,
            width,
            plot_width: (width - AXIS - RIGHT).max(0.),
            inner_height: (look.height - TOP - BOTTOM).max(0.),
        }
    }

    fn x(&self, index: usize) -> f32 {
        AXIS + self.model.along(index) * self.plot_width
    }

    fn y(&self, value: f64) -> f32 {
        TOP + self.model.depth(value) * self.inner_height
    }

    /// The plot without its axes, in the window.
    fn area(&self) -> Bounds<Pixels> {
        Bounds {
            origin: self.bounds.origin + point(px(AXIS), px(TOP)),
            size: size(px(self.plot_width), px(self.inner_height)),
        }
    }

    fn plot(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = *cx.theme();
        let model = self.model.clone();
        model.area.set(Some(self.area()));
        let view = crate::interaction::in_view("in-view", 0.3, window, cx);
        let active = model.active();
        let inspecting = active.filter(|_| model.inspection.open);
        let cross = active.map_or(AXIS, |index| self.x(index));

        let ticks = ticks(&model.domain.ticks, |value| self.y(value), window, cx);
        let grid = self.look.grid.then(|| {
            let (ticks, ends) = (ticks.clone(), (AXIS, AXIS + self.plot_width));
            drawing(move |bounds, window, _| {
                paint_grid(
                    &ticks,
                    Axis::Y,
                    ends,
                    bounds,
                    theme.muted_foreground,
                    window,
                );
            })
            .cover()
        });
        // While loading there are only stale values, or none.
        let shown = if model.loading { 0. } else { 1. };
        let shown = animated(
            "shown",
            shown,
            Transition::tween(0.15, Ease::OUT),
            window,
            cx,
        );
        let lines = self.lines(
            view.seen(cx),
            cross,
            inspecting.is_some(),
            shown,
            window,
            cx,
        );
        let placeholder = self.placeholder(cross, inspecting.is_some(), window, cx);
        let marks = inspecting.map(|index| self.marks(index, window, cx));
        let labels = tick_labels(
            &ticks,
            Axis::Y,
            AXIS,
            &model.format_tick,
            theme.muted_foreground,
        );
        let loading = self.loading(window, cx);
        let categories = self.categories(active, inspecting, cross, window, cx);
        let inspector = (!model.loading).then(|| self.inspector(window, cx));
        div()
            .relative()
            .size_full()
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(px(self.look.height))
                    .child(view.probe()),
            )
            .children(grid)
            .child(lines)
            .children(placeholder)
            .children(marks)
            .child(effect(div().cover().children(labels)).opacity(shown))
            .children(loading)
            .child(
                div()
                    .absolute()
                    .left(px(AXIS))
                    .top(px(TOP))
                    .w(px(self.plot_width))
                    .h(px(self.inner_height))
                    .children(inspector),
            )
            .child(effect(categories).opacity(shown))
            .into_any_element()
    }

    /// What [`VEIL`] needs to know about the plot's ends and the crosshair.
    fn veil(
        &self,
        cross: f32,
        inspecting: bool,
        drawn: f32,
        opacity: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> [[f32; 4]; 2] {
        let fade = if self.plot_width > 0. {
            (self.plot_width * 0.08).min(32.) / self.plot_width
        } else {
            0.
        };
        let ends = if self.look.fade_edges { 0. } else { 1. };
        let recede = if inspecting { RECEDE } else { 0. };
        let cross = animated("veil-cross", cross, spring(cx), window, cx);
        let dim = Transition::tween(0.18, Ease::OUT);
        let recede = animated_from("veil-recede", 0., recede, dim, window, cx);
        [
            [AXIS, self.plot_width, fade, ends],
            [cross, recede, drawn, opacity],
        ]
    }

    fn lines(
        &self,
        seen: bool,
        cross: f32,
        inspecting: bool,
        shown: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let model = &self.model;
        let still = motion::reduced_motion(cx);
        let revealed = still || seen && !model.loading;
        // The placeholder leaves before the lines draw in, and they collapse only once they have
        // faded.
        let reveal = if revealed {
            Transition::tween(0.7, Ease::OUT).delay(0.12)
        } else {
            Transition::tween(0., Ease::LINEAR).delay(0.16)
        };
        let from = if still { 1. } else { 0. };
        let target = if revealed { 1. } else { 0. };
        let reveal = animated_from("reveal", from, target, reveal, window, cx);
        let veil = self.veil(cross, inspecting, reveal * self.width, shown, window, cx);

        let zero = self.y(0f64.clamp(model.domain.min, model.domain.max.max(model.domain.min)));
        let way = if still || resized(self.width, window, cx) {
            Way::Jump
        } else {
            Way::Spring
        };
        let baseline = animated_points("baseline", &[()].into(), &[Some([zero])], way, window, cx);
        let baseline = baseline[0].map_or(zero, |[y]| y);
        let rows = model.series.table.rows.iter().map(|row| {
            window.with_id(row.id.clone(), |window| {
                self.line(row, baseline, way, window, cx)
            })
        });
        let rows: Vec<_> = rows.collect();
        let layer = div()
            .absolute()
            .top(px(-BLEED))
            .left_0()
            .right_0()
            .h(px(self.look.height + BLEED * 2.))
            .children(rows);
        effect(layer).shader(VEIL, [veil[0], veil[1], [1., 0., 0., 0.]])
    }

    /// One line, and what it fills.
    fn line(
        &self,
        row: &XYSeries,
        baseline: f32,
        way: Way,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let model = &self.model;
        let values = row.values.iter().enumerate();
        let targets: Vec<PathPoint> = values
            .map(|(i, value)| value.map(|value| [self.x(i), self.y(value)]))
            .collect();
        let categories = &model.series.table.categories;
        let points = animated_points("points", categories, &targets, way, window, cx);
        let opacity = if !model.series.shows(&row.id) {
            0.
        } else if model.series.dimmed(&row.id) {
            0.2
        } else {
            1.
        };
        let fade = Transition::tween(0.18, Ease::OUT);
        let opacity = animated("line-opacity", opacity, fade, window, cx);
        let (curve, color, stroke_width) = (model.curve, row.color, self.look.stroke_width);
        // Areas that overlap add up, so several are fainter.
        let strength = if model.series.table.rows.len() > 1 {
            0.14
        } else {
            0.28
        };
        let filled = model.variant == LineChartVariant::Area;
        let line = drawing(move |bounds, window, _| {
            if opacity == 0. {
                return;
            }
            let at = Placement::at(bounds.origin + point(px(0.), px(BLEED)), 1.);
            if filled {
                let fill = linear_gradient(
                    180.,
                    linear_color_stop(color.opacity(strength), 0.),
                    linear_color_stop(color.opacity(0.), 1.),
                );
                area_path(&points, baseline, curve).fill(at, fill, window);
            }
            let line = line_path(&points, curve);
            line.stroke(Stroke::round(stroke_width), at, color, window);
        });
        effect(line.cover()).opacity(opacity)
    }

    /// A calm wave in place of the lines: it says that a line goes here, and doesn't look like
    /// data.
    fn placeholder(
        &self,
        cross: f32,
        inspecting: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<impl IntoElement + use<>> {
        const SAMPLES: usize = 16;
        const SWEEP: f32 = 1.6;
        const PAUSE: f32 = 0.35;
        const FAINT: f32 = 0.22;
        let enter = Transition::tween(0.2, Ease::OUT);
        let exit = Transition::tween(0.12, Ease::OUT);
        let loading = self.model.loading;
        let presence = presence("placeholder", loading, enter, exit, window, cx)?;
        window.with_id("placeholder-wave", |window| {
            let veil = self.veil(
                cross,
                inspecting,
                f32::INFINITY,
                presence.progress,
                window,
                cx,
            );
            let time = motion::elapsed("pulse", (), None, window, cx);
            let pulse = if motion::reduced_motion(cx) {
                let at = (time % 1.8) / 1.8;
                let base = motion::keyframes(&[FAINT, 0.45, FAINT], &[], Ease::IN_OUT, at);
                [base, 0., 0., 0.]
            } else {
                let at = Ease::IN_OUT.at((time % (SWEEP + PAUSE) / SWEEP).min(1.));
                let band = (self.plot_width * 0.28).max(80.);
                let left = AXIS - band + at * (self.plot_width + band);
                [FAINT, left + band / 2., band / 2., 0.75]
            };
            let points = (0..SAMPLES).map(|i| {
                let t = i as f32 / (SAMPLES - 1) as f32;
                let wave = 0.62 - t * 0.18 + (t * std::f32::consts::PI * 3.).sin() * 0.07;
                Some([AXIS + t * self.plot_width, TOP + self.inner_height * wave])
            });
            let wave = line_path(&points.collect::<Vec<_>>(), XYCurve::Monotone);
            let (color, width) = (cx.theme().muted_foreground, self.look.stroke_width);
            let layer = drawing(move |bounds, window, _| {
                let at = Placement::at(bounds.origin, 1.);
                wave.stroke(Stroke::round(width), at, color, window);
            })
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .h(px(self.look.height));
            Some(effect(layer).shader(VEIL, [veil[0], veil[1], pulse]))
        })
    }

    fn loading(&self, window: &mut Window, cx: &mut App) -> Option<impl IntoElement + use<>> {
        let enter = Transition::tween(0.2, Ease::OUT);
        let exit = Transition::tween(0.18, Ease::OUT);
        let loading = self.model.loading;
        let presence = presence("loading", loading, enter, exit, window, cx)?;
        let sink = if presence.open || motion::reduced_motion(cx) {
            0.
        } else {
            8. * (1. - presence.progress)
        };
        let labels = &self.model.labels;
        let status = if labels.loading.is_empty() {
            &labels.loading_status
        } else {
            &labels.loading
        };
        let label = (!labels.loading.is_empty())
            .then(|| TextShimmer::new("loading-label", labels.loading.clone()));
        let label = div()
            .id("loading-status")
            .role(Role::Status)
            .aria_label(status.clone())
            .absolute()
            .left(px(AXIS))
            .top(px(TOP))
            .w(px(self.plot_width))
            .h(px(self.inner_height))
            .flex()
            .items_center()
            .justify_center()
            .type_xs()
            .text_color(cx.theme().muted_foreground)
            .children(label);
        let sunk = crate::Transform::new().translate(0., sink);
        Some(effect(label).opacity(presence.progress).transform(sunk))
    }

    /// The crosshair, and a dot on every line.
    fn marks(&self, index: usize, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let spring = spring(cx);
        let target = self.x(index);
        let (x, opacity, dots) = window.with_id("marks", |window| {
            let x = animated("x", target, spring, window, cx);
            let opacity = animated_from("opacity", 0., 1., APPEAR, window, cx);
            let dots = self.model.series.visible().filter_map(|row| {
                let y = self.y(row.values[index]?);
                Some(window.with_id(row.id.clone(), |window| {
                    let x = animated("x", target, spring, window, cx);
                    let y = animated("y", y, spring, window, cx);
                    let scale = animated_from("scale", 0.5, 1., spring, window, cx);
                    let opacity = animated_from("opacity", 0., 1., APPEAR, window, cx);
                    ([x, y], scale, row.color, opacity)
                }))
            });
            (x, opacity, dots.collect::<Vec<_>>())
        });
        let height = self.inner_height;
        drawing(move |bounds, window, _| {
            let at = Placement::at(bounds.origin, 1.);
            let ink = |strength: f32| theme.foreground.opacity(strength * opacity);
            let (upper, lower) = ((height * 0.25).round(), (height * 0.75).round());
            let parts = [
                (0., upper, 0., 0.35),
                (upper, lower, 0.35, 0.35),
                (lower, height, 0.35, 0.),
            ];
            for (from, to, above, below) in parts {
                let line = SvgPath::builder()
                    .move_to(x - 0.5, TOP + from)
                    .line_to(x + 0.5, TOP + from)
                    .line_to(x + 0.5, TOP + to)
                    .line_to(x - 0.5, TOP + to)
                    .close();
                let (above, below) = (ink(above), ink(below));
                let fade = linear_gradient(
                    180.,
                    linear_color_stop(above, 0.),
                    linear_color_stop(below, 1.),
                );
                line.build().fill(at, fade, window);
            }
            for ([x, y], scale, color, opacity) in dots {
                let circle = |radius: f32| {
                    let radius = radius * scale;
                    SvgPath::builder()
                        .move_to(x - radius, y)
                        .arc_to(radius, radius, false, true, [x + radius, y])
                        .arc_to(radius, radius, false, true, [x - radius, y])
                        .close()
                        .build()
                };
                circle(10.).fill(at, color.opacity(0.18 * opacity), window);
                circle(4.).fill(at, color.opacity(opacity), window);
                let ring = theme.background.opacity(opacity);
                circle(4.).stroke(Stroke::new(2. * scale), at, ring, window);
            }
        })
        .cover()
    }

    fn inspector(&self, window: &mut Window, cx: &mut App) -> AnyElement {
        let model = &self.model;
        let categories = model.series.table.categories.clone();
        let spoken = model.series.spoken(
            model.active().unwrap_or(categories.len().saturating_sub(1)),
            &model.format_value,
            &model.labels.chart,
        );
        let inspector = Inspector {
            count: categories.len(),
            active: model.active(),
            label: fill(&model.labels.inspect, &[("label", &model.label)]),
            value_text: spoken.join(". ").into(),
            rest: LAST,
            snap: Snap::Point,
            axis: Axis::X,
            click_holds: false,
            ring_offset: 4.,
        };
        let (inspection, opening) = (model.inspection.clone(), model.inspection.clone());
        let reactions = Reactions {
            inspect: Rc::new(move |index, window, cx| {
                inspection.set_active(categories.get(index).cloned(), window, cx);
            }),
            set_open: Rc::new(move |open, cx| opening.set_open(open, cx)),
        };
        inspector.over(self.area(), reactions, window, cx)
    }

    /// The names of the categories, as many as fit, and the pill over them.
    fn categories(
        &self,
        active: Option<usize>,
        inspecting: Option<usize>,
        cross: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let color = cx.theme().muted_foreground;
        let names = &self.model.series.table.categories;
        let count = names.len();
        let stride = label_stride(count, self.plot_width, 64.);
        let last = count.saturating_sub(1);
        let labels: Vec<_> = (last % stride..count)
            .step_by(stride)
            .map(|index| {
                let x = self.x(index);
                let covered = inspecting.is_some() && (x - cross).abs() < PILL_CLEAR;
                let opacity = if covered { 0. } else { 1. };
                let opacity = window.with_id("category-opacity", |window| {
                    animated(names[index].clone(), opacity, Transition::CSS, window, cx)
                });
                let label = div()
                    .type_ratio(11.)
                    .text_color(color.opacity(opacity))
                    .child(text(names[index].clone()).nowrap());
                placed(label, move |size, _, _, _| {
                    point(px(x) - size.width / 2., px(2.))
                })
            })
            .collect();
        let roll = window.use_keyed_state("roll", cx, |_, _| Roll {
            active,
            backwards: false,
        });
        let roll = roll.update(cx, |roll, _| {
            if let (Some(before), Some(now)) = (roll.active, active)
                && before != now
            {
                roll.backwards = now < before;
            }
            roll.active = active;
            *roll
        });
        let pill = self.pill(inspecting, roll.backwards, window, cx);
        div()
            .absolute()
            .left_0()
            .right_0()
            .top(px(self.look.height + ROW_GAP))
            .h(px(ROW))
            .children(labels)
            .children(pill)
    }

    fn pill(
        &self,
        inspecting: Option<usize>,
        backwards: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<impl IntoElement + use<>> {
        let theme = *cx.theme();
        let exit = Transition::tween(0.1, Ease::OUT);
        let presence = presence("pill", inspecting.is_some(), APPEAR, exit, window, cx)?;
        // It keeps its place and its text while it fades out.
        let shown = window.use_keyed_state("pill-category", cx, |_, _| inspecting);
        let index = shown.update(cx, |shown, _| {
            *shown = inspecting.or(*shown);
            *shown
        })?;
        let category = self.model.series.table.categories.get(index)?.clone();
        window.with_id("pill-parts", |window| {
            let x = animated("x", self.x(index), spring(cx), window, cx);
            let labels = rolling(category, backwards, window, cx);
            let changing = labels.len() > 1;
            let pill = div()
                .relative()
                .px_2()
                .py_0p5()
                .type_px(11., 16.)
                .medium()
                .text_color(theme.primary_foreground)
                .child(backdrop(theme.primary, f32::MAX))
                .children(labels);
            let mut pill = effect(pill).opacity(presence.progress);
            if changing {
                pill = pill.rounded(px(10.)).clip();
            }
            Some(placed(pill, move |size, _, _, _| {
                point(px(x) - size.width / 2., px(0.))
            }))
        })
    }
}

/// The pill's label, and those that it replaced and that are still rolling away. It rolls up when
/// the pill moves to the right and down when it moves to the left.
fn rolling(
    label: SharedString,
    backwards: bool,
    window: &mut Window,
    cx: &mut App,
) -> Vec<AnyElement> {
    let still = motion::reduced_motion(cx);
    let travel = if still {
        0.
    } else if backwards {
        -10.
    } else {
        10.
    };
    let swap = if still { APPEAR } else { motion::SPRING_SWAP };
    let present = motion::presence_list("labels", &[label], swap, swap, window, cx);
    let labels = present.into_iter().map(|label| {
        let (open, initial) = (label.presence.open, label.initial);
        window.with_id(label.key.clone(), |window| {
            // It leaves the way it last came.
            let way = window.use_keyed_state("way", cx, |_, _| travel);
            let way = way.update(cx, |way, _| {
                if open {
                    *way = travel;
                }
                *way
            });
            let (from, to) = (
                if initial { 0. } else { travel },
                if open { 0. } else { -way },
            );
            let y = animated_from("y", from, to, swap, window, cx);
            let opacity = if initial && open {
                1.
            } else {
                label.presence.progress.clamp(0., 1.)
            };
            let element = div()
                .when(!open, |this| this.absolute().left_2().top_0p5())
                .child(text(label.key).nowrap());
            effect(element)
                .opacity(opacity)
                .transform(crate::Transform::new().translate(0., y))
                .into_any_element()
        })
    });
    labels.collect()
}
