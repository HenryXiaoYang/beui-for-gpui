use super::{corner_radii, focus_handle, focus_ring};
use crate::{
    interaction::{DragPhase, draggable},
    motion::{SPRING_LAYOUT, SPRING_PRESS},
    prelude::*,
    vector::{Placement, Stroke, SvgPath, drawing},
};
use gpui::{CursorStyle, Entity, FocusHandle, Role};
use std::{rc::Rc, time::Duration};

type OnComplete = Rc<dyn Fn(&mut Window, &mut App)>;

/// A thumb to slide to the end of its track. Released before that it goes back. Space and Enter
/// slide it too.
///
/// ```
/// # use beui::{expanding_arrow_button::SlideActionButton, prelude::*};
/// SlideActionButton::new("pay")
///     .label("Slide to pay")
///     .complete_label("Paid")
///     .on_complete(|_, _| println!("paid"));
/// ```
#[derive(IntoElement)]
pub struct SlideActionButton {
    id: ElementId,
    aria_label: Option<SharedString>,
    complete_label: SharedString,
    threshold: f32,
    reset_delay: Duration,
    focus: Option<FocusHandle>,
    children: Vec<AnyElement>,
    on_complete: Option<OnComplete>,
    style: StyleRefinement,
}

impl SlideActionButton {
    /// `id` is unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            aria_label: None,
            complete_label: "Complete".into(),
            threshold: 0.82,
            reset_delay: Duration::from_millis(1200),
            focus: None,
            children: Vec::new(),
            on_complete: None,
            style: StyleRefinement::default(),
        }
    }

    /// Adds a text child, and names the thumb for assistive technology.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        let label = label.into();
        self.aria_label.get_or_insert_with(|| label.clone());
        self.child(text(label).nowrap())
    }

    /// Names the thumb for screen readers, "Slide action" by default if there is no
    /// [`label`](Self::label).
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// Text shown once the thumb has been slid to the end, "Complete" by default.
    pub fn complete_label(mut self, label: impl Into<SharedString>) -> Self {
        self.complete_label = label.into();
        self
    }

    /// How much of the track the thumb has to pass, from 0 to 1. 0.82 by default.
    pub fn threshold(mut self, threshold: f32) -> Self {
        self.threshold = threshold;
        self
    }

    /// How long it stays completed. 1.2 seconds by default.
    pub fn reset_delay(mut self, delay: Duration) -> Self {
        self.reset_delay = delay;
        self
    }

    /// Uses this handle for the thumb instead of one of its own, to focus it from code.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// Called when the thumb is let go past the threshold, or on Space or Enter.
    pub fn on_complete(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_complete = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for SlideActionButton {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// Styles the track.
impl Styled for SlideActionButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

const THUMB: f32 = 56.;
const PADDING: f32 = 4.;
/// How far the pointer goes before it drags.
const SLACK: f32 = 3.;

#[derive(Default)]
struct Slide {
    /// Where the thumb is, and where it is going unless it is held.
    x: f32,
    to: f32,
    held: bool,
    /// Where the thumb was as the drag began.
    origin: Option<f32>,
    /// When a drag ended. `motion` acts on it in the next frame.
    released: Option<f64>,
    completed: bool,
}

impl Slide {
    /// Lets go of a thumb that was released in an earlier frame. Returns whether it got past
    /// `goal`; otherwise it goes back.
    fn let_go(&mut self, goal: f32, now: f64) -> bool {
        if self.released.is_none_or(|at| now <= at) {
            return false;
        }
        self.released = None;
        self.held = false;
        std::mem::take(&mut self.to) >= goal
    }
}

/// The arrow turning into a check mark, as points in a 24 unit box.
fn arrow(progress: f32) -> [[f32; 2]; 3] {
    const STEPS: [[f32; 6]; 3] = [
        [8., 5., 15., 12., 8., 19.],
        [7., 8., 12., 14., 17., 10.],
        [5., 12., 10., 17., 19., 7.],
    ];
    let [ax, ay, bx, by, cx, cy] = motion::keyframes(&STEPS, &[], Ease::LINEAR, progress);
    [[ax, ay], [bx, by], [cx, cy]]
}

/// The label has gone before the thumb is two thirds of the way.
fn label_opacity(progress: f32) -> f32 {
    motion::keyframes(
        &[1., 0.75, 0., 0.],
        &[0., 0.35, 0.65, 1.],
        Ease::LINEAR,
        progress,
    )
}

fn complete(
    state: &Entity<Slide>,
    end: f32,
    delay: Duration,
    on_complete: Option<&OnComplete>,
    window: &mut Window,
    cx: &mut App,
) {
    let done = state.update(cx, |slide, cx| {
        if slide.completed || end <= 0. {
            return false;
        }
        slide.completed = true;
        slide.to = end;
        cx.notify();
        cx.spawn(async move |slide, cx| {
            cx.background_executor().timer(delay).await;
            slide
                .update(cx, |slide, cx| {
                    slide.completed = false;
                    slide.to = 0.;
                    cx.notify();
                })
                .ok();
        })
        .detach();
        true
    });
    if let Some(on_complete) = on_complete.filter(|_| done) {
        on_complete(window, cx);
    }
}

impl RenderOnce for SlideActionButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let Self {
            id,
            aria_label,
            complete_label,
            threshold,
            reset_delay,
            focus,
            children,
            on_complete,
            style,
        } = self;
        window.with_id(id.clone(), |window| {
            let reduced = motion::reduced_motion(cx);
            let pointer = pointer("pointer", window, cx);
            let bounds = bounds_tracker("bounds", window, cx);
            let focus = focus_handle(focus, window, cx);
            let ringed = crate::interaction::focus_visible("focus-visible", &focus, window, cx);
            let state = window.use_keyed_state("slide", cx, |_, _| Slide::default());

            let width = bounds.get(cx).map_or(0., |b| b.size.width.into());
            let end = (width - THUMB - 2. * PADDING).max(0.);
            let now = motion::now(cx);
            let (reached, to, held, waiting, completed) = state.update(cx, |slide, _| {
                let reached = slide.let_go(end * threshold, now);
                let to = if reached { end } else { slide.to };
                (
                    reached,
                    to,
                    slide.held,
                    slide.released.is_some(),
                    slide.completed,
                )
            });
            if reached {
                let (state, on_complete) = (state.clone(), on_complete.clone());
                window.defer(cx, move |window, cx| {
                    complete(&state, end, reset_delay, on_complete.as_ref(), window, cx);
                });
            }
            if waiting {
                window.request_animation_frame();
            }
            let spring = if held || reduced {
                Transition::NONE
            } else {
                SPRING_LAYOUT
            };
            let x = animated("x", to, spring, window, cx);
            state.update(cx, |slide, _| slide.x = x);
            let progress = (x / end.max(1.)).clamp(0., 1.);

            let fade = Transition::tween(if reduced { 0. } else { 0.15 }, Ease::OUT);
            let done = if completed { 1. } else { 0. };
            let done = animated("done", done, fade, window, cx);
            let pressed = pointer.pressed && !completed && !reduced;
            let scale = if pressed { 0.94 } else { 1. };
            let scale = animated("scale", scale, SPRING_PRESS, window, cx);

            let (surface, ink, cursor) = if completed {
                (theme.background, theme.foreground, CursorStyle::Arrow)
            } else if pointer.pressed {
                (
                    theme.primary,
                    theme.primary_foreground,
                    CursorStyle::ClosedHand,
                )
            } else {
                (
                    theme.primary,
                    theme.primary_foreground,
                    CursorStyle::OpenHand,
                )
            };
            let icon = drawing(move |bounds, window, _| {
                let [a, b, c] = arrow(progress);
                let path = SvgPath::builder()
                    .move_to(a[0], a[1])
                    .line_to(b[0], b[1])
                    .line_to(c[0], c[1])
                    .build();
                path.stroke(
                    Stroke::round(2.),
                    Placement::fit(bounds, 24., 24.),
                    ink,
                    window,
                );
            })
            .size_5();
            let faint = gpui::black().opacity(0.1);
            let shadows = [
                shadow(0., 1., 3., 0., faint),
                shadow(0., 1., 2., -1., faint),
            ];
            let rings = ringed.then(|| focus_ring(cx)).into_iter().flatten();
            let thumb = div()
                .id("thumb")
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .size(px(THUMB))
                .cursor(cursor)
                .track_focus(&focus.tab_stop(true))
                .role(Role::Button)
                .aria_label(aria_label.unwrap_or_else(|| "Slide action".into()))
                .child(box_shadow(px(18.), rings.chain(shadows)))
                // Closes the seam between the ring and the surface, which are the same color once
                // it is completed.
                .when(ringed, |this| {
                    let plate = div().absolute().inset(px(-1.)).rounded(px(19.));
                    this.child(plate.bg(theme.background))
                })
                .child(div().cover().rounded(px(18.)).bg(surface))
                .child(icon);
            let (pressing, call) = (state.clone(), on_complete.clone());
            let thumb = pointer.track(thumb).on_key_down(move |event, window, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                    cx.stop_propagation();
                    complete(&pressing, end, reset_delay, call.as_ref(), window, cx);
                }
            });
            let thumb = draggable("drag", thumb, window, cx, move |event, _, cx| {
                let now = motion::now(cx);
                state.update(cx, |slide, cx| {
                    if slide.completed {
                        return;
                    }
                    cx.notify();
                    match event.phase {
                        DragPhase::Start => {
                            // Caught where it is, also on its way back. `motion` means to do the
                            // same, but in Chrome the thumb slips from under the pointer.
                            slide.held = true;
                            slide.released = None;
                            slide.to = slide.x;
                        }
                        DragPhase::Move => {
                            let [dx, dy] = [event.offset.x, event.offset.y].map(f32::from);
                            if slide.origin.is_none() && dx.hypot(dy) >= SLACK {
                                slide.origin = Some(slide.x);
                            }
                            if let Some(origin) = slide.origin {
                                slide.to = (origin + dx).clamp(0., end);
                            }
                        }
                        DragPhase::End => {
                            if slide.origin.take().is_some() {
                                slide.released = Some(now);
                            } else {
                                slide.held = false;
                                slide.to = 0.;
                            }
                        }
                    }
                });
            });

            let centered = || {
                div()
                    .cover()
                    .flex()
                    .items_center()
                    .justify_center()
                    .type_sm()
                    .medium()
            };
            let mut track = div()
                .id(id)
                .relative()
                .flex_none()
                .h_16()
                .w_72()
                .rounded(px(22.))
                .bg(theme.muted)
                .p_1();
            track.style().refine(&style);
            let radii = corner_radii(&style, px(22.), window);
            track
                .child(box_shadow(radii, [ring(1., alpha(theme.primary, 0.1))]))
                .child(bounds.probe())
                .when(progress > 0., |this| {
                    let fill = div().h_full().w(gpui::relative(progress)).bg(theme.primary);
                    let fill = div().size_full().child(fill);
                    this.child(div().cover().child(effect(fill).rounded(radii).clip()))
                })
                .child(
                    effect(
                        centered()
                            .pl_10()
                            .text_color(theme.foreground)
                            .children(children),
                    )
                    .opacity(label_opacity(progress)),
                )
                .when(completed, |this| {
                    this.child(
                        effect(
                            centered()
                                .text_color(theme.primary_foreground)
                                .child(text(complete_label).nowrap()),
                        )
                        .opacity(done),
                    )
                })
                .child(
                    div()
                        .relative()
                        .left(px(x))
                        .size(px(THUMB))
                        .child(effect(thumb).transform(crate::Transform::new().scale(scale))),
                )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_released_thumb_is_let_go_a_frame_later() {
        let mut slide = Slide {
            to: 90.,
            held: true,
            released: Some(1.),
            ..Slide::default()
        };
        assert!(!slide.let_go(80., 1.) && slide.held);
        assert!(slide.let_go(80., 1.016) && !slide.held);
        slide.released = Some(2.);
        slide.to = 40.;
        assert!(!slide.let_go(80., 2.016) && slide.to == 0.);
    }

    #[test]
    fn the_arrow_becomes_a_check_and_the_label_goes() {
        assert_eq!(arrow(0.), [[8., 5.], [15., 12.], [8., 19.]]);
        assert_eq!(arrow(0.5), [[7., 8.], [12., 14.], [17., 10.]]);
        assert_eq!(arrow(1.), [[5., 12.], [10., 17.], [19., 7.]]);
        assert_eq!(label_opacity(0.35), 0.75);
        assert_eq!(label_opacity(0.8), 0.);
    }
}
