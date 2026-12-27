//! The open viewer, which covers the window.

use super::{
    Part, Viewer,
    parts::Round,
    state::{Slide, covers, frame, swipe},
};
use crate::{
    Transform,
    interaction::{DragPhase, draggable},
    modal::{cycle_focus, inert, step_focus, trap_focus},
    movement::exactly,
    overlay::overlay,
    prelude::*,
};
use gpui::{Bounds, Div, MouseButton, ObjectFit, Stateful, black, white};

pub(super) struct Looks {
    pub label: SharedString,
    pub header: Option<Part>,
    pub footer: Option<Part>,
    pub style: StyleRefinement,
}

const SLIDE: Transition = Transition::tween(0.28, Ease::DRAWER);
/// What replaces movement when there should be less of it.
const FADE: Transition = Transition::tween(0.1, Ease::OUT);
const SCRIM: Transition = Transition::tween(0.18, Ease::OUT);
/// What `motion` brings a dragged element back inside its bounds with.
const REBOUND: Transition = Transition::spring(200., 40., 1.);

pub(super) fn content(
    viewer: &Viewer,
    looks: Looks,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let open = viewer.value.is_some();
    let trap = trap_focus(open, window, cx);
    let ratio = viewer.image()?.ratio;
    window.with_id("content", |window| {
        let reduce = motion::reduced_motion(cx);
        let view = window.viewport_size();
        let stage = bounds_tracker("stage", window, cx);
        let bounds = stage.get(cx);
        let place = bounds.map(|stage| frame(stage, view, ratio));

        // The button that paged away from the first or last image can't keep the focus.
        let shown = viewer.image().map(|image| image.id.clone());
        let last = window.use_keyed_state("shown", cx, |_, _| shown.clone());
        if *last.read(cx) != shown {
            last.update(cx, |last, _| *last = shown);
            let panel = trap.clone();
            window.on_next_frame(move |window, cx| {
                if !panel.contains_focused(window, cx) {
                    panel.focus(window, cx);
                    step_focus(&panel, false, window, cx);
                }
            });
        }

        // Another shape than the last image's makes the frame glide to it.
        let last = window.use_keyed_state("ratio", cx, |_, _| ratio);
        if *last.read(cx) != ratio {
            last.update(cx, |last, _| *last = ratio);
            viewer.state.update(cx, |state, _| state.reframe());
        }
        // `motion` runs these from 0 to 1000, which decides when the spring has settled. A new id
        // for each trip starts it at rest.
        let trip = ("trip", viewer.state.read(cx).trip.count);
        let progress = animated_from(trip, 0., 1000., motion::SPRING_LAYOUT, window, cx) / 1000.;
        let fade = if reduce { FADE } else { SCRIM };
        let scrim = presence("scrim", open, fade, fade, window, cx);
        let gone = viewer.state.update(cx, |state, _| {
            state.advance(progress, place, !reduce);
            let gone = !open && scrim.is_none() && state.arrived();
            if gone {
                state.finish();
            }
            gone
        });
        if gone {
            return None;
        }

        let scrim = scrim.map(|scrim| {
            let viewer = viewer.clone();
            let shade = div()
                .id("scrim")
                .cover()
                .bg(alpha(black(), 0.9))
                .on_click(move |_, window, cx| viewer.close(window, cx));
            effect(shade).opacity(scrim.progress)
        });
        let row = || {
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_between()
                .gap_3()
                .occlude()
        };
        let header = match &looks.header {
            Some(header) => row().child(header(viewer, window, cx)),
            None => row().child(viewer.counter()).child(viewer.close_button()),
        };
        let footer = match &looks.footer {
            Some(footer) => row().child(footer(viewer, window, cx)),
            None => row()
                .child(viewer.previous_button())
                .child(viewer.caption(window, cx))
                .child(viewer.next_button()),
        };
        let resting = place.map(|[_, _, width, height]| [width, height]);
        let picture = bounds
            .zip(resting)
            .and_then(|(stage, resting)| picture(viewer, stage, resting, window, cx));
        let clipped = div()
            .id("stage")
            .cover()
            .child(stage.probe())
            .children(picture);
        let middle = div()
            .relative()
            .flex_1()
            .min_h_0()
            .child(effect(clipped).rounded(px(16.)).clip())
            .child(zoom_button(viewer, window, cx));

        let (keys, beside) = ((viewer.clone(), trap.clone()), viewer.clone());
        let mut panel = div()
            .id("panel")
            .track_focus(&trap)
            .flex()
            .flex_col()
            .size_full()
            .font_family(crate::font::SANS)
            .type_base()
            .text_color(white())
            .occlude()
            .role(gpui::Role::Dialog)
            .aria(|node| node.set_modal())
            .aria_label(looks.label)
            // A press beside the picture and the two rows.
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                window.prevent_default();
                beside.close(window, cx);
            })
            .when(open, |this| {
                this.on_key_down(move |event, window, cx| {
                    let (viewer, trap) = &keys;
                    cycle_focus(event, trap, window, cx);
                    if event.keystroke.modifiers.modified() {
                        return;
                    }
                    match event.keystroke.key.as_str() {
                        "left" => viewer.previous(window, cx),
                        "right" => viewer.next(window, cx),
                        _ => return,
                    }
                    cx.stop_propagation();
                })
            })
            .child(header.pb_3())
            .child(middle)
            .child(footer.pt_3());
        panel.style().refine(&looks.style);

        let inset = if view.width < px(640.) { 12. } else { 24. };
        let page = div()
            .size_full()
            .children(scrim)
            .child(div().absolute().inset(px(inset)).child(panel));
        let layer = overlay("layer", inert(page, !open));
        if !open {
            return Some(layer.into_any_element());
        }
        let viewer = viewer.clone();
        let layer = layer
            .modal()
            .on_dismiss(move |_, window, cx| viewer.close(window, cx));
        Some(layer.into_any_element())
    })
}

/// The frame where the picture is now, with the images that slide through it. `resting` is its size
/// when it has grown.
fn picture(
    viewer: &Viewer,
    stage: Bounds<Pixels>,
    resting: [f32; 2],
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    let reduce = motion::reduced_motion(cx);
    let open = viewer.value.is_some();
    let image = viewer.image()?.clone();
    let transition = if reduce { FADE } else { SLIDE };
    let keys = std::slice::from_ref(&image.id);
    let present = motion::presence_list("slides", keys, transition, transition, window, cx);
    let (at, moving, opacity, slides, zoomed) = viewer.state.update(cx, |state, _| {
        state.pan.measure(resting, stage.size);
        let side = if state.forward { 1. } else { -1. };
        let zoomed = state.zoomed && open;
        for slide in &mut state.slides {
            if slide.image.id != image.id && slide.leaves == 0. {
                slide.leaves = -side;
            }
        }
        match state
            .slides
            .iter_mut()
            .find(|slide| slide.image.id == image.id)
        {
            Some(slide) => {
                slide.image = image.clone();
                slide.zoomed = zoomed;
                slide.leaves = 0.;
            }
            None => state.slides.push(Slide {
                image: image.clone(),
                enters: side,
                leaves: 0.,
                zoomed,
            }),
        }
        state
            .slides
            .retain(|slide| present.iter().any(|item| item.key == slide.image.id));
        let slides: Vec<_> = present
            .into_iter()
            .filter_map(|item| {
                let slide = state
                    .slides
                    .iter()
                    .find(|slide| slide.image.id == item.key)?;
                Some((slide.clone(), item))
            })
            .collect();
        let moving = !state.arrived();
        Some((state.at?, moving, state.frame_opacity, slides, state.zoomed))
    })?;

    let spring = if reduce {
        Transition::NONE
    } else {
        motion::SPRING_LAYOUT
    };
    let pan = &viewer.state.read(cx).pan;
    let (target, rebounds, rests) = (pan.target, pan.rebounds, pan.rests);
    for (axis, id) in ["pan-x", "pan-y"].into_iter().enumerate() {
        let transition = match (open, rebounds[axis]) {
            (false, _) => spring,
            (true, true) => REBOUND,
            (true, false) => Transition::NONE,
        };
        // Another id leaves the rest of the spring behind.
        let id = (id, rests[axis]);
        let at = animated(id, target[axis], transition, window, cx);
        viewer
            .state
            .update(cx, |state, _| state.pan.move_to(axis, at));
    }
    let pan = viewer.state.read(cx).pan.at;

    // At rest it is as sharp as any other picture.
    let (at, mut rest) = exactly(at, window.scale_factor());
    if !moving {
        rest = Transform::new();
    }
    let [x, y, width, height] = at;
    // The frame's own pixels are smaller while it grows.
    let pan = pan.map(|by| by * width / resting[0].max(1.));
    let mut images = Vec::new();
    for (slide, item) in slides {
        let id = ElementId::Name(format!("slide-{}", slide.image.id).into());
        let present = item.presence.open;
        images.push(window.with_id(id.clone(), |window| {
            let from = if item.initial { 0. } else { slide.enters };
            let (side, opacity) = match (reduce, item.initial && present) {
                (true, true) => (0., 1.),
                (true, false) => (0., item.presence.progress),
                (false, _) => {
                    let side = animated_from("x", from, slide.leaves, SLIDE, window, cx);
                    (side, 1.)
                }
            };
            let scale = if slide.zoomed { 2. } else { 1. };
            let scale = animated("zoom", scale, spring, window, cx);
            let error = viewer.labels.load_error.clone();
            let (w, h) = (width * scale, height * scale);
            let left = x + side * width + pan[0] + (width - w) / 2.;
            let top = y + pan[1] + (height - h) / 2.;
            let ([left, top, w, h], rest) = exactly([left, top, w, h], window.scale_factor());
            let picture = gpui::img(slide.image.source)
                .size_full()
                .when(h > 0., |this| this.aspect_ratio(w / h))
                .object_fit(ObjectFit::Contain)
                .with_fallback(move || load_error(error.clone()));
            let holder = div()
                .id(id)
                .absolute()
                .left(px(left - x))
                .top(px(top - y))
                .w(px(w))
                .h(px(h))
                .role(gpui::Role::Image)
                .aria_label(slide.image.alt)
                .child(picture);
            let holder = if present && open {
                hold(viewer, holder, window, cx)
            } else {
                holder
            };
            let holder = effect(holder).origin(0., 0.).transform(rest);
            holder.opacity(opacity)
        }));
    }
    let frame = div()
        .id("frame")
        .absolute()
        .left(px(x) - stage.left())
        .top(px(y) - stage.top())
        .w(px(width))
        .h(px(height))
        .when(!zoomed, |this| this.overflow_hidden())
        // What is pressed here doesn't close the viewer.
        .on_mouse_down(MouseButton::Left, |_, window, cx| {
            window.prevent_default();
            cx.stop_propagation();
        })
        .children(images);
    let frame = effect(frame).origin(0., 0.).transform(rest);
    Some(frame.opacity(opacity).into_any_element())
}

fn load_error(message: SharedString) -> AnyElement {
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .p_4()
        .bg(rgb(0x171717))
        .text_center()
        .type_sm()
        .text_color(white())
        .child(text(message).id("error").live())
        .into_any_element()
}

/// Lets the current image be swiped, or dragged while it is zoomed.
fn hold(viewer: &Viewer, image: Stateful<Div>, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    let zoomed = viewer.state.read(cx).zoomed;
    let viewer = viewer.clone();
    let image = image.when(zoomed, |this| this.cursor(gpui::CursorStyle::OpenHand));
    draggable("drag", image, window, cx, move |event, window, cx| {
        if zoomed {
            viewer.state.update(cx, |state, cx| {
                match event.phase {
                    DragPhase::Start => state.pan.press(),
                    DragPhase::Move => state.pan.drag(event.offset),
                    DragPhase::End => state.pan.release(),
                }
                cx.notify();
            });
        } else if event.phase == DragPhase::End {
            // It has to end on the image too.
            let inside = |at| covers(at, event.position);
            let inside = viewer.state.read(cx).at.is_some_and(inside);
            if let Some(by) = swipe(event.offset).filter(|_| inside) {
                viewer.page(by, window, cx);
            }
        }
    })
}

fn zoom_button(viewer: &Viewer, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let zoomed = viewer.state.read(cx).zoomed;
    let labels = &viewer.labels;
    let (icon, label, toggled) = if zoomed {
        (lucide::MINUS, &labels.zoom_out, gpui::Toggled::True)
    } else {
        (lucide::PLUS, &labels.zoom_in, gpui::Toggled::False)
    };
    let button = Round {
        id: "zoom",
        label: label.clone(),
        background: alpha(black(), 0.6),
        disabled: false,
    };
    let (toggle, step) = (viewer.state.clone(), viewer.state.clone());
    let button = button.build(StyleRefinement::default(), window, cx, |this| {
        this.child(icon.px(18.))
            .aria_toggled(toggled)
            .aria_description(labels.pan_help.clone())
            .on_click(move |_, _, cx| {
                toggle.update(cx, |state, cx| {
                    state.toggle_zoom();
                    cx.notify();
                })
            })
            .on_key_down(move |event, _, cx| {
                let by = match event.keystroke.key.as_str() {
                    "left" => [-40., 0.],
                    "right" => [40., 0.],
                    "up" => [0., -40.],
                    "down" => [0., 40.],
                    _ => return,
                };
                if zoomed {
                    cx.stop_propagation();
                    step.update(cx, |state, cx| {
                        state.pan.step(by);
                        cx.notify();
                    });
                }
            })
    });
    // A press here is not one beside the picture.
    div()
        .absolute()
        .bottom_3()
        .right_3()
        .occlude()
        .child(button)
}
