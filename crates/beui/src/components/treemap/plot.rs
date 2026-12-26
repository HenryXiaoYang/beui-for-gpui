//! The tiles.

use super::{
    Model, TreemapItem,
    model::{Area, next_tile},
};
use crate::{
    interaction::focus_visible,
    prelude::*,
    shared::xy::{fill, measured, sm},
    vector::{Placement, Stroke, SvgPath, SvgPathBuilder, drawing},
};
use gpui::{Bounds, CursorStyle, FocusHandle, Role};
use std::{collections::HashMap, rc::Rc};

const RADIUS: f32 = 8.;
/// The border that keeps tiles apart, which has the page's color.
const BORDER: f32 = 2.;
/// The smallest tiles with a name, and those with a value as well.
const NAMED: [f32; 2] = [52., 32.];
const VALUED: [f32; 2] = [70., 56.];

type TileContent = Rc<dyn Fn(&TreemapItem, &mut Window, &mut App) -> AnyElement>;

/// The tiles of a treemap, 320px high by default. Goes inside a [`Treemap`](super::Treemap).
#[derive(IntoElement)]
pub struct TreemapPlot {
    tile: Option<TileContent>,
    style: StyleRefinement,
}

impl TreemapPlot {
    /// Tiles with their name and value, as far as there is room. Drawing it panics outside a
    /// [`Treemap`](super::Treemap).
    #[expect(
        clippy::new_without_default,
        reason = "every component starts with `new`"
    )]
    pub fn new() -> Self {
        Self {
            tile: None,
            style: StyleRefinement::default(),
        }
    }

    /// What every tile shows in place of its name and value. It is cut off at the tile's edges.
    pub fn tile<E: IntoElement>(
        mut self,
        tile: impl Fn(&TreemapItem, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.tile = Some(Rc::new(move |item, window, cx| {
            tile(item, window, cx).into_any_element()
        }));
        self
    }
}

impl Styled for TreemapPlot {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for TreemapPlot {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let leaving = model.clone();
        let mut root = div()
            .id("plot")
            .role(Role::Group)
            .aria_label(model.labels.tiles.clone())
            .relative()
            .flex_none()
            .h_80()
            .w_full()
            .min_w_0()
            .child(model.plot.probe());
        root.style().refine(&self.style);
        if model.tree.shown().next().is_none() {
            let line = if model.tree.items.is_empty() {
                &model.labels.empty
            } else {
                &model.labels.no_positive
            };
            root = root
                .flex()
                .items_center()
                .justify_center()
                .type_sm()
                .text_color(cx.theme().muted_foreground)
                .child(text(line.clone()));
        }
        root.hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
            .on_hover(move |hovered, _, cx| {
                if !hovered {
                    leaving.inspection.set_open(false, cx);
                }
            })
            .child(
                measured("tiles", move |bounds, window, cx| {
                    tiles(&model, self.tile, bounds, window, cx)
                })
                .cover(),
            )
    }
}

#[derive(Default)]
struct Focus {
    /// The tile that Tab reaches, if it isn't the first one.
    cursor: Option<SharedString>,
    /// The tile that has the keyboard's focus.
    tile: Option<(SharedString, FocusHandle)>,
}

/// How a tile looks in this frame.
struct Look {
    /// Its box in pixels, and how much that is stretched from where it will rest.
    area: [f32; 4],
    stretch: [f32; 2],
    moving: bool,
    color: Hsla,
    /// How far the shine under the pointer has appeared.
    shine: f32,
    ringed: bool,
}

fn tiles(
    model: &Rc<Model>,
    content: Option<TileContent>,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let [width, height] = [bounds.size.width, bounds.size.height].map(f32::from);
    let areas = model.tree.tiles(width.into(), height.into());
    if areas.is_empty() && model.tree.shown().next().is_some() {
        // No room.
        return div().into_any_element();
    }
    let items: Vec<_> = model.tree.shown().cloned().collect();
    let ids: Vec<_> = items.iter().map(|item| item.id.clone()).collect();
    let handles: Rc<[FocusHandle]> = ids
        .iter()
        .map(|id| {
            let handle = window.use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle());
            handle.read(cx).clone()
        })
        .collect();
    let (cursor, focused) = follow_focus(model, &ids, &handles, window, cx);

    let appear = Transition::tween(0.18, Ease::OUT);
    let vanish = Transition::tween(0.1, Ease::OUT);
    let places: HashMap<_, _> = ids.iter().zip(0..).collect();
    let present = motion::presence_list("present", &ids, appear, vanish, window, cx);
    let mut tiles = Vec::new();
    let mut hits = Vec::new();
    for tile in present {
        let index = places.get(&tile.key).copied();
        window.with_id(tile.key.clone(), |window| {
            // One that leaves keeps what it was.
            let last = window.use_keyed_state("last", cx, |_, _| None::<(TreemapItem, Area)>);
            if let Some(index) = index {
                let now = Some((items[index].clone(), areas[index]));
                last.update(cx, |last, _| *last = now);
            }
            let Some((item, target)) = last.read(cx).clone() else {
                return;
            };
            let (look, natural) = look(model, index, target, [width, height], window, cx);
            let ringed = index.is_some_and(|index| {
                focused == Some(index) && focus_visible("ring", &handles[index], window, cx)
            });
            let look = Look {
                color: item.color,
                ringed,
                ..look
            };
            if index.is_some() {
                hits.push((item.id.clone(), look.area));
            }
            let label = label(model, content.as_ref(), &item, natural, window, cx);
            let [x, y, w, h] = look.area;
            let button = div()
                .id(tile.key.clone())
                .absolute()
                .left(px(x))
                .top(px(y))
                .w(px(w))
                .h(px(h))
                .text_color(item.text_color)
                .when_some(index, |this, index| {
                    let clicked = model.clone();
                    this.role(Role::Button)
                        .aria_label(spoken(model, &item))
                        .cursor(CursorStyle::PointingHand)
                        .track_focus(&handles[index].clone().tab_stop(index == cursor))
                        .on_click(move |_, window, cx| clicked.inspect(&item.id, window, cx))
                });
            let label = div()
                .absolute()
                .inset(px(BORDER))
                .overflow_hidden()
                .child(label);
            let opacity = if tile.initial && tile.presence.open {
                1.
            } else {
                tile.presence.progress
            };
            tiles.push((button, label, look, opacity));
        });
    }
    // Resting tiles are drawn together. Moving ones overlap, names and all.
    let resting = tiles
        .iter()
        .all(|(.., look, opacity)| !look.moving && *opacity >= 1.);
    let scale = window.scale_factor();
    let mut looks = Vec::new();
    let mut elements = Vec::with_capacity(tiles.len());
    for (button, label, look, opacity) in tiles {
        elements.push(if resting {
            looks.push(look);
            button.child(label)
        } else {
            let [x, y, width, height] = look.area;
            // Its element starts on a device pixel, but what moves is drawn between them.
            let [dx, dy] = [x, y].map(|at| at - (at * scale).round() / scale);
            let area = [dx, dy, width, height];
            let marks = paint(vec![Look { area, ..look }], cx).cover();
            let whole = div().size_full().relative().child(marks).child(label);
            button.child(effect(whole).opacity(opacity))
        });
    }

    let hits: Rc<[(SharedString, [f32; 4])]> = hits.into();
    let point = {
        let model = model.clone();
        move |at: gpui::Point<Pixels>, window: &mut Window, cx: &mut App| {
            let at = (at - bounds.origin).map(f32::from);
            let hit = hits.iter().rev().find(|(_, [x, y, w, h])| {
                (*x..x + w).contains(&at.x) && (*y..y + h).contains(&at.y)
            });
            if let Some((id, _)) = hit {
                model.inspect(id, window, cx);
            }
        }
    };
    let pressed = point.clone();
    let walked = model.clone();
    let pixels: Vec<Area> = areas
        .iter()
        .map(|[x, y, w, h]| {
            let [width, height] = [width, height].map(f64::from);
            [x * width, y * height, w * width, h * height]
        })
        .collect();
    div()
        .id("tiles")
        .size_full()
        .relative()
        .on_mouse_move(move |event, window, cx| point(event.position, window, cx))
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
            if let Some(next) = next_tile(&event.keystroke.key, &pixels, current) {
                cx.stop_propagation();
                // A tile inspects itself as it gets focus.
                window.focus(&handles[next], cx);
                walked.inspect(&ids[next], window, cx);
            }
        })
        .child(paint(looks, cx).cover())
        .children(elements)
        .into_any_element()
}

impl Model {
    fn inspect(&self, id: &SharedString, window: &mut Window, cx: &mut App) {
        self.inspection.set_active(Some(id.clone()), window, cx);
        self.inspection.set_open(true, cx);
    }
}

/// The tile that Tab reaches and the one that has focus. A tile that gets focus is inspected, and
/// one that leaves the data hands its focus on.
fn follow_focus(
    model: &Rc<Model>,
    ids: &[SharedString],
    handles: &Rc<[FocusHandle]>,
    window: &mut Window,
    cx: &mut App,
) -> (usize, Option<usize>) {
    let state = window.use_keyed_state("focus", cx, |_, _| Focus::default());
    let focused = handles.iter().position(|handle| handle.is_focused(window));
    let (before, cursor) = state.update(cx, |state, _| {
        let now = focused.map(|index| (ids[index].clone(), handles[index].clone()));
        if let Some((id, _)) = &now {
            state.cursor = Some(id.clone());
        }
        let cursor = state.cursor.as_ref();
        let cursor = cursor.and_then(|cursor| ids.iter().position(|id| id == cursor));
        if cursor.is_none() {
            state.cursor = None;
        }
        (std::mem::replace(&mut state.tile, now), cursor.unwrap_or(0))
    });
    let moved = before.as_ref().map(|(id, _)| id) != focused.map(|index| &ids[index]);
    if moved {
        let lost = before.is_some_and(|(_, handle)| handle.is_focused(window));
        let (model, handles) = (model.clone(), handles.clone());
        let id = focused.map(|index| ids[index].clone());
        window.defer(cx, move |window, cx| match (id, handles.get(cursor)) {
            (Some(id), _) => model.inspect(&id, window, cx),
            (None, Some(next)) if lost => window.focus(next, cx),
            (None, _) => {
                if lost {
                    window.blur(cx);
                }
                model.inspection.set_open(false, cx);
            }
        });
    }
    (cursor, focused)
}

/// Where a tile is in this frame, and the size it will have at rest.
fn look(
    model: &Model,
    index: Option<usize>,
    target: Area,
    [width, height]: [f32; 2],
    window: &mut Window,
    cx: &mut App,
) -> (Look, [f32; 2]) {
    // In parts of the plot, so that a plot that changes its size takes its tiles along. A spring
    // stops when it is less than a thousandth away.
    const PARTS: f32 = 1000.;
    let target = target.map(|part| part as f32 * PARTS);
    let glide = if motion::reduced_motion(cx) {
        Transition::NONE
    } else {
        motion::SPRING_LAYOUT_FROM_REST
    };
    let at = animated("area", target, glide, window, cx);
    let pixels = |[x, y, w, h]: [f32; 4]| {
        let [width, height] = [width, height].map(|length| length / PARTS);
        [x * width, y * height, w * width, h * height]
    };
    let [x, y, w, h] = pixels(at);
    let [_, _, wide, high] = pixels(target);
    let scale = window.scale_factor();
    let snap = |at: f32| (at * scale).round() / scale;
    let moving = at != target;
    let area = if moving {
        [x, y, w.max(0.), h.max(0.)]
    } else {
        let [left, top] = [x, y].map(snap);
        [left, top, snap(x + w) - left, snap(y + h) - top]
    };
    let inspection = &model.inspection;
    let selected = inspection.open && index.is_some() && inspection.active_index == index;
    let shine = animated(
        "shine",
        if selected { 1. } else { 0. },
        Transition::tween(0.1, Ease::OUT),
        window,
        cx,
    );
    let look = Look {
        area,
        stretch: [w / wide, h / high],
        moving,
        color: gpui::transparent_black(),
        shine,
        ringed: false,
    };
    (look, [wide, high])
}

/// The name and the value, as far as there is room for them.
fn label(
    model: &Model,
    content: Option<&TileContent>,
    item: &TreemapItem,
    [width, height]: [f32; 2],
    window: &mut Window,
    cx: &mut App,
) -> gpui::Div {
    let wide = sm(window);
    let inset = if wide { 12. } else { 8. };
    let place = div()
        .absolute()
        .left(px(inset))
        .top(px(inset))
        .w(px((width - (BORDER + inset) * 2.).max(0.)));
    if let Some(content) = content {
        return place.child(content(item, window, cx));
    }
    let fits = |[wide, high]: [f32; 2]| width >= wide && height >= high;
    let name = div().medium().map(|this| match wide {
        true => this.type_sm(),
        false => this.type_xs(),
    });
    let value = div().mt_1().mono().map(|this| match wide {
        true => this.type_xs(),
        false => this.type_ratio(11.),
    });
    place
        .when(fits(NAMED), |this| {
            this.child(name.child(text(item.label.clone()).truncate()))
        })
        .when(fits(VALUED), |this| {
            let written = (model.format_value)(item.value);
            this.child(
                value
                    .text_color(alpha(item.text_color, 0.8))
                    .child(text(written).tabular().truncate()),
            )
        })
}

/// A tile in words.
fn spoken(model: &Model, item: &TreemapItem) -> SharedString {
    let share = fill(&model.labels.of_total, &[("share", &item.percent())]);
    let mut parts = vec![
        item.path.join(" / "),
        (model.format_value)(item.value).to_string(),
        share.to_string(),
    ];
    parts.extend(item.description.as_ref().map(ToString::to_string));
    parts.join(". ").into()
}

fn rounded(path: SvgPathBuilder, [x, y, w, h]: [f32; 4], [rx, ry]: [f32; 2]) -> SvgPathBuilder {
    let (rx, ry) = (rx.clamp(0., w / 2.), ry.clamp(0., h / 2.));
    path.move_to(x + rx, y)
        .line_to(x + w - rx, y)
        .arc_to(rx, ry, false, true, [x + w, y + ry])
        .line_to(x + w, y + h - ry)
        .arc_to(rx, ry, false, true, [x + w - rx, y + h])
        .line_to(x + rx, y + h)
        .arc_to(rx, ry, false, true, [x, y + h - ry])
        .line_to(x, y + ry)
        .arc_to(rx, ry, false, true, [x + rx, y])
        .close()
}

/// `path` with a tile's box without its border, which stretches with the tile.
fn inside(path: SvgPathBuilder, look: &Look, inset: f32) -> SvgPathBuilder {
    let [x, y, w, h] = look.area;
    let [dx, dy] = look.stretch.map(|stretch| (inset * stretch).max(0.));
    let area = [x + dx, y + dy, (w - dx * 2.).max(0.), (h - dy * 2.).max(0.)];
    rounded(path, area, [RADIUS - dx, RADIUS - dy])
}

/// All borders are one path, and so are tiles of the same color.
fn paint(looks: Vec<Look>, cx: &App) -> gpui::Canvas<()> {
    let page = cx.theme().background;
    drawing(move |bounds, window, _| {
        let at = Placement::at(bounds.origin, 1.);
        let mut borders = SvgPath::builder();
        let mut fills: Vec<(Hsla, SvgPathBuilder)> = Vec::new();
        for look in &looks {
            borders = rounded(borders, look.area, [RADIUS; 2]);
            let index = match fills.iter().position(|(known, _)| *known == look.color) {
                Some(index) => index,
                None => {
                    fills.push((look.color, SvgPath::builder()));
                    fills.len() - 1
                }
            };
            let path = std::mem::take(&mut fills[index].1);
            fills[index].1 = inside(path, look, BORDER);
        }
        borders.build().fill(at, page, window);
        for (color, path) in fills {
            path.build().fill(at, color, window);
        }
        for look in &looks {
            if look.ringed {
                let path = inside(SvgPath::builder(), look, BORDER + 1.).build();
                path.stroke(Stroke::new(2.), at, gpui::white(), window);
            }
            if look.shine > 0. {
                let path = inside(SvgPath::builder(), look, BORDER).build();
                path.fill(at, gpui::white().opacity(0.1 * look.shine), window);
            }
        }
    })
}
