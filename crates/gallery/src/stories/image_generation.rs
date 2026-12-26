use beui::{image_generation::*, interaction::focus_visible, prelude::*};
use gpui::{Image, ImageFormat, ObjectFit};
use std::{sync::Arc, time::Duration};

const ARTWORK: &str = r##"<svg viewBox="0 0 800 600" xmlns="http://www.w3.org/2000/svg" width="800" height="600"> <defs> <linearGradient id="image-sky" x1="0" y1="0" x2="1" y2="1"> <stop offset="0" stop-color="#191b33" /> <stop offset="0.48" stop-color="#60538d" /> <stop offset="1" stop-color="#e59b7b" /> </linearGradient> <linearGradient id="image-ground" x1="0" y1="0" x2="0" y2="1"> <stop offset="0" stop-color="#314946" /> <stop offset="1" stop-color="#101817" /> </linearGradient> <radialGradient id="image-glow"> <stop offset="0" stop-color="#ffe6b2" stop-opacity="0.95" /> <stop offset="1" stop-color="#efb47e" stop-opacity="0" /> </radialGradient> </defs> <rect width="800" height="600" fill="url(#image-sky)" /> <circle cx="570" cy="210" r="150" fill="url(#image-glow)" /> <circle cx="570" cy="210" r="54" fill="#ffe5ad" /> <path d="M0 395 120 314l92 54 132-143 116 126 78-66 92 88 170-61v288H0Z" fill="#283d43" opacity="0.9" /> <path d="M0 432 118 376l99 73 115-97 107 92 112-52 108 68 141-48v188H0Z" fill="url(#image-ground)" /> <path d="M0 505c116-44 190-32 280 6 103 44 212 47 330-7 68-31 126-37 190-28v124H0Z" fill="#13201f" /> <g fill="#c9d7c3" opacity="0.65"> <circle cx="108" cy="142" r="2" /> <circle cx="168" cy="102" r="1.5" /> <circle cx="248" cy="154" r="2" /> <circle cx="332" cy="84" r="1.5" /> <circle cx="414" cy="138" r="2" /> </g> </svg>"##;

fn artwork(window: &mut Window, cx: &mut App) -> gpui::Img {
    let image = window.use_keyed_state("artwork", cx, |_, _| {
        let bytes = ARTWORK.as_bytes().to_vec();
        Arc::new(Image::from_bytes(ImageFormat::Svg, bytes))
    });
    gpui::img(image.read(cx).clone())
        .size_full()
        .object_fit(ObjectFit::Cover)
}

/// The preview, and beside it one that has failed.
pub fn story(window: &mut Window, cx: &mut App) -> AnyElement {
    let retried = window.use_keyed_state("retried", cx, |_, _| false);
    let failed = *retried.read(cx);
    let failed = ImageGeneration::new("failed")
        .prompt("a prompt that is far too long to fit in the narrow column that it has")
        .resolution("")
        .aspect_ratio(1.6)
        .status(if failed {
            ImageGenerationStatus::Generating
        } else {
            ImageGenerationStatus::Error
        })
        .on_retry(move |_, cx| retried.write(cx, true))
        .child(div().size_full().bg(gpui::linear_gradient(
            90.,
            gpui::linear_color_stop(rgb(0x60538d), 0.),
            gpui::linear_color_stop(rgb(0xe59b7b), 1.),
        )));
    div()
        .flex()
        .items_start()
        .gap_6()
        .child(preview(window, cx))
        .child(div().w(px(240.)).child(failed))
        .into_any_element()
}

fn preview(window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let theme = *cx.theme();
    let runs = window.use_keyed_state("run", cx, |_, _| 0_usize);
    let run = *runs.read(cx);
    let status = window.use_keyed_state(("status", run), cx, |_, cx| {
        if motion::reduced_motion(cx) {
            return ImageGenerationStatus::Complete;
        }
        cx.spawn(async move |status, cx| {
            for (after, next) in [
                (500, ImageGenerationStatus::Generating),
                (2500, ImageGenerationStatus::Refining),
                (2200, ImageGenerationStatus::Complete),
            ] {
                let step = cx.background_executor().timer(Duration::from_millis(after));
                step.await;
                status
                    .update(cx, |status, cx| {
                        *status = next;
                        cx.notify();
                    })
                    .ok();
            }
        })
        .detach();
        ImageGenerationStatus::Queued
    });
    let pointer = pointer("replay", window, cx);
    let (background, color) = if pointer.hovered {
        (theme.muted, theme.foreground)
    } else {
        (alpha(theme.muted, 0.), theme.muted_foreground)
    };
    let background = animated("replay-background", background, Transition::CSS, window, cx);
    let color = animated("replay-color", color, Transition::CSS, window, cx);
    let focus =
        window.use_keyed_state("replay-focus", cx, |_, cx| cx.focus_handle().tab_stop(true));
    let focus = focus.read(cx).clone();
    let ringed = focus_visible("replay-ring", &focus, window, cx);
    let again = runs.clone();
    let replay = div()
        .id("replay")
        .relative()
        .mt_4()
        .flex()
        .min_h_10()
        .items_center()
        .gap_2()
        .rounded_full()
        .bg(background)
        .px_3()
        .type_sm()
        .medium()
        .text_color(color)
        .cursor_pointer()
        .track_focus(&focus)
        .when(ringed, |this| {
            this.child(box_shadow(px(20.), [ring(2., theme.ring)]))
        })
        .child(lucide::ROTATE_CCW.size_4())
        .child(text("Replay"))
        .on_click(move |_, _, cx| {
            runs.update(cx, |run, cx| {
                *run += 1;
                cx.notify();
            })
        });
    let image = ImageGeneration::new(("image", run))
        .aria_label("A quiet mountain landscape at sunset")
        .prompt("a quiet mountain landscape at sunset")
        .status(*status.read(cx))
        .on_retry(move |_, cx| again.update(cx, |run, _| *run += 1))
        .child(artwork(window, cx));
    div()
        .w(px(240.))
        .flex()
        .flex_col()
        .items_center()
        .child(image)
        .child(pointer.track(replay))
}
