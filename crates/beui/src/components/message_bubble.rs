//! Message Bubble.

mod clamped;
mod collapsible;

pub use crate::shared::agent::MessageSide;
pub use collapsible::MessageBubbleCollapsible;

use crate::{
    Filter, Transform,
    interaction::{focus_visible, open_web_link},
    prelude::*,
    shared::agent,
};
use gpui::{ClickEvent, CursorStyle, KeyboardButton, Role};
use std::rc::Rc;

type OnClick = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// The fill, border and text color of a [`MessageBubble`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MessageBubbleVariant {
    /// The primary color, with text in its foreground color.
    Solid,
    /// The muted color, without a border.
    #[default]
    Soft,
    /// Looks the same as [`Soft`](Self::Soft).
    Tint,
    /// The color of the page inside a thin border.
    Outline,
    /// No surface: the text stands on the page, as wide as there is room.
    Ghost,
    /// Red text on a faint red, for a message that failed.
    Danger,
}

/// The surface pops into place with one restrained overshoot.
const POP: Transition = Transition::spring(520., 27., 0.52);
const SURFACE_FADE: Transition = Transition::tween(0.12, Ease::OUT);
const CONTENT_FADE: Transition = SURFACE_FADE.delay(0.04);

const RADIUS: f32 = 16.;
/// The corner by the speaker is tighter, so a bubble points at who said it.
const TIGHT_RADIUS: f32 = 6.;

/// What somebody said, on a surface as wide as its text.
///
/// For a row with an avatar, a header or a footer, put it in a `Message` of `beui::message`, which
/// exports this type again. The bubble is then on the side of who wrote it by itself.
///
/// Give its [`text`] an `id`, or assistive technology won't read it. Its styles apply to that
/// surface. It is a button with [`on_click`](Self::on_click) and a link
/// with [`href`](Self::href).
///
/// ```
/// # use beui::{message_bubble::{MessageBubble, MessageBubbleVariant, MessageSide}, prelude::*};
/// MessageBubble::new("question")
///     .variant(MessageBubbleVariant::Solid)
///     .align(MessageSide::End)
///     .child(text("What should the first release include?").id("text"));
/// ```
#[derive(IntoElement)]
pub struct MessageBubble {
    id: ElementId,
    variant: MessageBubbleVariant,
    align: Option<MessageSide>,
    animate_in: bool,
    continued: bool,
    href: Option<SharedString>,
    on_click: Option<OnClick>,
    aria_label: Option<SharedString>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl MessageBubble {
    /// A bubble without content, up to 82% as wide as its parent. `id` is unique among its
    /// siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            variant: MessageBubbleVariant::default(),
            align: None,
            animate_in: false,
            continued: false,
            href: None,
            on_click: None,
            aria_label: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// The fill, border and text color, [`MessageBubbleVariant::Soft`] by default.
    pub fn variant(mut self, variant: MessageBubbleVariant) -> Self {
        self.variant = variant;
        self
    }

    /// The side it is on. By default that of the message around it, or the start.
    pub fn align(mut self, align: MessageSide) -> Self {
        self.align = Some(align);
        self
    }

    /// Pops in once, when it first appears.
    pub fn animate_in(mut self, animate: bool) -> Self {
        self.animate_in = animate;
        self
    }

    /// Whether it follows a bubble of the same speaker, which tightens the corner between them.
    /// A [`MessageBubbleGroup`] sees to that itself.
    pub fn continued(mut self, continued: bool) -> Self {
        self.continued = continued;
        self
    }

    /// Makes it a link, which opens in the system's browser unless there is an
    /// [`on_click`](Self::on_click). Only `http`, `https` and `mailto` addresses open.
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    /// Makes it a button, and is called when it is clicked or Enter or Space is pressed. With an
    /// [`href`](Self::href) it stays a link, which this handles instead of the browser.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Names a button or a link for assistive technology. Does nothing without
    /// [`on_click`](Self::on_click) or [`href`](Self::href).
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    fn side(&self) -> MessageSide {
        self.align
            .or(agent::message_context().side)
            .unwrap_or_default()
    }
}

impl ParentElement for MessageBubble {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for MessageBubble {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for MessageBubble {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let side = self.side();
        let id = self.id.clone();
        window.with_id(id.clone(), |window| {
            let theme = *cx.theme();
            let continued = self.continued || agent::message_context().continued;
            let reduce = motion::reduced_motion(cx);
            // A message that comes back into a scroller's view has popped in before.
            let enters = self.animate_in && !agent::settled();
            let from = if enters { 0. } else { 1. };
            let content_fade = if reduce { SURFACE_FADE } else { CONTENT_FADE };
            let shown = animated_from("content", from, 1., content_fade, window, cx);
            let from = if reduce { 1. } else { from };
            let filled = animated_from("surface", from, 1., SURFACE_FADE, window, cx);
            let popped = animated_from("pop", from, 1., POP, window, cx);

            let end = side == MessageSide::End;
            let corner = |tight: bool| px(if tight { TIGHT_RADIUS } else { RADIUS });
            let radii = gpui::Corners {
                top_left: corner(continued && !end),
                top_right: corner(continued && end),
                bottom_right: corner(end),
                bottom_left: corner(!end),
            };
            let ghost = self.variant == MessageBubbleVariant::Ghost;
            let (color, fill, border) = match self.variant {
                MessageBubbleVariant::Solid => (theme.primary_foreground, theme.primary, None),
                MessageBubbleVariant::Soft | MessageBubbleVariant::Tint => {
                    (theme.foreground, theme.muted, None)
                }
                MessageBubbleVariant::Outline => (
                    theme.foreground,
                    theme.background,
                    Some(alpha(theme.border, 0.7)),
                ),
                MessageBubbleVariant::Ghost => {
                    (theme.foreground, gpui::transparent_black(), None)
                }
                MessageBubbleVariant::Danger => {
                    (theme.destructive, alpha(theme.destructive, 0.1), None)
                }
            };
            let rounded = |mut element: gpui::Div| {
                element.style().corner_radii = gpui::CornersRefinement {
                    top_left: Some(radii.top_left.into()),
                    top_right: Some(radii.top_right.into()),
                    bottom_right: Some(radii.bottom_right.into()),
                    bottom_left: Some(radii.bottom_left.into()),
                };
                element
            };
            let surface = (!ghost).then(|| {
                let surface = rounded(div())
                    .size_full()
                    .bg(fill)
                    .when_some(border, |this, border| this.border_1().border_color(border));
                div().cover().child(
                    effect(surface)
                        .opacity(filled)
                        .transform(Transform::new().scale(0.92 + 0.08 * popped))
                        .origin(if end { 1. } else { 0. }, 1.),
                )
            });

            let mut content = div()
                .id(id)
                .relative()
                .min_w_9()
                .type_px(14., 24.)
                .text_color(color)
                .map(|this| match ghost {
                    true => this.w_full(),
                    false => this.max_w(gpui::relative(0.82)).px(px(14.)).py(px(10.)),
                });
            content.style().refine(&self.style);

            let href = self.href;
            let action: Option<OnClick> = match (self.on_click, &href) {
                (Some(on_click), _) => Some(on_click),
                (None, Some(href)) => {
                    let href = href.clone();
                    Some(Rc::new(move |_, _, cx| open_web_link(&href, cx)))
                }
                (None, None) => None,
            };
            let (mut scale, mut brightness) = (1., 1.);
            if let Some(action) = action {
                let link = href.is_some();
                let pointer = pointer("pointer", window, cx);
                let pressed = if pointer.pressed && pointer.hovered { 0.99 } else { 1. };
                scale = animated("press", pressed, Transition::CSS, window, cx);
                brightness = if pointer.hovered { 0.98 } else { 1. };
                let focus = window
                    .use_keyed_state("focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
                    .read(cx)
                    .clone();
                let ringed = focus_visible("ring", &focus, window, cx);
                content = pointer
                    .track(content)
                    .track_focus(&focus)
                    .role(if link { Role::Link } else { Role::Button })
                    .when_some(self.aria_label, |this, label| this.aria_label(label))
                    .cursor(CursorStyle::PointingHand)
                    .when(ringed, |this| {
                        this.child(box_shadow(radii, [ring(2., theme.ring)]))
                    })
                    .on_click(move |event, window, cx| {
                        // Space presses buttons, not links.
                        if link
                            && matches!(event, ClickEvent::Keyboard(key) if key.button == KeyboardButton::Space)
                        {
                            return;
                        }
                        action(event, window, cx);
                    });
            }
            let content = content
                .children(surface)
                .child(effect(div().relative().children(self.children)).opacity(shown));
            // A row, because only along a row GPUI gives text that wraps all the width it may have,
            // as CSS does. Down a column the box would shrink to the longest line.
            div()
                .flex()
                .items_start()
                .w_full()
                .when(end, |this| this.justify_end())
                .child(
                    effect(content)
                        .transform(Transform::new().scale(scale))
                        .filter(Filter::Brightness(brightness)),
                )
        })
    }
}

/// The gap between the bubbles of a [`MessageBubbleGroup`] or the messages of a group.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MessageSpacing {
    /// 6px.
    #[default]
    Compact,
    /// 12px between bubbles and 16px between messages.
    Default,
}

/// Bubbles under each other. One that follows a bubble on the same side reads as part of the same
/// turn: the corner between them is tight.
///
/// ```
/// # use beui::{message_bubble::{MessageBubble, MessageBubbleGroup}, prelude::*};
/// MessageBubbleGroup::new()
///     .bubble(MessageBubble::new("first").child(text("Done.")))
///     .bubble(MessageBubble::new("second").child(text("Anything else?")));
/// ```
#[derive(IntoElement, Default)]
pub struct MessageBubbleGroup {
    spacing: MessageSpacing,
    bubbles: Vec<MessageBubble>,
    style: StyleRefinement,
}

impl MessageBubbleGroup {
    /// An empty group with 6px between its bubbles.
    pub fn new() -> Self {
        Self::default()
    }

    /// The space between bubbles: 6px for `Compact`, which it is by default, and 12px for
    /// `Default`.
    pub fn spacing(mut self, spacing: MessageSpacing) -> Self {
        self.spacing = spacing;
        self
    }

    /// Adds a bubble under the others. After one on the same side its near corner is tight.
    pub fn bubble(mut self, bubble: MessageBubble) -> Self {
        self.bubbles.push(bubble);
        self
    }

    /// Adds many bubbles, each as [`bubble`](Self::bubble) does.
    pub fn bubbles(mut self, bubbles: impl IntoIterator<Item = MessageBubble>) -> Self {
        self.bubbles.extend(bubbles);
        self
    }
}

impl Styled for MessageBubbleGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for MessageBubbleGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut last = None;
        let bubbles = self.bubbles.into_iter().map(|mut bubble| {
            let side = Some(bubble.side());
            bubble.continued |= last == side;
            last = side;
            bubble
        });
        let mut group = div()
            .flex()
            .flex_col()
            .w_full()
            .map(|this| match self.spacing {
                MessageSpacing::Compact => this.gap_1p5(),
                MessageSpacing::Default => this.gap_3(),
            })
            .children(bubbles.collect::<Vec<_>>());
        group.style().refine(&self.style);
        group
    }
}
