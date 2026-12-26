//! Pieces of the agent components: icon swaps, disclosures, highlighted code and resizing frames.

#[cfg(feature = "tooltip")]
mod action;
mod code;
mod disclosure;
mod flow;
mod glide;
mod icon_swap;
mod message_side;
mod open;
mod resize_frame;
mod rows;
mod scroller;
#[cfg(test)]
pub(crate) mod stage;

pub use code::CodeLanguage;
pub use flow::ResponseText;
pub use message_side::MessageSide;

#[cfg(feature = "tooltip")]
pub(crate) use action::Action;
pub(crate) use code::{AgentCode, CodeLine, code_line, highlight};
pub(crate) use disclosure::Disclosure;
pub(crate) use flow::Flow;
pub(crate) use glide::{Origin, gliding};
pub(crate) use icon_swap::{icon_swap, spinner};
pub(crate) use message_side::{message_side, with_message_side};
pub(crate) use open::{OnCopy, OnOpenChange, Openness, Toggle, copy_state};
pub(crate) use resize_frame::ResizeFrame;
pub(crate) use rows::CodeRows;
pub(crate) use scroller::scroller;
