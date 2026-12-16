//! Running order: works out the timing of one print from a checked chronicle and storyboard and each clip's length, as pure logic with no
//! I/O.

mod pacing;
mod scene_events;

pub use pacing::{PacedTimeline, Skip, pace};
pub use scene_events::scene_events;
