//! The running order: the scenes of one print end to end in video time.

use kinesmith_chronicle::{Chronicle, ChronicleTime, EventId};
use kinesmith_storyboard::{
    Pace, Storyboard,
    scene::{Scene, SceneKind},
    transition::Length,
};

use crate::{
    COMPOSING_LENGTH_S, RunningOrderFault, TransitionWindow, VideoTime, scene_length,
    scene_length::{is_viewers_message, paced_events},
    transition_window::play_length,
};

/// How far a scene's transitions may overrun its length and still fit: far below a frame, it absorbs the rounding of adding decimal
/// seconds, such as 0.4 s and 0.8 s coming to just over 1.2 s.
const ROUNDING_S: f64 = 1e-9;

/// The timing of one print: each scene's timing in storyboard order, where each chapter starts, the thumbnail's time, the print's
/// length and the chronicle's duration.
#[derive(Debug, Clone, PartialEq)]
pub struct RunningOrder {
    scenes: Vec<SceneTiming>,
    chapters: Vec<TimedChapter>,
    thumbnail: Option<VideoTime>,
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
    transition_in: Option<TransitionWindow>,
    transition_out: Option<TransitionWindow>,
}

/// A chapter in the running order: its name and the video time it starts, which is its scene's start.
#[derive(Debug, Clone, PartialEq)]
pub struct TimedChapter {
    name: String,
    start: VideoTime,
}

/// One of a `chat` or `mail` scene's events in video time.
#[derive(Debug, Clone, PartialEq)]
pub struct TimedEvent {
    line: usize,
    id: Option<EventId>,
    at: VideoTime,
    composing_start: Option<VideoTime>,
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
    /// # Errors
    /// A fault for every scene whose transitions don't fit inside it.
    ///
    /// # Panics
    /// If `clips` does not hold exactly one entry per scene.
    pub fn new(chronicle: &Chronicle, storyboard: &Storyboard, clips: &[Option<Length>]) -> Result<Self, Vec<RunningOrderFault>> {
        let scene_count = storyboard.scenes().len();
        assert_eq!(
            clips.len(),
            scene_count,
            "one clip length per scene: {} clip lengths for {scene_count} scenes",
            clips.len()
        );
        let lengths: Vec<_> = storyboard
            .scenes()
            .iter()
            .zip(clips)
            .map(|(scene, &clip)| scene_length(chronicle, scene, storyboard.pace(), clip))
            .collect();
        let faults = transition_faults(storyboard.scenes(), &lengths);
        if !faults.is_empty() {
            return Err(faults);
        }
        let scenes = end_to_end(chronicle, storyboard, &lengths);
        let end = scenes.last().map_or(0.0, |scene| scene.end.seconds());
        let length = Length::try_from(end).expect("a video time is zero or more");
        Ok(Self {
            chapters: chapters(storyboard.scenes(), &scenes),
            thumbnail: thumbnail(storyboard.scenes(), &scenes),
            scenes,
            length,
            duration: duration(chronicle),
        })
    }

    /// Each scene's timing, in storyboard order.
    pub fn scenes(&self) -> &[SceneTiming] {
        &self.scenes
    }

    /// The print's chapters, in order.
    pub fn chapters(&self) -> &[TimedChapter] {
        &self.chapters
    }

    /// The video time of the thumbnail frame, if a scene has `thumbnail_s`.
    pub fn thumbnail(&self) -> Option<VideoTime> {
        self.thumbnail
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
    /// Places `scene` at `start`: it ends `length`, its scene length, later.
    fn new(chronicle: &Chronicle, scene: &Scene, pace: &Pace, start: VideoTime, length: Length) -> Self {
        let (events, skips) = match scene.kind {
            SceneKind::Chat(_) | SceneKind::Mail(_) => timed_events(chronicle, scene, pace, start),
            _ => (Vec::new(), Vec::new()),
        };
        let end = start + length;
        Self {
            start,
            end,
            events,
            skips,
            narration_start: scene.narration.as_ref().map(|narration| start + narration.offset_s()),
            transition_in: TransitionWindow::arriving(scene.transition_in, start),
            transition_out: TransitionWindow::leaving(scene.transition_out, end),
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

    /// When the scene's `transition_in` plays: over the scene's first `duration_s`. None for a cut.
    pub fn transition_in(&self) -> Option<&TransitionWindow> {
        self.transition_in.as_ref()
    }

    /// When the scene's `transition_out` plays: over the scene's last `duration_s`. None for a cut.
    pub fn transition_out(&self) -> Option<&TransitionWindow> {
        self.transition_out.as_ref()
    }
}

/// The storyboard's scenes, each lasting its length in `lengths`, end to end from video time zero.
fn end_to_end(chronicle: &Chronicle, storyboard: &Storyboard, lengths: &[Length]) -> Vec<SceneTiming> {
    storyboard
        .scenes()
        .iter()
        .zip(lengths)
        .scan(VideoTime::default(), |start, (scene, &length)| {
            let timing = SceneTiming::new(chronicle, scene, storyboard.pace(), *start, length);
            *start = timing.end;
            Some(timing)
        })
        .collect()
}

/// A fault for each scene whose `transition_in` and `transition_out` together last longer than its length in `lengths`.
fn transition_faults(scenes: &[Scene], lengths: &[Length]) -> Vec<RunningOrderFault> {
    scenes
        .iter()
        .zip(lengths)
        .enumerate()
        .filter_map(|(index, (scene, length))| {
            let transitions_s = transitions_s(scene);
            (transitions_s - length.seconds() > ROUNDING_S).then(|| {
                let message = format!(
                    "its transitions last {transitions_s:.1} s, longer than the scene's {:.1} s",
                    length.seconds()
                );
                RunningOrderFault::in_scene(index + 1, scene.kind.name(), &message)
            })
        })
        .collect()
}

/// How long a scene's `transition_in` and `transition_out` last together, in seconds; a cut lasts 0.
fn transitions_s(scene: &Scene) -> f64 {
    [scene.transition_in, scene.transition_out]
        .iter()
        .flatten()
        .filter_map(play_length)
        .map(Length::seconds)
        .sum()
}

/// A chapter for each scene with `chapter`, starting at the scene's start, in order.
fn chapters(scenes: &[Scene], timings: &[SceneTiming]) -> Vec<TimedChapter> {
    scenes
        .iter()
        .zip(timings)
        .filter_map(|(scene, timing)| {
            scene.chapter.as_ref().map(|name| TimedChapter {
                name: name.clone(),
                start: timing.start,
            })
        })
        .collect()
}

/// The scene with `thumbnail_s`, at its start plus `thumbnail_s`; the check allows one at most.
fn thumbnail(scenes: &[Scene], timings: &[SceneTiming]) -> Option<VideoTime> {
    scenes
        .iter()
        .zip(timings)
        .find_map(|(scene, timing)| scene.thumbnail_s.map(|offset| timing.start + offset))
}

/// A `chat` or `mail` scene's events and skips in video time: the scene's start plus each paced offset. Each of the viewer's messages
/// in a `chat` scene starts composing a composing window before it.
fn timed_events(chronicle: &Chronicle, scene: &Scene, pace: &Pace, start: VideoTime) -> (Vec<TimedEvent>, Vec<TimedSkip>) {
    let (events, timeline) = paced_events(chronicle, scene, pace);
    let events = events
        .into_iter()
        .zip(timeline.offsets())
        .map(|((line, event), &offset)| {
            let at = start + offset;
            TimedEvent {
                line,
                id: event.kind.id().cloned(),
                at,
                composing_start: is_viewers_message(scene, event).then(|| composing_start(at)),
            }
        })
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

/// When composing starts for a message sent at `at`: a composing window earlier.
fn composing_start(at: VideoTime) -> VideoTime {
    VideoTime::try_from(at.seconds() - COMPOSING_LENGTH_S).expect("the composing window sits inside its scene")
}

impl TimedChapter {
    /// The chapter's name, from its scene's `chapter`.
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn start(&self) -> VideoTime {
        self.start
    }
}

impl TimedEvent {
    /// The event's line in the chronicle.
    pub fn line(&self) -> usize {
        self.line
    }

    /// The event's id in the chronicle, if it has one.
    pub fn id(&self) -> Option<&EventId> {
        self.id.as_ref()
    }

    pub fn at(&self) -> VideoTime {
        self.at
    }

    /// When composing starts, for the viewer's message in a `chat` scene.
    pub fn composing_start(&self) -> Option<VideoTime> {
        self.composing_start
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
    use kinesmith_storyboard::transition::{Slide, SlideDirection, Transition};

    use super::*;
    use crate::{make_room_for_composing, pace, scene_events};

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
        let order = RunningOrder::new(&chronicle, &storyboard, &vec![None; storyboard.scenes().len()]).unwrap();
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
    fn an_event_sits_at_its_scenes_start_plus_its_offset_after_pacing_and_composing() {
        let (chronicle, storyboard, order) = running_order("ua-5-meeting");
        storyboard.scenes().iter().zip(order.scenes()).for_each(|(scene, timing)| {
            if !matches!(scene.kind, SceneKind::Chat(_) | SceneKind::Mail(_)) {
                return assert!(timing.events().is_empty());
            }
            let events = scene_events(&chronicle, scene);
            let times: Vec<_> = events.iter().map(|(_, event)| event.t).collect();
            let composing: Vec<_> = events.iter().map(|(_, event)| is_viewers_message(scene, event)).collect();
            let timeline = make_room_for_composing(&pace(&times, storyboard.pace().idle_limit_s()), &composing);
            timing.events().iter().zip(timeline.offsets()).for_each(|(event, offset)| {
                assert_close(event.at().seconds(), timing.start().seconds() + offset.seconds());
            });
            timing.skips().iter().zip(timeline.skips()).for_each(|(timed, skip)| {
                assert_close(timed.at().seconds(), timing.start().seconds() + skip.at.seconds());
                assert_eq!(timed.passed_s(), skip.passed_s);
            });
        });
    }

    /// The ids of `example`'s events that start composing, each with its `at` and composing start.
    fn composing(example: &str) -> Vec<(String, f64, f64)> {
        let (_, _, order) = running_order(example);
        order
            .scenes()
            .iter()
            .flat_map(SceneTiming::events)
            .filter_map(|event| {
                let start = event.composing_start()?;
                Some((event.id().unwrap().as_str().to_string(), event.at().seconds(), start.seconds()))
            })
            .collect()
    }

    fn assert_composing(example: &str, expected: &[(&str, f64)]) {
        let found = composing(example);
        assert_eq!(found.len(), expected.len(), "{found:?}");
        found
            .iter()
            .zip(expected)
            .for_each(|((id, at, start), (expected_id, expected_at))| {
                assert_eq!(id, expected_id);
                assert_close(*at, *expected_at);
                assert_close(at - start, COMPOSING_LENGTH_S);
            });
    }

    #[test]
    fn each_of_ritas_messages_in_ua_1_has_a_composing_window() {
        assert_composing("ua-1-report", &[("turn-1.ask", 4.0 + 1.5), ("turn-2.ask", 26.7 + 1.5)]);
    }

    #[test]
    fn each_of_ritas_messages_in_ua_5_has_a_composing_window() {
        assert_composing("ua-5-meeting", &[("part-1.ask", 4.0 + 1.5), ("part-2.ask", 27.4 + 1.5)]);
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
        let order = RunningOrder::new(&chronicle, &storyboard, &clips).unwrap();
        assert_close(order.scenes()[2].start().seconds(), 4.0 + 60.0);
    }

    #[test]
    #[should_panic(expected = "one clip length per scene")]
    fn one_clip_length_too_few_panics() {
        let (chronicle, storyboard) = load("ua-5-meeting");
        let _ = RunningOrder::new(&chronicle, &storyboard, &vec![None; storyboard.scenes().len() - 1]);
    }

    #[test]
    fn ua_1_runs_end_to_end() {
        let (_, storyboard, order) = running_order("ua-1-report");
        assert_eq!(order.scenes().len(), storyboard.scenes().len());
        assert_close(order.length().seconds(), 4.0 + 16.7 + 6.0 + 11.9 + 8.0 + 4.0);
        assert_close(order.duration().seconds(), 140.2);
    }

    /// A 4 s card with `extra` fields.
    fn card(extra: &str) -> Scene {
        toml::from_str(&format!("kind = \"card\"\ntext = \"Hi\"\nseconds = 4\n{extra}")).unwrap()
    }

    /// `scenes` placed end to end from video time zero, with no clips.
    fn timings(scenes: &[Scene]) -> Vec<SceneTiming> {
        let (chronicle, _) = load("ua-5-meeting");
        scenes
            .iter()
            .scan(VideoTime::default(), |start, scene| {
                let length = scene_length(&chronicle, scene, &Pace::default(), None);
                let timing = SceneTiming::new(&chronicle, scene, &Pace::default(), *start, length);
                *start = timing.end;
                Some(timing)
            })
            .collect()
    }

    fn span(window: &TransitionWindow) -> (f64, f64) {
        (window.start().seconds(), window.end().seconds())
    }

    #[test]
    fn a_fade_in_and_out_play_at_either_end_of_one_card() {
        let scenes = [
            card(""),
            card("transition_in = { kind = \"fade\", duration_s = 0.5 }\ntransition_out = { kind = \"fade\", duration_s = 1 }"),
        ];
        let timing = &timings(&scenes)[1];
        let fade_in = timing.transition_in().unwrap();
        let fade_out = timing.transition_out().unwrap();
        assert!(matches!(fade_in.transition(), Transition::Fade(_)));
        assert!(matches!(fade_out.transition(), Transition::Fade(_)));
        assert_eq!(span(fade_in), (4.0, 4.5));
        assert_eq!(span(fade_out), (7.0, 8.0));
    }

    #[test]
    fn a_slide_in_plays_after_a_cut_out() {
        let scenes = [
            card("transition_out = { kind = \"cut\" }"),
            card("transition_in = { kind = \"slide\", direction = \"left\", duration_s = 0.6 }"),
        ];
        let timings = timings(&scenes);
        assert_eq!(timings[0].transition_out(), None);
        let slide = timings[1].transition_in().unwrap();
        let Transition::Slide(Slide { direction, .. }) = slide.transition() else {
            panic!("expected a slide");
        };
        assert_eq!(direction, SlideDirection::Left);
        assert_eq!(span(slide), (4.0, 4.6));
    }

    #[test]
    fn a_cut_has_no_window() {
        let scenes = [
            card("transition_in = { kind = \"cut\" }\ntransition_out = { kind = \"cut\" }"),
            card(""),
        ];
        timings(&scenes).iter().for_each(|timing| {
            assert_eq!(timing.transition_in(), None);
            assert_eq!(timing.transition_out(), None);
        });
    }

    #[test]
    fn chapters_start_at_their_scenes_in_order() {
        let scenes = [card("chapter = \"One\""), card(""), card("chapter = \"Two\"")];
        let chapters = chapters(&scenes, &timings(&scenes));
        let found: Vec<_> = chapters.iter().map(|chapter| (chapter.name(), chapter.start().seconds())).collect();
        assert_eq!(found, [("One", 0.0), ("Two", 8.0)]);
    }

    #[test]
    fn the_thumbnail_sits_its_offset_into_its_scene() {
        let scenes = [card(""), card("thumbnail_s = 1.5")];
        assert_eq!(thumbnail(&scenes, &timings(&scenes)).map(VideoTime::seconds), Some(5.5));
        assert_eq!(thumbnail(&scenes[..1], &timings(&scenes[..1])), None);
    }

    #[test]
    fn ua_5_chapters_start_at_its_second_and_fifth_scenes() {
        let (_, _, order) = running_order("ua-5-meeting");
        let starts: Vec<_> = order.chapters().iter().map(TimedChapter::start).collect();
        assert_eq!(starts, [order.scenes()[1].start(), order.scenes()[4].start()]);
    }

    #[test]
    fn ua_5_runs_end_to_end() {
        let (_, storyboard, order) = running_order("ua-5-meeting");
        assert_eq!(order.scenes().len(), storyboard.scenes().len());
        assert_close(order.length().seconds(), 4.0 + 12.2 + 5.6 + 5.6 + 10.5 + 4.0 + 3.6 + 4.0);
        assert_close(order.duration().seconds(), 313.9);
    }

    /// A storyboard of cards, each with `seconds` and its transitions given as TOML in `scenes`, written to a fresh folder named for
    /// `name`.
    fn storyboard_of_cards(name: &str, scenes: &[&str]) -> Storyboard {
        let folder = std::env::temp_dir().join(format!("kinesmith-running-order-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("s.storyboard.toml");
        let scenes: String = scenes
            .iter()
            .map(|scene| format!("[[scene]]\nkind = \"card\"\ntext = \"Hi\"\n{scene}\n"))
            .collect();
        let top = "kinesmith = 1\nchronicle = \"c.chronicle.jsonl\"\nlayout = \"16:9\"\n";
        std::fs::write(&path, format!("{top}{scenes}")).unwrap();
        Storyboard::load(&path).unwrap().unwrap()
    }

    /// The fault messages of the running order of `storyboard_of_cards(name, scenes)`, with no clips.
    fn faults(name: &str, scenes: &[&str]) -> Vec<String> {
        let (chronicle, _) = load("ua-5-meeting");
        let storyboard = storyboard_of_cards(name, scenes);
        let clips = vec![None; storyboard.scenes().len()];
        RunningOrder::new(&chronicle, &storyboard, &clips)
            .err()
            .unwrap_or_default()
            .into_iter()
            .map(|fault| fault.message)
            .collect()
    }

    #[test]
    fn a_first_card_shorter_than_its_transition_out_is_a_fault_not_a_panic() {
        let found = faults("first", &["seconds = 1\ntransition_out = { kind = \"fade\", duration_s = 2 }"]);
        assert_eq!(found, ["scene 1 (card): its transitions last 2.0 s, longer than the scene's 1.0 s"]);
    }

    #[test]
    fn transitions_that_each_fit_but_together_dont_are_a_fault() {
        let both =
            "seconds = 1\ntransition_in = { kind = \"fade\", duration_s = 0.6 }\ntransition_out = { kind = \"fade\", duration_s = 0.6 }";
        let found = faults("together", &["seconds = 4", both]);
        assert_eq!(found, ["scene 2 (card): its transitions last 1.2 s, longer than the scene's 1.0 s"]);
    }

    #[test]
    fn transitions_that_fill_the_scene_and_cuts_are_no_fault() {
        let filled = concat!(
            "seconds = 1\ntransition_in = { kind = \"fade\", duration_s = 0.5 }\n",
            "transition_out = { kind = \"slide\", direction = \"left\", duration_s = 0.5 }",
        );
        let cuts = "seconds = 1\ntransition_in = { kind = \"cut\" }\ntransition_out = { kind = \"cut\" }";
        assert!(faults("fit", &[filled, cuts]).is_empty());
    }

    #[test]
    fn transitions_whose_decimal_sum_rounds_over_the_scene_are_no_fault() {
        let scene =
            "seconds = 1.2\ntransition_in = { kind = \"fade\", duration_s = 0.4 }\ntransition_out = { kind = \"fade\", duration_s = 0.8 }";
        assert!(faults("rounding", &[scene]).is_empty());
    }

    #[test]
    fn two_bad_scenes_are_two_faults() {
        let bad = "seconds = 1\ntransition_out = { kind = \"fade\", duration_s = 2 }";
        let found = faults("two", &[bad, "seconds = 4", bad]);
        let scenes: Vec<_> = found.iter().map(|fault| fault.split(':').next().unwrap()).collect();
        assert_eq!(scenes, ["scene 1 (card)", "scene 3 (card)"]);
    }
}
