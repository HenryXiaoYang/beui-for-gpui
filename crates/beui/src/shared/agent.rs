//! Pieces of the agent components: icon swaps, disclosures, highlighted code and resizing frames.

mod code;
mod disclosure;
mod icon_swap;
mod message_side;
mod open;
mod resize_frame;
#[cfg(test)]
pub(crate) mod stage;

pub use code::CodeLanguage;
pub use message_side::MessageSide;

pub(crate) use code::{AgentCode, CodeLine, code_line, highlight};
pub(crate) use disclosure::Disclosure;
pub(crate) use icon_swap::{icon_swap, spinner};
pub(crate) use message_side::{message_side, with_message_side};
pub(crate) use open::{OnCopy, OnOpenChange, Openness, Toggle, copy_state};
pub(crate) use resize_frame::ResizeFrame;
