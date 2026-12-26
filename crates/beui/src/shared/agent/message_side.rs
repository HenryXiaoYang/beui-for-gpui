use super::ambient::provide;
use crate::prelude::*;
use std::cell::RefCell;

/// Which side of a conversation a message is on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MessageSide {
    /// On the left: the other side, such as the assistant.
    #[default]
    Start,
    /// On the right: the user of the app.
    End,
}

/// What a message tells the bubbles and parts in it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct MessageContext {
    pub(crate) side: Option<MessageSide>,
    /// It follows one of the same speaker.
    pub(crate) continued: bool,
}

thread_local! {
    static MESSAGE: RefCell<MessageContext> = RefCell::default();
}

/// The message around the element being rendered.
pub(crate) fn message_context() -> MessageContext {
    MESSAGE.with_borrow(|message| *message)
}

pub(crate) fn with_message_context(
    context: MessageContext,
    child: impl IntoElement,
) -> impl IntoElement {
    provide(&MESSAGE, context, child)
}
