//! The print's thumbnail and poster: both show the frame at the running order's thumbnail time.

use std::{fs, io, path::Path};

use kinesmith_running_order::{RunningOrder, VideoTime};

use crate::{AssemblyError, ffmpeg};

/// Frames a second of video.
const FPS: f64 = 30.0;

/// The number of the frame showing the thumbnail, or `None` when no scene sets `thumbnail_s`, so the print has no thumbnail or poster.
pub fn thumbnail_frame(order: &RunningOrder) -> Option<u64> {
    order.thumbnail().map(frame_at)
}

/// The frame showing video time `t`: `floor(t × 30)`, with `t × 30` first rounded to 1e-6 so that a time on a frame's boundary lands
/// on that frame.
fn frame_at(t: VideoTime) -> u64 {
    let exact = (t.seconds() * FPS * 1e6).round() / 1e6;
    exact.floor() as u64
}

/// Writes the thumbnail: the frame's PNG, copied, as it is already full size.
pub fn write_thumbnail(frame: &Path, thumbnail: &Path) -> io::Result<()> {
    fs::copy(frame, thumbnail).map(|_| ())
}

/// Writes the web output's poster: the frame's PNG scaled to 1920x1080 and written as a JPEG.
pub fn write_poster(frame: &Path, poster: &Path) -> Result<(), AssemblyError> {
    ffmpeg::poster(frame, poster)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(seconds: f64) -> u64 {
        frame_at(VideoTime::try_from(seconds).unwrap())
    }

    #[test]
    fn two_seconds_is_frame_60() {
        assert_eq!(frame(2.0), 60);
    }

    #[test]
    fn a_time_inside_a_frame_rounds_down_to_it() {
        assert_eq!(frame(2.02), 60);
    }
}
