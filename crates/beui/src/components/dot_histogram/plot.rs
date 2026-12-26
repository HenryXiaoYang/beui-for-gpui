//! The plot: its brush, the canvas, and the labels over it.

use super::{
    BinRange, DotHistogramBrush, FADE, State, View,
    dots::{PAD, Pose, pile_grid, timeline_base},
    paint::{Ink, canvas},
    simulation::BrushBox,
};
use crate::{
    format::to_fixed,
    interaction::{DragPhase, draggable, focus_visible},
    prelude::*,
    shared::xy::{RangeInput, fill as fill_text, in_view, placed},
    tooltip::Tooltip,
    vector::drawing,
};
use gpui::{Bounds, CursorStyle, HoverListenerMode, Point};

/// What a press on the plot would do: start a selection, move one of its edges, or move all of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Grip {
    New,
    Start,
    End,
    Move,
}

impl Grip {
    fn cursor(self, pressed: bool) -> CursorStyle {
        match self {
            Self::New => CursorStyle::Crosshair,
            Self::Start | Self::End => CursorStyle::ResizeLeftRight,
            Self::Move if pressed => CursorStyle::ClosedHand,
            Self::Move => CursorStyle::OpenHand,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Drag {
    grip: Grip,
    /// Where it was pressed, in columns.
    from: f32,
    previous: Option<BinRange>,
    /// False until the pointer changes something.
    moved: bool,
}

/// How far outside an edge still grabs it.
const EDGE_REACH: f32 = 8.;
/// Selections in the thin tails are only a few dots tall, so the box can be grabbed up to here.
const MIN_GRAB_HEIGHT: f32 = 44.;

impl Drag {
    /// What it selects with the pointer at `position`, in columns out of `count`.
    fn to(&self, position: f32, count: usize, brush: DotHistogramBrush) -> BinRange {
        let bin_at = |position: f32| (position.max(0.) as usize).min(count - 1);
        let (grip, Some((low, high))) = (self.grip, self.previous) else {
            return self.fresh(bin_at, position, brush);
        };
        if grip == Grip::New {
            return self.fresh(bin_at, position, brush);
        }
        let shift = (position - self.from + 0.5).floor() as isize;
        if grip == Grip::Move {
            let by = shift.min((count - high) as isize).max(-(low as isize));
            return (
                low.saturating_add_signed(by),
                high.saturating_add_signed(by),
            );
        }
        // An edge dragged past the other one swaps with it, and the box never gets thinner than a
        // column.
        let (fixed, held) = if grip == Grip::Start {
            (high, low)
        } else {
            (low, high)
        };
        let edge = held.saturating_add_signed(shift).min(count);
        match (edge == fixed, grip) {
            (true, Grip::Start) => (fixed - 1, fixed),
            (true, _) => (fixed, fixed + 1),
            _ => (edge.min(fixed), edge.max(fixed)),
        }
    }

    fn fresh(
        &self,
        bin_at: impl Fn(f32) -> usize,
        position: f32,
        brush: DotHistogramBrush,
    ) -> BinRange {
        let (first, bin) = (bin_at(self.from), bin_at(position));
        match brush {
            DotHistogramBrush::Below => (0, bin + 1),
            DotHistogramBrush::Range => (first.min(bin), first.max(bin) + 1),
        }
    }
}

/// What a press at `at` takes hold of. `base` is the height of the plot's floor.
fn grip_at(brush: Option<BrushBox>, at: [f32; 2], base: f32) -> Grip {
    let [x, y] = at;
    let Some(brush) = brush else {
        return Grip::New;
    };
    let outside = x < brush.left - EDGE_REACH || x > brush.right + EDGE_REACH;
    if outside || y < (brush.top - EDGE_REACH).min(base - MIN_GRAB_HEIGHT) {
        return Grip::New;
    }
    // A narrow box keeps its middle third for moving.
    let inside = EDGE_REACH.min((brush.right - brush.left) / 3.);
    if x > brush.right - inside {
        Grip::End
    } else if x < brush.left + inside {
        Grip::Start
    } else {
        Grip::Move
    }
}

/// Centres a label of `size` on `center` without leaving the plot.
fn clamp_label(center: f32, size: f32, width: f32) -> f32 {
    (center - size / 2.).min(width - size).max(0.)
}

/// `offsetWidth`, which is a whole number.
fn offset_width(size: gpui::Size<Pixels>) -> f32 {
    f32::from(size.width).round()
}

impl View {
    /// How high the tallest of these columns is, with some space above.
    fn column_top(&self, tallest: usize, size: (f32, f32)) -> f32 {
        let grid = pile_grid(&self.model, size);
        let rows = tallest.div_ceil(grid.per_row) as f32;
        (size.1 - 1. - rows * grid.pitch - PAD).max(0.)
    }

    /// The box around the selection, from its tallest column down to the floor.
    fn brush(&self, state: &State, size: (f32, f32)) -> Option<BrushBox> {
        let (low, high) = state.range.filter(|_| !state.released)?;
        let column = size.0 / self.model.bins.len() as f32;
        let counts = self.model.bins[low..high].iter().map(|bin| bin.count);
        Some(BrushBox {
            left: low as f32 * column,
            right: high as f32 * column,
            top: self.column_top(counts.max().unwrap_or(0), size),
        })
    }

    pub(super) fn plot(
        &self,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = *cx.theme();
        let still = motion::reduced_motion(cx);
        let size = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        let (width, height) = size;
        let column = width / self.model.bins.len() as f32;

        let state = self.state.read(cx);
        let brush = self.brush(state, size);
        let idle = state.range.is_none() && state.drag.is_none() && !state.released;
        let hover = state.hover.filter(|_| idle);
        let (range, released, dragging) = (state.range, state.released, state.drag.is_some());
        let (selection, grip, ends) = (state.selection.clone(), state.grip, state.ends.clone());
        let pose = Pose {
            size,
            released,
            range,
            hover,
            brush,
        };
        let visible = still || in_view(bounds, 0.2, window);
        let now = motion::now(cx);
        let ink = Ink {
            text: theme.foreground,
            selected: self.props.color,
            glows: theme.foreground.l > 0.5,
        };
        let years = self.model.years;
        let (awake, canvas, shown_box) = self.state.update(cx, |state, _| {
            let dots = &mut state.dots;
            let awake = dots.frame(&self.model, pose, &selection, visible, still, now);
            let canvas = dots.shown.then(|| {
                let base = timeline_base(height);
                canvas(
                    &dots.sim,
                    bounds.origin,
                    &mut dots.painted,
                    ink,
                    base,
                    years,
                )
            });
            (awake, canvas, dots.sim.brush)
        });
        if awake {
            window.request_animation_frame();
        }

        let grip = if released { Grip::New } else { grip };
        let chip = self.chip(
            range.filter(|_| !released),
            selection.count,
            shown_box,
            width,
            dragging,
            window,
            cx,
        );
        let card = self.card(hover, size, column, window, cx);
        let start = range.map_or(0, |(low, _)| low);
        let end = range.map_or(self.model.bins.len(), |(_, high)| high) - 1;
        let ringed = [0, 1].map(|i| focus_visible(("ring", i), &ends[i], window, cx));
        let inputs = [
            self.input(0, (start, end), released, &ends[0]),
            self.input(1, (start, end), released, &ends[1]),
        ];
        div()
            .relative()
            .size_full()
            .when(ringed.contains(&true) && !released, |this| {
                this.child(
                    div()
                        .absolute()
                        .inset(px(-6.))
                        .rounded(px(10.))
                        .border_2()
                        .border_color(theme.ring),
                )
            })
            .children(canvas)
            .child(self.surface(bounds, grip, dragging, window, cx))
            .children(chip)
            .children(card)
            .children(inputs)
            .child(self.axis(theme.muted_foreground))
            .into_any_element()
    }

    /// Takes the pointer. A press grabs the selection it lands on, or starts a new one anywhere
    /// else. Pressing while the timeline is open puts the dots back and starts over.
    fn surface(
        &self,
        bounds: Bounds<Pixels>,
        grip: Grip,
        dragging: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let size = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        let count = self.model.bins.len();
        let local = move |at: Point<Pixels>| (at - bounds.origin).map(f32::from);
        let position = move |x: f32| {
            if size.0 > 0. {
                x / size.0 * count as f32
            } else {
                0.
            }
        };
        let (moving, leaving) = (self.clone(), self.state.clone());
        let element = div()
            .id("surface")
            .cover()
            .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
            .on_mouse_move(move |event, _, cx| {
                let at = local(event.position);
                moving.state.update(cx, |state, cx| {
                    if state.drag.is_some() {
                        return;
                    }
                    let grip = grip_at(moving.brush(state, size), [at.x, at.y], size.1 - 1.);
                    let bin = (position(at.x).max(0.) as usize).min(count - 1);
                    let hover = if state.released {
                        state.hover
                    } else {
                        Some(bin)
                    };
                    if (state.grip, state.hover) != (grip, hover) {
                        (state.grip, state.hover) = (grip, hover);
                        cx.notify();
                    }
                });
            })
            .on_hover(move |hovered, _, cx| {
                if !hovered {
                    leaving.update(cx, |state, cx| {
                        if state.hover.take().is_some() {
                            cx.notify();
                        }
                    });
                }
            });
        let view = self.clone();
        draggable("drag", element, window, cx, move |event, window, cx| {
            let at = local(event.position);
            let position = position(at.x);
            match event.phase {
                DragPhase::Start => view.press([at.x, at.y], position, size, window, cx),
                DragPhase::Move => {
                    let Some(mut drag) = view.state.read(cx).drag else {
                        return;
                    };
                    let column = size.0 / count as f32;
                    if !drag.moved && (position - drag.from).abs() * column < 4. {
                        return;
                    }
                    drag.moved = true;
                    view.state.update(cx, |state, _| state.drag = Some(drag));
                    let range = drag.to(position, count, view.props.brush);
                    view.commit(Some(range), window, cx);
                }
                DragPhase::End => {
                    let drag = view.state.update(cx, |state, cx| {
                        cx.notify();
                        state.drag.take()
                    });
                    match drag {
                        Some(drag) if drag.grip == Grip::New && !drag.moved => {
                            view.clear(window, cx)
                        }
                        Some(drag) if drag.grip == Grip::New && view.props.auto_release => {
                            view.release(true, cx)
                        }
                        _ => {}
                    }
                }
            }
        })
        .cursor(grip.cursor(dragging))
        .when(dragging, |this| {
            // The pointer can leave the plot while it drags.
            this.child(drawing(move |_, window, _| {
                window.set_window_cursor_style(grip.cursor(true))
            }))
        })
    }

    fn press(
        &self,
        at: [f32; 2],
        position: f32,
        size: (f32, f32),
        window: &mut Window,
        cx: &mut App,
    ) {
        let fresh = self.state.update(cx, |state, cx| {
            let brush = self.brush(state, size);
            let grip = grip_at(brush, at, size.1 - 1.);
            // With a selection on screen, wait: a press that never moves clears it instead.
            let fresh = grip == Grip::New && brush.is_none();
            let drag = Drag {
                grip,
                from: position,
                previous: state.range,
                moved: fresh,
            };
            (state.grip, state.hover, state.drag) = (grip, None, Some(drag));
            if fresh {
                state.released = false;
            }
            cx.notify();
            fresh.then_some(drag)
        });
        if let Some(drag) = fresh {
            let range = drag.to(position, self.model.bins.len(), self.props.brush);
            self.commit(Some(range), window, cx);
        }
    }

    fn clear(&self, window: &mut Window, cx: &mut App) {
        self.release(false, cx);
        self.commit(None, window, cx);
    }

    /// The label that rides on the selection, with a button to clear it.
    #[expect(clippy::too_many_arguments, reason = "all of it is this frame's")]
    fn chip(
        &self,
        range: Option<BinRange>,
        count: usize,
        shown_box: BrushBox,
        width: f32,
        dragging: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<impl IntoElement + use<>> {
        let theme = *cx.theme();
        let presence = presence("chip", range.is_some(), FADE, FADE, window, cx)?;
        // It keeps its text while it fades out.
        let (range, count) = self.state.update(cx, |state, _| {
            if let Some(range) = range {
                state.chip = Some((range, count));
            }
            state.chip
        })?;
        let range = self.describe(range);
        let label = self.counted(&self.props.labels.range_chip, count, "range", &range);
        let chip = div()
            .flex()
            .items_center()
            .gap_1()
            .rounded_full()
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .py_0p5()
            .pr_0p5()
            .pl_2()
            .mono()
            .type_ratio(11.)
            .text_color(theme.foreground)
            .child(text(label).tabular().nowrap())
            .child(self.clear_button(!dragging && presence.open, window, cx));
        let chip = effect(chip).opacity(presence.progress);
        Some(placed(chip, move |size, _, _, _| {
            let center = (shown_box.left + shown_box.right) / 2.;
            let x = clamp_label(center, offset_width(size), width);
            point(px(x), px((shown_box.top - 32.).max(-10.)))
        }))
    }

    fn clear_button(
        &self,
        enabled: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement + use<> {
        let theme = *cx.theme();
        let label = &self.props.labels.clear;
        let pointer = pointer("clear-pointer", window, cx);
        let focus = window
            .use_keyed_state("clear-focus", cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let ringed = focus_visible("clear-ring", &focus, window, cx);
        let (fill, color) = if pointer.hovered {
            (theme.muted, theme.foreground)
        } else {
            (gpui::transparent_black(), theme.muted_foreground)
        };
        let fill = animated("clear-fill", fill, Transition::CSS, window, cx);
        let color = animated("clear-color", color, Transition::CSS, window, cx);
        let view = self.clone();
        let button = div()
            .id("clear")
            .role(gpui::Role::Button)
            .aria_label(label.clone())
            .track_focus(&focus.tab_stop(true))
            // It takes the pointer from 8px around what it shows.
            .size_9()
            .flex()
            .items_center()
            .justify_center()
            .when(enabled, |this| {
                pointer.track(this.occlude().cursor_pointer())
            })
            .on_click(move |event, window, cx| {
                view.clear(window, cx);
                // Opened by keyboard: keep focus in the chart once this button is gone.
                if matches!(event, gpui::ClickEvent::Keyboard(_)) {
                    let end = view.state.read(cx).ends[1].clone();
                    end.focus(window, cx);
                }
            })
            .child(
                div()
                    .relative()
                    .size_5()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(fill)
                    .when(ringed, |this| {
                        this.child(box_shadow(px(10.), [ring(2., theme.ring)]))
                    })
                    .child(lucide::X.size_3().text_color(color)),
            );
        div().flex_none().size_5().relative().child(
            div().absolute().inset(px(-8.)).child(
                Tooltip::new("clear-tip")
                    .label(label.clone())
                    // From the edge of the circle, not of the area around it.
                    .side_offset(px(0.))
                    .child(button),
            ),
        )
    }

    /// What the column under the pointer holds.
    fn card(
        &self,
        hover: Option<usize>,
        size: (f32, f32),
        column: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<impl IntoElement + use<>> {
        let theme = *cx.theme();
        let presence = presence("card", hover.is_some(), FADE, FADE, window, cx);
        // It glides between columns, and appears in place on the first one.
        let (index, was_open) = self.state.update(cx, |state, _| {
            state.card = hover.or(state.card);
            let was_open = std::mem::replace(&mut state.card_open, hover.is_some());
            (state.card, was_open)
        });
        let (presence, index) = (presence?, index?);
        let bin = self.model.bins.get(index)?;
        let share = bin.count as f64 / self.model.dots.len() as f64 * 100.;
        let labels = &self.props.labels;
        let count = self.counted(
            &labels.count_share,
            bin.count,
            "share",
            &format!("{}%", to_fixed(share, 1)),
        );
        let card = div()
            .flex()
            .flex_col()
            .gap_0p5()
            .rounded_lg()
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .px_2()
            .py_1()
            .mono()
            .type_px(11., 13.75)
            .child(
                div()
                    .text_color(theme.muted_foreground)
                    .child(text(self.describe((index, index + 1))).tabular().nowrap()),
            )
            .child(
                div()
                    .text_color(theme.foreground)
                    .child(text(count).tabular().nowrap()),
            );
        let center = (index as f32 + 0.5) * column;
        let top = (self.column_top(bin.count, size) - 44.).max(0.);
        let jump = (hover.is_some() && !was_open) || motion::reduced_motion(cx);
        let card = effect(card).opacity(presence.progress);
        Some(placed(card, move |card, plot, window, cx| {
            let x = clamp_label(center, offset_width(card), plot.width.into());
            let spring = motion::SPRING_GLIDE;
            let [x, y] = motion::follow_or_jump("card-at", [x, top], jump, spring, window, cx);
            point(px(x), px(y))
        }))
    }

    /// One end of the range, for the keyboard and assistive technology.
    fn input(
        &self,
        end: usize,
        (low, high): BinRange,
        disabled: bool,
        focus: &gpui::FocusHandle,
    ) -> impl IntoElement + use<> {
        let (labels, bins) = (&self.props.labels, &self.model.bins);
        let (value, label, text) = if end == 0 {
            (low, &labels.range_start, bins[low].low)
        } else {
            (high, &labels.range_end, bins[high].high)
        };
        let input = RangeInput {
            label: fill_text(label, &[("label", &self.props.label)]),
            value,
            count: bins.len(),
            text: (self.props.format_value)(text),
            focus: focus.clone(),
            disabled,
        };
        let (view, escaping) = (self.clone(), self.clone());
        let element = div().id(("end", end)).absolute().size(px(1.));
        input
            .attach(element, move |next, window, cx| {
                let range = if end == 0 {
                    (next, next.max(high) + 1)
                } else {
                    (next.min(low), next + 1)
                };
                view.commit(Some(range), window, cx);
            })
            .on_key_down(move |event, window, cx| {
                if event.keystroke.key == "escape" && !disabled {
                    escaping.commit(None, window, cx);
                }
            })
    }

    fn axis(&self, color: Hsla) -> impl IntoElement + use<> {
        let (min, max) = (self.model.min, self.model.max);
        let labels = self.model.ticks.iter().map(|tick| {
            let position = ((tick - min) / if max == min { 1. } else { max - min }) as f32;
            let label = text((self.props.format_value)(*tick)).tabular().nowrap();
            let shift = match position {
                p if p <= 0. => 0.,
                p if p >= 1. => 1.,
                _ => 0.5,
            };
            (position, shift, label)
        });
        div()
            .absolute()
            .left_0()
            .right_0()
            .top_full()
            .mt_2()
            .h_4()
            .mono()
            .type_ratio(11.)
            .text_color(color)
            .children(labels.map(|(position, shift, label)| {
                placed(label, move |size, container, _, _| {
                    point(container.width * position - size.width * shift, px(0.))
                })
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drag(grip: Grip, from: f32, previous: Option<BinRange>) -> Drag {
        Drag {
            grip,
            from,
            previous,
            moved: true,
        }
    }

    #[test]
    fn drags_select_whole_columns() {
        use DotHistogramBrush::{Below, Range};
        let new = drag(Grip::New, 5.5, None);
        assert_eq!(new.to(8.2, 10, Range), (5, 9));
        assert_eq!(new.to(-3., 10, Range), (0, 6));
        assert_eq!(new.to(99., 10, Range), (5, 10));
        assert_eq!(new.to(2.1, 10, Below), (0, 3));
    }

    #[test]
    fn a_selection_moves_and_resizes_within_the_plot() {
        let to = |grip, position| drag(grip, 5., Some((3, 6))).to(position, 10, Default::default());
        assert_eq!(to(Grip::Move, 7.), (5, 8));
        assert_eq!(to(Grip::Move, -20.), (0, 3));
        assert_eq!(to(Grip::Move, 20.), (7, 10));
        assert_eq!(to(Grip::Start, 4.), (2, 6));
        // Past the other edge they swap, and a column always stays.
        assert_eq!(to(Grip::Start, 8.), (5, 6));
        assert_eq!(to(Grip::Start, 10.), (6, 8));
        assert_eq!(to(Grip::End, 2.), (3, 4));
        assert_eq!(to(Grip::End, -9.), (0, 3));
    }

    #[test]
    fn a_press_takes_hold_of_the_nearest_part() {
        let brush = Some(BrushBox {
            left: 100.,
            right: 200.,
            top: 50.,
        });
        let at = |x, y| grip_at(brush, [x, y], 287.);
        assert_eq!(at(93., 100.), Grip::Start);
        assert_eq!(at(207., 100.), Grip::End);
        assert_eq!(at(150., 100.), Grip::Move);
        assert_eq!(at(150., 30.), Grip::New);
        assert_eq!(at(80., 100.), Grip::New);
        assert_eq!(grip_at(None, [150., 100.], 287.), Grip::New);
    }
}
