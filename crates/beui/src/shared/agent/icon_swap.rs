use crate::{Effect, Transform, in_sight::in_sight, motion::SPRING_SWAP, prelude::*};
use gpui::{Bounds, Element, Entity, GlobalElementId, InspectorElementId, LayoutId};
use std::panic::Location;

/// Crossfades one status icon into the next with a little scale and a 2px blur, so that the change
/// reads as one icon morphing. `draw` gets the key of the icon to draw, which may be one on its
/// way out. That one stays where it was, also when a new label beside it moves the new one.
pub(crate) fn icon_swap<E: IntoElement>(
    id: &'static str,
    key: &'static str,
    window: &mut Window,
    cx: &mut App,
    draw: impl Fn(&'static str, &mut Window, &mut App) -> E,
) -> gpui::Div {
    let reduce = motion::reduced_motion(cx);
    let transition = if reduce {
        Transition::tween(0.12, Ease::CSS_OUT)
    } else {
        SPRING_SWAP
    };
    window.with_id(id, |window| {
        let icons = motion::presence_list("icons", &[key], transition, transition, window, cx);
        let places = window.use_keyed_state("places", cx, |_, _| Vec::new());
        let icons = icons.into_iter().map(|icon| {
            let shown = if icon.initial && icon.presence.open {
                1.
            } else {
                icon.presence.progress
            };
            let content = window.with_id(icon.key, |window| draw(icon.key, window, cx));
            let slot = div()
                .flex()
                .items_center()
                .justify_center()
                .when(!icon.presence.open, |this| this.cover())
                .child(content);
            Placed {
                key: icon.key,
                leaving: !icon.presence.open,
                places: places.clone(),
                child: swapped(slot, shown, reduce).into_any_element(),
            }
        });
        div()
            .relative()
            .flex_none()
            .children(icons.collect::<Vec<_>>())
    })
}

fn swapped(slot: gpui::Div, shown: f32, reduce: bool) -> Effect {
    let slot = effect(slot).opacity(shown);
    if reduce {
        return slot;
    }
    slot.transform(Transform::new().scale(0.6 + 0.4 * shown))
        .blur((2. * (1. - shown)).max(0.))
}

/// An icon that notes where it is, and stays there from side to side while it leaves.
struct Placed {
    key: &'static str,
    leaving: bool,
    /// The middle of each icon there has been. They can differ in width.
    places: Entity<Vec<(&'static str, Pixels)>>,
    child: AnyElement,
}

impl Element for Placed {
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
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let middle = bounds.center().x;
        let at = self.places.update(cx, |places, _| {
            let known = places.iter_mut().find(|(key, _)| *key == self.key);
            match known {
                Some((_, at)) if self.leaving => return *at,
                Some((_, at)) => *at = middle,
                None => places.push((self.key, middle)),
            }
            middle
        });
        window.with_element_offset(point(at - middle, px(0.)), |window| {
            self.child.prepaint(window, cx);
        });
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

/// Lucide's `LoaderCircle`, turning once a second. It stands still with reduced motion.
pub(crate) fn spinner(size: f32, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let still = motion::reduced_motion(cx);
    let turns = if still {
        0.
    } else {
        motion::elapsed("spinner", (), Some(0.), window, cx) % 1.
    };
    in_sight(!still, lucide::LOADER_CIRCLE.px(size).rotate(360. * turns))
}
