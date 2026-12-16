//! Rules across the whole storyboard (storyboard schema §1, §2 and §4): those that look at more than one scene, or at the storyboard as
//! a whole. They need neither the chronicle nor the disk.

use crate::{
    Storyboard, StoryboardFault,
    scene::Scene,
    transition::{Transition, Zoom},
};

/// Every fault the rules across the whole storyboard find.
pub(crate) fn faults(storyboard: &Storyboard) -> Vec<StoryboardFault> {
    voice_fault(storyboard)
        .into_iter()
        .chain(thumbnail_fault(storyboard.scenes()))
        .chain(music_faults(storyboard))
        .collect()
}

/// Every warning the rules across the whole storyboard find: one for each place a `zoom` meets another transition.
pub(crate) fn warnings(storyboard: &Storyboard) -> Vec<String> {
    numbered(storyboard.scenes())
        .zip(numbered(storyboard.scenes()).skip(1))
        .filter_map(|(earlier, later)| zoom_meeting(earlier, later))
        .collect()
}

/// The scenes with their 1-based numbers.
fn numbered(scenes: &[Scene]) -> impl Iterator<Item = (usize, &Scene)> {
    scenes.iter().enumerate().map(|(index, scene)| (index + 1, scene))
}

/// How a message names a scene: its number and kind.
fn label(number: usize, scene: &Scene) -> String {
    format!("scene {number} ({})", scene.kind.name())
}

/// The labels of the scenes for which `has` holds.
fn labels_where(scenes: &[Scene], has: impl Fn(&Scene) -> bool) -> Vec<String> {
    numbered(scenes)
        .filter(|(_, scene)| has(scene))
        .map(|(number, scene)| label(number, scene))
        .collect()
}

/// `voice` is needed when any scene has `narration`.
fn voice_fault(storyboard: &Storyboard) -> Option<StoryboardFault> {
    let narrated = labels_where(storyboard.scenes(), |scene| scene.narration.is_some());
    (storyboard.voice().is_none() && !narrated.is_empty()).then(|| {
        StoryboardFault::new(format!(
            "`voice` is needed, because these scenes have `narration`: {}",
            narrated.join(", ")
        ))
    })
}

/// `thumbnail_s` is set on one scene only.
fn thumbnail_fault(scenes: &[Scene]) -> Option<StoryboardFault> {
    let thumbnailed = labels_where(scenes, |scene| scene.thumbnail_s.is_some());
    (thumbnailed.len() > 1).then(|| {
        StoryboardFault::new(format!(
            "`thumbnail_s` is set on one scene only, but these set it: {}",
            thumbnailed.join(", ")
        ))
    })
}

/// Each music cue's `from` and `to` is `"start"`, `"end"` or a scene's `chapter`.
fn music_faults(storyboard: &Storyboard) -> impl Iterator<Item = StoryboardFault> + '_ {
    storyboard.music().iter().enumerate().flat_map(move |(index, cue)| {
        [("from", &cue.from), ("to", &cue.to)]
            .into_iter()
            .filter(|(_, place)| !is_music_place(storyboard.scenes(), place))
            .map(move |(field, place)| {
                StoryboardFault::new(format!(
                    "music cue {}: `{field}` is \"{place}\", which is not \"start\", \"end\" or any scene's `chapter`",
                    index + 1
                ))
            })
    })
}

fn is_music_place(scenes: &[Scene], place: &str) -> bool {
    place == "start" || place == "end" || scenes.iter().any(|scene| scene.chapter.as_deref() == Some(place))
}

fn as_zoom(transition: Option<&Transition>) -> Option<&Zoom> {
    match transition {
        Some(Transition::Zoom(zoom)) => Some(zoom),
        _ => None,
    }
}

/// The warning for where `earlier` meets `later`, when a `zoom` there meets another transition that is set.
fn zoom_meeting((first, earlier): (usize, &Scene), (second, later): (usize, &Scene)) -> Option<String> {
    let out = earlier.transition_out.as_ref();
    let into = later.transition_in.as_ref();
    let (earlier, later) = (label(first, earlier), label(second, later));
    match (as_zoom(out), as_zoom(into), out.is_some(), into.is_some()) {
        (Some(_), Some(_), ..) => Some(format!(
            "{earlier} `transition_out` and {later} `transition_in` are both a `zoom`; only {earlier} `transition_out` is used"
        )),
        (Some(_), None, _, true) => Some(format!(
            "{earlier} `transition_out` is a `zoom`, so {later} `transition_in` is ignored"
        )),
        (None, Some(_), true, _) => Some(format!(
            "{later} `transition_in` is a `zoom`, so {earlier} `transition_out` is ignored"
        )),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    const TOP: &str = "kinesmith = 1\nchronicle = \"a.chronicle.jsonl\"\nlayout = \"9:16\"\n";
    const CARD: &str = "[[scene]]\nkind = \"card\"\ntext = \"Hello\"\nseconds = 1\n";
    const ZOOM: &str = "{ kind = \"zoom\", factor = 0.5, position = \"center\", duration_s = 1 }";
    const FADE: &str = "{ kind = \"fade\", duration_s = 1 }";

    fn storyboard(text: &str) -> Storyboard {
        Storyboard::parse(text, Path::new("")).unwrap()
    }

    fn fault_messages(text: &str) -> Vec<String> {
        faults(&storyboard(text)).into_iter().map(|fault| fault.message).collect()
    }

    fn example(file: &str) -> Storyboard {
        Storyboard::load(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples").join(file))
            .unwrap()
            .unwrap()
    }

    fn music(from: &str, to: &str) -> String {
        format!("[[music]]\nfile = \"a.mp3\"\nfrom = \"{from}\"\nto = \"{to}\"\ndirection = \"quiet\"\n")
    }

    #[test]
    fn both_examples_have_no_faults_and_no_warnings() {
        ["ua-1-report/ua-1.storyboard.toml", "ua-5-meeting/ua-5.storyboard.toml"]
            .into_iter()
            .map(example)
            .for_each(|storyboard| {
                assert!(faults(&storyboard).is_empty());
                assert!(warnings(&storyboard).is_empty());
            });
    }

    #[test]
    fn narration_needs_a_voice() {
        assert_eq!(
            fault_messages(&format!("{TOP}{CARD}{CARD}narration = {{ text = \"Hi\" }}\n")),
            ["`voice` is needed, because these scenes have `narration`: scene 2 (card)"]
        );
        assert!(fault_messages(&format!("{TOP}voice = \"narrator\"\n{CARD}narration = {{ text = \"Hi\" }}\n")).is_empty());
    }

    #[test]
    fn a_thumbnail_is_set_on_one_scene_only() {
        assert!(fault_messages(&format!("{TOP}{CARD}thumbnail_s = 1\n{CARD}")).is_empty());
        assert_eq!(
            fault_messages(&format!("{TOP}{CARD}thumbnail_s = 1\n{CARD}{CARD}thumbnail_s = 0\n")),
            ["`thumbnail_s` is set on one scene only, but these set it: scene 1 (card), scene 3 (card)"]
        );
    }

    #[test]
    fn music_runs_between_start_end_and_chapters() {
        assert!(fault_messages(&format!("{TOP}{CARD}chapter = \"One\"\n{}", music("start", "One"))).is_empty());
        assert!(fault_messages(&format!("{TOP}{CARD}{}", music("start", "end"))).is_empty());
        assert_eq!(
            fault_messages(&format!("{TOP}{CARD}{}{}", music("start", "end"), music("Two", "end"))),
            ["music cue 2: `from` is \"Two\", which is not \"start\", \"end\" or any scene's `chapter`"]
        );
    }

    #[test]
    fn a_zoom_out_meeting_a_set_transition_in_is_a_warning() {
        let storyboard = storyboard(&format!(
            "{TOP}{CARD}transition_out = {ZOOM}\n{CARD}transition_in = {{ kind = \"cut\" }}\n"
        ));
        assert!(faults(&storyboard).is_empty());
        assert_eq!(
            warnings(&storyboard),
            ["scene 1 (card) `transition_out` is a `zoom`, so scene 2 (card) `transition_in` is ignored"]
        );
    }

    #[test]
    fn a_zoom_in_meeting_a_set_transition_out_is_a_warning() {
        let storyboard = storyboard(&format!("{TOP}{CARD}transition_out = {FADE}\n{CARD}transition_in = {ZOOM}\n"));
        assert!(faults(&storyboard).is_empty());
        assert_eq!(
            warnings(&storyboard),
            ["scene 2 (card) `transition_in` is a `zoom`, so scene 1 (card) `transition_out` is ignored"]
        );
    }

    #[test]
    fn a_zoom_meeting_a_zoom_is_a_warning() {
        let storyboard = storyboard(&format!("{TOP}{CARD}transition_out = {ZOOM}\n{CARD}transition_in = {ZOOM}\n"));
        assert!(faults(&storyboard).is_empty());
        assert_eq!(
            warnings(&storyboard),
            [
                "scene 1 (card) `transition_out` and scene 2 (card) `transition_in` are both a `zoom`; only scene 1 (card) `transition_out` is used"
            ]
        );
    }

    #[test]
    fn a_zoom_meeting_a_transition_left_out_is_not_warned_about() {
        assert!(
            warnings(&storyboard(&format!(
                "{TOP}{CARD}transition_out = {ZOOM}\n{CARD}{CARD}transition_in = {ZOOM}\n"
            )))
            .is_empty()
        );
    }
}
