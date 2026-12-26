//! The pill that becomes the panel: `motion`'s shared layout between the two.

use crate::{motion::Animatable as _, prelude::*};
use gpui::{
    BorderStyle, Bounds, Edges, Element, Entity, GlobalElementId, InspectorElementId, LayoutId,
    canvas,
};
use std::{cell::Cell, panic::Location, rc::Rc};

const RADIUS: f32 = 16.;

/// A light overshoot that settles fast.
fn unfold() -> Transition {
    Transition::spring_for(0.5, 0.2)
}

/// Folding back lands on the pill with just a hint of give.
fn fold() -> Transition {
    Transition::spring_for(0.4, 0.12)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Shape {
    Pill,
    Panel,
}

/// What goes along with a corner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    /// What the pill holds.
    Pill,
    Header,
    Contents,
}

/// How visible the arriving and the leaving side are, `progress` of the way.
pub(super) fn fading(progress: f32) -> (f32, f32) {
    let arrives = (progress / 0.5).clamp(0., 1.);
    let leaves = ((progress - 0.5) / 0.45).clamp(0., 1.);
    ((1. - (1. - arrives).powi(2)).sqrt(), 1. - leaves)
}

/// Boxes are `x, y, width, height` from the pill's place, so that scrolling isn't movement.
type Rect = [f32; 4];

/// Kept between frames.
#[derive(Default)]
struct Travel {
    open: bool,
    /// Counts the times it was opened or closed.
    turns: usize,
    /// Counts the ways of the box, which also moves when the panel's contents change size.
    trips: usize,
    from: Rect,
    to: Option<Rect>,
    at: Rect,
    /// Counts the panels. One that is opened again while it folds is still the same.
    panels: usize,
    has_panel: bool,
    /// The panel is new, and comes in with the corner of the box.
    fresh: bool,
    /// The panel's own corner when it was last open.
    place: [f32; 2],
    /// How far the panel's header is from its own place, and was when the box set off. It stays
    /// as it is while the panel closes.
    header: [f32; 2],
    header_from: [f32; 2],
    /// The same for what is under the header.
    contents: [f32; 2],
    contents_from: [f32; 2],
    /// The same for what is in the pill, which stays as it is while that leaves.
    pill: [f32; 2],
    pill_from: [f32; 2],
}

/// Where everything is in the current frame, which is known once it has been laid out.
#[derive(Clone, Copy, Default)]
struct Places {
    /// The pill's place in the window.
    pill: Bounds<Pixels>,
    panel: Option<Bounds<Pixels>>,
    /// What the shapes share.
    shown: Bounds<Pixels>,
    /// How far these are from their own places.
    header: gpui::Point<Pixels>,
    contents: gpui::Point<Pixels>,
    pill_shift: gpui::Point<Pixels>,
}

pub(super) struct Morph {
    pub(super) pill: Option<f32>,
    pub(super) panel: Option<f32>,
    /// Which panel this is.
    pub(super) count: usize,
    open: bool,
    transition: Transition,
    travel: Entity<Travel>,
    places: Rc<Cell<Places>>,
}

impl Morph {
    pub(super) fn new(open: bool, still: bool, window: &mut Window, cx: &mut App) -> Self {
        let travel = window.use_keyed_state("travel", cx, |_, _| Travel {
            open,
            ..Travel::default()
        });
        let turns = travel.update(cx, |travel, _| {
            if travel.open != open {
                travel.open = open;
                travel.turns += 1;
                travel.fresh = open && !travel.has_panel;
                travel.panels += usize::from(travel.fresh);
            }
            travel.turns
        });
        let transition = match (still, open) {
            (true, _) => Transition::NONE,
            (false, true) => unfold(),
            (false, false) => fold(),
        };
        // `motion` runs these from 0 to 1000, which decides when the spring has settled.
        let progress = (turns > 0).then(|| {
            window.with_id(("turn", travel.entity_id()), |window| {
                animated_from(("turn", turns), 0., 1000., transition, window, cx) / 1000.
            })
        });
        let [pill, panel] = Self::opacities(open, progress.filter(|progress| *progress != 1.));
        let count = travel.update(cx, |travel, _| {
            travel.has_panel = panel.is_some();
            travel.panels
        });
        Self {
            pill,
            panel,
            count,
            open,
            transition,
            travel,
            places: Rc::default(),
        }
    }

    /// Goes first, over the pill's place, and finds out where that is.
    pub(super) fn rest(&self) -> impl IntoElement + use<> {
        let (places, open) = (self.places.clone(), self.open);
        let (travel, transition) = (self.travel.clone(), self.transition);
        canvas(
            move |pill, window, cx| {
                let mut now = Places {
                    pill,
                    panel: None,
                    shown: pill,
                    header: gpui::Point::default(),
                    contents: gpui::Point::default(),
                    pill_shift: gpui::Point::default(),
                };
                if !open {
                    now.shown = advance(&travel, pill, pill, transition, window, cx);
                }
                now.pill_shift = place(travel.read(cx).pill);
                places.set(now);
            },
            |_, _, _, _| {},
        )
        .cover()
    }

    /// Goes first in the panel, and finds out how large that is.
    pub(super) fn measure(&self) -> impl IntoElement + use<> {
        let (places, open) = (self.places.clone(), self.open);
        let (travel, transition) = (self.travel.clone(), self.transition);
        canvas(
            move |panel, window, cx| {
                let mut now = places.get();
                now.panel = Some(panel);
                if open {
                    now.shown = advance(&travel, now.pill, panel, transition, window, cx);
                }
                now.header = place(travel.read(cx).header);
                now.contents = place(travel.read(cx).contents);
                places.set(now);
            },
            |_, _, _, _| {},
        )
        .cover()
    }

    /// The fill and border of a shape. The border is stretched along, only the corners are not.
    pub(super) fn surface(
        &self,
        shape: Shape,
        fill: Hsla,
        border: Hsla,
    ) -> impl IntoElement + use<> {
        let places = self.places.clone();
        canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                let Places {
                    pill, panel, shown, ..
                } = places.get();
                let own = match shape {
                    Shape::Pill => pill,
                    Shape::Panel => panel.unwrap_or(pill),
                };
                let stretch = |shown: Pixels, own: Pixels| px(shown / own.max(px(1.)));
                let across = stretch(shown.size.width, own.size.width);
                let along = stretch(shown.size.height, own.size.height);
                window.paint_quad(gpui::quad(
                    shown,
                    px(RADIUS).min(shown.size.height / 2.),
                    fill,
                    Edges {
                        left: across,
                        right: across,
                        top: along,
                        bottom: along,
                    },
                    border,
                    BorderStyle::Solid,
                ));
            },
        )
        .cover()
    }

    /// The contents of a shape. They keep their size, and those of the shape that arrives stay by
    /// its top left corner.
    pub(super) fn shifted(&self, part: Part, child: impl IntoElement) -> Shifted {
        Shifted {
            places: self.places.clone(),
            part,
            child: child.into_any_element(),
        }
    }

    /// What of the panel shows, as a mask.
    pub(super) fn clip(&self) -> impl IntoElement + use<> {
        let places = self.places.clone();
        canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                let shown = places.get().shown;
                let radius = px(RADIUS).min(shown.size.height / 2.);
                window.paint_quad(gpui::fill(shown, gpui::black()).corner_radii(radius));
            },
        )
        .size_full()
    }
}

fn place([x, y]: [f32; 2]) -> gpui::Point<Pixels> {
    point(px(x), px(y))
}

/// The box on its way to `target`, in the window.
fn advance(
    travel: &Entity<Travel>,
    pill: Bounds<Pixels>,
    target: Bounds<Pixels>,
    transition: Transition,
    window: &mut Window,
    cx: &mut App,
) -> Bounds<Pixels> {
    let origin = target.origin - pill.origin;
    let target = [origin.x, origin.y, target.size.width, target.size.height].map(f32::from);
    let (trips, from) = travel.update(cx, |travel, _| {
        match travel.to {
            None => travel.at = target,
            Some(to) if to != target => {
                travel.trips += 1;
                travel.from = travel.at;
                let corner = [target[0], target[1]];
                let from = |at: [f32; 2]| [at[0] - corner[0], at[1] - corner[1]];
                let fresh = std::mem::take(&mut travel.fresh);
                if !travel.open {
                    // A pill is always a new one.
                    travel.pill_from = from([travel.at[0], travel.at[1]]);
                } else if fresh {
                    travel.header_from = from([travel.at[0], travel.at[1]]);
                    travel.contents_from = travel.header_from;
                } else {
                    // The header is by the pill, whatever the size of the panel.
                    travel.header_from = travel.header;
                    let [x, y] = travel.contents;
                    travel.contents_from = from([travel.place[0] + x, travel.place[1] + y]);
                }
            }
            Some(_) => {}
        }
        travel.to = Some(target);
        (travel.trips, travel.from)
    });
    let progress = if trips == 0 {
        1.
    } else {
        let progress = window.with_id(("trip", travel.entity_id()), |window| {
            animated_from(("trip", trips), 0., 1000., transition, window, cx)
        });
        progress / 1000.
    };
    let at = from.between(&target, progress);
    travel.update(cx, |travel, _| {
        travel.at = at;
        if travel.open {
            travel.place = [target[0], target[1]];
            travel.header = travel.header_from.map(|from| from * (1. - progress));
            travel.contents = travel.contents_from.map(|from| from * (1. - progress));
        } else {
            travel.pill = travel.pill_from.map(|from| from * (1. - progress));
        }
    });
    let [x, y, width, height] = at.map(px);
    Bounds::new(
        pill.origin + point(x, y),
        size(width.max(px(0.)), height.max(px(0.))),
    )
}

pub(super) struct Shifted {
    places: Rc<Cell<Places>>,
    part: Part,
    child: AnyElement,
}

impl Element for Shifted {
    type RequestLayoutState = ();
    type PrepaintState = ();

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
    ) -> (LayoutId, ()) {
        (self.child.request_layout(window, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let places = self.places.get();
        let shift = match self.part {
            Part::Pill => places.pill_shift,
            Part::Header => places.header,
            Part::Contents => places.contents,
        };
        window.with_element_offset(shift, |window| self.child.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_side_is_whole_before_the_other_goes() {
        assert_eq!(fading(0.), (0., 1.));
        assert_eq!(fading(0.5), (1., 1.));
        assert_eq!(fading(1.), (1., 0.));
        // Springs overshoot.
        assert_eq!(fading(1.1), (1., 0.));
    }

    #[test]
    fn a_shape_that_is_gone_is_not_drawn() {
        assert_eq!(Morph::opacities(false, None), [Some(1.), None]);
        assert_eq!(Morph::opacities(true, None), [None, Some(1.)]);
        assert_eq!(Morph::opacities(true, Some(0.)), [Some(1.), Some(0.)]);
        assert_eq!(Morph::opacities(false, Some(0.)), [Some(0.), Some(1.)]);
    }
}
