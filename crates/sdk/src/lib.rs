//! SDK: lets a recorder written in Rust write a chronicle. It writes what the recorder hands it; it does not record.

mod event;
mod header;
mod streamer;

pub use event::{Edit, Event, File, Marker, Message, Poll, PollAnswer, Redaction, Terminal, ToolCall, Typing};
pub use header::{Actor, Header};
pub use streamer::{ChronicleStreamer, FaultPolicy, StreamError};
