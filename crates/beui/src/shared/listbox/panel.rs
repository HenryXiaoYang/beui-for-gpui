//! The panel, revealed from the field's edge by a clip.

use super::{
    list::{List, MAX_HEIGHT},
    options::Shown,
    props::Props,
    state::State,
};
use crate::{
    interaction::BoundsTracker,
    overlay::{Align, Dismiss, Side, overlay},
    prelude::*,
    shared::menu::{Placed, clamp, floating},
};
use gpui::{Bounds, Entity, MouseButton, relative};

/// Kept free between the panel and the sides of the window.
const VIEWPORT_PADDING: Pixels = px(8.);
const RADIUS: Pixels = px(16.);

/// What differs between Combobox and Multi Select.
#[derive(Clone, Copy)]
pub(crate) struct Look {
    pub highlight: Hsla,
    /// Selected options have the active one's text color.
    pub lights_selected: bool,
}

/// The side with room for `height`, or else the roomier one.
fn side(prefer: Side, anchor: Bounds<Pixels>, height: Pixels, gap: Pixels, view: Pixels) -> Side {
    let (above, below) = (anchor.top(), view - anchor.bottom());
    if prefer == Side::Top {
        if above < height + gap && below > above {
            Side::Bottom
        } else {
            Side::Top
        }
    } else if below < height + gap && above > below {
        Side::Top
    } else {
        Side::Bottom
    }
}

/// The room for the list where the panel goes, up to as much as it wants.
fn room(prefer: Option<Side>, anchor: Bounds<Pixels>, gap: Pixels, view: Pixels) -> f32 {
    let (above, below) = (anchor.top(), view - anchor.bottom());
    let room = match prefer {
        Some(Side::Top) => above,
        Some(_) => below,
        None => above.max(below),
    };
    // Without the panel's border.
    f32::from(room - gap - VIEWPORT_PADDING - px(2.)).clamp(0., MAX_HEIGHT)
}

fn left(align: Align, anchor: Bounds<Pixels>, width: Pixels, view: Pixels) -> Pixels {
    let left = match align {
        Align::Start => anchor.left(),
        Align::Center => anchor.center().x - width / 2.,
        Align::End => anchor.right() - width,
    };
    clamp(left, VIEWPORT_PADDING, view - width - VIEWPORT_PADDING)
}

pub(crate) struct Panel<'a> {
    pub state: &'a Entity<State>,
    pub anchor: &'a BoundsTracker,
    pub look: Look,
}

impl Panel<'_> {
    /// The panel while it is open or closing. Call it on every render.
    pub(crate) fn render(
        self,
        props: Props,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<impl IntoElement + use<>> {
        let Self {
            state,
            anchor,
            look,
        } = self;
        let (open, query) = {
            let state = state.read(cx);
            (state.open, state.list_query.clone())
        };
        let spring = if motion::reduced_motion(cx) {
            Transition::NONE
        } else {
            motion::spring_morph()
        };
        let progress = animated("panel", if open { 1. } else { 0. }, spring, window, cx);
        if !open {
            state.update(cx, |state, _| state.scroll.closed());
            if progress == 0. {
                return None;
            }
        }
        let field = anchor.get(cx)?;
        let width = field.size.width;
        // The side it is on, which it keeps while it closes.
        let on = window.use_keyed_state("side", cx, |_, _| props.side);

        let theme = *cx.theme();
        let shown = Shown::new(props.entries, &query, &props.filter, props.empty);
        let list = List {
            state: state.clone(),
            shown,
            look,
            open,
            label: props.list_label,
            max_height: room(
                (!props.avoid_collisions).then_some(props.side),
                field,
                props.gap,
                window.viewport_size().height,
            ),
        };
        let list = list.render(window, cx);
        let bounds = bounds_tracker("bounds", window, cx);
        let mut panel = div()
            .id("panel")
            .relative()
            .w(width)
            .rounded(RADIUS)
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .text_color(theme.popover_foreground)
            // The text field keeps the focus.
            .when(open, |this| {
                this.occlude()
                    .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            })
            .child(effect(list).opacity(progress))
            .child(div().absolute().inset(px(-1.)).child(bounds.probe()));
        panel.style().refine(&props.panel);
        let panel = panel.min_w(width);

        let clip = div()
            .absolute()
            .left_0()
            .right_0()
            .h(relative(progress.max(0.)))
            .rounded(RADIUS)
            .bg(gpui::white());
        let clip = match on.read(cx) {
            Side::Top => clip.bottom_0(),
            _ => clip.top_0(),
        };
        let panel = effect(panel)
            .opacity(progress)
            .mask(div().size_full().relative().child(clip));

        let (this, field) = (state.clone(), anchor.clone());
        let (prefer, align, gap, avoid) =
            (props.side, props.align, props.gap, props.avoid_collisions);
        let place = move |size: gpui::Size<Pixels>, window: &mut Window, cx: &mut App| {
            let anchor = field.get(cx)?;
            let view = window.viewport_size();
            if open {
                let to = if avoid {
                    side(prefer, anchor, size.height, gap, view.height)
                } else {
                    prefer
                };
                on.update(cx, |on, _| {
                    if *on != to {
                        *on = to;
                        window.request_animation_frame();
                    }
                });
            }
            let left = left(align, anchor, size.width, view.width);
            // It is laid out where it comes to rest, so that the pointer finds it there.
            let rest = gap * (1. - progress);
            let (top, corner, slide) = match on.read(cx) {
                Side::Top => {
                    let bottom = anchor.top() - gap;
                    (bottom - size.height, bottom, rest)
                }
                _ => (anchor.bottom() + gap, anchor.bottom() + gap, -rest),
            };
            this.read(cx).scroll.pin(point(left, corner));
            Some(Placed {
                at: point(left, top),
                transform: crate::Transform::new().translate(0., f32::from(slide)),
                origin: Default::default(),
                max_height: Pixels::MAX,
            })
        };
        let layer = overlay("overlay", floating(panel, place));
        if !open {
            return Some(layer);
        }
        let state = state.downgrade();
        Some(
            layer
                .panel(&bounds)
                .ignore(anchor)
                .on_dismiss(move |reason, window, cx| {
                    state
                        .update(cx, |state, cx| {
                            state.set_open(false, window, cx);
                            if reason == Dismiss::Escape {
                                state.focus(window, cx);
                            }
                        })
                        .ok();
                }),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field(x: f32, y: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(200.), px(40.)))
    }

    #[test]
    fn goes_where_there_is_room() {
        let on = |prefer, y, height| side(prefer, field(100., y), px(height), px(6.), px(500.));
        assert_eq!(on(Side::Bottom, 200., 254.), Side::Bottom);
        assert_eq!(on(Side::Bottom, 215., 254.), Side::Bottom, "no more above");
        assert_eq!(on(Side::Bottom, 300., 254.), Side::Top);
        assert_eq!(on(Side::Top, 300., 254.), Side::Top);
        assert_eq!(on(Side::Top, 100., 254.), Side::Bottom);
        assert_eq!(on(Side::Top, 300., 400.), Side::Top, "no more below");
    }

    #[test]
    fn a_list_scrolls_in_the_room_there_is() {
        let at = |prefer, y, view| room(prefer, field(100., y), px(6.), px(view));
        assert_eq!(at(None, 100., 600.), 256.);
        assert_eq!(at(None, 80., 300.), 164.);
        assert_eq!(at(Some(Side::Top), 80., 300.), 64.);
        assert_eq!(at(Some(Side::Bottom), 80., 90.), 0.);
    }

    #[test]
    fn stays_inside_the_window() {
        let at = |align, x, width| left(align, field(x, 0.), px(width), px(400.));
        assert_eq!(at(Align::Start, 100., 250.), px(100.));
        assert_eq!(at(Align::Center, 100., 250.), px(75.));
        assert_eq!(at(Align::End, 100., 250.), px(50.));
        assert_eq!(at(Align::Start, 180., 250.), px(142.));
        assert_eq!(at(Align::End, 0., 250.), px(8.));
        assert_eq!(at(Align::Start, 100., 900.), px(8.));
    }
}
