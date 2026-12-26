use super::{Button, ButtonSize, ButtonVariant};
use crate::prelude::*;
use gpui::{ClickEvent, FocusHandle, KeyboardButton, Role};

/// A link that looks and presses like a [`Button`].
///
/// ```
/// # use beui::{button::ButtonLink, prelude::*};
/// ButtonLink::new("docs", "https://beui.dev").label("Read the docs");
/// ```
#[derive(IntoElement)]
pub struct ButtonLink {
    button: Button,
    href: SharedString,
    on_click: Option<super::OnClick>,
}

impl ButtonLink {
    /// `href` opens in the system's browser when the link is clicked.
    pub fn new(id: impl Into<ElementId>, href: impl Into<SharedString>) -> Self {
        Self {
            button: Button::new(id),
            href: href.into(),
            on_click: None,
        }
    }

    /// Called instead of opening the address, for links inside the app.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

forward!(ButtonLink:
    label(label: impl Into<SharedString>),
    aria_label(label: impl Into<SharedString>),
    variant(variant: ButtonVariant),
    size(size: ButtonSize),
    press_scale(scale: f32),
    track_focus(focus: &FocusHandle),
);

impl ParentElement for ButtonLink {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.button.extend(elements);
    }
}

impl Styled for ButtonLink {
    fn style(&mut self) -> &mut StyleRefinement {
        self.button.style()
    }
}

impl RenderOnce for ButtonLink {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            mut button,
            href,
            on_click,
        } = self;
        button.role = Role::Link;
        button.on_click(move |event, window, cx| {
            // Space presses buttons, not links.
            if matches!(event, ClickEvent::Keyboard(key) if key.button == KeyboardButton::Space) {
                return;
            }
            match &on_click {
                Some(on_click) => on_click(event, window, cx),
                None => cx.open_url(&href),
            }
        })
    }
}
