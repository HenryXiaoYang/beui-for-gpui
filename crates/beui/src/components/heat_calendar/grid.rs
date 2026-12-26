//! The cells.

use super::{
    CELL, GAP, HeatCalendarCell, HeatCalendarSelection, MONTH_ROW, Model, State, long_date,
};
use crate::{
    format::NumberFormat,
    interaction::focus_visible,
    prelude::*,
    shared::xy::{fill, measured},
    vector::{Placement, Stroke, SvgPath, SvgPathBuilder, drawing},
};
use gpui::{Bounds, CursorStyle, Entity, FocusHandle, Role};
use std::rc::Rc;

/// How far the cell under the pointer rises, and those one and two cells away.
const LIFT: [f32; 3] = [1.3, 1.08, 1.03];
/// `motion`'s own spring for scales.
const RELEASE: Transition = Transition::spring(550., 30., 1.);

/// The days of a heat calendar. Its children, usually a
/// [`HeatCalendarTooltip`](super::HeatCalendarTooltip), are placed on top. Goes inside a
/// [`HeatCalendar`](super::HeatCalendar).
#[derive(IntoElement)]
pub struct HeatCalendarGrid {
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl HeatCalendarGrid {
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

impl ParentElement for HeatCalendarGrid {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for HeatCalendarGrid {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The pointer came to or left the grid (0) or its tooltip (1). A day is let go when it has left
/// both, and going from one to the other may be told in any order.
pub(super) fn over(
    state: &Entity<State>,
    part: usize,
    hovered: bool,
    window: &mut Window,
    cx: &mut App,
) {
    state.update(cx, |state, _| {
        state.over[part] = hovered;
        if part == 0 && !hovered {
            state.entered = None;
        }
    });
    let state = state.clone();
    window.defer(cx, move |_, cx| {
        state.update(cx, |state, cx| {
            if state.over == [false; 2] && state.hover.is_some() {
                state.set_hover(None);
                cx.notify();
            }
        });
    });
}

impl RenderOnce for HeatCalendarGrid {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let weeks = model.days.weeks as f32;
        let cells = {
            let model = model.clone();
            measured("cells", move |bounds, window, cx| {
                cells(&model, bounds, window, cx)
            })
            .cover()
        };
        let leaving = model.state.clone();
        let mut grid = div()
            .id("grid")
            .relative()
            .w(px(weeks * (CELL + GAP) - GAP))
            .max_w_full()
            .type_px(11., 11.)
            .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
            .on_hover(move |hovered, window, cx| over(&leaving, 0, *hovered, window, cx))
            .child(model.grid.probe())
            // As high as the names and seven square cells with their gaps.
            .pt(px(MONTH_ROW + GAP * 7. / weeks))
            .child(div().w_full().aspect_ratio(weeks / 7.))
            .child(cells)
            .children(self.children);
        grid.style().refine(&self.style);
        grid
    }
}

/// How a cell looks in this frame.
struct Look {
    /// Its box and how much it is scaled around its middle.
    area: [f32; 4],
    scale: f32,
    fill: Hsla,
    /// The opacity of everything in it.
    opacity: f32,
    /// How far the outline of an end of the range, the outline under the pointer and the focus
    /// ring have appeared.
    end: f32,
    outline: f32,
    /// The focus ring's scale.
    focus: Option<f32>,
}

fn cells(
    model: &Rc<Model>,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let reduce = motion::reduced_motion(cx);
    let days = &model.days;
    let count = days.len();
    let handles = window.use_keyed_state("handles", cx, |_, _| Vec::<FocusHandle>::new());
    let handles: Vec<_> = handles.update(cx, |handles, cx| {
        while handles.len() < count {
            handles.push(cx.focus_handle().tab_stop(true));
        }
        handles[..count].to_vec()
    });
    let focused = handles
        .iter()
        .position(|handle| handle.is_focused(window))
        .map(HeatCalendarCell::at);
    follow_focus(model, focused, window, cx);

    // The entrance wave owns the cells until it has landed.
    let wave = (days.weeks + 7) as f32 * 0.018 + 0.5;
    let settled = reduce || motion::elapsed("since", (), Some(wave), window, cx) >= wave;
    let hot = model.hot();
    let span = model.span();
    let ends = match span {
        Some((first, last)) if first != last => vec![first, last],
        Some((first, _)) => vec![first],
        None => Vec::new(),
    };
    let outlined = hot
        .map(HeatCalendarCell::index)
        .filter(|index| !ends.contains(index));
    let end_fade = Transition::css(0.15, Ease::CSS_EASE);
    let ends = motion::presence_list("ends", &ends, end_fade, end_fade, window, cx);
    let outline_fade = Transition::tween(0.12, Ease::OUT);
    let outlined: Vec<_> = outlined.into_iter().collect();
    let outlines = motion::presence_list(
        "outlines",
        &outlined,
        outline_fade,
        outline_fade,
        window,
        cx,
    );
    let progress = |list: &[motion::Present<usize>], index: usize, at_once: bool| {
        let item = list.iter().find(|item| item.key == index);
        item.map_or(0., |item| match item.presence.open {
            true if item.initial || at_once => 1.,
            _ => item.presence.progress,
        })
    };

    let press = pointer("press", window, cx);
    let pressed: Vec<_> = focused
        .filter(|_| press.pressed && !reduce)
        .map(HeatCalendarCell::index)
        .into_iter()
        .collect();
    let presses = motion::presence_list(
        "presses",
        &pressed,
        motion::SPRING_PRESS,
        RELEASE,
        window,
        cx,
    );

    let pitch = (f32::from(bounds.size.width) + GAP) / days.weeks as f32;
    let scale = window.scale_factor();
    let origin = bounds.origin.map(f32::from);
    let snap = |at: f32| (at * scale).round() / scale;
    let months = months(model, pitch, window, cx);
    let mut layers: [Vec<Look>; LIFT.len() + 1] = Default::default();
    let mut buttons = Vec::with_capacity(count);
    for (index, handle) in handles.into_iter().enumerate() {
        let cell = HeatCalendarCell::at(index);
        let left = cell.week as f32 * pitch;
        let top = MONTH_ROW + GAP + cell.day as f32 * pitch;
        let [x0, x1] = [left, left + pitch - GAP].map(|x| snap(origin.x + x) - origin.x);
        let [y0, y1] = [top, top + pitch - GAP].map(|y| snap(origin.y + y) - origin.y);
        let level = (days.level(cell) * 5.).min(4.) as usize;
        let distance = hot.map_or(9, |hot| hot.distance(cell));
        let lift = match LIFT.get(distance) {
            Some(lift) if !reduce => *lift,
            _ => 1.,
        };
        let layer = if lift > 1. { LIFT.len() - distance } else { 0 };
        let dim = model.step.is_some_and(|step| step != level)
            || span.is_some_and(|(first, last)| index < first || index > last);
        let ringed = focused == Some(cell) && focus_visible(("ring", index), &handle, window, cx);
        let look = window.with_id(("cell", index), |window| {
            let (target, transition) = if reduce {
                (1., Transition::NONE)
            } else if settled {
                let delay = distance.min(3) as f32 * 0.03;
                (lift, motion::SPRING_PRESS.delay(delay))
            } else {
                let delay = (cell.week + cell.day) as f32 * 0.018;
                (1., motion::SPRING_PRESS.delay(delay))
            };
            let start = if reduce { [1., 1.] } else { [0., 0.4] };
            let [opacity, scale] =
                animated_from("arrival", start, [1., target], transition, window, cx);
            let fade = Transition::css(0.2, Ease::TAILWIND);
            let dimmed = animated("dim", if dim { 0.25 } else { 1. }, fade, window, cx);
            let tap = 1. - 0.1 * progress(&presses, index, false);
            Look {
                area: [x0, y0, x1 - x0, y1 - y0],
                scale: scale * tap,
                fill: model.fill(level),
                opacity: opacity.clamp(0., 1.) * dimmed,
                end: progress(&ends, index, false),
                outline: progress(&outlines, index, reduce),
                focus: ringed.then_some(tap),
            }
        });
        if focused == Some(cell) {
            let tap = 1. - 0.1 * progress(&presses, index, false);
            model
                .state
                .update(cx, |state, _| state.tap = Some((cell, tap)));
        }
        layers[layer].push(look);

        let clicked = model.clone();
        let cleared = model.clone();
        let says = [
            ("count", NumberFormat::new().format(days.count(cell))),
            ("unit", model.unit.to_string()),
            ("date", long_date(days.date(index))),
        ];
        let says = says.each_ref().map(|(name, value)| (*name, value.as_str()));
        buttons.push(
            div()
                .id(("day", index))
                .absolute()
                .left(px(left - GAP / 2.))
                .top(px(top - GAP / 2. - MONTH_ROW))
                .size(px(pitch))
                .role(Role::Button)
                .aria_label(fill(&model.labels.cell, &says))
                .aria_toggled(
                    span.is_some_and(|(first, last)| index == first || index == last)
                        .into(),
                )
                .cursor(CursorStyle::PointingHand)
                .track_focus(&handle)
                .on_click(move |_, window, cx| {
                    let next = HeatCalendarSelection::clicked(clicked.selection, cell);
                    clicked.select(next, window, cx);
                })
                .on_key_down(move |event, window, cx| {
                    if event.keystroke.key == "escape" {
                        cleared.select(None, window, cx);
                    }
                }),
        );
    }

    let moving = model.clone();
    let below = press.track(
        div()
            .id("days")
            .absolute()
            .top(px(MONTH_ROW))
            .left_0()
            .right_0()
            .bottom(px(-GAP / 2.)),
    );
    let below = below
        .on_mouse_move(move |event, _, cx| {
            let at = event.position - bounds.origin;
            let [x, y] =
                [at.x, at.y - px(MONTH_ROW + GAP)].map(|at| (f32::from(at) + GAP / 2.) / pitch);
            let cell = (x >= 0. && y >= 0.)
                .then(|| HeatCalendarCell::new(x as usize, y as usize))
                .filter(|cell| moving.days.has(*cell));
            moving.state.update(cx, |state, cx| {
                if state.entered != cell {
                    state.entered = cell;
                    if cell.is_some() {
                        state.set_hover(cell);
                        cx.notify();
                    }
                }
            });
        })
        .children(buttons);
    div()
        .size_full()
        .relative()
        .children(months)
        .child(paint(layers, cx).cover())
        .child(below)
        .into_any_element()
}

fn months(model: &Model, pitch: f32, window: &mut Window, cx: &mut App) -> Vec<gpui::Div> {
    let theme = *cx.theme();
    let days = &model.days;
    let hot = model.hot().map(|cell| days.date(cell.index()).month());
    let name = |week: usize| {
        let date = days.date(week * 7);
        let color = if hot == Some(date.month()) {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        let fade = Transition::css(0.2, Ease::TAILWIND);
        let color = animated(("month", week), color, fade, window, cx);
        div()
            .absolute()
            .top_0()
            .left(px(week as f32 * pitch))
            .text_color(color)
            .child(text(date.strftime("%b").to_string()).nowrap())
    };
    days.month_starts().into_iter().map(name).collect()
}

/// Points at the day that the keyboard has reached.
fn follow_focus(
    model: &Model,
    focused: Option<HeatCalendarCell>,
    window: &mut Window,
    cx: &mut App,
) {
    let moved = model.state.update(cx, |state, _| {
        std::mem::replace(&mut state.focused, focused) != focused
    });
    if moved {
        let state = model.state.clone();
        window.defer(cx, move |_, cx| {
            state.update(cx, |state, cx| {
                state.set_hover(focused);
                cx.notify();
            });
        });
    }
}

fn rounded(path: SvgPathBuilder, [x, y, w, h]: [f32; 4], r: f32) -> SvgPathBuilder {
    let r = r.min(w / 2.).min(h / 2.);
    path.move_to(x + r, y)
        .line_to(x + w - r, y)
        .arc_to(r, r, false, true, [x + w, y + r])
        .line_to(x + w, y + h - r)
        .arc_to(r, r, false, true, [x + w - r, y + h])
        .line_to(x + r, y + h)
        .arc_to(r, r, false, true, [x, y + h - r])
        .line_to(x, y + r)
        .arc_to(r, r, false, true, [x + r, y])
        .close()
}

/// `area` grown by `by` on every side and then scaled around its middle.
fn grown([x, y, w, h]: [f32; 4], by: f32, scale: f32) -> [f32; 4] {
    let [wide, high] = [w + by * 2., h + by * 2.].map(|length| length * scale);
    [x + (w - wide) / 2., y + (h - high) / 2., wide, high]
}

/// Cells of the same color are one path, and those that rise lie on top.
fn paint(layers: [Vec<Look>; LIFT.len() + 1], cx: &App) -> gpui::Canvas<()> {
    let theme = *cx.theme();
    drawing(move |bounds, window, _| {
        let at = Placement::at(bounds.origin, 1.);
        for layer in &layers {
            let mut fills: Vec<(Hsla, SvgPathBuilder)> = Vec::new();
            for look in layer {
                let color = look.fill.opacity(look.opacity);
                let index = match fills.iter().position(|(known, _)| *known == color) {
                    Some(index) => index,
                    None => {
                        fills.push((color, SvgPath::builder()));
                        fills.len() - 1
                    }
                };
                let path = std::mem::take(&mut fills[index].1);
                let area = grown(look.area, 0., look.scale);
                fills[index].1 = rounded(path, area, 4. * look.scale);
            }
            for (color, path) in fills {
                path.build().fill(at, color, window);
            }
            for look in layer {
                // A line from `from` to `to` pixels outside the cell.
                let mut line = |from: f32, to: f32, color: Hsla, scale: f32| {
                    let middle = (from + to) / 2.;
                    let area = grown(look.area, middle, scale);
                    let path = rounded(SvgPath::builder(), area, (4. + middle) * scale);
                    let stroke = Stroke::new((to - from) * scale);
                    path.build().stroke(stroke, at, color, window);
                };
                if look.end > 0. {
                    let shown = look.end * look.opacity;
                    let (near, far) = (2. * look.end, 3.5 * look.end);
                    // Chrome draws the outer one below the inner one too, which leaves a trace of it
                    // along the cell's edge.
                    let from = if look.opacity < 1. { near } else { 0. };
                    line(from, far, theme.foreground.opacity(shown), look.scale);
                    line(0., near, theme.background.opacity(shown), look.scale);
                }
                if look.outline > 0. {
                    let shown = 0.55 * look.outline * look.opacity;
                    line(-1.5, 0., theme.foreground.opacity(shown), look.scale);
                }
                if let Some(tap) = look.focus {
                    line(2., 4., theme.ring, tap);
                }
            }
        }
    })
}
