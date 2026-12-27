use super::{ScrollTarget, ScrollToOptions, SmoothScrollHandle, smooth::enclosing};
use crate::{interaction::focus_visible, prelude::*, shadow::browser_ring};
use gpui::FocusHandle;
use std::time::Duration;

/// A button that glides a [`SmoothScroll`](super::SmoothScroll) to a place in it. It has no look
/// of its own.
///
/// ```
/// # use beui::{prelude::*, scroll_animation::ScrollTo};
/// ScrollTo::new("top").to(px(0.)).child(text("Back to top").id("label"));
/// ```
#[derive(IntoElement)]
pub struct ScrollTo {
    id: ElementId,
    target: ScrollTarget,
    offset: Pixels,
    duration: Option<Duration>,
    handle: Option<SmoothScrollHandle>,
    focus: Option<FocusHandle>,
    disabled: bool,
    aria_label: Option<SharedString>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl ScrollTo {
    /// `id` is unique among its siblings. A press scrolls to the start, unless [`to`](Self::to)
    /// names another place.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            target: ScrollTarget::Offset(px(0.)),
            offset: px(0.),
            duration: None,
            handle: None,
            focus: None,
            disabled: false,
            aria_label: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// An offset, or the name of a [`scroll_target`](super::scroll_target). The start by default.
    pub fn to(mut self, target: impl Into<ScrollTarget>) -> Self {
        self.target = target.into();
        self
    }

    /// Added to the target, for example to clear something that covers the top.
    pub fn offset(mut self, offset: Pixels) -> Self {
        self.offset = offset;
        self
    }

    /// How long it takes, in place of the scroll box's own duration.
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = Some(duration);
        self
    }

    /// What it scrolls. By default the [`SmoothScroll`](super::SmoothScroll) around it; without
    /// either it does nothing.
    pub fn container(mut self, handle: &SmoothScrollHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }

    /// Uses this handle instead of one of its own, to focus the button from code.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// Takes no presses and no focus from Tab. It looks the same, so change its style yourself.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Names it for a screen reader. Text in it does that too if it has an id.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }
}

impl ParentElement for ScrollTo {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for ScrollTo {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ScrollTo {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let own = window.use_keyed_state("focus", cx, |_, cx| cx.focus_handle());
            let focus = self.focus.unwrap_or_else(|| own.read(cx).clone());
            let ringed = focus_visible("ring", &focus, window, cx) && !self.disabled;
            let rem = window.rem_size();
            let corners = &self.style.corner_radii;
            let radii = gpui::Corners {
                top_left: corners.top_left,
                top_right: corners.top_right,
                bottom_right: corners.bottom_right,
                bottom_left: corners.bottom_left,
            }
            .map(|radius| radius.map_or(px(0.), |radius| radius.to_pixels(rem)));
            let mut button = div()
                .id(id)
                .role(gpui::Role::Button)
                .when_some(self.aria_label, |this, label| this.aria_label(label))
                .when(self.disabled, |this| this.aria(|node| node.set_disabled()))
                .track_focus(&focus.tab_index(0).tab_stop(!self.disabled))
                .relative();
            button.style().refine(&self.style);
            if !self.disabled {
                let handle = self.handle.or_else(enclosing);
                let options = ScrollToOptions {
                    offset: self.offset,
                    duration: self.duration,
                    immediate: false,
                };
                let target = self.target;
                button = button.cursor_pointer().on_click(move |_, window, cx| {
                    if let Some(handle) = &handle {
                        handle.scroll_to(target.clone(), options, window, cx);
                    }
                });
            }
            button
                .children(self.children)
                .children(ringed.then(|| browser_ring(radii, 0.)))
        })
    }
}
