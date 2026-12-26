//! What an agent shows while it works.

mod cascade;
mod progress;
mod reasoning;

pub use progress::AgentProgress;
pub use reasoning::{ReasoningText, ReasoningTextVariant};

use crate::{prelude::*, text_animation::TextShimmer};

/// "Thinking…", with a highlight that keeps sweeping over it.
///
/// ```
/// # use beui::{loading_states::ThinkingShimmer, prelude::*};
/// ThinkingShimmer::new("thinking").type_sm();
/// ThinkingShimmer::new("planning").text("Planning…").duration(2.4);
/// ```
#[derive(IntoElement)]
pub struct ThinkingShimmer {
    id: ElementId,
    text: SharedString,
    duration: f32,
    style: StyleRefinement,
}

impl ThinkingShimmer {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            text: "Thinking…".into(),
            duration: 1.8,
            style: StyleRefinement::default(),
        }
    }

    /// Says something else.
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }

    /// How many seconds one sweep takes, 1.8 by default.
    pub fn duration(mut self, seconds: f32) -> Self {
        self.duration = seconds;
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
            .duration(self.duration)
            .medium();
        gpui::Refineable::refine(text.style(), &self.style);
        text
    }
}
