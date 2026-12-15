//! A problem found while checking a chronicle, placed by its line number.

use std::fmt;

/// A problem in a chronicle: the line it is on, and what is wrong, in words the file's writer understands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChronicleFault {
    pub line: usize,
    pub message: String,
}

impl ChronicleFault {
    pub fn new(line: usize, message: impl Into<String>) -> Self {
        Self {
            line,
            message: message.into(),
        }
    }
}

impl fmt::Display for ChronicleFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

/// serde_json ends its messages with a position inside the JSON text; a fault already names the line.
pub(crate) fn without_position(error: &serde_json::Error) -> String {
    let message = error.to_string();
    let position = format!(" at line {} column {}", error.line(), error.column());
    message.strip_suffix(&position).unwrap_or(&message).to_string()
}
