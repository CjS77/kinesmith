//! A problem found while building a running order, placed by its scene.

/// A problem in a running order, in words the storyboard's writer understands. The message says where it is: the scene's 1-based
/// number and kind.
#[derive(Debug)]
pub struct RunningOrderFault {
    pub message: String,
}

impl RunningOrderFault {
    /// A fault in the scene of this 1-based `number`, of this `kind`.
    pub(crate) fn in_scene(number: usize, kind: &str, message: &str) -> Self {
        Self {
            message: format!("scene {number} ({kind}): {message}"),
        }
    }
}
