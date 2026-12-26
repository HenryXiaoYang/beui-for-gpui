//! The ring, the bar and the way the rows appear.

use super::{ContextSegment, fill_spring};
use crate::{
    Transform,
    motion::elapsed,
    prelude::*,
    vector::{Placement, Stroke, SvgPath, drawing},
};

const RING: f32 = 16.;
const STROKE: f32 = 2.;

/// On open the bar's segments spring out from nothing one after another, starting once the panel
/// has mostly grown.
const BAR_DELAY: f32 = 0.12;
const BAR_STAGGER: f32 = 0.05;

const ITEM_DELAY: f32 = 0.06;
const ITEM_STAGGER: f32 = 0.03;
const ITEM_SECONDS: f32 = 0.22;

/// Darkest first: one hue, so the meter matches any theme.
pub(super) fn shade(index: usize, primary: Hsla) -> Hsla {
    const SHADES: [f32; 4] = [1., 0.65, 0.4, 0.25];
    alpha(primary, SHADES[index.min(SHADES.len() - 1)])
}

pub(super) fn ring(progress: f32, color: Hsla) -> impl IntoElement {
    drawing(move |bounds, window, _| {
        const RADIUS: f32 = (RING - STROKE) / 2.;
        let top = [RING / 2., STROKE / 2.];
        let bottom = [RING / 2., RING - STROKE / 2.];
        let circle = SvgPath::builder()
            .move_to(top[0], top[1])
            .arc_to(RADIUS, RADIUS, false, true, bottom)
            .arc_to(RADIUS, RADIUS, false, true, top)
            .build();
        let at = Placement::at(bounds.origin, 1.);
        circle.stroke(Stroke::new(STROKE), at, alpha(color, 0.2), window);
        // A round cap draws a dot at 0.
        if progress > 0.001 {
            let arc = Stroke::round(STROKE).trim(0., progress.min(1.));
            circle.stroke(arc, at, color, window);
        }
    })
    .flex_none()
    .size(px(RING))
}

/// A percentage that takes the room of four digits, so that 9% and 100% shift nothing.
pub(super) fn percent(percent: u32) -> gpui::Div {
    div()
        .relative()
        .flex_none()
        .child(div().invisible().child(text("0000").nowrap()))
        .child(
            div()
                .cover()
                .flex()
                .justify_end()
                .child(text(format!("{percent}%")).tabular().nowrap()),
        )
}

/// Every segment is a layer from the start to where it ends, the earlier ones on top.
pub(super) fn bar(
    segments: &[ContextSegment],
    ends: &[f32],
    still: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let reduce = motion::reduced_motion(cx);
    let entered = window.use_keyed_state("bar-entered", cx, |_, _| still);
    let waits = !*entered.read(cx);
    let shown: Vec<f32> = segments
        .iter()
        .zip(ends)
        .enumerate()
        .map(|(index, (segment, &end))| {
            let spring = match (reduce, waits) {
                (true, _) => Transition::NONE,
                (false, true) => fill_spring().delay(BAR_DELAY + index as f32 * BAR_STAGGER),
                (false, false) => fill_spring(),
            };
            let from = if still { end } else { 0. };
            let id = (ElementId::from(segment.key.clone()), "bar");
            animated_from(id, from, end, spring, window, cx)
        })
        .collect();
    if waits && shown.last() == ends.last() {
        entered.update(cx, |entered, _| *entered = true);
    }
    let layers: Vec<_> = shown.iter().copied().enumerate().rev().collect();
    let layers = layers.into_iter().map(move |(index, end)| {
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .left_0()
            .w(gpui::relative(end.max(0.)))
            .bg(shade(index, theme.primary))
    });
    let gaps = shown.into_iter().map(move |end| {
        div()
            .absolute()
            .top_0()
            .bottom_0()
            .left(gpui::relative(end))
            .ml(px(-1.))
            .w(px(2.))
            .bg(theme.background)
    });
    let track = div()
        .relative()
        .w_full()
        .h_2()
        .bg(theme.muted)
        .children(layers)
        .children(gaps);
    effect(track).rounded(px(4.)).clip()
}

/// The rows appear one after another as the panel opens.
pub(super) struct Entrance {
    seconds: f32,
    index: usize,
}

impl Entrance {
    pub(super) fn new(still: bool, window: &mut Window, cx: &mut App) -> Self {
        // Long enough for any number of rows that fit a window.
        const LONGEST: f32 = 3.;
        let run_for = if still { 0. } else { LONGEST };
        let seconds = elapsed("entrance", (), Some(run_for), window, cx);
        Self {
            seconds: if still { f32::INFINITY } else { seconds },
            index: 0,
        }
    }

    pub(super) fn item(&mut self, row: gpui::Div) -> AnyElement {
        let delay = ITEM_DELAY + self.index as f32 * ITEM_STAGGER;
        self.index += 1;
        appearing(row, (self.seconds - delay) / ITEM_SECONDS)
    }

    /// A row that may join while the panel is open. It doesn't wait then.
    pub(super) fn late(&self, row: gpui::Div, window: &mut Window, cx: &mut App) -> AnyElement {
        let joined = window.use_keyed_state("joined", cx, |_, _| self.seconds);
        let joined = *joined.read(cx);
        if joined == 0. || joined.is_infinite() {
            let delay = ITEM_DELAY + self.index as f32 * ITEM_STAGGER;
            return appearing(row, (self.seconds - delay) / ITEM_SECONDS);
        }
        let seconds = elapsed("joining", (), Some(ITEM_SECONDS), window, cx);
        appearing(row, seconds / ITEM_SECONDS)
    }
}

fn appearing(row: gpui::Div, progress: f32) -> AnyElement {
    let shown = Ease::OUT.at(progress.clamp(0., 1.));
    effect(row)
        .opacity(shown)
        .blur(2. * (1. - shown))
        .transform(Transform::new().translate(0., 4. * (1. - shown)))
        .into_any_element()
}
