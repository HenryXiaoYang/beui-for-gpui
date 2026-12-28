//! Text that turns into other text letter by letter.

use crate::{
    motion::{SPRING_LAYOUT, SPRING_SWAP},
    prelude::*,
    text::{Set, paint_line},
    vector::drawing,
};
use beui_enhance::without_font_smoothing;
use gpui::{Refineable as _, Role, TextStyle};
use std::{collections::HashMap, rc::Rc};
use unicode_segmentation::UnicodeSegmentation as _;

/// Looser than [`SPRING_SWAP`]: a small settle on each letter reads as letters landing.
const SPRING_LETTER: Transition = Transition::spring(520., 22., 0.6);
const STAGGER_IN: f32 = 0.035;
/// Quicker than letters arrive, so that leaving never holds up the entry.
const STAGGER_OUT: f32 = 0.02;
const RISE: f32 = 8.;
const FADE_IN: Transition = Transition::tween(0.16, Ease::OUT);
const FADE_OUT: Transition = Transition::tween(0.12, Ease::OUT);
/// `motion` leaves shorter slides out.
const SHORTEST_SLIDE: f32 = 0.5;

/// Text that morphs when it changes, also in the middle of the last change. Letters both strings
/// share glide to their new places, new ones spring up one by one and old ones drop away. The
/// box springs to the new width, except the first time, when it jumps.
///
/// ```
/// # use beui::{prelude::*, text_morph::TextMorph};
/// # let saved = true;
/// TextMorph::new("label", if saved { "Saved" } else { "Save" });
/// ```
#[derive(IntoElement)]
pub struct TextMorph {
    id: ElementId,
    text: SharedString,
    tracking: f32,
    tabular: bool,
    centered: bool,
    style: StyleRefinement,
}

impl TextMorph {
    /// The first `text` is there at once, and any other one after it morphs out of the last. `id`
    /// is unique among its siblings and has to stay the same for that.
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            tracking: 0.,
            tabular: false,
            centered: false,
            style: StyleRefinement::default(),
        }
    }

    /// Space between letters in em, 0 by default: CSS `letter-spacing`.
    pub fn tracking(mut self, em: f32) -> Self {
        self.tracking = em;
        self
    }

    /// Keeps the text in the middle of its box while the box is still shrinking to fit it. Browsers
    /// do that in a `<button>`.
    pub fn centered(mut self, centered: bool) -> Self {
        self.centered = centered;
        self
    }

    /// Gives all digits the same width: Tailwind's `tabular-nums`.
    pub fn tabular(mut self) -> Self {
        self.tabular = true;
        self
    }
}

impl Styled for TextMorph {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Glyph {
    id: usize,
    letter: SharedString,
    /// Its place in the order of arrival, or `None` if it was there from the start.
    enter: Option<usize>,
    /// Where the layout puts it.
    x: f32,
}

/// A letter on its way out.
#[derive(Clone, Debug, PartialEq)]
struct Leaving {
    glyph: Glyph,
    order: usize,
    /// How far the letter it rides with moves.
    shift: f32,
    /// Where it is going, once known.
    to: Option<f32>,
}

#[derive(Default)]
struct Morph {
    text: Option<SharedString>,
    glyphs: Vec<Glyph>,
    leaving: Vec<Leaving>,
    next: usize,
    /// How many times the text has changed.
    changes: usize,
}

impl Morph {
    /// Pairs the old letters with the new ones by their longest common subsequence. Paired
    /// letters keep their ids. Returns where each new letter slides in from, relative to its
    /// place, by id.
    fn change(
        &mut self,
        text: &SharedString,
        letters: &[SharedString],
        places: &[f32],
    ) -> HashMap<usize, f32> {
        let first = self.text.is_none();
        self.changes += usize::from(!first);
        let old = std::mem::take(&mut self.glyphs);
        self.text = Some(text.clone());
        let old_letters: Vec<_> = old.iter().map(|glyph| &*glyph.letter).collect();
        let new_letters: Vec<_> = letters.iter().map(|letter| &**letter).collect();
        let pairs = common(&old_letters, &new_letters);

        let mut arrived = 0;
        for (index, letter) in letters.iter().enumerate() {
            let kept = pairs.iter().find(|(_, new)| *new == index);
            self.glyphs.push(match kept {
                Some(&(from, _)) => Glyph {
                    x: places[index],
                    ..old[from].clone()
                },
                None => {
                    self.next += 1;
                    arrived += 1;
                    Glyph {
                        id: self.next,
                        letter: letter.clone(),
                        enter: (!first).then_some(arrived - 1),
                        x: places[index],
                    }
                }
            });
        }

        let travel = |&(from, to): &(usize, usize)| places[to] - old[from].x;
        let mut slides = HashMap::new();
        for (index, glyph) in self.glyphs.iter().enumerate() {
            if pairs.iter().any(|(_, new)| *new == index) {
                continue;
            }
            // Travels in with the nearest letter that stays, the one before it if there is one.
            let before = pairs.iter().rev().find(|(_, new)| *new < index);
            if let Some(anchor) = before.or(pairs.first()) {
                slides.insert(glyph.id, -travel(anchor));
            }
        }
        let gone = old.iter().enumerate().rev();
        let gone = gone.filter(|(index, _)| !pairs.iter().any(|(from, _)| from == index));
        for (order, (index, glyph)) in gone.enumerate() {
            let after = pairs.iter().find(|(from, _)| *from > index);
            self.leaving.push(Leaving {
                glyph: glyph.clone(),
                order,
                shift: after.or(pairs.last()).map_or(0., travel),
                to: None,
            });
        }
        slides
    }
}

/// Index pairs of the longest common subsequence of two lists.
fn common(a: &[&str], b: &[&str]) -> Vec<(usize, usize)> {
    let columns = b.len() + 1;
    let mut table = vec![0u32; (a.len() + 1) * columns];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            table[i * columns + j] = if a[i] == b[j] {
                table[(i + 1) * columns + j + 1] + 1
            } else {
                table[(i + 1) * columns + j].max(table[i * columns + j + 1])
            };
        }
    }
    let mut pairs = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if a[i] == b[j] {
            pairs.push((i, j));
            i += 1;
            j += 1;
        } else if table[(i + 1) * columns + j] >= table[i * columns + j + 1] {
            i += 1;
        } else {
            j += 1;
        }
    }
    pairs
}

/// A letter as it is drawn now.
struct Drawn {
    letter: Rc<Set>,
    x: f32,
    y: f32,
    opacity: f32,
}

impl Drawn {
    fn element(self) -> impl IntoElement {
        let Self {
            letter,
            x,
            y,
            opacity,
        } = self;
        let letter = drawing(move |bounds, window, _| {
            let origin = bounds.origin + point(px(x), px(y + letter.baseline));
            let style = window.text_style();
            without_font_smoothing(|| {
                for line in letter.wrap(None, None) {
                    paint_line(&letter, &line, origin, &style, window);
                }
            });
        });
        div().cover().opacity(opacity).child(letter.size_full())
    }
}

impl TextMorph {
    fn shape(
        &self,
        letter: &SharedString,
        style: &TextStyle,
        window: &mut Window,
        cx: &mut App,
    ) -> Rc<Set> {
        let letter = text(letter.clone()).tracking(self.tracking);
        let letter = if self.tabular {
            letter.tabular()
        } else {
            letter
        };
        letter.shape_once(style, window, cx)
    }
}

impl RenderOnce for TextMorph {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut style = window.text_style();
        style.refine(&self.style.text);
        let reduced = motion::reduced_motion(cx);

        let letters: Vec<SharedString> = self
            .text
            .graphemes(true)
            .map(|letter| letter.to_string().into())
            .collect();
        let shapes: Vec<_> = letters
            .iter()
            .map(|letter| self.shape(letter, &style, window, cx))
            .collect();
        let mut width = 0.;
        let mut places = Vec::new();
        for shape in &shapes {
            places.push(width);
            let advance = shape.clusters.last().map_or(0., |cluster| cluster.right);
            // Chromium's boxes are whole 1/64 pixels.
            width += (advance * 64.).ceil() / 64.;
        }

        let mut root = div()
            .id(self.id.clone())
            .relative()
            .flex_none()
            .h(style
                .line_height
                .to_pixels(style.font_size, window.rem_size()))
            .role(Role::Label)
            .aria_value(self.text.clone());
        window.with_id(self.id.clone(), |window| {
            let state = window.use_keyed_state("morph", cx, |_, _| Morph::default());
            let (glyphs, leaving, slides, changed, changes) = state.update(cx, |morph, _| {
                let changed = morph.text.as_ref() != Some(&self.text);
                let slides = if changed {
                    morph.change(&self.text, &letters, &places)
                } else {
                    // The font may have changed under the same text.
                    for (glyph, x) in morph.glyphs.iter_mut().zip(&places) {
                        glyph.x = *x;
                    }
                    HashMap::new()
                };
                (
                    morph.glyphs.clone(),
                    morph.leaving.clone(),
                    slides,
                    changed,
                    morph.changes,
                )
            });
            // Only a change of text moves things; a change of font does not.
            let slide = |spring| {
                if changed && !reduced {
                    spring
                } else {
                    Transition::NONE
                }
            };

            let mut drawn = Vec::new();
            let mut still_leaving = Vec::new();
            for mut gone in leaving {
                let id = gone.glyph.id;
                let rest = gone.to.unwrap_or(gone.glyph.x);
                let mut x = animated(("x", id), rest, Transition::NONE, window, cx);
                if gone.to.is_none() {
                    let slides = !reduced && gone.shift.abs() > SHORTEST_SLIDE;
                    let to = if slides { x + gone.shift } else { rest };
                    gone.to = Some(to);
                    x = animated(("x", id), to, SPRING_LAYOUT, window, cx);
                }
                let (fall, delay) = if reduced {
                    (0., 0.)
                } else {
                    (RISE, gone.order as f32 * STAGGER_OUT)
                };
                let spring = SPRING_LETTER.delay(delay);
                let fade = FADE_OUT.delay(delay);
                let y = animated_from(("y", id), 0., fall, spring, window, cx);
                let opacity = animated_from(("opacity", id), 1., 0., fade, window, cx);
                if opacity == 0. {
                    continue;
                }
                drawn.push(Drawn {
                    letter: self.shape(&gone.glyph.letter, &style, window, cx),
                    // It is taken out of the layout at a whole pixel.
                    x: x + gone.glyph.x.round() - gone.glyph.x,
                    y,
                    opacity,
                });
                still_leaving.push(gone);
            }
            state.update(cx, |morph, _| morph.leaving = still_leaving);

            for (glyph, letter) in glyphs.into_iter().zip(shapes) {
                let Glyph { id, enter, x, .. } = glyph;
                let from = slides.get(&id).copied().unwrap_or(0.);
                let from = if from.abs() > SHORTEST_SLIDE && !reduced {
                    x + from
                } else {
                    x
                };
                let x = animated_from(("x", id), from, x, slide(SPRING_LAYOUT), window, cx);
                let (y, opacity) = match enter {
                    None => (0., 1.),
                    Some(order) => {
                        let (rise, delay) = if reduced {
                            (0., 0.)
                        } else {
                            (RISE, order as f32 * STAGGER_IN)
                        };
                        let spring = SPRING_LETTER.delay(delay);
                        let fade = FADE_IN.delay(delay);
                        (
                            animated_from(("y", id), rise, 0., spring, window, cx),
                            animated_from(("opacity", id), 0., 1., fade, window, cx),
                        )
                    }
                };
                drawn.push(Drawn {
                    letter,
                    x,
                    y,
                    opacity,
                });
            }

            // As in beUI, the box fits its text until the first change, which it therefore follows
            // at once. After that it has a width of whole pixels, which springs.
            let (room, spring) = match changes {
                0 => (width, Transition::NONE),
                1 => (width.round(), Transition::NONE),
                _ => (width.round(), slide(SPRING_SWAP)),
            };
            let room = animated("width", room, spring, window, cx);
            let aside = if self.centered {
                ((room - width) / 2.).max(0.)
            } else {
                0.
            };
            // A box without text has no height of its own and sits on the baseline, so that is
            // where the last letters leave from.
            let below = if self.text.is_empty() {
                self.shape(&" ".into(), &style, window, cx).baseline
            } else {
                0.
            };
            root = root
                .w(px(room.max(0.)))
                .children(drawn.into_iter().map(|mut drawn| {
                    drawn.x += aside;
                    drawn.y += below;
                    drawn.element()
                }));
            root.style().refine(&self.style);
            root
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Context, Render, TestAppContext};
    use std::time::Duration;

    struct Stage(SharedString);

    impl Render for Stage {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            TextMorph::new("morph", self.0.clone())
        }
    }

    #[gpui::test]
    fn rests_after_changes_that_interrupt_each_other(cx: &mut TestAppContext) {
        cx.update(crate::init);
        let (stage, cx) = cx.add_window_view(|_, _| Stage("Save".into()));
        let long = "long ".repeat(60);
        let mut frame = |text: Option<&str>| {
            if let Some(text) = text {
                let text = text.to_string().into();
                stage.update(cx, |stage, cx| {
                    stage.0 = text;
                    cx.notify();
                });
            }
            cx.executor().advance_clock(Duration::from_millis(16));
            let callbacks = cx.update(|window, cx| window.simulate_next_frame(cx));
            cx.run_until_parked();
            callbacks
        };
        for text in ["Saving", "", "Saved 👩‍👩‍👧", &long, "Save"].repeat(5) {
            frame(Some(text));
        }
        assert!(frame(None) > 0);
        // Three hundred letters leave 20ms apart.
        for _ in 0..450 {
            frame(None);
        }
        assert_eq!(frame(None), 0);
    }

    /// Ten pixels per letter.
    fn change(morph: &mut Morph, text: &str) -> HashMap<usize, f32> {
        let letters: Vec<SharedString> = text.chars().map(|c| c.to_string().into()).collect();
        let places: Vec<f32> = (0..letters.len()).map(|i| i as f32 * 10.).collect();
        morph.change(&text.to_string().into(), &letters, &places)
    }

    fn ids(morph: &Morph) -> Vec<usize> {
        morph.glyphs.iter().map(|glyph| glyph.id).collect()
    }

    #[test]
    fn shared_letters_stay_and_the_rest_come_and_go() {
        let mut morph = Morph::default();
        change(&mut morph, "Planning");
        assert!(morph.glyphs.iter().all(|glyph| glyph.enter.is_none()));
        let before = ids(&morph);
        change(&mut morph, "Planned");
        assert_eq!(ids(&morph)[..5], before[..5]);
        let orders: Vec<_> = morph.glyphs.iter().map(|glyph| glyph.enter).collect();
        assert_eq!(orders[5..], [Some(0), Some(1)]);
        // The last letter leaves first.
        let leaving: Vec<_> = morph
            .leaving
            .iter()
            .map(|gone| &*gone.glyph.letter)
            .collect();
        assert_eq!(leaving, ["g", "n", "i"]);
    }

    #[test]
    fn letters_travel_with_the_nearest_one_that_stays() {
        let mut morph = Morph::default();
        change(&mut morph, "ab");
        let slides = change(&mut morph, "xxbc");
        // "b" moved from 10 to 20, and everything else goes along.
        assert_eq!(slides.len(), 3);
        assert!(slides.values().all(|from| *from == -10.));
        assert_eq!(morph.leaving[0].shift, 10.);
    }

    #[test]
    fn empty_text_and_strangers_have_nothing_to_travel_with() {
        let mut morph = Morph::default();
        change(&mut morph, "ab");
        assert!(change(&mut morph, "").is_empty());
        assert_eq!(morph.leaving.len(), 2);
        assert!(change(&mut morph, "cd").is_empty());
        assert_eq!(morph.glyphs[1].enter, Some(1));
    }

    #[gpui::test]
    fn a_screen_reader_reads_the_text(cx: &mut TestAppContext) {
        let tree = crate::aria::testing::read(cx, || TextMorph::new("word", "Saved"));
        assert_eq!(tree, "Label =\"Saved\"\n");
    }
}
