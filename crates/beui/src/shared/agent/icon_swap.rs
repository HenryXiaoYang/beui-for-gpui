use crate::{Effect, Transform, motion::SPRING_SWAP, prelude::*};

/// Crossfades one status icon into the next with a little scale and a 2px blur, so that the change
/// reads as one icon morphing. `draw` gets the key of the icon to draw, which may be one on its
/// way out.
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
            swapped(slot, shown, reduce)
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

/// Lucide's `LoaderCircle`, turning once a second. It stands still with reduced motion.
pub(crate) fn spinner(size: f32, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let turns = if motion::reduced_motion(cx) {
        0.
    } else {
        motion::elapsed("spinner", (), None, window, cx) % 1.
    };
    lucide::LOADER_CIRCLE.px(size).rotate(360. * turns)
}
