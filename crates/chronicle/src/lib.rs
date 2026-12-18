//! Chronicle: loads a chronicle into a model that is valid by construction, or reports every fault in it with its line number.

mod asset;
mod chronicle;
mod chronicle_time;
mod event;
mod fault;
mod header;
mod ids;
mod rules;

pub use chronicle::Chronicle;
pub use chronicle_time::ChronicleTime;
pub use event::{Edit, Event, EventKind, File, Marker, Message, Poll, PollAnswer, Reaction, Redaction, Terminal, ToolCall, Typing};
pub use fault::ChronicleFault;
pub use header::{Actor, Conversation, Header};
pub use ids::{ActorId, ConversationId, EventId};
pub use rules::ChronicleContext;
