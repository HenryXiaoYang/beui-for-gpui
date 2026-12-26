//! The bars. New volumes stretch them to their new length.

use super::Model;
use crate::{
    prelude::*,
    shared::xy::{
        Axis, Inspector, Plan, Reactions, Snap, Way, animated_points, fill, measured, placed,
        rounded_rect, sm,
    },
    vector::{Placement, SvgPath, SvgPathBuilder, drawing},
};
use gpui::{Bounds, size};
use std::rc::Rc;

/// The space between a bar and its neighbour, on each side.
const INSET: f32 = 1.;
const RADIUS: f32 = 4.;

/// The bars of a volume profile with their axes. Goes inside a
/// [`VolumeProfile`](super::VolumeProfile).
#[derive(IntoElement)]
pub struct VolumeProfilePlot {
    height: Pixels,
    axes: bool,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl VolumeProfilePlot {
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {
            height: px(320.),
            axes: true,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Its height without the volumes below it, 320px by default.
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = height.into();
        self
    }

    /// Whether it has prices on the left and volumes below, as it does by default.
    pub fn axes(mut self, axes: bool) -> Self {
        self.axes = axes;
        self
    }
}

/// Anything to show over the bars.
impl ParentElement for VolumeProfilePlot {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for VolumeProfilePlot {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for VolumeProfilePlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let muted = cx.theme().muted_foreground;
        let mut root = div().min_w_0();
        root.style().refine(&self.style);
        let profile = &model.profile;
        if profile.rows.is_empty() {
            return root
                .py_12()
                .flex()
                .justify_center()
                .type_sm()
                .text_color(muted)
                .child(text(model.labels.empty.clone()));
        }
        let wide = sm(window);
        let label = |value: SharedString| {
            let label = div().mono().text_color(muted);
            let label = if wide {
                label.type_xs()
            } else {
                label.type_ratio(11.)
            };
            label.child(text(value).tabular().nowrap())
        };
        let prices = self.axes.then(|| {
            let prices = [1., 0.75, 0.5, 0.25, 0.].map(|along| {
                let range = profile.price_high - profile.price_low;
                let price = (model.format_price)(profile.price_low + range * along);
                (along as f32, price)
            });
            // The widest one makes the room for all.
            let room = prices.clone().map(|(_, price)| label(price).h_0());
            let prices = prices.map(|(along, price)| {
                placed(label(price), move |size, column, _, _| {
                    // Chrome rounds the half pixels here up.
                    let y = column.height * (1. - along) - size.height / 2. + px(0.05);
                    point(column.width - size.width, y)
                })
            });
            div()
                .relative()
                .flex_none()
                .child(div().invisible().children(room))
                .children(prices)
        });
        let volumes = self.axes.then(|| {
            let volumes = [0., profile.largest / 2., profile.largest];
            let volumes = volumes.map(|volume| match volume {
                0. => "0".into(),
                volume => (model.format_volume)(volume),
            });
            div()
                .absolute()
                .left_0()
                .right_0()
                .top_full()
                .mt_2()
                .flex()
                .justify_between()
                .children(volumes.map(label))
        });
        let bars = {
            let model = model.clone();
            measured("bars", move |bounds, window, cx| {
                plot(&model, bounds, window, cx)
            })
        };
        root.when(self.axes, |this| this.pb_6()).child(
            div()
                .flex()
                .h(self.height)
                .min_w_0()
                .gap_3()
                .children(prices)
                .child(
                    div()
                        .relative()
                        .min_w_0()
                        .flex_1()
                        .child(bars.h(self.height))
                        .children(volumes)
                        .children(self.children),
                ),
        )
    }
}

fn plot(
    model: &Rc<Model>,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = *cx.theme();
    model.area.set(Some(bounds));
    let [width, height] = [bounds.size.width, bounds.size.height].map(f32::from);
    let scale = window.scale_factor();
    // beUI's bars are boxes, whose edges are on device pixels.
    let snap = move |y: f32| (y * scale).round() / scale;
    let rows = &model.profile.rows;
    let still = motion::reduced_motion(cx);
    let whole = model.profile.value_area.is_none();
    let open = model.inspection.open;
    let active = model.inspection.active_index.filter(|_| open);

    let lengths = rows.iter().map(|row| Some([row.proportion]));
    let lengths = lengths.collect::<Vec<_>>();
    let way = if still {
        Way::Jump
    } else {
        Way::SpringFromRest
    };
    let lengths = animated_points("lengths", &model.ids, &lengths, way, window, cx);
    let opacity = rows.iter().map(|row| {
        let full = row.is_poc || row.in_value_area || whole;
        Some([if full { 0.9 } else { 0.3 }])
    });
    let opacity = opacity.collect::<Vec<_>>();
    let appear = Plan {
        way: Way::Fade(0.18),
        initial: Some([0.]),
        delay: &|_| 0.,
    };
    let opacity = animated_points("opacity", &model.ids, &opacity, appear, window, cx);
    let lit = (0..rows.len()).map(|index| Some([if active == Some(index) { 1. } else { 0. }]));
    let lit = lit.collect::<Vec<_>>();
    let lit = animated_points("lit", &model.ids, &lit, Way::Fade(0.1), window, cx);

    // One path for all bars that look the same.
    let mut paths: Vec<(SvgPathBuilder, Hsla)> = Vec::new();
    let mut lights = Vec::new();
    let all = rows.iter().zip(lengths).zip(opacity).zip(lit);
    for (((row, length), opacity), lit) in all {
        let (top, bottom) = (row.top * height, (row.top + row.height) * height);
        let (Some([length]), Some([opacity]), Some([lit])) = (length, opacity, lit) else {
            continue;
        };
        let color = if row.is_poc {
            model.poc_color
        } else {
            model.color
        };
        let color = color.opacity(opacity);
        let (from, to) = (snap(top + INSET), snap(bottom - INSET));
        if to > from && length > 0. {
            let at = match paths.iter().position(|(_, known)| *known == color) {
                Some(at) => at,
                None => {
                    paths.push((SvgPath::builder(), color));
                    paths.len() - 1
                }
            };
            let path = std::mem::take(&mut paths[at].0);
            paths[at].0 = bar(path, [from, to], length * width, length);
        }
        if lit > 0. {
            lights.push((
                [snap(top), snap(bottom)],
                theme.foreground.opacity(0.05 * lit),
            ));
        }
    }
    let marks = drawing(move |bounds, window, _| {
        let block = |x: f32, from: f32, w: f32, to: f32| Bounds {
            origin: bounds.origin + point(px(x), px(from)),
            size: size(px(w), px(to - from)),
        };
        for along in [0., 0.25, 0.5, 0.75, 1.] {
            let x = snap(width * along);
            let line = gpui::fill(block(x, 0., 1., height), alpha(theme.border, 0.6));
            window.paint_quad(line);
        }
        let at = Placement::at(bounds.origin, 1.);
        for (path, color) in paths {
            path.build().fill(at, color, window);
        }
        for ([from, to], color) in lights {
            window.paint_quad(gpui::fill(block(0., from, width, to), color));
        }
    });
    div()
        .relative()
        .size_full()
        .child(marks.cover())
        .children(marker(model, height, snap, cx))
        .child(inspector(model, bounds, window, cx))
        .into_any_element()
}

/// Adds a bar with a round end, which `stretch` makes shorter with the bar.
fn bar(path: SvgPathBuilder, [top, bottom]: [f32; 2], length: f32, stretch: f32) -> SvgPathBuilder {
    let ry = RADIUS.min((bottom - top) / 2.);
    let rx = ry * stretch;
    path.move_to(0., top)
        .line_to(length - rx, top)
        .arc_to(rx, ry, false, true, [length, top + ry])
        .line_to(length, bottom - ry)
        .arc_to(rx, ry, false, true, [length - rx, bottom])
        .line_to(0., bottom)
        .close()
}

/// The dashed line through the point of control, and what it is called.
fn marker(model: &Model, height: f32, snap: impl Fn(f32) -> f32, cx: &App) -> Option<AnyElement> {
    let theme = *cx.theme();
    let row = &model.profile.rows[model.profile.poc?];
    let (top, bottom) = (
        snap(row.top * height),
        snap((row.top + row.height) * height),
    );
    let middle = snap((row.top + row.height / 2.) * height) - top;
    let color = model.poc_color;
    let badge = div()
        .relative()
        .child(
            drawing(move |bounds, window, _| {
                let [w, h] = [bounds.size.width, bounds.size.height].map(f32::from);
                rounded_rect(SvgPath::builder(), [0., 0., w, h], [h / 2.; 2])
                    .build()
                    .fill(Placement::at(bounds.origin, 1.), theme.background, window);
            })
            .cover(),
        )
        .px_1p5()
        .py(px(1.))
        .mono()
        .type_px(11., 11.)
        .medium()
        .text_color(theme.foreground)
        .child(text(model.labels.poc_badge.clone()).nowrap());
    let line = drawing(move |bounds, window, _| {
        let width = f32::from(bounds.size.width);
        let (dash, gap) = dashes(width);
        let mut x = 0.;
        while x < width {
            let dash = Bounds {
                origin: bounds.origin + point(px(x), px(middle)),
                size: size(px(dash.min(width - x)), px(1.)),
            };
            window.paint_quad(gpui::fill(dash, color));
            x += f32::from(dash.size.width) + gap;
        }
    });
    Some(
        div()
            .absolute()
            .left_0()
            .right_0()
            .top(px(top))
            .h(px(bottom - top))
            .overflow_hidden()
            .child(line.cover())
            .child(placed(badge, |badge, bin, _, _| {
                let y = bin.height / 2. + px(1.) - badge.height / 2.;
                point(bin.width - badge.width, y)
            }))
            .into_any_element(),
    )
}

/// The dashes and gaps of a `1px dashed` border as Chromium draws it, which ends with a dash.
fn dashes(length: f32) -> (f32, f32) {
    let (dash, gap) = (3., 2.);
    let count = ((length + gap) / (dash + gap)).floor();
    let gap_for = |count: f32| (length - count * dash) / (count - 1.);
    if count < 2. {
        return (dash, gap);
    }
    let (wide, narrow) = (gap_for(count), gap_for(count + 1.));
    let best = if narrow <= 0. || (wide - gap).abs() < (narrow - gap).abs() {
        wide
    } else {
        narrow
    };
    (dash, best)
}

fn inspector(
    model: &Rc<Model>,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let active = model.inspection.active_index;
    let row = &model.profile.rows[active.unwrap_or(0)];
    let picked = model.clone();
    let inspector = Inspector {
        count: model.ids.len(),
        active,
        label: fill(&model.labels.inspect, &[("label", &model.label)]),
        value_text: model.describe(row),
        rest: 0,
        snap: Snap::At(Rc::new(move |along| picked.profile.row_at(along))),
        axis: Axis::Y,
        click_holds: true,
        ring_offset: 4.,
    };
    let ids = model.ids.clone();
    let (inspection, opening) = (model.inspection.clone(), model.inspection.clone());
    let reactions = Reactions {
        inspect: Rc::new(move |index, window, cx| {
            inspection.set_active(ids.get(index).cloned(), window, cx);
        }),
        set_open: Rc::new(move |open, cx| opening.set_open(open, cx)),
    };
    inspector.over(bounds, reactions, window, cx)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dashed_line_ends_with_a_dash() {
        for length in [40f32, 503., 511.5] {
            let (dash, gap) = dashes(length);
            let count = (length + gap) / (dash + gap);
            assert!((count - count.round()).abs() < 1e-3, "{length}");
            assert!((gap - 2.).abs() < 0.5, "{length}: {gap}");
        }
        assert_eq!(dashes(4.), (3., 2.));
    }
}
