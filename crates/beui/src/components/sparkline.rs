//! Sparkline.

pub use crate::shared::xy::{XYChartLabels, XYCurve as SparklineCurve};

use crate::{
    format::{NumberFormat, to_fixed},
    number::NumberTicker,
    palette,
    prelude::*,
    shared::xy::{
        Area, Axis, Format, Inspector, LAST, PathPoint, Reactions, Snap, Way, animated_points,
        drawable, fill, measured, paint_line, resized, spring,
    },
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{Bounds, Entity, Role};
use std::{rc::Rc, time::Duration};

/// The space around the line, for its round ends and the dot.
const PAD: f32 = 3.;
/// The line height of the readout: Tailwind's `leading-tight`.
const TIGHT: f32 = 1.25;

/// Whether the space below a [`Sparkline`] is filled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SparklineVariant {
    /// Only the line, nothing below it.
    #[default]
    Line,
    /// Fills down to the bottom edge, with a color that fades out.
    Area,
}

/// The sparkline's texts, for translation. Names in braces are filled in.
#[derive(Clone, Debug, PartialEq)]
pub struct SparklineMessages {
    /// Name of an [`interactive`](Sparkline::interactive) sparkline's control for screen readers,
    /// "{label}: inspect samples" by default.
    pub inspect: SharedString,
    /// Names a sample without a label, "Sample {index}" by default. The first one is 1.
    pub sample: SharedString,
    /// Spoken for the inspected sample, "{name}: {value}" by default.
    pub sample_value: SharedString,
    /// Spoken after the sparkline's label, "from {first} to {last}" by default.
    pub range: SharedString,
    /// Spoken when the last sample is higher than the first, "up {percent}%" by default.
    pub up: SharedString,
    /// Spoken when the last sample is lower than the first, "down {percent}%" by default.
    pub down: SharedString,
    /// Texts that all charts share, of which this uses `no_data` in the readout and `missing` for
    /// screen readers.
    pub chart: XYChartLabels,
}

impl Default for SparklineMessages {
    fn default() -> Self {
        Self {
            inspect: "{label}: inspect samples".into(),
            sample: "Sample {index}".into(),
            sample_value: "{name}: {value}".into(),
            range: "from {first} to {last}".into(),
            up: "up {percent}%".into(),
            down: "down {percent}%".into(),
            chart: XYChartLabels::default(),
        }
    }
}

/// A trend as small as a line of text, for tables and cards. New values move the line and the dot
/// at its end. As wide as its container.
///
/// ```
/// # use beui::{prelude::*, sparkline::Sparkline};
/// Sparkline::new("revenue", "Revenue, last 5 days", [12., 14., 11., 18., 21.])
///     .color(rgb(0x2563eb))
///     .show_delta(true);
/// ```
#[derive(IntoElement)]
pub struct Sparkline {
    id: ElementId,
    label: SharedString,
    data: Vec<Option<f64>>,
    labels: Vec<SharedString>,
    variant: SparklineVariant,
    curve: SparklineCurve,
    color: Option<Hsla>,
    height: f32,
    stroke_width: f32,
    show_delta: bool,
    invert_delta: bool,
    interactive: bool,
    format_value: Format,
    messages: SparklineMessages,
    style: StyleRefinement,
}

impl Sparkline {
    /// `label` says what `data` is, such as "Revenue, last 30 days", for assistive technology.
    /// `None` and what isn't a finite number leave a gap. Each pixel shows the highest and the
    /// lowest of its values, so thousands are fine.
    pub fn new<V: Into<Option<f64>>>(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        data: impl IntoIterator<Item = V>,
    ) -> Self {
        let data = data.into_iter().map(Into::into);
        Self {
            id: id.into(),
            label: label.into(),
            data: data.map(|value| value.filter(drawable)).collect(),
            labels: Vec::new(),
            variant: SparklineVariant::default(),
            curve: SparklineCurve::default(),
            color: None,
            height: 32.,
            stroke_width: 1.5,
            show_delta: false,
            invert_delta: false,
            interactive: false,
            format_value: Rc::new(|value| NumberFormat::new().max_decimals(2).format(value).into()),
            messages: SparklineMessages::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Names the samples in order, such as with their dates. They only show when it is
    /// [`interactive`](Self::interactive).
    pub fn labels<L: Into<SharedString>>(mut self, labels: impl IntoIterator<Item = L>) -> Self {
        self.labels = labels.into_iter().map(Into::into).collect();
        self
    }

    /// Whether to fill the space below the line. [`SparklineVariant::Line`] by default, which
    /// doesn't.
    pub fn variant(mut self, variant: SparklineVariant) -> Self {
        self.variant = variant;
        self
    }

    /// How samples are joined, smoothly by default.
    pub fn curve(mut self, curve: SparklineCurve) -> Self {
        self.curve = curve;
        self
    }

    /// Color of the line, its dot and what is below it. The color of the text around it by default.
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// How tall the line's box is, 32px by default.
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = height.into().into();
        self
    }

    /// How thick the line is, 1.5px by default.
    pub fn stroke_width(mut self, width: impl Into<Pixels>) -> Self {
        self.stroke_width = f32::from(width.into());
        self
    }

    /// Says in percent how the last sample compares to the first.
    pub fn show_delta(mut self, show_delta: bool) -> Self {
        self.show_delta = show_delta;
        self
    }

    /// Colors a fall green and a rise red, for what is better when it is low. Does nothing without
    /// [`show_delta`](Self::show_delta).
    pub fn invert_delta(mut self, invert_delta: bool) -> Self {
        self.invert_delta = invert_delta;
        self
    }

    /// Reads out single samples to the pointer and the arrow keys. It is one stop for Tab then.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    /// Writes values in the readout and for assistive technology. Up to two decimals by default.
    pub fn format_value<S: Into<SharedString>>(
        mut self,
        format: impl Fn(f64) -> S + 'static,
    ) -> Self {
        self.format_value = Rc::new(move |value| format(value).into());
        self
    }

    /// Its texts in another language, for the readout and screen readers. English by default.
    pub fn messages(mut self, messages: SparklineMessages) -> Self {
        self.messages = messages;
        self
    }
}

/// Styles the line together with its readout and badge.
impl Styled for Sparkline {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// How the last sample compares to the first.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Change {
    first: f64,
    last: f64,
    /// Not known when the first is zero.
    percent: Option<f64>,
}

impl Change {
    fn new(data: &[Option<f64>]) -> Option<Self> {
        let first = data.iter().copied().flatten().next()?;
        let last = data.iter().copied().flatten().next_back()?;
        let percent = (first != 0.).then(|| (last - first) / first.abs() * 100.);
        Some(Self {
            first,
            last,
            percent,
        })
    }

    /// 1 for up, -1 for down, and 0 for a change that would read as none.
    fn trend(&self) -> i8 {
        match self.percent {
            Some(percent) if percent >= 0.05 => 1,
            Some(percent) if percent <= -0.05 => -1,
            _ => 0,
        }
    }
}

struct State {
    active: Option<usize>,
    open: bool,
}

/// What the line needs, once its width is known.
struct Line {
    data: Vec<Option<f64>>,
    variant: SparklineVariant,
    curve: SparklineCurve,
    color: Hsla,
    height: f32,
    stroke_width: f32,
    /// The sample that has the dot.
    dot: Option<usize>,
    inspecting: bool,
    inspector: Option<Inspector>,
    state: Entity<State>,
}

impl Sparkline {
    fn name(&self, index: usize) -> SharedString {
        let label = self.labels.get(index).cloned();
        label.unwrap_or_else(|| {
            let index = (index + 1).to_string();
            fill(&self.messages.sample, &[("index", &index)])
        })
    }

    /// The whole line in words.
    fn summary(&self, change: Option<Change>) -> SharedString {
        let messages = &self.messages;
        let Some(change) = change else {
            return format!("{}, {}", self.label, messages.chart.missing).into();
        };
        let (first, last) = (
            (self.format_value)(change.first),
            (self.format_value)(change.last),
        );
        let range = fill(&messages.range, &[("first", &first), ("last", &last)]);
        let mut out = format!("{}, {range}", self.label);
        if let (Some(percent), trend @ (1 | -1)) = (change.percent, change.trend()) {
            let template = if trend > 0 {
                &messages.up
            } else {
                &messages.down
            };
            let percent = to_fixed(percent.abs(), 1);
            out.push_str(", ");
            out.push_str(&fill(template, &[("percent", &percent)]));
        }
        out.into()
    }

    fn inspector(&self, active: Option<usize>) -> Inspector {
        let index = active.unwrap_or(self.data.len().saturating_sub(1));
        let value = match self.data.get(index).copied().flatten() {
            Some(value) => (self.format_value)(value),
            None => self.messages.chart.missing.clone(),
        };
        let name = self.name(index);
        Inspector {
            count: self.data.len(),
            active,
            label: fill(&self.messages.inspect, &[("label", &self.label)]),
            value_text: fill(
                &self.messages.sample_value,
                &[("name", &name), ("value", &value)],
            ),
            rest: LAST,
            snap: Snap::Point,
            axis: Axis::X,
            click_holds: false,
            ring_offset: 2.,
        }
    }

    /// The value at the dot, and which sample that is while one is inspected.
    fn readout(
        &self,
        value: Option<f64>,
        inspected: Option<usize>,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let fade = Transition::tween(0.12, Ease::OUT);
        let shown = if inspected.is_some() { 1. } else { 0. };
        let shown = animated("sample", shown, fade, window, cx);
        let color = cx.theme().muted_foreground.opacity(shown);
        let value = match value {
            Some(value) => {
                let written = (self.format_value)(value);
                NumberTicker::new("value", value)
                    // As the owner writes it, with its fractions and units.
                    .format(move |_| written)
                    .start_on_view(false)
                    .duration(Duration::from_millis(200))
                    .stagger(Duration::ZERO)
                    .into_any_element()
            }
            None => text(self.messages.chart.no_data.clone())
                .tabular()
                .into_any_element(),
        };
        // It keeps its line while it is empty.
        let name = inspected.map_or(" ".into(), |index| self.name(index));
        div()
            .flex_none()
            .flex()
            .flex_col()
            .items_end()
            .child(div().mono().type_px(12., 12. * TIGHT).child(value))
            .child(
                div()
                    .h(px(11. * TIGHT))
                    .type_px(11., 11. * TIGHT)
                    .text_color(color)
                    .child(text(name).tabular().nowrap()),
            )
    }

    fn badge(&self, change: Change, cx: &App) -> Option<impl IntoElement + use<>> {
        let theme = *cx.theme();
        let percent = change.percent?;
        let trend = change.trend();
        let good = (trend > 0) != self.invert_delta;
        let (background, color) = match (trend, good) {
            (0, _) => (theme.muted, theme.muted_foreground),
            (_, true) => {
                let color = if theme.dark {
                    palette::EMERALD_400
                } else {
                    palette::EMERALD_600
                };
                (alpha(palette::EMERALD_500, 0.1), color.into())
            }
            (_, false) => {
                let color = if theme.dark {
                    palette::ROSE_400
                } else {
                    palette::ROSE_600
                };
                (alpha(palette::ROSE_500, 0.1), color.into())
            }
        };
        let sign = match trend {
            1 => "+",
            -1 => "−",
            _ => "",
        };
        let label = format!("{sign}{}%", to_fixed(percent.abs(), 1));
        Some(
            div()
                .flex_none()
                .rounded_full()
                .bg(background)
                .px_2()
                .py_0p5()
                .mono()
                .type_ratio(11.)
                .text_color(color)
                .child(text(label).tabular().nowrap()),
        )
    }
}

impl RenderOnce for Sparkline {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let color = self.color.unwrap_or_else(|| window.text_style().color);
        let change = Change::new(&self.data);
        let mut root = div()
            .id(id.clone())
            .flex()
            .w_full()
            .min_w_0()
            .items_center()
            .gap_2();
        root.style().refine(&self.style);
        window.with_id(id, |window| {
            let state = window.use_keyed_state("state", cx, |_, _| State {
                active: None,
                open: false,
            });
            // A sample that was inspected before the data shrank is gone.
            let (active, open) = {
                let state = state.read(cx);
                (state.active.filter(|at| *at < self.data.len()), state.open)
            };
            let interactive = self.interactive && change.is_some();
            let value = |index: Option<usize>| index.and_then(|index| self.data[index]);
            let inspected = active.filter(|_| interactive && open && value(active).is_some());
            let dot = inspected.or_else(|| self.data.iter().rposition(Option::is_some));
            let value = value(dot);
            let readout = interactive.then(|| self.readout(value, inspected, window, cx));
            let badge = change
                .filter(|_| self.show_delta)
                .and_then(|change| self.badge(change, cx));
            let summary = self.summary(change);
            let line = Line {
                inspector: interactive.then(|| self.inspector(active)),
                data: std::mem::take(&mut self.data),
                variant: self.variant,
                curve: self.curve,
                color,
                height: self.height,
                stroke_width: self.stroke_width,
                dot,
                inspecting: inspected.is_some(),
                state,
            };
            root.child(
                div()
                    .id("line")
                    .role(Role::Image)
                    .aria_label(summary)
                    .min_w_0()
                    .flex_1()
                    .child(
                        measured("plot", move |bounds, window, cx| {
                            line.plot(bounds, window, cx)
                        })
                        .h(px(self.height)),
                    ),
            )
            .children(readout)
            .children(badge)
        })
    }
}

impl Line {
    fn plot(self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) -> AnyElement {
        let width = f32::from(bounds.size.width);
        let (height, count) = (self.height, self.data.len());
        // At this size round ends would flatten what is far from zero, so the values fill it.
        let present = || self.data.iter().copied().flatten();
        let low = present().fold(f64::INFINITY, f64::min);
        let high = present().fold(f64::NEG_INFINITY, f64::max);
        let at = |index: usize, value: f64| {
            let along = if count == 1 {
                0.5
            } else {
                index as f32 / (count - 1) as f32
            };
            let y = if high == low {
                height / 2.
            } else {
                PAD + ((high - value) / (high - low)) as f32 * (height - PAD * 2.)
            };
            [PAD + along * (width - PAD * 2.), y]
        };
        let targets = self.data.iter().enumerate();
        let targets: Vec<PathPoint> = targets
            .map(|(index, value)| value.map(|value| at(index, value)))
            .collect();
        let way = if resized(width, window, cx) || motion::reduced_motion(cx) {
            Way::Jump
        } else {
            Way::Spring
        };
        // By position: a live line moves every sample to the left with each new one.
        let keys: Rc<[usize]> = (0..count).collect();
        let points = animated_points("points", &keys, &targets, way, window, cx);
        let dot = self.dot.and_then(|index| targets[index]).map(|[x, y]| {
            let spring = spring(cx);
            let x = animated("dot-x", x, spring, window, cx);
            [x, animated("dot-y", y, spring, window, cx)]
        });
        let background = cx.theme().background;
        let (color, inspecting) = (self.color, self.inspecting);
        let marks = drawing(move |bounds, window, _| {
            let origin = Placement::at(bounds.origin, 1.);
            let area = (self.variant == SparklineVariant::Area).then_some(Area {
                baseline: height,
                strength: 0.3,
            });
            let (curve, width) = (self.curve, self.stroke_width);
            paint_line(&points, curve, width, color, area, origin, window);
            if let Some([x, y]) = dot {
                let radius = if inspecting { 3.5 } else { 2.5 };
                let circle = SvgPath::builder()
                    .move_to(x - radius, y)
                    .arc_to(radius, radius, false, true, [x + radius, y])
                    .arc_to(radius, radius, false, true, [x - radius, y])
                    .close()
                    .build();
                circle.fill(origin, color, window);
                if inspecting {
                    circle.stroke(Stroke::new(2.), origin, background, window);
                }
            }
        });
        let state = self.state;
        let inspector = self.inspector.map(|inspector| {
            let opening = state.clone();
            let reactions = Reactions {
                inspect: Rc::new(move |index, _, cx| {
                    state.update(cx, |state, cx| {
                        if state.active != Some(index) {
                            state.active = Some(index);
                            cx.notify();
                        }
                    });
                }),
                set_open: Rc::new(move |open, cx| {
                    opening.update(cx, |state, cx| {
                        if state.open != open {
                            state.open = open;
                            cx.notify();
                        }
                    });
                }),
            };
            inspector.over(bounds, reactions, window, cx)
        });
        div()
            .relative()
            .size_full()
            .child(marks.cover())
            .children(inspector)
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Modifiers, Render, TestAppContext};

    fn line(data: &[Option<f64>]) -> Sparkline {
        Sparkline::new("line", "Errors", data.iter().copied())
    }

    #[test]
    fn it_says_how_it_went() {
        let summary = |data: &[Option<f64>]| {
            let line = line(data);
            line.summary(Change::new(&line.data)).to_string()
        };
        assert_eq!(
            summary(&[None, Some(8.), Some(f64::NAN), Some(6.), None]),
            "Errors, from 8 to 6, down 25.0%"
        );
        assert_eq!(
            summary(&[Some(-4.), Some(-2.)]),
            "Errors, from -4 to -2, up 50.0%"
        );
        // Nothing to compare with, or too little to tell.
        assert_eq!(summary(&[Some(0.), Some(3.)]), "Errors, from 0 to 3");
        assert_eq!(summary(&[Some(3.)]), "Errors, from 3 to 3");
        assert_eq!(summary(&[]), "Errors, no data");
    }

    #[test]
    fn samples_without_a_label_have_a_number() {
        let line = line(&[Some(1.), Some(2.)]).labels(["Mon"]);
        assert_eq!(
            (line.name(0), line.name(1)),
            ("Mon".into(), "Sample 2".into())
        );
    }

    struct Stage(Vec<f64>, f32);

    impl Render for Stage {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let line = Sparkline::new("line", "Live", self.0.iter().copied())
                .variant(SparklineVariant::Area)
                .show_delta(true)
                .interactive(true);
            div().size_full().child(div().w(px(self.1)).child(line))
        }
    }

    #[gpui::test]
    fn live_data_can_do_anything(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let (stage, cx) = cx.add_window_view(|_, _| Stage(vec![1., 2., 3.], 200.));
        cx.simulate_resize(size(px(3000.), px(100.)));
        let wave = |count: usize| (0..count).map(|i| (i % 7) as f64).collect();
        let data = [
            wave(30),
            wave(20_000),
            wave(1),
            vec![],
            vec![f64::NAN; 9],
            vec![-5.; 9],
            vec![f64::MIN, 0., f64::MAX, f64::INFINITY, 1.],
            wave(2),
        ];
        for width in [200., 0., 40., 3000.] {
            for values in data.clone() {
                stage.update(cx, |stage, cx| {
                    *stage = Stage(values, width);
                    cx.notify();
                });
                for x in [20., 60., 150.] {
                    cx.executor()
                        .advance_clock(std::time::Duration::from_millis(16));
                    cx.update(|window, cx| window.simulate_next_frame(cx));
                    cx.simulate_mouse_move(point(px(x), px(16.)), None, Modifiers::none());
                }
            }
        }
    }
}
