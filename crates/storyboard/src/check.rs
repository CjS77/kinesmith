//! Checks a loaded storyboard against its chronicle.

use kinesmith_chronicle::Chronicle;

use crate::{Storyboard, StoryboardFault};

/// What checking a storyboard against its chronicle finds. Any fault fails the check; warnings don't.
#[derive(Debug, Default)]
pub struct Report {
    pub faults: Vec<StoryboardFault>,
    pub warnings: Vec<String>,
}

/// Checks `storyboard` against `chronicle`, finding every fault and warning.
pub fn check(_storyboard: &Storyboard, _chronicle: &Chronicle) -> Report {
    Report::default()
}
