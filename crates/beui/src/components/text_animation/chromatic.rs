use super::VISIBLE;
use crate::{Transform, aria::spoken, interaction::in_view, prelude::*, shared::shimmer::Gradient};
use gpui::Task;
use std::time::Duration;

const PALETTE: [u32; 5] = [0x60a5fa, 0x22d3ee, 0xf472b6, 0xfb7185, 0xfbbf24];
/// Half as wide as the band of colors, as a fraction of the word.
const TRAIL: f32 = 0.14;

/// A sentence that stays while its last word changes, each one painted in by a band of colors that
/// passes over it. With reduced motion only the first word shows.
///
/// ```
/// # use beui::text_animation::ChromaticTextReveal;
/// ChromaticTextReveal::new("tagline", "Motion that feels", ["natural.", "alive."]);
/// ```
#[derive(IntoElement)]
pub struct ChromaticTextReveal {
    id: ElementId,
    prefix: SharedString,
    words: Vec<SharedString>,
    colors: Vec<Hsla>,
    foreground: Option<Hsla>,
    duration: f32,
    delay: f32,
    pause: f32,
    repeat: bool,
    start_on_view: bool,
    once: bool,
    in_view_margin: f32,
    tracking: f32,
    style: StyleRefinement,
}

impl ChromaticTextReveal {
    /// `prefix` is the part that stays, and the `words` take turns behind it. Without words only
    /// the prefix shows. `id` is unique among its siblings.
    pub fn new<W: Into<SharedString>>(
        id: impl Into<ElementId>,
        prefix: impl Into<SharedString>,
        words: impl IntoIterator<Item = W>,
    ) -> Self {
        Self {
            id: id.into(),
            prefix: prefix.into(),
            words: words.into_iter().map(Into::into).collect(),
            colors: Vec::new(),
            foreground: None,
            duration: 1.2,
            delay: 0.,
            pause: 0.8,
            repeat: true,
            start_on_view: true,
            once: true,
            in_view_margin: 0.,
            tracking: 0.,
            style: StyleRefinement::default(),
        }
    }

    /// The colors of the band that paints a word in, from left to right. Blue, cyan, pink, rose and
    /// amber by default, and when there are none.
    pub fn colors<C: Into<Hsla>>(mut self, colors: impl IntoIterator<Item = C>) -> Self {
        self.colors = colors.into_iter().map(Into::into).collect();
        self
    }

    /// The color a word keeps. The theme's foreground by default.
    pub fn foreground_color(mut self, color: impl Into<Hsla>) -> Self {
        self.foreground = Some(color.into());
        self
    }

    /// How long the band takes to pass over a word: 1.2 seconds by default.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration.as_secs_f32();
        self
    }

    /// How long a word waits for its band. Not at all by default.
    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay.as_secs_f32();
        self
    }

    /// How long a finished word stays: 0.8 seconds by default.
    pub fn pause_duration(mut self, pause_duration: Duration) -> Self {
        self.pause = pause_duration.as_secs_f32();
        self
    }

    /// Whether the first word follows the last. On by default.
    pub fn repeat(mut self, repeat: bool) -> Self {
        self.repeat = repeat;
        self
    }

    /// Whether to wait until the text is visible. On by default.
    pub fn start_on_view(mut self, wait: bool) -> Self {
        self.start_on_view = wait;
        self
    }

    /// Whether text that has been visible goes on when it no longer is. On by default.
    pub fn once(mut self, once: bool) -> Self {
        self.once = once;
        self
    }

    /// Counts the text as visible this many pixels before it scrolls in, or after it if negative.
    pub fn in_view_margin(mut self, pixels: impl Into<Pixels>) -> Self {
        self.in_view_margin = f32::from(pixels.into());
        self
    }

    /// Space between letters in em, 0 by default: CSS `letter-spacing`.
    pub fn tracking(mut self, em: f32) -> Self {
        self.tracking = em;
        self
    }
}

impl Styled for ChromaticTextReveal {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Which word shows, and the wait for the next.
#[derive(Default)]
struct Turn {
    /// Counts every word shown, so that each one starts afresh.
    count: usize,
    next: Option<Task<()>>,
}

/// The gradient that paints a word, `sweep` of the way along it.
fn gradient(sweep: f32, colors: &[Hsla], foreground: Hsla) -> Gradient {
    let last = colors.len().saturating_sub(1).max(1) as f32;
    let band = colors.iter().enumerate().map(|(nth, color)| {
        let offset = match colors {
            [_] => 0.,
            _ => (nth as f32 / last * 2. - 1.) * TRAIL,
        };
        (*color, sweep + offset)
    });
    Gradient {
        degrees: 90.,
        stops: [(foreground, 0.), (foreground, sweep - TRAIL)]
            .into_iter()
            .chain(band)
            .chain([
                (gpui::transparent_black(), sweep + TRAIL),
                (gpui::transparent_black(), 1.),
            ])
            .collect(),
        tile: 1.,
        shift: 0.,
    }
}

impl RenderOnce for ChromaticTextReveal {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let foreground = self.foreground.unwrap_or(cx.theme().foreground);
        let colors = if self.colors.is_empty() {
            PALETTE.map(|color| rgb(color).into()).to_vec()
        } else {
            self.colors
        };
        let tracking = self.tracking;
        let setting = move |word: SharedString| text(word).tracking(tracking).nowrap();
        let mut root = div().id(self.id.clone()).relative().flex().items_baseline();
        root.style().refine(&self.style);
        let Some(count) = Some(self.words.len()).filter(|count| *count > 0) else {
            return spoken(root, self.prefix.clone()).child(setting(self.prefix));
        };

        window.with_id(self.id, |window| {
            let still = motion::reduced_motion(cx);
            let view = in_view("in-view", VISIBLE, window, cx)
                .once(self.once)
                .margin(self.in_view_margin);
            let reveals = !self.start_on_view || view.seen(cx) || still;
            let turn = window.use_keyed_state("turn", cx, |_, _| Turn::default());
            let serial = turn.read(cx).count;
            let index = serial % count;
            let word = self.words[index].clone();

            let (sweep, [opacity, y, blur], arrived) = if still {
                (1. + TRAIL, [1., 0., 0.], true)
            } else {
                window.with_id((word.clone(), serial), |window| {
                    let to = if reveals { 1. + TRAIL } else { -TRAIL };
                    let run = Transition::tween(self.duration, Ease::IN_OUT).delay(self.delay);
                    let sweep = animated_from("sweep", -TRAIL, to, run, window, cx);
                    let fade = Transition::tween(0.28, Ease::OUT);
                    let opacity = animated_from("opacity", 0.56, 1., fade, window, cx);
                    let settle = Transition::tween(0.36, Ease::OUT);
                    let [y, blur] = animated_from("settle", [5., 6.], [0., 0.], settle, window, cx);
                    let arrived = sweep == to && blur == 0. && opacity == 1.;
                    (sweep, [opacity, y, blur], arrived)
                })
            };
            let goes_on =
                arrived && !still && reveals && count > 1 && (self.repeat || index + 1 < count);
            turn.update(cx, |turn, cx| {
                if !goes_on {
                    turn.next = None;
                } else if turn.next.is_none() {
                    // Whole milliseconds, as in browsers: 0.8 as an `f32` is a little more, and a
                    // frame would be lost with every word.
                    let pause = Duration::from_millis((self.pause * 1000.) as u64);
                    turn.next = Some(cx.spawn(async move |turn, cx| {
                        cx.background_executor().timer(pause).await;
                        turn.update(cx, |turn, cx| {
                            turn.count += 1;
                            turn.next = None;
                            cx.notify();
                        })
                        .ok();
                    }));
                }
            });

            // All words hold the width open, so that it never changes.
            let mut sizing = div().flex().flex_col().items_start().invisible();
            for (nth, word) in self.words.iter().enumerate() {
                let line = div().child(setting(word.clone()));
                sizing = sizing.child(if nth == 0 { line } else { line.h_0() });
            }
            let shown = word.clone();
            let painted =
                gradient(sweep, &colors, foreground).clip_to(move || setting(shown.clone()));
            spoken(root, format!("{} {word}", self.prefix))
                .child(view.probe())
                .child(
                    div()
                        .flex_none()
                        .child(setting(format!("{}\u{a0}", self.prefix).into())),
                )
                .child(
                    div().relative().flex_none().child(sizing).child(
                        div().absolute().left_0().top_0().child(
                            effect(painted)
                                .transform(Transform::new().translate(0., y))
                                .opacity(opacity)
                                .blur(blur),
                        ),
                    ),
                )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_band_is_centred_on_the_sweep() {
        let at = |colors: &[u32]| -> Vec<f32> {
            let colors: Vec<Hsla> = colors.iter().map(|color| rgb(*color).into()).collect();
            let stops = gradient(0.5, &colors, gpui::black()).stops;
            stops[2..stops.len() - 2]
                .iter()
                .map(|(_, at)| (at * 100.).round())
                .collect()
        };
        assert_eq!(at(&PALETTE), [36., 43., 50., 57., 64.]);
        assert_eq!(at(&PALETTE[..1]), [50.]);
    }
}
