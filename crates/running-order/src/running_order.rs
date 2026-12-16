//! The running order: the scenes of one print end to end in video time.

use kinesmith_chronicle::{Chronicle, ChronicleTime};
use kinesmith_storyboard::{
    Pace, Storyboard,
    scene::{Scene, SceneKind},
    transition::Length,
};

use crate::{VideoTime, scene_length, scene_length::paced_events};

/// The timing of one print: each scene's timing in storyboard order, the print's length and the chronicle's duration.
#[derive(Debug, Clone, PartialEq)]
pub struct RunningOrder {
    scenes: Vec<SceneTiming>,
    length: Length,
    duration: ChronicleTime,
}

/// One scene's part of the running order.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneTiming {
    start: VideoTime,
    end: VideoTime,
    events: Vec<TimedEvent>,
    skips: Vec<TimedSkip>,
    narration_start: Option<VideoTime>,
}

/// One of a `chat` or `mail` scene's events in video time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimedEvent {
    line: usize,
    at: VideoTime,
}

/// One of a `chat` or `mail` scene's skips in video time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimedSkip {
    at: VideoTime,
    passed_s: f64,
}

impl RunningOrder {
    /// Puts the storyboard's scenes end to end from video time zero. `clips` holds one narration clip length per scene, in order,
    /// `None` where a scene has no clip.
    ///
    /// # Panics
    /// If `clips` does not hold exactly one entry per scene.
    pub fn new(chronicle: &Chronicle, storyboard: &Storyboard, clips: &[Option<Length>]) -> Self {
        let scene_count = storyboard.scenes().len();
        assert_eq!(
            clips.len(),
            scene_count,
            "one clip length per scene: {} clip lengths for {scene_count} scenes",
            clips.len()
        );
        let scenes: Vec<_> = storyboard
            .scenes()
            .iter()
            .zip(clips)
            .scan(VideoTime::default(), |start, (scene, &clip)| {
                let timing = SceneTiming::new(chronicle, scene, storyboard.pace(), *start, clip);
                *start = timing.end;
                Some(timing)
            })
            .collect();
        let end = scenes.last().map_or(0.0, |scene: &SceneTiming| scene.end.seconds());
        let length = Length::try_from(end).expect("a video time is zero or more");
        Self {
            scenes,
            length,
            duration: duration(chronicle),
        }
    }

    /// Each scene's timing, in storyboard order.
    pub fn scenes(&self) -> &[SceneTiming] {
        &self.scenes
    }

    /// The print's length, the sum of its scene lengths: what a card shows as `{length}`.
    pub fn length(&self) -> Length {
        self.length
    }

    /// The chronicle's duration: what a card shows as `{duration}`.
    pub fn duration(&self) -> ChronicleTime {
        self.duration
    }
}

impl SceneTiming {
    /// Places `scene` at `start`: it ends its scene length later.
    fn new(chronicle: &Chronicle, scene: &Scene, pace: &Pace, start: VideoTime, clip: Option<Length>) -> Self {
        let (events, skips) = match scene.kind {
            SceneKind::Chat(_) | SceneKind::Mail(_) => timed_events(chronicle, scene, pace, start),
            _ => (Vec::new(), Vec::new()),
        };
        Self {
            start,
            end: start + scene_length(chronicle, scene, pace, clip),
            events,
            skips,
            narration_start: scene.narration.as_ref().map(|narration| start + narration.offset_s()),
        }
    }

    pub fn start(&self) -> VideoTime {
        self.start
    }

    pub fn end(&self) -> VideoTime {
        self.end
    }

    /// A `chat` or `mail` scene's events, each as its chronicle line with its video time; empty for other kinds.
    pub fn events(&self) -> &[TimedEvent] {
        &self.events
    }

    /// A `chat` or `mail` scene's skips, each at its video time; empty for other kinds.
    pub fn skips(&self) -> &[TimedSkip] {
        &self.skips
    }

    /// When the scene's narration begins: the scene's start plus the narration offset.
    pub fn narration_start(&self) -> Option<VideoTime> {
        self.narration_start
    }
}

/// A `chat` or `mail` scene's events and skips in video time: the scene's start plus each paced offset.
fn timed_events(chronicle: &Chronicle, scene: &Scene, pace: &Pace, start: VideoTime) -> (Vec<TimedEvent>, Vec<TimedSkip>) {
    let (lines, timeline) = paced_events(chronicle, scene, pace);
    let events = lines
        .into_iter()
        .zip(timeline.offsets())
        .map(|(line, &offset)| TimedEvent { line, at: start + offset })
        .collect();
    let skips = timeline
        .skips()
        .iter()
        .map(|skip| TimedSkip {
            at: start + skip.at,
            passed_s: skip.passed_s,
        })
        .collect();
    (events, skips)
}

impl TimedEvent {
    /// The event's line in the chronicle.
    pub fn line(&self) -> usize {
        self.line
    }

    pub fn at(&self) -> VideoTime {
        self.at
    }
}

impl TimedSkip {
    /// Where the shortened wait starts.
    pub fn at(&self) -> VideoTime {
        self.at
    }

    /// The chronicle time that really passed, in seconds, for the skip chip.
    pub fn passed_s(&self) -> f64 {
        self.passed_s
    }
}

/// The header's `duration_s`, else the last event's `t`; zero for a chronicle with neither.
fn duration(chronicle: &Chronicle) -> ChronicleTime {
    chronicle
        .header()
        .duration_s()
        .or_else(|| chronicle.events().last().map(|(_, event)| event.t))
        .unwrap_or_else(|| ChronicleTime::try_from(0.0).expect("zero is a chronicle time"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{pace, scene_events};

    fn path(example: &str, file: &str) -> String {
        let name = example.split('-').take(2).collect::<Vec<_>>().join("-");
        format!("{}/../../examples/{example}/{name}.{file}", env!("CARGO_MANIFEST_DIR"))
    }

    fn load(example: &str) -> (Chronicle, Storyboard) {
        let chronicle = Chronicle::load(path(example, "chronicle.jsonl")).unwrap().unwrap();
        let storyboard = Storyboard::load(path(example, "storyboard.toml")).unwrap().unwrap();
        (chronicle, storyboard)
    }

    /// The running order of `example`, with no clips.
    fn running_order(example: &str) -> (Chronicle, Storyboard, RunningOrder) {
        let (chronicle, storyboard) = load(example);
        let order = RunningOrder::new(&chronicle, &storyboard, &vec![None; storyboard.scenes().len()]);
        (chronicle, storyboard, order)
    }

    fn assert_close(actual: f64, expected: f64) {
        assert!((actual - expected).abs() < 1e-9, "{actual} is not {expected}");
    }

    #[test]
    fn scenes_follow_each_other_with_no_gap() {
        let (_, _, order) = running_order("ua-5-meeting");
        assert_eq!(order.scenes()[0].start().seconds(), 0.0);
        order
            .scenes()
            .windows(2)
            .for_each(|pair| assert_eq!(pair[0].end(), pair[1].start()));
    }

    #[test]
    fn an_event_sits_at_its_scenes_start_plus_its_paced_offset() {
        let (chronicle, storyboard, order) = running_order("ua-5-meeting");
        storyboard.scenes().iter().zip(order.scenes()).for_each(|(scene, timing)| {
            if !matches!(scene.kind, SceneKind::Chat(_) | SceneKind::Mail(_)) {
                return assert!(timing.events().is_empty());
            }
            let times: Vec<_> = scene_events(&chronicle, scene).into_iter().map(|(_, event)| event.t).collect();
            let timeline = pace(&times, storyboard.pace().idle_limit_s());
            timing.events().iter().zip(timeline.offsets()).for_each(|(event, offset)| {
                assert_close(event.at().seconds(), timing.start().seconds() + offset.seconds());
            });
            timing.skips().iter().zip(timeline.skips()).for_each(|(timed, skip)| {
                assert_close(timed.at().seconds(), timing.start().seconds() + skip.at.seconds());
                assert_eq!(timed.passed_s(), skip.passed_s);
            });
        });
    }

    #[test]
    fn the_print_lasts_the_sum_of_its_scenes() {
        let (chronicle, storyboard, order) = running_order("ua-5-meeting");
        let sum: f64 = storyboard
            .scenes()
            .iter()
            .map(|scene| scene_length(&chronicle, scene, storyboard.pace(), None).seconds())
            .sum();
        assert_close(order.length().seconds(), sum);
        assert_close(order.scenes().last().unwrap().end().seconds(), sum);
    }

    #[test]
    fn a_narration_starts_its_offset_after_its_scene() {
        let (_, storyboard, order) = running_order("ua-5-meeting");
        storyboard.scenes().iter().zip(order.scenes()).for_each(|(scene, timing)| {
            let expected = scene
                .narration
                .as_ref()
                .map(|narration| timing.start().seconds() + narration.offset_s().seconds());
            assert_eq!(timing.narration_start().map(VideoTime::seconds), expected);
        });
    }

    #[test]
    fn a_long_clip_pushes_the_next_scene_later() {
        let (chronicle, storyboard) = load("ua-5-meeting");
        let mut clips = vec![None; storyboard.scenes().len()];
        clips[1] = Some(Length::try_from(60.0).unwrap());
        let order = RunningOrder::new(&chronicle, &storyboard, &clips);
        assert_close(order.scenes()[2].start().seconds(), 4.0 + 60.0);
    }

    #[test]
    #[should_panic(expected = "one clip length per scene")]
    fn one_clip_length_too_few_panics() {
        let (chronicle, storyboard) = load("ua-5-meeting");
        RunningOrder::new(&chronicle, &storyboard, &vec![None; storyboard.scenes().len() - 1]);
    }

    #[test]
    fn ua_1_runs_end_to_end() {
        let (_, storyboard, order) = running_order("ua-1-report");
        assert_eq!(order.scenes().len(), storyboard.scenes().len());
        assert_close(order.length().seconds(), 4.0 + 15.6 + 6.0 + 10.7 + 8.0 + 4.0);
        assert_close(order.duration().seconds(), 140.2);
    }

    #[test]
    fn ua_5_runs_end_to_end() {
        let (_, storyboard, order) = running_order("ua-5-meeting");
        assert_eq!(order.scenes().len(), storyboard.scenes().len());
        assert_close(order.length().seconds(), 4.0 + 11.1 + 5.6 + 5.6 + 9.4 + 4.0 + 3.6 + 4.0);
        assert_close(order.duration().seconds(), 313.9);
    }
}
