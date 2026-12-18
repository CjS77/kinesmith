//! SDK: lets a recorder written in Rust write a chronicle. It writes what the recorder hands it; it does not record.
//!
//! A recorder starts a [`ChronicleStreamer`] with the chronicle's [`Header`], then adds each [`Event`] as it happens. The streamer
//! checks every line as `kinesmith check` would, so a recorder learns of a fault while it can still do something about it.
//!
//! ```no_run
//! use std::fs::File;
//!
//! use kinesmith_sdk::{
//!     Actor, ChronicleStreamer, Header, Marker, Message, Poll, PollAnswer, StreamError,
//! };
//!
//! fn main() -> Result<(), StreamError> {
//!     let header = Header::new("Hello, chronicle", None)
//!         .time_zone("Europe/Lisbon")
//!         .actor("rita", Actor::named("Rita"))
//!         .actor("sam", Actor::named("Sam"));
//!     let log = File::create("hello.chronicle.faults.jsonl")?;
//!     let mut streamer =
//!         ChronicleStreamer::start(header, File::create("hello.chronicle.jsonl")?)?
//!             .fault_log(log);
//!     streamer.add_at(0.0, Marker::new("intro").label("Introductions"))?;
//!     streamer.add_at(
//!         1.0,
//!         Message::new("rita", "Hi Sam, shall we ship today?").id("turn-1"),
//!     )?;
//!     streamer.add_at(
//!         4.5,
//!         Message::new("sam", "Let's ask the team.")
//!             .id("turn-1.reply")
//!             .reply_to("turn-1"),
//!     )?;
//!     streamer.add_at(
//!         6.0,
//!         Poll::new("ship-poll", "sam", "Ship today?", ["Yes", "No"]),
//!     )?;
//!     streamer.add_at(9.0, PollAnswer::new("rita", "ship-poll", "Yes"))?;
//!     Ok(streamer.finish()?)
//! }
//! ```
//!
//! The same program is `examples/hello_chronicle.rs`.
//!
//! A recorder that replays logs, whose events arrive out of time order and name actors it learns of as it reads, uses a
//! [`ChronicleBuilder`] instead. The builder holds the header and every event in memory, takes actors and conversations until the
//! end, and at [`finish`](ChronicleBuilder::finish) writes the events sorted by `t` through a streamer, with the same checks.
//!
//! # Fault policies
//!
//! What the streamer does with a faulty event is its [`FaultPolicy`]:
//!
//! | Policy                                | The faulty event                                                        |
//! |---------------------------------------|-------------------------------------------------------------------------|
//! | [`Keep`](FaultPolicy::Keep) (default) | is written as submitted, as `kinesmith check` would treat it in a file  |
//! | [`Replace`](FaultPolicy::Replace)     | is replaced by a `fault-<line>` marker, and streaming carries on        |
//! | [`Abort`](FaultPolicy::Abort)         | is not written; the streamer returns its faults and writes nothing more |
//!
//! A reference to a source key no earlier event has is one such fault, unless the [`UnknownSourceKeyPolicy`] is
//! [`Drop`](UnknownSourceKeyPolicy::Drop): then the reference is left out, and the fault log notes it as `dropped`.
//!
//! # Things to know
//!
//! - **Call [`finish`](ChronicleStreamer::finish) at the end.** Events are buffered, not flushed one by one, so a crash can lose the last
//!   few kilobytes of the chronicle and leave its last line cut short.
//! - **The header comes first.** Every actor and conversation must be named in it before streaming begins. A [`ChronicleBuilder`] takes
//!   them until [`finish`](ChronicleBuilder::finish).
//! - **Ids are the recorder's to choose.** Name them for their place in the session (`turn-2`, `turn-2.reply`), not after the source
//!   system's ids, so a storyboard keeps working over a new recording (chronicle §1.4). Don't start an id with `fault-`: that prefix is the
//!   streamer's, for placeholders (chronicle §1.5).

mod assets;
mod builder;
mod event;
mod header;
mod sources;
mod streamer;

pub use assets::Assets;
pub use builder::ChronicleBuilder;
pub use event::{Edit, Event, File, Marker, Message, Poll, PollAnswer, Reaction, Redaction, Terminal, ToolCall, Typing};
pub use header::{Actor, Header};
pub use streamer::{ChronicleStreamer, FaultPolicy, StreamError, UnknownSourceKeyPolicy};
