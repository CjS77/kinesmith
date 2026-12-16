//! Pacing: cutting each wait longer than the idle limit down to it, keeping a skip for each cut.

use kinesmith_chronicle::ChronicleTime;
use kinesmith_storyboard::transition::Length;

/// A wait cut down to the idle limit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skip {
    /// Where the shortened wait starts, as an offset from the first event.
    pub at: Length,
    /// The chronicle time that really passed, for the skip chip.
    pub passed_s: f64,
}

/// A run of events after pacing: each event's offset from the first event, in order, and the skips.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PacedTimeline {
    offsets: Vec<Length>,
    skips: Vec<Skip>,
}

impl PacedTimeline {
    pub fn offsets(&self) -> &[Length] {
        &self.offsets
    }

    pub fn skips(&self) -> &[Skip] {
        &self.skips
    }

    /// Adds the next event, `wait_s` after the last and `offset_s` after the first in chronicle time, with `cut_s` cut so far.
    fn after(mut self, wait_s: f64, offset_s: f64, cut_s: f64, idle_limit_s: Option<f64>) -> (Self, f64) {
        let cut_now_s = idle_limit_s
            .filter(|&limit_s| wait_s > limit_s)
            .map_or(0.0, |limit_s| wait_s - limit_s);
        if cut_now_s > 0.0 {
            let at = *self.offsets.last().expect("a paced timeline starts with its first event");
            self.skips.push(Skip { at, passed_s: wait_s });
        }
        let cut_s = cut_s + cut_now_s;
        self.offsets.push(length(offset_s - cut_s));
        (self, cut_s)
    }
}

/// Paces events, given their chronicle times in order: every wait longer than `idle_limit_s` is cut down to it. With no idle limit,
/// nothing is skipped.
pub fn pace(times: &[ChronicleTime], idle_limit_s: Option<f64>) -> PacedTimeline {
    let Some(first) = times.first() else {
        return PacedTimeline::default();
    };
    let start = PacedTimeline {
        offsets: vec![Length::default()],
        skips: Vec::new(),
    };
    let (timeline, _) = times.windows(2).fold((start, 0.0), |(timeline, cut_s), pair| {
        let wait_s = pair[1].seconds() - pair[0].seconds();
        let offset_s = pair[1].seconds() - first.seconds();
        timeline.after(wait_s, offset_s, cut_s, idle_limit_s)
    });
    timeline
}

fn length(seconds: f64) -> Length {
    Length::try_from(seconds).expect("events in chronicle order are never before the first")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn times(seconds: &[f64]) -> Vec<ChronicleTime> {
        seconds.iter().map(|&s| ChronicleTime::try_from(s).unwrap()).collect()
    }

    fn offsets(timeline: &PacedTimeline) -> Vec<f64> {
        timeline.offsets().iter().map(|offset| offset.seconds()).collect()
    }

    fn skip(at: f64, passed_s: f64) -> Skip {
        Skip { at: length(at), passed_s }
    }

    #[test]
    fn no_limit_keeps_the_chronicle_times_less_the_first() {
        let timeline = pace(&times(&[10.0, 12.5, 400.0]), None);
        assert_eq!(offsets(&timeline), [0.0, 2.5, 390.0]);
        assert!(timeline.skips().is_empty());
    }

    #[test]
    fn waits_under_and_equal_to_the_limit_are_kept() {
        let timeline = pace(&times(&[0.0, 1.5, 3.5]), Some(2.0));
        assert_eq!(offsets(&timeline), [0.0, 1.5, 3.5]);
        assert!(timeline.skips().is_empty());
    }

    #[test]
    fn a_wait_over_the_limit_is_cut_to_it() {
        let timeline = pace(&times(&[0.0, 1.0, 11.0, 12.0]), Some(2.0));
        assert_eq!(offsets(&timeline), [0.0, 1.0, 3.0, 4.0]);
        assert_eq!(timeline.skips(), [skip(1.0, 10.0)]);
    }

    #[test]
    fn two_skips_in_a_row() {
        let timeline = pace(&times(&[0.0, 5.0, 15.0]), Some(2.0));
        assert_eq!(offsets(&timeline), [0.0, 2.0, 4.0]);
        assert_eq!(timeline.skips(), [skip(0.0, 5.0), skip(2.0, 10.0)]);
    }

    #[test]
    fn a_single_event_sits_at_zero() {
        let timeline = pace(&times(&[42.0]), Some(2.0));
        assert_eq!(offsets(&timeline), [0.0]);
        assert!(timeline.skips().is_empty());
    }

    #[test]
    fn ua_5_waits_are_cut_to_two_seconds() {
        let timeline = pace(&times(&[0.0, 17.5, 299.9]), Some(2.0));
        assert_eq!(offsets(&timeline), [0.0, 2.0, 4.0]);
        let skips = timeline.skips();
        assert_eq!(skips.iter().map(|skip| skip.at.seconds()).collect::<Vec<_>>(), [0.0, 2.0]);
        assert_eq!(skips[0].passed_s, 17.5);
        assert!((skips[1].passed_s - 282.4).abs() < 1e-9);
    }
}
