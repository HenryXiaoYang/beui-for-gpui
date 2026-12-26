//! The scrolling viewport of a tab list that is too wide for its place.

use super::{TabsLabels, focus_handle};
use crate::{
    Filter,
    interaction::{BoundsTracker, focus_visible},
    prelude::*,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{
    Bounds, Corners, Entity, Role, ScrollEvent, ScrollHandle, canvas, linear_color_stop,
    linear_gradient,
};

/// How much of an end the scroll arrow covers.
const ARROW: f32 = 36.;
/// How wide the faded ends are.
const FADE: f32 = 40.;

/// Which ends have more to scroll to. Known from the second frame on.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Edges {
    overflow: bool,
    left: bool,
    right: bool,
}

impl Edges {
    /// `max` is how far the content can scroll and `at` how far it has.
    fn new(at: f32, max: f32) -> Self {
        Self {
            overflow: max > 1.,
            left: at > 1.,
            right: at < max - 1.,
        }
    }
}

/// How far to scroll so that `tab` is clear of the arrows. Both are left and right edges.
fn reveal(tab: [f32; 2], frame: [f32; 2], edges: Edges) -> f32 {
    let left = frame[0] + if edges.left { ARROW } else { 0. };
    let right = frame[1] - if edges.right { ARROW } else { 0. };
    if tab[0] < left {
        tab[0] - left
    } else if tab[1] > right {
        tab[1] - right
    } else {
        0.
    }
}

/// A browser's smooth scroll, which takes longer the further it goes.
#[derive(Clone, Copy)]
struct Glide {
    from: f32,
    to: f32,
    since: f64,
}

impl Glide {
    /// The scroll position, and whether that is the end.
    fn at(&self, now: f64) -> (f32, bool) {
        let duration = (self.to - self.from).abs().sqrt().min(43.2) / 60.;
        let progress = (now - self.since) as f32 / duration;
        if progress < 1. {
            let eased = Ease::CSS_IN_OUT.at(progress);
            (self.from + (self.to - self.from) * eased, false)
        } else {
            (self.to, true)
        }
    }
}

/// What the scroller last reacted to. The selected tab is shown again when any of it changes.
#[derive(Clone, Debug, Default, PartialEq)]
struct Shown {
    selected: Option<usize>,
    focused: Option<usize>,
    overflow: bool,
    widths: [f32; 2],
}

struct State {
    handle: ScrollHandle,
    edges: Edges,
    glide: Option<Glide>,
    shown: Shown,
}

impl State {
    fn scroll_by(&mut self, delta: f32, now: f64, cx: &App) {
        let from = -f32::from(self.handle.offset().x);
        let to = (from + delta).clamp(0., f32::from(self.handle.max_offset().x).max(0.));
        if from == to {
            self.glide = None;
        } else if motion::reduced_motion(cx) {
            self.glide = None;
            self.handle.set_offset(point(px(-to), px(0.)));
        } else {
            self.glide = Some(Glide {
                from,
                to,
                since: now,
            });
        }
    }
}

pub(super) struct Scroller {
    state: Entity<State>,
    pub selected: Option<usize>,
    pub focused: Option<usize>,
    /// What shows through the faded ends, if the list has a surface.
    pub surface: Option<Hsla>,
    pub labels: TabsLabels,
}

pub(super) fn scroller(window: &mut Window, cx: &mut App) -> Scroller {
    let state = window.use_keyed_state("scroller", cx, |_, _| State {
        handle: ScrollHandle::new(),
        edges: Edges::default(),
        glide: None,
        shown: Shown::default(),
    });
    Scroller {
        state,
        selected: None,
        focused: None,
        surface: None,
        labels: TabsLabels::default(),
    }
}

impl Scroller {
    /// `list` in a row that fills its parent and scrolls sideways if it has to. `tabs` are where
    /// the tabs are.
    pub(super) fn wrap(
        self,
        list: impl IntoElement,
        tabs: Vec<BoundsTracker>,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::Div {
        let now = motion::now(cx);
        let (edges, handle, moving) = self.state.update(cx, |state, _| {
            if let Some(glide) = state.glide {
                let (at, arrived) = glide.at(now);
                state.handle.set_offset(point(px(-at), px(0.)));
                if arrived {
                    state.glide = None;
                }
            }
            (state.edges, state.handle.clone(), state.glide.is_some())
        });
        if moving {
            window.request_animation_frame();
        }

        let wheel = self.state.clone();
        let viewport = div()
            .id("viewport")
            .flex()
            .w_full()
            .min_w_0()
            .overflow_x_scroll()
            .restrict_scroll_to_axis()
            .track_scroll(&handle)
            .on_scroll(move |_: &ScrollEvent, _, cx| {
                wheel.update(cx, |state, _| state.glide = None)
            })
            .child(list);
        let round = px(9999.);
        let viewport = if edges.overflow {
            effect(viewport)
                .rounded(if self.surface.is_some() {
                    round
                } else {
                    px(0.)
                })
                .clip()
                .mask(fades(edges))
        } else {
            effect(viewport)
        };

        let state = self.state.clone();
        let measure = canvas(
            move |_, window, cx| {
                let target = self.focused.or(self.selected);
                let bounds = |index: Option<usize>, cx: &App| {
                    index
                        .and_then(|index| tabs.get(index))
                        .and_then(|tab| tab.get(cx))
                };
                let (tab, selected) = (bounds(target, cx), bounds(self.selected, cx));
                let changed = state.update(cx, |state, cx| {
                    let at = -f32::from(state.handle.offset().x);
                    let max = f32::from(state.handle.max_offset().x);
                    let frame = state.handle.bounds();
                    let edges = Edges::new(at, max);
                    let shown = Shown {
                        selected: self.selected,
                        focused: self.focused,
                        overflow: edges.overflow,
                        widths: [f32::from(frame.size.width), max],
                    };
                    let focus_moved = shown.focused != state.shown.focused;
                    let mut changed = edges != state.edges;
                    state.edges = edges;
                    if shown != state.shown {
                        state.shown = shown;
                        let sides = |b: Bounds<Pixels>| [b.left(), b.right()].map(f32::from);
                        let delta = if focus_moved { tab } else { selected }
                            .map_or(0., |tab| reveal(sides(tab), sides(frame), edges));
                        if delta != 0. {
                            state.scroll_by(delta, now, cx);
                            changed = true;
                        }
                    }
                    changed
                });
                if changed {
                    window.request_animation_frame();
                }
            },
            |_, _, _, _| {},
        )
        .cover();

        let root = div()
            .relative()
            .flex()
            .items_center()
            .w_full()
            .max_w_full()
            .min_w_0();
        if !edges.overflow {
            return root.child(viewport).child(measure);
        }
        let (left, left_face) = arrow(
            -1.,
            self.labels.scroll_left,
            edges.left,
            &self.state,
            window,
            cx,
        );
        let (right, right_face) = arrow(
            1.,
            self.labels.scroll_right,
            edges.right,
            &self.state,
            window,
            cx,
        );
        root.when_some(self.surface, |root, surface| {
            root.rounded(round).bg(surface)
        })
        .children(left)
        .child(viewport)
        .children(right)
        .child(measure)
        .when(edges.left, |root| root.child(blur(true)))
        .when(edges.right, |root| root.child(blur(false)))
        .child(left_face)
        .child(right_face)
    }
}

/// Opaque where the list shows, clear towards ends that have more.
fn fades(edges: Edges) -> impl IntoElement {
    let ink = gpui::black();
    let end = |fades: bool, angle: f32| {
        let outside = if fades { ink.opacity(0.) } else { ink };
        div().flex_none().w(px(FADE)).h_full().bg(linear_gradient(
            angle,
            linear_color_stop(outside, 0.),
            linear_color_stop(ink, 1.),
        ))
    };
    div()
        .flex()
        .size_full()
        .child(end(edges.left, 90.))
        .child(div().flex_1().h_full().bg(ink))
        .child(end(edges.right, 270.))
}

fn blur(left: bool) -> impl IntoElement {
    let ink = gpui::black();
    let mask = div().size_full().bg(linear_gradient(
        if left { 90. } else { 270. },
        linear_color_stop(ink, 0.),
        linear_color_stop(ink.opacity(0.), 1.),
    ));
    let round = px(9999.);
    let strip = div().absolute().top_0().bottom_0().w(px(FADE));
    let (strip, corners) = if left {
        let corners = Corners {
            top_left: round,
            bottom_left: round,
            ..Default::default()
        };
        (strip.left_0(), corners)
    } else {
        let corners = Corners {
            top_right: round,
            bottom_right: round,
            ..Default::default()
        };
        (strip.right_0(), corners)
    };
    strip.child(
        effect(div().size_full())
            .rounded(corners)
            .backdrop(Filter::Blur(2.))
            .mask(mask),
    )
}

/// The button that scrolls towards `direction`, -1 for left and 1 for right, as the element that
/// takes the focus and the one on top that shows and takes the pointer. GPUI's Tab order is the
/// order of painting, in which the left one comes first but has to be drawn last.
fn arrow(
    direction: f32,
    label: SharedString,
    enabled: bool,
    state: &Entity<State>,
    window: &mut Window,
    cx: &mut App,
) -> (Option<AnyElement>, AnyElement) {
    let theme = *cx.theme();
    let (id, path) = if direction < 0. {
        ("scroll-left", "m15 18-6-6 6-6")
    } else {
        ("scroll-right", "m9 18 6-6-6-6")
    };
    window.with_id(id, |window| {
        let pointer = pointer("pointer", window, cx);
        let opacity = match (enabled, pointer.hovered) {
            (false, _) => 0.,
            (true, true) => 0.7,
            (true, false) => 1.,
        };
        let opacity = animated("opacity", opacity, Transition::CSS, window, cx);
        let focus = focus_handle(window, cx).tab_stop(true);
        let ring_shown = focus_visible("ring", &focus, window, cx);
        let state = state.clone();
        let scroll = move |cx: &mut App| {
            let now = motion::now(cx);
            state.update(cx, |state, cx| {
                let page = f32::from(state.handle.bounds().size.width) * 0.8;
                state.scroll_by(direction * page, now, cx);
                cx.notify();
            })
        };
        let place = |id: &'static str| {
            // `with_id` keeps the two arrows' state apart, not their elements.
            let place = div()
                .id((id, usize::from(direction > 0.)))
                .absolute()
                .top_0()
                .bottom_0()
                .w(px(ARROW));
            if direction < 0. {
                place.left_0()
            } else {
                place.right_0()
            }
        };
        let press = scroll.clone();
        let control = enabled.then(|| {
            place("control")
                .track_focus(&focus)
                .role(Role::Button)
                .aria_label(label)
                .on_click(move |_, _, cx| scroll(cx))
                .into_any_element()
        });
        let chevron = drawing(move |bounds, window, _| {
            let at = Placement::fit(bounds, 24., 24.);
            SvgPath::parse(path).stroke(Stroke::round(2.), at, theme.foreground, window);
        });
        let face = place("face")
            .flex()
            .items_center()
            .justify_center()
            .child(chevron.size(px(20.)))
            .when(enabled && ring_shown, |this| {
                let outline = div()
                    .absolute()
                    .inset(px(2.))
                    .border_2()
                    .border_color(theme.ring);
                this.child(if direction < 0. {
                    outline.rounded_l(px(9999.))
                } else {
                    outline.rounded_r(px(9999.))
                })
            })
            // Also tracked while disabled, or it would still think itself hovered afterwards.
            .map(|this| pointer.track(this))
            .when(enabled, |this| {
                this.occlude()
                    .cursor_pointer()
                    .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                        focus.focus(window, cx);
                        window.prevent_default();
                    })
                    .on_click(move |_, _, cx| press(cx))
            });
        (control, effect(face).opacity(opacity).into_any_element())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edges_ignore_a_pixel_of_slack() {
        assert_eq!(Edges::new(0., 0.8), Edges::default());
        let edges = Edges::new(40., 100.);
        assert!(edges.overflow && edges.left && edges.right);
        assert!(!Edges::new(99.5, 100.).right);
    }

    #[test]
    fn a_tab_is_revealed_clear_of_the_arrows() {
        let frame = [100., 400.];
        let both = Edges::new(40., 100.);
        assert_eq!(reveal([200., 280.], frame, both), 0.);
        assert_eq!(reveal([380., 460.], frame, both), 96.);
        assert_eq!(reveal([90., 150.], frame, both), -46.);
        let end = Edges::new(100., 100.);
        assert_eq!(reveal([320., 400.], frame, end), 0.);
    }

    #[test]
    fn smooth_scrolling_ends_where_it_should() {
        let glide = Glide {
            from: 0.,
            to: 144.,
            since: 0.,
        };
        assert!((glide.at(0.1).0 - 72.).abs() < 0.1);
        assert_eq!(glide.at(0.21), (144., true));
    }
}
