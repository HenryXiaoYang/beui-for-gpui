use super::scroll::{Goal, Scroll};
use crate::prelude::*;
use gpui::{
    AvailableSpace, Bounds, ContentMask, DispatchPhase, Element, Entity, GlobalElementId, Hitbox,
    HitboxBehavior, InspectorElementId, LayoutId, ScrollEvent, Style,
};
use std::{cell::Cell, panic::Location, rc::Rc};

pub(super) type RenderRow = Rc<dyn Fn(usize, &mut Window, &mut App) -> AnyElement>;
pub(super) type OnFollowChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// Rows this far out of view are drawn too, so that Tab finds what is in them.
const OVERDRAW: f32 = 200.;
/// Every entrance has ended after this many seconds.
const SETTLED_AFTER: f64 = 1.;

thread_local! {
    static SETTLED: Cell<bool> = const { Cell::new(false) };
}

/// Whether what is being rendered is in a row that has been there for a while. If it comes back
/// into view it is new to GPUI, but has made its entrance before.
#[cfg(any(feature = "message", feature = "message-bubble"))]
pub(crate) fn settled() -> bool {
    SETTLED.get()
}

fn within_row<R>(since: f64, now: f64, run: impl FnOnce() -> R) -> R {
    let outer = SETTLED.replace(now - since > SETTLED_AFTER);
    let result = run();
    SETTLED.set(outer);
    result
}

/// The scrolled rows, of which it renders those in view.
pub(super) struct Rows {
    pub(super) scroll: Entity<Scroll>,
    pub(super) render: RenderRow,
    pub(super) smooth: bool,
    /// Whether to follow the output at all.
    pub(super) follow: bool,
    pub(super) on_follow_change: Option<OnFollowChange>,
    pub(super) style: StyleRefinement,
    /// Whether rows were added or removed in this render.
    pub(super) changed: bool,
}

pub(super) struct Placed {
    index: usize,
    since: f64,
    height: f32,
    element: AnyElement,
}

/// Tells about a change of following, once GPUI is done with the current event or frame.
pub(super) fn report(
    on_follow_change: &Option<OnFollowChange>,
    following: bool,
    window: &mut Window,
    cx: &mut App,
) {
    if let Some(on_follow_change) = on_follow_change.clone() {
        window.defer(cx, move |window, cx| {
            on_follow_change(following, window, cx)
        });
    }
}

impl Rows {
    fn lay_out(
        &self,
        index: usize,
        width: f32,
        now: f64,
        window: &mut Window,
        cx: &mut App,
    ) -> Placed {
        let (key, since, focus) = self.scroll.update(cx, |scroll, cx| {
            let row = &mut scroll.rows[index];
            let focus = row.focus.get_or_insert_with(|| cx.focus_handle());
            (row.key.clone(), row.since, focus.clone())
        });
        let mut element = within_row(since, now, || {
            let row = window.with_id(key.clone(), |window| (self.render)(index, window, cx));
            let mut element = div()
                .id(key)
                .track_focus(&focus)
                .flex()
                .flex_col()
                .w_full()
                .child(row)
                .into_any_element();
            let space = size(
                AvailableSpace::Definite(px(width)),
                AvailableSpace::MinContent,
            );
            let height = element.layout_as_root(space, window, cx).height;
            (element, f32::from(height))
        });
        Placed {
            index,
            since,
            height: std::mem::take(&mut element.1),
            element: element.0,
        }
    }

    /// The row with focus. It is kept while it is out of view, or it would lose the focus.
    fn focused(&self, window: &Window, cx: &App) -> Option<usize> {
        window.focused(cx)?;
        let rows = &self.scroll.read(cx).rows;
        rows.iter().position(|row| {
            let focus = row.focus.as_ref();
            focus.is_some_and(|focus| focus.contains_focused(window, cx))
        })
    }
}

impl Element for Rows {
    type RequestLayoutState = Style;
    type PrepaintState = (Hitbox, Vec<Placed>);

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Style) {
        let mut style = Style::default();
        style.size.width = gpui::relative(1.).into();
        style.size.height = gpui::relative(1.).into();
        style.refine(&self.style);
        let layout = window.request_layout(style.clone(), [], cx);
        (layout, style)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        style: &mut Style,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        let now = motion::now(cx);
        let padding = style
            .padding
            .to_pixels(bounds.size.into(), window.rem_size());
        let width = f32::from(bounds.size.width - padding.left - padding.right).max(0.);
        let focused = self.focused(window, cx);
        let by_keyboard = window.last_input_was_keyboard();
        let (mut resized, by_reader) = self.scroll.update(cx, |scroll, _| {
            let resized = scroll.width != width && scroll.width > 0.;
            scroll.padding = [padding.top.into(), padding.bottom.into()];
            scroll.resize(width, bounds.size.height.into());
            let by_reader = scroll.advance(now);
            let focused = focused.filter(|index| *index < scroll.rows.len());
            let revealed = scroll.reveal(focused, by_keyboard);
            (resized || self.changed, by_reader || revealed)
        });

        let mut placed: Vec<Placed> = Vec::new();
        loop {
            // Heights that differ from their guess bring other rows into view.
            let next = {
                let scroll = self.scroll.read(cx);
                scroll
                    .visible(OVERDRAW)
                    .chain(focused.filter(|index| *index < scroll.rows.len()))
                    .find(|index| placed.iter().all(|row| row.index != *index))
            };
            let Some(index) = next else { break };
            let row = self.lay_out(index, width, now, window, cx);
            let height = row.height;
            placed.push(row);
            resized |= self
                .scroll
                .update(cx, |scroll, _| scroll.measure(index, height));
        }
        placed.sort_by_key(|row| row.index);

        let smooth = self.smooth;
        let (tops, moving, changed, reported) = self.scroll.update(cx, |scroll, _| {
            scroll.settle();
            let reported = by_reader && scroll.follow_position();
            if resized && self.follow && scroll.following {
                scroll.go(Goal::End, smooth, false, now);
            }
            let first = scroll.active.is_none();
            let marked = (resized || by_reader || first) && scroll.mark_active();
            let tops: Vec<_> = placed
                .iter()
                .map(|row| scroll.row_top(row.index) - scroll.offset)
                .collect();
            let changed = reported || marked;
            (
                tops,
                scroll.moving(),
                changed,
                reported.then_some(scroll.following),
            )
        });
        if moving || changed {
            window.request_animation_frame();
        }
        if let Some(following) = reported {
            report(&self.on_follow_change, following, window, cx);
        }

        let scale = window.scale_factor();
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            for (row, top) in placed.iter_mut().zip(tops) {
                // Chrome scrolls by whole device pixels.
                let top = (top * scale).round() / scale;
                let origin = bounds.origin + point(padding.left, px(top));
                within_row(row.since, now, || {
                    row.element.prepaint_at(origin, window, cx)
                });
            }
        });
        (hitbox, placed)
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Style,
        (hitbox, placed): &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        // Before the rows, whose own listeners then come first.
        let (scroll, hitbox) = (self.scroll.clone(), hitbox.id);
        let on_follow_change = self.on_follow_change.clone();
        window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble || !hitbox.should_handle_scroll(window) {
                return;
            }
            let delta = event.delta.pixel_delta(window.line_height());
            if delta.y == px(0.) {
                return;
            }
            // What is around it never scrolls along, also at its ends.
            cx.stop_propagation();
            reader_scrolls(&scroll, -f32::from(delta.y), &on_follow_change, window, cx);
        });
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            for row in placed {
                row.element.paint(window, cx);
            }
        });
    }
}

/// The reader scrolls by `distance`, which may take them away from the live edge or back.
pub(super) fn reader_scrolls(
    scroll: &Entity<Scroll>,
    distance: f32,
    on_follow_change: &Option<OnFollowChange>,
    window: &mut Window,
    cx: &mut App,
) {
    let reported = scroll.update(cx, |scroll, cx| {
        if !scroll.scroll_by(distance) {
            return None;
        }
        let turned = scroll.follow_position();
        scroll.mark_active();
        cx.notify();
        turned.then_some(scroll.following)
    });
    if let Some(following) = reported {
        report(on_follow_change, following, window, cx);
    }
}
