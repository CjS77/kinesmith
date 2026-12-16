//! Running order: works out the timing of one print from a checked chronicle and storyboard and each clip's length, as pure logic with no
//! I/O.

mod pacing;

pub use pacing::{PacedTimeline, Skip, pace};
