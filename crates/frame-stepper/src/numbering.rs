//! Frame numbering: which video time each frame shows, and which frames a print or a span of it holds. Pure arithmetic, apart from
//! Chrome.

use std::ops::Range;

use kinesmith_running_order::{Length, VideoTime};

/// Frames to a second of video time.
const FRAMES_PER_SECOND: f64 = 30.0;

/// The video time frame `n` shows: `n / 30`.
pub(crate) fn frame_time(n: u64) -> VideoTime {
    VideoTime::try_from(n as f64 / FRAMES_PER_SECOND).expect("a frame number is zero or more")
}

/// The numbers of the frames whose video time falls in `span`, `[from, to)`, or in the whole print when there is no span. The range
/// never runs backwards: a span that ends before it starts, or lies past the print's end, holds no frames.
pub(crate) fn frames_in(length: Length, span: Option<Range<VideoTime>>) -> Range<u64> {
    let count = frames_before(length.seconds());
    span.map_or(0..count, |span| {
        let start = frames_before(span.start.seconds()).min(count);
        start..frames_before(span.end.seconds()).clamp(start, count)
    })
}

/// How many frames show a video time before `seconds`: `ceil(seconds × 30)`, with the product rounded to 1e-6 first so that float
/// error can't add a frame (8.0 s gives 240, not 241).
fn frames_before(seconds: f64) -> u64 {
    ((seconds * FRAMES_PER_SECOND * 1e6).round() / 1e6).ceil() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn length(seconds: f64) -> Length {
        Length::try_from(seconds).unwrap()
    }

    fn time(seconds: f64) -> VideoTime {
        VideoTime::try_from(seconds).unwrap()
    }

    #[test]
    fn a_print_of_8_seconds_has_240_frames() {
        assert_eq!(frames_in(length(8.0), None), 0..240);
    }

    #[test]
    fn a_print_of_a_tenth_of_a_second_has_3_frames() {
        assert_eq!(frames_in(length(0.1), None), 0..3);
    }

    #[test]
    fn the_span_from_1_to_2_seconds_holds_frames_30_to_59() {
        assert_eq!(frames_in(length(8.0), Some(time(1.0)..time(2.0))), 30..60);
    }

    #[test]
    fn float_drift_in_the_length_adds_no_frame() {
        assert_eq!(frames_in(length(0.4 + 0.8), None), 0..36);
    }

    #[test]
    fn a_span_that_ends_before_it_starts_holds_no_frames() {
        assert!(frames_in(length(8.0), Some(time(2.0)..time(1.0))).is_empty());
    }

    #[test]
    fn a_span_past_the_print_s_end_holds_no_frames() {
        assert!(frames_in(length(8.0), Some(time(9.0)..time(10.0))).is_empty());
    }

    #[test]
    fn frame_n_shows_n_thirtieths_of_a_second() {
        assert_eq!(frame_time(45), time(1.5));
    }
}
