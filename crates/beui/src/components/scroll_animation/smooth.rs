use super::source::fraction;
use crate::{ambient::provide, movement::shifted, prelude::*, scroll::KeyScroll};
use gpui::{
    AbsoluteLength, FocusHandle, KeyDownEvent, MouseButton, Point, ScrollDelta, ScrollEvent,
    ScrollHandle,
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
    time::Duration,
};

/// What a wheel that turns in lines scrolls per line. In Chrome a notch of three lines is 100px.
const LINE: f32 = 100. / 3.;

thread_local! {
    static ENCLOSING: RefCell<Option<SmoothScrollHandle>> = const { RefCell::new(None) };
}

/// The handle of the [`SmoothScroll`] around what is being rendered.
pub(super) fn enclosing() -> Option<SmoothScrollHandle> {
    ENCLOSING.with_borrow(Clone::clone)
}

/// Where to scroll to: an offset in pixels, or the name of a [`scroll_target`].
#[derive(Clone, Debug, PartialEq)]
pub enum ScrollTarget {
    /// Pixels from the start of the content, kept within how far it can scroll.
    Offset(Pixels),
    /// The name of a [`scroll_target`]. A `#` before it is ignored, and an unknown name scrolls
    /// nowhere.
    Named(SharedString),
}

impl From<Pixels> for ScrollTarget {
    fn from(offset: Pixels) -> Self {
        Self::Offset(offset)
    }
}

impl From<&'static str> for ScrollTarget {
    fn from(name: &'static str) -> Self {
        Self::Named(name.into())
    }
}

impl From<SharedString> for ScrollTarget {
    fn from(name: SharedString) -> Self {
        Self::Named(name)
    }
}

/// How [`SmoothScrollHandle::scroll_to`] gets to its target. The default glides right there, in the
/// box's own duration.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollToOptions {
    /// Added to the target, for example to clear something that covers the top.
    pub offset: Pixels,
    /// Jumps there instead of gliding.
    pub immediate: bool,
    /// How long it takes, in place of the [`SmoothScroll`]'s own duration.
    pub duration: Option<Duration>,
}

/// How a glide gets to its target. Both depend only on the time passed, not on the frame rate.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Curve {
    /// Lenis' exponential ease-out, over so many seconds.
    Ease(f32),
    /// Covers this share of what is left every sixtieth of a second.
    Lerp(f32),
}

#[derive(Clone, Copy, Debug)]
struct Glide {
    from: f32,
    to: f32,
    since: f64,
    curve: Curve,
    /// Started by the wheel, so that more wheel adds to its target.
    wheel: bool,
}

impl Glide {
    /// Where it is `seconds` after it started, and whether it has arrived.
    fn at(&self, seconds: f32) -> (f32, bool) {
        let Self { from, to, .. } = *self;
        if seconds <= 0. {
            return (from, false);
        }
        match self.curve {
            Curve::Ease(duration) => {
                if seconds >= duration {
                    return (to, true);
                }
                let eased = (1.001 - 2f32.powf(-10. * seconds / duration)).min(1.);
                (from + (to - from) * eased, false)
            }
            Curve::Lerp(share) => {
                let at = to + (from - to) * (-share * 60. * seconds).exp();
                if at.round() == to.round() {
                    (to, true)
                } else {
                    (at, false)
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Settings {
    horizontal: bool,
    curve: Curve,
    /// The border before the content, which beUI counts as part of the way to a named target when
    /// it glides there.
    border: f32,
}

struct Shared {
    scroll: ScrollHandle,
    settings: Cell<Settings>,
    glide: Cell<Option<Glide>>,
    /// The last position and when it was read, for the velocity.
    seen: Cell<(f64, f32)>,
    velocity: Cell<f32>,
    /// Where the named targets start in the content.
    targets: RefCell<HashMap<SharedString, f32>>,
}

/// Reads and drives a [`SmoothScroll`]. Cheap to clone.
#[derive(Clone)]
pub struct SmoothScrollHandle(Rc<Shared>);

impl Default for SmoothScrollHandle {
    fn default() -> Self {
        Self::new()
    }
}

impl SmoothScrollHandle {
    /// Moves nothing until it is given to a box with [`SmoothScroll::track_scroll`]. Keep it with
    /// your state, one for each box.
    pub fn new() -> Self {
        Self(Rc::new(Shared {
            scroll: ScrollHandle::new(),
            settings: Cell::new(Settings {
                horizontal: false,
                curve: Curve::Ease(1.2),
                border: 0.,
            }),
            glide: Cell::new(None),
            seen: Cell::new((0., 0.)),
            velocity: Cell::new(0.),
            targets: RefCell::default(),
        }))
    }

    /// The handle of the [`SmoothScroll`] around the component that is being rendered.
    pub fn enclosing() -> Option<Self> {
        enclosing()
    }

    /// GPUI's own handle for the element that scrolls.
    pub fn scroll_handle(&self) -> &ScrollHandle {
        &self.0.scroll
    }

    /// How far it has scrolled along its axis.
    pub fn scroll(&self, cx: &App) -> Pixels {
        self.step(cx);
        px(self.position())
    }

    /// How far it has scrolled, from 0 to 1.
    pub fn progress(&self, cx: &App) -> f32 {
        self.step(cx);
        let laid_out = self.length() > 0.;
        fraction(self.position(), self.limit(), laid_out)
    }

    /// How fast it scrolls, in pixels per sixtieth of a second. Negative towards the start.
    pub fn velocity(&self, cx: &App) -> f32 {
        self.step(cx);
        self.0.velocity.get()
    }

    /// Glides to `target`, or jumps there with reduced motion. Does nothing for a name that no
    /// [`scroll_target`] inside has.
    pub fn scroll_to(
        &self,
        target: impl Into<ScrollTarget>,
        options: ScrollToOptions,
        window: &mut Window,
        cx: &mut App,
    ) {
        let settings = self.0.settings.get();
        let target = match target.into() {
            ScrollTarget::Offset(offset) => f32::from(offset),
            ScrollTarget::Named(name) => {
                let targets = self.0.targets.borrow();
                let Some(at) = targets.get(name.trim_start_matches('#')) else {
                    return;
                };
                if motion::reduced_motion(cx) {
                    *at
                } else {
                    at + settings.border
                }
            }
        };
        let curve = match options.duration {
            Some(duration) => Curve::Ease(duration.as_secs_f32()),
            None => settings.curve,
        };
        let to = target + f32::from(options.offset);
        self.glide(to, curve, options.immediate, false, window, cx);
    }

    fn glide(
        &self,
        to: f32,
        curve: Curve,
        immediate: bool,
        wheel: bool,
        window: &mut Window,
        cx: &App,
    ) {
        self.step(cx);
        let to = to.clamp(0., self.limit());
        let from = self.position();
        if immediate || motion::reduced_motion(cx) {
            self.0.glide.set(None);
            self.set_position(to);
        } else {
            self.0.glide.set((from != to).then(|| Glide {
                from,
                to,
                since: motion::now(cx),
                curve,
                wheel,
            }));
        }
        window.refresh();
    }

    /// Moves it to where it should be now, and says whether it is still moving. Any number of
    /// calls in a frame do the same as one.
    pub(super) fn step(&self, cx: &App) -> bool {
        let now = motion::now(cx);
        if let Some(glide) = self.0.glide.get() {
            let (at, arrived) = if motion::reduced_motion(cx) {
                (glide.to, true)
            } else {
                glide.at((now - glide.since) as f32)
            };
            self.set_position(at.clamp(0., self.limit()));
            if arrived {
                self.0.glide.set(None);
            }
        }
        let position = self.position();
        let (then, last) = self.0.seen.get();
        if now > then {
            self.0
                .velocity
                .set(((f64::from(position - last)) / (now - then) / 60.) as f32);
            self.0.seen.set((now, position));
        }
        self.0.glide.get().is_some() || self.0.velocity.get() != 0.
    }

    fn position(&self) -> f32 {
        let offset = self.0.scroll.offset();
        -f32::from(if self.horizontal() {
            offset.x
        } else {
            offset.y
        })
    }

    fn set_position(&self, position: f32) {
        let mut offset = self.0.scroll.offset();
        if self.horizontal() {
            offset.x = px(-position);
        } else {
            offset.y = px(-position);
        }
        self.0.scroll.set_offset(offset);
    }

    fn horizontal(&self) -> bool {
        self.0.settings.get().horizontal
    }

    /// The largest position.
    fn limit(&self) -> f32 {
        let max = self.0.scroll.max_offset();
        f32::from(if self.horizontal() { max.x } else { max.y })
    }

    /// The length of the visible part.
    fn length(&self) -> f32 {
        let size = self.0.scroll.bounds().size;
        f32::from(if self.horizontal() {
            size.width
        } else {
            size.height
        })
    }

    /// Where more wheel or keys start from: the end of the glide they started.
    fn goal(&self) -> f32 {
        match self.0.glide.get() {
            Some(glide) if glide.wheel => glide.to,
            _ => self.position(),
        }
    }

    fn on_wheel(&self, event: &ScrollEvent, multiplier: f32, window: &mut Window, cx: &mut App) {
        // A pinch on a trackpad.
        if event.modifiers.control {
            return;
        }
        let delta = match event.delta {
            ScrollDelta::Pixels(delta) => delta.map(f32::from),
            ScrollDelta::Lines(lines) => lines.map(|lines| lines * LINE),
        };
        let delta = -if self.horizontal() && delta.x.abs() >= delta.y.abs() {
            delta.x
        } else {
            delta.y
        };
        if delta == 0. {
            return;
        }
        self.step(cx);
        let (position, limit) = (self.position(), self.limit());
        // At an end the rest is for what this is in.
        if (delta > 0. && position < limit) || (delta < 0. && position > 0.) {
            cx.stop_propagation();
        }
        if event.source == gpui::ScrollSource::Touch {
            // Follows the finger, and GPUI adds the momentum.
            self.glide(position + delta, Curve::Lerp(1.), true, true, window, cx);
            return;
        }
        let curve = self.0.settings.get().curve;
        let goal = self.goal();
        let to = (goal + delta * multiplier).clamp(0., limit);
        if to != goal {
            self.glide(to, curve, false, true, window, cx);
        }
    }

    fn on_key(&self, event: &KeyDownEvent, focused: bool, window: &mut Window, cx: &mut App) {
        let view = self.length().into();
        let Some(key) = KeyScroll::new(event, self.horizontal(), view, focused, window) else {
            return;
        };
        let to = key.from(self.goal().into(), self.limit().into()) as f32;
        cx.stop_propagation();
        self.glide(to, self.0.settings.get().curve, false, true, window, cx);
    }
}

/// Names `child` as a place to scroll to in the [`SmoothScroll`] around it. A `name` that starts
/// with `#` is never found.
///
/// ```
/// # use beui::{prelude::*, scroll_animation::{ScrollTo, SmoothScroll, scroll_target}};
/// # let (intro, pricing) = (div(), div());
/// SmoothScroll::new("page")
///     .child(ScrollTo::new("to-pricing").to("pricing").child(text("Pricing").id("label")))
///     .child(intro)
///     .child(scroll_target("pricing", pricing));
/// ```
pub fn scroll_target(name: impl Into<SharedString>, child: impl IntoElement) -> impl IntoElement {
    let name = name.into();
    shifted(child, move |bounds, _, _| {
        if let Some(handle) = enclosing() {
            let at = bounds.origin - handle.0.scroll.bounds().origin - handle.0.scroll.offset();
            let at = if handle.horizontal() { at.x } else { at.y };
            handle
                .0
                .targets
                .borrow_mut()
                .insert(name.clone(), at.into());
        }
        Point::default()
    })
}

/// A box that scrolls its children, and glides where the wheel, the keyboard or a
/// [`ScrollTo`](super::ScrollTo) sends it. Give it a height, or a width when it is
/// [`horizontal`](Self::horizontal).
///
/// Components inside find it by themselves; from elsewhere, use a [`SmoothScrollHandle`]. With
/// reduced motion it scrolls as any other box. The arrow, page, Home and End keys work while it or
/// something in it has focus, which a press gives it.
///
/// ```
/// # use beui::{prelude::*, scroll_animation::SmoothScroll};
/// SmoothScroll::new("notes")
///     .h_64()
///     .children((1..=16).map(|n| text(format!("Section {n}"))));
/// ```
#[derive(IntoElement)]
pub struct SmoothScroll {
    id: ElementId,
    handle: Option<SmoothScrollHandle>,
    focus: Option<FocusHandle>,
    lerp: f32,
    duration: Duration,
    horizontal: bool,
    wheel_multiplier: f32,
    children: Vec<AnyElement>,
    pinned: Vec<AnyElement>,
    style: StyleRefinement,
}

impl SmoothScroll {
    /// `id` is unique among its siblings: how far it has scrolled is kept under it. It scrolls up
    /// and down.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            handle: None,
            focus: None,
            lerp: 0.1,
            duration: Duration::from_millis(1200),
            horizontal: false,
            wheel_multiplier: 1.,
            children: Vec::new(),
            pinned: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Uses this handle instead of one of its own, to read and drive the scrolling from elsewhere.
    pub fn track_scroll(mut self, handle: &SmoothScrollHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }

    /// Uses this handle instead of one of its own, which isn't a tab stop. Where nothing inside
    /// takes focus, give it one that is, so that the keys can be reached without a pointer.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// How long it takes to get anywhere, 1.2 seconds by default.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    /// The share of the remaining way it covers every sixtieth of a second, 0.1 by default. Only
    /// used when the [`duration`](Self::duration) is zero.
    pub fn lerp(mut self, lerp: f32) -> Self {
        self.lerp = lerp;
        self
    }

    /// Scrolls sideways instead of up and down, also with a vertical wheel. Children still stack,
    /// so give it a single one that is a row.
    pub fn horizontal(mut self, horizontal: bool) -> Self {
        self.horizontal = horizontal;
        self
    }

    /// How many times as far a mouse wheel or trackpad scrolls, 1 by default. A finger on a
    /// touchscreen always moves the content along with it.
    pub fn wheel_multiplier(mut self, multiplier: f32) -> Self {
        self.wheel_multiplier = multiplier;
        self
    }

    /// Adds an absolutely positioned child that stays in place while the others scroll beneath
    /// it, for what beUI makes `sticky`. It takes no room, so leave some in the content.
    pub fn pinned(mut self, child: impl IntoElement) -> Self {
        self.pinned.push(child.into_any_element());
        self
    }
}

impl ParentElement for SmoothScroll {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for SmoothScroll {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for SmoothScroll {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let own = window.use_keyed_state("scroll", cx, |_, cx| {
                (SmoothScrollHandle::new(), cx.focus_handle())
            });
            let (own, own_focus) = own.read(cx).clone();
            let handle = self.handle.unwrap_or(own);
            let focus = self.focus.unwrap_or(own_focus);

            let rem = window.rem_size();
            let borders = &self.style.border_widths;
            let border = if self.horizontal {
                borders.left
            } else {
                borders.top
            };
            let border = border.map_or(px(0.), |width| width.to_pixels(rem));
            handle.0.settings.set(Settings {
                horizontal: self.horizontal,
                curve: if self.duration.is_zero() {
                    Curve::Lerp(self.lerp)
                } else {
                    Curve::Ease(self.duration.as_secs_f32())
                },
                border: border.into(),
            });
            if handle.step(cx) {
                window.request_animation_frame();
            }

            // Padding scrolls with the content. The border doesn't, and GPUI would leave it out of
            // how far the content can scroll, so the outer element has it.
            let padding = std::mem::take(&mut self.style.padding);
            let corners = &self.style.corner_radii;
            let radii = gpui::Corners {
                top_left: corners.top_left,
                top_right: corners.top_right,
                bottom_right: corners.bottom_right,
                bottom_left: corners.bottom_left,
            }
            .map(|radius: &Option<AbsoluteLength>| {
                (radius.map_or(px(0.), |radius| radius.to_pixels(rem)) - border).max(px(0.))
            });
            let (wheel, keys) = (handle.clone(), handle.clone());
            let (stop, key_focus) = (handle.clone(), focus.clone());
            let multiplier = self.wheel_multiplier;
            let mut scroller = div()
                .id("scroller")
                // Not `overflow_scroll`, with which GPUI would handle the wheel too.
                .overflow_hidden()
                .track_scroll(handle.scroll_handle())
                .on_scroll(move |event, window, cx| wheel.on_wheel(event, multiplier, window, cx))
                .on_mouse_down(MouseButton::Middle, move |_, _, _| stop.0.glide.set(None))
                .flex_grow(1.)
                .flex_shrink(1.)
                .min_h_0()
                .min_w_0()
                .child(
                    div()
                        .map(|this| {
                            if self.horizontal {
                                this.flex_none()
                            } else {
                                this.w_full()
                            }
                        })
                        .children(self.children),
                );
            if self.horizontal {
                scroller = scroller.flex();
            }
            scroller.style().padding = padding;
            let inside = div()
                .relative()
                .flex()
                .flex_col()
                .flex_grow(1.)
                .flex_shrink(1.)
                .min_h_0()
                .child(scroller)
                .children(self.pinned);
            // Rounded corners cut off what scrolls past them, inside the border as in CSS.
            let inside = if radii == gpui::Corners::default() {
                inside.into_any_element()
            } else {
                effect(inside).rounded(radii).clip().into_any_element()
            };
            let mut outer = div()
                .id(id)
                .flex()
                .flex_col()
                .track_focus(&focus)
                .on_key_down(move |event, window, cx| {
                    let focused = key_focus.is_focused(window);
                    keys.on_key(event, focused, window, cx);
                });
            outer.style().refine(&self.style);
            provide(
                &ENCLOSING,
                move |_| Some(handle.clone()),
                outer.child(inside),
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn glide(curve: Curve) -> Glide {
        Glide {
            from: 0.,
            to: 300.,
            since: 0.,
            curve,
            wheel: true,
        }
    }

    /// `scrollTop` that Lenis set in Chrome, which rounds to half pixels.
    #[test]
    fn eases_like_lenis() {
        let glide = glide(Curve::Ease(1.2));
        for (ms, expected) in [(48., 73.), (144., 169.5)] {
            let (at, arrived) = glide.at(ms / 1000.);
            assert!((at - expected).abs() <= 0.26 && !arrived, "{at} at {ms}ms");
        }
        assert_eq!(glide.at(1.2), (300., true));
    }

    #[test]
    fn lerp_does_not_depend_on_the_frame_rate() {
        let whole = glide(Curve::Lerp(0.1));
        let (half, _) = whole.at(0.1);
        let rest = Glide {
            from: half,
            ..whole
        };
        assert!((whole.at(0.25).0 - rest.at(0.15).0).abs() < 0.01);
        assert_eq!(whole.at(2.), (300., true));
    }
}
