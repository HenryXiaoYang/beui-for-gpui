//! The months and the totals.

use super::{
    Model, ReturnsCalendarCell, ReturnsCalendarSelection, State, hue, ink, model::Span, signed,
};
use crate::{
    format::round,
    interaction::focus_visible,
    prelude::*,
    shared::xy::{fill, measured},
    vector::{Placement, Stroke, SvgPath, SvgPathBuilder, drawing},
};
use gpui::{Bounds, CursorStyle, Entity, FocusHandle, Role};
use std::rc::Rc;

const GAP: f32 = 4.;
/// The columns of the years' names and of the totals.
const NAMES: f32 = 32.;
const TOTALS: f32 = 52.;
/// The names of the months.
const HEADER: f32 = 20.5;
/// The percentage with the strongest tint.
const RANGE: f64 = 8.;
/// The narrowest grid whose cells have room for numbers.
const NUMBERS_FROM: f32 = 424.;
/// `motion`'s own spring for scales.
const RELEASE: Transition = Transition::spring(550., 30., 1.);

/// Where the cells are in a grid of some width.
#[derive(Clone, Copy)]
pub(super) struct Layout {
    width: f32,
    /// A month's width and height.
    cell: f32,
}

impl Layout {
    pub fn new(width: Pixels) -> Self {
        let width = f32::from(width);
        Self {
            width,
            cell: ((width - NAMES - TOTALS - GAP * 13.) / 12.).max(0.),
        }
    }

    fn column(self, month: usize) -> (f32, f32) {
        if month == ReturnsCalendarCell::TOTAL {
            (self.width - TOTALS, TOTALS)
        } else {
            (NAMES + GAP + month as f32 * (self.cell + GAP), self.cell)
        }
    }

    fn row(self, year: usize) -> f32 {
        HEADER + GAP + year as f32 * (self.cell + GAP)
    }

    /// What takes the pointer: the cell and half of the gap around it.
    pub fn button(self, cell: ReturnsCalendarCell) -> Bounds<Pixels> {
        let (left, width) = self.column(cell.month);
        let bounds = Bounds::new(
            point(px(left), px(self.row(cell.year))),
            size(px(width), px(self.cell)),
        );
        bounds.dilate(px(GAP / 2.))
    }

    fn cell_at(self, x: f32, y: f32) -> Option<ReturnsCalendarCell> {
        let half = GAP / 2.;
        let year = (y - self.row(0) + half) / (self.cell + GAP);
        let month = (x - self.column(0).0 + half) / (self.cell + GAP);
        let month = if x >= self.width - TOTALS - half {
            ReturnsCalendarCell::TOTAL
        } else {
            (month as usize).min(ReturnsCalendarCell::TOTAL - 1)
        };
        (x >= NAMES + half && year >= 0.).then(|| ReturnsCalendarCell::new(year as usize, month))
    }
}

/// The cells of a returns calendar. Its children, usually a
/// [`ReturnsCalendarTooltip`](super::ReturnsCalendarTooltip), are placed on top. Goes inside a
/// [`ReturnsCalendar`](super::ReturnsCalendar).
#[derive(IntoElement)]
pub struct ReturnsCalendarGrid {
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl ReturnsCalendarGrid {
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

impl ParentElement for ReturnsCalendarGrid {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for ReturnsCalendarGrid {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The pointer came to or left the grid (0) or its tooltip (1). A cell is let go when it has left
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

impl RenderOnce for ReturnsCalendarGrid {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let model = Model::of_part();
        let rows = model.returns.years.len() as f32;
        let leaving = model.state.clone();
        // Rows are as high as months are wide, so the height is a part of the width and a rest,
        // which is negative from three years on.
        let rest = HEADER + rows * GAP - rows * (NAMES + TOTALS + GAP * 13.) / 12.;
        let mut grid = div()
            .id("grid")
            .relative()
            .w_full()
            .type_ratio(11.)
            .hover_listener_mode(gpui::HoverListenerMode::InputModalityIndependent)
            .on_hover(move |hovered, window, cx| over(&leaving, 0, *hovered, window, cx))
            .child(model.grid.probe())
            .map(|this| match rows {
                0. => this.h(px(HEADER)),
                rows => this
                    .flex()
                    .flex_col()
                    .child(div().w_full().mb(px(rest)).aspect_ratio(12. / rows)),
            })
            .child(
                measured("cells", move |bounds, window, cx| {
                    cells(&model, bounds, window, cx)
                })
                .cover(),
            )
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
    /// How far the outline of an end of the range, the thin and the colored one under the pointer
    /// have appeared.
    end: f32,
    edge: f32,
    outline: f32,
    hue: Hsla,
    /// The focus ring's scale.
    focus: Option<f32>,
}

fn cells(
    model: &Rc<Model>,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = *cx.theme();
    let reduce = motion::reduced_motion(cx);
    let layout = Layout::new(bounds.size.width);
    let returns = &model.returns;
    let years = returns.years.len();
    let count = years * 13;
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
        .map(ReturnsCalendarCell::at);
    follow_focus(model, focused, window, cx);

    // The entrance wave owns the cells until it has landed.
    let wave = (years + 13) as f32 * 0.02 + 0.5;
    let settled = reduce || motion::elapsed("since", (), Some(wave), window, cx) >= wave;
    let hot = model.hot();
    let mut ends: Vec<_> = model.span.map_or(Vec::new(), |span| span.ends().to_vec());
    ends.dedup();
    let outlined: Vec<_> = hot.filter(|hot| !ends.contains(hot)).into_iter().collect();
    let edged: Vec<_> = outlined
        .iter()
        .copied()
        .filter(|cell| cell.is_total())
        .collect();
    let css = Transition::css(0.15, Ease::CSS_EASE);
    let fade = Transition::tween(0.12, Ease::OUT);
    let shown = motion::presence_list("ends", &ends, css, css, window, cx);
    let edges = motion::presence_list("edges", &edged, css, css, window, cx);
    let outlines = motion::presence_list("outlines", &outlined, fade, fade, window, cx);
    let progress = |list: &[motion::Present<ReturnsCalendarCell>], cell, at_once: bool| {
        let item = list.iter().find(|item| item.key == cell);
        item.map_or(0., |item| match item.presence.open {
            true if item.initial || at_once => 1.,
            _ => item.presence.progress,
        })
    };
    let press = pointer("press", window, cx);
    let pressed: Vec<_> = focused
        .filter(|_| press.pressed && !reduce)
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
    // Pointing at a total replays its year, but not while a range of years is being made.
    let replayed = hot
        .filter(|hot| hot.is_total() && !matches!(model.span, Some(Span::Years(..))) && !reduce)
        .map(|hot| hot.year);

    let device = window.scale_factor();
    let origin = bounds.origin.map(f32::from);
    let snap = |at: f32| (at * device).round() / device;
    let mut looks = Vec::with_capacity(count);
    let mut buttons = Vec::with_capacity(count);
    let mut numbers = Vec::new();
    for (index, handle) in handles.into_iter().enumerate() {
        let cell = ReturnsCalendarCell::at(index);
        let value = returns.value(cell);
        let (left, width) = layout.column(cell.month);
        let top = layout.row(cell.year);
        let [x0, x1] = [left, left + width].map(|x| snap(origin.x + x) - origin.x);
        let [y0, y1] = [top, top + layout.cell].map(|y| snap(origin.y + y) - origin.y);
        let area = [x0, y0, x1 - x0, y1 - y0];
        let on = hot == Some(cell);
        let dim = match (model.span, hot) {
            (Some(span), _) => !span.lights(cell),
            (None, Some(hot)) => {
                hot.year != cell.year && (cell.is_total() || hot.month != cell.month)
            }
            (None, None) => false,
        };
        let strength = ((value.abs() / RANGE).min(1.)) as f32;
        let ringed = focused == Some(cell) && focus_visible(("ring", index), &handle, window, cx);
        let deep = if cell.is_total() { 0.04 } else { 0.08 };
        let tap = 1. - deep * progress(&presses, cell, false);
        if focused == Some(cell) {
            model
                .state
                .update(cx, |state, _| state.tap = Some((cell, tap)));
        }
        let look = window.with_id(("cell", index), |window| {
            let (opacity, scale) = if cell.is_total() {
                let delay = 0.02 * (cell.year + 13) as f32;
                let fade = match reduce {
                    true => Transition::NONE,
                    false => Transition::tween(0.4, Ease::OUT).delay(delay),
                };
                let start = if reduce { 1. } else { 0. };
                (animated_from("arrival", start, 1., fade, window, cx), 1.)
            } else {
                let lift = if settled && on && !reduce { 1.15 } else { 1. };
                let replaying = replayed == Some(cell.year);
                arrival(cell, lift, settled, replaying, reduce, window, cx)
            };
            let fill = if cell.is_total() {
                if on {
                    theme.background
                } else {
                    alpha(theme.foreground, 0.06)
                }
            } else {
                let percent = (strength * 55. + if on { 24. } else { 8. }).round();
                alpha(hue(value, cx), percent / 100.)
            };
            let fade = Transition::css(0.2, Ease::TAILWIND);
            let dimmed = animated("dim", if dim { 0.35 } else { 1. }, fade, window, cx);
            Look {
                area,
                scale: scale * tap,
                fill: animated("fill", fill, css, window, cx),
                opacity: opacity.clamp(0., 1.) * dimmed,
                end: progress(&shown, cell, false),
                edge: progress(&edges, cell, false),
                outline: progress(&outlines, cell, reduce),
                hue: hue(value, cx),
                focus: ringed.then_some(tap),
            }
        });
        let number = if cell.is_total() {
            Some((format!("{}%", signed(value, 0)), ink(value, cx)))
        } else {
            let room = value.abs() >= 4. && f32::from(bounds.size.width) >= NUMBERS_FROM;
            let color = alpha(theme.foreground, (85. + strength * 15.).round() / 100.);
            room.then(|| (format!("{}", round(value)), color))
        };
        numbers.extend(number.map(|(number, color)| {
            let number = div()
                .absolute()
                .left(px(left))
                .top(px(top))
                .w(px(width))
                .h(px(layout.cell))
                .flex()
                .items_center()
                .justify_center()
                .mono()
                .medium()
                .text_color(color.opacity(look.opacity))
                .child(text(number).tabular().nowrap());
            effect(number).transform(crate::Transform::new().scale(look.scale))
        }));
        looks.push(look);

        let (clicked, cleared) = (model.clone(), model.clone());
        let button = layout.button(cell);
        let year = returns.years[cell.year].to_string();
        let value = signed(value, 1);
        let (template, month) = match model.labels.month_names.get(cell.month) {
            Some(month) => (&model.labels.month_cell, month.as_ref()),
            None => (&model.labels.year_cell, ""),
        };
        let says = [("month", month), ("year", &year), ("value", &value)];
        buttons.push(
            div()
                .id(("button", index))
                .absolute()
                .left(button.left())
                .top(button.top())
                .w(button.size.width)
                .h(button.size.height)
                .role(Role::Button)
                .aria_label(fill(template, &says))
                .aria_toggled(ends.contains(&cell).into())
                .cursor(CursorStyle::PointingHand)
                .track_focus(&handle)
                .on_click(move |_, window, cx| {
                    let next = ReturnsCalendarSelection::clicked(clicked.selection, cell);
                    clicked.select(next, window, cx);
                })
                .on_key_down(move |event, window, cx| {
                    if event.keystroke.key == "escape" {
                        cleared.select(None, window, cx);
                    }
                }),
        );
    }

    let names = names(model, layout, window, cx);
    let moving = model.clone();
    press
        .track(div().id("months").size_full().relative())
        .on_mouse_move(move |event, _, cx| {
            let at = (event.position - bounds.origin).map(f32::from);
            let cell = layout
                .cell_at(at.x, at.y)
                .filter(|cell| moving.returns.has(*cell));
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
        .children(names)
        .child(paint(looks, cx).cover())
        .children(numbers)
        .children(buttons)
        .into_any_element()
}

/// A month's opacity and scale: a diagonal wave at first, then the lift under the pointer, or a
/// pulse that runs through the year.
fn arrival(
    cell: ReturnsCalendarCell,
    lift: f32,
    settled: bool,
    replaying: bool,
    reduce: bool,
    window: &mut Window,
    cx: &mut App,
) -> (f32, f32) {
    if reduce {
        return (1., 1.);
    }
    const PULSE: f32 = 0.36;
    let delay = cell.month as f32 * 0.035;
    let run = Some(if replaying { delay + PULSE } else { 0. });
    let since = motion::elapsed("replay", replaying, run, window, cx);
    let spring = if settled {
        motion::SPRING_PRESS
    } else {
        motion::SPRING_PRESS.delay((cell.year + cell.month) as f32 * 0.02)
    };
    let (scale, transition) = if replaying {
        let progress = ((since - delay) / PULSE).clamp(0., 1.);
        let scale = motion::keyframes(&[1., 1.1, 1.], &[], Ease::OUT, progress);
        (scale, Transition::NONE)
    } else {
        (lift, spring)
    };
    let opacity = animated_from("opacity", 0., 1., spring, window, cx);
    let scale = animated_from("scale", 0.6, scale, transition, window, cx);
    (opacity, scale)
}

/// The names of the columns and the rows.
fn names(model: &Model, layout: Layout, window: &mut Window, cx: &mut App) -> Vec<gpui::Div> {
    let theme = *cx.theme();
    let hot = model.hot();
    let mut color = |id: ElementId, on: bool, window: &mut Window| {
        let color = if on {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        animated(id, color, Transition::css(0.2, Ease::TAILWIND), window, cx)
    };
    let labels = &model.labels;
    let columns = labels.month_initials.iter().chain([&labels.year]);
    let mut names = Vec::new();
    for (month, name) in columns.enumerate() {
        let (left, width) = layout.column(month);
        let on = hot.is_some_and(|hot| hot.month == month);
        names.push(
            div()
                .absolute()
                .left(px(left))
                .top_0()
                .w(px(width))
                .flex()
                .justify_center()
                .text_color(color(("month", month).into(), on, window))
                .child(text(name.clone()).nowrap()),
        );
    }
    for (row, year) in model.returns.years.iter().enumerate() {
        let on = hot.is_some_and(|hot| hot.year == row);
        let year: String = year.to_string().chars().skip(2).collect();
        names.push(
            div()
                .absolute()
                .left_0()
                .top(px(layout.row(row)))
                .w(px(NAMES))
                .h(px(layout.cell))
                .flex()
                .items_center()
                .justify_end()
                .pr_1p5()
                .mono()
                .text_color(color(("year", row).into(), on, window))
                .child(text(format!("’{year}")).tabular().nowrap()),
        );
    }
    names
}

/// Points at the cell that the keyboard has reached.
fn follow_focus(
    model: &Model,
    focused: Option<ReturnsCalendarCell>,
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

/// Cells of the same color are one path.
fn paint(looks: Vec<Look>, cx: &App) -> gpui::Canvas<()> {
    let theme = *cx.theme();
    drawing(move |bounds, window, _| {
        let at = Placement::at(bounds.origin, 1.);
        let mut fills: Vec<(Hsla, SvgPathBuilder)> = Vec::new();
        for look in &looks {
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
        for look in &looks {
            // A line from `from` to `to` pixels outside the cell.
            let mut line = |from: f32, to: f32, color: Hsla, scale: f32| {
                let middle = (from + to) / 2.;
                let area = grown(look.area, middle, scale);
                let path = rounded(SvgPath::builder(), area, (4. + middle) * scale);
                let stroke = Stroke::new((to - from) * scale);
                path.build().stroke(stroke, at, color, window);
            };
            if look.edge > 0. {
                let color = theme.border_strong.opacity(look.edge * look.opacity);
                line(-look.edge, 0., color, look.scale);
            }
            if look.end > 0. {
                let color = theme.foreground.opacity(look.end * look.opacity);
                line(-1.5 * look.end, 0., color, look.scale);
            }
            if look.outline > 0. {
                let color = look.hue.opacity(look.outline * look.opacity);
                line(-1.5, 0., color, look.scale);
            }
            if let Some(tap) = look.focus {
                line(2., 4., theme.ring, tap);
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pointer_finds_the_cells() {
        let layout = Layout::new(px(480.));
        for index in 0..26 {
            let cell = ReturnsCalendarCell::at(index);
            let middle = layout.button(cell).center().map(f32::from);
            assert_eq!(layout.cell_at(middle.x, middle.y), Some(cell));
        }
        assert_eq!(layout.cell_at(10., 40.), None);
        assert_eq!(layout.cell_at(100., 8.), None);
    }
}
