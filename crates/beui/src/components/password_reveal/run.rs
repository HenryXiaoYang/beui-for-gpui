use crate::{
    Transform,
    prelude::*,
    text::{Shaped, paint_line},
    vector::drawing,
};
use beui_enhance::without_font_smoothing;
use std::rc::Rc;

/// The reveal walks left to right, spread so that the word lands within a third of a second.
const REVEAL_STEP: f32 = 0.035;
const REVEAL_SPAN: f32 = 0.3;
/// Hiding walks right to left and quicker, so that masking never lags.
const HIDE_STEP: f32 = 0.018;
const HIDE_SPAN: f32 = 0.14;
/// Well under critical damping, so that each letter overshoots its line once.
const LETTER: Transition = Transition::spring(520., 13., 0.6);
const DOT: Transition = Transition::spring(640., 15., 0.5);
/// A dot follows its letter by this much.
const DOT_DELAY: f32 = 0.04;
const BURST: Transition = Transition::tween(0.2, Ease::OUT);
const QUICK: Transition = Transition::tween(0.12, Ease::OUT);

/// Letters turning into dots or back, over a field whose own text is hidden meanwhile.
#[derive(Clone)]
pub struct Run {
    pub text: SharedString,
    reveal: bool,
    letters: Rc<Vec<Shaped>>,
    dot: Rc<Shaped>,
}

impl Run {
    /// `None` when there is nothing to animate, or when the letters wouldn't line up with the dots
    /// because they aren't all plain or don't fit in `room`. Those just swap.
    pub fn new(shown: &SharedString, reveal: bool, room: f32, window: &mut Window) -> Option<Self> {
        if !lines_up(shown) {
            return None;
        }
        let mut style = window.text_style();
        style.font_family = crate::font::MONO.into();
        style.font_size = px(14.).into();
        style.line_height = px(20.).into();
        let mut shape = |letter: String| text(letter).shape(&style, window);
        let letters: Vec<_> = shown.chars().map(|c| shape(c.to_string())).collect();
        let width: f32 = letters.iter().map(width).sum();
        (width <= room).then(|| Self {
            text: shown.clone(),
            reveal,
            letters: Rc::new(letters),
            dot: Rc::new(shape("•".into())),
        })
    }

    /// When letter `index` starts, in seconds.
    fn delay(&self, index: usize) -> f32 {
        let count = self.letters.len();
        if self.reveal {
            index as f32 * REVEAL_STEP.min(REVEAL_SPAN / count as f32)
        } else {
            (count - 1 - index) as f32 * HIDE_STEP.min(HIDE_SPAN / count as f32)
        }
    }

    /// `None` once it is over.
    pub fn layer(self, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        // The one that finishes last.
        let last = if self.reveal {
            self.letters.len() - 1
        } else {
            0
        };
        let mut over = false;
        let mut layer = div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(px(super::LEFT))
            .right(px(super::RIGHT))
            .flex()
            .items_center();
        let mut line = div().relative().h_5().w_full();
        let mut x: f32 = 0.;
        for index in 0..self.letters.len() {
            let width = width(&self.letters[index]);
            let (letter, dot, settled) =
                window.with_id(index, |window| self.cell(index, window, cx));
            over |= index == last && settled;
            // Elements stand on whole device pixels, but letters don't.
            let left = x.floor();
            let cell = |look: Look, dot: bool| {
                let letters = self.letters.clone();
                let bullet = self.dot.clone();
                let into = x - left;
                let glyph = drawing(move |bounds, window, cx| {
                    let shaped = if dot { &*bullet } else { &letters[index] };
                    let origin = bounds.origin + point(px(into), px(shaped.baseline));
                    let mut style = window.text_style();
                    style.color = cx.theme().foreground;
                    without_font_smoothing(|| {
                        for line in shaped.wrap(None, None) {
                            paint_line(shaped, &line, origin, &style, window);
                        }
                    });
                });
                let glyph = effect(glyph.size_full())
                    .origin(
                        (into + width / 2.) / (width + 1.),
                        if dot { 0.5 } else { 1. },
                    )
                    .transform(look.transform)
                    .opacity(look.opacity)
                    .blur(look.blur);
                (look.opacity > 0.).then(|| {
                    div()
                        .absolute()
                        .top_0()
                        .left(px(left))
                        .w(px(width + 1.))
                        .h_5()
                        .child(glyph)
                })
            };
            line = line.children(cell(letter, false)).children(cell(dot, true));
            x += width;
        }
        layer = layer.child(line);
        (!over).then(|| layer.into_any_element())
    }

    /// How a letter and its dot look now, and whether the one that stays has settled.
    fn cell(&self, index: usize, window: &mut Window, cx: &mut App) -> (Look, Look, bool) {
        let delay = self.delay(index);
        let (quick, burst) = (QUICK.delay(delay), BURST.delay(delay));
        let mut go = |id: &'static str, from, to, transition| {
            animated_from(id, from, to, transition, window, cx)
        };
        if self.reveal {
            let spring = LETTER.delay(delay);
            let shown = go("letter", 0., 1., quick);
            let y = go("y", -7., 0., spring);
            let scale = go("scale", 0.4, 1., spring);
            let blur = go("blur", 3., 0., burst);
            let letter = Look {
                transform: Transform::new().translate(0., y).scale(scale),
                opacity: shown,
                blur,
            };
            let dot = Look {
                opacity: go("dot", 1., 0., burst),
                transform: Transform::new().scale(go("dot scale", 1., 2.2, burst)),
                blur: 0.,
            };
            (letter, dot, (shown, y, scale) == (1., 0., 1.))
        } else {
            let after = delay + DOT_DELAY;
            let y = go("y", 0., 2., quick);
            let scale = go("scale", 1., 0.2, quick);
            let letter = Look {
                transform: Transform::new().translate(0., y).scale_xy(1., scale),
                opacity: go("letter", 1., 0., quick),
                blur: go("blur", 0., 2., quick),
            };
            let shown = go("dot", 0., 1., QUICK.delay(after));
            let scale = go("dot scale", 0., 1., DOT.delay(after));
            let dot = Look {
                transform: Transform::new().scale(scale),
                opacity: shown,
                blur: 0.,
            };
            (letter, dot, (shown, scale) == (1., 1.))
        }
    }
}

#[derive(Clone, Copy)]
struct Look {
    transform: Transform,
    opacity: f32,
    blur: f32,
}

fn width(shaped: &Shaped) -> f32 {
    shaped.clusters.last().map_or(0., |cluster| cluster.right)
}

/// Whether every character is as wide as a dot.
fn lines_up(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| (b' '..=b'~').contains(&byte))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_plain_text_lines_up() {
        assert!(lines_up("hunter2 ~"));
        for text in ["", "naïve", "a\tb", "日本", "👍"] {
            assert!(!lines_up(text), "{text:?}");
        }
    }
}
