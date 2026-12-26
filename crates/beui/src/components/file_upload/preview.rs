//! The image of an attachment, which grows out of its row into a dialog and back.

use super::{
    attachments::{AttachmentUploadItem, ITEM, List},
    files::fill,
    parts::{Press, RoundButton, focus_handle},
    rows::{between, edges},
};
use crate::{
    Filter, Transform,
    interaction::focus_visible,
    modal::{cycle_focus, inert, trap_focus},
    motion::Animatable as _,
    overlay::{Dismiss, Side, overlay},
    prelude::*,
    tooltip::Tooltip,
};
use gpui::{
    Bounds, CursorStyle, Entity, ImageSource, ImgResourceLoader, ObjectFit, Resource, Role, Size,
};

/// The one picture that is, or was last, in the dialog. Boxes are `x, y, width, height` in the
/// window.
#[derive(Default)]
pub(super) struct Shared {
    item: Option<AttachmentUploadItem>,
    open: bool,
    trip: usize,
    from: [f32; 4],
    at: [f32; 4],
    /// How far the trip is.
    progress: f32,
    /// Its place in the row, and in the dialog.
    small: Option<[f32; 4]>,
    full: Option<[f32; 4]>,
}

impl Shared {
    pub fn show(&mut self, item: AttachmentUploadItem, from: Option<Bounds<Pixels>>) {
        self.small = from.map(edges);
        self.at = self.small.unwrap_or_default();
        self.item = Some(item);
        self.open = true;
        self.set_off();
    }

    /// Closes the dialog. Without its row the picture just fades.
    pub fn close(&mut self) {
        if self.open {
            self.open = false;
            self.set_off();
        }
    }

    pub fn shows(&self, id: &SharedString) -> bool {
        self.open && self.item.as_ref().is_some_and(|item| item.id == *id)
    }

    fn set_off(&mut self) {
        self.trip += 1;
        self.from = self.at;
        self.progress = 0.;
    }

    /// Before the rows are drawn.
    pub fn advance(this: &Entity<Self>, window: &mut Window, cx: &mut App) {
        let (trip, view) = (this.read(cx).trip, window.viewport_size());
        let source = this.read(cx).item.as_ref().and_then(image);
        let natural = source.and_then(|source| natural(&source, window, cx));
        let still = trip == 0 || motion::reduced_motion(cx);
        let progress = if still {
            1.
        } else {
            // `motion` runs these from 0 to 1000, which decides when a spring has settled.
            let spring = motion::SPRING_LAYOUT;
            animated_from(("trip", trip), 0., 1000., spring, window, cx) / 1000.
        };
        this.update(cx, |this, _| {
            this.progress = progress;
            this.full = natural.map(|natural| fit(natural, view));
            let to = if this.open { this.full } else { this.small };
            if let Some(to) = to {
                this.at = this.from.between(&to, progress);
            }
        });
    }

    /// Where the picture of `id` is on its way back, and how much of it shows.
    fn returning(&self, id: &SharedString) -> Option<([f32; 4], f32)> {
        self.item.as_ref().filter(|item| item.id == *id)?;
        if self.open {
            return Some((self.at, fade_out(self.progress)));
        }
        (self.progress != 1.).then(|| (self.at, fade_in(self.progress)))
    }
}

/// `motion`'s crossfade of two elements with one `layoutId`.
fn fade_in(progress: f32) -> f32 {
    let t = (progress / 0.5).clamp(0., 1.);
    (1. - (t - 1.) * (t - 1.)).sqrt()
}

fn fade_out(progress: f32) -> f32 {
    1. - ((progress - 0.5) / 0.45).clamp(0., 1.)
}

/// The middle of the window, as large as the picture is but no more than nine tenths of it.
fn fit(natural: Size<f32>, view: Size<Pixels>) -> [f32; 4] {
    let (width, height) = (f32::from(view.width), f32::from(view.height));
    let scale = (width * 0.9 / natural.width)
        .min(height * 0.9 / natural.height)
        .min(1.);
    let (w, h) = (natural.width * scale, natural.height * scale);
    [(width - w) / 2., (height - h) / 2., w, h]
}

pub(super) fn image(item: &AttachmentUploadItem) -> Option<ImageSource> {
    let of_link = || item.href.clone().map(ImageSource::from);
    item.preview.clone().or_else(of_link)
}

/// The size of a picture, once it has loaded.
fn natural(source: &ImageSource, window: &mut Window, cx: &mut App) -> Option<Size<f32>> {
    let picture = match source {
        ImageSource::Resource(resource) => {
            window.use_asset::<ImgResourceLoader>(resource, cx)?.ok()?
        }
        ImageSource::Render(picture) => picture.clone(),
        ImageSource::Image(image) => image.clone().use_render_image(window, cx)?,
        ImageSource::Custom(load) => load(window, cx)?.ok()?,
    };
    // GPUI draws these twice as large, for sharpness.
    let vector = match source {
        ImageSource::Resource(Resource::Uri(uri)) => uri.ends_with(".svg"),
        ImageSource::Resource(Resource::Path(path)) => path.extension().is_some_and(|e| e == "svg"),
        _ => false,
    };
    let scale = if vector { 0.5 } else { 1. };
    let size = (picture.frame_count() > 0).then(|| picture.size(0))?;
    let size = size.map(|edge| i32::from(edge) as f32 * scale);
    (size.width > 0. && size.height > 0.).then_some(size)
}

/// The picture in a row, which opens the dialog.
pub(super) fn thumbnail(
    item: &AttachmentUploadItem,
    list: &Entity<List>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = *cx.theme();
    let Some(source) = image(item) else {
        return div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size_8()
            .rounded(px(8.))
            .bg(theme.muted)
            .text_color(theme.muted_foreground)
            .child(lucide::FILE_IMAGE.size_4())
            .into_any_element();
    };
    let labels = list.read(cx).labels();
    let shared = list.read(cx).shared();
    window.with_id("thumbnail", |window| {
        let pointer = pointer("pointer", window, cx);
        let bounds = bounds_tracker("bounds", window, cx);
        let focus = focus_handle(true, window, cx);
        let ringed = focus_visible("ring", &focus, window, cx);
        let held = pointer.pressed && !motion::reduced_motion(cx);
        let scale = if held { 0.94 } else { 1. };
        let scale = animated("scale", scale, motion::SPRING_PRESS, window, cx);

        let away = (!motion::reduced_motion(cx))
            .then(|| shared.read(cx).returning(&item.id))
            .flatten()
            .zip(bounds.get(cx));
        let picture = |source: ImageSource| gpui::img(source).object_fit(ObjectFit::Cover);
        let radius = px(10.);
        let shown = match away {
            None => picture(source.clone())
                .size_full()
                .rounded(radius)
                .into_any_element(),
            Some(((at, opacity), bounds)) => {
                let moving = effect(picture(source.clone()).size_full())
                    .transform(between(edges(bounds), at).transform())
                    .opacity(opacity);
                effect(div().size_full().child(moving))
                    .rounded(radius)
                    .clip()
                    .into_any_element()
            }
        };
        let (opened, from) = (item.clone(), bounds.clone());
        let button = div()
            .id("button")
            .relative()
            .flex_none()
            .size_9()
            .rounded(radius)
            .bg(theme.muted)
            .role(Role::Button)
            .aria_label(fill(&labels.preview, &[("name", &item.name)]))
            .cursor(CursorStyle::PointingHand)
            .track_focus(&focus)
            .child(box_shadow(
                radius,
                [if ringed {
                    ring(2., theme.ring)
                } else {
                    ring(1., alpha(theme.border, 0.7))
                }],
            ))
            .child(bounds.probe())
            .child(shown)
            .on_click(move |_, _, cx| {
                let from = from.get(cx).map(|at| {
                    let less = at.size.map(|edge| edge * (1. - scale) / 2.);
                    Bounds::from_corners(
                        at.origin + point(less.width, less.height),
                        at.bottom_right() - point(less.width, less.height),
                    )
                });
                let (item, shared) = (opened.clone(), shared.clone());
                shared.update(cx, |shared, cx| {
                    shared.show(item, from);
                    cx.notify();
                });
            });
        let button = effect(pointer.track(button)).transform(Transform::new().scale(scale));
        let hint = div()
            .w(px(128.))
            .child(
                picture(source)
                    .w_full()
                    .h_20()
                    // Or its own proportions win over the height.
                    .aspect_ratio(1.6)
                    .rounded(px(12.)),
            )
            .child(
                div()
                    .px_1()
                    .pb_0p5()
                    .pt_1()
                    .text_center()
                    // Lines of 14.67, which end on a device pixel here.
                    .type_px(11., 14.5)
                    .medium()
                    .text_color(theme.muted_foreground)
                    .child(text(labels.click_to_preview.clone())),
            );
        Tooltip::new("tip")
            .side(Side::Top)
            .delay(std::time::Duration::from_millis(160))
            .rounded(px(16.))
            .p_1()
            .content(hint)
            .child(button)
            .into_any_element()
    })
}

const SCRIM: Transition = Transition::tween(0.2, Ease::OUT);
/// The scrim's when there should be less movement.
const SCRIM_REDUCED: Transition = Transition::tween(0.1, Ease::OUT);

/// The dialog. `None` while it is closed.
pub(super) fn dialog(list: &Entity<List>, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let reduce = motion::reduced_motion(cx);
    let labels = list.read(cx).labels();
    let shared = list.read(cx).shared();
    window.with_id("preview", |window| {
        let open = shared.read(cx).open;
        let focus = trap_focus(open, window, cx);
        let (scrim, exit) = match reduce {
            true => (SCRIM_REDUCED, Transition::NONE),
            false => (SCRIM, SCRIM),
        };
        let leave = if reduce { Transition::NONE } else { ITEM };
        let scrim = presence("scrim", open, scrim, exit, window, cx);
        let shown = presence("panel", open, ITEM, leave, window, cx)?.progress;
        let (item, at, full, fading) = {
            let shared = shared.read(cx);
            let fading = if open { fade_in } else { fade_out };
            let fading = if reduce { 1. } else { fading(shared.progress) };
            (shared.item.clone()?, shared.at, shared.full, fading)
        };
        let button = if open { 1. } else { 0. };
        let button = animated_from("button", 0., button, motion::SPRING_PRESS, window, cx);

        let close = {
            let shared = shared.clone();
            move |_: &mut Window, cx: &mut App| {
                shared.update(cx, |shared, cx| {
                    shared.close();
                    cx.notify();
                })
            }
        };
        let (on_scrim, on_button) = (close.clone(), close.clone());
        let scrim = scrim.map(|scrim| {
            let shade = div()
                .id("scrim")
                .cover()
                .bg(alpha(gpui::black(), 0.45))
                .role(Role::Button)
                .aria_label(labels.close_preview.clone())
                .on_click(move |_, window, cx| on_scrim(window, cx));
            effect(shade)
                .backdrop(Filter::Blur(24.))
                .opacity(scrim.progress)
        });

        let panel = full.zip(image(&item)).map(|(full, source)| {
            let [x, y, width, height] = full;
            let picture = div()
                .size_full()
                .relative()
                .rounded(px(16.))
                .child(box_shadow(
                    px(16.),
                    [shadow(0., 25., 50., -12., alpha(gpui::black(), 0.25))],
                ))
                .child(
                    gpui::img(source)
                        .size_full()
                        .rounded(px(16.))
                        .object_fit(ObjectFit::Contain),
                );
            let at = if reduce { full } else { at };
            let picture = effect(picture)
                .transform(between(full, at).transform())
                .opacity(fading);
            let close = RoundButton::new(
                "close",
                labels.close_preview.clone(),
                lucide::X.size_4(),
                36.,
                cx,
            )
            .raised(cx)
            .press(Press::Spring(0.92))
            .on_click(on_button);
            let scale = if reduce { 1. } else { 0.8 + 0.2 * button };
            let close = effect(close)
                .transform(Transform::new().scale(scale))
                .opacity(button.min(1.));
            div()
                .absolute()
                .left(px(x))
                .top(px(y))
                .w(px(width))
                .h(px(height))
                .child(picture)
                .child(div().absolute().top(px(-12.)).right(px(-12.)).child(close))
        });
        let keys = focus.clone();
        let dialog = div()
            .id("dialog")
            .track_focus(&focus)
            .role(Role::Dialog)
            .aria_label(fill(&labels.preview_of, &[("name", &item.name)]))
            .children(panel)
            .when(open, |this| {
                this.on_key_down(move |event, window, cx| cycle_focus(event, &keys, window, cx))
            });
        let page = div()
            .size_full()
            .font_family(crate::font::SANS)
            .type_base()
            .children(scrim)
            .child(effect(dialog).opacity(shown));
        let layer = overlay("layer", inert(page, !open));
        let layer = if open {
            layer.modal().on_dismiss(move |reason, window, cx| {
                // The scrim takes care of presses, on release.
                if reason == Dismiss::Escape {
                    close(window, cx);
                }
            })
        } else {
            layer
        };
        Some(layer.into_any_element())
    })
}
