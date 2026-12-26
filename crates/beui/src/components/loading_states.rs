//! What an agent shows while it works.

mod cascade;
mod progress;
mod reasoning;

pub use progress::AgentProgress;
pub use reasoning::{ReasoningText, ReasoningTextVariant};

use crate::{prelude::*, text_animation::TextShimmer};
use std::time::Duration;

/// "Thinking…", with a highlight that keeps sweeping over it.
///
/// ```
/// # use beui::{loading_states::ThinkingShimmer, prelude::*};
/// # use std::time::Duration;
/// ThinkingShimmer::new("thinking").type_sm();
/// ThinkingShimmer::new("planning").text("Planning…").duration(Duration::from_millis(2400));
/// ```
#[derive(IntoElement)]
pub struct ThinkingShimmer {
    id: ElementId,
    text: SharedString,
    duration: f32,
    style: StyleRefinement,
}

impl ThinkingShimmer {
    /// Says "Thinking…" with a sweep every 1.8 seconds. `id` is unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            text: "Thinking…".into(),
            duration: 1.8,
            style: StyleRefinement::default(),
        }
    }

    /// The text the highlight sweeps over. "Thinking…" by default.
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }

    /// How long one sweep takes: 1.8 seconds by default.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration.as_secs_f32();
        self
    }
}

impl Styled for ThinkingShimmer {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ThinkingShimmer {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut text = TextShimmer::new(self.id, self.text)
            .duration(Duration::from_secs_f32(self.duration))
            .medium();
        gpui::Refineable::refine(text.style(), &self.style);
        text
    }
}
