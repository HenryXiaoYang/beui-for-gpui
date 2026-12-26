use crate::{
    field::Field,
    motion::SPRING_MOUSE,
    prelude::*,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{DispatchPhase, Entity, Focusable as _, MouseMoveEvent};

/// The lids snap open with a little overshoot. From rest even when interrupted, as `motion` plays
/// springs over path data. It has settled to a millionth after the second.
const LID: Transition = Transition::Spring {
    stiffness: 480.,
    damping: 17.,
    mass: 0.6,
    delay: 0.,
    cutoff: Some(1.),
};
const PUPIL: Transition = Transition::spring(600., 14., 0.5);
const PUPIL_DELAY: f32 = 0.08;
const BURST: Transition = Transition::tween(0.2, Ease::OUT);
const QUICK: Transition = Transition::tween(0.12, Ease::OUT);
const FADE: Transition = Transition::tween(0.15, Ease::OUT);
/// How far the pupil can look from the centre, in the icon's units, and how far away the pointer
/// is when it does.
const LOOK: [f32; 2] = [2.8, 1.6];
const LOOK_REACH: f32 = 160.;
/// Lashes fan down from the shut lid.
const LASHES: [&str; 3] = ["M6 15.3 4.6 17.8", "M12 16.8v2.8", "M18 15.3 19.4 17.8"];
/// The control points' heights of each lid when open. Shut, both are at `SHUT`.
const UPPER: f32 = 2.5;
const LOWER: f32 = 21.5;
const SHUT: f32 = 17.;

#[derive(Default)]
struct Gaze {
    /// Where the pupil wants to be.
    at: [f32; 2],
    /// The text and the caret when the field last had the focus.
    caret: Option<(String, usize)>,
    /// Whether the field had the focus in the last frame, and whether the eye was open.
    focused: bool,
    open: bool,
}

/// Where to look for a pointer that is `away` from the middle of the eye, in pixels.
fn toward(away: [f32; 2]) -> [f32; 2] {
    let distance = away[0].hypot(away[1]);
    if distance < 1. {
        return [0.; 2];
    }
    let reach = (distance / LOOK_REACH).min(1.);
    std::array::from_fn(|axis| away[axis] / distance * LOOK[axis] * reach)
}

/// The eye, whose lids shut over lashes.
pub fn eye(
    visible: bool,
    field: &Entity<Field>,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let still = motion::reduced_motion(cx);
    let follow = visible && !still;
    let gaze = window.use_keyed_state("gaze", cx, |_, _| Gaze::default());

    let focused = field.focus_handle(cx).is_focused(window);
    let caret = focused.then(|| {
        let field = field.read(cx);
        (field.text().to_string(), field.selection().end)
    });
    let at = gaze.update(cx, |gaze, _| {
        let opened = !std::mem::replace(&mut gaze.open, follow) && follow;
        let mut moved = !std::mem::replace(&mut gaze.focused, focused) && focused;
        if focused && gaze.caret != caret {
            gaze.caret = caret;
            moved = true;
        }
        if !follow {
            gaze.at = [0.; 2];
        } else if (opened || moved)
            && let Some((text, caret)) = &gaze.caret
        {
            // Opening, typing or moving the caret draws the eye to it, along the text on its left.
            let ratio = *caret as f32 / text.len().max(1) as f32;
            gaze.at = [-LOOK[0] + (LOOK[0] - 0.6) * ratio, 0.];
        }
        gaze.at
    });
    let x = motion::follow("look x", at[0], SPRING_MOUSE, window, cx);
    let y = motion::follow("look y", at[1], SPRING_MOUSE, window, cx);

    let open = f32::from(u8::from(visible));
    let lid = if still { Transition::NONE } else { LID };
    let lids = animated("lids", open, lid, window, cx);
    let (pop, fade) = match visible {
        _ if still => (Transition::NONE, FADE),
        true => (PUPIL.delay(PUPIL_DELAY), QUICK.delay(PUPIL_DELAY)),
        false => (QUICK, QUICK),
    };
    let size = if still { 1. } else { open };
    let pupil = animated("pupil", size, pop, window, cx);
    let pupil_shown = animated("pupil shown", open, fade, window, cx);
    let lashes: [_; 3] = std::array::from_fn(|index| {
        // One by one once the lid has shut, and all first on the way open.
        let wait = 0.1 + index as f32 * 0.04;
        let (length, draw, fade) = match visible {
            _ if still => (1., Transition::NONE, FADE),
            true => (0., QUICK, QUICK),
            false => (1., BURST.delay(wait), QUICK.delay(wait)),
        };
        window.with_id(("lash", index), |window| {
            [
                animated("length", length, draw, window, cx),
                animated("shown", 1. - open, fade, window, cx),
            ]
        })
    });

    drawing(move |bounds, window, _| {
        let color = window.text_style().color;
        let stroke = Stroke::round(2.);
        let at = Placement::fit(bounds, 24., 24.);
        for height in [UPPER, LOWER] {
            let y = SHUT + (height - SHUT) * lids;
            let lid = SvgPath::builder().move_to(1.5, 12.);
            let lid = lid.cubic_to([5., y], [19., y], [22.5, 12.]).build();
            lid.stroke(stroke, at, color, window);
        }
        if pupil > 0. {
            let middle = point(px((12. + x) * at.scale), px((12. + y) * at.scale));
            let at = Placement::at(at.origin + middle, at.scale * pupil);
            let circle = SvgPath::parse("M-3.4 0a3.4 3.4 0 1 0 6.8 0a3.4 3.4 0 1 0-6.8 0Z");
            circle.stroke(stroke, at, alpha(color, pupil_shown), window);
        }
        for (path, [length, shown]) in LASHES.into_iter().zip(lashes) {
            let stroke = stroke.trim(0., length.max(0.001));
            SvgPath::parse(path).stroke(stroke, at, alpha(color, shown), window);
        }
        if follow {
            window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
                if phase != DispatchPhase::Capture {
                    return;
                }
                let away = event.position - bounds.center();
                let at = toward([away.x, away.y].map(f32::from));
                gaze.update(cx, |gaze, cx| {
                    if gaze.at != at {
                        gaze.at = at;
                        cx.notify();
                    }
                });
            });
        }
    })
    .flex_none()
    .size(px(18.))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pupil_stays_inside_the_eye() {
        assert_eq!(toward([0.5, 0.]), [0.; 2]);
        assert_eq!(toward([80., 0.]), [1.4, 0.]);
        assert_eq!(toward([-1000., 0.]), [-2.8, 0.]);
        assert_eq!(toward([0., 1000.]), [0., 1.6]);
    }
}
