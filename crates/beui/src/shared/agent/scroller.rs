use crate::{interaction::focus_visible, prelude::*, shadow::browser_ring};
use gpui::{Entity, FocusHandle, KeyDownEvent, ScrollHandle, Stateful, canvas};

#[derive(Default)]
struct Follow {
    scroll: ScrollHandle,
    active: bool,
    /// Where the content ended when last looked at.
    end: f32,
    trip: Option<Trip>,
    /// Where the trip left the content. It is somewhere else once the reader has scrolled.
    at: f32,
}

#[derive(Clone, Copy)]
struct Trip {
    from: f32,
    to: f32,
    since: f64,
}

impl Trip {
    /// Chrome's smooth scrolling, where farther takes longer.
    fn at(self, now: f64) -> (f32, bool) {
        let duration = (self.to - self.from).abs().sqrt() / 60.;
        let t = (now - self.since) as f32 / duration.max(1e-3);
        let t = t.clamp(0., 1.);
        let eased = Ease(0.4, 0., 0., 1.).at(t);
        (self.from + (self.to - self.from) * eased, t < 1.)
    }
}

impl Follow {
    fn glide(&mut self, to: f32, now: f64, cx: &App) {
        let from = f32::from(-self.scroll.offset().y);
        self.at = from;
        self.trip = Some(Trip {
            from: if motion::reduced_motion(cx) { to } else { from },
            to,
            since: now,
        });
    }

    /// Moves along, and says whether there is more to come.
    fn step(&mut self, now: f64) -> bool {
        let Some(trip) = self.trip else {
            return false;
        };
        let offset = self.scroll.offset();
        if (f32::from(-offset.y) - self.at).abs() > 0.5 {
            self.trip = None;
            return false;
        }
        let (at, moving) = trip.at(now);
        self.at = at;
        self.scroll.set_offset(point(offset.x, px(-at)));
        if !moving {
            self.trip = None;
        }
        moving
    }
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
    let state = window.use_keyed_state("scroller", cx, |_, _| Follow::default());
    let now = motion::now(cx);
    if state.update(cx, |state, _| state.step(now)) {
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
        let keys = state.clone();
        let area = area
            .track_scroll(&scroll)
            .track_focus(&focus)
            .overflow_scroll()
            .max_h(px(max_height))
            .on_key_down(move |event, window, cx| {
                if scroll_by_key(&keys, event, cx) {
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

/// Sets off for the end once the content has been laid out, which is when it is known.
fn watch(state: Entity<Follow>, following: bool) -> impl IntoElement {
    canvas(
        move |_, window, cx| {
            let now = motion::now(cx);
            let left = state.update(cx, |state, cx| {
                let end = f32::from(state.scroll.max_offset().y);
                let changed = end != state.end || !state.active;
                state.active = following;
                state.end = end;
                let there = (f32::from(-state.scroll.offset().y) - end).abs() < 0.01;
                let leave = following && changed && !there;
                if leave {
                    state.glide(end, now, cx);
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

fn scroll_by_key(state: &Entity<Follow>, event: &KeyDownEvent, cx: &mut App) -> bool {
    let key = &event.keystroke;
    if key.modifiers.control || key.modifiers.alt || key.modifiers.platform {
        return false;
    }
    let now = motion::now(cx);
    state.update(cx, |state, cx| {
        let most = state.scroll.max_offset();
        let offset = state.scroll.offset();
        let page = f32::from(state.scroll.bounds().size.height) * 0.875;
        let from = state.trip.map_or(f32::from(-offset.y), |trip| trip.to);
        let to = match key.key.as_str() {
            "up" => from - ARROW,
            "down" => from + ARROW,
            "pageup" => from - page,
            "pagedown" => from + page,
            "space" if key.modifiers.shift => from - page,
            "space" => from + page,
            "home" => 0.,
            "end" => f32::from(most.y),
            "left" | "right" => {
                let by = if key.key == "left" { ARROW } else { -ARROW };
                let x = (offset.x + px(by)).clamp(-most.x, px(0.));
                state.scroll.set_offset(point(x, offset.y));
                return x != offset.x;
            }
            _ => return false,
        };
        let to = to.clamp(0., f32::from(most.y));
        if to != from {
            state.glide(to, now, cx);
        }
        to != from
    })
}

/// How far browsers scroll for an arrow key.
const ARROW: f32 = 40.;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_glides_as_chrome_does() {
        let trip = Trip {
            from: 0.,
            to: 1600.,
            since: 1.,
        };
        assert_eq!(trip.at(1.), (0., true));
        // Measured in Chrome 159: 652 at 166ms, 1016 at 216ms, 1433 at 366ms, there after 648ms.
        for (at, y) in [(1.166, 652.), (1.216, 1016.), (1.366, 1433.)] {
            assert!((trip.at(at).0 - y).abs() < 30., "{:?}", trip.at(at));
        }
        assert_eq!(trip.at(1.67), (1600., false));
    }
}
