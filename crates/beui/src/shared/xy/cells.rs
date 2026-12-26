//! What calendars of cells share: one cell is pointed at or has the focus, a click pins it, a
//! second one ends a range, and a tooltip hangs from the cell that counts.

use super::rounded_rect;
use crate::{
    motion::Present,
    prelude::*,
    tooltip::Tooltip,
    vector::{Placement, Stroke, SvgPath, SvgPathBuilder},
};
use gpui::{Bounds, Context, Entity, FocusHandle, HoverListenerMode};

/// What the tooltip hangs from. Two visits to a cell count as two.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Tip {
    Visit(usize),
    Pinned,
}

/// What the pointer can be over. The tooltip belongs to the grid.
#[derive(Clone, Copy)]
pub(crate) enum Part {
    Grid,
    Tooltip,
}

/// Cells of type `C`, and the selection `S` that clicks on them make.
pub(crate) struct Cells<C, S> {
    pub selection: Option<S>,
    pub hover: Option<C>,
    /// Counts the times `hover` was set.
    visits: usize,
    /// The cell the pointer was over last.
    entered: Option<C>,
    /// Whether the pointer is over each [`Part`].
    over: [bool; 2],
    /// The cell that has the keyboard's focus.
    focused: Option<C>,
    /// How a press shrinks that cell, which its tooltip follows.
    pub tap: Option<(C, f32)>,
    /// The tooltip that Escape or a press outside put away.
    dismissed: Option<Tip>,
}

impl<C: Copy + PartialEq + 'static, S: Copy + 'static> Cells<C, S> {
    pub fn new(selection: Option<S>) -> Self {
        Self {
            selection,
            hover: None,
            visits: 0,
            entered: None,
            over: [false; 2],
            focused: None,
            tap: None,
            dismissed: None,
        }
    }

    fn set_hover(&mut self, hover: Option<C>, cx: &mut Context<Self>) {
        self.hover = hover;
        self.visits += 1;
        cx.notify();
    }

    /// The pointer moved over `cell`, or over none.
    pub fn enter(&mut self, cell: Option<C>, cx: &mut Context<Self>) {
        if self.entered != cell {
            self.entered = cell;
            if cell.is_some() {
                self.set_hover(cell, cx);
            }
        }
    }

    /// Selects `next`, which is up to the owner when it is `controlled`.
    pub fn select(&mut self, next: Option<S>, controlled: bool, cx: &mut Context<Self>) {
        if self.dismissed == Some(Tip::Pinned) {
            self.dismissed = None;
        }
        if !controlled {
            self.selection = next;
        }
        cx.notify();
    }

    /// The cell with the tooltip, and whether it shows: the `end` of a range, or else the one that
    /// is pointed at, or else the `pinned` one.
    pub fn tip(
        &self,
        end: Option<C>,
        hover: Option<C>,
        pinned: Option<C>,
    ) -> Option<(C, Tip, bool)> {
        let (cell, tip) = match (end, hover, pinned) {
            (Some(end), ..) => (end, Tip::Pinned),
            (None, Some(hover), _) => (hover, Tip::Visit(self.visits)),
            (None, None, pinned) => (pinned?, Tip::Pinned),
        };
        Some((cell, tip, self.dismissed != Some(tip)))
    }
}

/// The pointer came to or left a part. The cell is let go when it has left both, and going from
/// one to the other may be told in any order.
pub(crate) fn over<C: Copy + PartialEq + 'static, S: Copy + 'static>(
    state: &Entity<Cells<C, S>>,
    part: Part,
    hovered: bool,
    window: &mut Window,
    cx: &mut App,
) {
    state.update(cx, |state, _| {
        state.over[part as usize] = hovered;
        if matches!(part, Part::Grid) && !hovered {
            state.entered = None;
        }
    });
    let state = state.clone();
    window.defer(cx, move |_, cx| {
        state.update(cx, |state, cx| {
            if state.over == [false; 2] && state.hover.is_some() {
                state.set_hover(None, cx);
            }
        });
    });
}

/// Points at the cell that the keyboard has reached.
pub(crate) fn follow_focus<C: Copy + PartialEq + 'static, S: Copy + 'static>(
    state: &Entity<Cells<C, S>>,
    focused: Option<C>,
    window: &mut Window,
    cx: &mut App,
) {
    let moved = state.update(cx, |state, _| {
        std::mem::replace(&mut state.focused, focused) != focused
    });
    if moved {
        let state = state.clone();
        window.defer(cx, move |_, cx| {
            state.update(cx, |state, cx| state.set_hover(focused, cx));
        });
    }
}

/// A focus handle for each of `count` cells.
pub(crate) fn focus_handles(count: usize, window: &mut Window, cx: &mut App) -> Vec<FocusHandle> {
    let handles = window.use_keyed_state("handles", cx, |_, _| Vec::<FocusHandle>::new());
    handles.update(cx, |handles, cx| {
        while handles.len() < count {
            handles.push(cx.focus_handle().tab_stop(true));
        }
        handles[..count].to_vec()
    })
}

/// How far the item with this key has appeared. One that was there at first is, and so are all
/// that are open with `at_once`.
pub(crate) fn appeared<K: PartialEq>(list: &[Present<K>], key: &K, at_once: bool) -> f32 {
    let item = list.iter().find(|item| item.key == *key);
    item.map_or(0., |item| {
        if item.presence.open && (item.initial || at_once) {
            1.
        } else {
            item.presence.progress
        }
    })
}

/// The tooltip of `cell`, whose box in the window is `anchor`. The pointer can move onto it.
/// Escape puts it away and calls `clear`, if a cell has the focus.
pub(crate) fn cell_tooltip<C: Copy + PartialEq + 'static, S: Copy + 'static>(
    id: ElementId,
    state: &Entity<Cells<C, S>>,
    (cell, tip, open): (C, Tip, bool),
    anchor: Bounds<Pixels>,
    content: AnyElement,
    clear: impl Fn(&mut Window, &mut App) + 'static,
    cx: &App,
) -> Tooltip {
    let tap = match state.read(cx).tap {
        Some((pressed, tap)) if pressed == cell => tap,
        _ => 1.,
    };
    let size = anchor.size.map(|length| length * tap);
    let anchor = Bounds::centered_at(anchor.center(), size);
    let (hovering, dismissing) = (state.clone(), state.clone());
    let content = div().relative().child(content).child(
        div()
            .id("surface-hover")
            .absolute()
            // The surface's padding and border.
            .left(px(-13.))
            .right(px(-13.))
            .top(px(-5.))
            .bottom(px(-5.))
            .hover_listener_mode(HoverListenerMode::InputModalityIndependent)
            .on_hover(move |hovered, window, cx| {
                over(&hovering, Part::Tooltip, *hovered, window, cx);
            }),
    );
    Tooltip::new(id)
        .anchor(anchor)
        .open(open)
        .on_open_change(move |open, window, cx| {
            if open {
                return;
            }
            let focused = dismissing.update(cx, |state, cx| {
                state.dismissed = Some(tip);
                cx.notify();
                state.focused.is_some()
            });
            // Escape reaches only the tooltip, but it clears the range as well.
            if focused && window.last_input_was_keyboard() && window.is_window_active() {
                clear(window, cx);
            }
        })
        .content(content)
}

/// Rounded cells, with one path for all of the same color.
#[derive(Default)]
pub(crate) struct Fills(Vec<(Hsla, SvgPathBuilder)>);

impl Fills {
    /// `area` scaled around its middle.
    pub fn add(&mut self, area: [f32; 4], scale: f32, color: Hsla) {
        let index = match self.0.iter().position(|(known, _)| *known == color) {
            Some(index) => index,
            None => {
                self.0.push((color, SvgPath::builder()));
                self.0.len() - 1
            }
        };
        let path = std::mem::take(&mut self.0[index].1);
        self.0[index].1 = rounded(path, grown(area, 0., scale), 4. * scale);
    }

    pub fn paint(self, at: Placement, window: &mut Window) {
        for (color, path) in self.0 {
            path.build().fill(at, color, window);
        }
    }
}

/// Paints a line around a cell, from `from` to `to` pixels outside of it.
pub(crate) fn cell_outline(
    area: [f32; 4],
    (from, to): (f32, f32),
    scale: f32,
    color: Hsla,
    at: Placement,
    window: &mut Window,
) {
    let middle = (from + to) / 2.;
    let area = grown(area, middle, scale);
    let path = rounded(SvgPath::builder(), area, (4. + middle) * scale);
    let stroke = Stroke::new((to - from) * scale);
    path.build().stroke(stroke, at, color, window);
}

fn rounded(path: SvgPathBuilder, area: [f32; 4], radius: f32) -> SvgPathBuilder {
    let radius = radius.min(area[2] / 2.).min(area[3] / 2.);
    rounded_rect(path, area, [radius; 2])
}

/// `area` grown by `by` on every side and then scaled around its middle.
fn grown([x, y, w, h]: [f32; 4], by: f32, scale: f32) -> [f32; 4] {
    let [wide, high] = [w + by * 2., h + by * 2.].map(|length| length * scale);
    [x + (w - wide) / 2., y + (h - high) / 2., wide, high]
}
