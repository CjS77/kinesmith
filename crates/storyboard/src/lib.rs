//! Storyboard: loads a storyboard and checks it, by itself, against its chronicle and against the files it names, reporting every fault
//! with its scene and field.

mod anchors;
mod check;
mod disk;
mod fault;
mod not_drawn_yet;
pub mod scene;
mod storyboard;
mod storyboard_json;
pub mod transition;
mod whole_storyboard;

pub use anchors::left_out_conversation;
pub use check::{Report, check};
pub use disk::FilesOnDisk;
pub use fault::StoryboardFault;
pub use storyboard::{Layout, MusicCue, Pace, Storyboard};
pub use storyboard_json::{shown_pages, storyboard_json};
