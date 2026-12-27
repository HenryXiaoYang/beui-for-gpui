use super::{SmoothScrollHandle, smooth::enclosing};
use crate::prelude::*;
use gpui::{Bounds, ScrollHandle};

/// What a scroll-driven component follows: the [`ScrollHandle`] of an element that scrolls, or
/// the handle of a [`SmoothScroll`](super::SmoothScroll).
#[derive(Clone)]
pub struct ScrollSource(Kind);

#[derive(Clone)]
enum Kind {
    Native(ScrollHandle),
    Smooth(SmoothScrollHandle),
    /// Nothing known scrolls, so only the window's edges count.
    Window,
}

impl From<&ScrollHandle> for ScrollSource {
    fn from(handle: &ScrollHandle) -> Self {
        Self(Kind::Native(handle.clone()))
    }
}

impl From<&SmoothScrollHandle> for ScrollSource {
    fn from(handle: &SmoothScrollHandle) -> Self {
        Self(Kind::Smooth(handle.clone()))
    }
}

impl ScrollSource {
    /// The [`SmoothScroll`](super::SmoothScroll) around the component, or else the window.
    pub(super) fn or_enclosing(source: Option<Self>) -> Self {
        source.unwrap_or_else(|| {
            Self(match enclosing() {
                Some(handle) => Kind::Smooth(handle),
                None => Kind::Window,
            })
        })
    }

    /// How far it has scrolled down.
    pub(super) fn scroll_y(&self, cx: &App) -> f32 {
        match &self.0 {
            Kind::Native(handle) => -f32::from(handle.offset().y),
            Kind::Smooth(handle) => {
                handle.step(cx);
                -f32::from(handle.scroll_handle().offset().y)
            }
            Kind::Window => 0.,
        }
    }

    /// How far it has scrolled, from 0 to 1.
    pub(super) fn progress(&self, cx: &App) -> f32 {
        match &self.0 {
            Kind::Native(handle) => fraction(
                -f32::from(handle.offset().y),
                handle.max_offset().y.into(),
                handle.bounds().size.height > px(0.),
            ),
            Kind::Smooth(handle) => handle.progress(cx),
            Kind::Window => 0.,
        }
    }

    /// The box that things scroll through, in window coordinates.
    pub(super) fn viewport(&self, window: &Window) -> Bounds<Pixels> {
        match &self.0 {
            Kind::Native(handle) => handle.bounds(),
            Kind::Smooth(handle) => handle.scroll_handle().bounds(),
            Kind::Window => Bounds::new(gpui::Point::default(), window.viewport_size()),
        }
    }
}

/// `offset` of `max`. As in `motion` and Lenis, content that fits is at its end, but content that
/// was never laid out is at its start.
pub(super) fn fraction(offset: f32, max: f32, laid_out: bool) -> f32 {
    if max > 0. {
        (offset / max).clamp(0., 1.)
    } else if laid_out {
        1.
    } else {
        0.
    }
}

/// Trails the scroll softly instead of snapping. Looser than the springs in `motion` on purpose.
pub(super) const TRAIL: Transition = Transition::spring(120., 30., 0.6);
