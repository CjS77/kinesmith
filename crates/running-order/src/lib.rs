//! Running order: works out the timing of one print from a checked chronicle and storyboard and each clip's length, as pure logic with no
//! I/O.

mod fault;
mod pacing;
mod running_order;
mod running_order_json;
mod scene_events;
mod scene_length;
mod transition_window;
mod video_time;

pub use fault::RunningOrderFault;
/// The storyboard's span of video time, which a running order's lengths are given in.
pub use kinesmith_storyboard::transition::Length;
pub use pacing::{COMPOSING_LENGTH_S, PacedTimeline, Skip, make_room_for_composing, pace};
pub use running_order::{RunningOrder, SceneTiming, TimedChapter, TimedEvent, TimedSkip};
pub use scene_events::scene_events;
pub use scene_length::scene_length;
pub use transition_window::TransitionWindow;
pub use video_time::VideoTime;
