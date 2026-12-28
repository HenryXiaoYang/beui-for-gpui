//! The bands, the bars and their names.

use super::{
    Active, Model,
    model::{Band, Bar, Layout},
};
use crate::{
    interaction::focus_visible,
    prelude::*,
    shared::xy::{fill, in_view, measured},
    vector::{Placement, Stroke, SvgPath, SvgPathBuilder, drawing},
};
use gpui::{Bounds, CursorStyle, FocusHandle, Role, linear_color_stop, linear_gradient};
use std::rc::Rc;

/// The links of a column set off this long after those of the one before.
const COLUMN_DELAY: f32 = 0.12;
const DRAW: f32 = 0.7;
/// Under this height a node is named only in its tooltip and the table.
const NAMED_FROM: f32 = 12.;
const NAME_GAP: f32 = 8.;
/// The average width of a character in the 12px names, for fitting them between the columns.
const CHARACTER: f32 = 6.6;
/// What takes the pointer around a bar, and its smallest height.
const BAR_SLOP: f32 = 4.;
const BAR_HIT: f32 = 24.;
/// Thinner bands take the pointer in this width.
const BAND_HIT: f32 = 8.;
/// Under this width the plot scrolls sideways.
const NARROWEST: f32 = 512.;

/// The nodes and links of a sankey chart, 320px high by default. Goes inside a
/// [`SankeyChart`](super::SankeyChart).
#[derive(IntoElement)]
pub struct SankeyChartPlot {
    show_values: bool,
    style: StyleRefinement,
}

impl SankeyChartPlot {
    /// Writes values under the names. Panics when it is drawn outside a
    /// [`SankeyChart`](super::SankeyChart).
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {
            show_values: true,
            style: StyleRefinement::default(),
        }
    }

    /// Whether each node's value is written under its name where there is room, as it is by
    /// default.
    pub fn show_values(mut self, show_values: bool) -> Self {
        self.show_values = show_values;
        self
    }
}

impl Styled for SankeyChartPlot {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for SankeyChartPlot {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let (leaving, outside) = (model.clone(), model.clone());
        let nodes = fill(&model.labels.nodes, &[("label", &model.label)]);
        let mut plot = div()
            .id("plot")
            .role(Role::Group)
            .aria_label(nodes)
            .relative()
            .h_80()
            .w_full()
            .min_w(px(NARROWEST))
            .child(model.plot.probe());
        plot.style().refine(&self.style);
        if let Some(empty) = &model.empty {
            plot = plot
                .flex()
                .items_center()
                .justify_center()
                .type_sm()
                .text_color(cx.theme().muted_foreground)
                .child(text(empty.clone()));
        }
        let plot = plot
            .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
            .on_hover(move |hovered, window, cx| {
                if !hovered {
                    leaving.leave(window, cx);
                }
            })
            .on_mouse_down_out(move |_, window, cx| {
                if outside.inspection.open {
                    outside.leave(window, cx);
                }
            })
            .child(
                measured("marks", move |bounds, window, cx| {
                    marks(&model, self.show_values, bounds, window, cx)
                })
                .cover(),
            );
        // The padding holds the focus rings that reach past the plot, or the scroller would cut
        // them off.
        div()
            .id("scroller")
            .m(px(-8.))
            .p_2()
            .overflow_x_scroll()
            .restrict_scroll_to_axis()
            .child(plot)
    }
}

#[derive(Default)]
struct Focus {
    /// The node that Tab reaches, if it isn't the first one.
    cursor: Option<SharedString>,
    /// The node that has the keyboard's focus.
    node: Option<(SharedString, FocusHandle)>,
}

fn marks(
    model: &Rc<Model>,
    show_values: bool,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let graph = &model.graph;
    let layout = Rc::new(model.lay_out(bounds.size));
    if layout.bars.is_empty() {
        return div().into_any_element();
    }
    let theme = *cx.theme();
    let reduce = motion::reduced_motion(cx);
    let seen = window.use_keyed_state("seen", cx, |_, _| false);
    let shown = seen.update(cx, |seen, _| {
        *seen |= reduce || in_view(bounds, 0.3, window);
        *seen
    });
    // The first links are drawn then, and all that comes later starts at once.
    let draws_for = if shown { DRAW } else { 0. };
    let entered =
        reduce || motion::elapsed("since", shown, Some(draws_for), window, cx) >= DRAW && shown;
    // Another size is laid out at once. Only new values move things.
    let last_size = window.use_keyed_state("size", cx, |_, _| bounds.size);
    let resized =
        last_size.update(cx, |size, _| std::mem::replace(size, bounds.size)) != bounds.size;

    let handles: Rc<[FocusHandle]> = graph
        .nodes
        .iter()
        .map(|node| {
            let handle = window.use_keyed_state(node.id.clone(), cx, |_, cx| cx.focus_handle());
            handle.read(cx).clone()
        })
        .collect();
    let (cursor, focused) = follow_focus(model, &handles, window, cx);

    let active = model.active();
    let mut lit = vec![active.is_none(); graph.nodes.len()];
    if let Some(Active::Node(index)) = active {
        lit[index] = true;
    }
    let link_lit = |index: usize| match active {
        None => true,
        Some(Active::Link(active)) => active == index,
        Some(Active::Node(node)) => {
            let link = &graph.links[index];
            link.source == node || link.target == node
        }
    };
    for (index, link) in graph.links.iter().enumerate() {
        if active.is_some() && link_lit(index) {
            (lit[link.source], lit[link.target]) = (true, true);
        }
    }

    let fade = |seconds: f32, delay: f32| match reduce {
        true => Transition::NONE,
        false => Transition::tween(seconds, Ease::OUT).delay(if entered { 0. } else { delay }),
    };
    let still = reduce || resized;
    let glide = |spring: Transition| if still { Transition::NONE } else { spring };
    let mut bands = Vec::with_capacity(graph.links.len());
    for (index, link) in graph.links.iter().enumerate() {
        let band = layout.bands[index];
        let [source, target] = [link.source, link.target].map(|node| &graph.nodes[node]);
        let delay = source.depth as f32 * COLUMN_DELAY;
        let opacity = match (active, link_lit(index)) {
            (Some(_), true) => 0.6,
            (Some(_), false) => 0.08,
            (None, _) => 0.32,
        };
        window.with_id((ElementId::from("band"), link.id.clone()), |window| {
            let ends = [band.from[0], band.from[1], band.to[0], band.to[1]];
            let ends = ends.map(|at| at as f32);
            let glide = glide(motion::SPRING_LAYOUT_FROM_REST);
            let from = if reduce { [1., opacity] } else { [0., 0.32] };
            let [length, opacity] = if shown { [1., opacity] } else { from };
            bands.push(Drawn {
                ends: animated("ends", ends, glide, window, cx),
                width: (band.width as f32).max(1.),
                length: animated_from("length", from[0], length, fade(DRAW, delay), window, cx),
                opacity: animated_from("opacity", from[1], opacity, fade(0.16, 0.), window, cx),
                colors: [source.color, target.color],
            });
        });
    }

    let mut bars = Vec::with_capacity(graph.nodes.len());
    let mut names: Vec<(f32, Vec<gpui::Div>)> = Vec::new();
    let mut buttons = Vec::with_capacity(graph.nodes.len());
    for (index, node) in graph.nodes.iter().enumerate() {
        let bar = layout.bars[index];
        let delay = node.depth as f32 * COLUMN_DELAY;
        let (top, height) = (bar.top as f32, (bar.bottom - bar.top) as f32);
        let (opacity, name_opacity) = match (shown, lit[index]) {
            (false, _) => (0., 0.),
            (true, true) => (1., 1.),
            (true, false) => (0.3, 0.35),
        };
        let ringed =
            focused == Some(index) && focus_visible(("ring", index), &handles[index], window, cx);
        window.with_id((ElementId::from("bar"), node.id.clone()), |window| {
            let from = if reduce { opacity } else { 0. };
            let fading = fade(if entered { 0.16 } else { 0.3 }, 0.1 + delay);
            let opacity = animated_from("opacity", from, opacity, fading, window, cx);
            let glide = glide(motion::SPRING_LAYOUT);
            let area = [top, height.max(1.)];
            let [y, h] = [("y", area[0]), ("height", area[1])]
                .map(|(id, to)| animated(id, to, glide, window, cx));
            let area = [bar.x as f32, y, model.node_width, h.max(0.)];
            bars.push((area, node.color.opacity(opacity)));

            let from = if reduce { name_opacity } else { 0. };
            let fading = fade(0.2, 0.2 + delay);
            let opacity = animated_from("name", from, name_opacity, fading, window, cx);
            let middle = animated("middle", bar.middle() as f32, glide, window, cx);
            let place = Name {
                bar,
                middle,
                room: room(model, &layout, bounds),
                width: bounds.size.width,
                show_value: show_values,
            };
            if let Some(name) = place.draw(model, index, cx) {
                match names.iter_mut().find(|(known, _)| *known == opacity) {
                    Some((_, names)) => names.push(name),
                    None => names.push((opacity, vec![name])),
                }
            }
        });
        let clicked = model.clone();
        let id = node.id.clone();
        let hit = hit(bar, model.node_width);
        buttons.push(
            div()
                .id(("node", index))
                .absolute()
                .left(px(hit[0]))
                .top(px(hit[1]))
                .w(px(hit[2]))
                .h(px(hit[3]))
                .rounded(px(4.))
                .role(Role::Button)
                .aria_label(spoken(model, index))
                .track_focus(&handles[index].clone().tab_stop(index == cursor))
                .when(ringed, |this| {
                    let rings = [ring(2., theme.background), ring(4., theme.ring)];
                    this.child(box_shadow(px(4.), rings))
                })
                .on_click(move |_, window, cx| clicked.inspect(&id, window, cx)),
        );
    }

    let point = {
        let (model, layout) = (model.clone(), layout.clone());
        move |at: gpui::Point<Pixels>, window: &mut Window, cx: &mut App| {
            let at = (at - bounds.origin).map(f32::from);
            if let Some(id) = under(&model, &layout, [at.x, at.y]).filter(|_| shown) {
                model.inspect(&id, window, cx);
            }
        }
    };
    let over = window.use_keyed_state("over", cx, |_, _| false);
    let cursor_style = if *over.read(cx) {
        CursorStyle::PointingHand
    } else {
        CursorStyle::Arrow
    };
    let (pressed, moved, walked) = (point.clone(), model.clone(), model.clone());
    div()
        .id("marks")
        .size_full()
        .relative()
        .cursor(cursor_style)
        .on_mouse_move({
            let layout = layout.clone();
            move |event, window, cx| {
                let at = (event.position - bounds.origin).map(f32::from);
                let now = under(&moved, &layout, [at.x, at.y]).is_some();
                over.update(cx, |over, cx| {
                    if std::mem::replace(over, now) != now {
                        cx.notify();
                    }
                });
                point(event.position, window, cx);
            }
        })
        .on_mouse_down(gpui::MouseButton::Left, move |event, window, cx| {
            pressed(event.position, window, cx)
        })
        .on_key_down(move |event, window, cx| {
            let Some(current) = focused else { return };
            if event.keystroke.modifiers.modified() {
                return;
            }
            if event.keystroke.key == "escape" {
                return walked.inspection.set_open(false, cx);
            }
            let next = walked
                .graph
                .next_node(&event.keystroke.key, &layout.bars, current);
            if let Some(next) = next {
                cx.stop_propagation();
                window.focus(&handles[next], cx);
                walked.inspect(&walked.graph.nodes[next].id, window, cx);
            }
        })
        .child(paint(bands, bars).cover())
        .children(names.into_iter().map(|(opacity, names)| {
            // Names over bands are readable by a line of the page's color around them.
            let page = gpui::Rgba::from(theme.background);
            effect(div().cover().children(names))
                .shader(HALO, [[page.r, page.g, page.b, page.a]])
                .opacity(opacity)
        }))
        .children(buttons)
        .into_any_element()
}

/// Three pixels of `uniforms[0]` along the edges of what is drawn, below it.
const HALO: &str = "
fn pixel(p: vec2<f32>, size: vec2<f32>) -> vec4<f32> {
    let own = sample(p);
    var near = own.a;
    for (var i = 0; i < 16; i++) {
        let angle = f32(i) * 0.39269908;
        let away = vec2<f32>(cos(angle), sin(angle));
        near = max(near, max(sample(p + away * 0.75).a, sample(p + away * 1.5).a));
    }
    let halo = uniforms[0] * near;
    let color = vec4<f32>(halo.rgb * uniforms[0].a, halo.a);
    return own + color * (1.0 - own.a);
}
";

/// The room for a name between its node and the next column.
fn room(model: &Model, layout: &Layout, bounds: Bounds<Pixels>) -> f32 {
    if model.graph.columns > 1 {
        layout.step as f32 - model.node_width - NAME_GAP * 2.
    } else {
        bounds.size.width.into()
    }
}

/// `label` as far as it fits, and nothing if that is too little to read.
fn fit(label: &SharedString, room: f32) -> Option<SharedString> {
    let characters = (room.max(0.) / CHARACTER) as usize;
    if characters >= label.chars().count() {
        return Some(label.clone());
    }
    (characters >= 4).then(|| {
        let start: String = label.chars().take(characters - 1).collect();
        format!("{}…", start.trim_end()).into()
    })
}

struct Name {
    bar: Bar,
    middle: f32,
    room: f32,
    width: Pixels,
    show_value: bool,
}

impl Name {
    /// The node's name and value beside its bar.
    fn draw(&self, model: &Model, index: usize, cx: &App) -> Option<gpui::Div> {
        const LINE: f32 = 16.;
        let node = &model.graph.nodes[index];
        let height = (self.bar.bottom - self.bar.top) as f32;
        let name = fit(&node.label, self.room).filter(|_| height >= NAMED_FROM)?;
        let value = (model.format_value)(node.value);
        let value = (self.show_value
            && height >= NAMED_FROM * 2.4
            && value.chars().count() as f32 * CHARACTER <= self.room)
            .then_some(value);
        // SVG puts the middle of small letters on the line, and lines 1.2em apart.
        let first = if value.is_some() { -7.2 } else { 0. };
        let top = self.middle - LINE / 2. - 0.5;
        let last = model.graph.columns > 1 && node.depth + 1 == model.graph.columns;
        let place = |top: f32| {
            let place = div().absolute().top(px(top)).h(px(LINE));
            if last {
                place.right(self.width - px(self.bar.x as f32 - NAME_GAP))
            } else {
                place.left(px(self.bar.x as f32 + model.node_width + NAME_GAP))
            }
        };
        let theme = cx.theme();
        Some(
            div()
                .cover()
                .type_xs()
                .child(
                    place(top + first)
                        .medium()
                        .text_color(theme.foreground)
                        .child(text(name).nowrap()),
                )
                .children(value.map(|value| {
                    place(top + first + 14.4)
                        .text_color(theme.muted_foreground)
                        .child(text(value).tabular().nowrap())
                })),
        )
    }
}

/// The box around a bar that takes the pointer.
fn hit(bar: Bar, width: f32) -> [f32; 4] {
    let height = ((bar.bottom - bar.top) as f32).max(1.);
    let tall = (height + BAR_SLOP * 2.).max(BAR_HIT);
    [
        bar.x as f32 - BAR_SLOP,
        bar.top as f32 + (height - tall) / 2.,
        width + BAR_SLOP * 2.,
        tall,
    ]
}

/// The id of the node or link at a point of the plot. Nodes are on top, and thin links are above
/// thick ones, which would bury them.
fn under(model: &Model, layout: &Layout, [x, y]: [f32; 2]) -> Option<SharedString> {
    let graph = &model.graph;
    let inside = |bar: &Bar| {
        let [left, top, width, height] = hit(*bar, model.node_width);
        (left..left + width).contains(&x) && (top..top + height).contains(&y)
    };
    if let Some(node) = layout.bars.iter().rposition(inside) {
        return Some(graph.nodes[node].id.clone());
    }
    let bands = layout.bands.iter().enumerate().rev();
    let hit = bands
        .filter(|(_, band)| distance(band, [x, y]) <= (band.width as f32).max(BAND_HIT) / 2.)
        .min_by(|(_, a), (_, b)| a.width.total_cmp(&b.width));
    hit.map(|(index, _)| graph.links[index].id.clone())
}

/// How far a point is from the middle of a band, or infinity beside its ends.
fn distance(band: &Band, [x, y]: [f32; 2]) -> f32 {
    let [x0, y0] = band.from.map(|at| at as f32);
    let [x1, y1] = band.to.map(|at| at as f32);
    if !(x0..=x1).contains(&x) {
        return f32::INFINITY;
    }
    const STEPS: usize = 48;
    let at = |step: usize| {
        let t = step as f32 / STEPS as f32;
        // Both handles are halfway across, at the height of their ends.
        let along = 1.5 * t * (1. - t) + t * t * t;
        let down = t * t * (3. - 2. * t);
        [x0 + (x1 - x0) * along, y0 + (y1 - y0) * down]
    };
    let mut nearest = f32::INFINITY;
    let mut from = at(0);
    for step in 1..=STEPS {
        let to = at(step);
        let [dx, dy] = [to[0] - from[0], to[1] - from[1]];
        let [px, py] = [x - from[0], y - from[1]];
        let length = dx * dx + dy * dy;
        let t = if length > 0. {
            ((px * dx + py * dy) / length).clamp(0., 1.)
        } else {
            0.
        };
        nearest = nearest.min((px - dx * t).hypot(py - dy * t));
        from = to;
    }
    nearest
}

/// The node that Tab reaches and the one that has focus. A node that gets focus is lit up, and one
/// that leaves the data hands its focus on.
fn follow_focus(
    model: &Rc<Model>,
    handles: &Rc<[FocusHandle]>,
    window: &mut Window,
    cx: &mut App,
) -> (usize, Option<usize>) {
    let nodes = &model.graph.nodes;
    let state = window.use_keyed_state("focus", cx, |_, _| Focus::default());
    let focused = handles.iter().position(|handle| handle.is_focused(window));
    let (before, cursor) = state.update(cx, |state, _| {
        let now = focused.map(|index| (nodes[index].id.clone(), handles[index].clone()));
        if let Some((id, _)) = &now {
            state.cursor = Some(id.clone());
        }
        let cursor = state.cursor.as_ref();
        let cursor = cursor.and_then(|cursor| nodes.iter().position(|node| node.id == *cursor));
        if cursor.is_none() {
            state.cursor = None;
        }
        (std::mem::replace(&mut state.node, now), cursor.unwrap_or(0))
    });
    let moved = before.as_ref().map(|(id, _)| id) != focused.map(|index| &nodes[index].id);
    if moved {
        let lost = before.is_some_and(|(_, handle)| handle.is_focused(window));
        let (model, handles) = (model.clone(), handles.clone());
        window.defer(cx, move |window, cx| match (focused, handles.get(cursor)) {
            (Some(index), _) => model.inspect(&model.graph.nodes[index].id, window, cx),
            (None, Some(next)) if lost => window.focus(next, cx),
            (None, _) => model.leave(window, cx),
        });
    }
    (cursor, focused)
}

/// A node in words.
fn spoken(model: &Model, index: usize) -> SharedString {
    let node = &model.graph.nodes[index];
    let value = |value: f64| (model.format_value)(value);
    let mut parts = vec![node.label.to_string(), value(node.value).to_string()];
    if node.in_value > 0. && node.out_value > 0. {
        let (into, out) = (value(node.in_value), value(node.out_value));
        let flows = fill(&model.labels.node_flows, &[("in", &into), ("out", &out)]);
        parts.push(flows.to_string());
    }
    parts.extend(node.description.as_ref().map(ToString::to_string));
    parts.join(". ").into()
}

/// A band in this frame.
struct Drawn {
    /// The middle of its line at the left and at the right.
    ends: [f32; 4],
    width: f32,
    /// How much of it is drawn, from the left.
    length: f32,
    opacity: f32,
    colors: [Hsla; 2],
}

fn paint(bands: Vec<Drawn>, bars: Vec<([f32; 4], Hsla)>) -> gpui::Canvas<()> {
    drawing(move |bounds, window, _| {
        let at = Placement::at(bounds.origin, 1.);
        for band in &bands {
            let [x0, y0, x1, y1] = band.ends;
            let middle = (x0 + x1) / 2.;
            let path = SvgPath::builder()
                .move_to(x0, y0)
                .cubic_to([middle, y0], [middle, y1], [x1, y1])
                .build();
            let [from, to] = band.colors.map(gpui::Rgba::from);
            // The gradient spans the whole band, but GPUI fits it to what is painted.
            let reached = if band.length < 1. {
                let end = path.point_at(band.length).map_or(x0, |([x, _], _)| x);
                ((end - x0) / (x1 - x0)).clamp(0., 1.)
            } else {
                1.
            };
            let channel = |from: f32, to: f32| from + (to - from) * reached;
            let end = gpui::Rgba {
                r: channel(from.r, to.r),
                g: channel(from.g, to.g),
                b: channel(from.b, to.b),
                a: channel(from.a, to.a),
            };
            let color = |color: gpui::Rgba| Hsla::from(color).opacity(band.opacity);
            let fill = linear_gradient(
                90.,
                linear_color_stop(color(from), 0.),
                linear_color_stop(color(end), 1.),
            );
            let stroke = Stroke::new(band.width).trim(0., band.length);
            path.stroke(stroke, at, fill, window);
        }
        let mut fills: Vec<(Hsla, SvgPathBuilder)> = Vec::new();
        for ([x, y, w, h], color) in &bars {
            let index = match fills.iter().position(|(known, _)| known == color) {
                Some(index) => index,
                None => {
                    fills.push((*color, SvgPath::builder()));
                    fills.len() - 1
                }
            };
            let path = std::mem::take(&mut fills[index].1);
            let r = 2f32.min(w / 2.).min(h / 2.);
            fills[index].1 = path
                .move_to(x + r, *y)
                .line_to(x + w - r, *y)
                .arc_to(r, r, false, true, [x + w, y + r])
                .line_to(x + w, y + h - r)
                .arc_to(r, r, false, true, [x + w - r, y + h])
                .line_to(x + r, y + h)
                .arc_to(r, r, false, true, [*x, y + h - r])
                .line_to(*x, y + r)
                .arc_to(r, r, false, true, [x + r, *y])
                .close();
        }
        for (color, path) in fills {
            path.build().fill(at, color, window);
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_cut_to_their_room() {
        let cut = |label: &'static str, room| fit(&label.into(), room).map(|text| text.to_string());
        assert_eq!(cut("Revenue", 50.), Some("Revenue".into()));
        assert_eq!(cut("Sales & marketing", 53.), Some("Sales &…".into()));
        assert_eq!((cut("Revenue", 26.), cut("Revenue", -9.)), (None, None));
    }

    #[test]
    fn the_pointer_finds_bands_by_their_curve() {
        let band = Band {
            from: [0., 0.],
            to: [100., 80.],
            width: 10.,
        };
        assert!((distance(&band, [0., 3.]) - 3.).abs() < 0.1);
        assert!(distance(&band, [50., 40.]) < 0.1);
        // Steep in the middle, so what is beside it is near.
        assert!((4. ..9.).contains(&distance(&band, [58., 40.])));
        assert_eq!(distance(&band, [101., 80.]), f32::INFINITY);
    }
}
