//! Text that reveals, sweeps, shimmers, cascades and scrambles.

mod chromatic;
mod reveal;
pub(crate) mod scramble;
#[cfg(test)]
mod tests;

pub use chromatic::ChromaticTextReveal;
pub use reveal::{TextReveal, TextRevealSplit};
pub use scramble::TextScramble;

use crate::{
    action_swap::ActionSwapText, aria::spoken, in_sight::in_sight, prelude::*,
    shared::shimmer::Shimmer,
};
use std::time::Duration;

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
    /// `text` is what shows and what a screen reader reads. `id` is unique among its siblings, and
    /// the sweep starts over when it changes.
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            duration: 2.5,
            tracking: 0.,
            style: StyleRefinement::default(),
        }
    }

    /// How long one sweep takes: 2.5 seconds by default.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration.as_secs_f32();
        self
    }

    /// Space between letters in em, 0 by default: CSS `letter-spacing`.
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
        let mut root = spoken(div().id(self.id.clone()), self.text.clone());
        root.style().refine(&self.style);
        window.with_id(self.id, |window| {
            let label = || text(self.text.clone()).tracking(self.tracking);
            let filled = Shimmer::Text.fill("sweep", self.duration, label, window, cx);
            root.child(in_sight(!motion::reduced_motion(cx), filled))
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
    /// The first `text` is there at once, and any other one after it cascades in. `id` is unique
    /// among its siblings and has to stay the same for that.
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        let text = text.into();
        Self(ActionSwapText::new(id, text.clone(), text).cascade())
    }

    /// Space between letters in em, 0 by default: CSS `letter-spacing`.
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

/// How much of a text has to be visible for it to begin.
const VISIBLE: f32 = 0.4;
