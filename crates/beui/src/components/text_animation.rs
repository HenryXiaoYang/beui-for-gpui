//! Text that reveals, sweeps, shimmers, cascades and scrambles.

mod chromatic;
mod reveal;
pub(crate) mod scramble;
#[cfg(test)]
mod tests;

pub use chromatic::ChromaticTextReveal;
pub use reveal::{TextReveal, TextRevealSplit};
pub use scramble::TextScramble;

use crate::{action_swap::ActionSwapText, prelude::*, shared::shimmer::Shimmer};
use gpui::{Bounds, Entity, Role};

/// Muted text with a highlight that keeps sweeping over it, for something that is loading.
///
/// ```
/// # use beui::{prelude::*, text_animation::TextShimmer};
/// TextShimmer::new("status", "Loading projects…").type_sm();
/// ```
#[derive(IntoElement)]
pub struct TextShimmer {
    id: ElementId,
    text: SharedString,
    duration: f32,
    tracking: f32,
    style: StyleRefinement,
}

impl TextShimmer {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            duration: 2.5,
            tracking: 0.,
            style: StyleRefinement::default(),
        }
    }

    /// How many seconds one sweep takes, 2.5 by default.
    pub fn duration(mut self, seconds: f32) -> Self {
        self.duration = seconds;
        self
    }

    /// CSS `letter-spacing` in em.
    pub fn tracking(mut self, em: f32) -> Self {
        self.tracking = em;
        self
    }
}

impl Styled for TextShimmer {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for TextShimmer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut root = div()
            .id(self.id.clone())
            .role(Role::Label)
            .aria_label(self.text.clone());
        root.style().refine(&self.style);
        window.with_id(self.id, |window| {
            let label = || text(self.text.clone()).tracking(self.tracking);
            root.child(Shimmer::Text.fill("sweep", self.duration, label, window, cx))
        })
    }
}

/// Text whose letters drop away one by one as the new ones land whenever it changes, like an
/// [`ActionSwapText`] cascade.
///
/// ```
/// # use beui::text_animation::TextCascade;
/// # let saved = true;
/// TextCascade::new("status", if saved { "Saved" } else { "Saving" });
/// ```
#[derive(IntoElement)]
pub struct TextCascade(ActionSwapText);

impl TextCascade {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        let text = text.into();
        Self(ActionSwapText::new(id, text.clone(), text).cascade())
    }

    /// CSS `letter-spacing` in em.
    pub fn tracking(self, em: f32) -> Self {
        Self(self.0.tracking(em))
    }
}

impl Styled for TextCascade {
    fn style(&mut self) -> &mut StyleRefinement {
        self.0.style()
    }
}

impl RenderOnce for TextCascade {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.0
    }
}

/// Whether 40% of an element is visible, or has been: `useInView`. The core's own never forgets.
struct InView {
    seen: Entity<bool>,
    once: bool,
    margin: f32,
}

impl InView {
    fn new(once: bool, window: &mut Window, cx: &mut App) -> Self {
        Self {
            seen: window.use_keyed_state("in-view", cx, |_, _| false),
            once,
            margin: 0.,
        }
    }

    fn get(&self, cx: &App) -> bool {
        *self.seen.read(cx)
    }

    /// Goes in the element, which must be positioned.
    fn probe(self) -> impl IntoElement {
        let watch = move |bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App| {
            let area = |size: gpui::Size<Pixels>| f32::from(size.width) * f32::from(size.height);
            let view = window.content_mask().bounds.dilate(px(self.margin));
            let shown = area(bounds.intersect(&view).size);
            let visible = shown > 0. && shown >= 0.4 * area(bounds.size);
            let seen = *self.seen.read(cx);
            if visible != seen && !(self.once && seen) {
                self.seen.update(cx, |seen, _| *seen = visible);
                window.request_animation_frame();
            }
        };
        gpui::canvas(watch, |_, _, _, _| {}).cover()
    }
}
