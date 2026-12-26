//! Smooth scrolling, and things that move as something scrolls.

mod frame;
mod parallax;
mod progress;
mod reveal;
mod scroll_to;
mod smooth;
mod source;
#[cfg(test)]
mod tests;

pub use parallax::{Parallax, ParallaxAxis};
pub use progress::{ScrollProgress, ScrollProgressEdge};
pub use reveal::ScrollReveal;
pub use scroll_to::ScrollTo;
pub use smooth::{ScrollTarget, ScrollToOptions, SmoothScroll, SmoothScrollHandle, scroll_target};
pub use source::ScrollSource;
