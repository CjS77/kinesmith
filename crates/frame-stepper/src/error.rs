//! Why the frame stepper couldn't capture a frame. These are errors, not faults: running kinesmith went wrong, rather than a check
//! finding something wrong in a chronicle or storyboard.

use std::fmt;

/// Why the player couldn't be opened in Chrome, or a frame couldn't be captured.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameStepperError {
    /// None of the names Chrome goes by is on `PATH`; `tried` lists them.
    ChromeNotFound { tried: &'static [&'static str] },
    /// Chrome exited, or the frame stepper couldn't reach it or understand its answer.
    ChromeFailed { reason: String },
    /// The player's page couldn't be opened, or its `ready` or `draw` rejected or threw. `message` is the page's own.
    PageError { message: String },
    /// A frame's PNG couldn't be written to `path`.
    WriteFailed { path: String, reason: String },
}

impl fmt::Display for FrameStepperError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ChromeNotFound { tried } => write!(f, "can't find Chrome: none of {} is on PATH", tried.join(", ")),
            Self::ChromeFailed { reason } => write!(f, "Chrome failed: {reason}"),
            Self::PageError { message } => write!(f, "the player reported an error: {message}"),
            Self::WriteFailed { path, reason } => write!(f, "can't write the frame {path}: {reason}"),
        }
    }
}

impl std::error::Error for FrameStepperError {}
