//! Message.

#[cfg(test)]
mod tests;

pub use crate::message_bubble::{
    MessageBubble, MessageBubbleCollapsible, MessageBubbleGroup, MessageBubbleVariant, MessageSide,
    MessageSpacing,
};
pub use crate::message_scroller::{MessageFrom, MessageScroller, TranscriptEntry};

use crate::{Transform, in_sight::in_sight, prelude::*, shared::agent};
use gpui::{ImageSource, ObjectFit, Role, img};

/// A sent row rises from the live edge without moving what is around it.
const POP_UP: Transition = Transition::spring(480., 32., 0.62);

fn side_of(from: MessageFrom) -> MessageSide {
    match from {
        MessageFrom::User => MessageSide::End,
        MessageFrom::Assistant => MessageSide::Start,
    }
}

/// Whether the message around the element being rendered is at the end of the line.
fn at_end() -> bool {
    agent::message_context().side == Some(MessageSide::End)
}

/// A row of a conversation: an optional [`MessageAvatar`] and a [`MessageContent`] with a
/// [`MessageBubble`], which is the one of [`message_bubble`](crate::message_bubble). Rows of the
/// user are at the end of the line and those of the assistant at the start, and the bubbles,
/// headers and footers in them go along. One that is removed is gone at once, as in beUI without an
/// `AnimatePresence` around it.
///
/// ```
/// # use beui::{message::{Message, MessageBubble, MessageContent, MessageFrom}, prelude::*};
/// Message::new("question", MessageFrom::User).child(
///     MessageContent::new()
///         .child(MessageBubble::new("bubble").child(text("What comes first?").id("text"))),
/// );
/// ```
#[derive(IntoElement)]
pub struct Message {
    id: ElementId,
    from: MessageFrom,
    animate_in: bool,
    continued: bool,
    aria_label: Option<SharedString>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl Message {
    /// `from` decides its side of the row and its name for assistive technology. `id` is unique
    /// among its siblings and stays with the message.
    pub fn new(id: impl Into<ElementId>, from: MessageFrom) -> Self {
        Self {
            id: id.into(),
            from,
            animate_in: false,
            continued: false,
            aria_label: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Rises into place once, when it first appears.
    pub fn animate_in(mut self, animate: bool) -> Self {
        self.animate_in = animate;
        self
    }

    /// Whether it follows a message of the same speaker, which tightens the corner between their
    /// bubbles so that both read as one turn. A [`MessageGroup`] sees to that itself.
    pub fn continued(mut self, continued: bool) -> Self {
        self.continued = continued;
        self
    }

    /// Its name for assistive technology. "user message" or "assistant message" by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }
}

impl ParentElement for Message {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Message {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Message {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let user = self.from == MessageFrom::User;
        let enters = self.animate_in && !motion::reduced_motion(cx) && !agent::settled();
        let shown = window.with_id(self.id.clone(), |window| {
            let from = if enters { 0. } else { 1. };
            animated_from("shown", from, 1., POP_UP, window, cx)
        });
        let label = self.aria_label.unwrap_or_else(|| {
            match self.from {
                MessageFrom::User => "user message",
                MessageFrom::Assistant => "assistant message",
            }
            .into()
        });
        let mut row = div()
            .id(self.id)
            .role(Role::Article)
            .aria_label(label)
            .flex()
            .items_start()
            .gap_2()
            .w_full()
            .when(user, |this| this.flex_row_reverse());
        row.style().refine(&self.style);
        let context = agent::MessageContext {
            side: Some(side_of(self.from)),
            continued: self.continued,
        };
        let row = effect(row.children(self.children))
            .opacity(shown.clamp(0., 1.))
            .transform(
                Transform::new()
                    .translate(0., 8. * (1. - shown))
                    .scale(0.95 + 0.05 * shown),
            )
            .origin(if user { 1. } else { 0. }, 1.);
        agent::with_message_context(context, row)
    }
}

/// Messages under each other. For a conversation that scrolls, give them to a [`MessageScroller`]
/// instead, which draws only those in view.
///
/// ```
/// # use beui::{message::{Message, MessageFrom, MessageGroup, MessageSpacing}, prelude::*};
/// MessageGroup::new()
///     .spacing(MessageSpacing::Default)
///     .message(Message::new("question", MessageFrom::User).child(text("What comes first?")));
/// ```
#[derive(IntoElement, Default)]
pub struct MessageGroup {
    spacing: MessageSpacing,
    children: Vec<AnyElement>,
    last: Option<MessageFrom>,
    style: StyleRefinement,
}

impl MessageGroup {
    /// An empty group with 6px between its messages.
    pub fn new() -> Self {
        Self::default()
    }

    /// The space between messages: 6px for `Compact`, which it is by default, and 16px for
    /// `Default`.
    pub fn spacing(mut self, spacing: MessageSpacing) -> Self {
        self.spacing = spacing;
        self
    }

    /// Adds a message under the others. One of the same speaker as the last reads as part of the
    /// same turn, as with [`Message::continued`].
    pub fn message(mut self, mut message: Message) -> Self {
        message.continued |= self.last == Some(message.from);
        self.last = Some(message.from);
        self.children.push(message.into_any_element());
        self
    }

    /// Adds many messages, each as [`message`](Self::message) does.
    pub fn messages(self, messages: impl IntoIterator<Item = Message>) -> Self {
        messages.into_iter().fold(self, Self::message)
    }
}

/// For what stands between messages, such as a [`MessageMarker`].
impl ParentElement for MessageGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        for element in elements {
            self.children.push(element);
            self.last = None;
        }
    }
}

impl Styled for MessageGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for MessageGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut group = div()
            .flex()
            .flex_col()
            .w_full()
            .map(|this| match self.spacing {
                MessageSpacing::Compact => this.gap_1p5(),
                MessageSpacing::Default => this.gap_4(),
            })
            .children(self.children);
        group.style().refine(&self.style);
        group
    }
}

/// A round picture or icon beside a message. Icons in it are usually 14px, `.size_3p5()`.
///
/// ```
/// # use beui::{message::MessageAvatar, prelude::*};
/// MessageAvatar::new().child(lucide::BOT.size_3p5());
/// ```
#[derive(IntoElement, Default)]
pub struct MessageAvatar {
    hidden: bool,
    image: Option<ImageSource>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl MessageAvatar {
    /// An empty circle of 28px in the muted color. Give it an [`image`](Self::image), or an icon or
    /// initials as a child.
    pub fn new() -> Self {
        Self::default()
    }

    /// Keeps its place but shows nothing, so that messages of one turn stay in line.
    pub fn hidden(mut self, hidden: bool) -> Self {
        self.hidden = hidden;
        self
    }

    /// A picture that fills the circle.
    pub fn image(mut self, image: impl Into<ImageSource>) -> Self {
        self.image = Some(image.into());
        self
    }
}

impl ParentElement for MessageAvatar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for MessageAvatar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for MessageAvatar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *cx.theme();
        let mut avatar = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size_7()
            .rounded_full()
            .bg(theme.muted)
            .type_xs()
            .medium()
            .text_color(theme.muted_foreground);
        avatar.style().refine(&self.style);
        if self.hidden {
            return avatar.invisible();
        }
        let image = self.image.map(|image| {
            img(image)
                .size_full()
                .rounded_full()
                .object_fit(ObjectFit::Cover)
        });
        avatar.children(image).children(self.children)
    }
}

/// Defines a part of a message that lines its children up on the message's side.
macro_rules! part {
    ($(#[$doc:meta])* $name:ident, |$end:ident, $theme:ident| $element:expr) => {
        $(#[$doc])*
        #[derive(IntoElement, Default)]
        pub struct $name {
            children: Vec<AnyElement>,
            style: StyleRefinement,
        }

        impl $name {
            /// Starts out empty. It shows the children it is given.
            pub fn new() -> Self {
                Self::default()
            }
        }

        impl ParentElement for $name {
            fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
                self.children.extend(elements);
            }
        }

        impl Styled for $name {
            fn style(&mut self) -> &mut StyleRefinement {
                &mut self.style
            }
        }

        impl RenderOnce for $name {
            fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
                let ($end, $theme) = (at_end(), *cx.theme());
                let mut part: gpui::Div = $element;
                part.style().refine(&self.style);
                part.children(self.children)
            }
        }
    };
}

part! {
    /// The column beside the avatar: a header, one or more bubbles, and a footer.
    MessageContent, |end, _theme| div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap_1p5()
        .map(|this| if end { this.items_end() } else { this.items_start() })
}

part! {
    /// Small text over a bubble, such as the speaker's name and the time.
    MessageHeader, |end, theme| div()
        .flex()
        .items_center()
        .when(end, |this| this.justify_end())
        .gap_1p5()
        .type_px(11., 11.)
        .text_color(theme.muted_foreground)
}

part! {
    /// Small text under a bubble, such as whether it was delivered.
    MessageFooter, |end, theme| div()
        .flex()
        .items_center()
        .when(end, |this| this.justify_end())
        .min_h_5()
        // One line is a quarter of a pixel off the grid, which GPUI and Chrome round apart.
        .pt(px(0.5))
        .gap_1()
        .type_ratio(11.)
        .text_color(theme.muted_foreground)
}

part! {
    /// A note between messages, such as a date.
    MessageMarker, |_end, theme| div()
        .flex()
        .items_center()
        .mx_auto()
        .max_w(gpui::relative(0.88))
        .gap_1p5()
        // Half a line's height: one line reads as a pill, and more get rounded corners.
        .rounded(px(12.))
        .bg(alpha(theme.muted, 0.7))
        .px_2p5()
        .py_1()
        .text_center()
        .type_xs()
        .text_color(theme.muted_foreground)
}

/// Three dots that bob while a reply is on its way.
///
/// ```
/// # use beui::message::MessageTyping;
/// MessageTyping::new("typing");
/// ```
#[derive(IntoElement)]
pub struct MessageTyping {
    id: ElementId,
    label: SharedString,
}

impl MessageTyping {
    /// Three small dots in the text color, for a bubble or a row of their own. `id` is unique among
    /// its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "Responding".into(),
        }
    }

    /// What assistive technology reads for the dots. "Responding" by default.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
}

const TYPING_SECONDS: f64 = 1.05;

/// The opacity and the height of a typing dot, `seconds` after the first one set off.
fn dot(index: usize, seconds: f64) -> (f32, f32) {
    let seconds = (seconds - index as f64 * 0.14).max(0.);
    let progress = (seconds / TYPING_SECONDS).fract() as f32;
    // The browser plays the opacity, and eases it once over all of its frames.
    let eased = Ease::OUT.at(progress);
    (
        motion::keyframes(&[0.28, 0.85, 0.28], &[], Ease::LINEAR, eased),
        motion::keyframes(&[0., -2., 0.], &[], Ease::OUT, progress),
    )
}

impl RenderOnce for MessageTyping {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = window.text_style().color;
        let still = motion::reduced_motion(cx);
        let seconds = if still {
            0.
        } else {
            window.with_id(self.id.clone(), |window| {
                motion::elapsed_exact("bob", (), Some(0.), window, cx)
            })
        };
        let dots = (0..3).map(|index| {
            let (opacity, y) = if still {
                (0.45, 0.)
            } else {
                dot(index, seconds)
            };
            div()
                .relative()
                .top(px(y))
                .size_1()
                .rounded_full()
                .bg(alpha(color, opacity))
        });
        let row = div()
            .id(self.id)
            .role(Role::Image)
            .aria_label(self.label)
            .flex()
            .items_center()
            .h(px(25.))
            // Chrome stands the row of dots on the baseline of its line of text.
            .pt(px(5.))
            .gap_1()
            .children(dots);
        in_sight(!still, row)
    }
}
