use crate::{aria::spoken, env, prelude::*};
use std::time::Duration;
use unicode_segmentation::UnicodeSegmentation as _;

const GLYPHS: &str = "ABCDEFGHJKLMNPQRSTUVWXYZ0123456789#%&@$?/";

/// Text that runs through random letters whenever it changes, and settles from left to right.
/// With reduced motion it changes at once.
///
/// ```
/// # use beui::{prelude::*, text_animation::TextScramble};
/// # let running = true;
/// let status = if running { "Running the checks" } else { "Preparing the update" };
/// TextScramble::new("status", status).mono();
/// ```
#[derive(IntoElement)]
pub struct TextScramble {
    id: ElementId,
    text: SharedString,
    duration: Option<f32>,
    glyphs: SharedString,
    tracking: f32,
    tabular: bool,
    style: StyleRefinement,
}

impl TextScramble {
    /// The first `text` is there at once, and any other one after it comes out of the random
    /// letters. `id` is unique among its siblings and has to stay the same for that.
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            duration: None,
            glyphs: GLYPHS.into(),
            tracking: 0.,
            tabular: false,
            style: StyleRefinement::default(),
        }
    }

    /// How long it takes to settle. By default 0.42 to 0.76 seconds, depending on the length.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = Some(duration.as_secs_f32());
        self
    }

    /// The characters it runs through. Without any the text changes at once.
    pub fn glyphs(mut self, glyphs: impl Into<SharedString>) -> Self {
        self.glyphs = glyphs.into();
        self
    }

    /// Space between letters in em, 0 by default: CSS `letter-spacing`.
    pub fn tracking(mut self, em: f32) -> Self {
        self.tracking = em;
        self
    }

    /// Gives all digits the same width: Tailwind's `tabular-nums`.
    pub fn tabular(mut self) -> Self {
        self.tabular = true;
        self
    }
}

impl Styled for TextScramble {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for TextScramble {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut root = spoken(div().id(self.id.clone()), self.text.clone());
        root.style().refine(&self.style);
        window.with_id(self.id, |window| {
            let scramble = Scramble {
                glyphs: &self.glyphs,
                duration: self.duration,
                ..Scramble::default()
            };
            let shown = scramble.show("shown", self.text, window, cx);
            let label = text(shown).tracking(self.tracking).nowrap();
            root.child(if self.tabular { label.tabular() } else { label })
        })
    }
}

/// How a scramble runs.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Scramble<'a> {
    pub glyphs: &'a str,
    /// Seconds between two sets of random letters, at least.
    pub tick: f64,
    /// In seconds, or by the length of the text.
    pub duration: Option<f32>,
    /// Whether it also runs for its first text.
    pub on_mount: bool,
}

impl Default for Scramble<'_> {
    fn default() -> Self {
        Self {
            glyphs: GLYPHS,
            tick: 0.04,
            duration: None,
            on_mount: false,
        }
    }
}

struct State {
    text: SharedString,
    shown: SharedString,
    run: Option<Run>,
}

#[derive(Clone, Copy)]
struct Run {
    since: f64,
    last: Option<f64>,
}

impl Scramble<'_> {
    /// What to draw for `text` now, for components that set it themselves.
    pub(crate) fn show(
        self,
        id: impl Into<ElementId>,
        text: SharedString,
        window: &mut Window,
        cx: &mut App,
    ) -> SharedString {
        let glyphs: Vec<&str> = self.glyphs.graphemes(true).collect();
        if motion::reduced_motion(cx) || glyphs.is_empty() {
            // Forgets what it showed, so that it doesn't run when motion comes back.
            return text;
        }
        let now = motion::now(cx);
        let id = id.into();
        let state = window.use_keyed_state(id.clone(), cx, |_, _| State {
            text: text.clone(),
            shown: text.clone(),
            run: self.on_mount.then_some(Run {
                since: now,
                last: None,
            }),
        });
        let (shown, next) = state.update(cx, |state, cx| {
            if state.text != text {
                state.text = text;
                state.run = Some(Run {
                    since: now,
                    last: None,
                });
            }
            let Some(run) = &mut state.run else {
                return (state.shown.clone(), None);
            };
            let letters: Vec<&str> = state.text.graphemes(true).collect();
            let duration = self
                .duration
                .map_or((letters.len() as f64 * 0.032).clamp(0.42, 0.76), f64::from);
            let elapsed = now - run.since;
            // Times add up to a little less than they should.
            const SLACK: f64 = 1e-6;
            if elapsed + SLACK >= duration {
                state.run = None;
                state.shown = state.text.clone();
                return (state.shown.clone(), None);
            }
            if elapsed > 0. && run.last.is_none_or(|last| now - last + SLACK >= self.tick) {
                run.last = Some(now);
                let settled = settled(elapsed / duration, letters.len());
                let shown: String = letters
                    .iter()
                    .enumerate()
                    .map(|(nth, letter)| match *letter {
                        letter if nth < settled || letter == " " => letter,
                        _ => {
                            let pick = (env::random(cx) * glyphs.len() as f32) as usize;
                            glyphs[pick.min(glyphs.len() - 1)]
                        }
                    })
                    .collect();
                state.shown = shown.into();
            }
            let next = run.last.map_or(now, |last| last + self.tick);
            (state.shown.clone(), Some(next.min(run.since + duration)))
        });
        // Nothing changes between two sets.
        match next {
            Some(next) if next > now => motion::wake((id, "tick"), next, window, cx),
            Some(_) => window.request_animation_frame(),
            None => {}
        }
        shown
    }
}

/// How many of `count` letters have settled.
fn settled(progress: f64, count: usize) -> usize {
    (progress * count as f64 + 1e-4) as usize
}

#[cfg(test)]
mod tests {
    use super::settled;

    #[test]
    fn letters_settle_one_by_one() {
        assert_eq!(settled(0., 4), 0);
        assert_eq!(settled(0.24, 4), 0);
        assert_eq!(settled(0.25, 4), 1);
        assert_eq!(settled(0.1 + 0.2, 10), 3);
        assert_eq!(settled(1., 4), 4);
        assert_eq!(settled(1., 0), 0);
    }
}
