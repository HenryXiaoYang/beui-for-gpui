//! The lines, with a dot for every rank. The curves, the dots and the names at the end all follow
//! the same points.

use super::{
    Model,
    model::{LEFT, RIGHT, WIDTH, path, touches},
    point::{self, FADE, dot},
};
use crate::{
    interaction::focus_visible,
    prelude::*,
    shared::xy::{Plan, Way, animated_points, data_table, fill, measured, placed},
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{Bounds, ContentMask, FocusHandle, FontWeight, HoverListenerMode, Role, ScrollHandle};
use std::rc::Rc;

/// The least room for a period. A plot with more than fit scrolls.
const PERIOD: f32 = 64.;
/// The longest name at the end of a line, and what is left of a longer one.
const NAME: (usize, usize) = (12, 11);
/// How far an arrow key scrolls.
const SCROLL: f32 = 40.;

/// Chrome rounds the half pixels in the places of these texts up.
const NUDGE: f32 = 0.25;

type Points = Vec<Option<[f32; 2]>>;

/// The ranks of a bump chart. It scrolls when it is narrower than what it shows. Goes inside a
/// [`BumpChart`](super::BumpChart).
#[derive(IntoElement)]
pub struct BumpChartPlot {
    style: StyleRefinement,
}

impl BumpChartPlot {
    /// Needs no data of its own: it draws the ranks of the [`BumpChart`](super::BumpChart) around
    /// it, and panics when it is drawn outside of one.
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

impl Styled for BumpChartPlot {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

struct Scroll {
    focus: FocusHandle,
    handle: ScrollHandle,
}

impl RenderOnce for BumpChartPlot {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let model = Model::of_part();
        let data = &model.data;
        if data.periods.is_empty() || data.ranks.is_empty() {
            let mut empty = div()
                .py_16()
                .flex()
                .justify_center()
                .type_sm()
                .text_color(theme.muted_foreground)
                .child(text(model.labels.empty.clone()).id("empty"));
            empty.style().refine(&self.style);
            return empty.into_any_element();
        }
        let scroll = window.use_keyed_state("scroll", cx, |_, cx| Scroll {
            focus: cx.focus_handle().tab_stop(true),
            handle: ScrollHandle::new(),
        });
        let (focus, handle) = {
            let scroll = scroll.read(cx);
            (scroll.focus.clone(), scroll.handle.clone())
        };
        let ringed = focus_visible("plot-ring", &focus, window, cx);
        let width = WIDTH.max(data.periods.len() as f32 * PERIOD);
        let table = {
            let headers = [model.labels.series.clone()].into_iter();
            let headers = headers.chain(data.periods.iter().cloned()).collect();
            let caption = fill(&model.labels.caption, &[("label", &model.label)]);
            let model = model.clone();
            data_table("data", caption, headers, move || {
                let rows = model.data.rows.iter().map(|row| {
                    let ranks = row.ranks.iter().map(|rank| match rank {
                        Some(rank) => rank.to_string().into(),
                        None => model.labels.no_data.clone(),
                    });
                    [row.name.clone()].into_iter().chain(ranks).collect()
                });
                rows.collect()
            })
        };
        let chart = {
            let (model, handle) = (model.clone(), handle.clone());
            measured("chart", move |bounds, window, cx| {
                plot(&model, bounds, &handle, window, cx)
            })
            .min_w(px(width))
            .aspect_ratio(WIDTH / data.height)
        };
        let keys = handle.clone();
        let mut root = div()
            .id("plot")
            .role(Role::Region)
            .aria_label(fill(&model.labels.plot, &[("label", &model.label)]))
            .track_focus(&focus)
            .track_scroll(&handle)
            .overflow_x_scroll()
            .rounded_lg()
            .on_key_down(move |event, window, cx| {
                let by = match event.keystroke.key.as_str() {
                    "left" => SCROLL,
                    "right" => -SCROLL,
                    _ => return,
                };
                let furthest = -keys.max_offset().x;
                let mut offset = keys.offset();
                offset.x = (offset.x + px(by)).max(furthest).min(px(0.));
                if offset != keys.offset() {
                    keys.set_offset(offset);
                    cx.stop_propagation();
                    window.refresh();
                }
            })
            .child(chart);
        root.style().refine(&self.style);
        div()
            .relative()
            .min_w_0()
            .child(root)
            .child(table)
            .when(ringed, |this| {
                let ring = div().absolute().inset(px(-2.)).rounded(px(10.));
                this.child(ring.border_2().border_color(theme.ring))
            })
            .into_any_element()
    }
}

fn plot(
    model: &Rc<Model>,
    bounds: Bounds<Pixels>,
    scroll: &ScrollHandle,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = *cx.theme();
    let data = &model.data;
    let scale = f32::from(bounds.size.width) / WIDTH;
    let still = motion::reduced_motion(cx);
    let way = if still { Way::Jump } else { Way::Spring };
    let points: Vec<Points> = (data.rows.iter())
        .map(|row| {
            let ranks = row.ranks.iter().enumerate();
            let targets = ranks.map(|(i, rank)| rank.map(|rank| [data.x(i), data.y(rank)]));
            let targets: Points = targets.collect();
            let id = row.id.clone();
            animated_points(id, &data.keys, &targets, Plan::from(way), window, cx)
        })
        .collect();

    let levels = data.ranks.iter().fold(SvgPath::builder(), |path, rank| {
        let y = data.y(*rank) * scale;
        path.move_to(LEFT * scale, y)
            .line_to((WIDTH - RIGHT) * scale, y)
    });
    let levels = drawing(move |bounds, window, _| {
        let dashed = Stroke::new(scale).dash(2. * scale, 5. * scale, 0.);
        let at = Placement::at(bounds.origin, 1.);
        levels.build().stroke(dashed, at, theme.border, window);
    });
    let periods = data.periods.iter().enumerate().map(|(index, period)| {
        let (x, y) = (data.x(index) * scale, (data.height - 8.) * scale);
        let label = div()
            .mono()
            .type_ratio(11. * scale)
            .text_color(theme.muted_foreground)
            .child(text(period.clone()).nowrap());
        placed(label, move |size, _, window, _| {
            let y = px(y + NUDGE) - baseline(crate::font::MONO, 11. * scale, window);
            point(px(x) - size.width / 2., y)
        })
    });
    // What the plot is scrolled to, with room for the width of a line.
    let view = scroll.bounds();
    let along = |x: Pixels, room: f32| (f32::from(x - bounds.left()) + room) / scale;
    let seen = (along(view.left(), -8.), along(view.right(), 8.));
    let rows = points.iter().enumerate();
    let lines: Vec<_> = rows
        .map(|(index, points)| {
            window.with_id(("line", index), |window| {
                line(model, index, points, scale, seen, window, cx)
            })
        })
        .collect();
    let mut dots = Vec::new();
    for (series, (row, points)) in data.rows.iter().zip(&points).enumerate() {
        let ranked = row.ranks.iter().zip(points).enumerate();
        let ranked: Vec<_> = ranked
            .filter_map(|(period, (rank, at))| {
                let at = (*at)?.map(|at| at * scale - point::SIZE / 2.);
                Some((period, (*rank)?, point(px(at[0]), px(at[1]))))
            })
            .collect();
        let focused = model.state.read(cx).focused.clone();
        let focused = focused.filter(|(id, _)| *id == row.id);
        let focused = focused.and_then(|(_, period)| period);
        let used = |(period, _, at): &(usize, u32, gpui::Point<Pixels>)| {
            point::shows(bounds.origin + *at, scroll)
                || focused.as_ref() == Some(&data.keys[*period])
        };
        let mut of_row = Vec::new();
        for (place, (period, rank, at)) in ranked.iter().copied().enumerate() {
            // Tab goes to the neighbours of these, and from one series to the ends of another.
            let around = &ranked[place.saturating_sub(1)..ranked.len().min(place + 2)];
            // A screen reader only finds what is there.
            let near = around.len() < 3 || around.iter().any(used) || window.is_a11y_active();
            let (name, before) = &data.keys[period];
            let id = ElementId::named_usize(format!("{}/{name}", row.id), *before);
            let dot = window.with_id(id.clone(), |window| {
                let (which, origin) = ((series, period), bounds.origin + at);
                dot(model, which, rank, origin, near, scroll, window, cx)
            });
            of_row.extend(dot.map(|dot| placed(div().id(id).child(dot), move |_, _, _, _| at)));
        }
        let opacity = animated(row.id.clone(), dimming(model, &row.id), FADE, window, cx);
        dots.push(effect(div().cover().children(of_row)).opacity(opacity));
    }

    let (hover, leave) = (model.clone(), model.clone());
    div()
        .id("surface")
        .role(Role::Image)
        .aria_label(format!("{}. {}", model.label, model.labels.description))
        .relative()
        .size_full()
        .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
        .on_mouse_move(move |event, window, cx| {
            let at = (event.position - bounds.origin).map(|at| f32::from(at) / scale);
            let row = row_at(&hover, &points, [at.x, at.y], scale, window);
            hover.hover(row.map(|row| hover.data.rows[row].id.clone()), cx);
        })
        .on_hover(move |over, _, cx| {
            if !over {
                leave.hover(None, cx);
            }
        })
        .child(levels.cover())
        .children(periods)
        .children(
            lines
                .into_iter()
                .flat_map(|(line, name)| [Some(line), name].into_iter().flatten()),
        )
        .children(dots)
        .into_any_element()
}

/// The series under the pointer: the uppermost dot, or else the uppermost line or name.
fn row_at(
    model: &Model,
    points: &[Points],
    at: [f32; 2],
    scale: f32,
    window: &Window,
) -> Option<usize> {
    let reach = point::SIZE / 2. / scale;
    let on_dot = |points: &Points| {
        let mut dots = points.iter().flatten();
        dots.any(|[x, y]| (at[0] - x).abs() <= reach && (at[1] - y).abs() <= reach)
    };
    if let Some(row) = points.iter().rposition(on_dot) {
        return Some(row);
    }
    points.iter().enumerate().rposition(|(row, points)| {
        let on_name = points.last().copied().flatten().is_some_and(|[x, y]| {
            let mut style = window.text_style();
            style.font_family = crate::font::SANS.into();
            style.font_weight = FontWeight::MEDIUM;
            let name = end_name(&model.data.rows[row].name);
            let run = style.to_run(name.len());
            let width = window
                .text_system()
                .shape_line(name.into(), px(11.), &[run], None)
                .width;
            (x + 18.0..=x + 18. + f32::from(width)).contains(&at[0]) && (at[1] - y).abs() <= 7.
        });
        on_name || touches(points, at)
    })
}

/// What of a name fits at the end of its line.
fn end_name(name: &str) -> String {
    if name.chars().count() <= NAME.0 {
        return name.to_owned();
    }
    let short: String = name.chars().take(NAME.1).collect();
    short + "…"
}

/// How far below the top of a line of text its baseline is.
fn baseline(family: &'static str, size: f32, window: &Window) -> Pixels {
    let system = window.text_system();
    let font = system.resolve_font(&gpui::font(family));
    let (ascent, descent) = (
        system.ascent(font, px(size)),
        system.descent(font, px(size)).abs(),
    );
    (px(size * 1.5) + ascent - descent) / 2.
}

/// How opaque a series is.
fn dimming(model: &Model, id: &SharedString) -> f32 {
    if model.is_dimmed(id) { 0.22 } else { 1. }
}

/// One series, which draws in from the middle, and its name.
fn line(
    model: &Model,
    index: usize,
    points: &Points,
    scale: f32,
    seen: (f32, f32),
    window: &mut Window,
    cx: &mut App,
) -> (AnyElement, Option<AnyElement>) {
    let row = &model.data.rows[index];
    let still = motion::reduced_motion(cx);
    let opacity = animated_from("opacity", 0., dimming(model, &row.id), FADE, window, cx);
    let glow = if model.is_highlighted(&row.id) {
        0.16
    } else {
        0.
    };
    let glow = animated("glow", glow, FADE, window, cx);
    let draw = Transition::tween(0.28, Ease::OUT).delay(index.min(4) as f32 * 0.025);
    let from = if still { 1. } else { 0. };
    let drawn = animated_from("drawn", from, 1., draw, window, cx);
    let curve = path(points, scale, seen);
    let color = row.color;
    let line = drawing(move |bounds, window, _| {
        let mask = ContentMask {
            bounds: Bounds {
                origin: bounds.origin + point(bounds.size.width * ((1. - drawn) / 2.), px(0.)),
                size: size(bounds.size.width * drawn, bounds.size.height),
            },
        };
        window.with_content_mask(Some(mask), |window| {
            let at = Placement::at(bounds.origin, 1.);
            for (width, strength) in [(2., opacity), (5., opacity * glow)] {
                if strength > 0. {
                    let stroke = Stroke::new(width * scale);
                    curve.stroke(stroke, at, color.opacity(strength), window);
                }
            }
        });
    });
    let name = points.last().copied().flatten().map(|[x, y]| {
        let name = div()
            .type_ratio(11. * scale)
            .medium()
            .text_color(color.opacity(opacity))
            .child(text(end_name(&row.name)).nowrap());
        placed(name, move |size, _, _, _| {
            let x = (x + 18.) * scale;
            point(px(x), px(y * scale + NUDGE) - size.height / 2.)
        })
        .into_any_element()
    });
    (line.cover().into_any_element(), name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_names_are_cut() {
        assert_eq!(end_name("Twelve chars"), "Twelve chars");
        assert_eq!(end_name("Thirteen char"), "Thirteen ch…");
        assert_eq!(end_name("ÄÄÄÄÄÄÄÄÄÄÄÄÄ"), "ÄÄÄÄÄÄÄÄÄÄÄ…");
    }
}
