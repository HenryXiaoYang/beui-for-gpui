use super::cascade::cascade;
use crate::{
    in_sight::in_sight,
    loader::{Loader, LoaderVariant},
    prelude::*,
    shared::shimmer::Shimmer,
    text_animation::scramble::Scramble,
};
use gpui::{Context, Task, accesskit::Live};
use std::time::Duration;

/// How one phrase of a [`ReasoningText`] turns into the next.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReasoningTextVariant {
    /// Letter by letter.
    #[default]
    Cascade,
    /// A quick crossfade.
    Swap,
    /// Through random letters.
    Scramble,
}

/// Shimmering phrases that take turns while an agent works.
///
/// ```
/// # use beui::loading_states::{ReasoningText, ReasoningTextVariant};
/// ReasoningText::new("reasoning")
///     .phrases(["Searching", "Reading", "Composing"])
///     .variant(ReasoningTextVariant::Swap);
/// ```
#[derive(IntoElement)]
pub struct ReasoningText {
    id: ElementId,
    phrases: Vec<SharedString>,
    variant: ReasoningTextVariant,
    interval: Duration,
    shimmer_duration: f32,
    indicator: Option<AnyElement>,
    style: StyleRefinement,
}

impl ReasoningText {
    /// Takes turns with four phrases of its own, the first of which is "Thinking", until it gets
    /// others. `id` is unique among its siblings, and which phrase is on is kept under it.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            phrases: Vec::new(),
            variant: ReasoningTextVariant::default(),
            interval: Duration::from_millis(1800),
            shimmer_duration: 2.2,
            indicator: None,
            style: StyleRefinement::default(),
        }
    }

    /// Adds one phrase after those that are there, as [`phrases`](Self::phrases) does.
    pub fn phrase(self, phrase: impl Into<SharedString>) -> Self {
        self.phrases([phrase])
    }

    /// What to say in place of its own phrases, unless there are none. An ellipsis is added to
    /// each.
    pub fn phrases<P: Into<SharedString>>(mut self, phrases: impl IntoIterator<Item = P>) -> Self {
        self.phrases.extend(phrases.into_iter().map(Into::into));
        self
    }

    /// How one phrase turns into the next, [`ReasoningTextVariant::Cascade`] by default.
    pub fn variant(mut self, variant: ReasoningTextVariant) -> Self {
        self.variant = variant;
        self
    }

    /// How long each phrase shows: 1.8 seconds by default, and at least 0.6.
    pub fn interval(mut self, interval: Duration) -> Self {
        self.interval = interval;
        self
    }

    /// How long one sweep of the highlight takes: 2.2 seconds by default.
    pub fn shimmer_duration(mut self, shimmer_duration: Duration) -> Self {
        self.shimmer_duration = shimmer_duration.as_secs_f32();
        self
    }

    /// Replaces the loader in front of the phrase. It goes into a box of 12px.
    pub fn indicator(mut self, indicator: impl IntoElement) -> Self {
        self.indicator = Some(indicator.into_any_element());
        self
    }
}

impl Styled for ReasoningText {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Which phrase is on.
#[derive(Default)]
struct Turns {
    index: usize,
    /// The interval and the number of phrases that the timer was set for.
    pace: (Duration, usize),
    timer: Option<Task<()>>,
}

impl Turns {
    fn keep(&mut self, interval: Duration, count: usize, cx: &mut Context<Self>) {
        if self.pace == (interval, count) {
            return;
        }
        self.pace = (interval, count);
        self.timer = (count > 1).then(|| {
            cx.spawn(async move |turns, cx| {
                loop {
                    cx.background_executor().timer(interval).await;
                    let turned = turns.update(cx, |turns, cx| {
                        turns.index = (turns.index + 1) % count;
                        cx.notify();
                    });
                    if turned.is_err() {
                        return;
                    }
                }
            })
        });
    }
}

impl RenderOnce for ReasoningText {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.phrases.is_empty() {
            self.phrases = [
                "Thinking",
                "Reading the context",
                "Connecting the details",
                "Forming a response",
            ]
            .map(SharedString::from)
            .to_vec();
        }
        let theme = *cx.theme();
        let mut root = div()
            .flex()
            .flex_none()
            .items_center()
            .gap_2()
            .type_sm()
            .medium()
            .text_color(theme.muted_foreground);
        root.style().refine(&self.style);
        let style = root.style().text.clone();
        window.with_id(self.id.clone(), |window| {
            window.with_text_style(Some(style), |window| {
                let turns = window.use_keyed_state("turns", cx, |_, _| Turns::default());
                // A timer for longer than the clock can count would stop the app.
                let longest = Duration::from_secs(24 * 60 * 60);
                let interval = self.interval.clamp(Duration::from_millis(600), longest);
                let index = turns.update(cx, |turns, cx| {
                    turns.keep(interval, self.phrases.len(), cx);
                    turns.index
                });
                let phrase = self.phrases[index % self.phrases.len()].clone();
                let length = |phrase: &&SharedString| phrase.encode_utf16().count();
                let longest = self.phrases.iter().rev().max_by_key(length);
                let longest = longest.unwrap_or(&phrase);
                let layers = self.layers(&phrase, window, cx);
                let cell = |content: AnyElement| {
                    let row = div().flex().col_start(1).row_start(1);
                    row.child(div().flex_none().child(content))
                };
                let widest = div()
                    .invisible()
                    .child(text(format!("{longest}…")).nowrap());
                let indicator = self.indicator.unwrap_or_else(|| {
                    Loader::new("loader")
                        .variant(LoaderVariant::AsciiLine)
                        .size(14.)
                        .duration(Duration::from_millis(800))
                        // The phrase says it.
                        .aria_label("")
                        .into_any_element()
                });
                root.id(self.id)
                    .announce(phrase, Live::Polite)
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .size_3()
                            .items_center()
                            .justify_center()
                            .child(indicator),
                    )
                    .child(
                        div()
                            .grid()
                            .grid_cols_max_content(1)
                            .overflow_hidden()
                            .child(cell(widest.into_any_element()))
                            .children(layers.into_iter().map(cell)),
                    )
            })
        })
    }
}

impl ReasoningText {
    fn layers(&self, phrase: &SharedString, window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
        let reduce = motion::reduced_motion(cx);
        let duration = self.shimmer_duration;
        let phrase = SharedString::from(format!("{phrase}…"));
        let shimmer = |id: ElementId, label: SharedString, window: &mut Window, cx: &mut App| {
            let label = move || text(label.clone()).nowrap();
            Shimmer::Text.fill(id, duration, label, window, cx)
        };
        match self.variant {
            ReasoningTextVariant::Cascade if reduce => {
                vec![shimmer("sweep".into(), phrase, window, cx).into_any_element()]
            }
            ReasoningTextVariant::Cascade => cascade(&phrase, duration, window, cx),
            ReasoningTextVariant::Scramble => {
                let shown = Scramble::default().show("shown", phrase, window, cx);
                let label = move || text(shown.clone()).tabular().nowrap();
                let filled = Shimmer::Text.fill("sweep", duration, label, window, cx);
                vec![in_sight(!reduce, filled).into_any_element()]
            }
            ReasoningTextVariant::Swap => {
                let swap = Transition::tween(if reduce { 0.12 } else { 0.2 }, Ease::OUT);
                let phrases = motion::presence_list("phrases", &[phrase], swap, swap, window, cx);
                let phrases = phrases.into_iter().map(|present| {
                    let shown = if present.initial && present.presence.open {
                        1.
                    } else {
                        present.presence.progress
                    };
                    let away = if present.presence.open { 3. } else { -3. };
                    let y = if reduce { 0. } else { away * (1. - shown) };
                    let filled = shimmer(present.key.clone().into(), present.key, window, cx)
                        .opacity(shown)
                        .transform(crate::Transform::new().translate(0., y));
                    in_sight(!reduce, filled).into_any_element()
                });
                phrases.collect()
            }
        }
    }
}

// The window for tests comes with the agent components.
#[cfg(all(test, feature = "agent-activity"))]
mod tests {
    use super::*;
    use crate::shared::agent::stage::{change, frames, stage};

    #[derive(Clone)]
    struct Page(usize, Duration);

    impl gpui::Global for Page {}

    fn page(page: &Page, _: &mut Window, _: &mut App) -> AnyElement {
        let phrases = ["One", "Two", "Three"].into_iter().take(page.0);
        let variants = [
            ReasoningTextVariant::Cascade,
            ReasoningTextVariant::Swap,
            ReasoningTextVariant::Scramble,
        ];
        let texts = variants.into_iter().enumerate().map(|(i, variant)| {
            let text = ReasoningText::new(i).phrases(phrases.clone());
            text.variant(variant).interval(page.1)
        });
        div().children(texts).into_any_element()
    }

    #[gpui::test]
    fn phrases_can_change_at_any_time(cx: &mut gpui::TestAppContext) {
        let cx = stage(Page(3, Duration::ZERO), page, cx);
        // At the third phrase, and halfway to it.
        for at in [80, 3, 40] {
            frames(cx, at);
            for count in [1, 0, 2, 3] {
                cx.update(|_, cx| change(cx, |page: &mut Page| page.0 = count));
                frames(cx, 4);
            }
        }
        cx.update(|_, cx| change(cx, |page: &mut Page| page.1 = Duration::MAX));
        frames(cx, 1);
    }

    #[gpui::test]
    fn a_screen_reader_hears_each_phrase(cx: &mut gpui::TestAppContext) {
        let draw = |_: &Page, _: &mut Window, _: &mut App| {
            let texts = ReasoningText::new("text").phrases(["One", "Two"]);
            let progress = crate::loading_states::AgentProgress::new("progress");
            div().child(texts).child(progress).into_any_element()
        };
        let cx = stage(Page(0, Duration::ZERO), draw, cx);
        let expected = "Label =\"One\" polite\nLabel =\"Churning, in progress\" polite\n";
        assert_eq!(crate::aria::testing::tree(cx), expected);
    }
}
