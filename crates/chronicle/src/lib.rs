//! Chronicle: loads a chronicle into a model that is valid by construction, or reports every fault in it with its line number.

mod fault;
mod header;
mod ids;

pub use fault::ChronicleFault;
pub use header::{Actor, Conversation, Header};
pub use ids::{ActorId, ConversationId, EventId};
