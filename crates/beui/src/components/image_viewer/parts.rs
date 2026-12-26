//! The parts that a gallery and the open viewer are made of.

use super::{Viewer, state::rect};
use crate::{Transform, prelude::*};
use gpui::{DefiniteLength, Div, FocusHandle, ObjectFit, Role, Stateful, relative, white};

/// Whether `focus` shows a ring. As in Chrome, any key also brings it up on what a press focused.
fn ringed(focus: &FocusHandle, window: &mut Window, cx: &mut App) -> bool {
    let state = window.use_keyed_state("focus-visible", cx, |_, _| false);
    let focused = focus.is_focused(window);
    let by_keyboard = window.last_input_was_keyboard();
    state.update(cx, |state, _| {
        *state = focused && (*state || by_keyboard);
        *state
    })
}

fn focus_handle(window: &mut Window, cx: &mut App) -> FocusHandle {
    window
        .use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone()
}

impl Viewer {
    /// A button that shows an image and opens it.
    pub fn thumbnail(&self, id: impl Into<SharedString>) -> ImageViewerThumbnail {
        ImageViewerThumbnail {
            viewer: self.clone(),
            image: id.into(),
            disabled: false,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Which image is open, and of how many.
    pub fn counter(&self) -> Div {
        let current = self.index().map_or(0, |index| index + 1);
        let label = self
            .labels
            .counter
            .replace("{current}", &current.to_string())
            .replace("{total}", &self.images.len().to_string());
        div().type_xs().child(text(label).tabular())
    }

    /// The caption of the open image.
    pub fn caption(&self, window: &mut Window, cx: &mut App) -> Div {
        let content = self.image().map(|image| match &self.caption {
            Some(render) => render(image, window, cx),
            None => {
                let caption = image.caption.as_ref().unwrap_or(&image.alt);
                text(caption.clone()).into_any_element()
            }
        });
        div().min_w_0().text_center().type_sm().children(content)
    }

    pub fn close_button(&self) -> ImageViewerControl {
        self.control(Action::Close)
    }

    pub fn previous_button(&self) -> ImageViewerControl {
        self.control(Action::Previous)
    }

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
    image: SharedString,
    disabled: bool,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl ImageViewerThumbnail {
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
        let Some(picture) = viewer.images.iter().find(|i| i.id == self.image).cloned() else {
            // An image that has been removed.
            return gpui::Empty.into_any_element();
        };
        let theme = *cx.theme();
        let reduce = motion::reduced_motion(cx);
        let id = ElementId::Name(format!("thumbnail-{}", self.image).into());
        window.with_id(id.clone(), |window| {
            let pointer = pointer("pointer", window, cx);
            let pressed = pointer.pressed && !reduce && !self.disabled;
            let scale = if pressed { 0.98 } else { 1. };
            let scale = animated("press", scale, motion::SPRING_PRESS, window, cx);
            let focus = focus_handle(window, cx);
            let ringed = ringed(&focus, window, cx) && !self.disabled;
            let place = bounds_tracker("place", window, cx);
            let bounds = place.get(cx);
            let away = viewer.state.update(cx, |state, _| {
                state.thumbs.retain(|(id, ..)| *id != self.image);
                if let Some(bounds) = bounds {
                    let entry = (self.image.clone(), rect(bounds), scale);
                    state.thumbs.push(entry);
                }
                let is_origin = state.origin.as_ref() == Some(&self.image);
                let at = state.at.filter(|_| is_origin && !reduce)?;
                Some((at, state.thumb_opacity))
            });
            // On its way the image is where the picture is, and this button cuts it off.
            let full: DefiniteLength = relative(1.);
            let (left, top, width, height, opacity) = match away.zip(bounds) {
                Some((([x, y, width, height], opacity), bounds)) => (
                    px(x) - bounds.left(),
                    px(y) - bounds.top(),
                    px(width).into(),
                    px(height).into(),
                    opacity,
                ),
                None => (px(0.), px(0.), full, full, 1.),
            };
            let alt = picture.alt.clone();
            let image = gpui::img(picture.source.clone())
                .absolute()
                .left(left)
                .top(top)
                .w(width)
                .h(height)
                .object_fit(ObjectFit::Fill)
                .with_fallback(move || {
                    div()
                        .size_full()
                        .p_2()
                        .type_xs()
                        .child(text(alt.clone()))
                        .into_any_element()
                });
            let mut inner = div()
                .relative()
                .w_full()
                .aspect_ratio(picture.ratio)
                .child(place.probe());
            if opacity > 0. {
                inner = inner.child(effect(image).opacity(opacity));
            }
            let label = viewer.labels.open.replace("{alt}", &picture.alt);
            let radius = px(16.);
            let mut button = div()
                .id(id)
                .relative()
                .rounded(radius)
                .bg(theme.muted)
                .role(Role::Button)
                .aria_label(label)
                .aria_expanded(viewer.value.as_ref() == Some(&self.image));
            button.style().refine(&self.style);
            if !self.disabled {
                let id = self.image;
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
            effect(button.child(effect(inside).rounded(radius).clip()))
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
            let ringed = ringed(&focus, window, cx) && !self.disabled;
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
            if !self.disabled {
                button = button.track_focus(&focus).cursor_pointer();
            }
            let button = crate::modal::inert(button, self.disabled);
            effect(button).opacity(if self.disabled { 0.3 } else { 1. })
        })
    }
}
