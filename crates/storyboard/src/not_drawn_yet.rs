//! What v1.0 parses but doesn't draw yet (EP-3). Each is refused, so nobody renders a video that is silently wrong. When an epic
//! starts drawing one of these, it deletes that entry from `faults`.

use crate::{
    Layout, Storyboard, StoryboardFault,
    scene::{Device, Move, Scene, SceneKind},
    transition::Transition,
};

const NOT_DRAWN: &str = "not drawn yet in this version";

/// A fault for each thing in `storyboard` that v1.0 doesn't draw yet.
pub(crate) fn faults(storyboard: &Storyboard) -> Vec<StoryboardFault> {
    let layout = (storyboard.layout() == Layout::NineBySixteen).then(|| StoryboardFault::new(format!("layout: \"9:16\": {NOT_DRAWN}")));
    let music = (1..=storyboard.music().len()).map(|number| StoryboardFault::new(format!("music cue {number}: {NOT_DRAWN}")));
    let scenes = storyboard.scenes().iter().enumerate().flat_map(|(index, scene)| {
        scene_fields(storyboard, scene)
            .into_iter()
            .map(move |field| StoryboardFault::in_scene(index + 1, Some(scene.kind.name()), &format!("{field}: {NOT_DRAWN}")))
    });
    layout.into_iter().chain(music).chain(scenes).collect()
}

/// The fields of `scene` that v1.0 doesn't draw yet.
fn scene_fields(storyboard: &Storyboard, scene: &Scene) -> Vec<&'static str> {
    let is_zoom = |transition: Option<&Transition>| matches!(transition, Some(Transition::Zoom(_)));
    [
        (matches!(scene.kind, SceneKind::Terminal(_)), "kind"),
        (is_zoom(scene.transition_in.as_ref()), "transition_in"),
        (is_zoom(scene.transition_out.as_ref()), "transition_out"),
        (matches!(&scene.kind, SceneKind::Chat(chat) if !chat.trim.is_empty()), "trim"),
        (
            matches!(&scene.kind, SceneKind::Pages(pages) if !pages.images().is_empty()),
            "images",
        ),
        (
            matches!(&scene.kind, SceneKind::Pages(pages) if pages.r#move() == Move::Zoom),
            "move",
        ),
        (
            matches!(&scene.kind, SceneKind::Pages(pages) if pages.callouts().iter().any(|callout| callout.at().is_none())),
            "callouts",
        ),
        (is_chat_or_mail(scene) && storyboard.device_for(scene) == Device::Tablet, "device"),
    ]
    .into_iter()
    .filter_map(|(refused, field)| refused.then_some(field))
    .collect()
}

fn is_chat_or_mail(scene: &Scene) -> bool {
    matches!(scene.kind, SceneKind::Chat(_) | SceneKind::Mail(_))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    const TOP: &str = "kinesmith = 1\nchronicle = \"a.chronicle.jsonl\"\nlayout = \"16:9\"\n";
    const CARD: &str = "[[scene]]\nkind = \"card\"\ntext = \"Hello\"\nseconds = 1\n";
    const CHAT: &str = "[[scene]]\nkind = \"chat\"\nfrom = \"e1\"\nto = \"e2\"\nviewer = \"a\"\n";
    const ZOOM: &str = "{ kind = \"zoom\", factor = 0.5, position = \"center\", duration_s = 1 }";

    fn messages(text: &str) -> Vec<String> {
        faults(&Storyboard::parse(text, Path::new("")).unwrap())
            .into_iter()
            .map(|fault| fault.message)
            .collect()
    }

    fn example(file: &str) -> Storyboard {
        Storyboard::load(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples").join(file))
            .unwrap()
            .unwrap()
    }

    #[test]
    fn terminal_scenes_are_refused() {
        assert_eq!(
            messages(&format!("{TOP}[[scene]]\nkind = \"terminal\"\nfile = \"a.cast\"\n")),
            ["scene 1 (terminal): kind: not drawn yet in this version"]
        );
    }

    #[test]
    fn zoom_transitions_are_refused() {
        assert_eq!(
            messages(&format!("{TOP}{CARD}transition_in = {ZOOM}\ntransition_out = {ZOOM}\n")),
            [
                "scene 1 (card): transition_in: not drawn yet in this version",
                "scene 1 (card): transition_out: not drawn yet in this version"
            ]
        );
    }

    #[test]
    fn music_is_refused() {
        assert_eq!(
            messages(&format!(
                "{TOP}{CARD}[[music]]\nfile = \"a.mp3\"\nfrom = \"start\"\nto = \"end\"\ndirection = \"quiet\"\n"
            )),
            ["music cue 1: not drawn yet in this version"]
        );
    }

    #[test]
    fn a_portrait_layout_is_refused() {
        assert_eq!(
            messages(&format!("{}{CARD}", TOP.replace("16:9", "9:16"))),
            ["layout: \"9:16\": not drawn yet in this version"]
        );
    }

    #[test]
    fn trim_is_refused() {
        assert_eq!(
            messages(&format!("{TOP}{CHAT}trim = {{ e1 = \"Hi\" }}\n")),
            ["scene 1 (chat): trim: not drawn yet in this version"]
        );
    }

    #[test]
    fn images_are_refused() {
        assert_eq!(
            messages(&format!("{TOP}[[scene]]\nkind = \"pages\"\nimages = [\"a.png\"]\nseconds = 1\n")),
            ["scene 1 (pages): images: not drawn yet in this version"]
        );
    }

    #[test]
    fn a_zoom_move_is_refused() {
        assert_eq!(
            messages(&format!(
                "{TOP}[[scene]]\nkind = \"pages\"\nfile = \"a.pdf\"\nmove = \"zoom\"\nseconds = 1\n"
            )),
            ["scene 1 (pages): move: not drawn yet in this version"]
        );
    }

    #[test]
    fn a_callout_without_at_is_refused() {
        assert_eq!(
            messages(&format!(
                "{TOP}[[scene]]\nkind = \"pages\"\nfile = \"a.pdf\"\nseconds = 1\ncallouts = [{{ page = 1, text = \"Beside\" }}]\n"
            )),
            ["scene 1 (pages): callouts: not drawn yet in this version"]
        );
    }

    #[test]
    fn a_tablet_is_refused_whether_the_scene_or_the_storyboard_names_it() {
        assert_eq!(
            messages(&format!("{TOP}{CHAT}device = \"tablet\"\n")),
            ["scene 1 (chat): device: not drawn yet in this version"]
        );
        assert_eq!(
            messages(&format!("{TOP}device = \"tablet\"\n{CHAT}{CHAT}device = \"phone\"\n")),
            ["scene 1 (chat): device: not drawn yet in this version"]
        );
    }

    #[test]
    fn both_examples_use_nothing_refused() {
        ["ua-1-report/ua-1.storyboard.toml", "ua-5-meeting/ua-5.storyboard.toml"]
            .into_iter()
            .for_each(|file| assert!(faults(&example(file)).is_empty()));
    }
}
