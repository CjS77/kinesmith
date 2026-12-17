//! SDK: lets a recorder written in Rust write a chronicle. It writes what the recorder hands it; it does not record.

mod event;
mod header;

pub use event::{Edit, Event, File, Marker, Message, Poll, PollAnswer, Redaction, Terminal, ToolCall, Typing};
pub use header::{Actor, Header};
