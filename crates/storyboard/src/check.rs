//! Checks a loaded storyboard against its chronicle.

use kinesmith_chronicle::Chronicle;

use crate::{FilesOnDisk, Storyboard, StoryboardFault, anchors, disk::file_faults, not_drawn_yet, whole_storyboard};

/// What checking a storyboard against its chronicle finds. Any fault fails the check; warnings don't.
#[derive(Debug, Default)]
pub struct Report {
    pub faults: Vec<StoryboardFault>,
    pub warnings: Vec<String>,
}

/// Checks `storyboard` against `chronicle` and against `files`, what is on disk of the files it names, finding every fault and warning.
pub fn check(storyboard: &Storyboard, chronicle: &Chronicle, files: &FilesOnDisk) -> Report {
    Report {
        faults: whole_storyboard::faults(storyboard)
            .into_iter()
            .chain(anchors::check(storyboard, chronicle))
            .chain(file_faults(storyboard, files))
            .chain(not_drawn_yet::faults(storyboard))
            .collect(),
        warnings: whole_storyboard::warnings(storyboard),
    }
}
