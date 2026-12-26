//! Lays the rows out in their order and shows each on its way there, the dragged one on top.

use super::state::State;
use crate::{
    Effect, Transform,
    motion::{self, Transition, animated_from},
};
use gpui::{
    App, Bounds, Element, ElementId, Entity, GlobalElementId, InspectorElementId, LayoutId, Pixels,
    SharedString, Style, Window, point, px,
};

pub(super) struct Rows {
    pub state: Entity<State>,
    pub rows: Vec<Shown>,
    pub style: Style,
}

pub(super) struct Shown {
    pub id: SharedString,
    pub row: Effect,
    pub scale: f32,
}

impl Element for Rows {
    type RequestLayoutState = Vec<LayoutId>;
    /// What to paint, from the bottom up.
    type PrepaintState = Vec<(usize, Bounds<Pixels>)>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Vec<LayoutId>) {
        let rows: Vec<_> = self
            .rows
            .iter_mut()
            .map(|shown| shown.row.request_layout(None, None, window, cx).0)
            .collect();
        let group = window.request_layout(self.style.clone(), rows.iter().copied(), cx);
        (group, rows)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        layout: &mut Vec<LayoutId>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let now = motion::now(cx);
        let view = window.viewport_size();
        let glide = if motion::reduced_motion(cx) {
            Transition::NONE
        } else {
            motion::SPRING_LAYOUT
        };
        let slots: Vec<_> = layout
            .iter()
            .map(|row| {
                let row = window.layout_bounds(*row);
                [row.top() - bounds.top(), row.size.height].map(f32::from)
            })
            .collect();
        self.state.update(cx, |state, _| {
            // A resized window moves rows without an animation, as `motion` does.
            let jump = std::mem::replace(&mut state.view, view) != view;
            state.top = bounds.top().into();
            for (shown, slot) in self.rows.iter().zip(slots) {
                state.place(&shown.id, slot, jump);
            }
            state.reordering = false;
            // What scrolls the group doesn't take the row from under the pointer.
            state.follow(0.);
        });

        let mut order = Vec::new();
        for (nth, shown) in self.rows.iter().enumerate() {
            let trips = self.state.read(cx).rows.get(&shown.id);
            let trips = trips.map_or(0, |row| row.trips);
            // `motion` runs these from 0 to 1000, which decides when the spring has settled. A new
            // id for each trip starts it at rest.
            let progress = match trips {
                0 => 1.,
                _ => {
                    let id = ElementId::NamedInteger(shown.id.clone(), trips as u64);
                    animated_from(id, 0., 1000., glide, window, cx) / 1000.
                }
            };
            let (y, above, moving) = self.state.update(cx, |state, _| {
                let Some(row) = state.rows.get_mut(&shown.id) else {
                    return (0., false, false);
                };
                let returning = row.settle(now);
                row.at = row.from * (1. - progress);
                (row.y + row.at, row.y != 0., returning)
            });
            if moving {
                window.request_animation_frame();
            }
            order.push((nth, y, above));
        }
        order.sort_by_key(|(.., above)| *above);
        order
            .into_iter()
            .map(|(nth, y, _)| {
                let Shown { row, scale, .. } = &mut self.rows[nth];
                // Moves the row for the pointer too. A browser only shows it between two pixels while
                // it is scaled.
                let device = window.scale_factor();
                let whole = (y * device).round() / device;
                let rest = if *scale == 1. { 0. } else { y - whole };
                let transform = Transform::new().translate(0., rest).scale(*scale);
                *row = std::mem::replace(row, crate::effect(gpui::Empty)).transform(transform);
                let bounds = window.with_element_offset(point(px(0.), px(whole)), |window| {
                    let bounds = window.layout_bounds(layout[nth]);
                    row.prepaint(None, None, bounds, &mut (), window, cx);
                    bounds
                });
                (nth, bounds)
            })
            .collect()
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Vec<LayoutId>,
        order: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        for (nth, bounds) in order {
            let row = &mut self.rows[*nth].row;
            row.paint(None, None, *bounds, &mut (), &mut (), window, cx);
        }
        if self.state.read(cx).dragged().is_some() {
            window.set_window_cursor_style(gpui::CursorStyle::ClosedHand);
        }
    }
}
