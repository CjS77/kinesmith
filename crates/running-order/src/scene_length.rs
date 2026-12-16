//! Scene length: how long a scene lasts, from its content, the hold and its narration clip (storyboard §2).

use kinesmith_chronicle::{Chronicle, Event};
use kinesmith_storyboard::{
    Pace,
    scene::{Scene, SceneKind},
    transition::Length,
};

use crate::{PacedTimeline, pacing, scene_events};

/// How long `scene` lasts: its content length, held on its last frame until its narration's offset plus `clip`, the narration
/// clip's length, has passed. Transitions sit inside this length and add nothing.
pub fn scene_length(chronicle: &Chronicle, scene: &Scene, pace: &Pace, clip: Option<Length>) -> Length {
    let narration_end_s = scene
        .narration
        .as_ref()
        .map_or(0.0, |narration| narration.offset_s().seconds() + clip.unwrap_or_default().seconds());
    let seconds = content_seconds(chronicle, scene, pace).max(narration_end_s);
    Length::try_from(seconds).expect("a scene's content and narration last zero or more seconds")
}

/// How long the scene's content lasts: a `chat` or `mail` scene's paced events plus the hold, or a `card`, `still` or `pages`
/// scene's `seconds`.
fn content_seconds(chronicle: &Chronicle, scene: &Scene, pace: &Pace) -> f64 {
    match &scene.kind {
        SceneKind::Chat(_) | SceneKind::Mail(_) => paced_span_s(chronicle, scene, pace) + pace.hold().seconds(),
        SceneKind::Card(card) => card.seconds.seconds(),
        SceneKind::Still(still) => still.seconds.seconds(),
        SceneKind::Pages(pages) => pages.seconds().seconds(),
        SceneKind::Terminal(_) => unreachable!("the storyboard check refuses a terminal scene"),
    }
}

/// The offset of the scene's last event from its first, after pacing.
fn paced_span_s(chronicle: &Chronicle, scene: &Scene, pace: &Pace) -> f64 {
    paced_events(chronicle, scene, pace)
        .1
        .offsets()
        .last()
        .map_or(0.0, |offset| offset.seconds())
}

/// A `chat` or `mail` scene's events with their lines, in order, and their paced timeline. The scene's length and its events' video
/// times both come from here, so they cannot disagree.
pub(crate) fn paced_events<'c>(chronicle: &'c Chronicle, scene: &Scene, pace: &Pace) -> (Vec<(usize, &'c Event)>, PacedTimeline) {
    let events = scene_events(chronicle, scene);
    let times: Vec<_> = events.iter().map(|(_, event)| event.t).collect();
    let timeline = pacing::pace(&times, pace.idle_limit_s());
    (events, timeline)
}

#[cfg(test)]
mod tests {
    use kinesmith_storyboard::Storyboard;

    use super::*;

    fn path(file: &str) -> String {
        format!("{}/../../examples/ua-5-meeting/ua-5.{file}", env!("CARGO_MANIFEST_DIR"))
    }

    fn chronicle() -> Chronicle {
        Chronicle::load(path("chronicle.jsonl")).unwrap().unwrap()
    }

    fn storyboard() -> Storyboard {
        Storyboard::load(path("storyboard.toml")).unwrap().unwrap()
    }

    /// UA-5's first scene of `kind`, with its length given `clip`.
    fn first_length(kind: &str, clip: Option<f64>) -> f64 {
        let storyboard = storyboard();
        let scene = storyboard.scenes().iter().find(|scene| scene.kind.name() == kind).unwrap();
        scene_length(&chronicle(), scene, storyboard.pace(), clip.map(seconds)).seconds()
    }

    /// The length of a 4 s card with `narration`, given `clip`.
    fn card_length(narration: &str, clip: Option<f64>) -> f64 {
        let scene: Scene = toml::from_str(&format!("kind = \"card\"\ntext = \"Hi\"\nseconds = 4\n{narration}")).unwrap();
        scene_length(&chronicle(), &scene, &Pace::default(), clip.map(seconds)).seconds()
    }

    fn seconds(seconds: f64) -> Length {
        Length::try_from(seconds).unwrap()
    }

    fn assert_close(actual: f64, expected: f64) {
        assert!((actual - expected).abs() < 1e-9, "{actual} is not {expected}");
    }

    #[test]
    fn a_card_lasts_its_seconds() {
        assert_close(card_length("", None), 4.0);
    }

    #[test]
    fn a_chat_lasts_its_paced_span_plus_the_hold() {
        // Waits 0.4, 0.8, 2.8 cut to 2, 1.8, 0.3, 0.3, 8.5 cut to 2, 1.3 and 0.7, then the 1.5 s hold.
        assert_close(first_length("chat", None), 9.6 + 1.5);
    }

    #[test]
    fn a_long_clip_stretches_a_card() {
        assert_close(card_length("narration = { text = \"Hi\" }", Some(5.0)), 5.0);
    }

    #[test]
    fn a_narration_offset_stretches_a_card() {
        assert_close(card_length("narration = { text = \"Hi\", offset_s = 3 }", Some(2.0)), 5.0);
    }

    #[test]
    fn a_short_clip_changes_nothing() {
        assert_close(card_length("narration = { text = \"Hi\" }", Some(1.0)), 4.0);
    }

    #[test]
    fn ua_5_first_mail_lasts_its_paced_span_plus_the_hold() {
        assert_close(first_length("mail", None), 2.0 + 0.1 + 2.0 + 1.5);
    }
}
