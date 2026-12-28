//! Labels that are too long for their row.

use crate::prelude::*;

/// Between the end of a label and its beginning, which follows it.
const GAP: f32 = 24.;
/// Seconds it rests between two rounds.
const REST: f64 = 2.;
const BACK: Transition = Transition::tween(0.16, Ease::OUT);

/// How far the label has gone after `seconds`, on rounds of `distance`.
fn travelled(seconds: f64, distance: f32) -> f32 {
    let round = (f64::from(distance) / 34.).max(2.4);
    distance * (seconds % (round + REST) / round).min(1.) as f32
}

/// `label` on one line. While it is `active` one that is too long runs past.
pub(super) fn marquee(
    label: SharedString,
    active: bool,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    window.with_id("label", |window| {
        let room = bounds_tracker("room", window, cx);
        let bounds = bounds_tracker("text", window, cx);
        let width = |of: Option<gpui::Bounds<Pixels>>| of.map_or(0., |of| of.size.width.into());
        let (room_width, text_width): (f32, f32) = (width(room.get(cx)), width(bounds.get(cx)));
        // Half a pixel can be lost to rounding.
        let too_long = room_width > 0. && text_width > room_width + 0.5;
        let distance = text_width + GAP;
        let running = active && too_long && !motion::reduced_motion(cx);
        let run_for = if running { None } else { Some(0.) };
        let seconds = motion::elapsed_exact("run", running, run_for, window, cx);
        let (x, transition) = if running {
            (-travelled(seconds, distance), Transition::NONE)
        } else {
            (0., BACK)
        };
        let x = animated("x", x, transition, window, cx);
        let words = || div().flex_none().child(text(label.clone()).nowrap());
        div()
            .relative()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .child(room.probe())
            .child(
                div()
                    .relative()
                    .left(px(x))
                    .flex()
                    .gap(px(GAP))
                    .child(words().relative().child(bounds.probe()))
                    .when(running, |this| this.child(words())),
            )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_runs_past_and_rests() {
        // 340px take ten seconds, and short ways at least 2.4.
        assert_eq!(travelled(5., 340.), 170.);
        assert_eq!(travelled(11., 340.), 340.);
        assert_eq!(travelled(12., 340.), 0.);
        assert_eq!(travelled(1.2, 34.), 17.);
    }
}
