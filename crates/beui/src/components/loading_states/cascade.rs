//! Phrases that take turns letter by letter.

use crate::{
    in_sight::in_sight,
    motion::{Present, SPRING_SWAP, presence_list},
    prelude::*,
    shared::shimmer::Shimmer,
    text::{Shaped, paint_line},
    vector::drawing,
};
use beui_enhance::without_font_smoothing;
use std::rc::Rc;
use unicode_segmentation::UnicodeSegmentation as _;

/// Seconds between two letters.
const STAGGER: f32 = 0.025;
const EXIT: f32 = 0.14;

/// Letters without kerning, as inline blocks are.
struct Letters {
    shaped: Vec<(Shaped, f32)>,
    width: f32,
    line: f32,
}

impl Letters {
    fn new(phrase: &str, window: &mut Window) -> Rc<Self> {
        let style = window.text_style();
        let mut width = 0.;
        let mut shaped = Vec::new();
        let mut line = 0.;
        for letter in phrase.graphemes(true) {
            let letter = text(letter.to_owned()).shape(&style, window);
            let advance = letter.clusters.last().map_or(0., |cluster| cluster.right);
            line = letter.line_height;
            shaped.push((letter, width));
            // Chromium's boxes are whole 1/64 pixels.
            width += (advance * 64.).ceil() / 64.;
        }
        Rc::new(Self {
            shaped,
            width,
            line,
        })
    }

    /// Draws each letter with an opacity, and moved down by a part of its height.
    fn draw(self: &Rc<Self>, looks: Vec<[f32; 2]>) -> impl IntoElement + use<> {
        let this = self.clone();
        drawing(move |bounds, window, _| {
            let mut style = window.text_style();
            let color = style.color;
            without_font_smoothing(|| {
                for ((shaped, x), [opacity, y]) in this.shaped.iter().zip(looks) {
                    let y = shaped.baseline + y * this.line;
                    style.color = alpha(color, opacity.clamp(0., 1.));
                    for line in shaped.wrap(None, None) {
                        let origin = bounds.origin + point(px(*x), px(y));
                        paint_line(shaped, &line, origin, &style, window);
                    }
                }
            });
        })
        .cover()
    }
}

/// `phrase`, and those that are leaving for it. Each goes in a box of its own size.
pub(super) fn cascade(
    phrase: &SharedString,
    duration: f32,
    window: &mut Window,
    cx: &mut App,
) -> Vec<AnyElement> {
    // As long as the last letter of the longest phrase that is there takes to leave.
    let exit = |letters: usize| EXIT + letters as f32 * STAGGER * 0.45;
    let longest = window.use_keyed_state("longest", cx, |_, _| 0);
    let longest = longest.update(cx, |longest, _| {
        *longest = phrase.graphemes(true).count().max(*longest);
        *longest
    });
    let gone = Transition::tween(exit(longest), Ease::LINEAR);
    let phrases = presence_list(
        "phrases",
        std::slice::from_ref(phrase),
        gone,
        gone,
        window,
        cx,
    );
    let draw = |Present {
                    key,
                    presence,
                    initial,
                }: Present<SharedString>| {
        window.with_id(key.clone(), |window| {
            let letters = Letters::new(&key, window);
            let count = letters.shaped.len();
            let looks = (0..count).map(|nth| {
                let delay = nth as f32 * STAGGER;
                let from = if initial { [1., 0.] } else { [0., 1.] };
                let (to, transition) = if presence.open {
                    ([1., 0.], SPRING_SWAP.delay(delay))
                } else {
                    let exit = Transition::tween(EXIT, Ease::OUT);
                    ([0., -1.], exit.delay(delay * 0.45))
                };
                animated_from(("letter", nth), from, to, transition, window, cx)
            });
            let looks = looks.collect();
            // The letters land plain. One highlight sweeps over all of them, and fades in as the
            // last one settles.
            let (to, transition) = if presence.open {
                let settled = key.encode_utf16().count() as f32 * STAGGER + 0.2;
                (1., Transition::tween(0.3, Ease::OUT).delay(settled))
            } else {
                (0., Transition::tween(0.1, Ease::OUT))
            };
            let from = if initial { 1. } else { 0. };
            let lit = animated_from("lit", from, to, transition, window, cx);
            let elapsed = motion::elapsed_exact("sweep", (), Some(0.), window, cx);
            let gradient = Shimmer::Highlight.gradient(Some((elapsed, duration)), cx);
            let shape = div()
                .size_full()
                .text_color(gpui::black())
                .child(letters.draw(vec![[1., 0.]; count]));
            let highlight = effect(div().cover().child(gradient.element().cover()))
                .mask(shape)
                .opacity(lit);
            let line = div()
                .relative()
                .w(px(letters.width))
                .h(px(letters.line))
                .child(letters.draw(looks))
                .child(highlight);
            in_sight(true, line).into_any_element()
        })
    };
    phrases.into_iter().map(draw).collect()
}
