//! The highlight behind the active row, which glides from one row to the next.

use crate::prelude::*;
use gpui::Bounds;
use std::{cell::RefCell, collections::HashMap, rc::Rc};

type Rows = Rc<RefCell<HashMap<ElementId, Bounds<Pixels>>>>;

#[derive(Default)]
struct Glide {
    active: Option<ElementId>,
    /// From the active row to where the highlight was when it became active: x, y, width, height.
    offset: [f32; 4],
    /// Where it is now, in the same terms.
    now: [f32; 4],
    trips: usize,
    rows: Rows,
}

/// One highlight for a whole list. It appears in place, then follows the active row.
pub(crate) struct Highlight {
    active: Option<ElementId>,
    now: [f32; 4],
    trips: usize,
    rows: Rows,
}

impl Highlight {
    /// Call it once per render of the list. `instant` jumps instead of gliding, for moves by
    /// keyboard, where a spring only trails behind.
    pub(crate) fn new(
        id: impl Into<ElementId>,
        active: Option<ElementId>,
        instant: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        window.with_id(id.into(), |window| {
            let state = window.use_keyed_state("glide", cx, |_, _| Glide::default());
            let (trips, still) = state.update(cx, |glide, _| {
                if glide.active != active {
                    let rows = glide.rows.borrow();
                    let bounds = |id: &Option<ElementId>| rows.get(id.as_ref()?).copied();
                    glide.offset = match (bounds(&glide.active), bounds(&active)) {
                        (Some(from), Some(to)) => {
                            let from = [from.left(), from.top(), from.size.width, from.size.height];
                            let to = [to.left(), to.top(), to.size.width, to.size.height];
                            std::array::from_fn(|i| glide.now[i] + f32::from(from[i] - to[i]))
                        }
                        _ => [0.; 4],
                    };
                    glide.trips += 1;
                    drop(rows);
                    glide.active = active.clone();
                }
                (glide.trips, glide.offset == [0.; 4])
            });
            // `motion` runs every layout animation from 0 to 1000, starting at rest.
            let transition = if still || instant || motion::reduced_motion(cx) {
                Transition::NONE
            } else {
                motion::SPRING_LAYOUT
            };
            let progress = animated_from(("trip", trips), 0., 1000., transition, window, cx);
            state.update(cx, |glide, _| {
                glide.now = glide.offset.map(|offset| offset * (1. - progress / 1000.));
                Self {
                    active,
                    now: glide.now,
                    trips,
                    rows: glide.rows.clone(),
                }
            })
        })
    }

    /// Whether it has been on another row than the active one.
    pub(crate) fn moved(&self) -> bool {
        self.trips > 1
    }

    /// Where the active row was last laid out.
    pub(crate) fn bounds(&self) -> Option<Bounds<Pixels>> {
        self.rows.borrow().get(self.active.as_ref()?).copied()
    }

    /// The first child of every row, which must be `relative()`. Draws the highlight if the row is
    /// the active one.
    pub(crate) fn behind(&self, row: &ElementId, color: Hsla) -> impl IntoElement + use<> {
        let (rows, id) = (self.rows.clone(), row.clone());
        let [x, y, width, height] = self.now;
        let active = self.active.as_ref() == Some(row);
        div()
            .cover()
            .child(
                gpui::canvas(
                    move |bounds, _, _| {
                        rows.borrow_mut().insert(id, bounds);
                    },
                    |_, _, _, _| {},
                )
                .cover(),
            )
            .when(active, |this| {
                this.child(
                    div()
                        .absolute()
                        .left(px(x))
                        .top(px(y))
                        .right(px(-x - width))
                        .bottom(px(-y - height))
                        .rounded_lg()
                        .bg(color),
                )
            })
    }
}

/// The row every menu item is made of. Menus add their own gap and states.
pub(crate) fn item_row(id: impl Into<ElementId>) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .relative()
        .flex()
        .flex_none()
        .w_full()
        .items_center()
        .rounded_lg()
        .px_3()
        .py_1p5()
        .type_sm()
}
