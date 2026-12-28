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
mod scrolled_row;
mod scroller;
#[cfg(test)]
pub(crate) mod stage;

pub use code::CodeLanguage;
pub use flow::ResponseText;
pub use message_side::MessageSide;

#[cfg(feature = "tooltip")]
pub(crate) use action::{Action, copy_button};
#[cfg(test)]
pub(crate) use code::tests::COLORED;
pub(crate) use code::{AgentCode, CodeLine, finished, highlight, highlight_some, use_highlighted};
pub(crate) use disclosure::Disclosure;
pub(crate) use flow::Flow;
pub(crate) use glide::{Origin, gliding};
pub(crate) use icon_swap::{icon_swap, spinner};
pub(crate) use message_side::{MessageContext, message_context, with_message_context};
pub(crate) use open::{OnCopy, Openness, Toggle, copy_state};
pub(crate) use resize_frame::ResizeFrame;
pub(crate) use rows::CodeRows;
pub(crate) use scrolled_row::{ScrolledRow, settled, use_lasting_state};
pub(crate) use scroller::scroller;
