//! The translation layer in front of ffmpeg, and the only code in assembly that knows its arguments or reads its output.
//!
//! The rest of assembly speaks in frames, clips and outputs; ffmpeg's command lines stay in here, and its failures come out as
//! `AssemblyError`s. ffmpeg is the copy installed on `PATH`: kinesmith never ships or downloads it.

use std::{
    collections::HashSet,
    ffi::OsStr,
    io::ErrorKind,
    process::{Command, Output},
};

pub use self::{
    master::{MASTER_ENCODERS, encode_master},
    narration_track::make_narration_track,
    web::{WEB_ENCODERS, encode_mp4, encode_webm},
};
use crate::AssemblyError;

mod colour;
mod master;
mod narration_track;
mod poster;
#[cfg(test)]
mod testing;
mod web;

pub use poster::poster;

/// Given to every run, so that ffmpeg never waits on input, overwrites what it writes, and prints nothing on stderr but its errors.
const QUIET: [&str; 5] = ["-hide_banner", "-nostdin", "-loglevel", "error", "-y"];

/// What `ffmpeg -encoders` prints on the line between its key and its list of encoders.
const LIST_START: &str = "------";

/// Checks that the installed ffmpeg has every encoder in `needs`, each paired with the output that needs it. Running ffmpeg once, it
/// reports the first encoder missing.
pub fn check_encoders(needs: &[(&'static str, &'static str)]) -> Result<(), AssemblyError> {
    let listing = run(["-encoders"])?;
    let installed = encoders(&listing);
    needs
        .iter()
        .find(|(encoder, _)| !installed.contains(encoder))
        .map_or(Ok(()), |&(encoder, output)| Err(AssemblyError::EncoderMissing { encoder, output }))
}

/// Runs ffmpeg with `args`, without a shell, and returns what it printed on stdout.
pub(crate) fn run<I, S>(args: I) -> Result<String, AssemblyError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let output = Command::new("ffmpeg").args(QUIET).args(args).output().map_err(|e| match e.kind() {
        ErrorKind::NotFound => AssemblyError::FfmpegNotFound,
        _ => AssemblyError::FfmpegFailed {
            reason: format!("can't start ffmpeg: {e}"),
        },
    })?;
    match output.status.success() {
        true => Ok(String::from_utf8_lossy(&output.stdout).into_owned()),
        false => Err(AssemblyError::FfmpegFailed { reason: failure(&output) }),
    }
}

/// The last non-empty line of ffmpeg's stderr, or how it exited if it printed nothing.
fn failure(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr)
        .lines()
        .map(str::trim)
        .rfind(|line| !line.is_empty())
        .map_or_else(|| output.status.to_string(), str::to_owned)
}

/// The names of the encoders in `listing`, the text `ffmpeg -encoders` prints: after its key, one encoder a line, as flags then name.
fn encoders(listing: &str) -> HashSet<&str> {
    listing
        .lines()
        .skip_while(|line| line.trim() != LIST_START)
        .skip(1)
        .filter_map(|line| line.split_whitespace().nth(1))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const LISTING: &str = include_str!("../tests/fixtures/encoders.txt");

    #[test]
    fn the_listing_names_its_encoders() {
        let found = encoders(LISTING);
        assert!(found.contains("libx264"));
        assert!(found.contains("libopus"));
        assert!(!found.contains("libfoo"));
    }

    #[test]
    fn an_unknown_filter_fails_with_ffmpegs_last_line() {
        let failed = run(["-f", "lavfi", "-i", "nullsrc", "-vf", "nosuchfilter", "-f", "null", "-"]);
        assert_eq!(
            failed,
            Err(AssemblyError::FfmpegFailed {
                reason: "Error opening output files: Filter not found".to_owned()
            })
        );
    }

    #[test]
    fn the_installed_ffmpeg_has_libx264_and_aac() {
        assert_eq!(check_encoders(&[("libx264", "master"), ("aac", "master")]), Ok(()));
    }
}
