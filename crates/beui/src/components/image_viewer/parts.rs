//! The parts that a gallery and the open viewer are made of.

use super::{LightboxImage, Viewer, state::rect};
use crate::{Transform, interaction::focus_visible, movement::exactly, prelude::*};
use gpui::{
    DefiniteLength, Div, FocusHandle, ObjectFit, Role, Stateful, accesskit::HasPopup, relative,
    white,
};

fn focus_handle(window: &mut Window, cx: &mut App) -> FocusHandle {
    window
        .use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone()
}

impl Viewer {
    /// A button that shows the image with this id and opens it. Draws nothing if there is no such
    /// image.
    pub fn thumbnail(&self, id: impl Into<SharedString>) -> ImageViewerThumbnail {
        let id = id.into();
        self.thumbnail_of(self.images.iter().find(|image| image.id == id).cloned())
    }

    /// Nothing for an image that has been removed.
    pub(super) fn thumbnail_of(&self, image: Option<LightboxImage>) -> ImageViewerThumbnail {
        ImageViewerThumbnail {
            viewer: self.clone(),
            image,
            disabled: false,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Which image is open and of how many, such as "2 / 5".
    pub fn counter(&self) -> Div {
        let current = self.index().map_or(0, |index| index + 1);
        let label = self
            .labels
            .counter
            .replace("{current}", &current.to_string())
            .replace("{total}", &self.images.len().to_string());
        div()
            .type_xs()
            .child(text(label).id("counter").live().tabular())
    }

    /// The caption of the open image, or its `alt` text if it has none.
    pub fn caption(&self, window: &mut Window, cx: &mut App) -> Div {
        let content = self.image().map(|image| match &self.caption {
            Some(render) => render(image, window, cx),
            None => {
                let caption = image.caption.as_ref().unwrap_or(&image.alt);
                text(caption.clone())
                    .id("caption")
                    .live()
                    .into_any_element()
            }
        });
        div().min_w_0().text_center().type_sm().children(content)
    }

    /// The round button that closes the viewer, for a header or footer of your own.
    pub fn close_button(&self) -> ImageViewerControl {
        self.control(Action::Close)
    }

    /// The round button to the image before, for a header or footer of your own. Fades and stops
    /// working at the first image.
    pub fn previous_button(&self) -> ImageViewerControl {
        self.control(Action::Previous)
    }

    /// The round button to the next image, for a header or footer of your own. Fades and stops
    /// working at the last image.
    pub fn next_button(&self) -> ImageViewerControl {
        self.control(Action::Next)
    }

    fn control(&self, action: Action) -> ImageViewerControl {
        ImageViewerControl {
            viewer: self.clone(),
            action,
            disabled: false,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }
}

/// A button that shows one of a viewer's images. Children go over the image.
#[derive(IntoElement)]
pub struct ImageViewerThumbnail {
    viewer: Viewer,
    image: Option<LightboxImage>,
    disabled: bool,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl ImageViewerThumbnail {
    /// Takes no presses and no focus. It looks the same, so fade it yourself if that should show.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl ParentElement for ImageViewerThumbnail {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for ImageViewerThumbnail {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ImageViewerThumbnail {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let viewer = self.viewer;
        let Some(picture) = self.image else {
            return gpui::Empty.into_any_element();
        };
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let id = ElementId::Name(format!("thumbnail-{}", picture.id).into());
        window.with_id(id.clone(), |window| {
            let pointer = pointer("pointer", window, cx);
            let pressed = pointer.pressed && !reduce && !self.disabled;
            let scale = if pressed { 0.98 } else { 1. };
            let scale = animated("press", scale, motion::SPRING_PRESS, window, cx);
            let focus = focus_handle(window, cx);
            let ringed = focus_visible("focus-visible", &focus, window, cx) && !self.disabled;
            let place = bounds_tracker("place", window, cx);
            let bounds = place.get(cx);
            let away = viewer.state.update(cx, |state, _| {
                if let Some(bounds) = bounds {
                    let entry = (rect(bounds), scale);
                    state.thumbs.insert(picture.id.clone(), entry);
                }
                let is_origin = state.origin.as_ref() == Some(&picture.id);
                let at = state.at.filter(|_| is_origin && !reduce)?;
                Some((at, state.thumb_opacity))
            });
            // On its way the image is where the picture is, and this button cuts it off.
            let full: DefiniteLength = relative(1.);
            let (left, top, width, height, opacity, rest, shape) = match away.zip(bounds) {
                Some(((at, opacity), bounds)) => {
                    let ([x, y, width, height], rest) = exactly(at, window.scale_factor());
                    (
                        px(x) - bounds.left(),
                        px(y) - bounds.top(),
                        px(width).into(),
                        px(height).into(),
                        opacity,
                        rest,
                        (height > 0.).then_some(width / height),
                    )
                }
                None => (px(0.), px(0.), full, full, 1., Transform::new(), None),
            };
            let alt = picture.alt.clone();
            let image = gpui::img(picture.source.clone())
                .absolute()
                .left(left)
                .top(top)
                .w(width)
                .h(height)
                .when_some(shape, |this, shape| this.aspect_ratio(shape))
                .object_fit(ObjectFit::Fill)
                .with_fallback(move || {
                    div()
                        .size_full()
                        .p_2()
                        .type_xs()
                        .child(text(alt.clone()))
                        .into_any_element()
                });
            let ratio = picture.ratio;
            let inner = |image: gpui::Img| {
                div()
                    .relative()
                    .w_full()
                    .aspect_ratio(ratio)
                    .child(place.probe())
                    .when(opacity > 0., |this| {
                        let image = effect(image).origin(0., 0.).transform(rest);
                        this.child(image.opacity(opacity))
                    })
            };
            let label = viewer.labels.open.replace("{alt}", &picture.alt);
            let mut button = div()
                .id(id)
                .relative()
                .rounded(px(16.))
                .bg(theme.muted)
                .role(Role::Button)
                .aria_label(label)
                .aria_expanded(viewer.value.as_ref() == Some(&picture.id))
                .aria(move |node| {
                    node.set_has_popup(HasPopup::Dialog);
                    if self.disabled {
                        node.set_disabled();
                    }
                });
            button.style().refine(&self.style);
            let radius = button.style().corner_radii.top_left;
            let radius = radius.map_or(px(0.), |radius| radius.to_pixels(window.rem_size()));
            // At rest the picture has round corners itself, which spares each a layer.
            let clips = away.is_some() || !self.children.is_empty();
            let inner = inner(image.rounded(if clips { px(0.) } else { radius }));
            if !self.disabled {
                let id = picture.id;
                button = pointer
                    .track(button)
                    .track_focus(&focus)
                    .cursor_pointer()
                    .on_click(move |_, window, cx| viewer.select(Some(&id), window, cx));
            }
            if ringed {
                let rings = [ring(2., white()), ring(4., theme.ring)];
                button = button.child(box_shadow(radius, rings));
            }
            let inside = div()
                .relative()
                .w_full()
                .child(inner)
                .children(self.children);
            let inside = if clips {
                effect(inside).rounded(radius).clip().into_any_element()
            } else {
                inside.into_any_element()
            };
            effect(button.child(inside))
                .transform(Transform::new().scale(scale))
                .into_any_element()
        })
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Action {
    Close,
    Previous,
    Next,
}

/// A round button that closes a viewer or pages through it. Children replace its icon.
#[derive(IntoElement)]
pub struct ImageViewerControl {
    viewer: Viewer,
    action: Action,
    disabled: bool,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl ImageViewerControl {
    /// Fades it, and takes no presses and no focus. Buttons that page do so by themselves at the
    /// ends.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl ParentElement for ImageViewerControl {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for ImageViewerControl {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ImageViewerControl {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (viewer, action) = (self.viewer, self.action);
        let labels = viewer.labels.clone();
        let (id, label, icon, available) = match action {
            Action::Close => ("close", &labels.close, lucide::X, true),
            Action::Previous => {
                let available = viewer.has_previous();
                (
                    "previous",
                    &labels.previous,
                    lucide::CHEVRON_LEFT,
                    available,
                )
            }
            Action::Next => (
                "next",
                &labels.next,
                lucide::CHEVRON_RIGHT,
                viewer.has_next(),
            ),
        };
        if self.children.is_empty() {
            self.children.push(icon.px(18.).into_any_element());
        }
        let button = Round {
            id,
            label: label.clone(),
            background: alpha(white(), 0.1),
            disabled: self.disabled || !available,
        };
        button.build(self.style, window, cx, |this| {
            this.children(self.children)
                .on_click(move |_, window, cx| match action {
                    Action::Close => viewer.close(window, cx),
                    Action::Previous => viewer.previous(window, cx),
                    Action::Next => viewer.next(window, cx),
                })
        })
    }
}

/// The look that all controls over a picture have.
pub(super) struct Round {
    pub id: &'static str,
    pub label: SharedString,
    pub background: Hsla,
    pub disabled: bool,
}

impl Round {
    pub fn build(
        self,
        style: StyleRefinement,
        window: &mut Window,
        cx: &mut App,
        finish: impl FnOnce(Stateful<Div>) -> Stateful<Div>,
    ) -> crate::Effect {
        window.with_id(self.id, |window| {
            let pointer = pointer("pointer", window, cx);
            let background = if pointer.hovered {
                alpha(white(), 0.2)
            } else {
                self.background
            };
            let background = animated("background", background, Transition::CSS, window, cx);
            let focus = focus_handle(window, cx);
            let ringed = focus_visible("focus-visible", &focus, window, cx) && !self.disabled;
            let mut button = pointer
                .track(div().id(self.id))
                .relative()
                .flex()
                .flex_none()
                .size_10()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(background)
                .text_color(white())
                .role(Role::Button)
                .aria_label(self.label);
            button.style().refine(&style);
            if ringed {
                button = button.child(box_shadow(px(9999.), [ring(2., white())]));
            }
            let mut button = finish(button);
            if self.disabled {
                button = button.aria(|node| node.set_disabled());
            } else {
                button = button.track_focus(&focus).cursor_pointer();
            }
            let button = crate::modal::inert(button, self.disabled);
            effect(button).opacity(if self.disabled { 0.3 } else { 1. })
        })
    }
}
