//! Image Viewer.

mod content;
mod parts;
mod state;

use crate::prelude::*;
use gpui::{Entity, ImageSource};
use state::State;
use std::{collections::HashSet, rc::Rc};

pub use parts::{ImageViewerControl, ImageViewerThumbnail};

/// A picture for an [`ImageViewer`].
#[derive(Clone)]
pub struct LightboxImage {
    id: SharedString,
    source: ImageSource,
    alt: SharedString,
    /// Width by height.
    ratio: f32,
    caption: Option<SharedString>,
}

impl LightboxImage {
    /// `id` names it among the other images, and `alt` says what it shows. Its proportions come
    /// from `width` and `height`, so that its place is known before it has loaded.
    pub fn new(
        id: impl Into<SharedString>,
        source: impl Into<ImageSource>,
        alt: impl Into<SharedString>,
        width: f32,
        height: f32,
    ) -> Self {
        let ratio = width / height;
        Self {
            id: id.into(),
            source: source.into(),
            alt: alt.into(),
            ratio: if ratio.is_finite() && ratio > 0. {
                ratio
            } else {
                1.
            },
            caption: None,
        }
    }

    /// Text under the open image, in place of `alt`.
    pub fn caption(mut self, caption: impl Into<SharedString>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    pub fn id(&self) -> &SharedString {
        &self.id
    }

    pub fn alt(&self) -> &SharedString {
        &self.alt
    }
}

/// What an [`ImageViewer`] says, for translation.
#[derive(Clone, Debug, PartialEq)]
pub struct ImageViewerLabels {
    /// Names a thumbnail. `{alt}` stands for what the image shows.
    pub open: SharedString,
    /// The text of the counter, with `{current}` and `{total}`.
    pub counter: SharedString,
    pub close: SharedString,
    pub previous: SharedString,
    pub next: SharedString,
    /// Shown in place of an image that can't be loaded.
    pub load_error: SharedString,
    pub zoom_in: SharedString,
    pub zoom_out: SharedString,
    /// Describes the zoom button.
    pub pan_help: SharedString,
}

impl Default for ImageViewerLabels {
    fn default() -> Self {
        Self {
            open: "Open {alt}".into(),
            counter: "{current} / {total}".into(),
            close: "Close viewer".into(),
            previous: "Previous image".into(),
            next: "Next image".into(),
            load_error: "Unable to load this image.".into(),
            zoom_in: "Zoom in".into(),
            zoom_out: "Zoom out".into(),
            pan_help: "When zoomed in, drag the image to pan, or keep this control focused and \
                       use the arrow keys."
                .into(),
        }
    }
}

type OnValueChange = Rc<dyn Fn(Option<&SharedString>, &mut Window, &mut App)>;
type Part = Rc<dyn Fn(&Viewer, &mut Window, &mut App) -> AnyElement>;
type Caption = Rc<dyn Fn(&LightboxImage, &mut Window, &mut App) -> AnyElement>;

/// A grid of thumbnails, each of which grows into a viewer that covers the window.
///
/// The viewer pages with the arrow keys, its buttons and swipes, and zooms to twice the size, where
/// the image can be dragged. Escape and a press beside the image close it, and the image shrinks
/// back into the thumbnail it came from. Style the viewer to change the grid.
///
/// ```
/// # use beui::{image_viewer::{ImageViewer, LightboxImage}, prelude::*};
/// let images = ["coast", "forest"].map(|name| {
///     let url = format!("https://example.com/{name}.jpg");
///     LightboxImage::new(name, url, name, 1600., 1200.)
/// });
/// ImageViewer::new("holiday", images).label("Holiday");
/// ```
#[derive(IntoElement)]
pub struct ImageViewer {
    id: ElementId,
    images: Rc<[LightboxImage]>,
    value: Option<Option<SharedString>>,
    default_value: Option<SharedString>,
    on_value_change: Option<OnValueChange>,
    label: SharedString,
    labels: ImageViewerLabels,
    caption: Option<Caption>,
    gallery: Option<Part>,
    header: Option<Part>,
    footer: Option<Part>,
    thumbnail_style: StyleRefinement,
    content_style: StyleRefinement,
    style: StyleRefinement,
}

impl ImageViewer {
    /// The ids of `images` must differ.
    pub fn new(id: impl Into<ElementId>, images: impl IntoIterator<Item = LightboxImage>) -> Self {
        Self {
            id: id.into(),
            images: images.into_iter().collect(),
            value: None,
            default_value: None,
            on_value_change: None,
            label: "Image gallery".into(),
            labels: ImageViewerLabels::default(),
            caption: None,
            gallery: None,
            header: None,
            footer: None,
            thumbnail_style: StyleRefinement::default(),
            content_style: StyleRefinement::default(),
            style: StyleRefinement::default(),
        }
    }

    /// Opens the image with this id, or none, instead of keeping track of it here.
    pub fn value(mut self, id: Option<impl Into<SharedString>>) -> Self {
        self.value = Some(id.map(Into::into));
        self
    }

    /// The image that is open at first.
    pub fn default_value(mut self, id: impl Into<SharedString>) -> Self {
        self.default_value = Some(id.into());
        self
    }

    /// Called with the image that the user opens or pages to, and `None` when they close it.
    pub fn on_value_change(
        mut self,
        handler: impl Fn(Option<&SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }

    /// Names the gallery and the viewer for assistive technology. "Image gallery" by default.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    /// Replaces the texts for the controls.
    pub fn labels(mut self, labels: ImageViewerLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Builds what is written under the open image, in place of its caption.
    pub fn render_caption(
        mut self,
        render: impl Fn(&LightboxImage, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.caption = Some(Rc::new(render));
        self
    }

    /// Restyles the thumbnails.
    pub fn thumbnail_style(
        mut self,
        style: impl FnOnce(StyleRefinement) -> StyleRefinement,
    ) -> Self {
        self.thumbnail_style = style(self.thumbnail_style);
        self
    }

    /// Restyles the area of the window that the open viewer uses.
    pub fn content_style(mut self, style: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self {
        self.content_style = style(self.content_style);
        self
    }

    /// Builds the page's side in place of the grid, with thumbnails from [`Viewer::thumbnail`].
    pub fn gallery(
        mut self,
        build: impl Fn(&Viewer, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.gallery = Some(Rc::new(build));
        self
    }

    /// Builds the row above the image, in place of the counter and the close button.
    pub fn header(
        mut self,
        build: impl Fn(&Viewer, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.header = Some(Rc::new(build));
        self
    }

    /// Builds the row below the image, in place of the arrows and the caption.
    pub fn footer(
        mut self,
        build: impl Fn(&Viewer, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.footer = Some(Rc::new(build));
        self
    }
}

impl Styled for ImageViewer {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// An [`ImageViewer`] while it renders, for building one's own parts and controls.
#[derive(Clone)]
pub struct Viewer {
    state: Entity<State>,
    images: Rc<[LightboxImage]>,
    value: Option<SharedString>,
    /// The open image and its place, which stay while the viewer leaves.
    shown: Option<(usize, LightboxImage)>,
    controlled: bool,
    on_value_change: Option<OnValueChange>,
    labels: Rc<ImageViewerLabels>,
    caption: Option<Caption>,
}

impl Viewer {
    pub fn images(&self) -> &[LightboxImage] {
        &self.images
    }

    /// The id of the open image.
    pub fn value(&self) -> Option<&SharedString> {
        self.value.as_ref()
    }

    /// The open image. It stays while the viewer closes.
    pub fn image(&self) -> Option<&LightboxImage> {
        self.shown.as_ref().map(|(_, image)| image)
    }

    pub fn index(&self) -> Option<usize> {
        self.shown.as_ref().map(|(index, _)| *index)
    }

    pub fn has_previous(&self) -> bool {
        self.index().is_some_and(|index| index > 0)
    }

    pub fn has_next(&self) -> bool {
        self.index()
            .is_some_and(|index| index + 1 < self.images.len())
    }

    /// Opens an image, or closes the viewer.
    pub fn select(&self, id: Option<&SharedString>, window: &mut Window, cx: &mut App) {
        if !self.controlled {
            self.state.update(cx, |state, cx| {
                state.value = id.cloned();
                cx.notify();
            });
        }
        if let Some(on_value_change) = &self.on_value_change {
            on_value_change(id, window, cx);
        }
    }

    pub fn close(&self, window: &mut Window, cx: &mut App) {
        self.select(None, window, cx);
    }

    pub fn previous(&self, window: &mut Window, cx: &mut App) {
        self.page(-1, window, cx);
    }

    pub fn next(&self, window: &mut Window, cx: &mut App) {
        self.page(1, window, cx);
    }

    fn page(&self, by: isize, window: &mut Window, cx: &mut App) {
        let image = self
            .index()
            .and_then(|index| index.checked_add_signed(by))
            .and_then(|index| self.images.get(index));
        if let Some(image) = image {
            self.select(Some(&image.id), window, cx);
        }
    }
}

impl RenderOnce for ImageViewer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let default_value = self.default_value.clone();
            let state = window.use_keyed_state("state", cx, |_, _| State {
                value: default_value,
                thumb_opacity: 1.,
                ..State::default()
            });
            let controlled = self.value.is_some();
            let position = |id: &SharedString| self.images.iter().position(|i| i.id == *id);
            let (value, shown) = state.update(cx, |state, _| {
                let value = self.value.clone().unwrap_or_else(|| state.value.clone());
                let open = value.as_ref().and_then(position);
                let value = value.filter(|_| open.is_some());
                if !controlled {
                    // An image that comes back later doesn't open again.
                    state.value.clone_from(&value);
                }
                let ids: HashSet<_> = self.images.iter().map(|image| &image.id).collect();
                state.thumbs.retain(|id, _| ids.contains(id));
                state.show(open.map(|index| (index, self.images[index].clone())));
                let shown = state.shown.clone().map(|image| (state.index, image));
                (value, shown)
            });
            let viewer = Viewer {
                state,
                images: self.images,
                value,
                shown,
                controlled,
                on_value_change: self.on_value_change,
                labels: Rc::new(self.labels),
                caption: self.caption,
            };
            let looks = content::Looks {
                label: self.label.clone(),
                header: self.header,
                footer: self.footer,
                style: self.content_style,
            };
            // Before the thumbnails, because it says where the picture is.
            let content = content::content(&viewer, looks, window, cx);
            let gallery = match self.gallery {
                Some(gallery) => gallery(&viewer, window, cx),
                None => {
                    let narrow = window.viewport_size().width < px(640.);
                    let mut grid = div()
                        .grid()
                        .w_full()
                        .grid_cols(if narrow { 2 } else { 3 })
                        .gap_3();
                    grid.style().refine(&self.style);
                    grid.children(viewer.images.iter().map(|image| {
                        let mut thumbnail = viewer.thumbnail_of(Some(image.clone()));
                        thumbnail.style().refine(&self.thumbnail_style);
                        thumbnail
                    }))
                    .into_any_element()
                }
            };
            div()
                .id(id)
                .w_full()
                .role(gpui::Role::Group)
                .aria_label(self.label)
                .child(gallery)
                .children(content)
        })
    }
}

#[cfg(test)]
mod tests;
