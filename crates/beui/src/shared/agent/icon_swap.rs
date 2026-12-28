use crate::{
    Effect, Transform, in_sight::in_sight, motion::SPRING_SWAP, movement::shifted, prelude::*,
};
use gpui::Entity;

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
            let icon = (icon.key, !icon.presence.open);
            staying(icon, &places, swapped(slot, shown, reduce))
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

/// Notes where an icon is, and keeps it there from side to side while it leaves. `places` has the
/// middle of each icon there has been, because they can differ in width.
fn staying(
    (key, leaving): (&'static str, bool),
    places: &Entity<Vec<(&'static str, Pixels)>>,
    icon: Effect,
) -> impl IntoElement + use<> {
    let places = places.clone();
    shifted(icon, move |bounds, _, cx| {
        let middle = bounds.center().x;
        let at = places.update(cx, |places, _| {
            let known = places.iter_mut().find(|(known, _)| *known == key);
            match known {
                Some((_, at)) if leaving => return *at,
                Some((_, at)) => *at = middle,
                None => places.push((key, middle)),
            }
            middle
        });
        point(at - middle, px(0.))
    })
}

/// Lucide's `LoaderCircle`, turning once a second. It stands still with reduced motion.
pub(crate) fn spinner(size: f32, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let still = motion::reduced_motion(cx);
    let turns = if still {
        0.
    } else {
        motion::elapsed_exact("spinner", (), Some(0.), window, cx).fract() as f32
    };
    in_sight(!still, lucide::LOADER_CIRCLE.px(size).rotate(360. * turns))
}
