//! A problem found while checking a storyboard, placed by its scene and field.

/// A problem in a storyboard, in words the file's writer understands. The message says where it is: the scene's 1-based number and
/// kind with the field, or, for the top level and for TOML syntax, the line.
#[derive(Debug)]
pub struct StoryboardFault {
    pub message: String,
}

impl StoryboardFault {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self { message: message.into() }
    }

    pub(crate) fn at_line(line: usize, message: &str) -> Self {
        Self::new(format!("line {line}: {message}"))
    }

    /// A fault in the scene of this 1-based `number`, whose `kind` is given when the scene names one.
    pub(crate) fn in_scene(number: usize, kind: Option<&str>, message: &str) -> Self {
        match kind {
            Some(kind) => Self::new(format!("scene {number} ({kind}): {message}")),
            None => Self::new(format!("scene {number}: {message}")),
        }
    }
}
