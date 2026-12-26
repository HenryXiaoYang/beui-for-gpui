use super::use_lasting_state;
use crate::{
    interaction::focus_visible,
    prelude::*,
    scroll::{HandleGlide, Pace},
    shadow::browser_ring,
};
use gpui::{Entity, FocusHandle, KeyDownEvent, ScrollHandle, Stateful, canvas};

#[derive(Default)]
struct Follow {
    scroll: ScrollHandle,
    active: bool,
    /// Where the content ended when last looked at.
    end: f32,
    glide: HandleGlide,
}

/// A box that scrolls, as far as beUI leaves that to the browser: Tab reaches it when there is
/// something to scroll, and then the keys move it.
pub(crate) struct Scroller {
    state: Entity<Follow>,
    scroll: ScrollHandle,
    focus: FocusHandle,
    ringed: bool,
    following: bool,
}

/// While `following`, it glides to its end whenever its content gets another height. The reader can
/// scroll away until the next time.
pub(crate) fn scroller(following: bool, window: &mut Window, cx: &mut App) -> Scroller {
    let state = use_lasting_state("scroller", window, cx, |_, _| Follow::default());
    let now = motion::now(cx);
    if state.update(cx, |state, _| state.glide.step(&state.scroll, now)) {
        window.request_animation_frame();
    }
    let scroll = state.read(cx).scroll.clone();
    let focus = window.use_keyed_state("scroller-focus", cx, |_, cx| cx.focus_handle());
    let most = scroll.max_offset();
    let scrolls = most.x > px(0.) || most.y > px(0.);
    let focus = focus.read(cx).clone().tab_stop(scrolls);
    Scroller {
        ringed: focus_visible("scroller-ring", &focus, window, cx),
        state,
        scroll,
        focus,
        following,
    }
}

impl Scroller {
    /// `area` is the box that scrolls, without a border. The result is as tall as it, up to
    /// `max_height`.
    pub(crate) fn wrap(self, area: Stateful<gpui::Div>, max_height: f32) -> gpui::Div {
        let Self {
            state,
            scroll,
            focus,
            ringed,
            following,
        } = self;
        let (keys, own) = (state.clone(), focus.clone());
        let area = area
            .track_scroll(&scroll)
            .track_focus(&focus)
            .overflow_scroll()
            .max_h(px(max_height))
            .on_key_down(move |event, window, cx| {
                if scroll_by_key(&keys, event, own.is_focused(window), window, cx) {
                    window.refresh();
                    cx.stop_propagation();
                }
            })
            .child(div().absolute().size_0().child(watch(state, following)));
        div()
            .relative()
            .child(area)
            .when(ringed, |this| this.child(browser_ring(px(3.), 0.)))
    }
}

/// beUI sets off in the frame after the one with the new content.
const FRAME: f64 = 0.016;

/// Sets off for the end once the content has been laid out, which is when it is known.
fn watch(state: Entity<Follow>, following: bool) -> impl IntoElement {
    canvas(
        move |_, window, cx| {
            let left = state.update(cx, |state, cx| {
                let end = f32::from(state.scroll.max_offset().y);
                let changed = end != state.end || !state.active;
                state.active = following;
                state.end = end;
                let there = (f32::from(-state.scroll.offset().y) - end).abs() < 0.01;
                let leave = following && changed && !there;
                if leave {
                    let Follow { glide, scroll, .. } = state;
                    glide.go(scroll, end, Pace::Smooth, motion::now(cx) + FRAME, cx);
                }
                leave
            });
            if left {
                window.request_animation_frame();
            }
        },
        |_, _, _, _| {},
    )
}

fn scroll_by_key(
    state: &Entity<Follow>,
    event: &KeyDownEvent,
    focused: bool,
    window: &Window,
    cx: &mut App,
) -> bool {
    state.update(cx, |state, cx| {
        let Follow { glide, scroll, .. } = state;
        if glide.press(scroll, event, focused, window, cx) {
            return true;
        }
        let by = match event.keystroke.key.as_str() {
            "left" => ARROW,
            "right" => -ARROW,
            _ => return false,
        };
        let offset = scroll.offset();
        let x = (offset.x + px(by)).clamp(-scroll.max_offset().x, px(0.));
        let modified = event.keystroke.modifiers.modified();
        if !modified {
            scroll.set_offset(point(x, offset.y));
        }
        !modified && x != offset.x
    })
}

/// How far browsers scroll for an arrow key.
const ARROW: f32 = 40.;
