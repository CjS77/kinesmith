//! The running order JSON (`schema/running-order.md`): the running order as the player reads it.

use kinesmith_storyboard::transition::{SlideDirection, Transition};
use serde::Serialize;

use crate::{RunningOrder, SceneTiming, TimedChapter, TimedEvent, TimedSkip, TransitionWindow, VideoTime};

/// The running order JSON's format version.
const FORMAT_VERSION: u64 = 1;

impl RunningOrder {
    /// Writes the running order as the running order JSON.
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::to_value(RunningOrderJson::from(self)).expect("the running order JSON is always representable")
    }
}

#[derive(Serialize)]
struct RunningOrderJson<'a> {
    kinesmith: u64,
    length_s: f64,
    duration_s: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    thumbnail_at_s: Option<f64>,
    chapters: Vec<ChapterJson<'a>>,
    scenes: Vec<SceneJson<'a>>,
}

#[derive(Serialize)]
struct ChapterJson<'a> {
    name: &'a str,
    start_s: f64,
}

#[derive(Serialize)]
struct SceneJson<'a> {
    start_s: f64,
    end_s: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    narration_start_s: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    transition_in: Option<TransitionJson>,
    #[serde(skip_serializing_if = "Option::is_none")]
    transition_out: Option<TransitionJson>,
    events: Vec<EventJson<'a>>,
    skips: Vec<SkipJson>,
}

/// A timed event, named by its id where it has one, else by its chronicle line.
#[derive(Serialize)]
struct EventJson<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    line: Option<usize>,
    at_s: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    composing_start_s: Option<f64>,
}

#[derive(Serialize)]
struct SkipJson {
    at_s: f64,
    passed_s: f64,
}

#[derive(Serialize)]
struct TransitionJson {
    kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    direction: Option<SlideDirection>,
    start_s: f64,
    end_s: f64,
}

impl<'a> From<&'a RunningOrder> for RunningOrderJson<'a> {
    fn from(order: &'a RunningOrder) -> Self {
        Self {
            kinesmith: FORMAT_VERSION,
            length_s: order.length().seconds(),
            duration_s: order.duration().seconds(),
            thumbnail_at_s: order.thumbnail().map(VideoTime::seconds),
            chapters: order.chapters().iter().map(ChapterJson::from).collect(),
            scenes: order.scenes().iter().map(SceneJson::from).collect(),
        }
    }
}

impl<'a> From<&'a TimedChapter> for ChapterJson<'a> {
    fn from(chapter: &'a TimedChapter) -> Self {
        Self {
            name: chapter.name(),
            start_s: chapter.start().seconds(),
        }
    }
}

impl<'a> From<&'a SceneTiming> for SceneJson<'a> {
    fn from(scene: &'a SceneTiming) -> Self {
        Self {
            start_s: scene.start().seconds(),
            end_s: scene.end().seconds(),
            narration_start_s: scene.narration_start().map(VideoTime::seconds),
            transition_in: scene.transition_in().map(TransitionJson::from),
            transition_out: scene.transition_out().map(TransitionJson::from),
            events: scene.events().iter().map(EventJson::from).collect(),
            skips: scene.skips().iter().map(SkipJson::from).collect(),
        }
    }
}

impl<'a> From<&'a TimedEvent> for EventJson<'a> {
    fn from(event: &'a TimedEvent) -> Self {
        let id = event.id().map(|id| id.as_str());
        Self {
            id,
            line: id.is_none().then_some(event.line()),
            at_s: event.at().seconds(),
            composing_start_s: event.composing_start().map(VideoTime::seconds),
        }
    }
}

impl From<&TimedSkip> for SkipJson {
    fn from(skip: &TimedSkip) -> Self {
        Self {
            at_s: skip.at().seconds(),
            passed_s: skip.passed_s(),
        }
    }
}

impl From<&TransitionWindow> for TransitionJson {
    fn from(window: &TransitionWindow) -> Self {
        let (kind, direction) = match window.transition() {
            Transition::Fade(_) => ("fade", None),
            Transition::Slide(slide) => ("slide", Some(slide.direction)),
            Transition::Cut {} | Transition::Zoom(_) => unreachable!("a cut has no window, and the check refuses a zoom"),
        };
        Self {
            kind,
            direction,
            start_s: window.start().seconds(),
            end_s: window.end().seconds(),
        }
    }
}

#[cfg(test)]
mod tests {
    use kinesmith_chronicle::Chronicle;
    use kinesmith_storyboard::Storyboard;

    use super::*;

    fn written(example: &str) -> serde_json::Value {
        let name = example.split('-').take(2).collect::<Vec<_>>().join("-");
        let path = |file: &str| format!("{}/../../examples/{example}/{name}.{file}", env!("CARGO_MANIFEST_DIR"));
        let chronicle = Chronicle::load(path("chronicle.jsonl")).unwrap().unwrap();
        let storyboard = Storyboard::load(path("storyboard.toml")).unwrap().unwrap();
        RunningOrder::new(&chronicle, &storyboard, &vec![None; storyboard.scenes().len()])
            .unwrap()
            .to_json()
    }

    /// The `n`th JSON block in the schema doc.
    fn doc_example(n: usize) -> serde_json::Value {
        let doc = std::fs::read_to_string(format!("{}/../../schema/running-order.md", env!("CARGO_MANIFEST_DIR"))).unwrap();
        let block = doc.split("```json\n").nth(n + 1).unwrap().split("```").next().unwrap();
        serde_json::from_str(block).unwrap()
    }

    /// Asserts `actual` and `expected` are the same JSON, numbers within 1e-9.
    fn assert_same(actual: &serde_json::Value, expected: &serde_json::Value, at: &str) {
        use serde_json::Value::{Array, Number, Object};
        match (actual, expected) {
            (Number(a), Number(e)) => assert!((a.as_f64().unwrap() - e.as_f64().unwrap()).abs() < 1e-9, "{at}: {a} is not {e}"),
            (Array(a), Array(e)) => {
                assert_eq!(a.len(), e.len(), "{at}: lengths differ");
                a.iter()
                    .zip(e)
                    .enumerate()
                    .for_each(|(i, (a, e))| assert_same(a, e, &format!("{at}[{i}]")));
            }
            (Object(a), Object(e)) => {
                assert_eq!(a.keys().collect::<Vec<_>>(), e.keys().collect::<Vec<_>>(), "{at}: fields differ");
                a.iter().for_each(|(key, a)| assert_same(a, &e[key], &format!("{at}.{key}")));
            }
            _ => assert_eq!(actual, expected, "{at}"),
        }
    }

    fn assert_close(actual: &serde_json::Value, expected: f64) {
        assert!((actual.as_f64().unwrap() - expected).abs() < 1e-9, "{actual} is not {expected}");
    }

    /// Asserts each scene's `start_s` and `end_s` against `lengths` laid end to end from zero, and the print's length as their sum.
    fn assert_scenes_last(json: &serde_json::Value, lengths: &[f64]) {
        let scenes = json["scenes"].as_array().unwrap();
        assert_eq!(scenes.len(), lengths.len());
        let ends: Vec<f64> = lengths
            .iter()
            .scan(0.0, |end, length| {
                *end += length;
                Some(*end)
            })
            .collect();
        scenes.iter().zip(&ends).zip(lengths).for_each(|((scene, &end), length)| {
            assert_close(&scene["start_s"], end - length);
            assert_close(&scene["end_s"], end);
        });
        assert_close(&json["length_s"], lengths.iter().sum());
    }

    #[test]
    fn writes_the_doc_example_from_ua_1() {
        let mut json = written("ua-1-report");
        let expected = doc_example(0);
        json["scenes"]
            .as_array_mut()
            .unwrap()
            .truncate(expected["scenes"].as_array().unwrap().len());
        assert_same(&json, &expected, "$");
    }

    #[test]
    fn writes_the_doc_slide_from_ua_5() {
        assert_same(&written("ua-5-meeting")["scenes"][2]["transition_in"], &doc_example(1), "$");
    }

    #[test]
    fn ua_1_scenes_run_end_to_end() {
        let json = written("ua-1-report");
        assert_eq!(json["kinesmith"], 1);
        assert_scenes_last(&json, &[4.0, 16.7, 6.0, 11.9, 8.0, 4.0]);
    }

    #[test]
    fn ua_5_scenes_run_end_to_end() {
        let json = written("ua-5-meeting");
        assert_eq!(json["kinesmith"], 1);
        assert_scenes_last(&json, &[4.0, 12.2, 5.6, 5.6, 10.5, 4.0, 3.6, 4.0]);
        assert_close(&json["duration_s"], 313.9);
    }

    #[test]
    fn ua_5_first_mail_scene_skips_the_280_second_wait() {
        let json = written("ua-5-meeting");
        let skips = json["scenes"][2]["skips"].as_array().unwrap();
        assert!(
            skips.iter().any(|skip| (skip["passed_s"].as_f64().unwrap() - 282.4).abs() < 1e-9),
            "{skips:?}"
        );
    }

    #[test]
    fn names_an_event_by_its_id_else_its_line() {
        let json = written("ua-5-meeting");
        let events = json["scenes"][4]["events"].as_array().unwrap();
        assert_eq!(events[1]["id"], "part-2.ask");
        assert_eq!(events[2]["line"], 18);
        events
            .iter()
            .for_each(|event| assert!(event.get("id").is_some() != event.get("line").is_some(), "{event}"));
    }
}
