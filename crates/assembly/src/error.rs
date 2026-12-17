//! Why assembly couldn't encode the print's outputs. These are errors, not faults: running kinesmith went wrong, rather than a check
//! finding something wrong in a chronicle or storyboard.

use std::fmt;

/// Why ffmpeg couldn't be run, or couldn't do what assembly asked of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssemblyError {
    /// `ffmpeg` is not on `PATH`.
    FfmpegNotFound,
    /// ffmpeg exited non-zero; `reason` is the last non-empty line of its stderr.
    FfmpegFailed { reason: String },
    /// The installed ffmpeg has no `encoder`, and `output` needs it.
    EncoderMissing { encoder: &'static str, output: &'static str },
}

impl fmt::Display for AssemblyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FfmpegNotFound => write!(f, "can't find ffmpeg: it is not on PATH"),
            Self::FfmpegFailed { reason } => write!(f, "ffmpeg failed: {reason}"),
            Self::EncoderMissing { encoder, output } => {
                write!(f, "the installed ffmpeg has no {encoder} encoder, which the {output} output needs")
            }
        }
    }
}

impl std::error::Error for AssemblyError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_encoder_names_the_encoder_and_the_output() {
        let missing = AssemblyError::EncoderMissing {
            encoder: "libsvtav1",
            output: "web WebM",
        };
        assert_eq!(
            missing.to_string(),
            "the installed ffmpeg has no libsvtav1 encoder, which the web WebM output needs"
        );
    }
}
