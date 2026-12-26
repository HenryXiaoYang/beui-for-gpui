//! The space for the drawing, and its axes.

use super::{
    Hot, Model, PriceTargetFanCursor, PriceTargetFanHistory, PriceTargetFanNow,
    PriceTargetFanTargets, PriceTargetFanTooltip, dollars,
    model::{BOTTOM, HEIGHT, LEFT, TOP, Under, WIDTH},
};
use crate::{
    format::to_fixed,
    prelude::*,
    shared::xy::{Placed, fill, measured, placed},
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{Bounds, CursorStyle, FontWeight, Role, linear_color_stop, linear_gradient};
use jiff::civil::Date;

/// Holds the drawing of a price target fan and, on top of it, the tooltip. Its children replace
/// these. Goes inside a [`PriceTargetFan`](super::PriceTargetFan).
#[derive(IntoElement)]
pub struct PriceTargetFanPlot {
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl PriceTargetFanPlot {
    /// Holds a [`PriceTargetFanSvg`] and a [`PriceTargetFanTooltip`], until it gets children.
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }
}

impl ParentElement for PriceTargetFanPlot {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for PriceTargetFanPlot {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for PriceTargetFanPlot {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut plot = div().relative();
        plot.style().refine(&self.style);
        if self.children.is_empty() {
            plot.child(PriceTargetFanSvg::new())
                .child(PriceTargetFanTooltip::new())
        } else {
            plot.children(self.children)
        }
    }
}

/// The drawing, which takes the pointer. Its children are the layers from bottom to top, by
/// default all there are. Goes inside a [`PriceTargetFanPlot`].
#[derive(IntoElement)]
pub struct PriceTargetFanSvg {
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl PriceTargetFanSvg {
    /// Draws the axes, the history, the targets, the last trade and the cursor, until it gets
    /// children.
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }
}

impl ParentElement for PriceTargetFanSvg {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for PriceTargetFanSvg {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for PriceTargetFanSvg {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let (mean, current) = (dollars(model.targets[1].price), dollars(model.current));
        let name = [
            ("label", model.label.as_ref()),
            ("mean", &mean),
            ("current", &current),
        ];
        let name = fill(&model.labels.chart, &name);
        let (moving, leaving) = (model.clone(), model.clone());
        let mut svg = div()
            .id("svg")
            .role(Role::Group)
            .aria_label(name)
            .relative()
            .w_full()
            .aspect_ratio(WIDTH / HEIGHT);
        svg.style().refine(&self.style);
        svg.cursor(CursorStyle::Crosshair)
            .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
            .on_mouse_move(move |event, window, cx| {
                let Some(bounds) = moving.plot.get(cx).filter(|bounds| !bounds.is_empty()) else {
                    return;
                };
                let at = event.position - bounds.origin;
                let at = [
                    at.x / bounds.size.width * WIDTH,
                    at.y / bounds.size.height * HEIGHT,
                ];
                let hot = match moving.geometry.under(at) {
                    Under::Day(index) => Some(Hot::Day(index)),
                    Under::Target(index) => Some(Hot::Target(index)),
                    Under::Nothing => None,
                };
                moving.inspect(hot, window, cx);
            })
            .on_hover(move |hovered, window, cx| {
                if !hovered {
                    leaving.inspect(None, window, cx);
                }
            })
            .child(model.plot.probe())
            .map(|this| {
                if self.children.is_empty() {
                    this.child(PriceTargetFanAxes::new())
                        .child(PriceTargetFanHistory::new())
                        .child(PriceTargetFanTargets::new())
                        .child(PriceTargetFanNow::new())
                        .child(PriceTargetFanCursor::new())
                } else {
                    this.children(self.children)
                }
            })
    }
}

/// Where the drawing's units are in a layer's box, whose height is rounded.
pub(super) fn placement(bounds: Bounds<Pixels>) -> Placement {
    Placement::at(bounds.origin, f32::from(bounds.size.width) / WIDTH)
}

/// A line of text in the drawing, by its baseline.
pub(super) struct Line {
    pub text: SharedString,
    pub at: [f32; 2],
    /// Where in the text `at` is: 0 at its start, 1 at its end.
    pub anchor: f32,
    pub size: f32,
    pub weight: FontWeight,
    pub color: Hsla,
}

impl Line {
    /// `scale` is how large a unit is.
    pub fn place(self, scale: f32) -> Placed {
        // The mono font's own line: how far up it reaches, and how high it is.
        const ASCENT: f32 = 1.02;
        const HEIGHT: f32 = 1.32;
        let size = self.size * scale;
        let line = div()
            .mono()
            .type_px(size, size * HEIGHT)
            .font_weight(self.weight)
            .text_color(self.color)
            .child(text(self.text).tabular().nowrap());
        let [x, y] = self.at.map(|at| at * scale);
        let anchor = self.anchor;
        placed(line, move |natural, _, _, _| {
            point(px(x) - natural.width * anchor, px(y - size * ASCENT))
        })
    }
}

/// A line from the top of the drawing to its bottom that comes out of nothing. `x` and the dashes
/// are in the drawing's units.
pub(super) fn upright(x: f32, dash: Option<f32>, color: Hsla, at: Placement, window: &mut Window) {
    let height = HEIGHT - BOTTOM - TOP;
    let shown = height * 0.45;
    let alpha = |y: f32| color.opacity((y / shown).min(1.));
    let mut pieces = Vec::new();
    match dash {
        Some(dash) => {
            let mut y = 0.;
            while y < height {
                pieces.push([y, (y + dash).min(height)]);
                y += dash * 2.;
            }
        }
        None => pieces.extend([[0., shown], [shown, height]]),
    }
    for [from, to] in pieces {
        let (top, bottom) = (TOP + from, TOP + to);
        let path = SvgPath::builder()
            .move_to(x - 0.5, top)
            .line_to(x + 0.5, top)
            .line_to(x + 0.5, bottom)
            .line_to(x - 0.5, bottom)
            .close()
            .build();
        let fade = linear_gradient(
            180.,
            linear_color_stop(alpha(from), 0.),
            linear_color_stop(alpha(to), 1.),
        );
        path.fill(at, fade, window);
    }
}

/// The lines at round prices, the dates, and the mark for now. Goes inside a
/// [`PriceTargetFanSvg`].
#[derive(IntoElement)]
pub struct PriceTargetFanAxes {}

impl PriceTargetFanAxes {
    /// Panics when it is drawn outside a [`PriceTargetFan`](super::PriceTargetFan).
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {}
    }
}

fn month(date: Date) -> SharedString {
    date.strftime("%b %Y").to_string().into()
}

impl RenderOnce for PriceTargetFanAxes {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let theme = *cx.theme();
        let geometry = &model.geometry;
        let line = |text: SharedString, at: [f32; 2], anchor: f32| Line {
            text,
            at,
            anchor,
            size: 9.,
            weight: FontWeight::NORMAL,
            color: theme.muted_foreground,
        };
        let mut lines: Vec<_> = geometry
            .grid
            .iter()
            .map(|(price, y)| {
                let price = to_fixed(*price, geometry.decimals);
                line(price.into(), [LEFT - 8., y + 3.], 1.)
            })
            .collect();
        let days = &model.history;
        let mut date = |x: f32, name: SharedString, anchor: f32| {
            lines.push(line(name, [x, HEIGHT - 8.], anchor));
        };
        if let Some((first, _)) = days.first() {
            let name = model.start.clone().unwrap_or_else(|| month(*first));
            date(geometry.days[0], name, 0.);
        }
        if days.len() > 2 {
            let middle = days.len() / 2;
            let name = model
                .middle
                .clone()
                .unwrap_or_else(|| month(days[middle].0));
            date(geometry.days[middle], name, 0.5);
        }
        let horizon = &model.labels.horizon;
        date(geometry.now[0], model.labels.now.clone(), 0.5);
        date(
            geometry.end,
            model.horizon.as_ref().unwrap_or(horizon).clone(),
            0.5,
        );
        measured("axes", move |bounds, _, _| {
            let scale = placement(bounds).scale;
            let drawing = drawing(move |bounds, window, _| {
                let at = placement(bounds);
                let geometry = &model.geometry;
                for (_, y) in &geometry.grid {
                    let path = SvgPath::builder()
                        .move_to(LEFT, *y)
                        .line_to(geometry.end, *y)
                        .build();
                    path.stroke(Stroke::new(1.).dash(2., 5., 0.), at, theme.border, window);
                }
                upright(geometry.now[0], Some(3.), theme.border_strong, at, window);
            });
            div()
                .size_full()
                .relative()
                .child(drawing.cover())
                .children(lines.into_iter().map(|line| line.place(scale)))
                .into_any_element()
        })
        .cover()
    }
}
